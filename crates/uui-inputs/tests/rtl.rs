// SPDX-License-Identifier: MPL-2.0

//! Fields in windows of both directions, with text of both: the caret, a press and a selection are where the
//! letters are, and the arrows go where they point (`docs/rtl.md` §3 and §4).

use uui_core::{
    AccessAction, AccessLine, Action, Align, Button as Pointer, Direction, Env, Flex, Key, Mods, NodeId, Scale, Ui, Widget, unit,
};
use uui_controls::Icon;
use uui_inputs::*;
use uui_testkit::{BlockText, Plain, Shot, Twins, assert_accessible, assert_partial_repaint, press, shot, shot_ui};
use uui_text::TextEngine;
use uui_text_web::WebText;

const SHIFT: Mods = Mods { shift: true, ctrl: false, alt: false, meta: false };
const CTRL: Mods = Mods { shift: false, ctrl: true, alt: false, meta: false };
const SIZE: (i32, i32) = (400, 300);
const SELECTED: u32 = 0x3060C0;
const INK: u32 = 0x202020;

const SHALOM: &str = "\u{5E9}\u{5DC}\u{5D5}\u{5DD}";
const SALAM: &str = "\u{627}\u{644}\u{633}\u{644}\u{627}\u{645}";

/// A component alone, with the focus. The advances are whole pixels, or have fractions.
fn alone(rtl: bool, fractions: bool, widget: impl Widget) -> (Ui, NodeId) {
    let engine: Box<dyn TextEngine> = if fractions { Box::<WebText>::default() } else { Box::<BlockText>::default() };
    let mut ui = Ui::new(Env::new(Box::new(Plain::default()), Box::new(Plain::default()), engine), Flex::column().pad(8).align(Align::Start));
    ui.resize(SIZE.0, SIZE.1);
    ui.set_host_direction(rtl);
    let id = ui.add(ui.root(), widget);
    ui.layout();
    ui.focus_on(Some(id));
    (ui, id)
}

/// Every direction of the window and every engine.
fn windows(mut f: impl FnMut(bool, bool)) {
    for rtl in [false, true] {
        for fractions in [false, true] {
            f(rtl, fractions);
        }
    }
}

fn lines(ui: &mut Ui, id: NodeId) -> Vec<AccessLine> {
    assert_accessible(ui);
    ui.access_text(id).unwrap().lines
}

fn caret(ui: &mut Ui, id: NodeId) -> usize {
    ui.access_text(id).unwrap().caret
}

fn put(ui: &mut Ui, id: NodeId, at: usize) {
    assert!(ui.access_do(id, None, AccessAction::Select(at, at)));
}

fn tap(ui: &mut Ui, x: i32, y: i32) {
    ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
    ui.pointer_up(x, y);
}

fn typed(ui: &mut Ui, text: &str) {
    text.chars().for_each(|c| _ = ui.type_char(c));
}

/// An arrow of the keyboard, to the right of the screen or to the left.
fn arrow(right: bool) -> Key {
    if right { Key::Right } else { Key::Left }
}

/// The column of the caret, found by its blink.
fn caret_column(ui: &mut Ui) -> Option<i32> {
    let lit = shot_ui(ui, SIZE);
    let due = ui.next_wake().expect("blinks");
    ui.tick(due);
    let dark = shot_ui(ui, SIZE);
    let due = ui.next_wake().expect("blinks");
    ui.tick(due);
    lit.pixels.iter().zip(&dark.pixels).position(|(a, b)| a != b).map(|i| i as i32 % SIZE.0)
}

/// Texts with all that a line may have.
fn texts() -> Vec<String> {
    vec![
        "Plain, 12".into(),
        SHALOM.into(),
        format!("abc {SHALOM} de"),
        format!("{SHALOM} abc 12.5 (x)"),
        format!("{SALAM} 12 {SALAM}"),
        // points and vowels, a joiner and a control
        "\u{5E9}\u{5C1}\u{5B8}\u{5DC}\u{5D5}\u{5B9}\u{5DD}!".into(),
        "\u{644}\u{64E}\u{627}\u{64B} \u{645}\u{6CC}\u{200C}\u{62E}".into(),
        format!("ab\u{200F}{SHALOM}\u{200E}, c"),
        "+\u{669}\u{668} \u{662}\u{661}".into(),
    ]
}

fn stops(text: &str) -> Vec<usize> {
    (0..=text.len()).filter(|i| text.is_char_boundary(*i) && unit::starts(text, *i)).collect()
}

type Make = fn(&str) -> Box<dyn FnOnce(bool, bool) -> (Ui, NodeId)>;

/// The three kinds of field with a text in them.
const KINDS: [Make; 3] = [
    |t| {
        let w = TextField::new("Name").text(t);
        Box::new(|a, b| alone(a, b, w))
    },
    |t| {
        let w = TextArea::new("Name").text(t);
        Box::new(|a, b| alone(a, b, w))
    },
    |t| {
        let t = t.to_string();
        Box::new(move |a, b| {
            let (mut ui, id) = alone(a, b, ChipField::new("Name").chips(["one"]).width(300));
            typed(&mut ui, &t);
            (ui, id)
        })
    },
];

#[test]
fn a_press_the_caret_and_a_selection_are_where_the_letters_are() {
    windows(|rtl, fractions| {
        for text in texts() {
            for make in KINDS {
                let (mut ui, id) = make(&text)(rtl, fractions);
                let line = lines(&mut ui, id).remove(0);
                let y = (line.rect[1] + line.rect[3]) / 2;
                let places: Vec<usize> = text.char_indices().map(|c| c.0).collect();
                let stops = stops(&text);
                for (n, at) in places.iter().enumerate().filter(|p| stops.contains(p.1)) {
                    let (from, to) = line.cell(n);
                    if to - from < 3 {
                        continue;
                    }
                    // the first side of it is where the caret goes before it
                    let first = line.edges[n];
                    let pixel = if first == from { from } else { to - 1 };
                    tap(&mut ui, pixel, y);
                    assert_eq!(caret(&mut ui, id), *at, "{text:?}, rtl {rtl}");
                    // a caret is drawn after its place, in the sense of the window
                    assert_eq!(caret_column(&mut ui), Some(if rtl { first - 1 } else { first }), "{text:?} at {at}, rtl {rtl}");
                    let pixel = if first == from { to - 1 } else { from };
                    tap(&mut ui, pixel, y);
                    let next = stops[stops.iter().position(|s| s == at).unwrap() + 1];
                    assert_eq!(caret(&mut ui, id), next, "{text:?}, rtl {rtl}");
                    // selected from the one before it: both of them, and nothing else
                    let before = stops[..stops.len() - 1].iter().rfind(|s| *s < at).copied().unwrap_or(0);
                    assert!(ui.access_do(id, None, AccessAction::Select(before, next)));
                    let s = shot_ui(&mut ui, SIZE);
                    let band = letters_top(&mut ui, line.rect);
                    let inside = |x: i32| places.iter().enumerate().any(|(i, p)| (before..next).contains(p) && (line.cell(i).0..line.cell(i).1).contains(&x));
                    // no letter is so high, but the caret is there too
                    for x in (line.rect[0]..line.rect[2]).filter(|x| s.at(*x, band) != INK) {
                        assert_eq!(s.at(x, band) == SELECTED, inside(x), "{text:?} {before}..{next} at {x}, rtl {rtl}");
                    }
                }
            }
        }
    });
}

/// A row of a selection that no letter reaches.
fn letters_top(ui: &mut Ui, r: [i32; 4]) -> i32 {
    ui.env.letters(uui_core::TextRole::Body, r).0
}

#[test]
fn a_long_value_scrolls_to_the_caret_and_rests_at_its_start() {
    windows(|rtl, fractions| {
        for text in ["abcdefghij".repeat(4), SHALOM.repeat(10), format!("{SHALOM} abc ").repeat(5)] {
            let (mut ui, id) = alone(rtl, fractions, TextField::new("Name").width(80).text(&text));
            let r = ui.rect(id);
            let stops = stops(&text);
            for at in stops.iter().chain(stops.iter().rev()) {
                put(&mut ui, id, *at);
                let x = caret_column(&mut ui).unwrap_or_else(|| panic!("{text:?} at {at}, rtl {rtl}: no caret"));
                assert!(r[0] < x && x < r[2]);
            }
            ui.focus_on(None);
            let line = lines(&mut ui, id).remove(0);
            let (from, to) = line.cell(0);
            assert!(r[0] < from && to < r[2] && to - from >= 6, "the first letter shows: {from}..{to} of {r:?}, {text:?}, rtl {rtl}");
            // what is told is what is painted
            let s = shot_ui(&mut ui, SIZE);
            let y = (line.rect[1] + line.rect[3]) / 2;
            assert_eq!(s.at(from + 2, y), INK);
        }
    });
}

/// First and last column with letters in some rows.
fn ink(s: &Shot, from: i32, to: i32, r: [i32; 4]) -> Option<(i32, i32)> {
    let has = |x: &i32| (from..to).any(|y| s.at(*x, y) == INK);
    Some(((r[0] + 1..r[2] - 1).find(has)?, (r[0] + 1..r[2] - 1).rfind(has)?))
}

/// The spaces at the end of a line do not push it, in lines against the window: its first letter is at the start edge.
#[test]
fn lines_against_the_window_keep_their_first_letter() {
    windows(|rtl, fractions| {
        let word = if rtl { "word" } else { SHALOM };
        for width in 90..130 {
            for spaces in 1..4 {
                let gap = " ".repeat(spaces);
                let (mut ui, id) = alone(rtl, fractions, TextArea::new("Notes").rows(6).width(width).text(&format!("{word}{gap}{word}{gap}{word}, {word}")));
                ui.focus_on(None);
                let s = shot_ui(&mut ui, SIZE);
                let r = ui.rect(id);
                // the padding is 6, and the bar 15 at the end
                let area = [r[0] + if rtl { 21 } else { 6 }, r[1], r[2] - if rtl { 6 } else { 21 }, r[3]];
                for l in lines(&mut ui, id) {
                    let Some((first, last)) = ink(&s, l.rect[1] + 4, l.rect[3] - 4, r) else { continue };
                    let (at, edge) = if rtl { (area[2] - 1 - last, last) } else { (first - area[0], first) };
                    // a block leaves its last column, and a line rounds up
                    assert!((0..=2).contains(&at), "{at} at {edge} of {area:?} in {width}, rtl {rtl}");
                }
                // before that letter the caret shows, also when the line is full
                ui.focus_on(Some(id));
                put(&mut ui, id, 0);
                assert!(caret_column(&mut ui).is_some_and(|x| area[0] <= x && x < area[2]), "rtl {rtl}");
                // typing on at the end of a full line pushes nothing
                ui.key(Key::End, CTRL);
                for _ in 0..12 {
                    typed(&mut ui, " ");
                    let last = lines(&mut ui, id).pop().unwrap();
                    let (from, to) = last.cell(0);
                    assert!(area[0] <= from && to <= area[2], "{from}..{to} of {area:?}, rtl {rtl}");
                    assert!(caret_column(&mut ui).is_some_and(|x| area[0] <= x && x < area[2]), "rtl {rtl}");
                }
            }
        }
    });
}

/// Lam and alef are one glyph and two stops.
#[test]
fn lam_and_alef() {
    windows(|rtl, fractions| {
        for text in ["\u{644}\u{627}", "\u{644}\u{64E}\u{627}\u{64B}"] {
            let alef = text.find('\u{627}').unwrap();
            let field = || alone(rtl, fractions, TextField::new("Name").text(text));
            let value = |ui: &Ui, id| ui.get::<TextField>(id).unwrap().value().to_string();
            let (mut ui, id) = field();
            // to the left is on, in both windows
            press(&mut ui, Key::Home);
            for at in [alef, text.len(), text.len()] {
                press(&mut ui, Key::Left);
                assert_eq!(caret(&mut ui, id), at);
            }
            for at in [alef, 0, 0] {
                press(&mut ui, Key::Right);
                assert_eq!(caret(&mut ui, id), at);
            }
            let line = lines(&mut ui, id).remove(0);
            let (lam, last) = (line.cell(0), line.cell(text[..alef].chars().count()));
            assert_eq!(lam.0, last.1);
            for (x, at) in [(lam.1 - 1, 0), (lam.0, alef), (last.1 - 1, alef), (last.0, text.len())] {
                tap(&mut ui, x, (line.rect[1] + line.rect[3]) / 2);
                assert_eq!(caret(&mut ui, id), at, "rtl {rtl}");
            }
            // Delete takes a letter with its marks, and Backspace the last character
            press(&mut ui, Key::Home);
            press(&mut ui, Key::Delete);
            assert_eq!(value(&ui, id), text[alef..]);
            let (mut ui, id) = field();
            press(&mut ui, Key::Backspace);
            let last = text.char_indices().next_back().unwrap().0;
            assert_eq!(value(&ui, id), text[..last]);
        }
    });
}

/// What an arrow crosses is what a reader reads as a character, and what it crosses with Ctrl, a word.
#[test]
fn the_caret_goes_by_the_units_of_the_reader() {
    for rtl in [false, true] {
        for text in texts() {
            let (mut ui, id) = alone(rtl, false, TextField::new("Name").text(&text));
            let against = ui.env.is_text_rtl(&text);
            press(&mut ui, Key::Home);
            let mut seen = vec![0];
            while *seen.last().unwrap() < text.len() {
                press(&mut ui, arrow(!against));
                seen.push(caret(&mut ui, id));
            }
            assert_eq!(seen, stops(&text), "{text:?}");
            for at in stops(&text).into_iter().rev().skip(1) {
                press(&mut ui, arrow(against));
                assert_eq!(caret(&mut ui, id), at, "{text:?}");
            }
            let words: Vec<usize> = (1..text.len()).filter(|i| text.is_char_boundary(*i) && unit::starts_word(&text, *i)).chain([text.len()]).collect();
            for at in words {
                ui.key(arrow(!against), CTRL);
                assert_eq!(caret(&mut ui, id), at, "{text:?}");
            }
        }
    }
}

#[test]
fn numbers_alone_are_as_they_were_written() {
    for rtl in [false, true] {
        for text in ["-5", "50%", "+972 3 555", "-\u{6F5}", "+\u{669}\u{668} \u{662}\u{661}"] {
            let (mut ui, id) = alone(rtl, false, TextField::new("Name").text(text));
            let line = lines(&mut ui, id).remove(0);
            assert!(!line.rtl && line.edges.windows(2).all(|w| w[0] < w[1]), "{text:?}: {:?}", line.edges);
            press(&mut ui, Key::Home);
            press(&mut ui, Key::Right);
            assert_eq!(caret(&mut ui, id), 1);
        }
        // a number is at the start of the window
        let (mut ui, id) = alone(rtl, false, NumberField::new("Copies", -9, 9).value(-5));
        let (line, r) = (lines(&mut ui, id).remove(0), ui.rect(id));
        assert_eq!(if rtl { r[2] - line.rect[2] } else { line.rect[0] - r[0] }, 6);
        // and its unit is after it
        let (mut ui, id) = alone(rtl, false, NumberField::new("Left", -900, 900).decimals(2).unit("cm").value(-125));
        let line = lines(&mut ui, id).remove(0);
        assert!(!line.rtl && line.edges.windows(2).all(|w| w[0] < w[1]), "{:?}", line.edges);
    }
}

/// An arrow that is held goes on through paragraphs of both directions, and the other one goes back the same way.
#[test]
fn a_held_arrow_goes_through_the_paragraphs() {
    let text = format!("one\n{SHALOM}\n\ntwo\n{SALAM}");
    let all = stops(&text);
    for rtl in [false, true] {
        let (mut ui, id) = alone(rtl, false, TextArea::new("Notes").rows(6).text(&text));
        for (start, right) in [(0, true), (text.find('\u{5E9}').unwrap(), false), (text.rfind('\u{627}').unwrap(), false)] {
            put(&mut ui, id, start);
            let from = all.iter().position(|s| *s == start).unwrap();
            for at in all[from + 1..].iter().chain([&text.len()]) {
                press(&mut ui, arrow(right));
                assert_eq!(caret(&mut ui, id), *at, "rtl {rtl} from {start}");
            }
            for at in all[..all.len() - 1].iter().rev() {
                press(&mut ui, arrow(!right));
                assert_eq!(caret(&mut ui, id), *at, "rtl {rtl} from {start}");
            }
        }
        // in an empty line the arrows go as the window
        let empty = text.find("\n\n").unwrap() + 1;
        put(&mut ui, id, empty);
        press(&mut ui, arrow(!rtl));
        assert_eq!(caret(&mut ui, id), empty + 1);
        // anything else ends it: here the arrows go by the English line again
        press(&mut ui, Key::Home);
        press(&mut ui, Key::Right);
        assert_eq!(caret(&mut ui, id), empty + 2);
    }
}

/// The bullets go as the window: neither they nor the keys tell what is written.
#[test]
fn a_password_does_not_tell_its_script() {
    for rtl in [false, true] {
        let mut seen = Vec::new();
        // the last one has marks
        for text in ["abcd", SHALOM, "\u{5E9}\u{5C1}\u{5B8}\u{5DC}"] {
            let (mut ui, id) = alone(rtl, false, TextField::new("Password").password().text(text));
            let mut told = vec![format!("{:?}", lines(&mut ui, id))];
            for key in [Key::Home, arrow(!rtl), arrow(!rtl), arrow(rtl), arrow(!rtl), Key::End] {
                press(&mut ui, key);
                told.push(format!("{} {:?}", caret(&mut ui, id), caret_column(&mut ui)));
            }
            assert_eq!(caret(&mut ui, id), 12);
            let line = lines(&mut ui, id).remove(0);
            tap(&mut ui, line.cell(1).1 - 1, line.rect[1] + 5);
            assert_eq!(caret(&mut ui, id), if rtl { 3 } else { 6 });
            press(&mut ui, Key::Home);
            press(&mut ui, Key::Delete);
            told.push(format!("{:?}", lines(&mut ui, id)));
            seen.push(told);
        }
        assert_eq!(seen[0], seen[1]);
        assert_eq!(seen[0], seen[2]);
    }
}

/// The direction the app gave is the one of the keys and of the drawing.
#[test]
fn a_field_with_a_direction() {
    let path = format!("{SHALOM}/ab-1");
    for rtl in [false, true] {
        let first = SHALOM.len() - 2;
        // as the letters say, the slash is at the left of the first word; from left to right it is at its right
        for (direction, right) in [(Direction::Auto, false), (Direction::Rtl, false), (Direction::Ltr, true)] {
            let slash = SHALOM.chars().count();
            let (mut ui, id) = alone(rtl, false, TextField::new("Path").direction(direction).text(&path));
            let line = lines(&mut ui, id).remove(0);
            assert_eq!(line.cell(slash).0 > line.cell(0).0, right, "{direction:?}");
            let (mut area, other) = alone(rtl, false, TextArea::new("Path").direction(direction).text(&path));
            let l = lines(&mut area, other).remove(0);
            assert_eq!(l.cell(slash).0 > l.cell(0).0, right, "{direction:?}");
            for (ui, id) in [(&mut ui, id), (&mut area, other)] {
                put(ui, id, first);
                press(ui, arrow(right));
                assert_eq!(caret(ui, id), first + 2, "{direction:?}, rtl {rtl}");
            }
        }
        let (mut ui, id) = alone(rtl, false, TextField::new("Code").direction(Direction::Rtl).text("12-34"));
        assert!(lines(&mut ui, id)[0].rtl);
        press(&mut ui, Key::Home);
        press(&mut ui, Key::Left);
        assert!(caret(&mut ui, id) > 0);
    }
}

/// The chips are reached from the side of the text where they are, and only from it.
#[test]
fn arrows_and_the_chips_before_a_text() {
    for rtl in [false, true] {
        for text in ["", "abc", SHALOM, "12"] {
            let (mut ui, id) = alone(rtl, false, ChipField::new("To").chips(["one", "two"]).width(300));
            typed(&mut ui, text);
            let (to_chips, away) = (arrow(rtl), arrow(!rtl));
            let on = |ui: &mut Ui| ui.access().into_iter().find(|n| n.id == id && n.item.is_none()).unwrap().access.active_item;
            for start in [0, text.len()] {
                put(&mut ui, id, start);
                // away from them it stops at the far end
                for _ in 0..6 {
                    press(&mut ui, away);
                    assert_eq!(on(&mut ui), None);
                }
                let against = !text.is_empty() && rtl != ui.env.is_text_rtl(text);
                assert_eq!(caret(&mut ui, id), if against { 0 } else { text.len() }, "{text:?}, rtl {rtl}");
                for _ in text.chars() {
                    press(&mut ui, to_chips);
                    assert_eq!(on(&mut ui), None, "{text:?}, rtl {rtl}");
                }
                for chip in [Some(1), Some(0), Some(0)] {
                    press(&mut ui, to_chips);
                    assert_eq!(on(&mut ui), chip, "{text:?}, rtl {rtl}");
                }
                press(&mut ui, away);
                press(&mut ui, away);
                assert_eq!(on(&mut ui), None);
            }
            // a selection is no place to leave from
            ui.key(Key::Letter('a'), CTRL);
            press(&mut ui, to_chips);
            assert_eq!(on(&mut ui), text.is_empty().then_some(1));
            press(&mut ui, Key::Escape);
            // Backspace goes by the text
            put(&mut ui, id, 0);
            press(&mut ui, Key::Backspace);
            press(&mut ui, Key::Backspace);
            assert_eq!(ui.get::<ChipField>(id).unwrap().values(), ["one"]);
        }
    }
}

/// Up and Down keep the place on the screen, over lines of the other direction too.
#[test]
fn up_and_down_keep_the_column() {
    windows(|rtl, fractions| {
        let text = format!("abcdefgh\n{SHALOM}{SHALOM}\nab {SHALOM} c\nabcdefgh");
        let (mut ui, id) = alone(rtl, fractions, TextArea::new("Notes").rows(6).text(&text));
        let lines = lines(&mut ui, id);
        for at in 0..=8 {
            put(&mut ui, id, at);
            let from = caret_column(&mut ui).unwrap();
            for line in &lines[1..] {
                press(&mut ui, Key::Down);
                let now = caret_column(&mut ui).unwrap();
                let there = from.clamp(line.rect[0] - 1, line.rect[2]);
                // half a letter, and what the edges round
                assert!((now - there).abs() <= 5, "{at}: {now} and not {there}, rtl {rtl}");
            }
            assert_eq!(caret(&mut ui, id), text.len() - 8 + at);
        }
    });
}

/// Numbers that look like chance, the same in every run.
struct Dice(u32);

impl Dice {
    fn roll(&mut self, of: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as usize % of
    }
}

/// Paints in `kept` what the damage asks for, and tells the first pixel that is not as it should be.
fn wrong_after(ui: &mut Ui, kept: &mut Shot) -> Option<(i32, i32)> {
    for d in ui.take_damage() {
        let part = shot(SIZE.0, SIZE.1, 0xFF00FF, |t| {
            t.set_clip(d);
            ui.paint(t);
        });
        for y in d[1]..d[3] {
            for x in d[0]..d[2] {
                kept.pixels[(y * SIZE.0 + x) as usize] = part.at(x, y);
            }
        }
    }
    let whole = shot_ui(ui, SIZE);
    kept.pixels.iter().zip(&whole.pixels).position(|(a, b)| a != b).map(|i| (i as i32 % SIZE.0, i as i32 / SIZE.0))
}

/// The spaces before a wrapped line push the one above only when its paragraph ends there.
#[test]
fn a_line_is_painted_when_its_paragraph_ends_there() {
    for rtl in [false, true] {
        for width in 60..140 {
            for spaces in 1..4 {
                let text = format!("word{}longword", " ".repeat(spaces));
                let (mut ui, id) = alone(rtl, false, TextArea::new("Notes").rows(5).width(width).text(&text));
                put(&mut ui, id, 4 + spaces);
                let mut kept = shot_ui(&mut ui, SIZE);
                ui.take_damage();
                for key in [Key::Enter, Key::Backspace] {
                    press(&mut ui, key);
                    assert_eq!(wrong_after(&mut ui, &mut kept), None, "{key:?} in {width} after {spaces}, rtl {rtl}");
                }
            }
        }
    }
}

/// The same text in place of what is selected takes the selection away, and that is painted.
#[test]
fn a_paste_of_what_is_selected_is_painted() {
    for rtl in [false, true] {
        let (mut ui, id) = alone(rtl, false, TextField::new("Name").text("ab cd"));
        assert!(ui.access_do(id, None, AccessAction::Select(2, 3)));
        let mut kept = shot_ui(&mut ui, SIZE);
        ui.take_damage();
        while ui.poll().is_some() {}
        ui.paste(" ");
        assert_eq!((caret(&mut ui, id), wrong_after(&mut ui, &mut kept)), (3, None));
        assert!(ui.poll().is_none(), "nothing was edited");
    }
}

/// Beside the letters is the end of the line there, so a drag over all of it selects all of it.
#[test]
fn a_drag_over_a_mixed_line_selects_all_of_it() {
    windows(|rtl, fractions| {
        for text in texts() {
            for make in KINDS {
                let (mut ui, id) = make(&text)(rtl, fractions);
                let line = lines(&mut ui, id).remove(0);
                let (y, left, right) = ((line.rect[1] + line.rect[3]) / 2, line.rect[0] - 3, line.rect[2] + 2);
                for (from, to) in [(left, right), (right, left)] {
                    ui.pointer_down(from, y, 1, Pointer::Main, Mods::default());
                    // where a reader is told the same point is
                    assert_eq!(caret(&mut ui, id), if (from == left) != line.rtl { 0 } else { text.len() }, "{text:?}, rtl {rtl}");
                    ui.pointer_move(to, y);
                    ui.pointer_up(to, y);
                    let told = ui.access_text(id).unwrap();
                    assert_eq!((told.anchor.min(told.caret), told.anchor.max(told.caret)), (0, text.len()), "{text:?}, rtl {rtl}");
                }
            }
        }
    });
}

/// A caret at the edge of a full line is in the area, and the one that is told is the one that is drawn.
#[test]
fn the_caret_is_seen_and_told_wherever_it_is() {
    windows(|rtl, fractions| {
        for text in [format!("abc de {SHALOM}"), format!("{SHALOM} abc {SHALOM} de"), format!("{SHALOM} {SHALOM} {SHALOM}")] {
            for width in 60..180 {
                let (mut ui, id) = alone(rtl, fractions, TextArea::new("Notes").rows(6).width(width).text(&text));
                for at in stops(&text) {
                    put(&mut ui, id, at);
                    for key in [Key::Left, Key::Right] {
                        press(&mut ui, key);
                        let told = ui.access_text(id).unwrap();
                        let seen = caret_column(&mut ui).unwrap_or_else(|| panic!("{text:?} in {width} at {}, rtl {rtl}: no caret", told.caret));
                        assert_eq!(told.x - i32::from(rtl), seen, "{text:?} in {width} at {}, rtl {rtl}", told.caret);
                    }
                }
            }
        }
        // after typing before a word of the other direction, it is by what was typed
        let (mut ui, id) = make_field(rtl, fractions, &format!("abc {SHALOM}"));
        put(&mut ui, id, 4);
        typed(&mut ui, "x ");
        let told = ui.access_text(id).unwrap();
        assert_eq!(told.x - i32::from(rtl), caret_column(&mut ui).unwrap());
        assert!(told.x != told.lines[0].edges[6]);
    });
}

fn make_field(rtl: bool, fractions: bool, text: &str) -> (Ui, NodeId) {
    alone(rtl, fractions, TextField::new("Name").text(text))
}

/// Any edit paints all that it changes: a letter may turn over or join the other lines of its paragraph.
#[test]
fn edits_paint_all_that_they_change() {
    let pieces = ["a", "word ", "word   ", SHALOM, "\u{627}", "\u{644}", "\u{64E}", " ", "\n", "(12)", "\u{200F}", "\u{5D0} b "];
    for seed in 0..40 {
        let mut dice = Dice(seed);
        let (rtl, fractions) = (seed % 2 == 1, seed % 4 > 1);
        let area = seed % 5 != 0;
        let (mut ui, _) = if area { alone(rtl, fractions, TextArea::new("Notes").rows(5).width(130)) } else { alone(rtl, fractions, ChipField::new("To").width(150).chips(["one"])) };
        if seed % 3 == 0 {
            ui.set_scale(Scale::ratio(5, 4));
        }
        let mut kept = shot_ui(&mut ui, SIZE);
        ui.take_damage();
        for step in 0..60 {
            let mods = if dice.roll(4) == 0 { SHIFT } else { Mods::default() };
            let act = dice.roll(12);
            match act {
                0..=3 => ui.paste(pieces[dice.roll(pieces.len())]),
                4 => _ = ui.type_char(['x', '\u{5D1}', '\u{633}', ' '][dice.roll(4)]),
                5..=7 => _ = ui.key([Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End][dice.roll(6)], mods),
                8 => _ = ui.key([Key::Backspace, Key::Delete, Key::Enter][dice.roll(3)], Mods::default()),
                9 => tap(&mut ui, 8 + dice.roll(130) as i32 + if rtl { 254 } else { 0 }, 10 + dice.roll(90) as i32),
                10 => _ = ui.wheel(if rtl { 380 } else { 20 }, 20, [-20, 20][dice.roll(2)]),
                _ => ui.tick(ui.env.clock + 600),
            }
            // what is scrolled is told apart here: all is painted from the damage alone
            let wrong = wrong_after(&mut ui, &mut kept);
            assert_eq!(wrong, None, "seed {seed}, step {step}, act {act}, rtl {rtl}");
            assert_accessible(&mut ui);
        }
        assert_partial_repaint(&mut ui, SIZE);
    }
}

/// Nothing here knows of the direction but the text that is written in: without the focus the two windows are one picture.
#[test]
fn the_same_fields_turned_over() {
    let build = || {
        let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).gap(6));
        let root = ui.root();
        ui.add(root, TextField::new("Name").kind(uui_core::FieldKind::Outlined).leading(Icon::Search).trailing(Icon::Close, "Clear").placeholder("Any"));
        ui.add(root, NumberField::new("Copies", 0, 9).value(3));
        ui.add(root, Select::new("Size", ["Small", "Large"]).selected(1).helper("Of the page"));
        ui.add(root, ComboBox::new("Fruit", ["Apple", "Cherry"]));
        ui.add(root, Chip::new("Unread").filter(true).removable());
        ui.add(root, SegmentedButton::new("View", &["Day", "Week", "Month"]).selected(0));
        ui.add(root, ChipField::new("To").chips(["Ann", "Bob"]));
        ui
    };
    let mut twins = Twins::new(SIZE, build);
    twins.check("at rest");
    for id in twins.ltr.tab_order() {
        let r = twins.ltr.rect(id);
        let y = r[3] - 14;
        for x in [r[0] + 10, r[0] + 60, r[2] - 10] {
            twins.move_to(x, y);
            twins.check("under the pointer");
        }
    }
    // keys and a list: all but the caret
    for n in [2, 4, 5] {
        let id = twins.ltr.tab_order()[n];
        twins.each(|ui| ui.focus_on(Some(id)));
        for key in [Key::Right, Key::Right, Key::Left, Key::Enter, Key::Down, Key::Enter] {
            twins.key(key, Mods::default());
            twins.check(&format!("{n} after {key:?}"));
            let told = twins.each(|ui| std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect::<Vec<Action>>());
            assert_eq!(told.0, told.1);
        }
    }
}
