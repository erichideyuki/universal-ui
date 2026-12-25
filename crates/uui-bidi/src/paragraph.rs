// SPDX-License-Identifier: MPL-2.0

//! A paragraph with its levels and its letters joined, and the lines cut from it.

use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

use crate::uax9::{self, Levels, is_removed, reorder};
use crate::unit::{extends, is_base, is_mark};
use crate::{Class, Direction, forms, is_direction_control, mirror};

/// What is drawn as one: a character with its marks, or a lam with its alef.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    /// The first of its bytes in the text.
    pub start: u32,
    /// After the last of them.
    pub end: u32,
    /// Where its second caret cluster starts, for a lam with its alef; 0 for all
    /// the others, which are one cluster.
    pub second: u32,
    /// The first of its bytes in [`Paragraph::shown`].
    pub from: u32,
    /// After the last of them; `from` when nothing is drawn.
    pub to: u32,
    /// From right to left when it is odd. The line may change it: [`Place::level`].
    pub level: u8,
    /// The lowest level of the controls and marks after its first character:
    /// they are not in the line, but they part it.
    after: u8,
    /// It is a mark alone, over the glyph before it: the one that is drawn before it, whatever the
    /// direction, and in the same line.
    pub follows: bool,
    ends: Ends,
}

impl Glyph {
    /// How many caret clusters share its width, the first one at the right.
    pub fn parts(&self) -> i32 {
        1 + i32::from(self.second != 0)
    }
}

/// In place of a glyph: controls that part the line, and go away once it is in
/// order.
const PARTS: u32 = u32::MAX;

/// What rule L1 makes of a glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ends {
    /// It takes the level of the paragraph, and so do the spaces before it.
    Separator,
    /// It takes it at the end of the line.
    Space,
    /// It keeps its own.
    No,
}

/// One paragraph, resolved.
#[derive(Clone, Debug, Default)]
pub struct Paragraph {
    base: u8,
    glyphs: Vec<Glyph>,
    shown: String,
}

impl Paragraph {
    /// Resolves `text`, which is one paragraph: without a line break, or with it
    /// at the end. `window` is the direction of where it is, true from right to left: it serves a text
    /// without a letter that has controls of direction.
    ///
    /// A text without a letter and without them is drawn in the order it is
    /// written, whatever its digits, unless `direction` is [`Direction::Rtl`].
    pub fn new(text: &str, direction: Direction, window: bool) -> Paragraph {
        let chars: Vec<char> = text.chars().collect();
        let bidi = uax9::resolve_as(&chars, |strong, controls| match direction {
            Direction::Rtl => Some(1),
            _ if strong.is_none() && !controls => None,
            Direction::Ltr => Some(0),
            Direction::Auto => Some(strong.unwrap_or(window).into()),
        });
        Paragraph::build(text.len(), &chars, &bidi)
    }

    fn build(bytes: usize, chars: &[char], bidi: &Levels) -> Paragraph {
        let joined = forms::joined(chars, bidi);
        let joined = |i: usize| joined.get(i).copied().unwrap_or(0);
        let mut out = Paragraph { base: bidi.base, glyphs: Vec::with_capacity(chars.len()), shown: String::with_capacity(bytes + bytes / 2) };
        let (mut i, mut byte) = (0, 0u32);
        // the lam of the glyph before, while an alef may join it: its place and its sides
        let mut lam: Option<(char, u8)> = None;
        while i < chars.len() {
            let (first, start, c) = (i, byte, chars[i]);
            let (base, control) = (is_base(c), is_direction_control(c));
            byte += c.len_utf8() as u32;
            i += 1;
            // the cluster, by the rule of `unit::starts`
            let mut parted = false;
            while let Some(c) = chars.get(i).filter(|n| is_direction_control(**n) && c != '\n' || base && extends(**n)) {
                parted |= matches!(c, '\u{200C}' | '\u{200D}');
                byte += c.len_utf8() as u32;
                i += 1;
            }
            let level = bidi.levels[first];
            let from = out.shown.len() as u32;
            let marks = chars[first + 1..i].iter().filter(|c| is_mark(**c));
            let both = lam.take().filter(|_| level & 1 == 1 && joined(first) & 1 != 0).and_then(|(l, sides)| forms::lam_alef(l, c, sides));
            if let (Some(ligature), Some(g)) = (both, out.glyphs.last_mut()) {
                // it takes the place of the lam, before the marks of both
                let place = g.from as usize;
                out.shown.remove(place);
                out.shown.insert(place, ligature);
                out.shown.extend(marks);
                (g.second, g.end, g.to) = (start, byte, out.shown.len() as u32);
                g.after = (first + 1..i).filter(|i| !is_removed(bidi.classes[*i])).map(|i| bidi.levels[i]).min().unwrap_or(g.after).min(g.after);
                continue;
            }
            // the glyph before stays beside it in any line
            let beside = |g: &Glyph| g.to > g.from && g.after >= level && level == if g.ends == Ends::Separator { bidi.base } else { g.level };
            let follows = is_mark(c) && out.glyphs.last().is_some_and(beside);
            if is_mark(c) && !follows {
                // over nothing: such a mark is shown over this space, which keeps it off the letter that may come
                // before it in the line
                out.shown.push('\u{A0}');
            }
            if !control {
                let shape = forms::form(c, joined(first));
                out.shown.push(if level & 1 == 1 { mirror(shape).unwrap_or(shape) } else { shape });
                out.shown.extend(marks);
                if level & 1 == 1 && !parted {
                    lam = Some((c, joined(first)));
                }
            }
            let after = (first + 1..i).filter(|i| !is_removed(bidi.classes[*i])).map(|i| bidi.levels[i]).min().unwrap_or(level);
            let strong = bidi.classes[first..i].iter().any(|c| matches!(c, Class::L | Class::R | Class::AL));
            let ends = match bidi.classes[first] {
                Class::S | Class::B => Ends::Separator,
                _ if strong => Ends::No,
                Class::WS | Class::LRI | Class::RLI | Class::FSI | Class::PDI => Ends::Space,
                c if is_removed(c) => Ends::Space,
                _ => Ends::No,
            };
            out.glyphs.push(Glyph { start, end: byte, second: 0, from, to: out.shown.len() as u32, level, after, follows, ends });
        }
        out
    }

    /// The paragraph goes from right to left.
    pub fn is_rtl(&self) -> bool {
        self.base & 1 == 1
    }

    /// The glyphs in the order they are written, one after the other: all the
    /// bytes of the text are in one of them.
    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }

    /// The characters that are drawn, in the order they are written; a mark that is over
    /// nothing has a space of its own, U+00A0. An engine
    /// that measures it whole gives the advance of each glyph at its `from`, and that is its advance in any
    /// line.
    pub fn shown(&self) -> &str {
        &self.shown
    }

    /// Which glyph has the byte `at` of the text; how many there are for its end.
    pub fn glyph_at(&self, at: usize) -> usize {
        self.glyphs.partition_point(|g| g.end as usize <= at)
    }

    /// The glyphs of the bytes `from..to` of the text.
    pub fn range(&self, from: usize, to: usize) -> Range<usize> {
        let first = self.glyph_at(from);
        first..self.glyphs.partition_point(|g| (g.start as usize) < to).max(first)
    }

    /// Puts some of the glyphs in a line, from left to right. The spaces at its
    /// end go to the end of the paragraph's direction.
    pub fn line(&self, glyphs: Range<usize>, out: &mut Line) {
        out.text.clear();
        out.places.clear();
        // L1, from the end
        let mut ends = true;
        for n in glyphs.rev() {
            let g = &self.glyphs[n];
            ends = g.ends == Ends::Separator || ends && g.ends == Ends::Space;
            if g.after < g.level {
                out.places.push(Place { glyph: PARTS, at: 0, level: g.after });
            }
            out.places.push(Place { glyph: n as u32, at: 0, level: if ends { self.base } else { g.level } });
        }
        out.places.reverse();
        reorder(&mut out.places, |p| p.level);
        out.places.retain(|p| p.glyph != PARTS);
        let mut rest = &mut out.places[..];
        while !rest.is_empty() {
            // L3: from right to left the marks come before what they are over, and are drawn after it
            let marks = rest.windows(2).take_while(|p| p[0].level & 1 == 1 && self.glyphs[p[0].glyph as usize].follows && p[1].glyph + 1 == p[0].glyph).count();
            let (group, others) = rest.split_at_mut(marks + 1);
            for place in group.iter_mut().rev() {
                let g = &self.glyphs[place.glyph as usize];
                place.at = out.text.len() as u32;
                out.text.push_str(&self.shown[g.from as usize..g.to as usize]);
            }
            rest = others;
        }
    }
}

/// A glyph in a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// Which one, of [`Paragraph::glyphs`].
    pub glyph: u32,
    /// The first of its bytes in [`Line::text`].
    pub at: u32,
    /// From right to left when it is odd: its first byte is at its right.
    pub level: u8,
}

/// A line as it is drawn. The same one may be filled again and again.
#[derive(Clone, Debug, Default)]
pub struct Line {
    text: String,
    places: Vec<Place>,
}

impl Line {
    /// What a text engine draws from left to right.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The glyphs from left to right. A mark that [follows](Glyph::follows) another from right to left is
    /// at its left here, where the caret goes over it, and after it in the text.
    pub fn places(&self) -> &[Place] {
        &self.places
    }
}
