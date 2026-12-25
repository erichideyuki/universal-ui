// SPDX-License-Identifier: MPL-2.0

//! The controls in a window from right to left.

mod walk;

use std::cell::RefCell;
use std::rc::Rc;

use uui_controls::{Button, Label, *};
use uui_core::*;
use uui_testkit::{BlockText, Call, Calls, Plain, Shot, assert_partial_repaint, shot, ui};

fn board() -> Ui {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (300, 420), Flex::column().pad(8).gap(6).align(Align::Start));
    let root = ui.root();
    ui.add(root, Label::new("Text that is broken in more than one line, and \u{5D0}\u{5D1}\u{5D2} in it").wrap());
    ui.add(root, CheckBox::new("Check").checked(true));
    ui.add(root, RadioGroup::new("Size", &["Small", "Large"]).horizontal());
    ui.add(root, Switch::new("Wi-Fi"));
    ui.add(root, Slider::new("Volume", 0, 9).value(3));
    ui.add(root, Progress::bar("Copying").value(300));
    ui.add(root, Progress::ring("Loading").value(300));
    let row = ui.add(root, Flex::row().gap(5));
    ui.add(row, Button::new("Send").icon(Icon::Reply));
    ui.add(row, IconButton::new(Icon::Back, "Back").toggle(true));
    ui.add(row, Avatar::new("Ana Lima"));
    ui.add(row, Badge::new("12"));
    ui.add(root, Fab::new(Icon::Edit, "New").extended());
    ui
}

#[test]
fn turned_over_twice_they_are_the_same() {
    walk::walk("controls", (300, 420), 150, board, |_| {});
    let mut ui = board();
    ui.set_direction(Direction::Rtl);
    assert_partial_repaint(&mut ui, (300, 420));
}

/// What points to a side goes to the other one, and nothing else changes: not by one pixel.
#[test]
fn only_the_icons_that_mirror_turn_over() {
    let r = [7, 5, 40, 35];
    let turned = |icon, up: bool| {
        shot(64, 40, 0xFFFFFF, |t| {
            let t = &mut Mirror { target: t, sum: 64 };
            if up { upright(t, r, |t| draw_icon(t, icon, r, 24, 0, false)) } else { draw_icon(t, icon, r, 24, 0, false) }
        })
    };
    for icon in Icon::ALL {
        let plain = |r| shot(64, 40, 0xFFFFFF, |t| draw_icon(t, icon, r, 24, 0, false));
        let (moved, over) = (plain([64 - r[2], r[1], 64 - r[0], r[3]]), plain(r).turned());
        let near = |a: &Shot, b: &Shot| a.pixels.iter().zip(&b.pixels).all(|(a, b)| (a & 255).abs_diff(b & 255) <= 64);
        if icon.mirrors() {
            // the rows of a list are the same from both sides
            assert!(near(&turned(icon, false), &over) && (icon == Icon::Rows || !near(&over, &moved)), "{icon:?}");
        } else {
            assert_eq!(turned(icon, false), moved, "{icon:?}");
        }
        assert_eq!(turned(icon, true), moved, "{icon:?} held");
    }
}

/// A ring turns clockwise in both, and a bar fills from the start.
#[test]
fn a_ring_is_upright_and_a_bar_is_not() {
    for (what, ring) in [(Progress::ring("a").value(200), true), (Progress::bar("a").value(200), false)] {
        let [one, other] = [Direction::Ltr, Direction::Rtl].map(|d| {
            let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (64, 64), Flex::column().align(Align::Stretch));
            ui.set_direction(d);
            ui.add(ui.root(), what.clone());
            shot(64, 64, 0xFFFFFF, |t| ui.paint(t))
        });
        assert!(one != one.turned() && other == if ring { one } else { one.turned() }, "{what:?}");
    }
}

/// A line drawn by itself would take its direction from its own letters.
#[test]
fn a_line_of_a_label_knows_its_paragraph() {
    let text = "\u{5D0}\u{5D1}\u{5D2} \u{5D3}\u{5D4} (12) ab (cd), ef 34 and more, all of it in one paragraph.";
    let log: Rc<RefCell<Vec<Call>>> = Rc::default();
    let engine = Calls { engine: BlockText::default(), log: Rc::clone(&log) };
    let mut ui = Ui::new(Env::new(Box::new(Plain::default()), Box::new(Plain::default()), Box::new(engine)), Flex::column().align(Align::Stretch));
    ui.add(ui.root(), Label::new(text).wrap());
    ui.resize(80, 200);
    ui.layout();
    let drawn = |log: &Rc<RefCell<Vec<Call>>>| -> Vec<String> { log.take().into_iter().filter_map(|c| if let Call::Draw(_, s, _) = c { Some(s) } else { None }).collect() };
    log.take();
    shot(80, 200, 0, |t| ui.paint(t));
    let label = drawn(&log);
    let lines = ui.env.wrap(TextRole::Body, text, 80);
    assert!(lines.len() > 3 && label.len() == lines.len());
    let mut alone = |run: Run<'_>| {
        log.take();
        shot(80, 200, 0, |t| ui.env.draw_text(t, TextRole::Body, run, [0, 0, 80, 20], Align::Start, 0));
        drawn(&log).concat()
    };
    let whole: Vec<String> = lines.iter().map(|&l| alone(Run::line(text, l))).collect();
    let cut: Vec<String> = lines.iter().map(|&(a, b)| alone(text[a..b].trim_end().into())).collect();
    assert_eq!(label, whole);
    assert_ne!(label, cut);
}

/// The initials of an Arabic name do not join; those of the others are as they were.
#[test]
fn initials_stand_apart() {
    assert_eq!(Avatar::new("\u{639}\u{644}\u{64A} \u{645}\u{62D}\u{645}\u{62F}").initials(), "\u{639}\u{200C}\u{645}");
    assert_eq!(Avatar::new("\u{639}\u{644}\u{64A}").initials(), "\u{639}");
    assert_eq!(Avatar::new("\u{5D3}\u{5DF} \u{5DC}\u{5D5}\u{5D9}").initials(), "\u{5D3}\u{5DC}");
    assert_eq!(Avatar::new("Ana Lima").initials(), "AL");
}
