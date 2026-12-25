// SPDX-License-Identifier: MPL-2.0

//! Text interface of `universal-ui`.
//!
//! A [`TextEngine`] opens fonts from a description, measures text and draws
//! it on a [`Target`]. Measuring and drawing go through the same engine, so a
//! measured extent always matches what is drawn. Every engine (GDI and
//! Uniscribe, DirectWrite, cosmic-text, pre-rasterized glyphs) implements
//! the same trait (`docs/tecnica-de-desenho.md` §5).
//!
//! Line breaking, prefixes, ellipses and tabs are the caller's rules, not the
//! engine's. Sizes and advances are in 1/64 of a display pixel, added without
//! rounding; the other measures are whole pixels. An engine draws from left to
//! right what it gets, in the order it gets it: the order and the joined letters of a text written from right to
//! left are the caller's too (`uui-bidi`), and only the marks over Hebrew and Arabic letters are the engine's.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

use alloc::string::String;
use core::ops::Range;

pub use uui_scene::{Rgb, Target};

/// No Hebrew or Arabic letter: true for most of what is drawn, of which nothing
/// more is asked.
#[inline]
fn is_alone(c: char) -> bool {
    c < '\u{590}' || ('\u{900}'..'\u{FB1D}').contains(&c)
}

/// Text as the caller holds it: UTF-8 (the library's apps) or UTF-16 (a
/// Unicode-inside personality). Malformed UTF-16 from a guest passes through
/// unchanged; the engine decides how to draw it.
#[derive(Clone, Copy, Debug)]
pub enum Text<'a> {
    /// UTF-8.
    Utf8(&'a str),
    /// UTF-16 code units.
    Utf16(&'a [u16]),
}

impl Text<'_> {
    /// Number of code units (bytes for UTF-8, 16-bit units for UTF-16); the
    /// length of the `advances` and `dx` arrays.
    pub fn units(&self) -> usize {
        match self {
            Text::Utf8(s) => s.len(),
            Text::Utf16(s) => s.len(),
        }
    }

    /// Calls `f` for each thing drawn as one: its code units, its character and,
    /// for a Hebrew or Arabic one with marks after it, the whole of it; otherwise that is empty.
    #[inline]
    pub fn each(&self, mut f: impl FnMut(Range<usize>, char, &str)) {
        match self {
            Text::Utf8(s) => {
                let (mut rest, mut at) = (s.chars(), 0);
                while let Some(c) = rest.next() {
                    let mut to = at + c.len_utf8();
                    if is_alone(c) {
                        f(at..to, c, "");
                        at = to;
                        continue;
                    }
                    let mut whole = "";
                    if uui_bidi::is_base(c) {
                        let marks = uui_bidi::marks(rest.as_str());
                        if marks > 0 {
                            to += marks;
                            (rest, whole) = (s[to..].chars(), &s[at..to]);
                        }
                    }
                    f(at..to, c, whole);
                    at = to;
                }
            }
            Text::Utf16(s) => {
                let mut rest = char::decode_utf16(s.iter().copied()).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).peekable();
                let (mut whole, mut at) = (String::new(), 0);
                while let Some(c) = rest.next() {
                    let mut to = at + c.len_utf16();
                    whole.clear();
                    if !is_alone(c) && uui_bidi::is_base(c) {
                        while let Some(mark) = rest.next_if(|c| uui_bidi::is_mark(*c)) {
                            if whole.is_empty() {
                                whole.push(c);
                            }
                            whole.push(mark);
                            to += mark.len_utf16();
                        }
                    }
                    f(at..to, c, &whole);
                    at = to;
                }
            }
        }
    }
}

/// How glyphs are rasterized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Smoothing {
    /// One-bit glyphs, no antialiasing (era themes, 8-bit displays).
    Mono,
    /// Greyscale antialiasing.
    Gray,
}

/// Description of a font to open.
#[derive(Clone, Copy, Debug)]
pub struct FontSpec<'a> {
    /// Face name; the engine substitutes a host face when it is missing.
    pub face: Text<'a>,
    /// Height in 1/64 of a display pixel; positive is the cell height, negative
    /// the character height without internal leading (the sign convention of the
    /// public `LOGFONT`). A fraction matters at 125 %, where 14 becomes 17.5.
    pub height64: i32,
    /// Weight, 1 to 1000; 400 normal, 700 bold.
    pub weight: u16,
    /// Italic.
    pub italic: bool,
    /// Underline.
    pub underline: bool,
    /// Strike-out.
    pub strike: bool,
    /// Fixed pitch requested.
    pub fixed_pitch: bool,
    /// Rasterization.
    pub smoothing: Smoothing,
}

/// An open font of one engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FontId(pub u32);

/// Measures of an open font, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FontMetrics {
    /// Cell height: ascent plus descent.
    pub height: i32,
    /// From the top of the cell to the baseline.
    pub ascent: i32,
    /// From the baseline to the bottom of the cell.
    pub descent: i32,
    /// Leading inside the cell height.
    pub internal_leading: i32,
    /// Leading the font suggests between lines.
    pub external_leading: i32,
    /// Height of a capital letter, in 1/64 of a pixel: what a label is centred by.
    /// Unlike ascent and descent, it is the same in every build of a font.
    pub cap64: i32,
    /// Average character width.
    pub average_width: i32,
    /// Widest character.
    pub max_width: i32,
}

/// A text engine.
pub trait TextEngine {
    /// Opens a font; the engine picks the nearest face it has.
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId;

    /// Releases a font opened by [`TextEngine::open`].
    fn close(&mut self, font: FontId);

    /// Measures of an open font.
    fn metrics(&self, font: FontId) -> FontMetrics;

    /// Writes the advance of each code unit of `text` to `out` (length
    /// [`Text::units`]), in 1/64 of a pixel; units inside one glyph or cluster
    /// get 0 after the first. A font opened with [`Smoothing::Mono`] answers
    /// whole pixels, multiples of 64.
    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]);

    /// Draws `text` with its baseline at `baseline` and its origin at `x`.
    /// Each glyph goes to the pixel nearest to the sum of the advances before it.
    /// `dx`, when given, fixes the advance of each code unit, in whole pixels,
    /// instead of the font's own; what is [drawn as one](Text::each) takes the sum of its units.
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        t: &mut dyn Target,
        font: FontId,
        x: i32,
        baseline: i32,
        text: Text<'_>,
        dx: Option<&[i32]>,
        color: Rgb,
    );
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;

    fn seen(text: Text<'_>) -> Vec<(Range<usize>, char, String)> {
        let mut out = Vec::new();
        text.each(|r, c, whole| out.push((r, c, whole.into())));
        out
    }

    #[test]
    fn marks_go_with_a_hebrew_or_arabic_letter() {
        let text = "ae\u{301}\u{5E9}\u{5C1}\u{5B8}\u{5DC}\u{1F600}\u{FEFB}\u{64E}";
        let expected = ["a", "e", "\u{301}", "\u{5E9}\u{5C1}\u{5B8}", "\u{5DC}", "\u{1F600}", "\u{FEFB}\u{64E}"];
        let wide: Vec<u16> = text.encode_utf16().collect();
        let (mut at, mut at16) = (0, 0);
        for ((a, b), e) in seen(Text::Utf8(text)).into_iter().zip(seen(Text::Utf16(&wide))).zip(expected) {
            let whole = if e.chars().count() > 1 { e } else { "" };
            let (to, to16) = (at + e.len(), at16 + e.encode_utf16().count());
            assert_eq!(a, (at..to, e.chars().next().unwrap(), whole.into()));
            assert_eq!(b, (at16..to16, e.chars().next().unwrap(), whole.into()));
            (at, at16) = (to, to16);
        }
        assert_eq!((at, at16), (text.len(), wide.len()));
        // half a pair, as a guest may send
        assert_eq!(seen(Text::Utf16(&[0xD800, 0x41])).len(), 2);
    }
}
