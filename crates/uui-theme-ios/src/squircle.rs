// SPDX-License-Identifier: MPL-2.0

//! Rounded rectangles with continuous corners.
//!
//! The corner is the curve `x³ + y³ = e³`, with `e` 1.42 times the radius: it
//! goes through the same point of the diagonal as the arc of that radius, but
//! starts to bend sooner, without the jump of curvature of an arc. A corner
//! that has no room for it (a capsule, a circle) is an arc.
//!
//! The curve is ours. Integers only: each pixel near it is sampled 16 times,
//! as in `uui_scene::shape`.

use uui_scene::shape::{Brush, Corners, Smoothing, blend_round, fill_round, inset, intersect, is_empty, stroke_round};
use uui_scene::{Mask, MaskDepth, Rect, Rgb, Scale, Target};

/// Longest corner, in pixels: its cube in sixteenths fits 32 bits.
const LONGEST: i32 = 80;

/// How far along the sides a corner of this radius goes; `None` when it has to
/// be an arc.
fn extent(r: Rect, radius: i32) -> Option<i32> {
    let half = (r[2] - r[0]).min(r[3] - r[1]) / 2;
    if radius <= 0 || radius >= half {
        return None;
    }
    let e = (radius * 142 + 50) / 100;
    (e <= half && e <= LONGEST).then_some(e)
}

/// A rectangle with the corners that are round.
#[derive(Clone, Copy)]
struct Shape {
    r: Rect,
    e: i32,
    /// Top left, top right, bottom right, bottom left.
    on: [bool; 4],
}

impl Shape {
    fn new(r: Rect, corners: Corners) -> Option<Shape> {
        let c = [corners.tl, corners.tr, corners.br, corners.bl];
        Some(Shape { r, e: extent(r, c.into_iter().max()?)?, on: c.map(|v| v > 0) })
    }

    /// The length of the corners of row `y`, at the left and at the right.
    fn ends(&self, y: i32) -> (i32, i32) {
        let [tl, tr, br, bl] = self.on;
        let (left, right) = if y < self.r[1] + self.e {
            (tl, tr)
        } else if y >= self.r[3] - self.e {
            (bl, br)
        } else {
            (false, false)
        };
        (if left { self.e } else { 0 }, if right { self.e } else { 0 })
    }

    /// Coverage of a pixel, 0 to 255.
    fn cover(&self, x: i32, y: i32, s: Smoothing) -> u8 {
        let r = self.r;
        if x < r[0] || y < r[1] || x >= r[2] || y >= r[3] {
            return 0;
        }
        let (left, right) = self.ends(y);
        // pixels from the middle of the corner outwards
        let i = if x < r[0] + left {
            r[0] + left - 1 - x
        } else if x >= r[2] - right {
            x - (r[2] - right)
        } else {
            return 255;
        };
        let j = if y < r[1] + self.e { r[1] + self.e - 1 - y } else { y - (r[3] - self.e) };
        let cube = |v: i32| (v * v * v) as u32;
        let limit = cube(self.e * 16);
        let inside = |a: i32, b: i32| cube(i * 16 + a) + cube(j * 16 + b) <= limit;
        if inside(14, 14) {
            return 255;
        }
        if !inside(2, 2) {
            return 0;
        }
        let at = [2, 6, 10, 14];
        let n: u32 = at.iter().map(|b| at.iter().filter(|a| inside(**a, *b)).count() as u32).sum();
        match s {
            Smoothing::Smooth => (n * 255 / 16) as u8,
            Smoothing::Hard => if n >= 8 { 255 } else { 0 },
        }
    }
}

/// Paints `cover` of the pixels `from..to` of row `y`, which are at most two
/// corners long.
fn run(t: &mut dyn Target, from: i32, to: i32, y: i32, (color, alpha): (Rgb, u8), cover: impl Fn(i32) -> u8) {
    let clip = t.clip();
    let (from, to) = (from.max(clip[0]), to.min(clip[2]));
    if from >= to {
        return;
    }
    let mut bits = [0; LONGEST as usize + 16];
    let n = ((to - from) as usize).min(bits.len());
    for (i, b) in bits[..n].iter_mut().enumerate() {
        *b = ((u32::from(cover(from + i as i32)) * u32::from(alpha) + 127) / 255) as u8;
    }
    t.mask(from, y, &Mask { width: n as i32, height: 1, stride: n, depth: MaskDepth::A8, bits: &bits[..n] }, color);
}

/// Fills a rectangle with an opacity.
pub(crate) fn wash(t: &mut dyn Target, r: Rect, color: Rgb, alpha: u8) {
    if alpha == 255 { t.fill(r, color) } else { t.veil(r, color, alpha) }
}

/// Fills a rounded rectangle; the brush goes over its whole height.
pub(crate) fn fill(t: &mut dyn Target, r: Rect, corners: Corners, brush: Brush, alpha: u8, s: Smoothing) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) || alpha == 0 {
        return;
    }
    let Some(shape) = Shape::new(r, corners) else {
        return match brush {
            Brush::Solid(color) if alpha != 255 => blend_round(t, r, corners, color, alpha, s),
            _ => fill_round(t, r, corners, brush, s),
        };
    };
    let height = r[3] - r[1];
    let mut y = clip[1];
    while y < clip[3] {
        let color = brush.row(y - r[1], height);
        let (left, right) = shape.ends(y);
        let mut end = y + 1;
        while (left, right) == (0, 0) && end < clip[3] && shape.ends(end) == (0, 0) && brush.row(end - r[1], height) == color {
            end += 1;
        }
        wash(t, [r[0] + left, y, r[2] - right, end], color, alpha);
        run(t, r[0], r[0] + left, y, (color, alpha), |x| shape.cover(x, y, s));
        run(t, r[2] - right, r[2], y, (color, alpha), |x| shape.cover(x, y, s));
        y = end;
    }
}

/// Draws a line `width` pixels thick inside the border of a rounded rectangle.
pub(crate) fn stroke(t: &mut dyn Target, r: Rect, corners: Corners, width: i32, (color, alpha): (Rgb, u8), s: Smoothing) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) || width <= 0 || alpha == 0 {
        return;
    }
    let hole = inset(r, width);
    let Some(outer) = Shape::new(r, corners).filter(|_| !is_empty(hole)) else {
        return if alpha == 255 {
            stroke_round(t, r, corners, width, color, s);
        } else {
            stroke_round(&mut Veil { target: t, alpha }, r, corners, width, color, s);
        };
    };
    let round = corners.inner(width);
    let inner = Shape::new(hole, round).unwrap_or(Shape { r: hole, e: 0, on: [false; 4] });
    // the corners in the middle of which nothing is painted
    let d = outer.e.max(width + inner.e);
    let n = |on: bool| if on { d } else { width };
    let [tl, tr, br, bl] = outer.on.map(n);
    wash(t, [r[0] + tl, r[1], r[2] - tr, r[1] + width], color, alpha);
    wash(t, [r[0] + bl, r[3] - width, r[2] - br, r[3]], color, alpha);
    wash(t, [r[0], r[1] + tl, r[0] + width, r[3] - bl], color, alpha);
    wash(t, [r[2] - width, r[1] + tr, r[2], r[3] - br], color, alpha);
    let ring = |x, y| outer.cover(x, y, s).saturating_sub(inner.cover(x, y, s));
    for (x0, x1, y0, y1) in [
        (r[0], r[0] + tl, r[1], r[1] + tl),
        (r[2] - tr, r[2], r[1], r[1] + tr),
        (r[2] - br, r[2], r[3] - br, r[3]),
        (r[0], r[0] + bl, r[3] - bl, r[3]),
    ] {
        for y in y0.max(clip[1])..y1.min(clip[3]) {
            run(t, x0, x1, y, (color, alpha), |x| ring(x, y));
        }
    }
}

/// Makes everything drawn through it translucent. Only for shapes that paint
/// each pixel once.
pub(crate) struct Veil<'a> {
    /// Where the drawing goes.
    pub target: &'a mut dyn Target,
    /// Its opacity.
    pub alpha: u8,
}

impl Target for Veil<'_> {
    fn bounds(&self) -> Rect {
        self.target.bounds()
    }

    fn scale(&self) -> Scale {
        self.target.scale()
    }

    // `mask_back` stays as it is: it comes back to `mask`, which has the opacity
    fn mirrored(&self) -> bool {
        self.target.mirrored()
    }

    fn clip(&self) -> Rect {
        self.target.clip()
    }

    fn set_clip(&mut self, clip: Rect) {
        self.target.set_clip(clip);
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        wash(self.target, r, color, self.alpha);
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        for row in 0..mask.height {
            let line = &mask.bits[row as usize * mask.stride..];
            let mut from = 0;
            while from < mask.width {
                let mut bits = [0; 128];
                let n = (mask.width - from).min(128);
                for (i, b) in bits[..n as usize].iter_mut().enumerate() {
                    let at = from as usize + i;
                    let v = match mask.depth {
                        MaskDepth::A8 => line[at],
                        MaskDepth::A1 => if line[at / 8] & 0x80 >> (at % 8) != 0 { 255 } else { 0 },
                    };
                    *b = ((u32::from(v) * u32::from(self.alpha) + 127) / 255) as u8;
                }
                let part = Mask { width: n, height: 1, stride: n as usize, depth: MaskDepth::A8, bits: &bits[..n as usize] };
                self.target.mask(x + from, y + row, &part, color);
                from += n;
            }
        }
    }

    // the shapes of `uui_scene` use only the two above
    fn pattern(&mut self, r: Rect, pattern: &uui_scene::Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.target.pattern(r, pattern, origin, fg, bg);
    }

    fn invert(&mut self, r: Rect) {
        self.target.invert(r);
    }

    fn image(&mut self, x: i32, y: i32, image: &uui_scene::Image<'_>) {
        self.target.image(x, y, image);
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: uui_scene::Axis) {
        self.target.gradient(r, from, to, axis);
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::{vec, vec::Vec};
    use uui_render_soft::Pixels;
    use uui_scene::{Mirror, Offset, upright};

    const W: i32 = 60;

    fn paint(f: impl FnOnce(&mut dyn Target)) -> Vec<u32> {
        let mut data = vec![0xFF_FFFF; (W * 30) as usize];
        f(&mut Pixels::new(&mut data, W, 30));
        data
    }

    /// In a mirrored window a veil has the same opacity, on fills and on rows of coverage, and what is upright in it is only moved.
    #[test]
    fn a_veil_in_a_mirrored_window_keeps_its_opacity() {
        let place = [5, 3, 31, 27];
        let shapes = |t: &mut dyn Target| {
            fill_round(t, [6, 4, 30, 14], Corners { tl: 5, tr: 0, br: 2, bl: 4 }, Brush::Solid(0xFF), Smoothing::Smooth);
            stroke_round(t, [6, 15, 30, 26], Corners::left(5), 2, 0xAA_0000, Smoothing::Smooth);
        };
        let veiled = |t: &mut dyn Target, up: bool| {
            let t = &mut Veil { target: t, alpha: 90 };
            if up { upright(t, place, shapes) } else { shapes(t) }
        };
        let plain = paint(|t| veiled(t, false));
        let turned: Vec<u32> = plain.chunks(W as usize).flat_map(|r| r.iter().rev().copied()).collect();
        assert_eq!(paint(|t| veiled(&mut Mirror { target: t, sum: W }, false)), turned);
        let moved = paint(|t| veiled(&mut Offset { target: t, x: place[0] + place[2] - W, y: 0 }, false));
        assert_eq!(paint(|t| veiled(&mut Mirror { target: t, sum: W }, true)), moved);
        assert_ne!(turned, moved);
    }
}
