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
//! engine's. All measures are integer pixels; fractions stay inside the
//! engine. This crate is a skeleton: types and the trait only.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub use uui_scene::{Rgb, Target};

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
    /// Height in pixels; positive is the cell height, negative the character
    /// height without internal leading (the public `LOGFONT` convention).
    pub height: i32,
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
    /// [`Text::units`]); units inside one glyph or cluster get 0 after the
    /// first.
    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]);

    /// Draws `text` with its baseline at `baseline` and its origin at `x`.
    /// `dx`, when given, fixes the advance of each code unit instead of the
    /// font's own.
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
