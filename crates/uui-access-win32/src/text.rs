// SPDX-License-Identifier: MPL-2.0

//! Positions in the text of a field: units, lines, rectangles. No COM here.

use alloc::string::String;
use alloc::vec::Vec;

use uui_core::{AccessText, Rect};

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

    /// A unit starts at `at`. A word starts where the letters and digits do, as
    /// in the keys of the field, so what is read is what the caret crossed.
    fn starts(&self, unit: Unit, at: usize) -> bool {
        let before = self.text[..at].chars().next_back();
        let after = self.text[at..].chars().next();
        match unit {
            _ if at == 0 => true,
            Unit::Character => true,
            Unit::Word => after.is_some_and(char::is_alphanumeric) && !before.is_some_and(char::is_alphanumeric),
            Unit::Line => self.access.lines.iter().any(|l| l.start == at),
            Unit::Paragraph => before == Some('\n'),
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

    /// Rectangles of a range, one for each line; none for an empty range.
    pub fn rects(&self, start: usize, end: usize) -> Vec<Rect> {
        let mut out = Vec::new();
        for (i, l) in self.access.lines.iter().enumerate() {
            if start == end || end <= l.start || start >= l.end {
                continue;
            }
            let (a, b) = (self.edge(i, start.max(l.start)), self.edge(i, end.min(l.end)));
            out.push([a.min(b), l.rect[1], a.max(b), l.rect[3]]);
        }
        out
    }

    /// Where a position of a line is.
    fn edge(&self, line: usize, at: usize) -> i32 {
        let l = &self.access.lines[line];
        let n = self.text.get(l.start..at).map_or(0, |t| t.chars().count());
        l.edges.get(n).or(l.edges.last()).copied().unwrap_or(l.rect[0])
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
        // the end of a wrapped line is the start of the next one: the caret
        // stays one character before it
        let wrapped = shown.len() == text.len() && line + 1 < lines.len();
        let end = (!wrapped).then_some(l.start + shown.len());
        let spots = shown.char_indices().map(|(i, _)| l.start + i).chain(end);
        spots.take_while(|i| self.edge(line, *i) <= x).last().unwrap_or(l.start)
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
    use uui_core::AccessLine;

    /// "Ana  Lima\nab\n", wrapped after "Ana  "; 10 pixels a character.
    fn doc() -> Doc {
        let line = |start: usize, end: usize, y: i32, n: i32| AccessLine { start, end, rect: [0, y, 100, y + 10], edges: (0..=n).map(|i| i * 10).collect() };
        Doc {
            text: "Ana  Lima\nab\n".into(),
            access: AccessText { anchor: 0, caret: 0, lines: vec![line(0, 5, 0, 5), line(5, 10, 10, 4), line(10, 13, 20, 2), line(13, 13, 30, 0)] },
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
}
