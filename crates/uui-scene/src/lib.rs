// SPDX-License-Identifier: MPL-2.0

//! Drawing target of `universal-ui`.
//!
//! [`Target`] is the one interface every drawing goes through: themes paint
//! chrome on it, text engines put glyph masks on it, and a renderer, a scene
//! recorder or a plain pixel canvas implements it. Every operation is in
//! integer device pixels; nothing here uses floating point, because the
//! i586 floor runs these paths on the x87 (`docs/tecnica-de-desenho.md` §3.5).
//!
//! The boundary with the UniversalBox personalities and the reasons are in
//! `docs/estrutura-e-fronteira.md`. This crate is a skeleton: types and the
//! trait only.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// A rectangle as `[left, top, right, bottom]` in device pixels; the right and
/// bottom edges are excluded. The same layout as `ubox-win-draw` and
/// `ubox-ui-era`, so no conversion happens at the boundary.
pub type Rect = [i32; 4];

/// A colour as `0x00RRGGBB`. Callers holding a `COLORREF` (`0x00BBGGRR`)
/// convert before calling (`uui_theme::rgb`).
pub type Rgb = u32;

/// An 8×8 one-bit pattern, one byte per row, bit 7 the leftmost pixel.
///
/// Covers the dotted focus rectangle, the checkered scroll-bar track and the
/// 50 % grey of the era themes.
pub type Pattern8 = [u8; 8];

/// Depth of a coverage mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskDepth {
    /// One bit per pixel, bit 7 of each byte the leftmost; set means covered.
    A1,
    /// One byte per pixel, 0 transparent to 255 covered.
    A8,
}

/// A coverage mask: glyphs, check marks, arrows, radio rings.
#[derive(Clone, Copy, Debug)]
pub struct Mask<'a> {
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// Bytes from one row to the next.
    pub stride: usize,
    /// Depth of each pixel.
    pub depth: MaskDepth,
    /// The rows, top first.
    pub bits: &'a [u8],
}

/// How the alpha byte of an [`Image`] is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageAlpha {
    /// The high byte is ignored; the image is opaque.
    Opaque,
    /// The high byte is alpha and the colour channels are premultiplied.
    Premultiplied,
}

/// A block of 32-bit pixels (`0xAARRGGBB`): a cached host-painter image, an icon.
#[derive(Clone, Copy, Debug)]
pub struct Image<'a> {
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// Pixels from one row to the next.
    pub stride: usize,
    /// How the alpha byte is read.
    pub alpha: ImageAlpha,
    /// The rows, top first.
    pub pixels: &'a [u32],
}

/// Direction of a [`Target::gradient`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// From the left edge to the right edge.
    Horizontal,
    /// From the top edge to the bottom edge.
    Vertical,
}

/// Where the drawing goes.
///
/// These are the tier-0 primitives (`docs/tecnica-de-desenho.md` §3.4): every
/// renderer draws them, in software or with the host's 2D primitives. Each
/// operation is clipped to [`Target::clip`] and to [`Target::bounds`];
/// drawing outside is not an error. Order matters: a later operation covers
/// an earlier one.
pub trait Target {
    /// The drawable area, `[0, 0, width, height]`.
    fn bounds(&self) -> Rect;

    /// Display pixels per logical pixel of what is drawn now. Only a drawing
    /// whose detail depends on it asks (the strokes of an icon); rectangles are
    /// in display pixels already. A renderer has no scale: [`Scaled`] tells it.
    fn scale(&self) -> Scale {
        Scale::ONE
    }

    /// The current clip rectangle, always inside [`Target::bounds`].
    fn clip(&self) -> Rect;

    /// Replaces the clip rectangle; it is intersected with the bounds.
    fn set_clip(&mut self, clip: Rect);

    /// Fills `r` with a solid colour.
    fn fill(&mut self, r: Rect, color: Rgb);

    /// Fills `r` with an 8×8 pattern anchored at `origin`: set bits take
    /// `fg`, clear bits take `bg`, or are left untouched when `bg` is `None`.
    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>);

    /// Inverts every pixel of `r`. In a true-colour target each component
    /// becomes 255 minus it; in a palette target the target defines the rule
    /// (UniversalBox `docs/projeto/18-visual-dos-controles.md` §2c).
    fn invert(&mut self, r: Rect);

    /// Paints `color` through a coverage mask whose top-left corner is at
    /// `(x, y)`.
    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb);

    /// Copies an image whose top-left corner is at `(x, y)`.
    fn image(&mut self, x: i32, y: i32, image: &Image<'_>);

    /// Fills `r` with a linear gradient from `from` to `to` along `axis`.
    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis);
}

/// A target that tells the scale of what is drawn on it.
pub struct Scaled<'a> {
    /// Where the drawing goes.
    pub target: &'a mut dyn Target,
    /// Display pixels per logical pixel.
    pub scale: Scale,
}

impl Target for Scaled<'_> {
    fn bounds(&self) -> Rect {
        self.target.bounds()
    }

    fn scale(&self) -> Scale {
        self.scale
    }

    fn clip(&self) -> Rect {
        self.target.clip()
    }

    fn set_clip(&mut self, clip: Rect) {
        self.target.set_clip(clip);
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        self.target.fill(r, color);
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.target.pattern(r, pattern, origin, fg, bg);
    }

    fn invert(&mut self, r: Rect) {
        self.target.invert(r);
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask(x, y, mask, color);
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.target.image(x, y, image);
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.target.gradient(r, from, to, axis);
    }
}

mod scale;
pub mod shape;
pub use scale::{Scale, fit, mid};
