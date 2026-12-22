// SPDX-License-Identifier: MPL-2.0

//! Software renderer of `universal-ui`: [`Pixels`], a 32-bit buffer that
//! implements [`Target`]. This is the whole-buffer mode of
//! `docs/tecnica-de-desenho.md` §3.1; bands and other depths come later.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use uui_scene::shape::{intersect, is_empty, mix};
use uui_scene::{Axis, Image, ImageAlpha, Mask, MaskDepth, Pattern8, Rect, Rgb, Target};

/// A pixel buffer (`0x00RRGGBB`, rows top first) with a clip rectangle.
pub struct Pixels<'a> {
    data: &'a mut [u32],
    width: i32,
    height: i32,
    clip: Rect,
}

impl<'a> Pixels<'a> {
    /// Wraps a buffer of `width * height` pixels.
    ///
    /// # Panics
    /// When a dimension is negative or the buffer has another length.
    pub fn new(data: &'a mut [u32], width: i32, height: i32) -> Pixels<'a> {
        assert!(width >= 0 && height >= 0, "negative size");
        assert_eq!(data.len(), width as usize * height as usize, "buffer length");
        Pixels { data, width, height, clip: [0, 0, width, height] }
    }

    /// The pixels painted so far.
    pub fn data(&self) -> &[u32] {
        self.data
    }

    /// Calls `f` for each pixel of `r` inside the clip.
    fn each(&mut self, r: Rect, mut f: impl FnMut(i32, i32, &mut u32)) {
        let c = intersect(r, self.clip);
        if is_empty(c) {
            return;
        }
        for y in c[1]..c[3] {
            let row = y as usize * self.width as usize;
            for x in c[0]..c[2] {
                f(x, y, &mut self.data[row + x as usize]);
            }
        }
    }
}

impl Target for Pixels<'_> {
    fn bounds(&self) -> Rect {
        [0, 0, self.width, self.height]
    }

    fn clip(&self) -> Rect {
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        let c = intersect(clip, self.bounds());
        self.clip = if is_empty(c) { [0, 0, 0, 0] } else { c };
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        let c = intersect(r, self.clip);
        if is_empty(c) {
            return;
        }
        for y in c[1]..c[3] {
            let row = y as usize * self.width as usize;
            self.data[row + c[0] as usize..row + c[2] as usize].fill(color);
        }
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.each(r, |x, y, p| {
            let row = pattern[(y - origin.1).rem_euclid(8) as usize];
            if row >> (7 - (x - origin.0).rem_euclid(8)) & 1 == 1 {
                *p = fg;
            } else if let Some(bg) = bg {
                *p = bg;
            }
        });
    }

    fn invert(&mut self, r: Rect) {
        self.each(r, |_, _, p| *p ^= 0x00FF_FFFF);
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.each([x, y, x + mask.width, y + mask.height], |px, py, p| {
            let (mx, row) = ((px - x) as usize, (py - y) as usize * mask.stride);
            let a = match mask.depth {
                MaskDepth::A8 => mask.bits[row + mx],
                MaskDepth::A1 => (mask.bits[row + mx / 8] >> (7 - mx % 8) & 1) * 255,
            };
            match a {
                0 => {}
                255 => *p = color,
                a => *p = mix(*p, color, a),
            }
        });
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.each([x, y, x + image.width, y + image.height], |px, py, p| {
            let s = image.pixels[(py - y) as usize * image.stride + (px - x) as usize];
            let keep = 255 - (s >> 24);
            if image.alpha == ImageAlpha::Opaque || keep == 0 {
                *p = s & 0x00FF_FFFF;
            } else {
                let over = |shift: u32| ((s >> shift & 0xFF) + ((*p >> shift & 0xFF) * keep + 127) / 255).min(255) << shift;
                *p = over(16) | over(8) | over(0);
            }
        });
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        let (start, len) = match axis {
            Axis::Horizontal => (r[0], r[2] - r[0]),
            Axis::Vertical => (r[1], r[3] - r[1]),
        };
        for i in 0..len {
            let c = if len <= 1 { from } else { mix(from, to, (i * 255 / (len - 1)) as u8) };
            let at = start + i;
            self.fill(match axis {
                Axis::Horizontal => [at, r[1], at + 1, r[3]],
                Axis::Vertical => [r[0], at, r[2], at + 1],
            }, c);
        }
    }
}
