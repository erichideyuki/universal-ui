// SPDX-License-Identifier: MPL-2.0

//! Text engine over GDI: the system draws each character once, in a bitmap in
//! memory, and what is kept is how much of each pixel it covers. The technique
//! is that of `poc/janela` (`src/win32.rs`). One glyph per character: no
//! shaping and no kerning. A Hebrew or Arabic letter is drawn with its marks, and
//! joined Arabic letters come as characters of their own (`uui-bidi`). Advances
//! are whole pixels, as GDI gives them.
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
    /// How much of each pixel, a byte each; or, when each is all or nothing, a bit each. Those are drawn several times faster,
    /// and are all there is on an old system.
    bits: Vec<u8>,
    depth: MaskDepth,
}

impl Glyph {
    /// One that draws nothing.
    fn empty(advance: i32) -> Glyph {
        Glyph { left: 0, top: 0, width: 0, height: 0, advance, bits: Vec::new(), depth: MaskDepth::A1 }
    }

    /// Bytes from one row to the next.
    fn stride(&self) -> usize {
        let width = self.width as usize;
        if self.depth == MaskDepth::A8 { width } else { width.div_ceil(8) }
    }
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
    /// What an old bitmap font draws, on Windows 95, for a character of its code page that it does not have.
    bar: Option<Glyph>,
    dc: Handle,
    font: Handle,
    bitmap: Handle,
    /// What the DC had before, to give back.
    old: (Handle, Handle),
    pixels: *mut u32,
    cell: (i32, i32),
    /// An old bitmap font, neither of Hebrew nor of Arabic.
    western: bool,
    /// Room on both sides, for what a glyph paints outside its advance.
    margin: i32,
    metrics: FontMetrics,
    glyphs: Vec<Glyph>,
    /// Where in `glyphs` each character is, plus one: those of ASCII, most of
    /// what is measured, without a search; and the others.
    quick: [u32; 128],
    /// Their advances, in 1/64 of a pixel; -1 of one that was not asked yet.
    steps: [i32; 128],
    /// The same for Hebrew, Arabic and its joined forms (`near`), with room
    /// only after the first of them.
    near: Vec<u16>,
    others: BTreeMap<char, u32>,
    /// Letters with their marks, in order.
    marked: Vec<(Box<str>, Glyph)>,
    /// Bytes of all of them.
    held: usize,
    /// How many pixels to the right each one of a letter is drawn again, for a bold that the system did not draw.
    thicken: i32,
    /// The bold is made by the system from the regular letters (`tmOverhang`): the width of a text then has something more, once in Windows 95 and at each
    /// letter in Windows 11.
    made_bold: bool,
    /// The letters have no greys, and never will: drawing one once is enough.
    hard: bool,
}

/// Most bytes of glyphs kept for a font, unless they are fewer than 256: those of a large font are few, and an alphabet of
/// them stays.
const MOST: usize = 512 << 10;

/// Places in `Font::near`.
const NEAR: usize = 0x170 + 0xB0 + 0x90;

/// The place in `Font::near` of a character of Hebrew, Arabic or its forms.
#[inline]
fn near(c: char) -> Option<usize> {
    let c = c as usize;
    if c < 0x590 || (0x700..0xFB50).contains(&c) {
        return None;
    }
    match c {
        0x590..=0x6FF => Some(c - 0x590),
        0xFB50..=0xFBFF => Some(0x170 + c - 0xFB50),
        0xFE70..=0xFEFF => Some(0x170 + 0xB0 + c - 0xFE70),
        _ => None,
    }
}

/// Words of 32 pixels in a row of [`Word`], and its rows.
const WIDE: usize = 8;
const HIGH: usize = 24;

/// Letters of a bit for each pixel that go to the target as one mask: what a target does for each mask is far more than for
/// each pixel of a small letter. It is kept, empty, from one text to the next, for to clear it takes as long as to fill it.
struct Word {
    /// The first pixel is the highest bit.
    bits: [[u32; WIDE]; HIGH],
    /// The rows that are given, one after the other.
    packed: [u8; WIDE * HIGH * 4],
    /// Where the first bit is, and the rows and the columns that are used.
    at: (i32, i32),
    rows: (usize, usize),
    end: usize,
}

impl Default for Word {
    fn default() -> Word {
        Word { bits: [[0; WIDE]; HIGH], packed: [0; WIDE * HIGH * 4], at: (0, 0), rows: (HIGH, 0), end: 0 }
    }
}

impl Word {
    /// Takes a letter at a place; false when it does not fit, however little there is.
    #[inline]
    fn take(&mut self, t: &mut dyn Target, (x, y): (i32, i32), g: &Glyph, color: Rgb) -> bool {
        if g.bits.is_empty() {
            return true;
        }
        let top = y - self.at.1;
        if top < 0 || top + g.height > HIGH as i32 || g.width > 32 {
            return false;
        }
        if self.end > 0 && (x < self.at.0 || x + g.width > self.at.0 + 32 * WIDE as i32) {
            self.give(t, color);
        }
        if self.end == 0 {
            // some room before the first, for one that reaches back over it
            self.at.0 = x - 8;
        }
        let (from, top) = ((x - self.at.0) as usize, top as usize);
        let (at, shift) = (from / 32, from % 32);
        let past = shift + g.width as usize > 32;
        let put = |row: &mut [u32; WIDE], bits: u32| {
            row[at] |= bits >> shift;
            if past {
                row[at + 1] |= bits << (32 - shift);
            }
        };
        let rows = &mut self.bits[top..top + g.height as usize];
        if g.width <= 8 {
            rows.iter_mut().zip(&g.bits).for_each(|(row, b)| put(row, u32::from(*b) << 24));
        } else {
            rows.iter_mut().zip(g.bits.chunks_exact(g.stride())).for_each(|(row, bits)| put(row, bits.iter().enumerate().fold(0, |w, (i, b)| w | u32::from(*b) << (24 - 8 * i))));
        }
        self.rows = (self.rows.0.min(top), self.rows.1.max(top + g.height as usize));
        self.end = self.end.max(from + g.width as usize);
        true
    }

    /// Draws what there is, and is empty again.
    fn give(&mut self, t: &mut dyn Target, color: Rgb) {
        if self.end == 0 {
            return;
        }
        let ((first, last), words) = (self.rows, self.end.div_ceil(32));
        for (to, row) in self.packed.chunks_exact_mut(words * 4).zip(&mut self.bits[first..last]) {
            for (to, word) in to.as_chunks_mut::<4>().0.iter_mut().zip(row) {
                *to = core::mem::take(word).to_be_bytes();
            }
        }
        // whole bytes are drawn faster, and what is more is empty
        let mask = Mask { width: self.end.next_multiple_of(8) as i32, height: (last - first) as i32, stride: words * 4, depth: MaskDepth::A1, bits: &self.packed[..words * 4 * (last - first)] };
        t.mask(self.at.0, self.at.1 + first as i32, &mask, color);
        (self.rows, self.end) = ((HIGH, 0), 0);
    }
}

/// Before XP the system does not draw for the thirds of a pixel, and takes the asking for the plain smoothing.
fn is_old() -> bool {
    // SAFETY: only asks.
    let version = unsafe { GetVersion() };
    (version & 0xFF, version >> 8 & 0xFF) < (5, 1)
}

/// The engine.
#[derive(Default)]
pub struct Gdi {
    fonts: Vec<Option<Font>>,
    word: Word,
}

impl Font {
    fn new(faces: Vec<String>, ask: Ask) -> Font {
        if !ask.smooth {
            return Font::make(&faces, &ask, NOT_SMOOTH);
        }
        if is_old() {
            let mut font = Font::make(&faces, &ask, SMOOTH);
            font.hard = font.rasterize("O").depth == MaskDepth::A1;
            return font;
        }
        // drawn for the thirds of a pixel and made grey: with plain smoothing,
        // Segoe UI has letters of two weights in the sizes of a control
        let mut font = Font::make(&faces, &ask, CLEAR);
        if font.rasterize("O").depth == MaskDepth::A1 {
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
            // neither TMPF_VECTOR nor TMPF_TRUETYPE; HEBREW_CHARSET and ARABIC_CHARSET
            let western = tm[13] >> 24 & 6 == 0 && !matches!(tm[14] & 0xFF, 177 | 178);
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
            let mut f = Font { ask: ask.clone(), faces: names.cloned().collect(), next: None, none: None, bar: None, dc, font, bitmap, old: (old_font, old_bitmap), pixels, cell, western, margin, metrics, glyphs: Vec::new(), quick: [0; 128], steps: [-1; 128], near: Vec::new(), others: BTreeMap::new(), marked: Vec::new(), held: 0, thicken: 0, made_bold: tm[8] > 0, hard: false };
            // `tmOverhang`: a bold that is made from the regular letters. The driver of some screens of 16 colours leaves the
            // room for it and draws them as they are in an image of ours: the letter with one stem tells
            if tm[8] > 0 && tm[7] > 500 && f.rasterize("l").width == 1 {
                f.thicken = tm[8];
            }
            f.metrics.cap64 = f.rasterize("H").height * 64;
            // Unicode has no character with this number
            f.none = Some(f.rasterize("\u{FFFF}")).filter(|g| !g.bits.is_empty());
            // a place of the code page that never has a letter
            f.bar = Some(f.rasterize("\u{81}")).filter(|g| !g.bits.is_empty());
            f
        }
    }

    /// Counts a glyph that is about to be kept. A text in Chinese has thousands of letters: past [`MOST`] all that is kept
    /// goes, and what is still shown is made again. True when it went.
    fn make_room(&mut self, g: &Glyph) -> bool {
        let size = g.bits.len() + size_of::<Glyph>();
        self.held += size;
        let full = self.held > MOST && self.glyphs.len() + self.marked.len() >= 256;
        if full {
            self.forget();
            self.held = size;
        }
        full
    }

    fn forget(&mut self) {
        self.glyphs.clear();
        self.marked.clear();
        // the advances of ASCII stay: they do not change
        self.quick = [0; 128];
        self.near.clear();
        self.others.clear();
        self.held = 0;
    }

    fn glyph(&mut self, c: char) -> &Glyph {
        let at = match self.quick.get(c as usize) {
            Some(at) if *at != 0 => *at,
            None if near(c).is_none() => match self.others.get(&c) {
                Some(at) => *at,
                None => self.place(c),
            },
            _ => self.place(c),
        };
        &self.glyphs[at as usize - 1]
    }

    /// Where in `glyphs` a character is, plus one; it is drawn the first time.
    #[inline(never)]
    fn place(&mut self, c: char) -> u32 {
        let near = near(c);
        let mut at = near.and_then(|n| self.near.get(n)).copied().unwrap_or(0).into();
        if at == 0 && !c.is_ascii() {
            at = self.others.get(&c).copied().unwrap_or(0);
        }
        if at == 0 {
            let mut room = [0; 4];
            let text = &*c.encode_utf8(&mut room);
            let g = self.find(text).unwrap_or_else(|| self.rasterize(text));
            self.make_room(&g);
            self.glyphs.push(g);
            at = self.glyphs.len() as u32;
            match (near, u16::try_from(at)) {
                _ if c.is_ascii() => {
                    self.quick[c as usize] = at;
                    self.steps[c as usize] = self.glyphs[at as usize - 1].advance * 64;
                }
                (Some(n), Ok(at)) => {
                    self.near.resize(NEAR, 0);
                    self.near[n] = at;
                }
                _ => _ = self.others.insert(c, at),
            }
        }
        at
    }

    /// The advance of each byte of a text of ASCII; false when it is not.
    fn ascii(&mut self, text: &str, mut each: impl FnMut(usize, i32)) -> bool {
        for (i, b) in text.bytes().enumerate() {
            let Some(&step) = self.steps.get(usize::from(b)) else { return false };
            each(i, if step >= 0 { step } else { self.glyph(b.into()).advance * 64 });
        }
        true
    }

    /// The glyph of a letter with its marks, which is `whole`, or of a character
    /// alone.
    fn unit(&mut self, c: char, whole: &str) -> &Glyph {
        if whole.is_empty() {
            return self.glyph(c);
        }
        let at = self.marked.binary_search_by(|m| (*m.0).cmp(whole)).unwrap_or_else(|at| {
            // where no face has the marks, the letter is still to be read
            let g = self.find(whole).unwrap_or_else(|| self.glyph(c).clone());
            let at = if self.make_room(&g) { 0 } else { at };
            self.marked.insert(at, (whole.into(), g));
            at
        });
        &self.marked[at].1
    }

    /// The glyph of the first face that has it. A joined form that none has gives
    /// place to the letter itself.
    fn find(&mut self, text: &str) -> Option<Glyph> {
        self.own(text).or_else(|| self.elsewhere(text)).or_else(|| {
            let plain = uui_bidi::base_of(text)?;
            self.own(&plain).or_else(|| self.elsewhere(&plain))
        })
    }

    /// The glyph of this font, when it has one: of a text, when it has all its characters.
    fn own(&self, text: &str) -> Option<Glyph> {
        if text.chars().count() > 1 {
            let mut room = [0; 4];
            return text.chars().all(|c| self.own(c.encode_utf8(&mut room)).is_some()).then(|| {
                let g = self.rasterize(text);
                // a face may place its marks over the letters and not over their forms, as the bold Segoe UI does. A system
                // that does not shape gives another width
                let shaped = uui_bidi::to_shape(text).map(|t| self.rasterize(&t));
                shaped.filter(|s| (s.advance - g.advance).abs() <= 1.max(self.metrics.height / 16)).unwrap_or(g)
            });
        }
        if self.western && text.starts_with(uui_bidi::is_base) {
            // the system puts poor letters of another font in it: the next faces are asked first
            return None;
        }
        let g = self.rasterize(text);
        // the system says that an old bitmap font has every character of its
        // code page, also those it has no drawing for: only the drawing tells
        (text.is_ascii() || self.none.as_ref() != Some(&g) && self.bar.as_ref() != Some(&g)).then_some(g)
    }

    /// The glyph of the first of the other faces that has it.
    fn elsewhere(&mut self, text: &str) -> Option<Glyph> {
        if self.next.is_none() && !self.faces.is_empty() {
            self.next = Some(Box::new(Font::new(core::mem::take(&mut self.faces), self.ask.clone())));
        }
        let next = self.next.as_mut()?;
        next.own(text).or_else(|| next.elsewhere(text))
    }

    fn rasterize(&self, text: &str) -> Glyph {
        // a letter with few marks, which is nearly all there is, needs no memory
        let (mut few, many): (_, Vec<u16>);
        let units = text.encode_utf16().count();
        let text = if units <= 8 {
            few = [0u16; 8];
            few.iter_mut().zip(text.encode_utf16()).for_each(|(to, u)| *to = u);
            &few[..units]
        } else {
            many = text.encode_utf16().collect();
            &many[..]
        };
        let (stride, h) = self.cell;
        let mut size = [0i32; 2];
        if self.pixels.is_null() {
            return Glyph::empty(0);
        }
        // SAFETY: a text as long as told.
        unsafe { GetTextExtentPoint32W(self.dc, text.as_ptr(), text.len() as i32, &mut size) };
        let advance = match text {
            // as far as a second one goes from the first
            [one] if self.made_bold => {
                let mut two = [0i32; 2];
                // SAFETY: a text of two units.
                unsafe { GetTextExtentPoint32W(self.dc, [*one; 2].as_ptr(), 2, &mut two) };
                two[0] - size[0]
            }
            _ => size[0],
        };
        // only what this character reaches is cleared and read
        let w = (size[0].max(0) + 2 * self.margin).min(stride);
        let mut cover = vec![0u32; (w * h) as usize];
        // SAFETY: the bitmap has `stride * h` pixels, and GDI is done with them
        // before they are read, by the flush.
        unsafe {
            let pixels = |y: i32| core::slice::from_raw_parts_mut(self.pixels.add((y * stride) as usize), w as usize);
            // smoothing is not the same with black on white and white on black:
            // the average of the two
            let both = [(0x00FF_FFFF, 0), (0, 0x00FF_FFFF)];
            for (paper, ink) in both.into_iter().take(if self.hard { 1 } else { 2 }) {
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
        if self.hard {
            cover.iter_mut().for_each(|c| *c *= 2);
        }
        if self.thicken > 0 {
            thicken(&mut cover, w as usize, self.thicken as usize);
        }
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        // six numbers of up to 255: three colours, twice
        for (i, _) in cover.iter().enumerate().filter(|(_, c)| **c >= 6) {
            let (x, y) = (i as i32 % w, i as i32 / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
        }
        if x1 <= x0 {
            return Glyph::empty(advance);
        }
        let rows = || (y0..y1).map(|y| &cover[(y * w + x0) as usize..(y * w + x1) as usize]);
        let hard = rows().flatten().all(|c| *c < 6 || *c / 6 == 255);
        let bits = if hard {
            rows().flat_map(|row| row.chunks(8)).map(|eight| eight.iter().enumerate().fold(0, |byte, (i, c)| byte | u8::from(*c >= 6) << (7 - i))).collect()
        } else {
            rows().flatten().map(|c| (c / 6) as u8).collect()
        };
        Glyph { left: x0 - self.margin, top: y0 - self.metrics.ascent, width: x1 - x0, height: y1 - y0, advance, bits, depth: if hard { MaskDepth::A1 } else { MaskDepth::A8 } }
    }
}

/// Draws again each pixel `by` places to the right: the bold of a letter that has none.
fn thicken(cover: &mut [u32], width: usize, by: usize) {
    for row in cover.chunks_mut(width) {
        for x in (1..row.len()).rev() {
            row[x] = row[x.saturating_sub(by)..=x].iter().copied().max().unwrap_or(0);
        }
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

impl Gdi {
    fn font(&mut self, id: FontId) -> &mut Font {
        self.fonts[id.0 as usize].as_mut().expect("an open font")
    }
}

/// The faces after those that a theme asks for. Before Windows Vista there is no Segoe UI, and the last one is an old bitmap font
/// there, poor in the sizes it does not have.
const LAST: [&str; 4] = ["Segoe UI", "Tahoma", "Arial", "MS Shell Dlg"];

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
        let font = Some(Font::new(faces.split(',').map(str::trim).chain(LAST).map(String::from).collect(), ask));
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
        let f = self.font(font);
        if let Text::Utf8(s) = text
            && f.ascii(s, |i, step| out[i] = step)
        {
            return;
        }
        out.fill(0);
        text.each(|r, c, whole| out[r.start] = f.unit(c, whole).advance * 64);
    }

    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, dx: Option<&[i32]>, color: Rgb) {
        let word = &mut self.word;
        let f = self.fonts[font.0 as usize].as_mut().expect("an open font");
        word.at.1 = baseline - f.metrics.ascent;
        let mut at = x;
        let clip = t.clip();
        text.each(|r, c, whole| {
            let g = f.unit(c, whole);
            let (left, top) = (at + g.left, baseline + g.top);
            if left >= clip[2] || top >= clip[3] || left + g.width <= clip[0] || top + g.height <= clip[1] {
                // nothing of it would be seen
            } else if g.depth == MaskDepth::A1 && word.take(t, (left, top), g, color) {
                // it goes with the others
            } else if !g.bits.is_empty() {
                let mask = Mask { width: g.width, height: g.height, stride: g.stride(), depth: g.depth, bits: &g.bits };
                t.mask(left, top, &mask, color);
            }
            at += dx.map_or(g.advance, |d| d[r].iter().sum());
        });
        word.give(t, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bold_that_the_system_did_not_draw_is_made_here() {
        let mut two = [0, 9, 0, 0, 0, 0, 0, 7];
        thicken(&mut two, 4, 1);
        assert_eq!(two, [0, 9, 9, 0, 0, 0, 0, 7]);
    }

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
                let (wide, ansi) = (text_metrics(dc), text_metrics_a(dc));
                assert_eq!(wide[..11], ansi[..11]);
                assert_eq!((wide[13] >> 24, wide[14] & 0xFF), (ansi[13] >> 24, ansi[14] & 0xFF));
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

    /// Counts what this thread asks for.
    struct Count;
    std::thread_local!(static ASKED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
    #[global_allocator]
    static COUNT: Count = Count;
    // SAFETY: the system does it all.
    unsafe impl std::alloc::GlobalAlloc for Count {
        unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
            _ = ASKED.try_with(|n| n.set(n.get() + 1));
            unsafe { std::alloc::System.alloc(layout) }
        }
        unsafe fn dealloc(&self, at: *mut u8, layout: std::alloc::Layout) {
            unsafe { std::alloc::System.dealloc(at, layout) }
        }
        unsafe fn realloc(&self, at: *mut u8, layout: std::alloc::Layout, size: usize) -> *mut u8 {
            _ = ASKED.try_with(|n| n.set(n.get() + 1));
            unsafe { std::alloc::System.realloc(at, layout, size) }
        }
    }

    #[test]
    fn a_character_is_drawn_with_no_more_memory_than_its_pixels() {
        let f = font("Segoe UI", 16, true);
        let asked = |f: &dyn Fn() -> Vec<u8>| {
            let before = ASKED.get();
            let bits = f();
            (ASKED.get() - before, bits)
        };
        for text in ["a", "\u{1F600}", "\u{5E9}\u{5C1}\u{5B8}"] {
            let g = f.rasterize(text);
            assert!(!g.bits.is_empty());
            // what is kept grows as it is filled; besides it there is only how much each pixel is covered
            assert!(g.depth == MaskDepth::A8);
            let kept = asked(&|| g.bits.chunks(g.width as usize).flat_map(|row| row.iter().copied()).collect()).0;
            assert_eq!(asked(&|| f.rasterize(text).bits).0, kept + 1, "{text}");
        }
    }

    #[test]
    fn digits_have_the_same_weight() {
        for height in [12, 14, 16, 18] {
            let mut f = font("Segoe UI", height, true);
            // the darkest stroke across the middle: a bold digit has two pixels
            // where a thin one has one
            let mut stroke = |c| {
                let g = f.glyph(c);
                let row = |y: i32| {
                    let row = &g.bits[y as usize * g.stride()..][..g.stride()];
                    if g.depth == MaskDepth::A8 { row.iter().map(|b| i32::from(*b)).sum() } else { row.iter().map(|b| b.count_ones() as i32 * 255).sum::<i32>() }
                };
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
        // none of them needs the places of Hebrew and Arabic
        assert!(f.near.is_empty());
    }

    #[test]
    fn the_places_of_hebrew_and_arabic_are_apart() {
        let all: Vec<usize> = (0x590..0x700).chain(0xFB50..0xFC00).chain(0xFE70..0xFF00).filter_map(char::from_u32).filter_map(near).collect();
        assert_eq!(all, (0..NEAR).collect::<Vec<_>>());
        assert_eq!((near('\u{58F}'), near('\u{700}'), near('\u{FC00}'), near('\u{FE6F}')), (None, None, None, None));
    }

    #[test]
    fn a_letter_is_drawn_with_its_marks() {
        let mut f = font("Segoe UI", 32, true);
        for (letter, marks) in [('\u{FE91}', "\u{64E}"), ('\u{FEFB}', "\u{64E}\u{651}"), ('\u{5E9}', "\u{5C1}\u{5B8}")] {
            let alone = f.glyph(letter).clone();
            let whole = format!("{letter}{marks}");
            let marked = f.unit(letter, &whole).clone();
            // the marks take no room and are drawn over or under it
            assert_eq!(marked.advance, alone.advance);
            assert!(marked.height > alone.height || marked.bits.iter().filter(|b| **b > 0).count() > alone.bits.iter().filter(|b| **b > 0).count());
            // once is enough
            let made = f.marked.len();
            f.unit(letter, &whole);
            assert_eq!(f.marked.len(), made);
        }
        assert_eq!(f.near.len(), NEAR);
    }

    /// In the bold Segoe UI the marks of a form are far from it, and those of the letter are not.
    #[test]
    fn marks_are_over_a_joined_letter_as_over_the_letter() {
        for (form, text) in [("\u{FE8F}\u{64E}", "\u{628}\u{64E}"), ("\u{FE91}\u{651}\u{64B}", "\u{628}\u{651}\u{64B}\u{200D}"), ("\u{FEFB}\u{64E}", "\u{644}\u{64E}\u{627}")] {
            for face in ["Segoe UI", "Tahoma", "Arial"] {
                let mut f = Font::new(vec![face.into()], Ask { height: -26, weight: 700, italic: false, underline: false, strike: false, fixed_pitch: false, smooth: true });
                let natural = f.rasterize(text);
                assert!(f.unit(form.chars().next().unwrap(), form).clone() == natural, "{face} {form:?}");
            }
        }
    }

    /// A bitmap font without Hebrew leaves it to the next face, also where the system would draw something in it.
    #[test]
    fn hebrew_does_not_come_from_a_western_bitmap_font() {
        for (height, weight) in [(11, 400), (13, 700)] {
            let ask = Ask { height: -height, weight, italic: false, underline: false, strike: false, fixed_pitch: false, smooth: false };
            let mut f = Font::new(vec!["MS Sans Serif".into(), "Microsoft Sans Serif".into()], ask.clone());
            if !f.western {
                continue;
            }
            let mut next = Font::new(vec!["Microsoft Sans Serif".into()], ask);
            assert!(!next.western);
            for c in "\u{5D4}\u{5D2}\u{628}\u{FE91}".chars() {
                assert!(f.glyph(c).clone() == next.glyph(c).clone(), "{c:?}");
            }
            assert!(f.unit('\u{5E9}', "\u{5E9}\u{5B8}").clone() == next.unit('\u{5E9}', "\u{5E9}\u{5B8}").clone());
        }
    }

    #[test]
    fn a_form_that_no_face_has_is_the_letter() {
        let mut f = font("Segoe UI", 16, true);
        // what `find` does when both fail is seen with a font that has neither: no other face, and a drawing for what is missing
        let (form, letter) = (f.glyph('\u{FE91}').clone(), f.glyph('\u{628}').clone());
        assert!(form != letter);
        f.next = None;
        f.faces.clear();
        f.near.clear();
        f.none = Some(form);
        assert!(f.glyph('\u{FE91}').clone() == letter);
        // with a mark it goes the same way
        let marked = f.rasterize("\u{628}\u{64E}");
        assert!(f.unit('\u{FE91}', "\u{FE91}\u{64E}").clone() == marked);
        // the marks are the ones missing: the letter goes without them
        f.none = Some(f.rasterize("\u{64E}"));
        assert!(f.unit('\u{628}', "\u{628}\u{64E}").clone() == letter);
    }

    #[test]
    fn a_given_advance_is_that_of_all_its_units() {
        let mut e = Gdi::default();
        let spec = FontSpec { face: Text::Utf8("Segoe UI"), height64: -16 * 64, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smoothing: Smoothing::Gray };
        let id = e.open(&spec);
        let text = "\u{5E9}\u{5C1}\u{5DC}";
        let mut out = [9; 6];
        e.advances(id, Text::Utf8(text), &mut out);
        assert!(out[0] > 0 && out[4] > 0 && out[1..4] == [0; 3] && out[5] == 0);
        let (left, first) = (e.font(id).glyph('\u{5DC}').left, e.font(id).unit('\u{5E9}', &text[..4]).left);
        let mut seen = Places(Vec::new());
        e.draw(&mut seen, id, 100, 50, Text::Utf8(text), Some(&[10, 0, 7, 0, 5, 0]), 0);
        assert_eq!(seen.0, [100 + first, 117 + left]);
    }

    /// Those of ASCII come from a table of their own; the others, and a text that has one of them, from the glyphs.
    /// A bold that the system makes from a font of pixels was one pixel wider at each letter in Windows 95 than what the system writes.
    #[test]
    fn a_text_is_as_wide_as_the_system_makes_it() {
        for face in ["MS Sans Serif", "Tahoma"] {
            for weight in [400, 700] {
                let mut f = Font::new(vec![face.into()], Ask { height: -11, weight, italic: false, underline: false, strike: false, fixed_pitch: false, smooth: false });
                let text = "Find: All Files";
                let units: Vec<u16> = text.encode_utf16().collect();
                let mut size = [0; 2];
                // SAFETY: a text as long as told.
                unsafe { GetTextExtentPoint32W(f.dc, units.as_ptr(), units.len() as i32, &mut size) };
                let ours: i32 = text.chars().map(|c| f.glyph(c).advance).sum();
                assert!((ours - size[0]).abs() <= 1, "{face} {weight}: {ours} {}", size[0]);
            }
        }
    }

    #[test]
    fn the_advances_of_ascii_are_those_of_its_glyphs() {
        let spec = FontSpec { face: Text::Utf8("Tahoma"), height64: -13 * 64, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smoothing: Smoothing::Mono };
        let all: String = (0..128u8).map(char::from).collect();
        // each alone, all together, all again, and with another letter in the middle and at the end
        let texts = (0..128).map(|i| all[i..=i].to_string()).chain([all.clone(), all.clone(), all.replace('M', "\u{E9}\u{5E9}\u{5C1}m"), format!("{all}\u{416}"), String::new()]);
        let (mut e, mut other) = (Gdi::default(), Gdi::default());
        let (id, plain) = (e.open(&spec), other.open(&spec));
        for text in texts {
            let (mut out, mut want) = (vec![-9; text.len()], vec![0; text.len()]);
            e.advances(id, Text::Utf8(&text), &mut out);
            Text::Utf8(&text).each(|r, c, whole| want[r.start] = other.font(plain).unit(c, whole).advance * 64);
            assert_eq!(out, want, "{text:?}");
        }
    }

    #[test]
    fn the_letters_kept_have_a_limit() {
        let spec = FontSpec { face: Text::Utf8("Tahoma"), height64: -40 * 64, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smoothing: Smoothing::Gray };
        let (mut e, mut other) = (Gdi::default(), Gdi::default());
        let (id, plain) = (e.open(&spec), other.open(&spec));
        let mut most = 0;
        // letters of ASCII and of Hebrew, each kept in a table of its own, come again among the others
        let all = ('\u{400}'..'\u{500}').chain('\u{1E00}'..'\u{2000}').enumerate();
        for (i, c) in all {
            let i = i as u32;
            let (latin, hebrew) = (char::from_u32(0x41 + i % 26).unwrap(), char::from_u32(0x5D0 + i % 27).unwrap());
            for text in [c.to_string(), latin.to_string(), hebrew.to_string(), format!("{hebrew}\u{5B8}")] {
                let (mut out, mut want) = ([0; 4], [0; 4]);
                e.advances(id, Text::Utf8(&text), &mut out[..text.len()]);
                if i.is_multiple_of(16) {
                    // one that never forgot this letter
                    other.font(plain).forget();
                    other.advances(plain, Text::Utf8(&text), &mut want[..text.len()]);
                    assert_eq!(out, want, "{text:?}");
                }
            }
            let f = e.font(id);
            let held: usize = f.glyphs.iter().chain(f.marked.iter().map(|m| &m.1)).map(|g| g.bits.len() + size_of::<Glyph>()).sum();
            assert_eq!(held, f.held);
            most = most.max(held);
        }
        assert!(most <= MOST && most > MOST / 2, "{most}");
    }

    /// Where each glyph goes.
    struct Places(Vec<i32>);

    impl Target for Places {
        fn bounds(&self) -> uui_scene::Rect {
            [0, 0, 500, 100]
        }
        fn clip(&self) -> uui_scene::Rect {
            self.bounds()
        }
        fn set_clip(&mut self, _: uui_scene::Rect) {}
        fn fill(&mut self, _: uui_scene::Rect, _: Rgb) {}
        fn pattern(&mut self, _: uui_scene::Rect, _: &uui_scene::Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {}
        fn invert(&mut self, _: uui_scene::Rect) {}
        fn mask(&mut self, x: i32, _: i32, _: &Mask<'_>, _: Rgb) {
            self.0.push(x);
        }
        fn image(&mut self, _: i32, _: i32, _: &uui_scene::Image<'_>) {}
        fn gradient(&mut self, _: uui_scene::Rect, _: Rgb, _: Rgb, _: uui_scene::Axis) {}
    }
}
