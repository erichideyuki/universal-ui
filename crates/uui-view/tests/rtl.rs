// SPDX-License-Identifier: MPL-2.0

//! Boxes and texts in a window from right to left (`docs/rtl.md`).

use uui_controls::Icon;
use uui_core::{Direction, Env, Flex, TextRole, Ui, unit};
use uui_testkit::{BlockText, Call, Calls, Plain, Shot, Twins, assert_partial_repaint, shot_ui};
use uui_view::prelude::*;
use uui_view::Div;

const SIZE: (i32, i32) = (200, 160);
const SHALOM: &str = "\u{5E9}\u{5DC}\u{5D5}\u{5DD}";
const SALAM: &str = "\u{627}\u{644}\u{633}\u{644}\u{627}\u{645}";

fn built(view: Div) -> Ui {
    let mut ui = Ui::new(Env::new(Box::<Plain>::default(), Box::<Plain>::default(), Box::<BlockText>::default()), Flex::column());
    let root = ui.root();
    view.build(&mut ui, root);
    ui.resize(SIZE.0, SIZE.1);
    ui
}

fn turned(mut ui: Ui) -> Shot {
    ui.set_direction(Direction::Rtl);
    shot_ui(&mut ui, SIZE)
}

/// The names with start and end are those with left and right, and all turn over.
#[test]
fn start_and_end() {
    let long = "a text of some words that breaks in lines";
    let old = || div().w(150).bg(rgb(0xEEEEEE)).child(div().pl_4().pr_1().ml_3().mr_2().bg(rgb(0xCCCCCC)).text_right().child(long)).child(div().relative().h(40).child(div().absolute().left_4().top_0().size_4().bg(rgb(0x112233))).child(div().absolute().right_2().top_0().size_2().bg(rgb(0x332211)))).child(div().text_left().child("ab"));
    let new = || div().w(150).bg(rgb(0xEEEEEE)).child(div().ps_4().pe_1().ms_3().me_2().bg(rgb(0xCCCCCC)).text_end().child(long)).child(div().relative().h(40).child(div().absolute().start_4().top_0().size_4().bg(rgb(0x112233))).child(div().absolute().end_2().top_0().size_2().bg(rgb(0x332211)))).child(div().text_start().child("ab"));
    let one = shot_ui(&mut built(old()), SIZE);
    assert!(one == shot_ui(&mut built(new()), SIZE));
    assert!(turned(built(old())) == turned(built(new())));
    // the padding is at the other side
    assert_eq!((one.at(2, 2), turned(built(new())).at(SIZE.0 - 3, 2)), (0xEEEEEE, 0xEEEEEE));
    let mut twins = Twins::new(SIZE, || built(new().rounded_l_lg().border_l_1()));
    twins.check("a box");
}

/// An icon turns over when it means a side of the line, unless the app says it means one of the screen.
#[test]
fn an_upright_icon() {
    let one = |upright: bool| {
        let i = icon(Icon::Left).side(20);
        built(div().p(10).child(if upright { i.upright() } else { i }))
    };
    let cell = |s: &Shot, x: i32| -> Vec<u32> { (0..24).flat_map(|y| (0..24).map(move |i| (x + i, 8 + y))).map(|(x, y)| s.at(x, y)).collect() };
    let ltr = shot_ui(&mut one(false), SIZE);
    assert!(ltr == shot_ui(&mut one(true), SIZE));
    let there = SIZE.0 - 8 - 24;
    let turned_over: Vec<u32> = cell(&ltr, 8).chunks(24).flat_map(|row| row.iter().rev().copied()).collect();
    assert_ne!(turned_over, cell(&ltr, 8));
    assert_eq!(cell(&turned(one(true)), there), cell(&ltr, 8));
    assert_eq!(cell(&turned(one(false)), there), turned_over);
}

/// The lines of a paragraph keep its direction and the forms of its letters.
#[test]
fn lines_of_a_paragraph() {
    for rtl in [false, true] {
        let log = std::rc::Rc::default();
        let engine = Calls { engine: BlockText::default(), log: std::rc::Rc::clone(&log) };
        let mut ui = Ui::new(Env::new(Box::<Plain>::default(), Box::<Plain>::default(), Box::new(engine)), Flex::column());
        let text = format!("{SHALOM} abc de! {SALAM}{SALAM}\nend");
        let root = ui.root();
        // seven letters a line: the last word is broken
        div().w(42).child(text.as_str()).build(&mut ui, root);
        ui.set_host_direction(rtl);
        ui.resize(SIZE.0, SIZE.1);
        let _ = shot_ui(&mut ui, SIZE);
        log.borrow_mut().clear();
        let _ = shot_ui(&mut ui, SIZE);
        let drawn: Vec<String> = log.borrow().iter().filter_map(|c| if let Call::Draw(_, s, turned) = c { assert!(!turned); Some(s.clone()) } else { None }).collect();
        // a line with no letter of the script goes as its paragraph
        assert_eq!(drawn[..2], ["\u{5DD}\u{5D5}\u{5DC}\u{5E9}".to_string(), "!abc de".into()], "{drawn:?}");
        assert_eq!(drawn.last().unwrap(), "end");
        // broken inside a word, its parts are joined as in one piece
        let whole: String = drawn[2..drawn.len() - 1].iter().rev().map(String::as_str).collect();
        assert_eq!(whole, "\u{FEE1}\u{FEFC}\u{FEB4}\u{FEDF}\u{FE8E}\u{FEE3}\u{FEFC}\u{FEB4}\u{FEDF}\u{FE8D}");
        assert_partial_repaint(&mut ui, SIZE);
    }
}

/// A text cut at some lines ends with the dots at the end of its paragraph, and a box is as wide as its lines.
#[test]
fn a_clamped_text() {
    for rtl in [false, true] {
        let mut ui = built(div().w(60).child(div().line_clamp(2).child(format!("{SALAM} {SALAM} {SALAM}\nabc"))));
        ui.set_host_direction(rtl);
        assert_partial_repaint(&mut ui, SIZE);
    }
    // the width of a line is that of its joined letters
    let mut ui = built(div());
    let text = format!("{SALAM}{SALAM}");
    let half = ui.env.width(TextRole::Body, SALAM);
    assert_eq!(ui.env.width(TextRole::Body, &text), 2 * half);
    assert!(unit::starts(&text, SALAM.len()));
}
