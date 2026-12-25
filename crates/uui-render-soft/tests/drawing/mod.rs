// SPDX-License-Identifier: MPL-2.0

//! A drawing by the dice, with every operation of a target.

use uui_scene::shape::{self, Brush, Corners, Smoothing, intersect};
use uui_scene::{Axis, Image, ImageAlpha, Mask, MaskDepth, Rect, Target};

pub const SIZE: (i32, i32) = (150, 110);

pub struct Random(pub u32);

impl Random {
    pub fn from(&mut self, low: i32, high: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        low + (self.0 % (high - low) as u32) as i32
    }

    pub fn rect(&mut self) -> Rect {
        let (x, y) = (self.from(-20, 130), self.from(-20, 100));
        // some take all of the window
        if self.from(0, 12) == 0 { [-1, -1, 200, 200] } else { [x, y, x + self.from(0, 90), y + self.from(0, 90)] }
    }
}

/// The same drawing for the same seed: every operation, with clips.
pub fn draw(t: &mut dyn Target, seed: u32) {
    let mut random = Random(seed);
    let bits: Vec<u8> = (0..40 * 20).map(|_| [0, 0, 255, 255, random.from(0, 256)][random.0 as usize % 5] as u8).collect();
    let image: Vec<u32> = (0..30 * 20).map(|_| random.0.wrapping_add(random.from(0, 1 << 30) as u32)).map(|p| p & 0xFF00_0000 | ((p & 0xFF_FFFF) * (p >> 24) / 255) & 0x3F_3F3F).collect();
    let whole = t.clip();
    let mut groups = 0;
    for _ in 0..60 {
        // groups open and close among the rest, some inside others
        match random.from(0, 12) {
            0 => groups += i32::from(t.begin_group(random.rect())),
            1 if groups > 0 => {
                t.end_group([0, 255, random.from(0, 256) as u8][random.from(0, 3) as usize]);
                groups -= 1;
            }
            _ => {}
        }
        if random.from(0, 4) == 0 {
            let r = random.rect();
            t.set_clip(intersect(whole, r));
        } else {
            t.set_clip(whole);
        }
        let (r, a, b) = (random.rect(), random.from(0, 1 << 24) as u32, random.from(0, 1 << 24) as u32);
        let (x, y) = (r[0], r[1]);
        match random.from(0, 11) {
            0 | 1 => t.fill(r, a),
            2 => t.pattern(r, &[0xAA, 0x55, 0xF0, 0x0F, 1, 2, 3, 4], (x, 3), a, (b & 1 == 0).then_some(b)),
            3 => t.invert(r),
            // the same glyph many times, and parts of it
            4 => t.mask(x, y, &Mask { width: 33, height: 20, stride: 40, depth: MaskDepth::A8, bits: &bits }, a),
            5 => t.mask(x, y, &Mask { width: 33, height: 20, stride: 5, depth: MaskDepth::A1, bits: &bits[..100] }, a),
            6 => t.image(x, y, &Image { width: 28, height: 20, stride: 30, alpha: if b & 1 == 0 { ImageAlpha::Opaque } else { ImageAlpha::Premultiplied }, pixels: &image }),
            7 => t.gradient(r, a, b, if b & 1 == 0 { Axis::Vertical } else { Axis::Horizontal }),
            8 => t.veil(r, a, b as u8),
            9 => shape::fill_round(t, r, Corners::all(9), Brush::Vertical(a, b), Smoothing::Smooth),
            _ => {
                shape::shadow(t, r, 6, 9, 2, 80);
                shape::blend_round(t, r, Corners::top(12), a, 120, Smoothing::Smooth);
                shape::stroke_round(t, r, Corners::all(12), 2, b, Smoothing::Smooth);
                shape::line16(t, (x * 16, y * 16), (r[2] * 16, r[3] * 16), 30, a, Smoothing::Smooth);
                shape::polygon16(t, &[(x * 16, y * 16), (r[2] * 16, y * 16 + 100), (x * 16 + 90, r[3] * 16)], b, Smoothing::Smooth);
                shape::arc16(t, (x * 16, y * 16), 200, 40, 30, 150, b, Smoothing::Smooth);
            }
        }
    }
    (0..groups).for_each(|i| t.end_group(100 + i as u8));
    t.set_clip(whole);
}
