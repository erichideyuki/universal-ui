// SPDX-License-Identifier: MPL-2.0

//! The interface on real windows. They are out of the screen, or fully
//! transparent where the system has to paint them, and never active.

#![cfg(windows)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::cell::Cell;
use std::ptr::{null, null_mut};

use uui::*;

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
    fn SetLayeredWindowAttributes(hwnd: Handle, key: u32, alpha: u8, flags: u32) -> i32;
    fn DestroyWindow(hwnd: Handle) -> i32;
    fn IsWindow(hwnd: Handle) -> i32;
    fn IsWindowVisible(hwnd: Handle) -> i32;
    fn GetWindowLongW(hwnd: Handle, what: i32) -> i32;
    fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn SendMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn PeekMessageW(m: *mut [usize; 8], hwnd: Handle, first: u32, last: u32, remove: u32) -> i32;
    fn DispatchMessageW(m: *const [usize; 8]) -> isize;
    fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn GetWindow(hwnd: Handle, what: u32) -> Handle;
    fn InvalidateRect(hwnd: Handle, r: *const [i32; 4], erase: i32) -> i32;
    fn GetUpdateRect(hwnd: Handle, r: *mut [i32; 4], erase: i32) -> i32;
    fn ValidateRect(hwnd: Handle, r: *const [i32; 4]) -> i32;
    fn UpdateWindow(hwnd: Handle) -> i32;
    fn GetDC(hwnd: Handle) -> Handle;
    fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
    fn ScrollWindowEx(hwnd: Handle, dx: i32, dy: i32, r: *const [i32; 4], clip: *const [i32; 4], region: Handle, update: *mut [i32; 4], flags: u32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn GetPixel(dc: Handle, x: i32, y: i32) -> u32;
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn CreateCompatibleBitmap(dc: Handle, w: i32, h: i32) -> Handle;
    fn SelectObject(dc: Handle, object: Handle) -> Handle;
    fn DeleteDC(dc: Handle) -> i32;
    fn DeleteObject(object: Handle) -> i32;
}

const TEXT: u32 = 1;
const ITEMS: u32 = 7;
const SELECTION: u32 = 9;
const ENABLED: u32 = 32;
const THEME: u32 = 100;
const MOTION: u32 = 107;
const VISIBLE: u32 = 33;
const SELECTED: u32 = 40;
const ICON: u32 = 42;
const OPEN: u32 = 44;
const MAX_LENGTH: u32 = 49;
const FOCUSED: u32 = 69;

thread_local! {
    /// The windows of the test with a surface.
    static SURFACES: Cell<[(Handle, u32); 4]> = const { Cell::new([(0, 0); 4]) };
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    let mut answer = 0;
    if message == 0x2A3 {
        // the pointer of the user is elsewhere
        return 0;
    }
    match SURFACES.get().iter().find(|s| s.0 == hwnd && hwnd != 0) {
        Some(s) if uui_surface_message(s.1, hwnd, message, w, l, &mut answer) == 1 => answer,
        _ => DefWindowProcW(hwnd, message, w, l),
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A window of the test; a `parent` makes it a child. `clear` is on the screen,
/// and nothing of it can be seen or pressed.
fn window(parent: Handle, r: [i32; 4], clear: bool) -> Handle {
    let name = wide("UniversalUiTestWindow");
    // WS_CHILD, or WS_POPUP; WS_VISIBLE | WS_CLIPCHILDREN. NOACTIVATE | TOOLWINDOW, and LAYERED | TRANSPARENT
    let style = if parent != 0 { 0x5200_0000 } else { 0x8200_0000 };
    let extended = if parent != 0 { 0 } else { 0x0800_0080 } | if clear { 0x0008_0020 } else { 0 };
    unsafe {
        RegisterClassW(&Class { style: 0, procedure, extra: [0; 2], handles: [0; 4], names: [null(), name.as_ptr()] });
        let hwnd = CreateWindowExW(extended, name.as_ptr(), null(), style, r[0], r[1], r[2], r[3], parent, 0, 0, null());
        assert_ne!(hwnd, 0);
        if clear {
            SetLayeredWindowAttributes(hwnd, 0, 0, 2);
        }
        // SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE
        SetWindowPos(hwnd, 0, 0, 0, 0, 0, 0x53);
        hwnd
    }
}

fn attach(hwnd: Handle) -> u32 {
    let o = SurfaceOptions { size: size_of::<SurfaceOptions>() as u32, flags: 1, hwnd, callback: None, user: null_mut() };
    let mut s = 0;
    assert_eq!(unsafe { uui_surface_create(&o, &mut s) }, 0);
    let mut all = SURFACES.get();
    *all.iter_mut().find(|a| a.0 == 0).unwrap() = (hwnd, s);
    SURFACES.set(all);
    s
}

/// Out of every screen, with a surface.
fn far() -> (Handle, u32) {
    let hwnd = window(0, [-9000, -8000, 300, 200], false);
    (hwnd, attach(hwnd))
}

fn add(s: u32, kind: u32) -> u32 {
    let c = uui_component_create(s, 0, kind);
    assert!(c > 0, "{c}");
    c.cast_unsigned()
}

fn set(s: u32, c: u32, prop: u32, text: &str) -> i32 {
    unsafe { uui_set_text(s, c, prop, wide(text).as_ptr(), -1) }
}

fn get(s: u32, c: u32, prop: u32) -> String {
    let mut out = [0u16; 200];
    let len = unsafe { uui_get_text(s, c, prop, out.as_mut_ptr(), 200) };
    String::from_utf16_lossy(&out[..len as usize])
}

fn int(s: u32, c: u32, prop: u32) -> i32 {
    let mut v = 0;
    assert_eq!(unsafe { uui_get_int(s, c, prop, &mut v) }, 0);
    v
}

fn popups(s: u32) -> Vec<Handle> {
    let mut all = [0; 8];
    let n = unsafe { uui_popups(s, all.as_mut_ptr(), 8) };
    all[..n as usize].to_vec()
}

/// Gives out the messages of the thread for some time, `most` at the most.
fn pump(milliseconds: u64, most: usize) -> usize {
    let end = std::time::Instant::now() + std::time::Duration::from_millis(milliseconds);
    let mut n = 0;
    while std::time::Instant::now() < end && n < most {
        let mut m = [0usize; 8];
        unsafe {
            if PeekMessageW(&mut m, 0, 0, 0, 1) != 0 {
                DispatchMessageW(&m);
                n += 1;
            } else {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }
    n
}

fn at(x: i32, y: i32) -> isize {
    (y << 16 | x & 0xFFFF) as isize
}

fn press(hwnd: Handle, x: i32, y: i32) {
    unsafe {
        SendMessageW(hwnd, 0x200, 0, at(x, y));
        SendMessageW(hwnd, 0x201, 1, at(x, y));
        SendMessageW(hwnd, 0x202, 0, at(x, y));
    }
}

#[test]
fn what_changed_reaches_the_window_after_a_paint_of_the_system() {
    let hwnd = window(0, [0, 0, 200, 60], true);
    let s = attach(hwnd);
    let label = add(s, 9);
    let other = || (0..60).step_by(2).flat_map(|y| (0..200).step_by(2).map(move |x| (x, y))).filter(|&(x, y)| unsafe {
        let dc = GetDC(hwnd);
        let c = GetPixel(dc, x, y);
        ReleaseDC(hwnd, dc);
        uui_pixel(s, x, y) as u32 != (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 & 0xFF
    }).count();
    set(s, label, TEXT, "aaaa");
    pump(100, 1000);
    assert_eq!(other(), 0, "painted at first");
    // a corner is asked for before what changed is painted
    set(s, label, TEXT, "WWWWWWWW");
    unsafe {
        InvalidateRect(hwnd, &[180, 40, 190, 50], 0);
        UpdateWindow(hwnd);
    }
    pump(200, 1000);
    assert_eq!(other(), 0, "after a WM_PAINT");
    // and somebody asks for an image of it
    set(s, label, TEXT, "iiiiiiiiiii");
    unsafe {
        let screen = GetDC(0);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, 200, 60);
        let old = SelectObject(dc, bitmap);
        SendMessageW(hwnd, 0x318, dc as usize, 4);
        assert!((0..60).any(|y| (0..200).any(|x| GetPixel(dc, x, y) != GetPixel(dc, 0, 0))), "the image has the text");
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        ReleaseDC(0, screen);
    }
    pump(200, 1000);
    assert_eq!(other(), 0, "after a WM_PRINTCLIENT");
    unsafe { DestroyWindow(hwnd) };
}

#[test]
fn an_event_nobody_asks_for_wakes_the_window_once() {
    let (hwnd, s) = far();
    let button = add(s, 1);
    set(s, button, TEXT, "Press");
    pump(50, 1000);
    press(hwnd, 100, 100);
    let n = pump(1000, 5000);
    // the ripple and its timer are some of them
    assert!(n < 500, "{n} messages in a second");
    let mut e = Event { size: 0, component: 0, kind: 0, value: 0 };
    let poll = |e: &mut Event| unsafe { uui_poll(s, e) };
    assert_eq!((poll(&mut e), e.component, e.kind), (1, button, 1));
    while poll(&mut e) == 1 {}
    // and wakes it again for the next one
    press(hwnd, 100, 100);
    assert_ne!(pump(50, 1), 0);
    assert_eq!(poll(&mut e), 1);
    unsafe { DestroyWindow(hwnd) };
}

#[test]
fn a_list_closes_with_what_it_belongs_to() {
    for (prop, kinds) in [(ENABLED, &[17u32, 18, 27, 29]), (VISIBLE, &[17, 18, 27, 29])] {
        for &kind in kinds {
            let (hwnd, s) = far();
            // gone at once, whatever this machine says of movement
            uui_set_int(s, 0, MOTION, 0);
            let c = add(s, kind);
            if kind != 27 {
                set(s, c, ITEMS, "A\u{1E}B");
            }
            uui_set_int(s, c, OPEN, 1);
            pump(50, 1000);
            assert_eq!(popups(s).len(), 1, "{kind} opens");
            uui_set_int(s, c, prop, 0);
            assert_eq!(int(s, c, OPEN), 0, "{kind} {prop}");
            pump(50, 1000);
            assert_eq!(popups(s).len(), 0, "{kind} {prop}");
            if kind == 17 {
                assert_eq!(int(s, c, SELECTED), -1);
            }
            unsafe { DestroyWindow(hwnd) };
            SURFACES.set([(0, 0); 4]);
        }
    }
}

#[test]
fn a_list_that_closed_goes_and_does_not_outlive_its_window() {
    let (hwnd, s) = far();
    uui_set_int(s, 0, MOTION, 1);
    set(s, 0, THEME, "material");
    let c = add(s, 17);
    set(s, c, ITEMS, "A\u{1E}B");
    let close = || {
        uui_set_int(s, c, OPEN, 1);
        pump(600, usize::MAX);
        assert_eq!(popups(s).len(), 1);
        uui_set_int(s, c, OPEN, 0);
        pump(1, 1000);
        assert_eq!(int(s, c, OPEN), 0);
        popups(s)
    };
    let going = close();
    assert_eq!(going.len(), 1, "it is still seen");
    // GWL_EXSTYLE, WS_EX_TRANSPARENT
    assert_ne!(unsafe { GetWindowLongW(going[0], -20) } & 0x20, 0, "and the pointer goes through it");
    let end = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while !popups(s).is_empty() && std::time::Instant::now() < end {
        pump(10, 1000);
    }
    // its window waits for the next one
    assert_eq!((popups(s).len(), unsafe { IsWindowVisible(going[0]) }), (0, 0), "then it is gone");
    let going = close();
    unsafe { DestroyWindow(hwnd) };
    assert_eq!(unsafe { IsWindow(going[0]) }, 0, "with the window it was of");
}

#[test]
fn a_list_closes_when_what_is_around_scrolls() {
    let root = window(0, [-9000, -8000, 300, 200], false);
    let panel = window(root, [0, 0, 300, 200], false);
    let control = window(panel, [10, 100, 200, 40], false);
    let s = attach(control);
    let c = add(s, 17);
    set(s, c, ITEMS, "A\u{1E}B");
    uui_set_int(s, c, OPEN, 1);
    pump(50, 1000);
    assert_eq!(popups(s).len(), 1);
    // SW_SCROLLCHILDREN | SW_INVALIDATE | SW_ERASE
    unsafe { ScrollWindowEx(panel, 0, -60, null(), null(), 0, null_mut(), 7) };
    pump(100, 1000);
    assert_eq!(popups(s).len(), 0);
    unsafe { DestroyWindow(root) };
}

#[test]
fn a_tooltip_leaves_the_windows_in_their_order() {
    let (a, s) = far();
    let c = add(s, 2);
    uui_set_int(s, c, ICON, 1);
    set(s, c, TEXT, "Name");
    let b = window(0, [-9000, -8000, 300, 200], false);
    pump(50, 1000);
    // GW_HWNDNEXT
    let above = |x: Handle, y: Handle| {
        let mut at = x;
        while at != 0 && at != y {
            at = unsafe { GetWindow(at, 2) };
        }
        at == y
    };
    assert!(above(b, a));
    unsafe { SendMessageW(a, 0x200, 0, at(150, 100)) };
    pump(1500, 10000);
    let tip = popups(s);
    assert_eq!(tip.len(), 1, "the tooltip is there");
    assert!(above(b, a), "the window behind stays behind");
    assert!(above(tip[0], b), "and what it shows is on top");
    unsafe {
        DestroyWindow(b);
        DestroyWindow(a);
    }
}

#[test]
fn a_window_that_is_gone_is_not_a_busy_one() {
    let (hwnd, s) = far();
    let c = add(s, 1);
    unsafe { DestroyWindow(hwnd) };
    let gone = Code::Surface as i32;
    assert_eq!((uui_set_int(s, c, ENABLED, 0), uui_tab(s, 0)), (gone, gone));
    let mut answer = 0;
    // WM_NCDESTROY still comes: it is for the window
    assert_eq!(unsafe { uui_surface_message(s, hwnd, 0x82, 0, 0, &mut answer) }, 0);
    assert_eq!((uui_surface_destroy(s), uui_surface_destroy(s)), (0, gone));
}

#[test]
fn who_has_the_focus_says_so() {
    let (hwnd, s) = far();
    let all = [1, 13, 17, 22].map(|k| add(s, k));
    for c in all {
        uui_set_int(s, c, FOCUSED, 1);
        assert_eq!(all.map(|o| int(s, o, FOCUSED)), all.map(|o| i32::from(o == c)));
    }
    unsafe { DestroyWindow(hwnd) };
}

#[test]
fn a_text_area_selects_and_has_a_limit() {
    for kind in [13, 15] {
        let (hwnd, s) = far();
        let c = add(s, kind);
        set(s, c, TEXT, "hello world");
        uui_set_int(s, c, FOCUSED, 1);
        assert_eq!(set(s, c, SELECTION, "2\u{1F}4"), 0);
        assert_eq!(get(s, c, SELECTION), "2\u{1F}4");
        unsafe { SendMessageW(hwnd, 0x102, 'X' as usize, 0) };
        assert_eq!(get(s, c, TEXT), "heXo world", "{kind}");
        set(s, c, TEXT, "");
        uui_set_int(s, c, MAX_LENGTH, 5);
        for x in "abcdefgh".chars() {
            unsafe { SendMessageW(hwnd, 0x102, x as usize, 0) };
        }
        assert_eq!(get(s, c, TEXT), "abcde", "{kind}");
        unsafe { DestroyWindow(hwnd) };
        SURFACES.set([(0, 0); 4]);
    }
}

#[test]
fn too_many_levels_are_an_error() {
    let (hwnd, s) = far();
    let nested = |n: usize| (0..n).map(|i| format!("x\u{1F}\u{1F}\u{1F}\u{1F}{i}\u{1F}{i}")).collect::<Vec<_>>().join("\u{1E}");
    let wrong = Code::Argument as i32;
    for kind in [24, 29, 30] {
        let c = add(s, kind);
        assert_eq!((set(s, c, ITEMS, &nested(100)), set(s, c, ITEMS, &nested(101))), (0, wrong));
    }
    assert_eq!(unsafe { uui_menu(s, wide(&nested(10_000)).as_ptr(), -1, null(), 0, 0) }, wrong);
    // the cells of a table have no levels
    assert_eq!(set(s, add(s, 23), ITEMS, &nested(200)), 0);
    let mut at = 0;
    let deep = (0..200).map_while(|_| u32::try_from(uui_component_create(s, at, 39)).ok().inspect(|c| at = *c)).count();
    assert_eq!((deep, uui_component_create(s, at, 1)), (100, wrong));
    assert_eq!(unsafe { uui_measure(s, 0, 0, 0, &mut [0; 2]) }, 0);
    unsafe { DestroyWindow(hwnd) };
}

#[test]
fn a_number_that_cannot_be_written_makes_no_surface() {
    let hwnd = window(0, [-9000, -8000, 300, 200], false);
    let o = SurfaceOptions { size: size_of::<SurfaceOptions>() as u32, flags: 1, hwnd, callback: None, user: null_mut() };
    // a surface asks for the paint of its window
    let attached = || unsafe {
        let asked = GetUpdateRect(hwnd, null_mut(), 0) != 0;
        ValidateRect(hwnd, null());
        asked
    };
    attached();
    let mut room = [0u32; 2];
    let odd = room.as_mut_ptr().cast::<u8>().wrapping_add(1).cast::<u32>();
    assert_eq!((unsafe { uui_surface_create(&o, odd) }, attached()), (Code::Argument as i32, false));
    assert_eq!((unsafe { uui_surface_create(&o, &mut room[0]) }, attached()), (0, true));
    uui_surface_destroy(room[0]);
    unsafe { DestroyWindow(hwnd) };
}
