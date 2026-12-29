// SPDX-License-Identifier: MPL-2.0

//! Drawings of an app: the strokes of the icons, in the inks of a theme, at the scales every theme is tested at.

use std::cell::RefCell;
use std::rc::Rc;

use uui_controls::{Drawing, Icon, Letter, draw_drawing, draw_icon};
use uui_core::{DrawingInks, Env, Mirror, Scaled};
use uui_testkit::marks::SCALES;
use uui_testkit::{BlockText, Call, Calls, Plain, Shot, shot};

const BACK: u32 = 0xFF_FF_FF;

fn env() -> (Env, Rc<RefCell<Vec<Call>>>) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let engine = Calls { engine: BlockText::default(), log: log.clone() };
    (Env::new(Box::new(Plain::default()), Box::new(Plain::default()), Box::new(engine)), log)
}

const INKS: DrawingInks = DrawingInks { line: 0, accent: 0xFF0000, fill: Some(0x00FF00), paper: Some(0x0000FF), bright: Some(0xFFFF00) };

/// A plus sign, as [`Icon::Plus`] is.
const PLUS: Drawing = Drawing { lines: &[&[[-11, 0], [11, 0]], &[[0, -11], [0, 11]]], ..Drawing::EMPTY };

/// As sharp as an icon, and of its weight where that is one pixel; a larger drawing has thinner strokes, for it has more in it.
#[test]
fn the_strokes_are_as_sharp_as_those_of_the_icons() {
    let (mut env, _) = env();
    for scale in SCALES {
        for (side, same) in [(16, true), (20, false), (28, false)] {
            let (side, room) = (scale.px(side), scale.px(40));
            let icon = shot(room, room, BACK, |t| draw_icon(&mut Scaled::new(t, scale), Icon::Plus, [0, 0, room, room], side, 0, false));
            let drawn = shot(room, room, BACK, |t| draw_drawing(&mut env, &mut Scaled::new(t, scale), &PLUS, [0, 0, room, room], side, &INKS));
            if same {
                assert_eq!(icon, drawn, "{side} in {room}");
                continue;
            }
            // less of the line than in the icon, and no more grey, which is only at the ends of the strokes
            let count = |s: &Shot| (s.pixels.iter().filter(|p| **p == 0).count(), s.pixels.iter().filter(|p| **p != 0 && **p != BACK).count());
            let (icon, drawn) = (count(&icon), count(&drawn));
            assert!((1..icon.0).contains(&drawn.0) && drawn.1 <= icon.1, "{side} in {room} at {scale:?}: {drawn:?} of {icon:?}");
        }
    }
}

/// Every surface over the one before, a line, an accent and a letter.
const LAYERS: Drawing = Drawing {
    paper: &[&[[-16, -16], [16, -16], [16, 16], [-16, 16], [-16, -16]]],
    fill: &[&[[-12, -12], [12, -12], [12, 12], [-12, 12], [-12, -12]]],
    bright: &[&[[-8, -8], [8, -8], [8, 8], [-8, 8], [-8, -8]]],
    lines: &[&[[-16, 0], [16, 0]]],
    accent: &[&[[0, -16], [0, 16]]],
    letter: Some(Letter { text: "B", weight: 700, italic: true, size: 12, at: [-4, -4] }),
    ..Drawing::EMPTY
};

fn draw(env: &mut Env, d: &Drawing, inks: &DrawingInks, turned: bool) -> Shot {
    shot(40, 40, 0xC0C0C0, |t| {
        if turned {
            draw_drawing(env, &mut Mirror { target: t, sum: 40 }, d, [0, 0, 40, 40], 36, inks);
        } else {
            draw_drawing(env, t, d, [0, 0, 40, 40], 36, inks);
        }
    })
}

#[test]
fn the_inks_go_from_the_back_to_the_front() {
    let (mut env, log) = env();
    let image = draw(&mut env, &LAYERS, &INKS, false);
    assert_eq!(image.at(5, 7), 0x0000FF, "paper");
    assert_eq!(image.at(9, 12), 0x00FF00, "fill");
    assert_eq!(image.at(26, 26), 0xFFFF00, "bright");
    assert_eq!(image.at(5, 20), 0, "line");
    assert_eq!(image.at(20, 5), 0xFF0000, "accent");
    assert_eq!(image.at(20, 20), 0xFF0000, "accent over line");
    assert!(log.borrow().iter().any(|c| matches!(c, Call::Draw(_, text, _) if text == "B")));
    // what has no ink is not drawn
    let none = DrawingInks { fill: None, paper: None, bright: None, ..INKS };
    let image = draw(&mut env, &LAYERS, &none, false);
    assert_eq!((image.at(5, 7), image.at(9, 12), image.at(26, 26)), (0xC0C0C0, 0xC0C0C0, 0xC0C0C0));
}

/// A mark at one side.
const SIDE: Drawing = Drawing { dots: &[[-10, -10, 4]], rings: &[[-8, 8, 4]], ..Drawing::EMPTY };

#[test]
fn only_one_that_mirrors_turns_over() {
    let (mut env, _) = env();
    let plain = draw(&mut env, &SIDE, &INKS, false);
    assert_ne!(plain, plain.turned());
    assert_eq!(draw(&mut env, &SIDE, &INKS, true).turned(), plain.turned());
    assert_eq!(draw(&mut env, &Drawing { mirrors: true, ..SIDE }, &INKS, true).turned(), plain);
}

#[test]
fn data_that_draws_nothing_is_harmless() {
    let (mut env, _) = env();
    let empty = Drawing { lines: &[&[], &[[0, 0]]], fill: &[&[], &[[0, 0], [1, 1]]], ..Drawing::EMPTY };
    assert_eq!(draw(&mut env, &empty, &INKS, false), shot(40, 40, 0xC0C0C0, |_| {}));
}
