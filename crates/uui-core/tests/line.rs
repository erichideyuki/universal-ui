// SPDX-License-Identifier: MPL-2.0

//! Lines whose letters go both ways: what the text engine gets, and that a caret, a press and a
//! selection are where the letters are, in windows of both directions. The text engines are two, one of whole
//! pixels and one of fractions.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::*;
use uui_testkit::{BlockText, Call, Calls, Plain, Shot, shot};
use uui_text::{Text, TextEngine};
use uui_text_web::WebText;

const ROLE: TextRole = TextRole::Body;
const W: i32 = 400;

/// Hebrew `shalom`, Arabic `as-salam`, whose lam and alef are one glyph.
const SHALOM: &str = "\u{5E9}\u{5DC}\u{5D5}\u{5DD}";
const SALAM: &str = "\u{627}\u{644}\u{633}\u{644}\u{627}\u{645}";

struct Bench {
    ui: Ui,
    log: Rc<RefCell<Vec<Call>>>,
}

fn bench(fractions: bool, rtl: bool) -> Bench {
    let log = Rc::default();
    let engine: Box<dyn TextEngine> = if fractions { Box::new(Calls { engine: WebText::default(), log: Rc::clone(&log) }) } else { Box::new(Calls { engine: BlockText::default(), log: Rc::clone(&log) }) };
    let mut ui = Ui::new(Env::new(Box::new(Plain::default()), Box::new(Plain::default()), engine), Stack);
    ui.resize(W, 40);
    if rtl {
        ui.set_direction(Direction::Rtl);
    }
    Bench { ui, log }
}

/// Every engine and direction of the window.
fn benches(mut f: impl FnMut(&mut Bench, bool)) {
    for fractions in [false, true] {
        for rtl in [false, true] {
            f(&mut bench(fractions, rtl), rtl);
        }
    }
}

impl Bench {
    /// Draws in `r`, a rectangle as a component sees it, and gives what is on the screen.
    fn draw<'a>(&mut self, run: impl Into<Run<'a>>, r: Rect, align: Align) -> Shot {
        self.log.borrow_mut().clear();
        let (rtl, run) = (self.ui.is_rtl(), run.into());
        let env = &mut self.ui.env;
        shot(W, 40, 0xFFFFFF, |t| {
            if rtl { env.draw_text(&mut Mirror { target: t, sum: W }, ROLE, run, r, align, 0) } else { env.draw_text(t, ROLE, run, r, align, 0) }
        })
    }

    /// What was drawn last, from left to right, and where.
    fn drawn(&self) -> (i32, String) {
        let found = self.log.borrow().iter().rev().find_map(|c| match c {
            Call::Draw(x, text, turned) => {
                assert!(!turned, "letters are never turned over");
                Some((*x, text.clone()))
            }
            Call::Advances(_) => None,
        });
        found.expect("something was drawn")
    }

    /// The text that is drawn when there is room for all of it.
    fn order<'a>(&mut self, run: impl Into<Run<'a>>) -> String {
        self.draw(run, [0, 0, W, 40], Align::Start);
        self.drawn().1
    }
}

impl Bench {
    /// The same; of an empty one nothing is drawn.
    fn order_or_none(&mut self, run: Run<'_>) -> String {
        if run.as_str().is_empty() { String::new() } else { self.order(run) }
    }
}

/// First and last column with ink.
fn ink(s: &Shot) -> Option<(i32, i32)> {
    let has = |x: &i32| (0..s.height).any(|y| s.at(*x, y) != 0xFFFFFF);
    Some(((0..s.width).find(has)?, (0..s.width).rfind(has)?))
}

#[test]
fn a_plain_text_gives_the_engine_the_calls_it_always_did() {
    let mut b = bench(false, false);
    b.draw("Open file", [10, 0, 390, 40], Align::Start);
    assert_eq!(*b.log.borrow(), [Call::Advances("Open file".into()), Call::Draw(10, "Open file".into(), false)]);
    // 6 pixels a character
    b.draw("Open file", [10, 0, 49, 40], Align::End);
    assert_eq!(*b.log.borrow(), [Call::Advances("Open file".into()), Call::Advances("…".into()), Call::Draw(13, "Open …".into(), false)]);
    b.log.borrow_mut().clear();
    b.ui.env.wrap(ROLE, "One, two\n\nthree", 60);
    b.ui.env.width(ROLE, "caf\u{E9} \u{4E2D}\u{1F600}");
    assert_eq!(*b.log.borrow(), [Call::Advances("One, two\n\nthree".into()), Call::Advances("caf\u{E9} \u{4E2D}\u{1F600}".into())]);
    assert_eq!(b.ui.env.resolves(), 0);
}

#[test]
fn letters_are_put_in_order_and_joined_once() {
    benches(|b, rtl| {
        assert_eq!(b.order("Open"), "Open");
        assert_eq!(b.order(&*format!("a {SHALOM} (1)")), "a (1) \u{5DD}\u{5D5}\u{5DC}\u{5E9}");
        assert_eq!(b.order(&*format!("{SHALOM} (1)")), "(1) \u{5DD}\u{5D5}\u{5DC}\u{5E9}");
        // lam and alef are one
        assert_eq!(b.order(SALAM), "\u{FEE1}\u{FEFC}\u{FEB4}\u{FEDF}\u{FE8D}");
        // measured, drawn and asked again: worked out once
        let before = b.ui.env.resolves();
        b.ui.env.width(ROLE, SHALOM);
        b.order(SHALOM);
        b.ui.env.line_map(ROLE, SHALOM, W);
        assert!(b.ui.env.is_text_rtl(SHALOM) && !b.ui.env.is_text_rtl("abc"));
        assert_eq!(b.ui.env.resolves(), before + 1);
        // in another size its letters are measured again
        let width = b.ui.env.width(ROLE, SHALOM);
        b.ui.set_scale(Scale::ratio(2, 1));
        assert!(b.ui.env.width(ROLE, SHALOM) > width * 3 / 2, "rtl {rtl}");
        assert_eq!(b.ui.env.resolves(), before + 1);
    });
}

/// Numbers alone stay as they are written, in the three kinds of digits; a mark or the app changes that.
#[test]
fn numbers_alone_keep_their_order() {
    benches(|b, _| {
        for text in ["-5", "50%", "+972 3 555", "-\u{6F5}", "\u{6F5}\u{6F0}\u{66A}", "+\u{6F9}\u{6F8} \u{6F2}\u{6F1}", "+\u{669}\u{668} \u{662}\u{661} \u{661}\u{662}"] {
            assert_eq!(b.order(text), text);
            assert_eq!(b.order(Run::from(text).direction(Direction::Ltr)), text);
            assert!(!b.ui.env.is_text_rtl(text));
        }
        assert_eq!(b.order(Run::from("+972 3").direction(Direction::Rtl)), "3 972+");
        assert_eq!(b.order("\u{61C}+\u{669}\u{668} \u{662}"), "\u{662} \u{669}\u{668}+");
    });
}

#[test]
fn a_text_is_at_the_start_of_the_window_and_is_cut_at_its_own_end() {
    benches(|b, rtl| {
        let r = [20, 0, 380, 40];
        for text in ["Open", SHALOM, SALAM, "x \u{5D0}"] {
            for (align, start) in [(Align::Start, true), (Align::End, false)] {
                let s = b.draw(text, r, align);
                let (first, last) = ink(&s).unwrap();
                // one column of a block is empty, at its right; a line rounds up
                if start == rtl { assert!((377..=379).contains(&last), "{text}: {last}") } else { assert!((20..=21).contains(&first), "{text}: {first}") }
            }
        }
        b.draw(&*format!("{SHALOM} {SHALOM}"), [0, 0, 40, 40], Align::Start);
        let text = b.drawn().1;
        assert!(text.starts_with('…') && text.ends_with("\u{5DC}\u{5E9}"), "{text}");
        b.draw(&*format!("ab {SHALOM}"), [0, 0, 40, 40], Align::Start);
        let text = b.drawn().1;
        assert!(text.starts_with("ab ") && text.ends_with('…'), "{text}");
        // a lam and its alef go together
        for room in 0..60 {
            b.draw(SALAM, [0, 0, room, 40], Align::Start);
            if room > 12 {
                assert!(!b.drawn().1.contains('\u{FEE0}'), "a lam without its alef");
            }
        }
    });
}

/// Texts with all that a line may have.
fn texts() -> Vec<String> {
    vec![
        "Plain text, 12".into(),
        SHALOM.into(),
        format!("abc {SHALOM} def"),
        format!("{SHALOM} abc 12.5 {SHALOM} (x)"),
        format!("{SALAM} 12 {SALAM}"),
        // with marks, a joiner and a control
        "\u{5E9}\u{5C1}\u{5B8}\u{5DC}\u{5D5}\u{5B9}\u{5DD}!".into(),
        "\u{644}\u{64E}\u{627}\u{64B} \u{645}\u{6CC}\u{200C}\u{62E}".into(),
        format!("ab\u{200F}{SHALOM}\u{200E}, c"),
        "+\u{669}\u{668} \u{662}\u{661}".into(),
        String::new(),
    ]
}

#[test]
fn a_press_and_the_caret_agree_with_the_letters() {
    benches(|b, rtl| {
        for text in texts() {
            let map = b.ui.env.line_map(ROLE, &text, W);
            assert_eq!(map.width(), b.ui.env.width(ROLE, &text));
            assert_eq!(map.is_rtl(), b.ui.env.is_text_rtl(&text));
            let stops: Vec<usize> = (0..=text.len()).filter(|i| text.is_char_boundary(*i) && unit::starts(&text, *i)).collect();
            // each pixel is of the nearest side of what is there
            for x in -3..map.width() + 3 {
                let (at, leading) = map.byte_at(&text, x);
                assert!(stops.contains(&at), "{text:?}: {at}");
                let near = |edge: i32| (2 * x + 1 - 2 * edge).abs();
                let mine = near(map.x_of(at, leading));
                let best = stops.iter().flat_map(|s| [near(map.x_of(*s, true)), near(map.x_of(*s, false))]).min().unwrap();
                assert!(mine <= best + 2, "{text:?}: pixel {x} gives {at}, {leading}");
            }
            // and back: the pixel at each side of each cluster
            for (n, at) in stops.iter().enumerate().filter(|s| *s.1 < text.len()) {
                let (from, to) = map.cell(&text, *at);
                let (first, last) = (map.x_of(*at, true), map.x_of(stops[n + 1], false));
                assert_eq!((from, to), (first.min(last), first.max(last)), "{text:?} at {at}");
                if to - from >= 3 {
                    let pixel = |edge| if edge == from { from } else { to - 1 };
                    assert_eq!(map.byte_at(&text, pixel(first)), (*at, true), "{text:?}, rtl {rtl}");
                    assert_eq!(map.byte_at(&text, pixel(last)), (stops[n + 1], false), "{text:?}, rtl {rtl}");
                }
            }
            // all of it is one piece from side to side, and the pieces of a part are its clusters
            if !text.is_empty() {
                let all: Vec<_> = map.spans(0, text.len()).collect();
                assert!(all.len() == 1 && all[0].0 == 0 && map.width() - all[0].1 <= 1 || rtl && all[0].1 == map.width() && all[0].0 <= 1, "{text:?}: {all:?} of {}", map.width());
            }
            for pair in stops.windows(3) {
                let area: i32 = map.spans(pair[0], pair[2]).map(|(a, b)| b - a).sum();
                let (one, two) = (map.cell(&text, pair[0]), map.cell(&text, pair[1]));
                assert_eq!(area, one.1 - one.0 + two.1 - two.0, "{text:?} at {pair:?}");
            }
        }
    });
}

/// The places of the map are those where the engine puts each block, on the screen.
#[test]
fn the_map_is_what_is_drawn() {
    let mut turn = 0;
    benches(|b, rtl| {
        let fractions = turn >= 2;
        turn += 1;
        for text in texts().iter().filter(|t| !t.contains('\u{627}')) {
            let s = b.draw(text, [0, 0, W, 40], Align::Start);
            let map = b.ui.env.line_map(ROLE, text, W);
            let mut cells: Vec<i32> = Vec::new();
            for (i, c) in text.char_indices().filter(|(i, _)| unit::starts(text, *i)) {
                let (from, to) = map.cell(text, i);
                let left = if rtl { W - to } else { from };
                if to > from {
                    cells.push(left);
                    assert!(c == ' ' || (0..40).any(|y| s.at(left, y) != 0xFFFFFF), "{text:?} at {i}, rtl {rtl}");
                }
            }
            if text.is_empty() {
                continue;
            }
            // and by the numbers: each glyph is at the pixel nearest to the advances before it
            let (x, shown) = b.drawn();
            let left = if rtl { W - x - map.width() } else { x };
            let mut at = 0;
            Text::Utf8(&shown).each(|_, c, whole| {
                let one = if whole.is_empty() { c.to_string() } else { whole.into() };
                assert!(cells.contains(&(left + ((at + 32) >> 6))), "{one:?} of {shown:?}, rtl {rtl}: {cells:?}");
                let n = cells.len();
                cells.retain(|c| *c != left + ((at + 32) >> 6));
                assert_eq!(cells.len(), n - 1);
                at += if fractions { 6 * 64 + 40 } else { 6 * 64 };
            });
            assert_eq!(cells, []);
        }
    });
}

/// A lam and its alef share their glyph: the first half of it, which is the right one, is of the lam.
#[test]
fn a_caret_stops_between_lam_and_alef() {
    benches(|b, rtl| {
        for text in ["\u{644}\u{627}", "\u{644}\u{64E}\u{627}\u{64B}"] {
            let alef = text.find('\u{627}').unwrap();
            let map = b.ui.env.line_map(ROLE, text, W);
            let (lam, alef) = (map.cell(text, 0), map.cell(text, alef));
            let (right, left) = if rtl { (alef, lam) } else { (lam, alef) };
            assert_eq!(left.1, right.0);
            assert!((left.1 - left.0 - (right.1 - right.0)).abs() <= 1 && left.0 == 0);
        }
    });
}

#[test]
fn lines_break_between_glyphs_with_the_forms_of_the_whole_word() {
    benches(|b, _| {
        let text = format!("one two\n\n{SALAM} {SALAM}\nabc {SHALOM}");
        for width in 1..90 {
            let lines = b.ui.env.wrap(ROLE, &text, width);
            let mut at = 0;
            for l in &lines {
                // nothing is lost but the line breaks
                assert!(l.0 == at || (l.0 == at + 1 && &text[at..l.0] == "\n"), "{lines:?}");
                assert!(unit::starts(&text, l.0) && !text[..l.0].ends_with('\u{644}') | !text[l.0..].starts_with('\u{627}'), "{lines:?}");
                at = l.1;
            }
            assert_eq!(at, text.len());
            // each fits, but for one letter wider than the room
            for l in lines {
                let map = b.ui.env.line_map(ROLE, Run::line(&text, l), width);
                assert!(map.width() <= width.max(14), "{} in {width}", map.width());
            }
        }
        // the parts of a broken word are those of the word
        let whole = b.order(SALAM);
        let (first, last) = (b.order(Run::line(SALAM, (0, 4))), b.order(Run::line(SALAM, (4, SALAM.len()))));
        assert_eq!(last + &first, whole);
        // an English line of a Hebrew paragraph is in its order
        let text = format!("{SHALOM} abc, def!");
        assert_eq!(b.order(Run::line(&text, (9, text.len()))), "!abc, def");
    });
}

/// The spaces at the end of a line do not push it, nor are they drawn where they would be cut.
#[test]
fn spaces_hang_where_the_text_goes_against_the_window() {
    benches(|b, rtl| {
        let text = if rtl { "word next, more".to_string() } else { format!("{SHALOM} {SHALOM}, {SHALOM}") };
        let start = |s: &Shot, room: i32| {
            let (first, last) = ink(s).unwrap();
            if rtl { W - 1 - last } else { assert!(last < room); first }
        };
        for spaces in 1..5 {
            let text = text.replace(' ', &" ".repeat(spaces));
            for room in 28..100 {
                for l in b.ui.env.wrap(ROLE, &text, room) {
                    let run = Run::line(&text, l);
                    let line = &text[l.0..l.1];
                    if line.trim().is_empty() {
                        continue;
                    }
                    let s = b.draw(run, [0, 0, room, 40], Align::Start);
                    // a block leaves its last column, and a line rounds up
                    assert!(start(&s, room) <= 2, "{line:?} in {room}");
                    assert!(!b.drawn().1.contains('…'));
                    let map = b.ui.env.line_map(ROLE, run, room);
                    let letters = line.trim_end().len();
                    let shown = map.width();
                    // the letters fill what is told, and what hangs has the caret at the edge
                    if l.1 < text.len() {
                        // a width rounds up, so the last letter may end one pixel before
                        assert!((0..=1).contains(&map.x_of(letters, false)));
                    }
                    for at in letters..=line.len() {
                        assert!((0..=shown.max(1)).contains(&map.x_of(at, false)), "{line:?} in {room}");
                    }
                    let (end, _) = map.byte_at(line, -5);
                    assert_eq!(end, line.len(), "past the end is the end");
                }
            }
        }
        // typed at the end of a full last line: only what does not fit hangs
        let word = if rtl { "word" } else { SHALOM };
        let width = b.ui.env.width(ROLE, word);
        let space = b.ui.env.width(ROLE, " ");
        for (typed, fits) in [(1, 0), (3, 0), (1, 1), (3, 2)] {
            let text = format!("{word}{}", " ".repeat(typed));
            let room = width + fits * space;
            let map = b.ui.env.line_map(ROLE, Run::line(&text, (0, text.len())), room);
            assert!(map.width() <= room && map.width() > room - space);
            let s = b.draw(Run::line(&text, (0, text.len())), [0, 0, room, 40], Align::Start);
            let (first, last) = ink(&s).unwrap();
            assert!(last - first >= 4 * 6 - 2, "all four letters show");
        }
    });
}

/// In the direction of the window the spaces go past the end, as they always did.
#[test]
fn spaces_go_past_the_end_in_the_direction_of_the_window() {
    benches(|b, rtl| {
        let word = if rtl { SHALOM } else { "word" };
        let text = format!("{word}   {word}");
        let map = b.ui.env.line_map(ROLE, Run::line(&text, (0, word.len() + 3)), 30);
        let places: Vec<i32> = (word.len()..=word.len() + 3).map(|at| map.x_of(at, false)).collect();
        assert!(places.windows(2).all(|p| p[1] - p[0] >= 6), "{places:?}");
        assert!((places[0] - map.width()).abs() <= 1);
        let s = b.draw(Run::line(&text, (0, word.len() + 3)), [0, 0, 30, 40], Align::Start);
        let (first, last) = ink(&s).unwrap();
        assert!(if rtl { W - 1 - last } else { first } <= 1);
        assert!(!b.drawn().1.contains('…'));
    });
}

#[test]
fn a_line_is_told_with_its_cells() {
    let mut b = bench(false, false);
    let told = |b: &mut Bench, text: &str| b.ui.env.line_map(ROLE, text.trim_end_matches('\n'), W).access(text, 5, 30, (2, 18));
    // as it always was
    let plain = AccessLine { start: 5, end: 9, rect: [30, 2, 48, 18], edges: vec![30, 36, 42, 48, 48], rtl: false, cells: vec![] };
    let line = told(&mut b, "abc\n");
    assert_eq!(line, plain);
    assert_eq!([0, 2, 3, 9].map(|n| line.cell(n)), [(30, 36), (42, 48), (48, 48), (48, 48)]);
    let empty = told(&mut b, "");
    assert_eq!((empty.rect, empty.edges), ([30, 2, 30, 18], vec![30]));
    // the second letter is at the left of the first; a mark is with its letter
    let line = told(&mut b, "\u{5D0}\u{5B8}\u{5D1}");
    assert!(line.rtl);
    assert_eq!((line.edges.clone(), line.cells.clone()), (vec![42, 42, 36, 30], vec![[36, 42], [36, 42], [30, 36]]));
    assert_eq!((line.rect, line.cell(3)), ([30, 2, 42, 18], (30, 30)));
}

/// A field as the tree tells it, on the screen.
struct Told(&'static str);

impl Widget for Told {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (100, 20)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn access(&self) -> Access {
        Access { value: Some(self.0.into()), ..Access::new(Role::TextField, "Field") }
    }
    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        let line = env.line_map(ROLE, self.0, r[2] - r[0]).access(self.0, 0, r[0], (r[1], r[3]));
        Some(AccessText { anchor: 0, caret: 0, x: 0, lines: vec![line] })
    }
}

#[test]
fn the_tree_tells_a_line_as_it_is_on_the_screen() {
    for text in ["abc", "\u{5D0}\u{5D1}\u{5D2}", "ab \u{5D0}\u{5D1}", ""] {
        for rtl in [false, true] {
            let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (W, 40), Flex::row());
            let id = ui.add(ui.root(), Told(text));
            ui.set_host_direction(rtl);
            uui_testkit::assert_accessible(&mut ui);
            let line = ui.access_text(id).unwrap().lines.remove(0);
            let from = if rtl { W - 6 * text.chars().count() as i32 } else { 0 };
            assert_eq!((line.rect[0], line.rect[2]), (from, from + 6 * text.chars().count() as i32), "{text:?}");
            if text == "abc" {
                // the letters are upright: their edges go up in both
                assert_eq!((line.edges, line.cells), ((0..4).map(|i| from + 6 * i).collect(), vec![]));
            }
        }
    }
}

/// What is known of a paragraph is not looked for again: a line of a plain one costs only itself.
#[test]
fn a_line_of_a_known_paragraph_reads_no_more_than_the_line() {
    let text = format!("one, two\n\n{SHALOM} three\nend");
    let all: Vec<_> = ParagraphSpan::all(&text).collect();
    let places: Vec<_> = all.iter().map(|p| (p.from, p.to)).collect();
    let hebrew = text.find('t').unwrap() + 5;
    assert_eq!(places, [(0, 8), (9, 9), (hebrew, hebrew + 14), (hebrew + 15, text.len())]);
    assert_eq!(ParagraphSpan::all("").count(), 1);
    assert_eq!(ParagraphSpan::all("a\n").map(|p| (p.from, p.to)).collect::<Vec<_>>(), [(0, 1), (2, 2)]);
    for (at, _) in text.char_indices() {
        let p = ParagraphSpan::at(&text, at);
        assert!(all.contains(&p) && p.from <= at && at <= p.to);
    }
    benches(|b, _| {
        for p in &all {
            // the same as without it
            for l in [(p.from, p.to), (p.from, p.to.min(p.from + 4))] {
                assert_eq!(b.order_or_none(p.line(&text, l)), b.order_or_none(Run::line(&text, l)));
            }
        }
        // what is beside the line is not looked at: another text of the same length is as plain as it was told
        let plain = ParagraphSpan::at("abcd efgh", 0);
        let before = b.ui.env.resolves();
        let run = plain.line("abcd \u{5D0}\u{5D1}", (0, 5));
        assert_eq!(b.order(run), "abcd");
        b.ui.env.width(ROLE, run);
        b.ui.env.line_map(ROLE, run, W);
        assert_eq!(b.ui.env.resolves(), before);
        // who asks for a direction has it all the same
        assert_eq!(b.order(plain.line("12-34 (6)", (0, 9)).direction(Direction::Rtl)), "(6) 12-34");
    });
}

/// A mark over what is no letter stays there: neither the width nor the line breaks part them.
#[test]
fn a_mark_is_measured_and_broken_with_what_it_is_over() {
    benches(|b, _| {
        let text = "\u{5D0}\u{5D1} \u{25CC}\u{5B0}\u{301} \u{5D2} \u{5B8}-\u{5B8}";
        assert_eq!(b.order(text), "-\u{5B8} \u{5B8}\u{5D2} \u{25CC}\u{5B0}\u{301} \u{5D1}\u{5D0}");
        let each = |t: &str| {
            let mut n = 0;
            Text::Utf8(t).each(|_, _, _| n += 1);
            n
        };
        // a unit is a block, so the width tells how many were measured, and the engine how many it draws
        let one = b.ui.env.width(ROLE, "aaaaaaaaaa");
        assert_eq!((b.ui.env.width(ROLE, text) * 10 + one / 2) / one, each(&b.order(text)));
        for width in 1..90 {
            for l in b.ui.env.wrap(ROLE, text, width) {
                assert!(!text[l.0..].starts_with(['\u{5B0}', '\u{5B8}', '\u{301}']), "{l:?} in {width}");
            }
        }
        // the caret still goes over them one by one, from the right
        let map = b.ui.env.line_map(ROLE, "\u{5D0}-\u{5B8}\u{5D1}", W);
        let places: Vec<i32> = [0, 2, 3, 5, 7].map(|at| map.x_of(at, false)).into();
        assert!(places.windows(2).all(|p| (p[1] < p[0]) != b.ui.is_rtl()), "{places:?}");
    });
}

/// The texts of a row that is measured more than once, and those of an area that scrolls, are worked out only once.
#[test]
fn what_was_worked_out_is_kept() {
    for (fractions, rtl) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut b = bench(fractions, rtl);
        let env = &mut b.ui.env;
        let texts: Vec<String> = (10..19).map(|i| format!("{SHALOM} {i}")).collect();
        for _ in 0..3 {
            texts[..6].iter().for_each(|t| _ = env.width(ROLE, t));
        }
        assert_eq!(env.resolves(), 6);
        // nine do not fit
        texts.iter().for_each(|t| _ = env.width(ROLE, t));
        assert_eq!(env.resolves(), 9);
        env.width(ROLE, &texts[8]);
        assert_eq!(env.resolves(), 9);
        env.width(ROLE, &texts[0]);
        assert_eq!(env.resolves(), 10);

        // a text broken again, each time with something else, is as one that is broken for the first time
        let text: String = (0..12).map(|i| format!("{SHALOM} {i} {SALAM}\nplain {i}\n")).collect();
        type Break = fn(&mut Ui, &str) -> Vec<(usize, usize)>;
        let ways: [Break; 6] = [
            |ui, t| ui.env.wrap(ROLE, t, 60),
            |ui, t| ui.env.wrap(ROLE, t, 61),
            |ui, t| ui.env.wrap(ROLE, Run::from(t).direction(Direction::Ltr), 61),
            |ui, t| ui.env.wrap(TextRole::Headline, t, 61),
            |ui, t| ui.env.wrap(TextRole::Headline, &t[..t.len() - 1], 61),
            |ui, t| {
                ui.set_scale(Scale::ratio(3, 2));
                ui.env.wrap(TextRole::Headline, &t[..t.len() - 1], 61)
            },
        ];
        let mut seen: Vec<Vec<(usize, usize)>> = Vec::new();
        for way in ways {
            let lines = way(&mut b.ui, &text);
            assert_eq!(lines, way(&mut bench(fractions, rtl).ui, &text));
            let before = b.ui.env.resolves();
            assert_eq!(lines, way(&mut b.ui, &text));
            if seen.len() < 5 {
                assert_eq!(b.ui.env.resolves(), before);
            }
            seen.push(lines);
        }
        assert!(seen[4] != seen[5]);
    }
}
