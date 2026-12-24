// SPDX-License-Identifier: MPL-2.0

//! Text engine over GDI: the system draws each character once, in a bitmap in
//! memory, and what is kept is how much of each pixel it covers. The technique
//! is that of `poc/janela` (`src/win32.rs`). One glyph per character: no
//! shaping and no kerning. Advances are whole pixels, as GDI gives them.
//!
//! It works from Windows 95 on, where the wide functions that make and describe
//! a font only fail, and those that measure and draw a text work
//! (`docs/windows-95.md`). It needs no standard library.

#![cfg(windows)]
#![cfg_attr(not(test), no_std)]
#![warn(missing_docs)]

extern crate alloc;

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ptr::null_mut;

use uui_scene::{Mask, MaskDepth};
use uui_text::{FontId, FontMetrics, FontSpec, Rgb, Smoothing, Target, Text, TextEngine};

use win::*;

mod win;

#[derive(Clone, PartialEq)]
struct Glyph {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    advance: i32,
    bits: Vec<u8>,
}

/// What a font is asked for, besides its face.
#[derive(Clone)]
struct Ask {
    height: i32,
    weight: i32,
    italic: bool,
    underline: bool,
    strike: bool,
    fixed_pitch: bool,
    smooth: bool,
}

/// `lfQuality`.
const NOT_SMOOTH: u32 = 3;
const SMOOTH: u32 = 4;
const CLEAR: u32 = 5;

struct Font {
    ask: Ask,
    /// The faces after the one in use, for the characters it does not have.
    faces: Vec<String>,
    /// The font with the next of them, once such a character came.
    next: Option<Box<Font>>,
    /// What this font draws for a character that it does not have.
    none: Option<Glyph>,
    dc: Handle,
    font: Handle,
    bitmap: Handle,
    /// What the DC had before, to give back.
    old: (Handle, Handle),
    pixels: *mut u32,
    cell: (i32, i32),
    /// Room on both sides, for what a glyph paints outside its advance.
    margin: i32,
    metrics: FontMetrics,
    glyphs: Vec<Glyph>,
    /// Where in `glyphs` each character is, plus one: those of ASCII, most of
    /// what is measured, without a search; and the others.
    quick: [u32; 128],
    others: BTreeMap<char, u32>,
}

/// The engine.
#[derive(Default)]
pub struct Gdi {
    fonts: Vec<Option<Font>>,
}

impl Font {
    fn new(faces: Vec<String>, ask: Ask) -> Font {
        if !ask.smooth {
            return Font::make(&faces, &ask, NOT_SMOOTH);
        }
        // drawn for the thirds of a pixel and made grey: with plain smoothing,
        // Segoe UI has letters of two weights in the sizes of a control
        let mut font = Font::make(&faces, &ask, CLEAR);
        if font.rasterize('O').bits.iter().all(|b| matches!(b, 0 | 255)) {
            // it is not smooth where the user or the system does without it
            font = Font::make(&faces, &ask, SMOOTH);
        }
        font
    }

    fn make(faces: &[String], ask: &Ask, quality: u32) -> Font {
        // SAFETY: plain GDI calls on objects made here; the buffers are as long
        // as the calls are told, and the bitmap lives until `drop`.
        unsafe {
            let screen = GetDC(0);
            let dc = CreateCompatibleDC(screen);
            let mut old_font = 0;
            let mut font = 0;
            // the first face the system has; the last one is taken as it is,
            // with the substitute the system chooses
            let mut names = faces.iter();
            while let Some(face) = names.next() {
                // the longest name a font may have, with the zero
                if face.encode_utf16().count() > 31 {
                    continue;
                }
                font = create_font(face, ask, quality);
                let previous = SelectObject(dc, font);
                if old_font == 0 {
                    old_font = previous;
                }
                if text_face(dc).eq_ignore_ascii_case(face) || names.len() == 0 {
                    break;
                }
                SelectObject(dc, old_font);
                DeleteObject(font);
            }
            let tm = text_metrics(dc);
            let margin = tm[0].max(1);
            let cell = (tm[6].max(tm[0]) + 2 * margin, tm[0].max(1));
            let mut pixels = null_mut();
            let bitmap = CreateDIBSection(screen, &BitmapInfo::new(cell.0, cell.1), 0, &mut pixels, 0, 0);
            let old_bitmap = SelectObject(dc, bitmap);
            SetBkMode(dc, 1);
            ReleaseDC(0, screen);
            let metrics = FontMetrics {
                height: tm[0],
                ascent: tm[1],
                descent: tm[2],
                internal_leading: tm[3],
                external_leading: tm[4],
                average_width: tm[5],
                max_width: tm[6],
                cap64: 0,
            };
            let mut f = Font { ask: ask.clone(), faces: names.cloned().collect(), next: None, none: None, dc, font, bitmap, old: (old_font, old_bitmap), pixels, cell, margin, metrics, glyphs: Vec::new(), quick: [0; 128], others: BTreeMap::new() };
            f.metrics.cap64 = f.rasterize('H').height * 64;
            // Unicode has no character with this number
            f.none = Some(f.rasterize('\u{FFFF}')).filter(|g| !g.bits.is_empty());
            f
        }
    }

    fn glyph(&mut self, c: char) -> &Glyph {
        let quick = c as usize;
        let mut at = if quick < 128 { self.quick[quick] } else { self.others.get(&c).copied().unwrap_or(0) };
        if at == 0 {
            let g = self.own(c).unwrap_or_else(|| self.elsewhere(c).unwrap_or_else(|| self.rasterize(c)));
            self.glyphs.push(g);
            at = self.glyphs.len() as u32;
            if quick < 128 { self.quick[quick] = at } else { _ = self.others.insert(c, at) }
        }
        &self.glyphs[at as usize - 1]
    }

    /// The glyph of this font, when it has one.
    fn own(&self, c: char) -> Option<Glyph> {
        let g = self.rasterize(c);
        // the system says that an old bitmap font has every character of its
        // code page, also those it has no drawing for: only the drawing tells
        (c.is_ascii() || self.none.as_ref() != Some(&g)).then_some(g)
    }

    /// The glyph of the first of the other faces that has it.
    fn elsewhere(&mut self, c: char) -> Option<Glyph> {
        if self.next.is_none() && !self.faces.is_empty() {
            self.next = Some(Box::new(Font::new(core::mem::take(&mut self.faces), self.ask.clone())));
        }
        let next = self.next.as_mut()?;
        next.own(c).or_else(|| next.elsewhere(c))
    }

    fn rasterize(&self, c: char) -> Glyph {
        let mut units = [0u16; 2];
        let text = c.encode_utf16(&mut units);
        let (stride, h) = self.cell;
        let mut size = [0i32; 2];
        if self.pixels.is_null() {
            return Glyph { left: 0, top: 0, width: 0, height: 0, advance: 0, bits: Vec::new() };
        }
        // SAFETY: a text as long as told.
        unsafe { GetTextExtentPoint32W(self.dc, text.as_ptr(), text.len() as i32, &mut size) };
        // only what this character reaches is cleared and read
        let w = (size[0].max(0) + 2 * self.margin).min(stride);
        let mut cover = vec![0u32; (w * h) as usize];
        // SAFETY: the bitmap has `stride * h` pixels, and GDI is done with them
        // before they are read, by the flush.
        unsafe {
            let pixels = |y: i32| core::slice::from_raw_parts_mut(self.pixels.add((y * stride) as usize), w as usize);
            // smoothing is not the same with black on white and white on black:
            // the average of the two
            for (paper, ink) in [(0x00FF_FFFF, 0), (0, 0x00FF_FFFF)] {
                (0..h).for_each(|y| pixels(y).fill(paper));
                SetTextColor(self.dc, ink);
                TextOutW(self.dc, self.margin, 0, text.as_ptr(), text.len() as i32);
                GdiFlush();
                for (y, row) in (0..h).zip(cover.chunks_mut(w as usize)) {
                    for (sum, p) in row.iter_mut().zip(pixels(y)) {
                        // most of a cell is paper
                        if *p & 0x00FF_FFFF != paper {
                            *sum += [*p >> 16, *p >> 8, *p].iter().map(|v| (v & 0xFF).abs_diff(paper & 0xFF)).sum::<u32>();
                        }
                    }
                }
            }
        }
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        // six numbers of up to 255: three colours, twice
        for (i, _) in cover.iter().enumerate().filter(|(_, c)| **c >= 6) {
            let (x, y) = (i as i32 % w, i as i32 / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
        }
        if x1 <= x0 {
            return Glyph { left: 0, top: 0, width: 0, height: 0, advance: size[0], bits: Vec::new() };
        }
        let bits = (y0..y1).flat_map(|y| cover[(y * w + x0) as usize..(y * w + x1) as usize].iter().map(|c| (c / 6) as u8)).collect();
        Glyph { left: x0 - self.margin, top: y0 - self.metrics.ascent, width: x1 - x0, height: y1 - y0, advance: size[0], bits }
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        // SAFETY: the objects made in `new`, taken out of the DC first.
        unsafe {
            SelectObject(self.dc, self.old.1);
            DeleteObject(self.bitmap);
            SelectObject(self.dc, self.old.0);
            DeleteObject(self.font);
            DeleteDC(self.dc);
        }
    }
}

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

impl Gdi {
    fn font(&mut self, id: FontId) -> &mut Font {
        self.fonts[id.0 as usize].as_mut().expect("an open font")
    }
}

impl TextEngine for Gdi {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        let faces = match spec.face {
            Text::Utf8(s) => s.to_owned(),
            Text::Utf16(s) => String::from_utf16_lossy(s),
        };
        let ask = Ask {
            height: (spec.height64.abs() + 32) / 64 * spec.height64.signum(),
            weight: spec.weight.into(),
            italic: spec.italic,
            underline: spec.underline,
            strike: spec.strike,
            fixed_pitch: spec.fixed_pitch,
            smooth: spec.smoothing != Smoothing::Mono,
        };
        let font = Some(Font::new(faces.split(',').map(str::trim).chain(["Segoe UI", "MS Shell Dlg"]).map(String::from).collect(), ask));
        let place = self.fonts.iter().position(Option::is_none).unwrap_or(self.fonts.len());
        if place == self.fonts.len() {
            self.fonts.push(font);
        } else {
            self.fonts[place] = font;
        }
        FontId(place as u32)
    }

    fn close(&mut self, font: FontId) {
        self.fonts[font.0 as usize] = None;
    }

    fn metrics(&self, font: FontId) -> FontMetrics {
        self.fonts[font.0 as usize].as_ref().map(|f| f.metrics).unwrap_or_default()
    }

    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]) {
        out.fill(0);
        let f = self.font(font);
        each(text, |i, c| out[i] = f.glyph(c).advance * 64);
    }

    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, dx: Option<&[i32]>, color: Rgb) {
        let f = self.font(font);
        let mut at = x;
        each(text, |i, c| {
            let g = f.glyph(c);
            if !g.bits.is_empty() {
                let mask = Mask { width: g.width, height: g.height, stride: g.width as usize, depth: MaskDepth::A8, bits: &g.bits };
                t.mask(at + g.left, baseline + g.top, &mask, color);
            }
            at += dx.map_or(g.advance, |d| d[i]);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_functions_of_windows_95_make_the_same_font() {
        let ask = Ask { height: -14, weight: 700, italic: true, underline: false, strike: false, fixed_pitch: false, smooth: true };
        // SAFETY: objects made here and given back.
        unsafe {
            let dc = CreateCompatibleDC(0);
            let mut seen = Vec::new();
            for font in [create_font("Tahoma", &ask, SMOOTH), create_font_a("Tahoma", &ask, SMOOTH)] {
                assert!(font != 0);
                let old = SelectObject(dc, font);
                assert_eq!(text_face(dc), text_face_a(dc));
                assert_eq!(text_metrics(dc)[..11], text_metrics_a(dc)[..11]);
                seen.push((text_face(dc), text_metrics(dc)[..11].to_vec()));
                SelectObject(dc, old);
                DeleteObject(font);
            }
            DeleteDC(dc);
            assert_eq!(seen[0], seen[1]);
            assert_eq!(seen[0].0, "Tahoma");
        }
    }

    fn font(face: &str, height: i32, smooth: bool) -> Font {
        let faces = [face, "Microsoft Sans Serif", "Segoe UI", "MS Shell Dlg"].map(String::from).to_vec();
        Font::new(faces, Ask { height: -height, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smooth })
    }

    #[test]
    fn digits_have_the_same_weight() {
        for height in [12, 14, 16, 18] {
            let mut f = font("Segoe UI", height, true);
            // the darkest stroke across the middle: a bold digit has two pixels
            // where a thin one has one
            let mut stroke = |c| {
                let g = f.glyph(c);
                let row = |y: i32| g.bits[(y * g.width) as usize..][..g.width as usize].iter().map(|b| i32::from(*b)).sum::<i32>();
                row(g.height * 2 / 3)
            };
            // one stroke each
            let (seven, one) = (stroke('7'), stroke('1'));
            // and two
            let zero = stroke('0') / 2;
            assert!((zero - seven).abs() < 90 && (one - seven).abs() < 90, "{height}: 7 {seven}, 1 {one}, 0 {zero}");
        }
    }

    #[test]
    fn a_character_the_font_does_not_have_comes_from_another() {
        let mut f = font("MS Sans Serif", 11, false);
        let own = f.glyph('A').clone();
        assert!(f.next.is_none());
        let bullet = f.glyph('\u{2022}').clone();
        assert!(bullet.height < own.height && bullet.width > 2, "{} x {}", bullet.width, bullet.height);
        // three points, and no bar
        assert_eq!(f.glyph('\u{2026}').height, 1);
        assert!(f.glyph('\u{416}').clone() != f.glyph('\u{418}').clone());
        // nobody has it: something is drawn all the same
        assert!(f.glyph('\u{E123}').advance > 0);
    }
}
