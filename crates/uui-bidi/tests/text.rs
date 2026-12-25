// SPDX-License-Identifier: MPL-2.0

//! The direction of a text, the forms of the letters, the units, the lines.

use uui_bidi::uax9::{is_removed, reorder, reset, resolve};
use uui_bidi::{Class, Direction, Glyph, Line, Paragraph, base_of, class, is_base, is_direction_control, is_mark, marks, next, next_word, plain, prev, prev_word, starts, starts_word, to_shape, within_word, word_around};

const ZWNJ: char = '\u{200C}';
const ZWJ: char = '\u{200D}';

fn line(text: &str, direction: Direction, window: bool) -> String {
    let p = Paragraph::new(text, direction, window);
    let mut line = Line::default();
    p.line(0..p.glyphs().len(), &mut line);
    line.text().into()
}

fn shown(text: &str) -> String {
    Paragraph::new(text, Direction::Auto, false).shown().into()
}

/// A number of a small generator, for the tests by chance.
fn dice(seed: &mut u32, n: usize) -> usize {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as usize % n
}

fn by_chance(seed: &mut u32) -> String {
    let all = "ab1 ,-(\n)אבבלאللاآبـّٰ٣٤\u{5B0}\u{5B8}\u{301}e\u{200C}\u{200D}\u{200E}\u{200F}\u{61C}\u{202A}\u{202B}\u{202C}\u{202D}\u{202E}\u{2066}\u{2067}\u{2068}\u{2069}[]\t\u{AD}";
    let all: Vec<char> = all.chars().collect();
    (0..dice(seed, 24)).map(|_| all[dice(seed, all.len())]).collect()
}

#[test]
fn what_is_plain() {
    // every character of its own: none that goes from right to left, nor sets a direction, may pass
    for c in '\0'..=char::MAX {
        let rtl = matches!(class(c), Class::R | Class::AL | Class::AN | Class::RLE | Class::LRE | Class::RLO | Class::LRO | Class::PDF | Class::RLI | Class::LRI | Class::FSI | Class::PDI);
        let text = String::from(c);
        assert!(!(rtl && plain(&text)), "{:X}", c as u32);
        let near = matches!(c as u32, 0x590..=0x8FF | 0xFB00..=0xFDFF | 0xFE40..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF);
        assert!(rtl || near || plain(&text), "{:X}", c as u32);
    }
    for (text, expected) in [("", true), ("Olá, 中文 … 😀 ×÷", true), ("中文א", false), ("Հայերեն ֆօր", true), ("…\u{200F}", false), ("a\u{200E}", true)] {
        assert_eq!(plain(text), expected, "{text}");
    }
    assert!(Direction::Auto.is_plain("a") && Direction::Ltr.is_plain("a") && !Direction::Rtl.is_plain("a"));
}

#[test]
fn the_direction_of_a_text() {
    let rtl = |t: &str, d, window| Paragraph::new(t, d, window).is_rtl();
    for window in [false, true] {
        assert!(!rtl("abc אבג", Direction::Auto, window));
        assert!(rtl("1 אבג abc", Direction::Auto, window));
        assert!(rtl("\u{200F}abc", Direction::Auto, window));
        assert!(rtl("\u{61C}12", Direction::Auto, window));
        assert!(!rtl("אבג", Direction::Ltr, window));
        assert!(rtl("abc", Direction::Rtl, window));
        assert!(rtl("", Direction::Rtl, window));
        // no letter: from left to right, unless there is a control
        assert!(!rtl("٣ ٤", Direction::Auto, window));
        assert_eq!(rtl("\u{2067}1\u{2069}", Direction::Auto, window), window);
        assert_eq!(rtl("\u{2067}א\u{2069}", Direction::Auto, window), window);
        assert!(!rtl("\u{2067}1\u{2069}", Direction::Ltr, window));
    }
}

#[test]
fn numbers_alone_stay_as_they_are_written() {
    for text in ["-5", "50%", "+972 3 555", "10:00 - 12:00", "-۵", "۵۰٪", "+۹۸ ۲۱ ۱۲۳", "+٩٨ ٢١ ١٢٣", "٪٥٠", "(٣)"] {
        for window in [false, true] {
            for direction in [Direction::Auto, Direction::Ltr] {
                assert_eq!(line(text, direction, window), text);
            }
        }
    }
    // who asks for it has UAX #9
    assert_eq!(line("+٩٨ ٢١", Direction::Rtl, false), "٢١ ٩٨+");
    assert_eq!(line("\u{61C}+٩٨ ٢١", Direction::Auto, false), "٢١ ٩٨+");
    assert_eq!(line("5 (1)", Direction::Rtl, false), "(1) 5");
}

#[test]
fn forms_of_each_letter() {
    // the letter beh: alone, at the start, in the middle, at the end
    assert_eq!(shown("ب"), "\u{FE8F}");
    assert_eq!(shown("ببب"), "\u{FE91}\u{FE92}\u{FE90}");
    // alef joins only to the right, hamza not at all
    assert_eq!(shown("باب"), "\u{FE91}\u{FE8E}\u{FE8F}");
    assert_eq!(shown("بءب"), "\u{FE8F}\u{FE80}\u{FE8F}");
    // the alef maksura, whose forms are apart, and the first letter that is not Arabic but Persian
    assert_eq!(shown("ىىى"), "\u{FBE8}\u{FBE9}\u{FEF0}");
    assert_eq!(shown("ى"), "\u{FEEF}");
    assert_eq!(shown("پپ"), "\u{FB58}\u{FB57}");
    // marks change nothing, and a mark of another alphabet neither
    assert_eq!(shown("بَبِ"), "\u{FE91}\u{64E}\u{FE90}\u{650}");
    // what joins and what parts: neither is drawn
    assert_eq!(shown(&format!("ب{ZWJ}")), "\u{FE91}");
    assert_eq!(shown(&format!("{ZWJ}ب")), format!("{ZWJ}\u{FE90}"));
    assert_eq!(shown(&format!("ب{ZWNJ}ب")), "\u{FE8F}\u{FE8F}");
    assert_eq!(shown("بـب"), "\u{FE91}\u{640}\u{FE90}");
    // a letter that has no form, and what is not a letter
    assert_eq!(shown("ب\u{69A}ب 1"), "\u{FE8F}\u{69A}\u{FE8F} 1");
    // the control of the same direction is transparent
    assert_eq!(shown("ب\u{200F}ب"), "\u{FE91}\u{FE90}");
}

#[test]
fn letters_join_inside_a_level_run() {
    // 3.5: isolates part them
    assert_eq!(shown("ب\u{2067}ب\u{2069}ب"), "\u{FE8F}\u{FE8F}\u{FE8F}");
    assert_eq!(shown("ب\u{202D}ب\u{202C}"), "\u{FE8F}\u{FE8F}");
    // its example: jeem, ain, lam and meem, the first two forced from left to right: the first of them is at the left
    let text = "\u{202D}جع\u{202C}لم";
    assert_eq!(shown(text), "\u{FE9E}\u{FECB}\u{FEDF}\u{FEE2}");
    assert_eq!(line(text, Direction::Ltr, false), "\u{FEE2}\u{FEDF}\u{FE9E}\u{FECB}");
}

fn glyphs(text: &str) -> Vec<(u32, u32, u32, i32)> {
    Paragraph::new(text, Direction::Auto, false).glyphs().iter().map(|g: &Glyph| (g.start, g.end, g.second, g.parts())).collect()
}

#[test]
fn lam_and_alef() {
    for (alef, alone) in [('\u{622}', '\u{FEF5}'), ('\u{623}', '\u{FEF7}'), ('\u{625}', '\u{FEF9}'), ('\u{627}', '\u{FEFB}')] {
        let joined = char::from_u32(alone as u32 + 1).unwrap();
        assert_eq!(shown(&format!("ل{alef}")), String::from(alone));
        assert_eq!(shown(&format!("بل{alef}ب")), format!("\u{FE91}{joined}\u{FE8F}"));
    }
    assert_eq!(glyphs("لا"), [(0, 4, 2, 2)]);
    // the marks of the lam, then those of the alef
    assert_eq!(shown("لَاً"), "\u{FEFB}\u{64E}\u{64B}");
    assert_eq!(glyphs("بلَاً"), [(0, 2, 0, 1), (2, 10, 6, 2)]);
    // two lams, two alefs
    assert_eq!(shown("للا"), "\u{FEDF}\u{FEFC}");
    assert_eq!(glyphs("لاا"), [(0, 4, 2, 2), (4, 6, 0, 1)]);
    // no ligature over what parts or joins them, nor with another alef
    assert_eq!(shown(&format!("ل{ZWNJ}ا")), "\u{FEDD}\u{FE8D}");
    assert_eq!(shown(&format!("ل{ZWJ}ا")), "\u{FEDF}\u{FE8E}");
    assert_eq!(shown("ل\u{671}"), "\u{FEDF}\u{FB51}");
    // forced from left to right they are two letters
    assert_eq!(glyphs("\u{202D}لا\u{202C}").len(), 3);
}

#[test]
fn back_to_the_letters() {
    assert_eq!(base_of("abc"), None);
    assert_eq!(base_of("ب"), None);
    assert_eq!(base_of("\u{FEFC}\u{64E}").as_deref(), Some("لا\u{64E}"));
    // each form of each letter that has one
    let mut seen = 0;
    for c in '\u{621}'..='\u{6D3}' {
        for (before, after) in [("", ""), ("", "ب"), ("ب", ""), ("ب", "ب")] {
            let p = Paragraph::new(&format!("{before}{c}{after}"), Direction::Auto, false);
            let g = p.glyphs()[usize::from(!before.is_empty()).min(p.glyphs().len() - 1)];
            let form = &p.shown()[g.from as usize..g.to as usize];
            if form.chars().all(|f| f != c) && g.parts() == 1 && !is_mark(c) {
                assert_eq!(base_of(form), Some(String::from(c)), "{:X}", c as u32);
                // what is given to a system that shapes makes the same form here
                let marked = to_shape(&format!("{form}\u{64E}")).unwrap();
                assert_eq!(marked.trim_matches('\u{200D}'), format!("{c}\u{64E}"));
                assert!(shown(&marked).contains(form), "{:X}", c as u32);
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 76 * 4);
    // the forms of letters that are never made here are left as they are
    assert_eq!(base_of("\u{FBEA}"), None);
    // a tanween of fatha goes to the alef, and the others to the lam
    assert_eq!(to_shape("\u{FEFB}\u{651}\u{64E}").as_deref(), Some("ل\u{651}\u{64E}ا"));
    assert_eq!(to_shape("\u{FEFC}\u{64B}").as_deref(), Some("\u{200D}لا\u{64B}"));
    assert_eq!(to_shape("\u{5E9}\u{5B8}"), None);
}

#[test]
fn lines_are_cut_from_the_paragraph() {
    let text = "שלום (abc) ببب  ";
    let p = Paragraph::new(text, Direction::Auto, false);
    let mut line = Line::default();
    p.line(0..p.glyphs().len(), &mut line);
    // the spaces of the end at the left, the other parenthesis, the forms
    assert_eq!(line.text(), "  \u{FE90}\u{FE92}\u{FE91} (abc) םולש");
    // a word broken in two keeps its forms
    let at = text.find('ب').unwrap();
    p.line(p.range(0, at + 2), &mut line);
    assert_eq!(line.text(), "\u{FE91} (abc) םולש");
    p.line(p.range(at + 2, text.len()), &mut line);
    assert_eq!(line.text(), "  \u{FE90}\u{FE92}");
    // the places say what is where
    p.line(p.range(0, 13), &mut line);
    let seen: Vec<_> = line.places().iter().map(|l| (p.glyphs()[l.glyph as usize].start, l.at, l.level)).collect();
    assert_eq!(line.text(), "abc) םולש");
    assert_eq!(seen, [(10, 0, 2), (11, 1, 2), (12, 2, 2), (9, 3, 1), (8, 4, 1), (6, 5, 1), (4, 7, 1), (2, 9, 1), (0, 11, 1)]);
}

#[test]
fn controls_are_not_drawn() {
    assert_eq!(shown("a\u{200E}\u{202B}b\u{202C}"), "ab");
    // at the start they are a cluster with no width
    assert_eq!(glyphs("\u{200F}\u{2067}ab"), [(0, 6, 0, 1), (6, 7, 0, 1), (7, 8, 0, 1)]);
    assert_eq!(shown("\u{200F}a"), "a");
    // a mark with a direction after a space holds the space: it is not at the end of the line
    assert_eq!(line("אב \u{200F}", Direction::Ltr, false), " בא");
    assert_eq!(line("אב ", Direction::Ltr, false), "בא ");
}

#[test]
fn controls_part_what_is_beside_them() {
    // two isolates from right to left, one after the other: they keep their order, though nothing is drawn between them
    let text = "a\u{2067}אב\u{2069}\u{2067}גד\u{2069}";
    assert_eq!(line(text, Direction::Ltr, false), "aבאדג");
    assert_eq!(line(text, Direction::Rtl, false), "דגבאa");
}

/// The order of the glyphs and that of the characters are the same thing.
#[test]
fn glyphs_go_where_their_characters_go() {
    let mut seed = 7;
    for _ in 0..20_000 {
        let text = by_chance(&mut seed).replace('\n', " ");
        for direction in [Direction::Ltr, Direction::Rtl] {
            let p = Paragraph::new(&text, direction, false);
            let (first, byte) = (p.glyphs(), |n: usize| text.char_indices().nth(n).unwrap().0 as u32);
            assert!(first.iter().try_fold(0, |at, g| (g.start == at && g.end > at).then_some(g.end)) == Some(text.len() as u32), "{text:?}");
            let chars: Vec<char> = text.chars().collect();
            let mut l = resolve(&chars, Some(u8::from(direction == Direction::Rtl)));
            let strong = chars.iter().any(|c| matches!(class(*c), Class::L | Class::R | Class::AL));
            if !strong && direction == Direction::Ltr {
                continue;
            }
            reset(&l.classes, &mut l.levels, l.base);
            let mut order: Vec<usize> = (0..chars.len()).filter(|i| !is_removed(l.classes[*i])).collect();
            reorder(&mut order, |i| l.levels[*i]);
            let expected: Vec<u32> = order.iter().map(|i| byte(*i)).filter(|b| first.iter().any(|g| g.start == *b)).collect();
            let mut line = Line::default();
            p.line(0..first.len(), &mut line);
            let removed = |b: u32| is_removed(class(text[b as usize..].chars().next().unwrap()));
            let seen: Vec<u32> = line.places().iter().map(|l| first[l.glyph as usize].start).filter(|b| !removed(*b)).collect();
            assert_eq!(seen, expected, "{text:?} {direction:?}");
        }
    }
}

#[test]
fn where_the_caret_stops() {
    let stops = |t: &str| (0..=t.len()).filter(|i| t.is_char_boundary(*i) && starts(t, *i)).collect::<Vec<_>>();
    // Latin as before: a loose accent is a stop of its own
    assert_eq!(stops("e\u{301}x"), [0, 1, 3, 4]);
    // points, vowels, what joins and parts, and the controls
    assert_eq!(stops("שָׁלו"), [0, 6, 8, 10]);
    assert_eq!(stops(&format!("می{ZWNJ}خ")), [0, 2, 7, 9]);
    assert_eq!(stops("ab\u{200F}c"), [0, 1, 5, 6]);
    assert_eq!(stops("\u{200F}\u{200F}a"), [0, 6, 7]);
    // between lam and alef too
    assert_eq!(stops("لا"), [0, 2, 4]);
    // a mark without its base; a mark after a Latin letter and one of the block
    assert_eq!(stops("\u{5B0}\u{5B0}א"), [0, 4, 6]);
    assert_eq!(stops("a\u{5B0}\u{301}"), [0, 1, 5]);
    assert_eq!(stops("\u{200F}\u{301}א"), [0, 3, 5, 7]);
    // what gives a line its direction is of that line, and not of the break before it
    assert_eq!(stops("ab\n\u{200F}\u{200F}(1)"), [0, 1, 2, 3, 9, 10, 11, 12]);
}

/// How many things an engine finds in a text, as `Text::each` of uui-text does.
fn units(text: &str) -> usize {
    let (mut at, mut n) = (0, 0);
    while let Some(c) = text[at..].chars().next() {
        at += c.len_utf8();
        if is_base(c) {
            at += marks(&text[at..]);
        }
        n += 1;
    }
    n
}

/// L3: a mark is drawn after what it is over, and never lands on the letter that is beside it in the line.
#[test]
fn a_mark_stays_with_what_it_is_over() {
    for (text, expected) in [
        ("א-\u{5B0}ב", "ב-\u{5B0}א"),
        ("ב \u{25CC}\u{64E}\u{301}ג", "ג\u{25CC}\u{64E}\u{301} ב"),
        ("א\u{A0}\u{5B8}ב", "ב\u{A0}\u{5B8}א"),
        // over nothing: at the start, after a control, after a tab, which goes with the paragraph
        ("\u{5B0}א", "א\u{A0}\u{5B0}"),
        ("\u{200F}\u{5B0}א", "א\u{A0}\u{5B0}"),
        // from left to right nothing changes
        ("a-\u{5B0}ב", "a-\u{5B0}ב"),
        ("אב e\u{301}", "e\u{301} בא"),
    ] {
        assert_eq!(line(text, Direction::Auto, false), expected, "{text:?}");
    }
    let mut seed = 5;
    for _ in 0..40_000 {
        let text = by_chance(&mut seed).replace('\n', "\u{25CC}");
        for direction in [Direction::Auto, Direction::Ltr, Direction::Rtl] {
            let p = Paragraph::new(&text, direction, false);
            let mut line = Line::default();
            p.line(0..p.glyphs().len(), &mut line);
            assert_eq!(units(line.text()), units(p.shown()), "{text:?} {direction:?}: {:?}", line.text());
            for place in line.places() {
                let g = &p.glyphs()[place.glyph as usize];
                assert!(line.text()[place.at as usize..].starts_with(&p.shown()[g.from as usize..g.to as usize]), "{text:?}");
            }
        }
    }
}

#[test]
fn next_and_previous_agree_with_the_glyphs() {
    let mut seed = 3;
    for _ in 0..20_000 {
        let text = by_chance(&mut seed);
        let stops: Vec<usize> = (0..=text.len()).filter(|i| text.is_char_boundary(*i) && starts(&text, *i)).collect();
        for pair in stops.windows(2) {
            assert_eq!((next(&text, pair[0]), prev(&text, pair[1])), (pair[1], pair[0]), "{text:?}");
        }
        assert_eq!((prev(&text, 0), next(&text, text.len())), (0, text.len()));
        // paragraph by paragraph, as they are resolved
        let (mut own, mut start) = (vec![0, text.len()], 0);
        for part in text.split_inclusive('\n') {
            let p = Paragraph::new(part, Direction::Rtl, false);
            own.push(start);
            own.extend(p.glyphs().iter().flat_map(|g| [g.start, g.second]).filter(|b| *b > 0).map(|b| start + b as usize));
            start += part.len();
        }
        own.sort_unstable();
        own.dedup();
        assert_eq!(own, stops, "{text:?}");
    }
}

#[test]
fn words() {
    let text = format!("می{ZWNJ}خواهم کتابِ خوب، ok");
    let starts: Vec<usize> = text.char_indices().map(|(i, _)| i).filter(|i| starts_word(&text, *i)).collect();
    let expected: Vec<usize> = ["می", "کتاب", "خوب", "ok"].iter().map(|w| text.find(w).unwrap()).collect();
    assert_eq!(starts, expected);
    let mut at = 0;
    for w in &expected[1..] {
        at = next_word(&text, at);
        assert_eq!(at, *w);
    }
    assert_eq!(prev_word(&text, at), expected[2]);
    assert_eq!(word_around(&text, 4), (0, text.find(' ').unwrap()));
    assert!(within_word(&text, 4) && !within_word(&text, text.len()));
}

/// Without Hebrew, Arabic and controls all is as in a text by character: the
/// code that `edit.rs` of uui-inputs has today.
#[test]
fn words_of_a_plain_text() {
    let mut seed = 11;
    let all: Vec<char> = "ab1é中 .,\n\te\u{301}\u{200D}😀".chars().collect();
    let word = char::is_alphanumeric;
    for _ in 0..5_000 {
        let text: String = (0..dice(&mut seed, 14)).map(|_| all[dice(&mut seed, all.len())]).collect();
        for at in (0..=text.len()).filter(|i| text.is_char_boundary(*i)) {
            let (head, tail) = text.split_at(at);
            assert_eq!(prev(&text, at), head.char_indices().next_back().map_or(0, |c| c.0));
            assert_eq!(next(&text, at), tail.chars().next().map_or(at, |c| at + c.len_utf8()));
            assert_eq!(prev_word(&text, at), head.trim_end_matches(|c| !word(c)).trim_end_matches(word).len());
            assert_eq!(next_word(&text, at), text.len() - tail.trim_start_matches(word).trim_start_matches(|c| !word(c)).len());
            let kind = tail.chars().next().or_else(|| text.chars().next_back()).is_some_and(word);
            let same = |c: char| word(c) == kind && c != '\n';
            assert_eq!(word_around(&text, at), (head.trim_end_matches(same).len(), text.len() - tail.trim_start_matches(same).len()), "{text:?} {at}");
        }
    }
}

#[test]
fn what_an_engine_draws_as_one() {
    assert!(is_base('ש') && is_base('\u{FEFB}') && !is_base('a') && !is_base('\u{61C}') && !is_base('\u{FEFF}'));
    assert!(is_mark('\u{5B8}') && is_mark('\u{301}') && !is_mark('a') && !is_mark(ZWJ));
    assert_eq!(marks("\u{5B8}\u{5C1}ל"), 4);
    assert!(is_direction_control('\u{2069}') && !is_direction_control(ZWNJ));
}
