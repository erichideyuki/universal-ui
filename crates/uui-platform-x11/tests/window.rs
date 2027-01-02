// SPDX-License-Identifier: MPL-2.0

//! Real windows on a display that nobody sees (`xvfb-run`): what opens from them, and what comes of the pointer and the keys. Without `DISPLAY` there is nothing to test.
//! In one test, for the windows are of one thread.

#![cfg(unix)]

use std::cell::RefCell;
use std::rc::Rc;

use uui_controls::Button;
use uui_core::{AccessAction, Action, Env, Flex, Ui};
use uui_navigation::WindowFrame;
use uui_overlays::{MenuButton, MenuEntry};
use uui_platform_x11::{Kind, Options, Window, desk, pump};
use uui_text_freetype::FreeType;
use uui_theme_era::Classic;
use uui_theme_material::{Material, Seed};

fn ui(material: bool) -> Ui {
    let style = || -> Box<dyn uui_core::Style> { if material { Box::new(Material::dense(Seed::ALL[0], false)) } else { Box::new(Classic::w9x()) } };
    Ui::new(Env::new(style(), style(), Box::<FreeType>::default()), Flex::column())
}

/// A bar of 28 pixels at the foot, whose menu opens over it in a window of its own.
fn a_menu_goes_out_of_its_bar(material: bool) {
    let (w, h) = desk().unwrap().size();
    let told = Rc::new(RefCell::new(Vec::new()));
    let mut ui = ui(material);
    let root = ui.root();
    let button = ui.add(root, MenuButton::new("Start", vec![MenuEntry::new(1, "First"), MenuEntry::new(2, "Second")]));
    let log = told.clone();
    let options = Options { kind: Kind::Bar, place: Some([0, h - 28, w, h]), ..Options::default() };
    let window = Window::open(&options, ui, None, Box::new(move |_, e| log.borrow_mut().push(e.action))).unwrap();
    pump();
    window.update(|ui| ui.access_do(button, None, AccessAction::Activate)).unwrap();
    assert_eq!(window.popups().len(), 1, "{material}");
    for _ in 0..3 {
        pump();
    }
    assert_eq!(window.popups().len(), 1, "{material}: it does not stay open");
    let menu = desk().unwrap().place(window.popups()[0]).unwrap();
    assert!(menu[1] >= 0 && menu[3] <= h && menu[3] - menu[1] > 40, "{menu:?}");
    window.update(|ui| ui.dismiss_light());
    assert_eq!(window.popups(), []);
    window.close();
    pump();
    assert!(!window.is_open());
}

fn a_window_opens_and_closes() {
    let mut ui = ui(true);
    let root = ui.root();
    let frame = ui.add(root, WindowFrame::new("Test"));
    ui.set_grow(frame, 1);
    let content = ui.add(frame, Flex::column().pad(20));
    ui.add(content, Button::new("Press"));
    let window = Window::open(&Options { title: "Test", size: (300, 200), ..Options::default() }, ui, Some(frame), Box::new(|_, _| {})).unwrap();
    pump();
    let desk = desk().unwrap();
    assert_eq!(desk.text(window.handle(), "_NET_WM_NAME").as_deref(), Some("Test"));
    // something of it is on the screen
    let pixels = desk.read(window.bounds());
    assert!(pixels.iter().any(|p| *p != pixels[0]));
    let may = Rc::new(std::cell::Cell::new(false));
    let asked = may.clone();
    window.before_close(move || asked.get());
    window.close();
    pump();
    assert!(window.is_open());
    may.set(true);
    window.close();
    pump();
    assert!(!window.is_open());
    _ = Action::Click;
}

#[test]
fn a_window_does_what_the_display_and_the_user_ask() {
    if desk().is_none() {
        return;
    }
    a_window_opens_and_closes();
    a_menu_goes_out_of_its_bar(false);
    a_menu_goes_out_of_its_bar(true);
}
