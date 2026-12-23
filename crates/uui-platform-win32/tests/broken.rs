// SPDX-License-Identifier: MPL-2.0

//! What is left of a surface after a component panics. The window is out of the
//! screen and never active.

#![cfg(windows)]

use std::cell::Cell;
use std::ptr::null;
use std::rc::Rc;

use uui_core::{Anchor, Extent, Layer, Measure, Scale, Ui, Widget};
use uui_platform_win32::{Content, Options, Surface};
use uui_testkit::Plain;

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowExW(extended: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, instance: isize, data: *const u8) -> isize;
    fn DestroyWindow(hwnd: isize) -> i32;
    fn IsWindow(hwnd: isize) -> i32;
}

struct Block;

impl Widget for Block {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (40, 40)
    }
}

struct Fails {
    ui: Ui,
    now: bool,
    alive: Rc<Cell<bool>>,
}

impl Content for Fails {
    fn ui(&mut self) -> &mut Ui {
        &mut self.ui
    }

    fn pump(&mut self) {
        assert!(!self.now, "a component failed");
    }
}

impl Drop for Fails {
    fn drop(&mut self) {
        self.alive.set(false);
    }
}

#[test]
fn a_panic_leaves_nothing_on_the_screen() {
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    // SAFETY: a window of this thread, WS_POPUP, never active.
    let hwnd = unsafe { CreateWindowExW(0x0800_0080, class.as_ptr(), null(), 0x8000_0000, -9000, -8000, 200, 100, 0, 0, 0, null()) };
    let alive = Rc::new(Cell::new(true));
    let style = || Box::new(Plain::default());
    let content = Fails { ui: uui_testkit::ui(style(), style(), (200, 100), Block), now: false, alive: alive.clone() };
    let options = Options { child: true, quiet: true, scale: Some(Scale::ratio(1, 1)), ..Options::default() };
    let surface = Surface::attach(hwnd, Box::new(content), options);
    surface.input(|c| c.ui().open_layer(Box::new(Block), Layer { anchor: Anchor::Below { r: [10, 10, 50, 20], match_width: false }, modal: false, light: true, takes_focus: false }, None));
    let popup = surface.popups()[0];
    // SAFETY: only asks.
    let there = || unsafe { IsWindow(popup) } != 0;
    assert!(there());
    surface.input(|c| {
        let c: &mut dyn std::any::Any = c;
        c.downcast_mut::<Fails>().unwrap().now = true;
    });
    assert!(surface.is_broken());
    assert!(!there(), "the popup went with it");
    // WM_DESTROY changes nothing any more
    assert_eq!(surface.message(hwnd, 2, 0, 0), None);
    drop(surface);
    assert!(!alive.get(), "and the tree with the surface");
    // SAFETY: ours.
    unsafe { DestroyWindow(hwnd) };
}
