// SPDX-License-Identifier: MPL-2.0

//! Drawing from right to left (`docs/rtl.md` §2).

use crate::shape::{SIDES, Shape, Smoothing, mirrored, polygon16};
use crate::{Axis, Image, Mask, PATTERNED, Pattern8, Rect, Rgb, Scale, Target};

/// A target turned over, left for right. What is drawn for a window that reads from left
/// to right comes out as one that reads from right to left.
///
/// Images keep their pixels: only their place changes. Text and other things that
/// have a side of their own are drawn in [`upright`].
pub struct Mirror<'a> {
    /// Where the drawing goes.
    pub target: &'a mut dyn Target,
    /// Its two edges added: the width, when it starts at 0. A place `x` goes to `sum - x`.
    pub sum: i32,
}

/// Paints with `paint` what must not be turned over: it goes to the mirrored place of `r`, as
/// it is drawn. In a target that is not mirrored, this only calls `paint`.
pub fn upright(t: &mut dyn Target, r: Rect, paint: impl FnOnce(&mut dyn Target)) {
    if t.mirrored() {
        // turned over twice, it is only moved
        paint(&mut Mirror { target: t, sum: r[0] + r[2] });
    } else {
        paint(t);
    }
}

impl Target for Mirror<'_> {
    fn anchored(&mut self) -> Option<&mut u8> {
        self.target.anchored()
    }

    fn bounds(&self) -> Rect {
        mirrored(self.target.bounds(), self.sum)
    }

    fn scale(&self) -> Scale {
        self.target.scale()
    }

    fn mirrored(&self) -> bool {
        !self.target.mirrored()
    }

    fn clip(&self) -> Rect {
        mirrored(self.target.clip(), self.sum)
    }

    fn set_clip(&mut self, clip: Rect) {
        self.target.set_clip(mirrored(clip, self.sum));
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        self.target.fill(mirrored(r, self.sum), color);
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        // the corner of the window is somewhere else for the target, which would not know it
        if let Some(anchored) = self.target.anchored().filter(|_| origin == (0, 0)) {
            *anchored |= PATTERNED;
        }
        self.target.pattern(mirrored(r, self.sum), &pattern.map(u8::reverse_bits), (self.sum - origin.0, origin.1), fg, bg);
    }

    fn invert(&mut self, r: Rect) {
        self.target.invert(mirrored(r, self.sum));
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask_back(self.sum - x - mask.width, y, mask, color);
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask(self.sum - x - mask.width, y, mask, color);
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.target.image(self.sum - x - image.width, y, image);
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        // one column has the first colour, on both sides
        let (from, to) = if axis == Axis::Horizontal && r[2] - r[0] > 1 { (to, from) } else { (from, to) };
        self.target.gradient(mirrored(r, self.sum), from, to, axis);
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.target.veil(mirrored(r, self.sum), color, alpha);
    }

    // turned over whole, and not row by row: a target that does not keep shapes gets fills and masks
    // that go straight to it
    fn shape(&mut self, shape: &Shape) -> bool {
        shape.mirrored(self.sum).draw(self.target);
        true
    }

    fn polygon(&mut self, points: &[(i32, i32)], color: Rgb, smoothing: Smoothing) -> bool {
        let mut turned = [(0, 0); SIDES];
        for (to, from) in turned.iter_mut().zip(points) {
            *to = (self.sum * 16 - from.0, from.1);
        }
        polygon16(self.target, &turned[..points.len().min(SIDES)], color, smoothing);
        true
    }

    fn begin_group(&mut self, r: Rect) -> bool {
        self.target.begin_group(mirrored(r, self.sum))
    }

    fn end_group(&mut self, alpha: u8) {
        self.target.end_group(alpha);
    }
}
