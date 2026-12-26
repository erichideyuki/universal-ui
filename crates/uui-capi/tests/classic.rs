// SPDX-License-Identifier: MPL-2.0

//! A window that answers as a control of Windows (`UUI_SURFACE_CLASSIC`), beside one of the system: both get the same messages,
//! and have to say the same. Only the public interface is used. The windows are out of the screen and never active.

#![cfg(windows)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::cell::{Cell, RefCell};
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
    fn DestroyWindow(hwnd: Handle) -> i32;
    fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn DefWindowProcA(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn SendMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn SendMessageA(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn SetWindowLongW(hwnd: Handle, what: i32, value: i32) -> i32;
    fn GetWindowLongW(hwnd: Handle, what: i32) -> i32;
    fn EnableWindow(hwnd: Handle, on: i32) -> i32;
    fn SetFocus(hwnd: Handle) -> Handle;
    fn IsWindowUnicode(hwnd: Handle) -> i32;
}

#[cfg(target_pointer_width = "64")]
#[link(name = "user32")]
unsafe extern "system" {
    #[link_name = "SetWindowLongPtrA"]
    fn set_procedure_a(hwnd: Handle, what: i32, value: isize) -> isize;
}
#[cfg(target_pointer_width = "32")]
#[link(name = "user32")]
unsafe extern "system" {
    #[link_name = "SetWindowLongA"]
    fn set_procedure_a(hwnd: Handle, what: i32, value: isize) -> isize;
}

thread_local! {
    static OURS: Cell<(Handle, u32)> = const { Cell::new((0, 0)) };
    /// What the window around was told: which control and what.
    static TOLD: RefCell<Vec<(usize, u32)>> = const { RefCell::new(Vec::new()) };
    /// A check box that the program turns by itself, as Delphi does.
    static BY_HAND: Cell<bool> = const { Cell::new(false) };
}

const NATIVE_ID: usize = 11;
const OUR_ID: usize = 12;

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    let mut answer = 0;
    if message == 0x2A3 {
        return 0;
    }
    if message == 0x111 {
        TOLD.with_borrow_mut(|t| t.push((w & 0xFFFF, (w >> 16) as u32)));
        if BY_HAND.get() && w >> 16 == 0 {
            let now = SendMessageW(l, 0xF0, 0, 0);
            SendMessageW(l, 0xF1, usize::from(now == 0), 0);
        }
        return 0;
    }
    let (of, s) = OURS.get();
    if of == hwnd && of != 0 && uui_surface_message(s, hwnd, message, w, l, &mut answer) == 1 {
        return answer;
    }
    if IsWindowUnicode(hwnd) != 0 { DefWindowProcW(hwnd, message, w, l) } else { DefWindowProcA(hwnd, message, w, l) }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The two controls in one window.
struct Two {
    parent: Handle,
    native: Handle,
    ours: Handle,
    surface: u32,
    component: u32,
}

impl Two {
    fn new(class: &str, kind: u32, style: u32, text: &str) -> Two {
        // the library keeps what a panic says for itself, from its first call on: here it is told again
        unsafe { uui_themes(null_mut(), 0) };
        std::panic::set_hook(Box::new(|why| eprintln!("{why}")));
        let name = wide("UniversalUiClassicWindow");
        let (class, text) = (wide(class), wide(text));
        unsafe {
            RegisterClassW(&Class { style: 0, procedure, extra: [0; 2], handles: [0; 4], names: [null(), name.as_ptr()] });
            let parent = CreateWindowExW(0x0800_0080, name.as_ptr(), null(), 0x8200_0000, -9000, -8000, 400, 200, 0, 0, 0, null());
            // WS_CHILD | WS_VISIBLE | WS_TABSTOP
            let child = |class: *const u16, y: i32, id: usize| CreateWindowExW(0, class, text.as_ptr(), 0x5001_0000 | style, 10, y, 300, 40, parent, id as Handle, 0, null());
            let (native, ours) = (child(class.as_ptr(), 10, NATIVE_ID), child(name.as_ptr(), 60, OUR_ID));
            assert!(native != 0 && ours != 0);
            let o = SurfaceOptions { size: size_of::<SurfaceOptions>() as u32, flags: 1 | 8, hwnd: ours, callback: None, user: null_mut() };
            let mut surface = 0;
            assert_eq!(uui_surface_create(&o, &mut surface), 0);
            OURS.set((ours, surface));
            let component = uui_component_create(surface, 0, kind);
            assert!(component > 0);
            TOLD.take();
            Two { parent, native, ours, surface, component: component as u32 }
        }
    }

    /// The same message to both; both answers have to be the same, and so has what the window around was told.
    fn both(&self, what: &str, f: impl Fn(Handle) -> String) -> String {
        TOLD.take();
        let native = f(self.native);
        let of_native: Vec<u32> = TOLD.take().into_iter().map(|t| t.1).collect();
        let ours = f(self.ours);
        let of_ours: Vec<u32> = TOLD.take().into_iter().map(|t| t.1).collect();
        assert_eq!((&native, of_native), (&ours, of_ours), "{what}: Windows, and ours");
        ours
    }

    fn send(&self, message: u32, w: usize, l: isize) -> String {
        self.both(&format!("{message:#x} {w:#x} {l:#x}"), |h| unsafe { SendMessageW(h, message, w, l) }.to_string())
    }

    fn text_to(&self, message: u32, w: usize, text: &str) {
        let units = wide(text);
        // what is answered here says nothing
        self.both(&format!("{message:#x} {text:?}"), |h| {
            unsafe { SendMessageW(h, message, w, units.as_ptr() as isize) };
            String::new()
        });
    }

    fn typed(&self, text: &str) {
        for unit in text.encode_utf16() {
            self.both(&format!("typed {unit:#x}"), |h| {
                unsafe { SendMessageW(h, 0x102, unit.into(), 1) };
                String::new()
            });
        }
    }

    /// All that can be asked of an edit.
    fn state(&self, what: &str) -> String {
        self.both(what, |h| unsafe {
            let ask = |m: u32| SendMessageW(h, m, 0, 0);
            let (mut a, mut b) = (0u32, 0u32);
            let packed = SendMessageW(h, 0xB0, &raw mut a as usize, &raw mut b as isize);
            let mut room = [7u16; 40];
            let n = SendMessageW(h, 0x0D, room.len(), room.as_mut_ptr() as isize);
            let mut line = [0u16; 40];
            line[0] = 5;
            let of_line = SendMessageW(h, 0xC4, 0, line.as_mut_ptr() as isize);
            format!(
                "{:?} [{a}, {b}] {packed:#x} length {} modified {} undo {} limit {} bullet {} lines {} line {} {:?} style {:#x}",
                String::from_utf16_lossy(&room[..n as usize]),
                ask(0x0E),
                ask(0xB8),
                ask(0xC6),
                ask(0xD5),
                u8::from(ask(0xD2) != 0),
                ask(0xBA),
                ask(0xC1),
                String::from_utf16_lossy(&line[..of_line as usize]),
                GetWindowLongW(h, -16) & 0xFFFF,
            )
        })
    }
}

impl Drop for Two {
    fn drop(&mut self) {
        uui_surface_destroy(self.surface);
        OURS.set((0, 0));
        unsafe { DestroyWindow(self.parent) };
    }
}

const ES_AUTOHSCROLL: u32 = 0x80;

#[test]
fn an_edit_answers_as_that_of_windows() {
    let t = Two::new("EDIT", 13, ES_AUTOHSCROLL, "first");
    t.state("from its window");
    t.text_to(0x0C, 0, "Hello, world");
    t.state("a text given");
    for (a, b) in [(2, 5), (5, 2), (0, -1), (-1, 0), (3, 100), (100, 200), (4, 4), (-1, 3), (3, -1)] {
        t.send(0xB1, a as u32 as usize, b);
        t.state(&format!("select {a} {b}"));
    }
    t.send(0xB1, 7, 12);
    t.typed("you");
    t.state("typed over the selection");
    t.send(0xC7, 0, 0);
    t.state("undone");
    t.send(0xC7, 0, 0);
    assert!(t.state("and done again").starts_with("\"Hello, you\""));
    t.send(0xCD, 0, 0);
    t.state("nothing to undo");
    t.send(0xB9, 0, 0);
    t.typed("\u{8}\u{8}");
    t.state("backspace comes as a character");
    for undo in [1, 0] {
        t.send(0xB9, 0, 0);
        t.send(0xB1, 0, 5);
        t.text_to(0xC2, undo, "Bye\u{e7}");
        t.state(&format!("replaced, undo {undo}"));
    }
    t.send(0xB1, 0, 2);
    t.send(0x303, 0, 0);
    t.state("cleared the selection");
    t.send(0x303, 0, 0);
    t.state("with nothing selected");
    t.send(0x304, 0, 0);
    t.state("undo by the other message");
    t.text_to(0x0C, 0, "");
    t.state("empty");
    t.send(0x87, 0, 0);
}

#[test]
fn an_edit_has_the_limits_of_that_of_windows() {
    let t = Two::new("EDIT", 13, ES_AUTOHSCROLL, "");
    t.send(0xC5, 3, 0);
    t.typed("abcd");
    t.state("typed over the limit");
    t.text_to(0x0C, 0, "longer than that");
    t.state("the program may put more");
    t.typed("x");
    t.state("and the user nothing");
    t.text_to(0x0C, 0, "ab");
    t.send(0xB1, 2, 2);
    t.text_to(0xC2, 1, "cdef");
    t.state("a text put in place of the selection");
    t.send(0xC5, 0, 0);
    t.state("no limit");
    t.send(0xCF, 1, 0);
    t.typed("z\u{8}");
    t.state("read only");
    t.send(0xCF, 0, 0);
    t.send(0xCC, '*' as usize, 0);
    t.typed("p");
    t.state("a password");
    t.send(0xCC, 0, 0);
    t.state("not any more");
}

#[test]
fn an_edit_follows_its_styles() {
    for (style, typed) in [(0x08, "aBc"), (0x10, "aBc"), (0x2000, "1a2"), (0x800, "abc"), (0x20, "abc")] {
        let t = Two::new("EDIT", 13, ES_AUTOHSCROLL | style, "Mixed 1");
        t.state(&format!("style {style:#x}"));
        t.typed(typed);
        t.state(&format!("typed with style {style:#x}"));
        t.text_to(0x0C, 0, "Mixed 2");
        t.state(&format!("given with style {style:#x}"));
        t.send(0xB1, 0, 1);
        t.text_to(0xC2, 1, "qQ");
        t.state(&format!("replaced with style {style:#x}"));
    }
}

/// The clipboard is of the user, so only what does not touch it is seen: with nothing selected there is nothing to copy.
#[test]
fn an_edit_without_a_selection_copies_nothing() {
    let t = Two::new("EDIT", 13, ES_AUTOHSCROLL, "abc");
    for message in [0x300, 0x301] {
        t.both(&format!("{message:#x}"), |h| unsafe { SendMessageW(h, message, 0, 0) }.min(0).to_string());
    }
    t.state("the same");
}

#[test]
fn places_in_an_edit_go_there_and_back() {
    let t = Two::new("EDIT", 13, ES_AUTOHSCROLL, "abcdef");
    let ask = |m: u32, w: usize, l: isize| unsafe { SendMessageW(t.ours, m, w, l) };
    let mut last = -1;
    for i in 0..6 {
        let p = ask(0xD6, i, 0);
        assert!(i16::try_from(p & 0xFFFF).unwrap() > last, "{i}: {p:#x}");
        last = p as i16;
        assert_eq!(ask(0xD7, 0, p + 1), i as isize);
    }
    t.both("after the last", |h| unsafe { SendMessageW(h, 0xD6, 6, 0) }.to_string());
}

#[test]
fn an_edit_of_ansi_takes_and_gives_ansi() {
    let t = Two::new("EDIT", 13, ES_AUTOHSCROLL, "");
    unsafe { set_procedure_a(t.ours, -4, procedure as *const () as isize) };
    assert_eq!(unsafe { IsWindowUnicode(t.ours) }, 0);
    // in the code page of the system, whatever it is, a text of ASCII is the same; one with an accent goes there and back
    unsafe {
        SendMessageA(t.ours, 0x0C, 0, c"plain".as_ptr() as isize);
        SendMessageA(t.ours, 0xB1, 5, 5);
        SendMessageA(t.ours, 0x102, 0x21, 1);
        SendMessageA(t.ours, 0xC2, 1, c"?!".as_ptr() as isize);
        let mut room = [0u8; 20];
        let n = SendMessageA(t.ours, 0x0D, 20, room.as_mut_ptr() as isize);
        assert_eq!(&room[..n as usize], b"plain!?!");
        // from a program of 16 bits, by the system
        SendMessageW(t.ours, 0x0C, 0, wide("a\u{e7}").as_ptr() as isize);
        let mut units = [0u16; 20];
        let n = SendMessageW(t.ours, 0x0D, 20, units.as_mut_ptr() as isize);
        assert_eq!(String::from_utf16_lossy(&units[..n as usize]), "a\u{e7}");
        SendMessageW(t.ours, 0x102, 0xE7, 1);
        let mut value = [0u16; 20];
        let n = uui_get_text(t.surface, t.component, 1, value.as_mut_ptr(), 20);
        assert_eq!(String::from_utf16_lossy(&value[..n as usize]), "\u{e7}a\u{e7}");
    }
}

fn check_state(t: &Two, what: &str) -> String {
    // each one has the keyboard when it is asked: a click on the other took it
    t.both(what, |h| unsafe { SetFocus(h); format!("{} {} {:#x}", SendMessageW(h, 0xF0, 0, 0), SendMessageW(h, 0xF2, 0, 0), GetWindowLongW(h, -16) & 0xFFFF) })
}

#[test]
fn a_check_box_answers_as_that_of_windows() {
    for style in [2, 3, 5, 6] {
        let t = Two::new("BUTTON", 4, style, "&Keep && go");
        t.both("its text", |h| unsafe {
            let mut room = [0u16; 40];
            let n = SendMessageW(h, 0x0D, 40, room.as_mut_ptr() as isize);
            format!("{:?} {}", String::from_utf16_lossy(&room[..n as usize]), SendMessageW(h, 0x0E, 0, 0))
        });
        for state in [0, 1, 2, 3, 0] {
            t.send(0xF1, state, 0);
            check_state(&t, &format!("style {style} set to {state}"));
        }
        for i in 0..4 {
            t.send(0xF5, 0, 0);
            check_state(&t, &format!("style {style}, click {i}"));
        }
        t.send(0x87, 0, 0);
    }
    // as Delphi has it: the style that does nothing, and the program that turns it when it is told
    let t = Two::new("BUTTON", 4, 5, "By hand");
    BY_HAND.set(true);
    for i in 0..3 {
        t.send(0xF5, 0, 0);
        check_state(&t, &format!("by hand {i}"));
        let mut now = -1;
        assert_eq!(unsafe { uui_get_int(t.surface, t.component, 34, &mut now) }, 0);
        assert_eq!(now, (i + 1) % 2, "the one that is drawn");
    }
    BY_HAND.set(false);
}

#[test]
fn a_press_on_a_check_box_is_told_once() {
    for (style, want) in [(3, [1, 0, 1]), (6, [1, 2, 0]), (5, [0, 0, 0])] {
        let t = Two::new("BUTTON", 4, style, "Press");
        for want in want {
            TOLD.take();
            for (m, w) in [(0x200, 0), (0x201, 1), (0x202, 0)] {
                unsafe { SendMessageW(t.ours, m, w, 20 << 16 | 10) };
            }
            let clicks = TOLD.take().into_iter().filter(|x| *x == (OUR_ID, 0)).count();
            let mut drawn = -1;
            unsafe { uui_get_int(t.surface, t.component, 34, &mut drawn) };
            assert_eq!((clicks, unsafe { SendMessageW(t.ours, 0xF0, 0, 0) }, drawn), (1, want as isize, want), "style {style}");
        }
    }
}

#[test]
fn a_button_answers_as_that_of_windows() {
    for style in [0, 1] {
        let t = Two::new("BUTTON", 1, style, "&Save");
        check_state(&t, "at first");
        t.send(0xF1, 1, 0);
        t.send(0xF5, 0, 0);
        t.send(0x87, 0, 0);
        for of in [1, 0] {
            t.send(0xF4, of, 1);
            t.send(0x87, 0, 0);
            check_state(&t, &format!("style {of}"));
            let mut default = -1;
            unsafe { uui_get_int(t.surface, t.component, 43, &mut default) };
            assert_eq!(default, of as i32);
        }
        // the style of the window changed, and nothing was sent
        unsafe {
            SetWindowLongW(t.ours, -16, GetWindowLongW(t.ours, -16) | 1);
            let mut default = -1;
            uui_get_int(t.surface, t.component, 43, &mut default);
            assert_eq!(default, 1);
            SetWindowLongW(t.ours, -16, GetWindowLongW(t.ours, -16) | 0x0800_0000);
            let mut enabled = -1;
            uui_get_int(t.surface, t.component, 32, &mut enabled);
            assert_eq!(enabled, 0);
            EnableWindow(t.ours, 1);
        }
        // the letter is told, and is not drawn
        let mut drawn = [0u16; 20];
        let n = unsafe { uui_get_text(t.surface, t.component, 1, drawn.as_mut_ptr(), 20) };
        assert_eq!(String::from_utf16_lossy(&drawn[..n as usize]), "Save");
        for on in [0, 1] {
            unsafe {
                EnableWindow(t.ours, on);
                let mut now = -1;
                uui_get_int(t.surface, t.component, 32, &mut now);
                assert_eq!(now, on);
            }
        }
    }
}

/// The system gives no mouse to a window that is disabled; a program may.
#[test]
fn a_press_sent_to_a_disabled_button() {
    let t = Two::new("BUTTON", 1, 0, "Off");
    for on in [1, 0, 1] {
        unsafe {
            EnableWindow(t.native, on);
            EnableWindow(t.ours, on);
        }
        let press = |h: Handle| unsafe {
            TOLD.take();
            for (m, w) in [(0x201, 1), (0x202, 0)] {
                SendMessageW(h, m, w, 20 << 16 | 20);
            }
            TOLD.take().len()
        };
        // a button of Windows acts even so, which nobody can do by hand: ours does not
        assert_eq!((press(t.native), press(t.ours)), (1, on as usize), "enabled {on}");
    }
}

/// One that starts disabled, or in another style than its text says, is so from the first paint.
#[test]
fn what_the_window_was_before_is_taken() {
    let t = Two::new("EDIT", 13, ES_AUTOHSCROLL | 0x800 | 0x0800_0000, "kept");
    let ask = |prop: u32| {
        let mut v = -1;
        unsafe { uui_get_int(t.surface, t.component, prop, &mut v) };
        v
    };
    assert_eq!((ask(32), ask(46)), (0, 1));
}
