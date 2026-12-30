// SPDX-License-Identifier: MPL-2.0

//! The palette of colours and the picker of any colour, through the tree.

use std::rc::Rc;

use uui_controls::{Button, Label};
use uui_core::*;
use uui_overlays::{ButtonRole, Dialog, MenuEntry, MenuPopup, Popover};
use uui_pickers::*;
use uui_testkit::marks::SCALES;
use uui_testkit::{Lively, Plain, Twins, assert_accessible, assert_partial_repaint, press, shot, shot_ui};

const SIZE: (i32, i32) = (420, 420);
const THEME: [(&str, Rgb); 3] = [("Paper", 0xFFFFFF), ("Ink", 0x000000), ("Sea", 0x2F6DB5)];

fn window() -> Ui {
    let mut ui = uui_testkit::ui(Box::<Plain>::default(), Box::<Plain>::default(), SIZE, Flex::column().pad(8).gap(8).align(Align::Start));
    ui.layout();
    ui
}

fn events(ui: &mut Ui) -> Vec<(NodeId, Action)> {
    core::iter::from_fn(|| ui.poll()).map(|e| (e.source, e.action)).collect()
}

fn picked(ui: &mut Ui) -> Vec<Picked> {
    events(ui).into_iter().map(|(_, a)| if let Action::Command(c) = a { Picked::of(50, c).unwrap() } else { panic!("{a:?}") }).collect()
}

fn press_at(ui: &mut Ui, (x, y): (i32, i32)) {
    ui.pointer_move(x, y);
    ui.pointer_down(x, y, 1, uui_core::Button::Main, Mods::default());
    ui.pointer_up(x, y);
}

fn middle(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn named(ui: &mut Ui, name: &str) -> AccessNode {
    ui.access().into_iter().find(|n| n.access.name == name).unwrap_or_else(|| panic!("no {name}"))
}

/// Two entries of text; three colours with their shades; six colours in rows of four.
fn palette() -> Palette {
    Palette::new("Colour of the text")
        .commands(50)
        .automatic("Automatic")
        .shaded("Theme", THEME)
        .columns(4)
        .section("Standard", STANDARD_COLORS.into_iter().take(6))
        .more("More colours…")
}

/// The palette, with the focus shown.
fn one(palette: Palette) -> (Ui, NodeId) {
    let mut ui = window();
    let id = ui.add(ui.root(), palette);
    ui.focus_on(Some(id));
    press(&mut ui, Key::PageUp);
    (ui, id)
}

/// The name of what the keyboard is on.
fn current(ui: &mut Ui) -> String {
    assert_accessible(ui);
    ui.access().into_iter().find(|n| n.focused && n.item.is_some()).unwrap().access.name
}

#[test]
fn commands_tell_what_was_chosen_apart() {
    for first in [0, 50, 0x0200_0000] {
        for picked in [Picked::Color(0), Picked::Color(0xFFFFFF), Picked::Automatic, Picked::More] {
            assert_eq!(Picked::of(first, picked.command(first)), Some(picked));
            assert!(picked.command(first) < first + Picked::COMMANDS);
        }
        assert_eq!(Picked::of(first, first + Picked::COMMANDS), None);
    }
    assert_eq!(Picked::of(50, 49), None);
}

#[test]
fn the_arrows_go_across_the_sections() {
    let (mut ui, id) = one(palette());
    assert_eq!(ui.tab_order(), [id]);
    assert_eq!(current(&mut ui), "Automatic");
    let walk = |ui: &mut Ui, keys: &[(Key, &str)]| {
        for (key, name) in keys {
            assert!(press(ui, *key));
            assert_eq!(current(ui), *name, "after {key:?}");
        }
    };
    walk(&mut ui, &[(Key::Up, "Automatic"), (Key::Left, "Automatic"), (Key::Down, "Paper"), (Key::End, "Sea"), (Key::Down, "Sea #CCDBED"), (Key::Left, "Ink #B3B3B3")]);
    walk(&mut ui, &[(Key::End, "Sea #CCDBED"), (Key::Right, "Paper #D9D9D9")]);
    // the column is kept through a shorter row and the text at the end
    walk(&mut ui, &[(Key::Home, "Paper #D9D9D9"), (Key::Up, "Paper #F2F2F2"), (Key::Up, "Paper"), (Key::End, "Sea")]);
    for _ in 0..5 {
        press(&mut ui, Key::Down);
    }
    walk(&mut ui, &[(Key::Down, "Yellow"), (Key::Right, "Lime"), (Key::Down, "Teal"), (Key::Down, "More colours…"), (Key::Down, "More colours…"), (Key::Right, "More colours…")]);
    walk(&mut ui, &[(Key::Up, "Teal"), (Key::Up, "Lime")]);
    ui.key(Key::Home, Mods { ctrl: true, ..Mods::default() });
    assert_eq!(current(&mut ui), "Automatic");
    ui.key(Key::End, Mods { ctrl: true, ..Mods::default() });
    assert_eq!(current(&mut ui), "More colours…");
    assert!(events(&mut ui).is_empty(), "to go is not to choose");
    assert!(!press(&mut ui, Key::Escape));
}

#[test]
fn it_tells_what_is_chosen_by_hand_and_by_keyboard() {
    let (mut ui, id) = one(palette());
    press(&mut ui, Key::Enter);
    assert_eq!(picked(&mut ui), [Picked::Automatic]);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Space);
    assert_eq!(picked(&mut ui), [Picked::Color(0xFFFFFF)]);
    let sea = middle(named(&mut ui, "Sea").rect);
    press_at(&mut ui, sea);
    assert_eq!(picked(&mut ui), [Picked::Color(0x2F6DB5)]);
    assert_eq!(named(&mut ui, "Sea").access.selected, Some(true));
    // what asks for more is not chosen
    let more = middle(named(&mut ui, "More colours…").rect);
    press_at(&mut ui, more);
    assert_eq!(picked(&mut ui), [Picked::More]);
    assert_eq!(ui.get::<Palette>(id).unwrap().picked(), Some(Picked::Color(0x2F6DB5)));
    assert_eq!(ui.access().iter().filter(|n| n.access.selected == Some(true)).count(), 1);
    // nothing in a title, past the end of a row, nor let go somewhere else
    let (title, last) = (named(&mut ui, "Standard").rect, named(&mut ui, "Teal").rect);
    press_at(&mut ui, middle(title));
    press_at(&mut ui, (last[2] + 5, middle(last).1));
    ui.pointer_down(sea.0, sea.1, 1, uui_core::Button::Main, Mods::default());
    ui.pointer_up(sea.0 + 24, sea.1);
    ui.pointer_down(sea.0, sea.1, 1, uui_core::Button::Secondary, Mods::default());
    assert_eq!(picked(&mut ui), []);
    // a screen reader
    let item = named(&mut ui, "Orange").item;
    assert!(ui.access_do(id, item, AccessAction::Focus));
    assert_eq!((current(&mut ui).as_str(), picked(&mut ui)), ("Orange", vec![]));
    assert!(ui.access_do(id, item, AccessAction::Activate));
    assert_eq!(picked(&mut ui), [Picked::Color(STANDARD_COLORS[1].1)]);
}

#[test]
fn the_grid_is_told_with_its_rows() {
    let (mut ui, id) = one(palette().chosen(Some(Picked::Color(0x2F6DB5))));
    let nodes = ui.access();
    let grid = nodes.iter().find(|n| n.id == id).unwrap();
    assert_eq!((grid.access.role, grid.access.cell), (Role::Grid, Some((9, 4))));
    assert_eq!(nodes.iter().filter(|n| n.access.role == Role::Row).count(), 9);
    assert_eq!(current(&mut ui), "Sea", "the keyboard starts at the chosen one");
    assert_eq!(named(&mut ui, "Sea").access.cell, Some((2, 3)));
    let more = named(&mut ui, "More colours…").access;
    assert_eq!((more.role, more.popup), (Role::Button, Some(Popup::Dialog)));
    // without a name, it is told by its number
    let (mut ui, _) = one(Palette::new("Any").section("", [0x3A7BD5]));
    assert_eq!(current(&mut ui), "#3A7BD5");
}

#[test]
fn a_colour_shows_its_name_as_a_tip() {
    let (mut ui, id) = one(palette());
    let at = |ui: &Ui, r: Rect| ui.get::<Palette>(id).unwrap().tip_at(&ui.env, ui.rect(id), middle(r).0, middle(r).1).map(|t| t.1);
    let (sea, text) = (named(&mut ui, "Sea").rect, named(&mut ui, "Automatic").rect);
    assert_eq!((at(&ui, sea).as_deref(), at(&ui, text)), (Some("Sea"), None));
}

/// What marks the chosen one is different enough from its colour, in the middle of the square, at every scale.
#[test]
fn the_chosen_one_is_marked_over_any_colour() {
    for scale in SCALES {
        for color in [0xFFFFFF, 0, 0x808080, 0xF2C744, 0x2F6DB5] {
            let paint = |chosen| {
                let (mut ui, _) = one(Palette::new("Any").section("", [color]).chosen(chosen));
                ui.focus_on(None);
                ui.set_scale(scale);
                shot_ui(&mut ui, (120, 120))
            };
            let (without, with) = (paint(None), paint(Some(Picked::Color(color))));
            let apart = |a: Rgb, b: Rgb| [16, 8, 0].map(|s| ((a >> s & 0xFF) as i32 - (b >> s & 0xFF) as i32).abs()).into_iter().sum::<i32>();
            // as many whole pixels of the mark, or parts of them, as a line as long as half the square
            let all: Vec<i32> = without.pixels.iter().zip(&with.pixels).map(|(a, b)| apart(*a, *b)).collect();
            let most = apart(color, 0).max(apart(color, 0xFFFFFF));
            assert!(all.iter().sum::<i32>() / most >= scale.px(10) && *all.iter().max().unwrap() > 255, "{color:06X} at {scale:?}");
        }
    }
}

/// A menu and a popover close when something is chosen in it; the app gets the command.
#[test]
fn it_works_in_what_a_menu_opens() {
    let mut ui = window();
    let opens = MenuEntry::new(1, "Colour").content(|| (Box::new(Popover::new("Colour of the text")), vec![Box::new(palette().chosen(Some(Picked::Automatic)))]));
    ui.open_layer(Box::new(MenuPopup::new(vec![opens, MenuEntry::new(2, "Other")])), Popover::layer([10, 10, 60, 30]), None);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Right);
    ui.layout();
    assert_eq!((ui.layer_count(), current(&mut ui).as_str()), (2, "Automatic"));
    press(&mut ui, Key::Down);
    // it does not go back to the menu
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Left);
    assert_eq!(ui.layer_count(), 2);
    let sea = middle(named(&mut ui, "Sea").rect);
    press_at(&mut ui, sea);
    assert_eq!((ui.layer_count(), picked(&mut ui)), (0, vec![Picked::Color(0x2F6DB5)]));
}

/// A part of the window is painted as the whole, and only what changes is painted again.
#[test]
fn little_of_the_palette_is_painted_again() {
    let (mut ui, id) = one(palette());
    let ink = middle(named(&mut ui, "Ink").rect);
    // from here on the focus is not shown
    press_at(&mut ui, ink);
    let whole = ui.rect(id);
    let area = |r: Rect| i64::from((r[2] - r[0]).max(0)) * i64::from((r[3] - r[1]).max(0));
    shot_ui(&mut ui, SIZE);
    ui.take_damage();
    let sea = middle(named(&mut ui, "Sea").rect);
    for step in 0..4 {
        match step {
            0 => ui.pointer_move(sea.0, sea.1),
            1 => press_at(&mut ui, sea),
            2 => _ = press(&mut ui, Key::Down),
            _ => ui.get_mut::<Palette>(id).unwrap().set_chosen(None),
        }
        let damage = ui.take_damage().into_iter().map(area).sum::<i64>();
        // the first key after a press shows the focus, which is of all of it
        assert!(step >= 2 || damage < area(whole) / 8, "step {step}: {damage} of {}", area(whole));
        assert!(damage > 0);
        assert_partial_repaint(&mut ui, SIZE);
        ui.take_damage();
    }
}

/// The host paints only what the tree asks for: what it has then is what painting it all gives.
fn follow(ui: &mut Ui, size: (i32, i32), mut steps: impl FnMut(&mut Ui, usize) -> bool) {
    let mut seen = shot_ui(ui, size);
    ui.take_damage();
    for step in 0.. {
        let more = steps(ui, step);
        // what is on the way comes to its end
        for _ in 0..3 {
            ui.layout();
            for r in ui.take_damage() {
                let part = shot(size.0, size.1, 0x00FF_00FF, |t| {
                    t.set_clip(r);
                    ui.paint(t);
                });
                for y in r[1]..r[3] {
                    for x in r[0]..r[2] {
                        seen.pixels[(y * size.0 + x) as usize] = part.at(x, y);
                    }
                }
            }
        }
        let whole = shot(size.0, size.1, 0x00FF_00FF, |t| ui.paint(t));
        let wrong = seen.pixels.iter().zip(&whole.pixels).position(|(a, b)| a != b).map(|i| (i as i32 % size.0, i as i32 / size.0));
        assert_eq!(wrong, None, "step {step}");
        if !more {
            break;
        }
    }
}

#[test]
fn what_is_asked_for_is_all_that_changed() {
    let (mut ui, _) = one(palette());
    let at = [("Sea", 0), ("Paper", 3), ("Automatic", 0), ("More colours…", 0), ("Red", 30)].map(|(n, dx)| (middle(named(&mut ui, n).rect), dx));
    follow(&mut ui, SIZE, |ui, i| {
        let ((x, y), dx) = at[i % 5];
        match i / 5 {
            0 => ui.pointer_move(x, y),
            1 => ui.pointer_down(x, y, 1, uui_core::Button::Main, Mods::default()),
            2 => ui.pointer_up(x + dx, y),
            3 => press_at(ui, (x, y)),
            4 => _ = press(ui, [Key::Down, Key::Right, Key::Enter, Key::Up, Key::End][i % 5]),
            _ => ui.pointer_leave(),
        }
        i < 25
    });

    let (mut ui, [_, area, strip, field, _]) = picker(0x2F6DB5);
    follow(&mut ui, SIZE, |ui, i| {
        let r = ui.rect([area, strip][i % 2]);
        match i {
            0..6 => press_at(ui, (r[0] + 40 * i as i32, r[1] + 12)),
            6..14 => _ = press(ui, [Key::Left, Key::Right, Key::Home, Key::End, Key::Up, Key::PageDown, Key::Tab, Key::Right][i - 6]),
            14 => {
                ui.focus_on(Some(field));
                ui.access_write(field, "#40C080");
            }
            _ => ui.focus_on(Some(strip)),
        }
        i < 15
    });
}

/// The window, the picker and its parts.
fn picker(color: Rgb) -> (Ui, [NodeId; 5]) {
    let mut ui = window();
    let root = ui.root();
    let id = ColorPicker::new("Any colour", color).show(&mut ui, root);
    ui.layout();
    let kids = ui.children(id).to_vec();
    (ui, [id, kids[0], kids[1], kids[2], kids[3]])
}

fn told(ui: &mut Ui, id: NodeId) -> Vec<Rgb> {
    let events: Vec<UiEvent> = core::iter::from_fn(|| ui.poll()).collect();
    events.iter().map(|e| ColorPicker::told(ui, id, e).expect("a colour")).collect()
}

fn text(ui: &mut Ui, field: NodeId) -> String {
    ui.access().into_iter().find(|n| n.id == field).unwrap().access.value.unwrap()
}

fn close(a: Rgb, b: Rgb, by: i32) -> bool {
    [16, 8, 0].iter().all(|s| ((a >> s & 0xFF) as i32 - (b >> s & 0xFF) as i32).abs() <= by)
}

/// The colour under the pointer is the one that is chosen, at every scale.
#[test]
fn the_area_and_the_strip_give_the_colour_that_is_seen() {
    for scale in SCALES {
        let size = (scale.px(420), scale.px(420));
        let (mut ui, [id, area, strip, field, _]) = picker(0x2F6DB5);
        ui.set_scale(scale);
        ui.resize(size.0, size.1);
        ui.layout();
        for (node, by) in [(area, 6), (strip, 14)] {
            for (h, v) in [(1, 1), (3, 2), (5, 6), (6, 3)] {
                // away from the mark
                let r = shape::inset(ui.rect(node), scale.px(4));
                let (x, y) = (r[0] + (r[2] - r[0]) * h / 8, r[1] + (r[3] - r[1]) * v / 8);
                press_at(&mut ui, if node == area { (r[2] - 1, r[3] - 1) } else { (r[0], y) });
                let hue = shot_ui(&mut ui, size).at(x, y);
                told(&mut ui, id);
                press_at(&mut ui, (x, y));
                let got = told(&mut ui, id);
                if node == strip {
                    // the last press on the area was in its corner: no light, and so no colour to tell
                    let hsv = ui.access().into_iter().find(|n| n.id == strip).unwrap().access.range.unwrap().0;
                    let sixth = [(0, 0xFF0000), (60, 0xFFFF00), (120, 0x00FF00), (180, 0x00FFFF), (240, 0x0000FF), (300, 0xFF00FF), (360, 0xFF0000)];
                    let k = (hsv / 60) as usize;
                    let want = shape::mix(sixth[k].1, sixth[(k + 1).min(6)].1, ((hsv - sixth[k].0) * 255 / 60) as u8);
                    assert!(close(hue, want, by), "{hue:06X} {want:06X} at {scale:?}");
                    continue;
                }
                assert_eq!(got.len(), 1);
                assert!(close(got[0], hue, by), "{:06X} and {hue:06X} is seen, at {x} {y} and {scale:?}", got[0]);
                assert_eq!((text(&mut ui, field), ui.get::<ColorPicker>(id).unwrap().color()), (format!("#{:06X}", got[0]), got[0]));
            }
        }
        // past the corners it is at them
        let r = ui.rect(area);
        ui.pointer_down(middle(r).0, middle(r).1, 1, uui_core::Button::Main, Mods::default());
        ui.pointer_move(r[0] - 50, r[1] - 50);
        ui.pointer_up(r[0] - 50, r[1] - 50);
        assert_eq!(told(&mut ui, id).last(), Some(&0xFFFFFF));
        assert_partial_repaint(&mut ui, size);
    }
}

#[test]
fn the_keyboard_and_a_screen_reader_move_them() {
    let (mut ui, [id, area, strip, field, _]) = picker(0xFF0000);
    assert_eq!(ui.tab_order(), [area, strip, field]);
    assert_accessible(&mut ui);
    let value = |ui: &mut Ui, name: &str| {
        let a = named(ui, name).access;
        assert_eq!(a.role, Role::Slider);
        (a.value.unwrap(), a.range.unwrap().0)
    };
    ui.focus_on(Some(area));
    press(&mut ui, Key::Left);
    assert!(named(&mut ui, "Saturation").focused);
    press(&mut ui, Key::PageDown);
    assert!(named(&mut ui, "Brightness").focused);
    assert_eq!((value(&mut ui, "Saturation"), value(&mut ui, "Brightness")), (("99%".into(), 99), ("90%".into(), 90)));
    ui.key(Key::Left, Mods { shift: true, ..Mods::default() });
    press(&mut ui, Key::Down);
    assert_eq!((value(&mut ui, "Saturation").1, value(&mut ui, "Brightness").1), (89, 89));
    press(&mut ui, Key::Home);
    assert_eq!(value(&mut ui, "Saturation").1, 0);
    press(&mut ui, Key::End);
    assert_eq!(told(&mut ui, id).last(), Some(&0xE30000));
    for (action, now) in [(AccessAction::Increase, 90), (AccessAction::Decrease, 89), (AccessAction::SetValue(40), 40), (AccessAction::SetValue(400), 100)] {
        assert!(ui.access_do(area, Some(1), action));
        assert_eq!(value(&mut ui, "Brightness").1, now);
    }
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(strip));
    for (key, now) in [(Key::Right, 1), (Key::Up, 2), (Key::PageUp, 12), (Key::Left, 11), (Key::End, 360), (Key::Right, 360), (Key::Home, 0)] {
        assert!(press(&mut ui, key));
        assert_eq!(value(&mut ui, "Hue").1, now, "{key:?}");
    }
    assert!(ui.access_do(strip, None, AccessAction::SetValue(240)));
    assert_eq!(told(&mut ui, id).last(), Some(&0x0000FF));
    assert!(!press(&mut ui, Key::Enter) && !press(&mut ui, Key::Escape), "they are of the dialog");
    assert_accessible(&mut ui);
}

#[test]
fn a_colour_is_typed() {
    let (mut ui, [id, _, strip, field, patches]) = picker(0x2F6DB5);
    ui.focus_on(Some(field));
    let value = |ui: &mut Ui| text(ui, field);
    assert_eq!(value(&mut ui), "#2F6DB5");
    ui.key(Key::Letter('a'), Mods { ctrl: true, ..Mods::default() });
    for c in "3e9b5".chars() {
        ui.type_char(c);
    }
    assert_eq!(told(&mut ui, id), [], "it is no colour yet");
    ui.type_char('7');
    assert_eq!((told(&mut ui, id), value(&mut ui).as_str()), (vec![0x3E9B57], "3e9b57"));
    assert!(!press(&mut ui, Key::Enter), "it is of the dialog");
    assert_eq!(value(&mut ui), "#3E9B57");
    let name = ui.access().into_iter().find(|n| n.id == patches).unwrap().access.name;
    assert_eq!(name, "New #3E9B57, Current #2F6DB5");
    // what is no colour goes when the focus does
    assert!(ui.access_write(field, "red"));
    ui.focus_on(Some(strip));
    assert_eq!((told(&mut ui, id), value(&mut ui).as_str()), (vec![], "#3E9B57"));
    // black and greys leave the hue
    let hue = |ui: &mut Ui| named(ui, "Hue").access.range.unwrap().0;
    let before = hue(&mut ui);
    ui.access_write(field, "#808080");
    ui.access_write(field, "#000000");
    assert_eq!((told(&mut ui, id), hue(&mut ui)), (vec![0x808080, 0], before));
    ui.get_mut::<ColorPicker>(id).unwrap().set_color(0xFFFFFF);
    assert_eq!((told(&mut ui, id), value(&mut ui).as_str()), (vec![], "#FFFFFF"));
}

/// In a dialog Enter is the button of the dialog, and the colour is asked of the picker then.
#[test]
fn it_works_in_a_dialog() {
    let mut ui = window();
    let nodes = Dialog::new("More colours", "").button(1, "OK", ButtonRole::Affirmative).button(2, "Cancel", ButtonRole::Cancel).show(&mut ui);
    let id = ColorPicker::new("Any colour", 0x2F6DB5).show(&mut ui, nodes.body);
    assert_accessible(&mut ui);
    let area = ui.children(id)[0];
    assert!(ui.focus_in(id) && ui.focus() == Some(area));
    press(&mut ui, Key::Home);
    press(&mut ui, Key::Enter);
    let told = events(&mut ui);
    assert_eq!(told[0], (area, Action::Value(0xB5B5B5)));
    assert_eq!(told[1].1, Action::Command(1));
}

/// What comes from somewhere else is not of the picker, and a press on what takes none changes nothing.
#[test]
fn only_its_parts_tell_a_colour() {
    let (mut ui, [id, .., patches]) = picker(0x2F6DB5);
    let root = ui.root();
    let (label, off) = (ui.add(root, Label::new("Title")), ui.add(root, Button::new("Off")));
    ui.set_enabled(off, false);
    ui.layout();
    for node in [label, off, patches] {
        let at = middle(ui.rect(node));
        press_at(&mut ui, at);
    }
    assert_eq!(events(&mut ui), []);
    assert_eq!(ColorPicker::told(&ui, id, &UiEvent { source: label, action: Action::Value(3) }), None);
}

/// A move in the area paints its mark, the field and the new colour; the rest of the area only when the hue changes.
#[test]
fn little_of_the_picker_is_painted_again() {
    let (mut ui, [_, area, strip, field, patches]) = picker(0x2F6DB5);
    ui.focus_on(Some(area));
    press(&mut ui, Key::Left);
    shot_ui(&mut ui, SIZE);
    ui.take_damage();
    let size = |r: Rect| i64::from(r[2] - r[0]) * i64::from(r[3] - r[1]);
    let (whole, rest) = (size(ui.rect(area)), size(ui.rect(field)) + size(ui.rect(patches)));
    let mut painted = |node, key| {
        ui.focus_on(Some(node));
        shot_ui(&mut ui, SIZE);
        ui.take_damage();
        press(&mut ui, key);
        ui.take_damage().into_iter().map(size).sum::<i64>()
    };
    let moved = painted(area, Key::Left);
    assert!(moved > 0 && moved < whole / 10 + rest * 2, "{moved} of {whole} and {rest}");
    assert!(painted(strip, Key::Right) >= whole);
}

#[test]
fn from_right_to_left_they_are_turned_over() {
    for lively in [false, true] {
        let mut twins = Twins::new(SIZE, || {
            let style = || -> Box<dyn Style> { if lively { Box::<Lively>::default() } else { Box::<Plain>::default() } };
            let mut ui = uui_testkit::ui(style(), style(), SIZE, Flex::row().pad(8).gap(8).align(Align::Start));
            let root = ui.root();
            ui.add(root, palette().chosen(Some(Picked::Color(0x2F6DB5))));
            ColorPicker::new("Any colour", 0x2F6DB5).show(&mut ui, root);
            ui
        });
        twins.check("at rest");
        for key in [Key::Tab, Key::Right, Key::Down, Key::Enter, Key::Tab, Key::Left, Key::Up, Key::Tab, Key::Right, Key::Tab] {
            twins.key(key, Mods::default());
            twins.each(|ui| ui.tick(ui.env.clock + 400));
            // the caret of a text from left to right is not turned over
            let written = twins.ltr.focus().is_some_and(|f| twins.ltr.access_text(f).is_some());
            if !written {
                twins.check(&format!("{key:?}"));
            }
        }
        let ids = twins.ltr.tab_order();
        for id in ids {
            let r = twins.ltr.rect(id);
            twins.click(r[0] + 20, r[1] + 20);
            twins.each(|ui| ui.tick(ui.env.clock + 400));
            if twins.ltr.access_text(id).is_none() {
                twins.check("pressed");
            }
            let (a, b) = twins.each(events);
            assert_eq!(a, b);
        }
    }
}

/// What a tool of the ribbon needs: a box made again each time, and only a command out of it.
#[test]
fn it_is_made_again_with_what_is_chosen_now() {
    let now = Rc::new(std::cell::Cell::new(Picked::Automatic));
    let make: Rc<dyn Fn() -> Box<dyn Widget>> = Rc::new({
        let now = now.clone();
        move || Box::new(palette().chosen(Some(now.get())))
    });
    now.set(Picked::Color(0x000000));
    let mut ui = window();
    let id = ui.add_boxed(ui.root(), make());
    assert_eq!(ui.get::<Palette>(id).unwrap().picked(), Some(Picked::Color(0)));
}

#[test]
fn an_app_that_gives_back_what_it_was_told_changes_nothing() {
    let palette = Palette::new("Colour").section("One", [("Red", 0xFF0000), ("Green", 0x00FF00)]).section("Recent", [("Blue", 0x0000FF), ("Last red", 0xFF0000)]);
    let (mut ui, id) = one(palette);
    let r = named(&mut ui, "Last red").rect;
    press_at(&mut ui, middle(r));
    ui.get_mut::<Palette>(id).unwrap().set_chosen(Some(Picked::Color(0xFF0000)));
    assert_eq!(current(&mut ui), "Last red");

    // a dark colour does not tell its hue
    let (mut ui, [id, area, strip, ..]) = picker(0x101418);
    ui.access_do(strip, None, AccessAction::SetValue(200));
    ui.focus_on(Some(area));
    let hue = |ui: &mut Ui| ui.access().into_iter().find(|n| n.id == strip).unwrap().access.range.unwrap().0;
    let first = hue(&mut ui);
    told(&mut ui, id);
    for _ in 0..12 {
        press(&mut ui, Key::Down);
        for color in told(&mut ui, id) {
            ui.get_mut::<ColorPicker>(id).unwrap().set_color(color);
        }
        assert_eq!(hue(&mut ui), first);
    }
}
