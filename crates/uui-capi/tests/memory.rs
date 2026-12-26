// SPDX-License-Identifier: MPL-2.0

//! The checks of memory at the border with C (`docs/workflows.md`, workflow M): the memory of the library, and the objects it
//! has of Windows. The windows are out of the screen and never active.

#![cfg(windows)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::cell::Cell;
use std::ptr::{null, null_mut};

use uui::*;
use uui_memory::{does_not_grow, nothing_left};

#[global_allocator]
static MEMORY: uui_memory::Counting = uui_memory::Counting;

type Handle = isize;

#[repr(C)]
struct Class {
    style: u32,
    procedure: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    extra: [i32; 2],
    handles: [Handle; 4],
    names: [*const u16; 2],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const Class) -> u16;
    fn CreateWindowExW(extended: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, data: *const u8) -> Handle;
    fn DestroyWindow(hwnd: Handle) -> i32;
    fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn SendMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn PeekMessageW(m: *mut [usize; 8], hwnd: Handle, first: u32, last: u32, remove: u32) -> i32;
    fn DispatchMessageW(m: *const [usize; 8]) -> isize;
    fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn GetDC(hwnd: Handle) -> Handle;
    fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
    fn GetGuiResources(process: Handle, which: u32) -> u32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn CreateCompatibleBitmap(dc: Handle, w: i32, h: i32) -> Handle;
    fn SelectObject(dc: Handle, object: Handle) -> Handle;
    fn DeleteDC(dc: Handle) -> i32;
    fn DeleteObject(object: Handle) -> i32;
}

#[link(name = "oleacc")]
unsafe extern "system" {
    fn AccessibleObjectFromWindow(hwnd: Handle, what: u32, interface: *const [u32; 4], out: *mut Com) -> i32;
    fn AccessibleChildren(of: Com, first: i32, room: i32, out: *mut Variant, got: *mut i32) -> i32;
}

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn SysFreeString(text: *mut u16);
    fn VariantClear(v: *mut Variant) -> i32;
}

/// An object of COM: the address of its table of methods.
type Com = *mut *const usize;

#[repr(C)]
#[derive(Clone, Copy)]
struct Variant {
    kind: u16,
    rest: [u16; 3],
    value: usize,
    more: usize,
}

const TEXT: u32 = 1;
const ITEMS: u32 = 7;
const COLUMNS: u32 = 8;
const OPEN: u32 = 44;
const THEME: u32 = 100;
const SCALE: u32 = 103;
const MOTION: u32 = 107;
const KINDS: std::ops::RangeInclusive<u32> = 1..=45;
/// Of the main colours of what there is: an old one, one of thin lines, one with shadows.
const LOOKS: [&str; 3] = ["w9x", "w10", "material"];

thread_local! {
    /// How many names were read: a reader that finds nothing would prove nothing.
    static READ: Cell<usize> = const { Cell::new(0) };
    static CLASSIC: Cell<bool> = const { Cell::new(false) };
    static SURFACE: Cell<(Handle, u32)> = const { Cell::new((0, 0)) };
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    let mut answer = 0;
    // the pointer of the user is elsewhere
    if message == 0x2A3 {
        return 0;
    }
    let (of, s) = SURFACE.get();
    if of == hwnd && uui_surface_message(s, hwnd, message, w, l, &mut answer) == 1 { answer } else { DefWindowProcW(hwnd, message, w, l) }
}

/// The library keeps what a panic says for itself, from its first call on: here it is told again.
fn say_why() {
    unsafe { uui_themes(null_mut(), 0) };
    std::panic::set_hook(Box::new(|why| eprintln!("{why}")));
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn objects() -> [u32; 2] {
    // -1 is the process of now
    [0, 1].map(|which| unsafe { GetGuiResources(-1, which) })
}

fn surface(hwnd: Handle) -> u32 {
    // the kinds that can answer as a control of Windows do it every other time
    let o = SurfaceOptions { size: size_of::<SurfaceOptions>() as u32, flags: if CLASSIC.get() { 9 } else { 1 }, hwnd, callback: None, user: null_mut() };
    let mut s = 0;
    assert_eq!(unsafe { uui_surface_create(&o, &mut s) }, 0);
    s
}

fn open() -> (Handle, u32) {
    let name = wide("UniversalUiMemoryWindow");
    unsafe {
        RegisterClassW(&Class { style: 0, procedure, extra: [0; 2], handles: [0; 4], names: [null(), name.as_ptr()] });
        // WS_POPUP | WS_CLIPCHILDREN, NOACTIVATE | TOOLWINDOW
        let hwnd = CreateWindowExW(0x0800_0080, name.as_ptr(), null(), 0x8200_0000, -9000, -8000, 300, 200, 0, 0, 0, null());
        assert_ne!(hwnd, 0);
        SURFACE.set((hwnd, surface(hwnd)));
        // SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE
        SetWindowPos(hwnd, 0, 0, 0, 0, 0, 0x53);
    }
    SURFACE.get()
}

fn set(s: u32, c: u32, prop: u32, text: &str) -> i32 {
    unsafe { uui_set_text(s, c, prop, wide(text).as_ptr(), -1) }
}

fn pump() {
    let mut m = [0usize; 8];
    while unsafe { PeekMessageW(&mut m, 0, 0, 0, 1) } != 0 {
        unsafe { DispatchMessageW(&m) };
    }
    let mut event = Event { size: size_of::<Event>() as u32, component: 0, kind: 0, value: 0 };
    while unsafe { uui_poll(SURFACE.get().1, &mut event) } > 0 {}
}

/// One component of a kind, with all that it takes.
fn add(s: u32, kind: u32) -> u32 {
    let c = uui_component_create(s, 0, kind);
    assert!(c > 0, "{kind}: {c}");
    let c = c.cast_unsigned();
    // a property that a kind does not have is an error, and that leaves nothing either
    for p in 1..=9 {
        set(s, c, p, "One\u{1F}more\u{1E}Two\u{1F}\u{1F}\u{1F}\u{1F}7\u{1F}1");
    }
    set(s, c, COLUMNS, "Name\u{1E}Size");
    set(s, c, ITEMS, "One\u{1F}more\u{1E}Two\u{1F}\u{1F}\u{1F}\u{1F}7");
    set(s, c, TEXT, "Some text");
    let (mut out, mut size) = ([0u16; 64], [0; 2]);
    unsafe {
        uui_get_text(s, c, TEXT, out.as_mut_ptr(), 64);
        uui_get_text(s, c, ITEMS, out.as_mut_ptr(), 64);
        uui_measure(s, c, 200, 200, &mut size);
    }
    c
}

/// The whole window, painted in an image of ours.
fn paint(hwnd: Handle) {
    unsafe {
        let screen = GetDC(0);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, 300, 200);
        let old = SelectObject(dc, bitmap);
        // WM_PRINTCLIENT, PRF_CLIENT
        SendMessageW(hwnd, 0x318, dc as usize, 4);
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        ReleaseDC(0, screen);
    }
}

/// Reads the names of an object and of all that is in it, as a screen reader does; answers how many there were.
unsafe fn read_names(of: Com, depth: usize) -> usize {
    assert!(depth < 20);
    // of `IAccessible`: the third of `IUnknown`, and the fourth after the seven of `IDispatch`
    let release = std::mem::transmute::<usize, unsafe extern "system" fn(Com) -> u32>(*(*of).add(2));
    let name = std::mem::transmute::<usize, unsafe extern "system" fn(Com, Variant, *mut *mut u16) -> i32>(*(*of).add(10));
    let own = Variant { kind: 3, rest: [0; 3], value: 0, more: 0 };
    let mut said = null_mut();
    let mut n = usize::from(name(of, own, &mut said) == 0 && !said.is_null());
    SysFreeString(said);
    let (mut children, mut got) = ([Variant { kind: 0, ..own }; 64], 0);
    AccessibleChildren(of, 0, 64, children.as_mut_ptr(), &mut got);
    for c in &mut children[..got as usize] {
        if c.kind == 9 {
            // the interface asked for is the first the object has, so its table is this one too
            let mut child: Com = null_mut();
            let query = std::mem::transmute::<usize, unsafe extern "system" fn(Com, *const [u32; 4], *mut Com) -> i32>(**(c.value as Com));
            if query(c.value as Com, &ACCESSIBLE, &mut child) == 0 {
                n += read_names(child, depth + 1);
            }
        } else {
            said = null_mut();
            n += usize::from(name(of, *c, &mut said) == 0 && !said.is_null());
            SysFreeString(said);
        }
        VariantClear(c);
    }
    release(of);
    n
}

/// `IID_IAccessible`.
const ACCESSIBLE: [u32; 4] = [0x618736E0, 0x11CF3C3D, 0xAA000C81, 0x719B3800];

fn read(hwnd: Handle) -> usize {
    let mut window: Com = null_mut();
    // OBJID_CLIENT
    let r = unsafe { AccessibleObjectFromWindow(hwnd, 0xFFFF_FFFC, &ACCESSIBLE, &mut window) };
    assert!(r == 0 && !window.is_null(), "{r:#x}");
    unsafe { read_names(window, 0) }
}

/// A press in it, some keys, a letter and the wheel; what opens is left open.
fn use_it(hwnd: Handle, s: u32, c: u32) {
    let at = |x: i32, y: i32| (y << 16 | x & 0xFFFF) as isize;
    let mut r = [0; 4];
    unsafe { uui_rect(s, c, &mut r) };
    let p = at((r[0] + r[2]) / 2, r[1] + 10);
    unsafe {
        for (message, w, l) in [(0x200, 0, p), (0x201, 1, p), (0x202, 0, p), (0x100, 0x28, 0), (0x100, 0x1B, 0), (0x102, 0x61, 0), (0x20A, 0xFF88_0000, p)] {
            SendMessageW(hwnd, message, w, l);
        }
        uui_set_int(s, c, OPEN, 1);
    }
    paint(hwnd);
    READ.set(READ.get() + read(hwnd));
    pump();
}

#[test]
fn a_surface_without_a_window_leaves_nothing() {
    say_why();
    // every kind is in the checks: a new one goes into `KINDS`
    let s = surface(0);
    assert!(uui_component_create(s, 0, KINDS.end() + 1) < 0);
    uui_surface_destroy(s);
    for kind in KINDS {
        nothing_left(&format!("kind {kind}"), || {
            let s = surface(0);
            let c = add(s, kind);
            // one is destroyed by itself, the other goes with the surface
            assert!(uui_component_destroy(s, c) >= 0);
            add(s, kind);
            assert!(uui_surface_destroy(s) >= 0);
        });
    }
}

/// The objects of Windows are counted for the whole process, so all that has a window is in one test.
#[test]
fn windows_leave_nothing_and_do_not_grow() {
    say_why();
    // what the system makes for the first window, and the hook of the library, stay
    let whole = |kind: u32, look: &str, by_window: bool| {
        let (hwnd, s) = open();
        assert_eq!(set(s, 0, THEME, look), 0);
        let c = add(s, kind);
        use_it(hwnd, s, c);
        // with its list open, in one order and in the other
        if by_window {
            unsafe { DestroyWindow(hwnd) };
            uui_surface_destroy(s);
        } else {
            uui_surface_destroy(s);
            unsafe { DestroyWindow(hwnd) };
        }
        SURFACE.set((0, 0));
        pump();
    };
    let mut bad = Vec::new();
    for kind in KINDS {
        let look = LOOKS[kind as usize % LOOKS.len()];
        for by_window in [false, true] {
            CLASSIC.set(by_window && matches!(kind, 1 | 4 | 13));
            whole(kind, look, by_window);
            let (memory, before) = (uui_memory::live(), objects());
            whole(kind, look, by_window);
            let after = uui_memory::live();
            // the system makes and unmakes a window of its own beside ours: only what goes on growing is of somebody
            let grew = |now: [u32; 2], by: u32| (0..2).any(|i| now[i] >= before[i] + by);
            if grew(objects(), 1) {
                (0..4).for_each(|_| whole(kind, look, by_window));
            }
            let now = objects();
            if memory != after || grew(now, 4) {
                bad.push(format!("kind {kind} in {look}, window first {by_window}: {memory:?} and {before:?}, then {after:?} and {now:?}"));
            }
        }
    }
    CLASSIC.set(false);
    assert!(bad.is_empty(), "{}", bad.join("\n"));

    assert!(READ.get() > 500, "{} names", READ.get());

    // one window, where components come and go and the look changes
    let (hwnd, s) = open();
    uui_set_int(s, 0, MOTION, 0);
    let letters: String = (' '..='~').collect();
    // with its room from the start, or it would be what grows
    let mut most = Vec::with_capacity(9);
    does_not_grow("a window", 9, || {
        for look in LOOKS {
            for scale in [1000, 1500] {
                assert_eq!(set(s, 0, THEME, look), 0);
                uui_set_int(s, 0, SCALE, scale);
                let all: Vec<_> = KINDS.map(|k| add(s, k)).collect();
                set(s, all[0], TEXT, &letters);
                use_it(hwnd, s, all[16]);
                for c in all {
                    uui_component_destroy(s, c);
                }
                pump();
            }
        }
        most.push(objects());
    });
    assert!(most[3..].iter().all(|o| o[0] <= most[2][0] && o[1] <= most[2][1]), "objects of Windows grow: {most:?}");
    uui_surface_destroy(s);
    unsafe { DestroyWindow(hwnd) };
}
