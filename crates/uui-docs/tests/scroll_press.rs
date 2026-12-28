// SPDX-License-Identifier: MPL-2.0

//! A press on the buttons and on the track of a scroll bar shows while it lasts, in the themes that have a look for it.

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
