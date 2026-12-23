// SPDX-License-Identifier: MPL-2.0

//! Text engine for the web.
//!
//! The page rasterizes one character at a time on a 2D canvas, the first time
//! it is used, and this engine keeps the coverage mask. There is no shaping
//! and no kerning: one glyph per character. Sizes and advances are in 1/64 of
//! a pixel, so a line has its real width at any scale; each glyph is drawn at
//! the nearest whole pixel.
//!
//! Of [`FontSpec::smoothing`] only the advances of [`Smoothing::Mono`], whole
//! pixels, are followed: the canvas only gives smoothed glyphs, and cutting them
//! at a threshold loses stems at one level and joins letters at the next.

#![no_std]
#![warn(missing_docs)]

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use uui_scene::{Mask, MaskDepth};
use uui_text::{FontId, FontMetrics, FontSpec, Rgb, Smoothing, Target, Text, TextEngine};

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "text")]
unsafe extern "C" {
    /// Opens a font from a list of faces separated by commas, with its size in
    /// 1/64 of a pixel; answers its id.
    fn font_open(faces: *const u8, len: usize, size64: i32, weight: i32) -> u32;
    /// Writes ascent and descent, in pixels, the height of a capital, in 1/64,
    /// and the side of the square buffer a glyph needs.
    fn font_metrics(font: u32, out: *mut i32);
    /// Writes left, top (from the baseline), width and height, in pixels, and
    /// the advance, in 1/64, to `out`, and the coverage, one byte per pixel, to `bits`.
    fn glyph(font: u32, character: u32, bits: *mut u8, capacity: usize, out: *mut i32);
}

/// Outside the web every glyph is a block, so that the crate can be tested.
#[cfg(not(target_arch = "wasm32"))]
mod host {
    pub unsafe fn font_open(_: *const u8, _: usize, size64: i32, _: i32) -> u32 {
        size64 as u32 / 64
    }
    pub unsafe fn font_metrics(font: u32, out: *mut i32) {
        let size = font as i32;
        for (i, v) in [size, size / 4, size * 7 / 10 * 64, size].into_iter().enumerate() {
            // SAFETY: the caller passes room for four numbers.
            unsafe { *out.add(i) = v };
        }
    }
    pub unsafe fn glyph(font: u32, _: u32, bits: *mut u8, _: usize, out: *mut i32) {
        let w = font as i32 / 2;
        // SAFETY: the caller passes a cell of the side asked for and room for five numbers.
        unsafe {
            for (i, v) in [0, -w, w, w, w * 64 + 40].into_iter().enumerate() {
                *out.add(i) = v;
            }
            core::ptr::write_bytes(bits, 255, (w * w) as usize);
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
use host::{font_metrics, font_open, glyph};

struct Glyph {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    /// In 1/64 of a pixel.
    advance: i32,
    bits: Vec<u8>,
}

struct Font {
    host: u32,
    metrics: FontMetrics,
    /// Side of the buffer for one glyph.
    cell: usize,
    whole: bool,
    glyphs: BTreeMap<char, Glyph>,
}

/// The engine.
#[derive(Default)]
pub struct WebText {
    fonts: Vec<Font>,
    closed: Vec<u32>,
}

impl Font {
    fn glyph(&mut self, c: char) -> &Glyph {
        let (host, cell, whole) = (self.host, self.cell, self.whole);
        self.glyphs.entry(c).or_insert_with(|| {
            let mut bits = alloc::vec![0u8; cell * cell];
            let mut out = [0i32; 5];
            // SAFETY: both buffers are ours and as long as the host is told.
            unsafe { glyph(host, c as u32, bits.as_mut_ptr(), bits.len(), out.as_mut_ptr()) };
            let [left, top, width, height, advance] = out;
            bits.truncate((width * height).clamp(0, (cell * cell) as i32) as usize);
            bits.shrink_to_fit();
            let advance = if whole { (advance + 32) & !63 } else { advance };
            Glyph { left, top, width, height, advance, bits }
        })
    }
}

/// The characters of a text with the index of their first code unit.
fn each(text: Text<'_>, mut f: impl FnMut(usize, char)) {
    match text {
        Text::Utf8(s) => s.char_indices().for_each(|(i, c)| f(i, c)),
        Text::Utf16(s) => {
            let mut i = 0;
            for c in char::decode_utf16(s.iter().copied()) {
                let c = c.unwrap_or(char::REPLACEMENT_CHARACTER);
                f(i, c);
                i += c.len_utf16();
            }
        }
    }
}

impl TextEngine for WebText {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        let faces = match spec.face {
            Text::Utf8(s) => s,
            Text::Utf16(_) => "",
        };
        let mut out = [0i32; 4];
        // SAFETY: the pointers are valid for the lengths given.
        let host = unsafe {
            let host = font_open(faces.as_ptr(), faces.len(), spec.height64.abs(), i32::from(spec.weight));
            font_metrics(host, out.as_mut_ptr());
            host
        };
        let [ascent, descent, cap64, cell] = out;
        let font = Font {
            host,
            metrics: FontMetrics { height: ascent + descent, ascent, descent, cap64, ..FontMetrics::default() },
            cell: cell.max(1) as usize,
            whole: spec.smoothing == Smoothing::Mono,
            glyphs: BTreeMap::new(),
        };
        // a closed font leaves its place to the next: a page that changes its
        // scale opens them all again
        if let Some(i) = self.closed.pop() {
            self.fonts[i as usize] = font;
            return FontId(i);
        }
        self.fonts.push(font);
        FontId(self.fonts.len() as u32 - 1)
    }

    fn close(&mut self, font: FontId) {
        self.fonts[font.0 as usize].glyphs.clear();
        self.closed.push(font.0);
    }

    fn metrics(&self, font: FontId) -> FontMetrics {
        self.fonts[font.0 as usize].metrics
    }

    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]) {
        out.fill(0);
        let f = &mut self.fonts[font.0 as usize];
        each(text, |i, c| out[i] = f.glyph(c).advance);
    }

    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, dx: Option<&[i32]>, color: Rgb) {
        let f = &mut self.fonts[font.0 as usize];
        let mut at = 0;
        each(text, |i, c| {
            let g = f.glyph(c);
            if !g.bits.is_empty() {
                let mask = Mask { width: g.width, height: g.height, stride: g.width as usize, depth: MaskDepth::A8, bits: &g.bits };
                t.mask(x + ((at + 32) >> 6) + g.left, baseline + g.top, &mask, color);
            }
            at += dx.map_or(g.advance, |d| d[i] * 64);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn advances_follow_the_code_units() {
        let mut e = WebText::default();
        let mut spec = FontSpec { face: Text::Utf8("x"), height64: -12 * 64, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smoothing: Smoothing::Gray };
        let font = e.open(&spec);
        let mut out = [9; 4];
        e.advances(font, Text::Utf8("açb"), &mut out);
        assert_eq!(out, [424, 424, 0, 424]);
        assert_eq!((e.metrics(font).height, e.metrics(font).cap64), (15, 8 * 64));
        e.close(font);
        spec.smoothing = Smoothing::Mono;
        let whole = e.open(&spec);
        assert_eq!(whole, font);
        e.advances(whole, Text::Utf8("açb"), &mut out);
        assert_eq!(out, [448, 448, 0, 448]);
    }
}
