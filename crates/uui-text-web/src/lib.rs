// SPDX-License-Identifier: MPL-2.0

//! Text engine for the web.
//!
//! The page rasterizes one character at a time on a 2D canvas, the first time
//! it is used, and this engine keeps the coverage mask. There is no shaping
//! and no kerning: one glyph per character, but for a Hebrew or Arabic letter,
//! which is drawn with its marks; joined Arabic letters come as characters of
//! their own (`uui-bidi`). Sizes and advances are in 1/64 of
//! a pixel, so a line has its real width at any scale; each glyph is drawn at
//! the nearest whole pixel.
//!
//! Of [`FontSpec::smoothing`] only the advances of [`Smoothing::Mono`], whole
//! pixels, are followed: the canvas only gives smoothed glyphs, and cutting them
//! at a threshold loses stems at one level and joins letters at the next.

#![no_std]
#![warn(missing_docs)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_scene::{Mask, MaskDepth};
use uui_text::{FontId, FontMetrics, FontSpec, Rgb, Smoothing, Target, Text, TextEngine};

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "text")]
unsafe extern "C" {
    /// Opens a font from a list of faces separated by commas, with its size in
    /// 1/64 of a pixel, slanted when `italic` is not 0; answers its id.
    fn font_open(faces: *const u8, len: usize, size64: i32, weight: i32, italic: i32) -> u32;
    /// Writes ascent and descent, in pixels, the height of a capital, in 1/64,
    /// and the side of the square buffer a glyph needs.
    fn font_metrics(font: u32, out: *mut i32);
    /// Writes left, top (from the baseline), width and height, in pixels, and
    /// the advance, in 1/64, to `out`, and the coverage, one byte per pixel, to `bits`.
    fn glyph(font: u32, character: u32, bits: *mut u8, capacity: usize, out: *mut i32);
    /// The same for a letter with its marks, in UTF-8.
    fn cluster(font: u32, text: *const u8, len: usize, bits: *mut u8, capacity: usize, out: *mut i32);
}

/// Outside the web every glyph is a block, so that the crate can be tested; a
/// smaller one for what the fonts do not have, which are some Arabic forms: it has the number
/// of the character inside, as in Firefox.
#[cfg(not(target_arch = "wasm32"))]
mod host {
    pub unsafe fn font_open(_: *const u8, _: usize, size64: i32, _: i32, italic: i32) -> u32 {
        // the slanted one is another font, of the same size
        (size64 as u32 / 64) | ((italic as u32) << 16)
    }
    pub unsafe fn font_metrics(font: u32, out: *mut i32) {
        let size = (font & 0xFFFF) as i32;
        for (i, v) in [size, size / 4, size * 7 / 10 * 64, size].into_iter().enumerate() {
            // SAFETY: the caller passes room for four numbers.
            unsafe { *out.add(i) = v };
        }
    }
    pub unsafe fn cluster(font: u32, text: *const u8, len: usize, bits: *mut u8, capacity: usize, out: *mut i32) {
        // SAFETY: the caller passes a text in UTF-8 of that length, and the rest is as in `glyph`.
        unsafe {
            let text = core::str::from_utf8_unchecked(core::slice::from_raw_parts(text, len));
            glyph(font, text.chars().next().map_or(0xFFFF, u32::from), bits, capacity, out);
        }
    }
    pub unsafe fn glyph(font: u32, character: u32, bits: *mut u8, _: usize, out: *mut i32) {
        let missing = matches!(character, 0xFFFF | 0xFB50..=0xFBFF);
        let size = (font & 0xFFFF) as i32;
        let w = if missing { size / 4 } else { size / 2 };
        // SAFETY: the caller passes a cell of the side asked for and room for five numbers.
        unsafe {
            for (i, v) in [0, -w, w, w, w * 64 + 40].into_iter().enumerate() {
                *out.add(i) = v;
            }
            core::ptr::write_bytes(bits, 255, (w * w) as usize);
            if missing {
                *bits.add((w * w / 2) as usize) = character as u8;
            }
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
use host::{cluster, font_metrics, font_open, glyph};

#[derive(Clone, PartialEq)]
struct Glyph {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    /// In 1/64 of a pixel.
    advance: i32,
    bits: Vec<u8>,
}

/// Most bytes of glyphs kept for a font, unless they are fewer than 256: those of a large font are few, and an alphabet of
/// them stays.
const MOST: usize = 512 << 10;

struct Font {
    host: u32,
    metrics: FontMetrics,
    /// Side of the buffer for one glyph.
    cell: usize,
    whole: bool,
    /// Where in `made` each character is.
    glyphs: BTreeMap<char, u32>,
    made: Vec<Glyph>,
    /// Letters with their marks, in order.
    marked: Vec<(Box<str>, Glyph)>,
    /// Bytes of all of them.
    held: usize,
}

/// The engine.
#[derive(Default)]
pub struct WebText {
    fonts: Vec<Font>,
    closed: Vec<u32>,
    instead: Option<Rc<Instead>>,
}

/// A name among the faces that is of no font: the letters are light, on something dark. A browser makes those heavier than dark ones, and so
/// they are only alike beside its own when they are drawn as such.
pub const LIGHT: &str = "uui-light";

/// Gives other faces in the place of those that are asked for, or none to leave them.
pub type Instead = dyn Fn(&str) -> Option<String>;

impl WebText {
    /// An engine that asks `instead` about the faces of each font it opens: an app may have a family of its own for its interface.
    pub fn with(instead: Rc<Instead>) -> WebText {
        WebText { instead: Some(instead), ..WebText::default() }
    }
}

impl Font {
    /// Counts a glyph that is about to be kept. A text in Chinese has thousands of letters: past [`MOST`] all that is kept
    /// goes, and what is still shown is made again. True when it went.
    fn make_room(&mut self, g: &Glyph) -> bool {
        let size = g.bits.len() + size_of::<Glyph>();
        self.held += size;
        let full = self.held > MOST && self.made.len() + self.marked.len() >= 256;
        if full {
            self.forget();
            self.held = size;
        }
        full
    }

    fn forget(&mut self) {
        self.glyphs.clear();
        self.made.clear();
        self.marked.clear();
        self.held = 0;
    }

    fn glyph(&mut self, c: char) -> &Glyph {
        // one search for a letter that is there: this is nearly all that measuring a text costs
        let at = if let Some(at) = self.glyphs.get(&c) {
            *at as usize
        } else {
            let mut g = self.make(|font, bits, capacity, out| {
                // SAFETY: both buffers are as long as the host is told.
                unsafe { glyph(font, c as u32, bits, capacity, out) }
            });
            // a joined form that no font has gives place to the letter itself
            if ('\u{FB50}'..='\u{FEFC}').contains(&c)
                && let Some(plain) = uui_bidi::base_of(c.encode_utf8(&mut [0; 4]))
                && self.is_missing(&g)
            {
                g = self.make_text(&plain);
            }
            self.make_room(&g);
            self.made.push(g);
            self.glyphs.insert(c, self.made.len() as u32 - 1);
            self.made.len() - 1
        };
        &self.made[at]
    }

    /// The glyph of a letter with its marks, which is `whole`, or of a character
    /// alone.
    fn unit(&mut self, c: char, whole: &str) -> &Glyph {
        if whole.is_empty() {
            return self.glyph(c);
        }
        let at = self.marked.binary_search_by(|m| (*m.0).cmp(whole)).unwrap_or_else(|at| {
            let form = self.make(|font, bits, capacity, out| {
                // SAFETY: both buffers are as long as the host is told.
                unsafe { glyph(font, c as u32, bits, capacity, out) }
            });
            let plain = uui_bidi::base_of(whole).filter(|_| self.is_missing(&form));
            let g = self.make_text(plain.as_deref().unwrap_or(whole));
            let at = if self.make_room(&g) { 0 } else { at };
            self.marked.insert(at, (whole.into(), g));
            at
        });
        &self.marked[at].1
    }

    /// It is what is drawn for a character that no font has: Unicode has none
    /// with this number. Firefox writes in the box the number of the character, so what
    /// tells is the box: its place, its size and its corners.
    fn is_missing(&mut self, g: &Glyph) -> bool {
        let look = |g: &Glyph| {
            let (n, w) = (g.bits.len(), g.width.max(1) as usize);
            (n > 0).then(|| (g.left, g.top, g.width, g.height, g.advance, [0, w - 1, n - w, n - 1].map(|i| g.bits[i])))
        };
        let own = look(g);
        own.is_some() && own == look(self.glyph('\u{FFFF}'))
    }

    fn make_text(&self, text: &str) -> Glyph {
        self.make(|font, bits, capacity, out| {
            // SAFETY: the text lives through the call, and both buffers are as long as the host is told.
            unsafe { cluster(font, text.as_ptr(), text.len(), bits, capacity, out) }
        })
    }

    /// Has the host draw: its font, a buffer and its length, and room for the
    /// five numbers.
    fn make(&self, draw: impl FnOnce(u32, *mut u8, usize, *mut i32)) -> Glyph {
        let room = self.cell * self.cell;
        let mut bits = alloc::vec![0u8; room];
        let mut out = [0i32; 5];
        draw(self.host, bits.as_mut_ptr(), room, out.as_mut_ptr());
        let [left, top, width, height, advance] = out;
        bits.truncate((width * height).clamp(0, room as i32) as usize);
        bits.shrink_to_fit();
        let advance = if self.whole { (advance + 32) & !63 } else { advance };
        Glyph { left, top, width, height, advance, bits }
    }
}

impl TextEngine for WebText {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        let faces = match spec.face {
            Text::Utf8(s) => s,
            Text::Utf16(_) => "",
        };
        let other = self.instead.as_ref().and_then(|f| f(faces));
        let faces = other.as_deref().unwrap_or(faces);
        let mut out = [0i32; 4];
        // SAFETY: the pointers are valid for the lengths given.
        let host = unsafe {
            let host = font_open(faces.as_ptr(), faces.len(), spec.height64.abs(), i32::from(spec.weight), i32::from(spec.italic));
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
            made: Vec::new(),
            marked: Vec::new(),
            held: 0,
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
        self.fonts[font.0 as usize].forget();
        self.closed.push(font.0);
    }

    fn metrics(&self, font: FontId) -> FontMetrics {
        self.fonts[font.0 as usize].metrics
    }

    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]) {
        out.fill(0);
        let f = &mut self.fonts[font.0 as usize];
        text.each(|r, c, whole| out[r.start] = f.unit(c, whole).advance);
    }

    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, dx: Option<&[i32]>, color: Rgb) {
        let f = &mut self.fonts[font.0 as usize];
        let mut at = 0;
        text.each(|r, c, whole| {
            let g = f.unit(c, whole);
            if !g.bits.is_empty() {
                let mask = Mask { width: g.width, height: g.height, stride: g.width as usize, depth: MaskDepth::A8, bits: &g.bits };
                t.mask(x + ((at + 32) >> 6) + g.left, baseline + g.top, &mask, color);
            }
            at += dx.map_or(g.advance, |d| d[r].iter().sum::<i32>() * 64);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::ToString;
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

    #[test]
    fn italic_is_a_font_of_its_own() {
        let mut e = WebText::default();
        let mut spec = FontSpec { face: Text::Utf8("x"), height64: -12 * 64, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smoothing: Smoothing::Gray };
        let upright = e.open(&spec);
        spec.italic = true;
        let slanted = e.open(&spec);
        assert_ne!(e.fonts[upright.0 as usize].host, e.fonts[slanted.0 as usize].host);
        assert_eq!(e.metrics(upright), e.metrics(slanted));
    }

    #[test]
    fn a_letter_goes_with_its_marks_and_a_missing_form_is_the_letter() {
        let mut e = WebText::default();
        let spec = FontSpec { face: Text::Utf8("x"), height64: -12 * 64, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smoothing: Smoothing::Gray };
        let font = e.open(&spec);
        // a Hebrew letter with a point, a Latin one with a loose accent
        let mut out = [9; 7];
        e.advances(font, Text::Utf8("\u{5E9}\u{5B8}e\u{301}"), &mut out);
        assert_eq!(out, [424, 0, 0, 0, 424, 424, 0]);
        // U+FB56 is missing in the fonts of the tests, and a private character too, which has no letter to take its place
        e.advances(font, Text::Utf8("\u{FB56}\u{64E}"), &mut out[..5]);
        assert_eq!(out[..5], [424, 0, 0, 0, 0]);
        e.advances(font, Text::Utf8("\u{FB56}"), &mut out[..3]);
        assert_eq!(out[..3], [424, 0, 0]);
        assert_eq!(e.fonts[0].glyph('\u{FFFF}').advance, 3 * 64 + 40);
        e.close(font);
        assert!(e.fonts[0].marked.is_empty());
    }

    #[test]
    fn the_letters_kept_have_a_limit() {
        let mut e = WebText::default();
        let spec = FontSpec { face: Text::Utf8("x"), height64: -40 * 64, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smoothing: Smoothing::Gray };
        let font = e.open(&spec);
        let mut most = 0;
        for c in ('\u{4E00}'..).take(5000) {
            // now and then one with a mark, which is kept apart
            let text = if (c as u32).is_multiple_of(3) { format!("{c}\u{301}") } else { c.to_string() };
            let mut out = [0; 5];
            e.advances(font, Text::Utf8(&text), &mut out[..text.len()]);
            assert_eq!(out[0], 20 * 64 + 40, "{c}");
            let f = &e.fonts[0];
            let held: usize = f.made.iter().chain(f.marked.iter().map(|m| &m.1)).map(|g| g.bits.len() + size_of::<Glyph>()).sum();
            assert_eq!(held, f.held);
            most = most.max(held);
        }
        assert!(most <= MOST && most > MOST / 2, "{most}");
    }
}
