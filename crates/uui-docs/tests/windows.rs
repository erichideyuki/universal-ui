// SPDX-License-Identifier: MPL-2.0

//! The window examples in a narrow window, and marks against what is behind
//! them, in every theme.

use uui_controls::Icon;
use uui_core::{Button, Env, Flex, Mods, Rgb, Role, Scale, Size, Ui};
use uui_docs::{Choice, EXAMPLES, Stage, THEMES, make};
use uui_navigation::{NavItem, SideBar};
use uui_testkit::{BlockText, shot_ui};

fn has_list(s: &mut Stage) -> bool {
    s.describe().iter().any(|n| n.access.role == Role::List)
}

fn click(s: &mut Stage, name: &str) {
    let r = s.describe().iter().find(|n| n.access.name == name).unwrap_or_else(|| panic!("no {name}")).rect;
    let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    s.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    s.ui.pointer_up(x, y);
    s.pump();
}

/// What is chosen in the list shows, and there is a way back to the list.
#[test]
fn a_narrow_window_reaches_every_pane() {
    for (id, row, text) in [("window_notes", "Budget", "Travel is over"), ("window_cards", "Bruno Reis", "The place by the river")] {
        let example = EXAMPLES.iter().find(|e| e.id == id).expect("the example");
        for (style, theme) in THEMES.iter().enumerate() {
            let mut s = Stage::new(example, &Choice { style, frame: style, ..Choice::default() }, 440, 500);
            s.pump();
            for _ in 0..2 {
                assert!(!has_list(&mut s), "{id} {}", theme.id);
                click(&mut s, "Back");
                assert!(has_list(&mut s), "{id} {}", theme.id);
                click(&mut s, row);
                assert!(s.describe().iter().any(|n| n.access.name.starts_with(text)), "{id} {}", theme.id);
            }
        }
    }
}

/// Contrast ratio of WCAG 2.1, of two colours.
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let light = |c: Rgb| {
        let part = |shift: u32| {
            let v = f64::from(c >> shift & 0xFF) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The mark of an item that folds shows on the item, chosen or not (3 to 1, as
/// WCAG 2.1 asks of what is not text).
#[test]
fn the_fold_mark_of_a_side_bar_shows_in_every_state() {
    let size = (480, 200);
    let mut poor = Vec::new();
    for (style, theme) in THEMES.iter().enumerate() {
        for (dark, chosen, open) in (0..8).map(|i| (i & 1 != 0, i & 2 != 0, i & 4 != 0)) {
            let scale = Scale::ratio(2, 1);
            let (controls, frame) = make(&Choice { style, frame: style, dark, scale, ..Choice::default() });
            let mut ui = Ui::new(Env::new(controls, frame, Box::<BlockText>::default()), Flex::column());
            ui.set_scale(scale);
            let items = vec![NavItem::new(Icon::Folder, "Work").expanded(open), NavItem::new(Icon::Folder, "Notes").level(1), NavItem::new(Icon::Star, "Other")];
            let root = ui.root();
            ui.add(root, SideBar::new("Folders", items).expanded().selected(if chosen { 0 } else { 2 }));
            let shot = shot_ui(&mut ui, size);
            let r = ui.access().into_iter().find(|n| n.access.name == "Work").expect("the item").rect;
            let from = r[0] + ui.env.size(Size::Gap);
            let mark = [from, r[1] + 4, from + ui.env.size(Size::SideIndent), r[3] - 4];
            // the face, between the label and the end
            let face = shot.at(r[2] - 40, (r[1] + r[3]) / 2);
            let best = (mark[1]..mark[3]).flat_map(|y| (mark[0]..mark[2]).map(move |x| (x, y))).map(|(x, y)| contrast(shot.at(x, y), face)).fold(1.0, f64::max);
            if best < 3.0 {
                poor.push(format!("{} dark {dark}, chosen {chosen}, open {open}: {best:.1}", theme.id));
            }
        }
    }
    assert!(poor.is_empty(), "{}", poor.join("\n"));
}

/// The cards of the folders stand on the card of the pane, and each still shows
/// there: its face or its line, against the page around it.
#[test]
fn a_card_on_a_card_shows_in_every_theme() {
    let example = EXAMPLES.iter().find(|e| e.id == "window_files").expect("the example");
    let mut poor = Vec::new();
    for (style, theme) in THEMES.iter().enumerate() {
        for dark in [false, true] {
            let size = (900, 700);
            let mut s = Stage::new(example, &Choice { style, frame: style, dark, ..Choice::default() }, size.0, size.1);
            s.pump();
            let cards = ["Seeds", "Plans", "Photos", "Receipts"].map(|name| {
                s.describe().iter().find(|n| n.access.name == name && n.access.role == Role::Button).unwrap_or_else(|| panic!("no {name} in {}", theme.id)).rect
            });
            let shot = shot_ui(&mut s.ui, size);
            for r in cards {
                let y = (r[1] + r[3]) / 2;
                let page = shot.at(r[0] - 6, y);
                // the four sides, up to where the text begins
                let across = |from: i32, step: i32| (0..5).map(|i| contrast(shot.at(from + i * step, y), page)).fold(1.0, f64::max);
                let best = across(r[0], 1).min(across(r[2] - 1, -1));
                if best < 1.05 {
                    poor.push(format!("{} dark {dark}: {best:.2}", theme.id));
                }
            }
        }
    }
    assert!(poor.is_empty(), "{}", poor.join("\n"));
}
