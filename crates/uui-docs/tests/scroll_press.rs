// SPDX-License-Identifier: MPL-2.0

//! A press on the buttons and on the track of a scroll bar shows while it lasts, in the themes that have a look for it.

mod long;

use long::LONG;
use uui_core::*;
use uui_docs::{Choice, THEMES, make};
use uui_lists::List;
use uui_testkit::{Shot, assert_partial_repaint, shot_ui, ui};

const SIZE: (i32, i32) = (200, 220);

fn screen(theme: &str) -> (Ui, NodeId) {
    let style = THEMES.iter().position(|t| t.id == theme).unwrap();
    let look = || make(&Choice { style, frame: style, ..Choice::default() }).0;
    let mut ui = ui(look(), look(), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let items: Vec<uui_lists::ListItem> = (0..60).map(|i| format!("Row {i}").as_str().into()).collect();
    let id = ui.add(ui.root(), List::new(items).visible_rows(8));
    ui.layout();
    (ui, id)
}

/// Whether something in the bar, from one height to another, is not the same in both.
fn differs(a: &Shot, b: &Shot, r: Rect) -> bool {
    (r[1]..r[3]).any(|y| (r[0]..r[2]).any(|x| a.at(x, y) != b.at(x, y)))
}

#[test]
fn a_press_on_the_bar_shows_while_it_lasts() {
    for (theme, buttons, track) in [("w9x", true, true), ("w311", true, true), ("w10", true, true), ("xp-like", true, true), ("7-like", true, true), ("material", false, true), ("macos", false, false), ("winui", false, false), ("ios", false, false)] {
        let (mut ui, id) = screen(theme);
        let r = ui.rect(id);
        let x = r[2] - 7;
        // the pointer is there already: only the press changes
        let press = |ui: &mut Ui, y: i32, part: Rect| {
            ui.pointer_move(x, y);
            let before = shot_ui(ui, SIZE);
            ui.pointer_down(x, y, 1, Button::Main, Mods::default());
            assert_partial_repaint(ui, SIZE);
            let held = shot_ui(ui, SIZE);
            ui.pointer_up(x, y);
            assert_partial_repaint(ui, SIZE);
            let after = shot_ui(ui, SIZE);
            assert!(!differs(&before, &after, part), "{theme}: it ends");
            differs(&before, &held, part)
        };
        let bar = |from: i32, to: i32| [r[2] - 14, from, r[2] - 3, to];
        if buttons {
            // at the start of the list that of the start moves nothing, and shows all the same
            assert!(press(&mut ui, r[3] - 8, bar(r[3] - 14, r[3] - 3)), "{theme}: the button at the end");
            assert!(press(&mut ui, r[1] + 8, bar(r[1] + 3, r[1] + 14)), "{theme}: the button at the start");
        }
        // far below the thumb, and below where it goes
        let low = press(&mut ui, r[3] - 40, bar(r[3] - 48, r[3] - 24));
        assert_eq!(low, track, "{theme}: the track");
    }
}

#[test]
fn only_the_stretch_that_is_held_shows() {
    let (mut ui, id) = screen("w9x");
    let r = ui.rect(id);
    // to the middle
    ui.wheel(r[0] + 20, r[1] + 20, 26 * ui.env.row(Size::Row, TextRole::Body));
    let x = r[2] - 7;
    ui.pointer_move(x, r[3] - 26);
    let before = shot_ui(&mut ui, SIZE);
    ui.pointer_down(x, r[3] - 26, 1, Button::Main, Mods::default());
    let held = shot_ui(&mut ui, SIZE);
    let near = |from: i32| [r[2] - 14, from, r[2] - 3, from + 6];
    assert!(differs(&before, &held, near(r[3] - 28)) && !differs(&before, &held, near(r[1] + 24)));
    // one that ends in another way
    ui.set_enabled(id, false);
    ui.set_enabled(id, true);
    ui.pointer_move(r[0] + 20, r[1] + 30);
    let after = shot_ui(&mut ui, SIZE);
    assert!(!differs(&before, &after, near(r[3] - 28)));
}

fn long(id: &str) -> Ui {
    let style = THEMES.iter().position(|t| t.id == "w9x").unwrap();
    let look = || make(&Choice { style, frame: style, ..Choice::default() }).0;
    let e = LONG.iter().find(|e| e.id == id).unwrap();
    let mut ui = ui(look(), look(), e.size, Flex::column().pad(8).gap(8).align(Align::Stretch));
    let root = ui.root();
    let _ = (e.build)(&mut ui, root);
    ui.layout();
    ui
}

/// Every component that scrolls: a button that is held goes on to the end, and the track until the thumb is under the pointer.
#[test]
fn what_is_held_goes_on_in_every_component() {
    let mut tried = 0;
    for (id, size) in LONG.iter().map(|e| (e.id, e.size)) {
        // the list of a select, that of a combo box and a menu
        for opens in 0..if id == "long_drops" { 3 } else { 1 } {
            let start = || {
                let mut ui = long(id);
                let mut x = if id == "long_text_area" { size.0 - 20 } else { size.0 - 18 };
                if id == "long_drops" {
                    let from = ui.children(ui.root())[opens];
                    // on the mark at its end
                    let r = ui.rect(from);
                    ui.pointer_down(r[2] - 8, (r[1] + r[3]) / 2, 1, Button::Main, Mods::default());
                    ui.pointer_up(r[2] - 8, (r[1] + r[3]) / 2);
                    ui.layout();
                    x = ui.rect(ui.owned_layer(from).unwrap())[2] - 10;
                }
                shot_ui(&mut ui, size);
                (ui, x)
            };
            // where the button at the end is: a click there scrolls
            let scrolls = |y: i32| {
                let (mut ui, x) = start();
                ui.pointer_move(x, y);
                let before = shot_ui(&mut ui, size);
                ui.pointer_down(x, y, 1, Button::Main, Mods::default());
                let repeats = ui.next_wake() == Some(400);
                ui.pointer_up(x, y);
                // more than the look of the pointer there: the far side
                let after = shot_ui(&mut ui, size);
                repeats && differs(&before, &after, [30, 30, x - 40, size.1 - 30])
            };
            let y = (40..size.1 - 8).rev().step_by(4).find(|y| scrolls(*y)).unwrap_or_else(|| panic!("{id} {opens}: no bar"));
            let (mut ui, x) = start();
            ui.tick(1000);
            ui.pointer_move(x, y);
            ui.pointer_down(x, y, 1, Button::Main, Mods::default());
            let first = shot_ui(&mut ui, size);
            let rows = [30, 30, x - 40, size.1 - 30];
            ui.tick(1399);
            assert!(!differs(&first, &shot_ui(&mut ui, size), rows), "{id} {opens}: it waits");
            let (mut last, mut now, mut moves) = (first, 1400, 0);
            // it asks for each step, until there is no other; a caret goes on
            for turn in 0.. {
                if ui.next_wake().is_none_or(|w| w > now) {
                    break;
                }
                assert!(turn < 400, "{id} {opens}: it never rests");
                ui.tick(now);
                assert_partial_repaint(&mut ui, size);
                let shot = shot_ui(&mut ui, size);
                let moved = differs(&last, &shot, rows);
                assert!(moved || turn > 0, "{id} {opens}: it goes on");
                moves += i32::from(moved);
                (last, now) = (shot, now + 60);
            }
            assert!(moves > 2, "{id} {opens}: {moves}");
            ui.pointer_up(x, y);
            // it was the end: another click moves nothing
            ui.pointer_down(x, y, 1, Button::Main, Mods::default());
            ui.pointer_up(x, y);
            ui.tick(now + 1000);
            assert!(!differs(&last, &shot_ui(&mut ui, size), rows), "{id} {opens}: it ended");
            tried += 1;
        }
    }
    assert_eq!(tried, LONG.len() + 2);
}

/// The text of the row at the top, by where the list is: a row is as high as any other.
fn top(ui: &mut Ui, id: NodeId) -> i32 {
    let r = ui.rect(id);
    (0..60).find(|i| ui.access().iter().any(|n| n.access.name == format!("Row {i}") && n.rect[3] > r[1] + 2)).unwrap()
}

#[test]
fn it_stops_where_the_pointer_is_and_when_it_leaves() {
    for theme in ["w9x", "winui", "material"] {
        let (mut ui, id) = screen(theme);
        let r = ui.rect(id);
        let (x, middle) = (r[2] - 7, (r[1] + r[3]) / 2);
        let mut clock = 0;
        let mut run = |ui: &mut Ui, time: i32| {
            for _ in 0..time / 20 {
                clock += 20;
                ui.tick(clock as u32);
                shot_ui(ui, SIZE);
            }
        };
        run(&mut ui, 100);
        ui.pointer_move(x, middle);
        ui.pointer_down(x, middle, 1, Button::Main, Mods::default());
        run(&mut ui, 4000);
        let there = top(&mut ui, id);
        assert!((15..40).contains(&there), "{theme}: {there}");
        // it goes on with the pointer, on the same side only
        ui.pointer_move(x, r[1] + 30);
        run(&mut ui, 600);
        assert_eq!(top(&mut ui, id), there, "{theme}: not back");
        ui.pointer_move(r[0] + 20, r[3] - 30);
        run(&mut ui, 600);
        assert_eq!(top(&mut ui, id), there, "{theme}: out of the bar");
        ui.pointer_move(x, r[3] - 26);
        run(&mut ui, 2000);
        let low = top(&mut ui, id);
        assert!(low > there, "{theme}: further");
        ui.pointer_up(x, r[3] - 26);
        run(&mut ui, 1000);
        assert_eq!(top(&mut ui, id), low, "{theme}");
        // the thumb alone repeats nothing, and a press that ends in another way neither
        ui.pointer_move(x, r[1] + 26);
        ui.pointer_down(x, r[1] + 26, 1, Button::Main, Mods::default());
        ui.set_enabled(id, false);
        ui.set_enabled(id, true);
        run(&mut ui, 300);
        let now = top(&mut ui, id);
        run(&mut ui, 2000);
        assert_eq!(top(&mut ui, id), now, "{theme}: cancelled");
    }
}
