// SPDX-License-Identifier: MPL-2.0

//! A line of text whose letters may go both ways: what is given to be drawn
//! ([`Run`]), and where its characters are ([`LineMap`]). See `docs/rtl.md` §3.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::iter::once;
use core::ops::Range;

use uui_bidi::{Direction, Line, Paragraph};
use uui_text::FontId;

use crate::AccessLine;
use crate::env::{nearest64, up64};

/// A text to measure or to draw: a whole one, which `&str`, `&String` and the like
/// turn into by themselves, or a line of a longer one.
#[derive(Clone, Copy, Debug)]
pub struct Run<'a> {
    /// The paragraph: its first letter tells the direction, and what is beside the
    /// line tells how its letters join.
    text: &'a str,
    from: usize,
    to: usize,
    /// It is a line, whose last spaces may hang.
    line: bool,
    /// Whether the paragraph is all from left to right, when who made the run knows it.
    known: Option<bool>,
    direction: Direction,
}

impl<'a> Run<'a> {
    /// The bytes `from..to` of `text`, which is a line of [`crate::Env::wrap`], or a part
    /// of one from its start. A line break that ends it is left out.
    ///
    /// The spaces at the end of a line that was broken hang, and in another
    /// line those that do not fit: they are not drawn, and do not count where it is aligned.
    ///
    /// It reads the whole paragraph each time. Who has many lines, or long ones, keeps a [`ParagraphSpan`] beside them.
    pub fn line(text: &'a str, (from, to): (usize, usize)) -> Run<'a> {
        ParagraphSpan::at(text, from).line(text, (from, to))
    }

    /// The direction the text is written in, where its first letter does not tell it: that
    /// of a path, or of a code. The side it is aligned to is that of the window.
    pub fn direction(self, direction: Direction) -> Run<'a> {
        Run { direction, ..self }
    }

    /// What is written in it.
    pub fn as_str(&self) -> &'a str {
        &self.text[self.from..self.to]
    }

    /// All of it goes from left to right.
    pub fn is_plain(&self) -> bool {
        match self.known {
            Some(plain) => plain && self.direction != Direction::Rtl,
            None => self.direction.is_plain(self.text),
        }
    }

    /// The paragraph, and the direction it was given.
    pub(crate) fn paragraph(&self) -> (&'a str, Direction) {
        (self.text, self.direction)
    }

    /// How many bytes of a plain one do not hang, by the advance of each.
    pub(crate) fn kept(&self, advances: &[i32], room: i32) -> usize {
        let text = self.as_str();
        if !self.line || !text.ends_with(' ') {
            return text.len();
        }
        let mut len = text.trim_end_matches(' ').len();
        if self.to == self.text.len() {
            let mut used: i32 = advances[..len].iter().sum();
            while len < text.len() && up64(used + advances[len]) <= room {
                used += advances[len];
                len += 1;
            }
        }
        len
    }
}

/// Where a paragraph of a longer text is, and what is to be known of it to draw one of its lines without
/// reading the others. It is to be kept beside the lines of [`crate::Env::wrap`] until the text changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParagraphSpan {
    /// Its first byte.
    pub from: usize,
    /// After its last one, without the line break.
    pub to: usize,
    plain: bool,
}

impl ParagraphSpan {
    /// The paragraph with the byte `at` of `text`.
    pub fn at(text: &str, at: usize) -> ParagraphSpan {
        let from = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let to = text[at..].find('\n').map_or(text.len(), |i| at + i);
        ParagraphSpan { from, to, plain: uui_bidi::plain(&text[from..to]) }
    }

    /// All those of a text, one after the other.
    pub fn all(text: &str) -> impl Iterator<Item = ParagraphSpan> + '_ {
        let mut next = Some(0);
        core::iter::from_fn(move || {
            let p = ParagraphSpan::at(text, next?);
            next = (p.to < text.len()).then_some(p.to + 1);
            Some(p)
        })
    }

    /// [`Run::line`], for a line of this paragraph; `text` is the whole text.
    pub fn line<'a>(&self, text: &'a str, (from, to): (usize, usize)) -> Run<'a> {
        Run { text: &text[self.from..self.to], from: from - self.from, to: to.min(self.to) - self.from, line: true, known: Some(self.plain), direction: Direction::Auto }
    }
}

impl<'a> From<&'a str> for Run<'a> {
    fn from(text: &'a str) -> Run<'a> {
        Run { text, from: 0, to: text.len(), line: false, known: None, direction: Direction::Auto }
    }
}

impl<'a> From<&'a String> for Run<'a> {
    fn from(text: &'a String) -> Run<'a> {
        text.as_str().into()
    }
}

impl<'a> From<&'a Box<str>> for Run<'a> {
    fn from(text: &'a Box<str>) -> Run<'a> {
        (&**text).into()
    }
}

impl<'a> From<&'a Cow<'_, str>> for Run<'a> {
    fn from(text: &'a Cow<'_, str>) -> Run<'a> {
        (&**text).into()
    }
}

/// A paragraph that is not drawn as it is written, with all that was worked out for it.
pub(crate) struct Resolved {
    text: String,
    direction: Direction,
    /// The window goes from right to left.
    window: bool,
    pub paragraph: Paragraph,
    /// The font the advances are of; `None` when they are to be measured.
    pub font: Option<FontId>,
    /// The advance of each glyph, in 1/64 of a pixel.
    pub advances: Vec<i32>,
    /// The last line cut from it.
    pub line: Line,
}

impl Resolved {
    pub fn new(text: &str, direction: Direction, window: bool) -> Resolved {
        Resolved { text: text.into(), direction, window, paragraph: Paragraph::new(text, direction, window), font: None, advances: Vec::new(), line: Line::default() }
    }

    pub fn is(&self, text: &str, direction: Direction, window: bool) -> bool {
        (self.direction, self.window) == (direction, window) && self.text == text
    }

    pub fn glyphs(&self, run: &Run<'_>) -> Range<usize> {
        self.paragraph.range(run.from, run.to)
    }

    /// The width of some glyphs, in 1/64 of a pixel.
    pub fn width64(&self, glyphs: Range<usize>) -> i32 {
        self.advances[glyphs].iter().sum()
    }

    fn is_space(&self, glyph: usize) -> bool {
        self.text.as_bytes()[self.paragraph.glyphs()[glyph].start as usize] == b' '
    }

    /// Those of a run that do not hang.
    pub fn kept(&self, run: &Run<'_>, room: i32) -> Range<usize> {
        let all = self.glyphs(run);
        let mut end = all.end;
        if run.line {
            while end > all.start && self.is_space(end - 1) {
                end -= 1;
            }
            if run.to == run.text.len() {
                let mut used = self.width64(all.start..end);
                while end < all.end && up64(used + self.advances[end]) <= room {
                    used += self.advances[end];
                    end += 1;
                }
            }
        }
        all.start..end
    }

    /// As many of the first glyphs as go in `room`, in 1/64 of a pixel, and their width.
    pub fn cut(&self, glyphs: Range<usize>, room: i32) -> (Range<usize>, i32) {
        let (mut end, mut used) = (glyphs.start, 0);
        while end < glyphs.end && used + self.advances[end] <= room {
            used += self.advances[end];
            end += 1;
        }
        (glyphs.start..end, used)
    }

    /// Breaks the paragraph in lines of at most `width`, in 1/64 of a pixel, as
    /// [`crate::Env::wrap`] does, and never inside a glyph nor before the marks over it.
    pub fn wrap(&self, width: i32, mut line: impl FnMut(usize, usize)) {
        let glyphs = self.paragraph.glyphs();
        let (mut start, mut used, mut space) = (0, 0, None);
        for (i, w) in self.advances.iter().enumerate() {
            if used + w > width && i > start && !self.is_space(i) {
                let mut at = space.filter(|s| *s > start).unwrap_or(i);
                while at > start && glyphs[at].follows {
                    at -= 1;
                }
                if at == start {
                    used += w;
                    continue;
                }
                line(glyphs[start].start as usize, glyphs[at].start as usize);
                start = at;
                used = self.width64(start..i);
                space = None;
            }
            used += w;
            if self.is_space(i) && !glyphs.get(i + 1).is_some_and(|g| g.follows) {
                space = Some(i + 1);
            }
        }
        line(glyphs.get(start).map_or(0, |g| g.start as usize), self.text.len());
    }

    /// Where the glyphs of a run are.
    pub fn map(&mut self, run: &Run<'_>, room: i32) -> LineMap {
        let (all, kept) = (self.glyphs(run), self.kept(run, room));
        self.paragraph.line(kept.clone(), &mut self.line);
        let (rtl, falls) = (self.paragraph.is_rtl(), self.window);
        let width = up64(self.width64(kept.clone()));
        // where each glyph is, in the order they are written: no sort is needed
        let mut at = 0;
        let mut places = Vec::new();
        places.resize(kept.len(), (0, 0));
        for place in self.line.places() {
            places[place.glyph as usize - all.start] = (at, place.level);
            at += self.advances[place.glyph as usize];
        }
        // what hangs goes on in the direction of the text
        if rtl {
            at = 0;
        }
        let mut cells = Vec::with_capacity(all.len());
        for n in all {
            let (g, w, hangs) = (&self.paragraph.glyphs()[n], self.advances[n], n >= kept.end);
            let (from, level) = places.get(n - kept.start).copied().unwrap_or((if rtl { at - w } else { at }, rtl.into()));
            if hangs {
                at += if rtl { -w } else { w };
            }
            let to = from + w;
            let mut cell = |at: u32, from: i32, to: i32| {
                let (from, to) = if falls { (width - nearest64(to), width - nearest64(from)) } else { (nearest64(from), nearest64(to)) };
                // past the end that is at the edge of the area there is no room
                let (from, to) = if hangs && rtl != falls { (from.clamp(0, room.max(0)), to.clamp(0, room.max(0))) } else { (from, to) };
                cells.push(Cell { at: (at as usize).saturating_sub(run.from), from, to, rises: (level & 1 == 1) == falls });
            };
            if g.second == 0 {
                cell(g.start, from, to);
            } else {
                let half = from + self.advances[n] / 2;
                cell(g.start, half, to);
                cell(g.second, from, half);
            }
        }
        LineMap { edges: Vec::new(), cells, len: run.to - run.from, falls, rtl, width }
    }
}

/// A caret cluster: what an arrow crosses.
#[derive(Clone, Copy, Debug)]
struct Cell {
    /// Its first byte in the line.
    at: usize,
    from: i32,
    to: i32,
    /// Its first side is `from`.
    rises: bool,
}

impl Cell {
    fn side(&self, first: bool) -> i32 {
        if first == self.rises { self.from } else { self.to }
    }

    /// The pixel `x` is nearer to its first side.
    fn is_first(&self, x: i32) -> bool {
        is_first(x, self.from, self.to, self.rises)
    }
}

/// A pixel is nearer to the first side of what is in `from..to`: the start of it when it
/// `rises`. Turned over, left for right, the answer is the same.
fn is_first(x: i32, from: i32, to: i32, rises: bool) -> bool {
    if rises { x < (from + to + 1) >> 1 } else { x >= (from + to) >> 1 }
}

/// Where the characters of a line are ([`crate::Env::line_map`]), as [`crate::Env::draw_text`] puts them at
/// [`crate::Align::Start`].
///
/// Places are pixels from the start of the line, to the side the window reads to. The bytes are
/// counted from the start of the line too.
///
/// A place of the caret is a byte and whether it is `leading`: where text of one direction
/// touches one of the other, the end of the character before the byte
/// and the start of the one at it are apart. `leading` is the second.
#[derive(Clone, Debug)]
pub struct LineMap {
    /// Of a plain line, where each byte starts and where the last one ends.
    edges: Vec<i32>,
    /// Of any other, its caret clusters, in the order they are written.
    cells: Vec<Cell>,
    len: usize,
    /// A plain line goes against the window: its edges come down.
    falls: bool,
    rtl: bool,
    width: i32,
}

impl LineMap {
    /// Of a plain one, by the advance of each byte.
    pub(crate) fn plain(run: &Run<'_>, advances: &[i32], room: i32, falls: bool) -> LineMap {
        let mut edges = Vec::with_capacity(advances.len() + 1);
        let mut at = 0;
        for x in advances.iter().chain(once(&0)) {
            edges.push(nearest64(at));
            at += x;
        }
        let width = up64(advances[..run.kept(advances, room)].iter().sum());
        if falls {
            // what hangs is past the edge of the area
            edges.iter_mut().for_each(|x| *x = (width - *x).max(0));
        }
        LineMap { edges, cells: Vec::new(), len: advances.len(), falls, rtl: false, width }
    }

    /// All of it is written from left to right.
    pub fn is_plain(&self) -> bool {
        self.cells.is_empty()
    }

    /// The text goes from right to left.
    pub fn is_rtl(&self) -> bool {
        self.rtl
    }

    /// Width of the line, without what hangs, rounded up.
    pub fn width(&self) -> i32 {
        self.width
    }

    /// Which cluster has a byte.
    fn cell_at(&self, byte: usize) -> usize {
        self.cells.partition_point(|c| c.at <= byte).saturating_sub(1)
    }

    /// Where the caret goes at a byte.
    pub fn x_of(&self, byte: usize, leading: bool) -> i32 {
        if self.cells.is_empty() {
            return self.edges.get(byte).or(self.edges.last()).copied().unwrap_or(0);
        }
        let at = self.cell_at(byte);
        if byte >= self.len {
            self.cells[at].side(false)
        } else if leading || at == 0 || self.cells[at].at != byte {
            self.cells[at].side(true)
        } else {
            self.cells[at - 1].side(false)
        }
    }

    /// The place of the caret nearest to the pixel `x`. `text` is the line.
    pub fn byte_at(&self, text: &str, x: i32) -> (usize, bool) {
        if self.cells.is_empty() {
            let mut chars = text.char_indices();
            let place = chars.find_map(|(i, c)| {
                let (a, b) = (self.edges[i], self.edges[i + c.len_utf8()]);
                // nearer to its first side, and inside it or before it
                is_first(x, a.min(b), a.max(b), !self.falls).then_some((i, if self.falls { x < a } else { x >= a }))
            });
            return place.unwrap_or((text.len(), false));
        }
        // beside the letters is the end of the line on that side, whatever is written there
        let ends = self.cells.iter().fold((i32::MAX, i32::MIN), |e, c| (e.0.min(c.from), e.1.max(c.to)));
        if x < ends.0 || x >= ends.1 {
            let first = (x < ends.0) == (self.rtl == self.falls);
            return if first { (0, true) } else { (self.len, false) };
        }
        // the last of those as near as it: what hangs has no width
        let away = |c: &Cell| (c.from - x).max(x + 1 - c.to).max(0);
        let nearest = (0..self.cells.len()).rev().min_by_key(|n| away(&self.cells[*n])).unwrap_or(0);
        if self.cells[nearest].is_first(x) {
            return (self.cells[nearest].at, true);
        }
        (self.cells.get(nearest + 1).map_or(self.len, |c| c.at), false)
    }

    /// Both sides of the caret cluster of a byte; at the end of the line it has no width.
    pub fn cell(&self, text: &str, byte: usize) -> (i32, i32) {
        if byte >= self.len {
            let x = self.x_of(byte, false);
            return (x, x);
        }
        if self.cells.is_empty() {
            let (a, b) = (self.edges[byte], self.edges[byte + text[byte..].chars().next().map_or(0, char::len_utf8)]);
            return (a.min(b), a.max(b));
        }
        let c = self.cells[self.cell_at(byte)];
        (c.from, c.to)
    }

    /// Where the bytes `a..b` are, for a selection: pieces that do not touch, from
    /// start to end. A plain line has one.
    pub fn spans(&self, a: usize, b: usize) -> impl Iterator<Item = (i32, i32)> + use<> {
        let mut pieces: Vec<(i32, i32)> = Vec::new();
        for c in self.cells.iter().filter(|c| (a..b).contains(&c.at) && c.from < c.to) {
            // the few there are stay in order, and one that touches others becomes one with them
            let i = pieces.partition_point(|p| p.1 < c.from);
            let n = pieces[i..].partition_point(|p| p.0 <= c.to);
            let one = pieces[i..i + n].iter().fold((c.from, c.to), |a, p| (a.0.min(p.0), a.1.max(p.1)));
            if n == 0 {
                pieces.insert(i, one);
            } else {
                pieces[i] = one;
                pieces.drain(i + 1..i + n);
            }
        }
        let one = self.cells.is_empty().then(|| (self.x_of(a, true), self.x_of(b, false)));
        one.map(|(a, b)| (a.min(b), a.max(b))).filter(|s| s.0 < s.1).into_iter().chain(pieces)
    }

    /// The line for assistive technology: `text` is the line with its line break, `at` its first byte in
    /// the whole text, `x` where it starts, and `y` its top and bottom.
    pub fn access(&self, text: &str, at: usize, x: i32, y: (i32, i32)) -> AccessLine {
        let place = |byte: usize| x + self.x_of(byte, byte < self.len);
        let mut edges: Vec<i32> = text.char_indices().map(|(i, _)| place(i)).collect();
        edges.push(place(text.len()));
        let cells: Vec<[i32; 2]> = if self.cells.is_empty() {
            Vec::new()
        } else {
            text.char_indices().map(|(i, _)| self.cell(text, i)).map(|(a, b)| [x + a, x + b]).collect()
        };
        let sides = || cells.iter().flatten().chain(&edges).copied();
        let rect = [sides().min().unwrap_or(x), y.0, sides().max().unwrap_or(x), y.1];
        AccessLine { start: at, end: at + text.len(), rect, edges, rtl: self.rtl, cells }
    }
}
