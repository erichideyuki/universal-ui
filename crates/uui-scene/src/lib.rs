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

/// A checker of 1, 2 or 4 pixels, for a scale of so many whole pixels: what fits the eight of a pattern.
pub const fn checker(whole: i32) -> Pattern8 {
    match whole {
        i32::MIN..=1 => [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55],
        2 | 3 => [0xCC, 0xCC, 0x33, 0x33, 0xCC, 0xCC, 0x33, 0x33],
        _ => [0xF0, 0xF0, 0xF0, 0xF0, 0x0F, 0x0F, 0x0F, 0x0F],
    }
}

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

    /// The same with each row of the mask read from the right: its last pixel is
    /// at `x`. Here each row goes to [`Target::mask`] turned over, in pieces. A
    /// target that only moves or cuts what is drawn passes it on, which costs less; one
    /// that changes the coverage must not, or it would not see this one.
    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        let clip = self.clip();
        rows_back(x, y, mask, clip, &mut |x, y, row| self.mask(x, y, row, color));
    }

    /// True when what is drawn comes out turned over, left for right, as it does through a
    /// [`Mirror`]. A target that draws on another one gives the answer of that one:
    /// [`upright`] asks it.
    fn mirrored(&self) -> bool {
        false
    }

    /// Copies an image whose top-left corner is at `(x, y)`.
    fn image(&mut self, x: i32, y: i32, image: &Image<'_>);

    /// Fills `r` with a linear gradient from `from` to `to` along `axis`.
    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis);

    /// Paints `color` over `r` with the opacity `alpha`: the mask of a
    /// rectangle with the same coverage everywhere, and the same pixels.
    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        const RUN: i32 = 128;
        let (r, row) = (shape::intersect(r, self.clip()), [alpha; RUN as usize]);
        for y in r[1]..r[3] {
            for x in (r[0]..r[2]).step_by(RUN as usize) {
                let width = (r[2] - x).min(RUN);
                self.mask(x, y, &Mask { width, height: 1, stride: width as usize, depth: MaskDepth::A8, bits: &row[..width as usize] }, color);
            }
        }
    }

    /// Takes a whole shape of [`shape`], and answers true. A target that does
    /// not know shapes answers false, as here, and gets the operations above
    /// instead; one that changes what is drawn on the way to another target
    /// must not pass them on as they are. It pays in a target that keeps what
    /// is drawn: a shape is one thing to keep, not two for each of its rows.
    fn shape(&mut self, shape: &shape::Shape) -> bool {
        _ = shape;
        false
    }

    /// The same for [`shape::polygon16`].
    fn polygon(&mut self, points: &[(i32, i32)], color: Rgb, smoothing: shape::Smoothing) -> bool {
        _ = (points, color, smoothing);
        false
    }

    /// Paints a surface of a layer that shows, blurred, what is below it, with corners of `radius`. Only the tree knows what is below: any other
    /// target answers false, as here, and the caller paints an opaque surface.
    fn glass(&mut self, r: Rect, radius: i32, smoothing: shape::Smoothing) -> bool {
        _ = (r, radius, smoothing);
        false
    }

    /// Starts a group: what is drawn from here to [`Target::end_group`], inside
    /// `r` and the clip, is shown as one thing with one opacity. False in a
    /// target that cannot do it, as here: then nothing was started, and the
    /// caller draws as usual and calls no `end_group`. The clip set at the start
    /// is the one to be set at the end; one group may be inside another.
    fn begin_group(&mut self, r: Rect) -> bool {
        _ = r;
        false
    }

    /// Ends the last group started: with the opacity 0 nothing of it shows, and
    /// with 255 it is as if there had been no group, to the pixel.
    fn end_group(&mut self, alpha: u8) {
        _ = alpha;
    }

    /// The note of what was drawn that depends on where it is on the screen, and
    /// so cannot be moved there by any distance: [`PATTERNED`] and [`BLENDED`].
    /// `None` in a target that takes none; [`Scaled`] does.
    fn anchored(&mut self) -> Option<&mut u8> {
        None
    }
}

/// In [`Target::anchored`]: a pattern anchored at the corner of the window. One with
/// another origin is taken to go with what it is part of.
pub const PATTERNED: u8 = 1;

/// In [`Target::anchored`]: a gradient or an image, which a renderer may dither by the
/// place of each pixel.
pub const BLENDED: u8 = 2;

/// A target that tells the scale of what is drawn on it.
pub struct Scaled<'a> {
    /// Where the drawing goes.
    pub target: &'a mut dyn Target,
    /// Display pixels per logical pixel.
    pub scale: Scale,
    anchored: u8,
}

impl<'a> Scaled<'a> {
    /// What is drawn goes to `target`, and is told `scale`.
    pub fn new(target: &'a mut dyn Target, scale: Scale) -> Scaled<'a> {
        Scaled { target, scale, anchored: 0 }
    }
}

impl Target for Scaled<'_> {
    fn glass(&mut self, r: Rect, radius: i32, smoothing: shape::Smoothing) -> bool {
        self.target.glass(r, radius, smoothing)
    }

    fn anchored(&mut self) -> Option<&mut u8> {
        Some(&mut self.anchored)
    }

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
        if origin == (0, 0) {
            self.anchored |= PATTERNED;
        }
        self.target.pattern(r, pattern, origin, fg, bg);
    }

    fn invert(&mut self, r: Rect) {
        self.target.invert(r);
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask(x, y, mask, color);
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask_back(x, y, mask, color);
    }

    fn mirrored(&self) -> bool {
        self.target.mirrored()
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.anchored |= BLENDED;
        self.target.image(x, y, image);
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.anchored |= BLENDED;
        self.target.gradient(r, from, to, axis);
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.target.veil(r, color, alpha);
    }

    fn shape(&mut self, shape: &shape::Shape) -> bool {
        if matches!(shape, shape::Shape::Fill(_, _, brush, _) if !matches!(brush, shape::Brush::Solid(_))) {
            self.anchored |= BLENDED;
        }
        self.target.shape(shape)
    }

    fn polygon(&mut self, points: &[(i32, i32)], color: Rgb, smoothing: shape::Smoothing) -> bool {
        self.target.polygon(points, color, smoothing)
    }

    fn begin_group(&mut self, r: Rect) -> bool {
        self.target.begin_group(r)
    }

    fn end_group(&mut self, alpha: u8) {
        self.target.end_group(alpha);
    }
}

/// A target where everything is drawn in one colour, whatever was asked for: for a part that a theme draws in a colour of its own, as the
/// mark of what is chosen, and that is to have another. An image stays as it is.
pub struct Tinted<'a> {
    /// Where the drawing goes.
    pub target: &'a mut dyn Target,
    /// The colour.
    pub color: Rgb,
}

impl Target for Tinted<'_> {
    fn anchored(&mut self) -> Option<&mut u8> {
        self.target.anchored()
    }

    fn bounds(&self) -> Rect {
        self.target.bounds()
    }

    fn scale(&self) -> Scale {
        self.target.scale()
    }

    fn clip(&self) -> Rect {
        self.target.clip()
    }

    fn set_clip(&mut self, clip: Rect) {
        self.target.set_clip(clip);
    }

    fn fill(&mut self, r: Rect, _: Rgb) {
        self.target.fill(r, self.color);
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), _: Rgb, bg: Option<Rgb>) {
        self.target.pattern(r, pattern, origin, self.color, bg.map(|_| self.color));
    }

    fn invert(&mut self, r: Rect) {
        self.target.invert(r);
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, _: Rgb) {
        self.target.mask(x, y, mask, self.color);
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, _: Rgb) {
        self.target.mask_back(x, y, mask, self.color);
    }

    fn mirrored(&self) -> bool {
        self.target.mirrored()
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.target.image(x, y, image);
    }

    fn gradient(&mut self, r: Rect, _: Rgb, _: Rgb, axis: Axis) {
        self.target.gradient(r, self.color, self.color, axis);
    }

    fn veil(&mut self, r: Rect, _: Rgb, alpha: u8) {
        self.target.veil(r, self.color, alpha);
    }

    fn begin_group(&mut self, r: Rect) -> bool {
        self.target.begin_group(r)
    }

    fn end_group(&mut self, alpha: u8) {
        self.target.end_group(alpha);
    }
}

/// A target moved: the point `(x, y)` of what is drawn goes to its `(0, 0)`.
/// A popup is painted in the coordinates of the window it opened from, on a
/// surface that is only as large as the popup. Its bounds start at `(x, y)`.
pub struct Offset<'a> {
    /// Where the drawing goes.
    pub target: &'a mut dyn Target,
    /// Horizontal position, in what is drawn, of the left edge of the target.
    pub x: i32,
    /// Vertical position, in what is drawn, of the top edge of the target.
    pub y: i32,
}

impl Offset<'_> {
    fn inside(&self, r: Rect) -> Rect {
        [r[0] - self.x, r[1] - self.y, r[2] - self.x, r[3] - self.y]
    }

    fn outside(&self, r: Rect) -> Rect {
        [r[0] + self.x, r[1] + self.y, r[2] + self.x, r[3] + self.y]
    }
}

impl Target for Offset<'_> {
    fn glass(&mut self, r: Rect, radius: i32, smoothing: shape::Smoothing) -> bool {
        self.target.glass(self.inside(r), radius, smoothing)
    }

    fn anchored(&mut self) -> Option<&mut u8> {
        self.target.anchored()
    }

    fn bounds(&self) -> Rect {
        self.outside(self.target.bounds())
    }

    fn scale(&self) -> Scale {
        self.target.scale()
    }

    fn clip(&self) -> Rect {
        self.outside(self.target.clip())
    }

    fn set_clip(&mut self, clip: Rect) {
        self.target.set_clip(self.inside(clip));
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        self.target.fill(self.inside(r), color);
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.target.pattern(self.inside(r), pattern, (origin.0 - self.x, origin.1 - self.y), fg, bg);
    }

    fn invert(&mut self, r: Rect) {
        self.target.invert(self.inside(r));
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask(x - self.x, y - self.y, mask, color);
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask_back(x - self.x, y - self.y, mask, color);
    }

    fn mirrored(&self) -> bool {
        self.target.mirrored()
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.target.image(x - self.x, y - self.y, image);
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.target.gradient(self.inside(r), from, to, axis);
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.target.veil(self.inside(r), color, alpha);
    }

    fn shape(&mut self, shape: &shape::Shape) -> bool {
        self.target.shape(&shape.moved(-self.x, -self.y))
    }

    fn polygon(&mut self, points: &[(i32, i32)], color: Rgb, smoothing: shape::Smoothing) -> bool {
        let mut moved = [(0, 0); shape::SIDES];
        for (to, from) in moved.iter_mut().zip(points) {
            *to = (from.0 - self.x * 16, from.1 - self.y * 16);
        }
        self.target.polygon(&moved[..points.len().min(shape::SIDES)], color, smoothing)
    }

    fn begin_group(&mut self, r: Rect) -> bool {
        self.target.begin_group(self.inside(r))
    }

    fn end_group(&mut self, alpha: u8) {
        self.target.end_group(alpha);
    }
}

mod mirror;
mod scale;
pub mod shape;
pub use mirror::{Mirror, upright};
pub use scale::{Scale, fit, mid};

/// The body of [`Target::mask_back`], only once for all the targets: gives `put` each row turned over, with its place.
#[inline(never)]
fn rows_back(x: i32, y: i32, mask: &Mask<'_>, clip: Rect, put: &mut dyn FnMut(i32, i32, &Mask<'_>)) {
    const RUN: i32 = 128;
    let r = shape::intersect([x, y, x + mask.width, y + mask.height], clip);
    for row in r[1]..r[3] {
        let line = &mask.bits[(row - y) as usize * mask.stride..];
        for from in (r[0]..r[2]).step_by(RUN as usize) {
            let mut cover = [0; RUN as usize];
            let width = (r[2] - from).min(RUN);
            let cover = &mut cover[..width as usize];
            // the pixel of the mask that goes to `from`
            let last = (x + mask.width - 1 - from) as usize;
            for (to, at) in cover.iter_mut().zip((0..=last).rev()) {
                *to = match mask.depth {
                    MaskDepth::A8 => line[at],
                    MaskDepth::A1 => (line[at / 8] >> (7 - at % 8) & 1) * 255,
                };
            }
            put(from, row, &Mask { width, height: 1, stride: width as usize, depth: MaskDepth::A8, bits: cover });
        }
    }
}
