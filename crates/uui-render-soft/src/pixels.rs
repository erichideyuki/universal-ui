// SPDX-License-Identifier: MPL-2.0

//! A buffer that is a [`Target`].

use alloc::vec::Vec;

use uui_scene::shape::{Brush, Shape, intersect, is_empty, mix};
use uui_scene::{Axis, Image, Mask, MaskDepth, Pattern8, Rect, Rgb, Target};

use crate::pixel::{Pixel, fill, part};

/// A buffer of pixels with a clip rectangle: a whole window ([`Pixels::new`])
/// or a part of one ([`Pixels::part`]). Rows go top first.
pub struct Pixels<'a, P: Pixel = u32> {
    data: &'a mut [P],
    /// What the buffer has of the window.
    area: Rect,
    bounds: Rect,
    clip: Rect,
    /// What is filled is a row of a gradient.
    shading: bool,
    /// The groups open, each with where it is and where in `kept` is what was
    /// there before it.
    groups: [(Rect, usize); GROUPS],
    open: usize,
    /// There was one.
    grouped: bool,
    kept: Vec<P>,
}

/// Most groups one inside the other.
pub(crate) const GROUPS: usize = 4;

impl<'a, P: Pixel> Pixels<'a, P> {
    /// Wraps a buffer of `width * height` pixels.
    ///
    /// # Panics
    /// When a dimension is negative or the buffer has another length.
    pub fn new(data: &'a mut [P], width: i32, height: i32) -> Pixels<'a, P> {
        assert!(width >= 0 && height >= 0, "negative size");
        Pixels::part(data, [0, 0, width, height], (width, height))
    }

    /// Wraps a buffer with the pixels `area` of a window of `size`. The
    /// drawing goes on in the coordinates of the window.
    ///
    /// # Panics
    /// When the area is not inside the window or the buffer has another length.
    pub fn part(data: &'a mut [P], area: Rect, size: (i32, i32)) -> Pixels<'a, P> {
        let bounds = [0, 0, size.0, size.1];
        assert!(intersect(area, bounds) == area && area[0] <= area[2] && area[1] <= area[3], "{area:?} in a window of {size:?}");
        assert_eq!(data.len(), (area[2] - area[0]) as usize * (area[3] - area[1]) as usize, "buffer length");
        Pixels { data, area, bounds, clip: area, shading: false, groups: [([0; 4], 0); GROUPS], open: 0, grouped: false, kept: Vec::new() }
    }

    /// The same with memory for the groups, which [`Pixels::done`] gives back.
    pub(crate) fn with(self, kept: Vec<P>) -> Pixels<'a, P> {
        Pixels { kept, ..self }
    }

    pub(crate) fn grouped(&self) -> bool {
        self.grouped
    }

    pub(crate) fn done(self) -> Vec<P> {
        self.kept
    }

    /// The pixels painted so far.
    pub fn data(&self) -> &[P] {
        self.data
    }

    /// Calls `f` with each row of `r` inside the clip, and where it starts.
    #[inline(always)]
    fn rows(&mut self, r: Rect, mut f: impl FnMut(i32, i32, &mut [P])) {
        let c = intersect(r, self.clip);
        if is_empty(c) {
            return;
        }
        let stride = (self.area[2] - self.area[0]) as usize;
        let (from, to) = ((c[0] - self.area[0]) as usize, (c[2] - self.area[0]) as usize);
        let (first, count) = ((c[1] - self.area[1]) as usize, (c[3] - c[1]) as usize);
        for (y, row) in (c[1]..).zip(self.data[first * stride..(first + count) * stride].chunks_exact_mut(stride)) {
            f(c[0], y, &mut row[from..to]);
        }
    }
}

impl<P: Pixel> Pixels<'_, P> {
    /// A mask of a bit for each pixel, as the texts of an old system: most of it is empty, and goes eight at a time. Each of
    /// the others is looked at: the instruction that finds the next bit is slow on a Pentium.
    fn bits(&mut self, (x, y): (i32, i32), mask: &Mask<'_>, ink: P) {
        let c = intersect([x, y, x + mask.width, y + mask.height], self.clip);
        if is_empty(c) {
            return;
        }
        let stride = (self.area[2] - self.area[0]) as usize;
        let (skip, wide) = ((c[0] - x) as usize, (c[2] - c[0]) as usize);
        let mut at = (c[1] - self.area[1]) as usize * stride + (c[0] - self.area[0]) as usize;
        for y in (c[1] - y) as usize..(c[3] - y) as usize {
            let line = &mask.bits[y * mask.stride + skip / 8..];
            let row = &mut self.data[at..at + wide];
            // the first byte may be cut
            let (cut, row) = row.split_at_mut(((8 - skip % 8) % 8).min(wide));
            let line = if cut.is_empty() {
                line
            } else {
                cut.iter_mut().enumerate().filter(|(i, _)| line[0] & 0x80 >> (skip % 8 + i) != 0).for_each(|(_, p)| *p = ink);
                &line[1..]
            };
            let (parts, rest) = row.as_chunks_mut::<8>();
            for (part, bits) in parts.iter_mut().zip(line) {
                if *bits != 0 {
                    let [a, b, c, d, e, f, g, h] = part;
                    for (p, bit) in [(a, 0x80), (b, 0x40), (c, 0x20), (d, 0x10), (e, 8), (f, 4), (g, 2), (h, 1)] {
                        if bits & bit != 0 {
                            *p = ink;
                        }
                    }
                }
            }
            if let Some(bits) = line.get(parts.len()) {
                rest.iter_mut().enumerate().filter(|(i, _)| bits & 0x80 >> i != 0).for_each(|(_, p)| *p = ink);
            }
            at += stride;
        }
    }
}

/// The colour of step `i` of `len` of a gradient.
fn step(from: Rgb, to: Rgb, i: i32, len: i32) -> Rgb {
    if len <= 1 { from } else { mix(from, to, (i * 255 / (len - 1)) as u8) }
}

impl<P: Pixel> Target for Pixels<'_, P> {
    fn bounds(&self) -> Rect {
        self.bounds
    }

    fn clip(&self) -> Rect {
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        let c = intersect(clip, self.area);
        self.clip = if is_empty(c) { [0, 0, 0, 0] } else { c };
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        if self.shading {
            return self.rows(r, |x, y, row| P::shade(row, x, y, color));
        }
        let color = P::new(color);
        self.rows(r, |_, _, row| fill(row, color));
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        let (fg, bg) = (P::new(fg), bg.map(P::new));
        self.rows(r, |x, y, row| {
            let bits = pattern[((y - origin.1) & 7) as usize].rotate_left(((x - origin.0) & 7) as u32);
            if let Some(bg) = bg {
                // the same eight again and again
                let eight: [P; 8] = core::array::from_fn(|i| if bits >> (7 - i) & 1 == 1 { fg } else { bg });
                let (parts, rest) = row.as_chunks_mut::<8>();
                parts.iter_mut().for_each(|part| *part = eight);
                return rest.iter_mut().zip(eight).for_each(|(p, e)| *p = e);
            }
            for (i, p) in row.iter_mut().enumerate() {
                if bits >> (7 - (i & 7)) & 1 == 1 {
                    *p = fg;
                }
            }
        });
    }

    fn invert(&mut self, r: Rect) {
        self.rows(r, |_, _, row| row.iter_mut().for_each(|p| *p = p.invert()));
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        if mask.depth == MaskDepth::A1 {
            return self.bits((x, y), mask, P::new(color));
        }
        self.rows([x, y, x + mask.width, y + mask.height], |px, py, row| {
            let at = (py - y) as usize * mask.stride + (px - x) as usize;
            P::cover(row, &mask.bits[at..at + row.len()], color);
        });
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.rows([x, y, x + image.width, y + image.height], |px, py, row| {
            let from = part(image, py - y, px - x, row.len());
            P::image(row, from, image.alpha, px, py);
        });
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        match axis {
            Axis::Vertical => self.rows(r, |x, y, row| P::shade(row, x, y, step(from, to, y - r[1], r[3] - r[1]))),
            Axis::Horizontal => self.rows(r, |x, y, row| {
                for (x, p) in (x..).zip(row) {
                    P::shade(core::slice::from_mut(p), x, y, step(from, to, x - r[0], r[2] - r[0]));
                }
            }),
        }
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.rows(r, |_, _, row| P::veil(row, color, alpha));
    }

    fn begin_group(&mut self, r: Rect) -> bool {
        if self.open == GROUPS {
            return false;
        }
        let r = intersect(r, self.clip);
        let r = if is_empty(r) { [0; 4] } else { r };
        let mut kept = core::mem::take(&mut self.kept);
        self.groups[self.open] = (r, kept.len());
        (self.open, self.grouped) = (self.open + 1, true);
        self.rows(r, |_, _, row| kept.extend_from_slice(row));
        self.kept = kept;
        true
    }

    fn end_group(&mut self, alpha: u8) {
        let Some(open) = self.open.checked_sub(1) else { return };
        self.open = open;
        let (r, from) = self.groups[open];
        let mut kept = core::mem::take(&mut self.kept);
        let clip = core::mem::replace(&mut self.clip, r);
        let mut old = kept[from..].chunks_exact(((r[2] - r[0]) as usize).max(1));
        self.rows(r, |_, _, row| {
            if let Some(old) = old.next().filter(|_| alpha < 255) {
                P::unveil(row, old, alpha);
            }
        });
        self.clip = clip;
        kept.truncate(from);
        self.kept = kept;
    }

    fn shape(&mut self, shape: &Shape) -> bool {
        if P::TILE == 1 || self.shading || !matches!(shape, Shape::Fill(_, _, brush, _) if !matches!(brush, Brush::Solid(_))) {
            return false;
        }
        self.shading = true;
        shape.draw(self);
        self.shading = false;
        true
    }
}
