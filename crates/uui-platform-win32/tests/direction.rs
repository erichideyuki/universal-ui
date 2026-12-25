// SPDX-License-Identifier: MPL-2.0

//! The side a window starts from. The windows are out of every screen and never active.

#![cfg(windows)]

use std::cell::{Cell, RefCell};
use std::ptr::null;

use uui_core::{Anchor, Direction, Event, EventCx, Extent, Layer, Measure, Paint, Rect, Scale, Ui, Widget};
use uui_platform_win32::{Content, Options, Surface};
use uui_testkit::Plain;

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
    fn GetWindowLongW(hwnd: Handle, what: i32) -> i32;
    fn SetWindowLongW(hwnd: Handle, what: i32, value: i32) -> i32;
    fn GetWindowRect(hwnd: Handle, r: *mut Rect) -> i32;
    fn SetProcessDefaultLayout(layout: u32) -> i32;
}

const EXSTYLE: i32 = -20;
const MIRRORED: u32 = 0x0040_0000;
const SIZE: (i32, i32) = (200, 100);

thread_local! {
    static SURFACE: RefCell<Option<Surface>> = const { RefCell::new(None) };
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    let surface = SURFACE.with(|s| s.try_borrow().ok().and_then(|s| s.clone())).filter(|s| s.handle() == hwnd);
    // SAFETY: the parameters as they came.
    surface.and_then(|s| s.message(hwnd, message, w, l)).unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, message, w, l) })
}

fn window(parent: Handle, extended: u32) -> Handle {
    let name: Vec<u16> = "UniversalUiDirection\0".encode_utf16().collect();
    let (style, extended, x) = if parent == 0 { (0x9000_0000, extended | 0x0800_0080, -9000) } else { (0x5000_0000, extended, 0) };
    // SAFETY: a class and a window of this thread, whose strings live until after the calls.
    let hwnd = unsafe {
        RegisterClassW(&Class { style: 0, procedure, extra: [0; 2], handles: [0; 4], names: [null(), name.as_ptr()] });
        CreateWindowExW(extended, name.as_ptr(), null(), style, x, if parent == 0 { -8000 } else { 0 }, SIZE.0, SIZE.1, parent, 0, 0, null())
    };
    assert_ne!(hwnd, 0);
    hwnd
}

fn is_mirrored(hwnd: Handle) -> bool {
    // SAFETY: only asks.
    unsafe { GetWindowLongW(hwnd, EXSTYLE) as u32 & MIRRORED != 0 }
}

/// Red in the first 40 pixels from the start; it notes the press.
struct Start;

thread_local! {
    static PRESS: Cell<i32> = const { Cell::new(-1) };
}

impl Widget for Start {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 30)
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if let Event::Down { x, .. } = event {
            PRESS.set(x - cx.rect[0]);
        }
        false
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        cx.target.fill([r[0], r[1], r[0] + 40, r[3]], 0x00FF_0000);
    }
}

struct Tree(Ui);

impl Content for Tree {
    fn ui(&mut self) -> &mut Ui {
        &mut self.0
    }
}

fn attach(hwnd: Handle, direction: Direction) -> Surface {
    let style = || Box::new(Plain::default());
    let content = Tree(uui_testkit::ui(style(), style(), SIZE, Start));
    let s = Surface::attach(hwnd, Box::new(content), Options { child: true, quiet: true, scale: Some(Scale::ONE), direction, ..Options::default() });
    SURFACE.set(Some(s.clone()));
    s
}

/// It starts from the right, and nothing is left for the system to turn over.
fn check(s: &Surface, rtl: bool) {
    assert_eq!(s.read(|c| c.ui().is_rtl()), Some(rtl));
    assert!(!is_mirrored(s.handle()));
    let red = |x| s.pixel(x, 10) == Some(0x00FF_0000);
    assert_eq!((red(5), red(SIZE.0 - 6)), (!rtl, rtl));
}

fn end(s: Surface) {
    SURFACE.set(None);
    s.detach();
    // SAFETY: ours.
    unsafe { DestroyWindow(s.handle()) };
}

/// One after the other: the default of the process is of all its windows.
#[test]
fn a_window_starts_from_the_side_it_says() {
    a_mirrored_window_is_turned_over_once();
    a_control_in_a_mirrored_form_has_its_mouse_and_its_popups_in_place();
}

fn a_mirrored_window_is_turned_over_once() {
    let s = attach(window(0, 0), Direction::Auto);
    check(&s, false);
    // SAFETY: a style of our window, as a program sets it.
    let set = |bits: u32| unsafe { SetWindowLongW(s.handle(), EXSTYLE, (GetWindowLongW(s.handle(), EXSTYLE) as u32 | bits) as i32) };
    set(MIRRORED);
    check(&s, true);
    // another style says nothing of the side
    set(0x10);
    check(&s, true);
    s.change(|c| c.ui().set_direction(Direction::Ltr));
    check(&s, false);
    end(s);

    let s = attach(window(0, MIRRORED), Direction::Auto);
    check(&s, true);
    end(s);
    // what the program says is worth more
    let s = attach(window(0, MIRRORED), Direction::Ltr);
    check(&s, false);
    end(s);
    let s = attach(window(0, 0), Direction::Rtl);
    check(&s, true);
    end(s);
}

fn a_control_in_a_mirrored_form_has_its_mouse_and_its_popups_in_place() {
    let form = window(0, MIRRORED);
    let control = window(form, 0);
    assert!(is_mirrored(control), "it has it from the form");
    // SAFETY: for the windows of this process made from here on, `LAYOUT_RTL`: the popup too.
    unsafe { SetProcessDefaultLayout(1) };
    let s = attach(control, Direction::Auto);
    check(&s, true);
    // the last pixel at the right is the first of the tree
    // SAFETY: a message to our window.
    unsafe { SendMessageW(control, 0x201, 0, 10 << 16 | (SIZE.0 as isize - 1)) };
    assert_eq!(PRESS.get(), 0);
    s.input(|c| c.ui().open_layer(Box::new(Start), Layer { anchor: Anchor::Below { r: [130, 10, 190, 20], match_width: false }, modal: false, light: true, takes_focus: false }, None));
    let popups = s.popups();
    assert_eq!(popups.len(), 1);
    assert!(!is_mirrored(popups[0]));
    let place = |hwnd| {
        let mut r = [0; 4];
        // SAFETY: writes one rectangle.
        unsafe { GetWindowRect(hwnd, &mut r) };
        r
    };
    let (popup, own) = (place(popups[0]), place(control));
    let told = s.read(|c| c.ui().popups()[0].rect).unwrap();
    assert_eq!([popup[0] - own[0], popup[2] - own[0]], [told[0], told[2]]);
    // under its anchor, from the right side
    assert!((told[2] - 190).abs() <= 8 && told[0] >= 110, "{told:?}");
    // SAFETY: as above.
    unsafe { SetProcessDefaultLayout(0) };
    end(s);
    // SAFETY: ours.
    unsafe { DestroyWindow(form) };
}
