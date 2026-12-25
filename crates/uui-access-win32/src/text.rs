// SPDX-License-Identifier: MPL-2.0

//! Positions in the text of a field: units, lines, rectangles. No COM here.

use alloc::string::String;
use alloc::vec::Vec;

use uui_core::{AccessLine, AccessText, Rect, unit};

/// `TextUnit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Character,
    Word,
    Line,
    Paragraph,
    Document,
}

impl Unit {
    /// A unit that is not supported counts as the next larger one: the format
    /// is the same in the whole text, and there are no pages.
    pub fn new(v: i32) -> Option<Unit> {
        Some(match v {
            0 => Unit::Character,
            2 => Unit::Word,
            3 => Unit::Line,
            4 => Unit::Paragraph,
            1 | 5 | 6 => Unit::Document,
            _ => return None,
        })
    }
}

/// What a field holds now.
pub struct Doc {
    pub text: String,
    pub access: AccessText,
}

impl Doc {
    /// The nearest place at or before `at` where a character starts: the text
    /// may have changed since the position was taken.
    pub fn snap(&self, at: usize) -> usize {
        let mut at = at.min(self.text.len());
        while !self.text.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    /// A unit starts at `at`. Characters and words are those of the keys of the
    /// field, so what is read is what the caret crossed.
    fn starts(&self, unit: Unit, at: usize) -> bool {
        match unit {
            _ if at == 0 => true,
            Unit::Character => unit::starts(&self.text, at),
            Unit::Word => unit::starts_word(&self.text, at),
            Unit::Line => self.access.lines.iter().any(|l| l.start == at),
            Unit::Paragraph => self.text[..at].ends_with('\n'),
            Unit::Document => false,
        }
    }

    pub fn next(&self, unit: Unit, at: usize) -> usize {
        let mut chars = self.text[at..].char_indices().skip(1).map(|(i, _)| at + i);
        chars.find(|i| self.starts(unit, *i)).unwrap_or(self.text.len())
    }

    pub fn prev(&self, unit: Unit, at: usize) -> usize {
        self.text[..at].char_indices().rev().map(|(i, _)| i).find(|i| self.starts(unit, *i)).unwrap_or(0)
    }

    /// The unit around a position. At the end of the text there is no character
    /// and no word, and the range stays empty: the caret is after everything.
    pub fn enclosing(&self, unit: Unit, at: usize) -> (usize, usize) {
        let end = self.text.len();
        if at == end && matches!(unit, Unit::Character | Unit::Word) {
            return (at, at);
        }
        let start = if self.starts(unit, at) { at } else { self.prev(unit, at) };
        // the empty line after the last line break starts at the end
        (start, if start == end { end } else { self.next(unit, start) })
    }

    /// Moves a position by units; how many it moved.
    pub fn step(&self, unit: Unit, mut at: usize, count: i32) -> (usize, i32) {
        let mut done = 0;
        while done != count {
            let to = if count > 0 { self.next(unit, at) } else { self.prev(unit, at) };
            if to == at {
                break;
            }
            at = to;
            done += count.signum();
        }
        (at, done)
    }

    /// Moves a range as `ITextRangeProvider::Move` does: an empty one stays
    /// empty; another becomes the unit it arrives at.
    pub fn shift(&self, unit: Unit, (start, end): (usize, usize), count: i32) -> ((usize, usize), i32) {
        if start == end {
            let (at, done) = self.step(unit, start, count);
            return ((at, at), done);
        }
        let from = self.enclosing(unit, start).0;
        let (mut at, mut done) = self.step(unit, from, count);
        // there is no unit at the end of the text, except an empty last line
        if count > 0 && at == self.text.len() && done > 0 && !self.starts_empty(unit, at) {
            (at, done) = (self.prev(unit, at), done - 1);
        }
        (self.enclosing(unit, at), done)
    }

    fn starts_empty(&self, unit: Unit, at: usize) -> bool {
        matches!(unit, Unit::Line | Unit::Paragraph) && self.starts(unit, at)
    }

    /// The lines with something of a range, and what they have of it; for an empty range, that of its place.
    fn lines(&self, (start, end): (usize, usize)) -> impl DoubleEndedIterator<Item = (&AccessLine, usize, usize)> {
        let last = self.access.lines.len().saturating_sub(1);
        let all = self.access.lines.iter().enumerate();
        all.filter(move |(i, l)| if start == end { l.start <= start && (start < l.end || *i == last) } else { l.start < end && start < l.end })
            .map(move |(_, l)| (l, start.max(l.start), end.min(l.end)))
    }

    /// Rectangles of a range, one for each line, around its characters; none for an empty range.
    pub fn rects(&self, start: usize, end: usize) -> Vec<Rect> {
        let around = |(l, a, b): (&AccessLine, usize, usize)| {
            let count = |to: usize| self.text.get(l.start..to).map_or(0, |t| t.chars().count());
            let cells = (count(a)..count(b)).map(|n| l.cell(n));
            let (left, right) = cells.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or(l.cell(0));
            [left, l.rect[1], right, l.rect[3]]
        };
        if start == end { Vec::new() } else { self.lines((start, end)).map(around).collect() }
    }

    /// The position at a point: the character under it, not the nearest gap,
    /// because what is there is read; after the last one, the end of the line,
    /// where a click puts the caret.
    pub fn at_point(&self, x: i32, y: i32) -> usize {
        let lines = &self.access.lines;
        let line = lines.iter().position(|l| y < l.rect[3]).unwrap_or(lines.len().saturating_sub(1));
        let Some(l) = lines.get(line) else { return 0 };
        let text = self.text.get(l.start..l.end).unwrap_or("");
        let shown = text.strip_suffix('\n').unwrap_or(text);
        let mut last = l.start;
        for (n, (i, _)) in shown.char_indices().enumerate() {
            let (left, right) = l.cell(n);
            if (left..right).contains(&x) {
                return l.start + i;
            }
            last = l.start + i;
        }
        // beside the letters
        if (x < l.cell(0).0) != l.rtl {
            return l.start;
        }
        // the end of a wrapped line is the start of the next one: the caret
        // stays one character before it
        let wrapped = shown.len() == text.len() && line + 1 < lines.len();
        if wrapped { last } else { l.start + shown.len() }
    }

    /// Whether a range goes from right to left: `None` when no line of the text does, and it is not told;
    /// inside, `None` when its lines are of both kinds.
    pub fn flow(&self, range: (usize, usize)) -> Option<Option<bool>> {
        if !self.access.lines.iter().any(|l| l.rtl) {
            return None;
        }
        let mut all = self.lines(range).map(|(l, ..)| l.rtl);
        let first = all.next();
        Some(first.filter(|f| all.all(|l| l == *f)))
    }

    /// The first stretch of a range whose lines go that way, from its end with `back`.
    pub fn find_flow(&self, range: (usize, usize), rtl: bool, back: bool) -> Option<(usize, usize)> {
        self.flow(range)?;
        fn stretch<'a>(lines: impl Iterator<Item = (&'a AccessLine, usize, usize)>, rtl: bool) -> Option<(usize, usize)> {
            let lines = lines.skip_while(|l| l.0.rtl != rtl).take_while(|l| l.0.rtl == rtl);
            lines.map(|(_, a, b)| (a, b)).reduce(|all, l| (all.0.min(l.0), all.1.max(l.1)))
        }
        if back { stretch(self.lines(range).rev(), rtl) } else { stretch(self.lines(range), rtl) }
    }

    /// Finds a text inside a range.
    pub fn find(&self, (start, end): (usize, usize), what: &str, back: bool, fold: bool) -> Option<(usize, usize)> {
        if what.is_empty() {
            return None;
        }
        let place = |i: usize| {
            let mut wanted = what.chars();
            let mut here = self.text[i..end].char_indices();
            loop {
                let Some(w) = wanted.next() else { return Some((i, here.next().map_or(end, |(n, _)| i + n))) };
                let (_, c) = here.next()?;
                if c != w && !(fold && c.to_lowercase().eq(w.to_lowercase())) {
                    return None;
                }
            }
        };
        let mut spots = self.text[start..end].char_indices().map(|(i, _)| start + i);
        if back { spots.rev().find_map(place) } else { spots.find_map(place) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    /// "Ana  Lima\nab\n", wrapped after "Ana  "; 10 pixels a character.
    fn doc() -> Doc {
        let line = |start: usize, end: usize, y: i32, n: i32| AccessLine { start, end, rect: [0, y, 100, y + 10], edges: (0..=n).map(|i| i * 10).collect(), ..AccessLine::default() };
        Doc {
            text: "Ana  Lima\nab\n".into(),
            access: AccessText { anchor: 0, caret: 0, x: 0, lines: vec![line(0, 5, 0, 5), line(5, 10, 10, 4), line(10, 13, 20, 2), line(13, 13, 30, 0)] },
        }
    }

    #[test]
    fn units() {
        let d = doc();
        assert_eq!(d.enclosing(Unit::Character, 1), (1, 2));
        assert_eq!(d.enclosing(Unit::Word, 1), (0, 5));
        assert_eq!(d.enclosing(Unit::Word, 6), (5, 10));
        assert_eq!(d.enclosing(Unit::Line, 6), (5, 10));
        assert_eq!(d.enclosing(Unit::Line, 13), (13, 13));
        assert_eq!(d.enclosing(Unit::Paragraph, 6), (0, 10));
        assert_eq!(d.enclosing(Unit::Document, 6), (0, 13));
        assert_eq!(d.enclosing(Unit::Character, 13), (13, 13));
    }

    #[test]
    fn moves() {
        let d = doc();
        assert_eq!(d.shift(Unit::Character, (0, 1), 1), ((1, 2), 1));
        assert_eq!(d.shift(Unit::Character, (12, 13), 1), ((12, 13), 0));
        assert_eq!(d.shift(Unit::Line, (0, 5), 9), ((13, 13), 3));
        assert_eq!(d.shift(Unit::Line, (13, 13), -1), ((10, 10), -1));
        assert_eq!(d.shift(Unit::Word, (0, 5), 2), ((10, 13), 2));
        assert_eq!(d.shift(Unit::Document, (0, 13), 1), ((0, 13), 0));
        assert_eq!(d.step(Unit::Character, 3, -9), (0, -3));
    }

    #[test]
    fn places() {
        let d = doc();
        assert_eq!(d.rects(1, 7), [[10, 0, 50, 10], [0, 10, 20, 20]]);
        assert_eq!(d.rects(5, 5), [[0; 4]; 0]);
        assert_eq!(d.rects(13, 13), [[0; 4]; 0]);
        assert_eq!(d.at_point(25, 5), 2);
        assert_eq!(d.at_point(39, 12), 8);
        assert_eq!(d.at_point(40, 12), 9);
        assert_eq!(d.at_point(500, 12), 9);
        // a wrapped line ends before its last character
        assert_eq!(d.at_point(500, 5), 4);
        assert_eq!(d.at_point(0, 900), 13);
        assert_eq!(d.find((0, 13), "LIMA", false, true), Some((5, 9)));
        assert_eq!(d.find((0, 13), "a", true, false), Some((10, 11)));
        assert_eq!(d.find((0, 13), "\n", false, false), Some((9, 10)));
        assert_eq!(d.find((0, 4), "Lima", false, false), None);
    }

    /// "ab\nאבג\nד 1\ncd", from left to right and then from right to left, between 0 and 60; 10 pixels a character.
    fn mixed() -> Doc {
        let text = "ab\nאבג\nד 1\ncd";
        let ends = |n: i32| (0..n).map(|i| [60 - 10 * (i + 1), 60 - 10 * i]).chain([[60 - 10 * n; 2]]).collect::<Vec<_>>();
        let line = |start: usize, end: usize, y: i32, n: i32, rtl: bool| AccessLine {
            start,
            end,
            rect: [0, y, 60, y + 10],
            edges: (0..=n).map(|i| if rtl { 60 - 10 * i } else { 10 * i }).collect(),
            rtl,
            cells: if rtl { ends(n) } else { Vec::new() },
        };
        let lines = vec![line(0, 3, 0, 2, false), line(3, 10, 10, 3, true), line(10, 15, 20, 3, true), line(15, 17, 30, 2, false)];
        assert_eq!(text.len(), 17);
        Doc { text: text.into(), access: AccessText { anchor: 0, caret: 0, x: 0, lines } }
    }

    #[test]
    fn places_from_right_to_left() {
        let d = mixed();
        // the second and the third letter; from the middle of a line to the middle of the next one
        assert_eq!(d.rects(5, 9), [[30, 10, 50, 20]]);
        assert_eq!(d.rects(1, 5), [[10, 0, 20, 10], [50, 10, 60, 20]]);
        assert_eq!([59, 45, 30].map(|x| d.at_point(x, 15)), [3, 5, 7]);
        // beside the letters: after the last one, before the first one
        assert_eq!([5, 70].map(|x| d.at_point(x, 15)), [9, 3]);
        assert_eq!([5, 70].map(|x| d.at_point(x, 5)), [0, 2]);
    }

    #[test]
    fn the_flow_is_told_when_it_agrees() {
        let d = mixed();
        assert_eq!(doc().flow((0, 13)), None);
        assert_eq!([(0, 3), (3, 15), (4, 4), (15, 17), (17, 17)].map(|r| d.flow(r).unwrap()), [Some(false), Some(true), Some(true), Some(false), Some(false)]);
        assert_eq!((d.flow((0, 4)), d.flow((0, 17))), (Some(None), Some(None)));
        // each stretch from both ends, cut by the range
        assert_eq!((d.find_flow((0, 17), true, false), d.find_flow((0, 17), true, true)), (Some((3, 15)), Some((3, 15))));
        assert_eq!((d.find_flow((1, 16), false, false), d.find_flow((1, 16), false, true)), (Some((1, 3)), Some((15, 16))));
        assert_eq!((d.find_flow((5, 12), true, true), d.find_flow((5, 12), false, false)), (Some((5, 12)), None));
        assert_eq!(doc().find_flow((0, 13), false, false), None);
    }

    #[test]
    fn what_is_read_is_what_the_caret_crosses() {
        // Persian with a joiner, Hebrew with points, Arabic with vowels, a Latin accent apart, a mark of direction
        for text in ["می‌خواهم بروم", "שָׁלוֹם עוֹלָם", "كَتَبَ الوَلَد", "cafe\u{301} ab", "א\u{200F}ב 12"] {
            let d = Doc { text: text.into(), access: AccessText { anchor: 0, caret: 0, x: 0, lines: Vec::new() } };
            let (mut at, mut stops) = (0, vec![0]);
            while at < text.len() {
                assert_eq!(d.enclosing(Unit::Character, at), (at, unit::next(text, at)));
                assert_eq!(d.next(Unit::Word, at), unit::next_word(text, at), "{text:?} at {at}");
                at = unit::next(text, at);
                stops.push(at);
            }
            assert_eq!(d.step(Unit::Character, 0, 99), (text.len(), stops.len() as i32 - 1));
            assert_eq!(stops.iter().rev().skip(1).fold(text.len(), |at, stop| { assert_eq!(d.prev(Unit::Character, at), *stop); *stop }), 0);
        }
    }
}
