// SPDX-License-Identifier: MPL-2.0

//! The numbers of the page.

use uui_controls::{Button, CheckBox};
use uui_core::{AccessAction, Checked, Cursor, Flex, Key, Mods, Ui};
use uui_platform_web::input::{action, cursor, key, mods, pointer, press, wake};
use uui_testkit::Plain;

fn tree() -> Ui {
    let style = || Box::new(Plain::default());
    let mut ui = uui_testkit::ui(style(), style(), (300, 200), Flex::column());
    let root = ui.root();
    ui.add(root, CheckBox::new("On"));
    ui.add(root, Button::new("Go"));
    ui
}

#[test]
fn the_codes_are_those_of_the_script() {
    let named = [
        Key::Enter, Key::Space, Key::Escape, Key::Tab, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::PageUp, Key::PageDown,
        Key::Backspace, Key::Delete,
    ];
    assert!((0..).zip(named).all(|(code, k)| key(code) == Some(k)));
    assert_eq!([101, 112, 1115].map(key), [Some(Key::Function(1)), Some(Key::Function(12)), Some(Key::Letter('s'))]);
    assert_eq!([14, 100, 113, 999].map(key), [None; 4]);
    // half of a character of two units is no letter
    assert_eq!(key(1000 + 0xD800), Some(Key::Letter(' ')));
    assert_eq!(mods(0b1010), Mods { ctrl: true, meta: true, ..Mods::default() });
    assert_eq!(mods(0b0101), Mods { shift: true, alt: true, ..Mods::default() });
    let shapes = [Cursor::Arrow, Cursor::Hand, Cursor::Text, Cursor::SizeHorizontal, Cursor::SizeVertical, Cursor::SizeDown, Cursor::SizeUp, Cursor::Move];
    assert!((0..).zip(shapes).all(|(n, shape)| cursor(shape) == n));
    let actions = [
        AccessAction::Focus, AccessAction::Activate, AccessAction::Increase, AccessAction::Decrease, AccessAction::SetValue(-4), AccessAction::Expand,
        AccessAction::Collapse, AccessAction::Reveal,
    ];
    assert!((0..).zip(actions).all(|(n, a)| action(n, -4) == a));
}

#[test]
fn a_key_says_whether_it_was_used() {
    let mut ui = tree();
    // in, to the button, and out to the page; and back
    assert_eq!([0, 0, 0].map(|m| press(&mut ui, 3, m)), [1, 1, 0]);
    ui.focus_on(None);
    assert_eq!([1, 1, 1].map(|m| press(&mut ui, 3, m)), [1, 1, 0]);
    ui.focus_on(None);
    assert_eq!(press(&mut ui, 3, 0), 1);
    // the space turned it over, and is still to be typed; with Ctrl it is not text
    assert_eq!(press(&mut ui, 1, 0), 2);
    assert!(press(&mut ui, 1, 2) < 2);
    assert_eq!(press(&mut ui, 14, 0), 0);
}

#[test]
fn the_pointer_presses() {
    let mut ui = tree();
    let r = ui.access().into_iter().find(|n| n.access.checked.is_some()).unwrap().rect;
    let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    let checked = |ui: &mut Ui| ui.access().into_iter().find_map(|n| n.access.checked);
    for kind in [0, 1, 2] {
        pointer(&mut ui, kind, x, y, 1, 0);
    }
    assert_eq!(checked(&mut ui), Some(Checked::On));
    // the other button, and one that left
    for kind in [4, 2, 3] {
        pointer(&mut ui, kind, x, y, 1, 0);
    }
    assert_eq!(checked(&mut ui), Some(Checked::On));
}

#[test]
fn a_still_tree_does_not_wake() {
    let mut ui = tree();
    ui.set_system_motion(false);
    ui.access();
    assert_eq!(wake(&ui), -1);
}
