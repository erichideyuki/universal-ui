// SPDX-License-Identifier: MPL-2.0

//! Sizes, centres and repaints of the controls at the scales every theme is
//! tested at.

use uui_controls::{Avatar, Badge, Button, CheckBox, Divider, Fab, Icon, IconButton, Label, Progress, RadioGroup, Slider, Switch, ToolGroup};
use uui_core::{Align, Button as Pointer, Flex, Key, Mods, NodeId, Rect, Scale, Size, Spacer, Ui, Value, shape};
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, Shot, assert_partial_repaint, press, shot_ui};

const WINDOW: (i32, i32) = (1200, 1900);
const BACK: u32 = 0xFF_00_FF;

fn ui(scale: Scale) -> Ui {
    let root = Flex::column().pad(8).gap(5).align(Align::Start);
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), WINDOW, root);
    ui.set_scale(scale);
    ui
}

/// One of each component, in the middle of whatever is there.
fn every_control(ui: &mut Ui) -> Vec<NodeId> {
    let root = ui.root();
    let group = ToolGroup::new("Group").gap(3);
    let mut ids = vec![
        ui.add(root, Button::new("Save")),
        ui.add(root, Button::new("Print").icon(Icon::Print)),
        ui.add(root, IconButton::new(Icon::Star, "Star").toggle(true)),
        ui.add(root, Fab::new(Icon::Plus, "Add")),
        ui.add(root, Fab::new(Icon::Edit, "Compose").extended()),
        ui.add(root, CheckBox::new("Check")),
        ui.add(root, CheckBox::new("")),
        ui.add(root, RadioGroup::new("Radio", &["One", "Two"]).selected(0)),
        ui.add(root, RadioGroup::new("Radio", &["One", "Two"]).horizontal()),
        ui.add(root, Switch::new("Switch").on(true)),
        ui.add(root, Slider::new("Slider", 0, 100).value(40)),
        ui.add(root, Progress::bar("Bar").value(300)),
        ui.add(root, Progress::ring("Ring").busy()),
        ui.add(root, Badge::new("7")),
        ui.add(root, Badge::dot("New")),
        ui.add(root, Divider::vertical()),
        ui.add(root, Avatar::new("Ada Lovelace").side(31)),
        ui.add(root, Label::new("Two\nlines")),
        ui.add(root, group),
    ];
    let last = ids[ids.len() - 1];
    ids.push(ui.add(last, IconButton::new(Icon::Cut, "Cut")));
    ui.layout();
    ids
}

fn extent(r: Rect) -> (i32, i32) {
    (r[2] - r[0], r[3] - r[1])
}

/// First and last row of `r` between two columns where something was drawn.
fn rows(s: &Shot, r: Rect, from: i32, to: i32) -> (i32, i32) {
    let drawn: Vec<i32> = (r[1]..r[3]).filter(|y| (from..to).any(|x| s.at(x, *y) != BACK)).collect();
    (drawn[0], drawn[drawn.len() - 1] + 1)
}

/// The same for columns.
fn columns(s: &Shot, r: Rect, from: i32, to: i32) -> (i32, i32) {
    let drawn: Vec<i32> = (from..to).filter(|x| (r[1]..r[3]).any(|y| s.at(*x, y) != BACK)).collect();
    (drawn[0], drawn[drawn.len() - 1] + 1)
}

#[test]
fn equal_controls_have_equal_sizes_at_any_position() {
    for scale in SCALES {
        let mut ui = ui(scale);
        // room for all, so that none is cut
        ui.resize(WINDOW.0, 10_000);
        let first = every_control(&mut ui);
        let root = ui.root();
        ui.add(root, Spacer(1));
        let second = every_control(&mut ui);
        for (a, b) in first.into_iter().zip(second) {
            assert_eq!(extent(ui.rect(a)), extent(ui.rect(b)), "{scale:?}");
        }
    }
}

#[test]
fn mark_label_and_row_share_their_middle() {
    for scale in SCALES {
        // rows, boxes and circles of either parity
        for (row, check, radio) in [(0, 14, 14), (17, 13, 12), (16, 13, 12), (40, 18, 20), (32, 20, 20)] {
            let mut ui = ui(scale);
            for (name, v) in [("check-row", row), ("check", check), ("radio", radio)] {
                assert!(ui.set_token(&format!("uui.size.{name}"), Some(Value::Px(v))));
            }
            let root = ui.root();
            let ids = [ui.add(root, CheckBox::new("Label")), ui.add(root, RadioGroup::new("", &["Label"])), ui.add(root, Switch::new("Label"))];
            let s = shot_ui(&mut ui, WINDOW);
            let column = ui.env.size(Size::Check).max(ui.env.size(Size::Radio));
            let gap = ui.env.size(Size::LabelGap);
            let mut middles = Vec::new();
            for (id, column) in ids.into_iter().zip([column, column, ui.env.size(Size::SwitchWidth)]) {
                let r = ui.rect(id);
                assert!(r[3] - r[1] >= ui.env.px(row));
                let mark = rows(&s, r, r[0], r[0] + column);
                let label = rows(&s, r, r[0] + column + gap, r[2]);
                // sums of two edges: twice the middle, so 1 is half a pixel
                assert!((mark.0 + mark.1 - r[1] - r[3]).abs() <= 1, "{scale:?} mark {mark:?} in {r:?}");
                assert!((label.0 + label.1 - mark.0 - mark.1).abs() <= 1, "{scale:?} label {label:?}, mark {mark:?}");
                let across = columns(&s, r, r[0], r[0] + column);
                middles.push(across.0 + across.1);
                assert_eq!(columns(&s, r, r[0] + column, r[2]).0, r[0] + column + gap, "labels start together");
            }
            assert!((middles[0] - middles[1]).abs() <= 1, "{scale:?} {middles:?}");
        }
    }
}

#[test]
fn slider_thumb_and_track_share_their_middle() {
    for scale in SCALES {
        for (track, thumb) in [(6, 18), (4, 19), (24, 21), (22, 20), (16, 44)] {
            let mut ui = ui(scale);
            ui.set_token("uui.size.slider-track", Some(Value::Px(track)));
            ui.set_token("uui.size.slider-thumb-height", Some(Value::Px(thumb)));
            let root = ui.root();
            let id = ui.add(root, Slider::new("Slider", 0, 100));
            let s = shot_ui(&mut ui, WINDOW);
            let (r, thumb) = (ui.rect(id), ui.env.size(Size::SliderThumb));
            // the thumb is at the start; the first pixels of the track are round
            let (a, b) = (rows(&s, r, r[0] + thumb / 2, r[0] + thumb / 2 + 1), rows(&s, r, r[2] - thumb, r[2] - thumb + 1));
            assert_eq!(a.0 + a.1, b.0 + b.1, "{scale:?} {track} {thumb}");
            assert_eq!(b.0 + b.1, r[1] + r[3]);
        }
    }
}

#[test]
fn a_slider_follows_the_pointer_in_display_pixels() {
    for scale in SCALES {
        let mut ui = ui(scale);
        let root = ui.root();
        let id = ui.add(root, Slider::new("Slider", 0, 10).width(112));
        ui.layout();
        let (r, thumb) = (ui.rect(id), ui.env.size(Size::SliderThumb));
        assert_eq!(r[2] - r[0], ui.env.px(112));
        for v in 0..=10 {
            let x = r[0] + thumb / 2 + (r[2] - r[0] - thumb) * v / 10;
            ui.pointer_down(x, r[1] + 1, 1, Pointer::Main, Mods::default());
            ui.pointer_up(x, r[1] + 1);
            assert_eq!(ui.get::<Slider>(id).unwrap().current(), v, "{scale:?}");
        }
    }
}

#[test]
fn every_control_paints_after_a_change_of_scale() {
    let mut ui = ui(Scale::ONE);
    let ids = every_control(&mut ui);
    for scale in SCALES.into_iter().chain([Scale::ratio(1, 2), Scale::ONE]) {
        ui.set_scale(scale);
        ui.focus_on(Some(ids[7]));
        press(&mut ui, Key::Down);
        let _ = shot_ui(&mut ui, WINDOW);
        assert_partial_repaint(&mut ui, (400, 700));
        ui.resize(WINDOW.0, WINDOW.1);
    }
}

#[test]
fn lines_of_a_text_are_a_line_apart() {
    for scale in SCALES {
        let mut ui = ui(scale);
        let root = ui.root();
        let id = ui.add(root, Label::new("One\nTwo\nThree"));
        let s = shot_ui(&mut ui, WINDOW);
        let (r, line) = (ui.rect(id), ui.env.line(uui_core::TextRole::Body));
        assert_eq!(r[3] - r[1], 3 * line);
        let tops: Vec<i32> = (0..3).map(|i| rows(&s, [r[0], r[1] + i * line, r[2], r[1] + (i + 1) * line], r[0], r[0] + 2).0).collect();
        assert_eq!([tops[1] - tops[0], tops[2] - tops[1]], [line; 2], "{scale:?}");
    }
}

#[test]
fn the_measures_of_buttons_come_from_their_own_tokens() {
    let mut ui = ui(Scale::ratio(3, 2));
    for (name, v) in [("icon-button-width", 24), ("icon-button", 22), ("tool-group-pad", 4), ("button-icon", 40)] {
        ui.set_token(&format!("uui.size.{name}"), Some(Value::Px(v)));
    }
    let root = ui.root();
    let group = ui.add(root, ToolGroup::new("Group").gap(2));
    let kids = [ui.add(group, IconButton::new(Icon::Cut, "Cut")), ui.add(group, IconButton::new(Icon::Copy, "Copy"))];
    let plain = ui.add(root, Button::new("A long enough label"));
    let icon = ui.add(root, Button::new("A long enough label").icon(Icon::Print));
    ui.layout();
    assert_eq!(kids.map(|k| extent(ui.rect(k))), [(36, 33); 2]);
    let (g, a, b) = (ui.rect(group), ui.rect(kids[0]), ui.rect(kids[1]));
    assert_eq!((a[0] - g[0], a[1] - g[1], g[2] - b[2], b[0] - a[2]), (6, 6, 6, 3));
    // the icon, and 3/4 of the gap of 12
    assert_eq!(extent(ui.rect(icon)).0 - extent(ui.rect(plain)).0, 60 + 9);
}

/// What is painted again after `act`, joined.
fn damage(ui: &mut Ui, act: impl FnOnce(&mut Ui)) -> Option<Rect> {
    let _ = shot_ui(ui, WINDOW);
    let _ = ui.take_damage();
    act(ui);
    ui.take_damage().into_iter().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
}

#[test]
fn only_what_changed_is_painted_again() {
    let mut ui = ui(Scale::ONE);
    let root = ui.root();
    let radio = ui.add(root, RadioGroup::new("Radio", &["One", "Two", "Three", "Four"]).selected(3));
    let slider = ui.add(root, Slider::new("Slider", 0, 10));
    ui.layout();
    let items: Vec<Rect> = ui.access().iter().filter(|n| n.id == radio && n.item.is_some()).map(|n| n.rect).collect();
    let middle = |r: Rect| ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    let spill = ui.env.spill() + 2;
    let near = |d: Option<Rect>, r: Rect| {
        let (d, r) = (d.expect("something is painted"), shape::inset(r, -spill));
        assert_eq!(shape::intersect(d, r), d);
    };
    let (x, y) = middle(items[0]);
    near(damage(&mut ui, |ui| ui.pointer_move(x, y)), items[0]);
    assert_eq!(damage(&mut ui, |ui| ui.pointer_move(x + 1, y)), None);
    let both = [items[0][0], items[0][1], items[0][2].max(items[1][2]), items[1][3]];
    let (x, y) = middle(items[1]);
    near(damage(&mut ui, |ui| ui.pointer_move(x, y)), both);
    near(damage(&mut ui, |ui| ui.pointer_leave()), items[1]);

    let r = ui.rect(slider);
    let (x, y) = middle(r);
    near(damage(&mut ui, |ui| ui.pointer_down(x, y, 1, Pointer::Main, Mods::default())), r);
    assert_eq!(damage(&mut ui, |ui| ui.pointer_move(x + 1, y)), None, "the value is the same");
    near(damage(&mut ui, |ui| ui.pointer_move(x + 60, y)), r);
    // a step paints the thumb and its way, not the whole length
    let near_thumb = damage(&mut ui, |ui| ui.pointer_move(x + 30, y)).unwrap();
    assert!(near_thumb[2] - near_thumb[0] < (r[2] - r[0]) * 3 / 4, "{near_thumb:?} of {r:?}");
}

#[test]
fn a_radio_group_painted_in_parts_is_the_same() {
    let mut ui = ui(Scale::ONE);
    let root = ui.root();
    let id = ui.add(root, RadioGroup::new("Radio", &["One", "Two", "Three"]));
    let mut kept = shot_ui(&mut ui, WINDOW);
    let r = ui.rect(id);
    let y = |i: i32| r[1] + (r[3] - r[1]) * (2 * i + 1) / 6;
    let steps: [&dyn Fn(&mut Ui); 8] = [
        &|ui| ui.focus_on(Some(id)),
        &|ui| _ = press(ui, Key::Up),
        &|ui| _ = press(ui, Key::Space),
        &|ui| ui.pointer_move(r[0] + 3, y(1)),
        &|ui| ui.pointer_down(r[0] + 3, y(1), 1, Pointer::Main, Mods::default()),
        &|ui| ui.pointer_move(r[0] + 3, y(2)),
        &|ui| ui.pointer_up(r[0] + 3, y(1)),
        &|ui| ui.pointer_leave(),
    ];
    for (i, act) in steps.into_iter().enumerate() {
        act(&mut ui);
        for d in ui.take_damage() {
            let part = uui_testkit::shot(WINDOW.0, WINDOW.1, BACK, |t| {
                t.set_clip(d);
                ui.paint(t);
            });
            for y in d[1]..d[3] {
                for x in d[0]..d[2] {
                    kept.pixels[(y * WINDOW.0 + x) as usize] = part.at(x, y);
                }
            }
        }
        assert!(kept == shot_ui(&mut ui, WINDOW), "step {i}");
    }
}

#[test]
fn a_slider_painted_in_parts_is_the_same() {
    for scale in SCALES {
        let mut ui = ui(scale);
        let root = ui.root();
        let id = ui.add(root, Slider::new("Slider", 0, 40));
        let mut kept = shot_ui(&mut ui, WINDOW);
        let r = ui.rect(id);
        let y = (r[1] + r[3]) / 2;
        let mut act = |ui: &mut Ui, name: &str| {
            for d in ui.take_damage() {
                let part = uui_testkit::shot(WINDOW.0, WINDOW.1, BACK, |t| {
                    t.set_clip(d);
                    ui.paint(t);
                });
                for y in d[1]..d[3] {
                    for x in d[0]..d[2] {
                        kept.pixels[(y * WINDOW.0 + x) as usize] = part.at(x, y);
                    }
                }
            }
            assert!(kept == shot_ui(ui, WINDOW), "{name} at {scale:?}");
        };
        ui.pointer_down(r[0] + 3, y, 1, Pointer::Main, Mods::default());
        act(&mut ui, "down");
        for x in [9, 40, 41, 80, 300, 20] {
            ui.pointer_move(r[0] + x, y);
            act(&mut ui, "drag");
        }
        ui.pointer_up(r[0] + 20, y);
        act(&mut ui, "up");
        for key in [Key::Right, Key::PageUp, Key::End, Key::Home] {
            press(&mut ui, key);
            act(&mut ui, "key");
        }
    }
}

#[test]
fn a_dot_is_in_the_middle_of_the_line_beside_it() {
    for scale in SCALES {
        let mut ui = ui(scale);
        let root = ui.root();
        let row = ui.add(root, Flex::row().gap(8));
        let text = ui.add(row, Badge::new("7"));
        let dot = ui.add(row, Badge::dot("New"));
        let s = shot_ui(&mut ui, WINDOW);
        let (a, b) = (ui.rect(text), ui.rect(dot));
        assert_eq!((a[1], a[3]), (b[1], b[3]));
        let (top, bottom) = rows(&s, b, b[0], b[2]);
        let (left, right) = columns(&s, b, b[0], b[2]);
        assert_eq!((top + bottom, left + right), (b[1] + b[3], b[0] + b[2]), "{scale:?}");
    }
}
