// SPDX-License-Identifier: MPL-2.0

//! Text engine over FreeType, with the font files that Fontconfig finds. Each character is drawn once, and what is kept is how much of each pixel
//! it covers. One glyph per character: no shaping and no kerning; a Hebrew or Arabic letter has its marks over it, each as its font places it, and joined
//! Arabic letters come as characters of their own (`uui-bidi`). Advances are whole pixels.
//!
//! A face that a theme asks for and the system does not have gives its place to one of its kind ([`like`]), for what Fontconfig would choose is
//! often much wider.

#![cfg(unix)]
#![warn(missing_docs)]

use std::collections::HashMap;
use std::ffi::{CStr, CString, c_int, c_long, c_ulong, c_void};
use std::ptr::null_mut;

use uui_scene::{Mask, MaskDepth};
use uui_text::{FontId, FontMetrics, FontSpec, Rgb, Smoothing, Target, Text, TextEngine};

use sys::*;

mod sys;

const NO_BITMAP: i32 = 1 << 3;
/// `FT_LOAD_TARGET_LIGHT`: hinted only up and down, as the desktops do.
const LIGHT: i32 = 1 << 16;
/// `FT_LOAD_TARGET_MONO`.
const MONO: i32 = 2 << 16;

/// Those to try in the place of a face, in order: as wide as it, or nearly.
fn like(face: &str) -> &'static [&'static str] {
    match face.to_ascii_lowercase().as_str() {
        "segoe ui" | "segoe ui variable" | "segoe ui variable text" | "segoe ui variable display" | "segoe ui semibold" => &["Selawik", "Open Sans", "Noto Sans", "Ubuntu Sans", "Ubuntu", "Liberation Sans"],
        "tahoma" => &["Wine Tahoma", "DejaVu Sans Condensed", "Liberation Sans"],
        "verdana" => &["DejaVu Sans"],
        "ms sans serif" | "microsoft sans serif" | "ms shell dlg" | "helv" | "arial" | "system" => &["Liberation Sans", "Arimo", "Nimbus Sans"],
        "-apple-system" | "sf pro" | "sf pro text" | "sf pro display" | "helvetica neue" | "lucida grande" => &["Inter", "Nimbus Sans", "Liberation Sans"],
        "roboto" | "roboto flex" => &["Noto Sans", "Ubuntu Sans", "Liberation Sans"],
        "consolas" | "courier new" | "courier" | "fixedsys" | "terminal" | "lucida console" | "menlo" | "sf mono" => &["Liberation Mono", "DejaVu Sans Mono"],
        "times new roman" | "ms serif" => &["Liberation Serif", "Tinos"],
        _ => &[],
    }
}

#[derive(Clone, Default)]
struct Glyph {
    left: i32,
    /// From the baseline to its first row, downwards.
    top: i32,
    width: i32,
    height: i32,
    advance: i32,
    bits: Vec<u8>,
}

/// An open file of a font, in one size.
struct Opened {
    face: *mut Face,
    /// The file has no such letters, and they are made here.
    bold: bool,
    slant: bool,
}

impl Drop for Opened {
    fn drop(&mut self) {
        // SAFETY: opened by us, and dropped before the library.
        unsafe { FT_Done_Face(self.face) };
    }
}

/// What a font is asked for, besides its faces.
#[derive(Clone, Copy)]
struct Ask {
    height64: i32,
    weight: u16,
    italic: bool,
    fixed: bool,
    smooth: bool,
}

struct Font {
    ask: Ask,
    faces: Vec<String>,
    /// The first has the measures; the others are for what it has not, and come with the first such character.
    files: Vec<Opened>,
    /// The size of its em, in 1/64 of a pixel.
    em64: i32,
    metrics: FontMetrics,
    underline: bool,
    strike: bool,
    glyphs: HashMap<char, Glyph>,
    marked: HashMap<String, Glyph>,
}

/// Most glyphs kept for a font: a text in Chinese has thousands. Past it they are made again.
const MOST: usize = 4096;

/// The engine.
pub struct FreeType {
    library: *mut c_void,
    fonts: Vec<Option<Font>>,
}

impl Default for FreeType {
    fn default() -> FreeType {
        let mut library = null_mut();
        // SAFETY: each fills what it is given; without them there are no letters, and nothing else fails.
        unsafe {
            FcInit();
            if FT_Init_FreeType(&mut library) != 0 {
                library = null_mut();
            }
        }
        FreeType { library, fonts: Vec::new() }
    }
}

impl Drop for FreeType {
    fn drop(&mut self) {
        self.fonts.clear();
        if !self.library.is_null() {
            // SAFETY: ours, and nothing of it is open.
            unsafe { FT_Done_FreeType(self.library) };
        }
    }
}

/// What Fontconfig answers: the file, which font of it, the name of the face, and how bold and how slanted it is.
struct Found {
    file: CString,
    index: c_int,
    face: String,
    weight: c_int,
    slant: c_int,
}

/// The weight of Fontconfig for one of 1 to 1000.
fn weight_of(w: u16) -> c_int {
    const ALL: [(u16, c_int); 10] = [(0, 0), (100, 0), (200, 40), (300, 50), (400, 80), (500, 100), (600, 180), (700, 200), (800, 205), (900, 210)];
    ALL.iter().rev().find(|a| a.0 <= w.max(100)).map_or(80, |a| a.1)
}

/// The font that Fontconfig has for a name; with `has`, one with that character.
fn find(face: &str, ask: &Ask, has: Option<char>) -> Option<Found> {
    let name = CString::new(face).ok()?;
    // SAFETY: objects made and given back here; the texts of the answer are copied before it goes.
    unsafe {
        let p = FcPatternCreate();
        if !face.is_empty() {
            FcPatternAddString(p, c"family".as_ptr(), name.as_ptr());
        }
        if ask.fixed {
            FcPatternAddString(p, c"family".as_ptr(), c"monospace".as_ptr());
        } else {
            FcPatternAddString(p, c"family".as_ptr(), c"sans-serif".as_ptr());
        }
        FcPatternAddInteger(p, c"weight".as_ptr(), weight_of(ask.weight));
        FcPatternAddInteger(p, c"slant".as_ptr(), if ask.italic { 100 } else { 0 });
        FcPatternAddBool(p, c"scalable".as_ptr(), 1);
        if let Some(c) = has {
            let set = FcCharSetCreate();
            FcCharSetAddChar(set, c as u32);
            FcPatternAddCharSet(p, c"charset".as_ptr(), set);
            FcCharSetDestroy(set);
        }
        FcConfigSubstitute(null_mut(), p, 0);
        FcDefaultSubstitute(p);
        let mut result = 0;
        let m = FcFontMatch(null_mut(), p, &mut result);
        FcPatternDestroy(p);
        if m.is_null() {
            return None;
        }
        let text = |object: &CStr| {
            let mut s = null_mut();
            (FcPatternGetString(m, object.as_ptr(), 0, &mut s) == 0 && !s.is_null()).then(|| CStr::from_ptr(s).to_owned())
        };
        let number = |object: &CStr, or: c_int| {
            let mut n = or;
            if FcPatternGetInteger(m, object.as_ptr(), 0, &mut n) == 0 { n } else { or }
        };
        let found = text(c"file").map(|file| Found {
            file,
            index: number(c"index", 0),
            face: text(c"family").map(|f| f.to_string_lossy().into_owned()).unwrap_or_default(),
            weight: number(c"weight", 80),
            slant: number(c"slant", 0),
        });
        FcPatternDestroy(m);
        found
    }
}

/// The first of the faces that the system has, or one of the kind of the first that has such.
fn choose(faces: &[String], ask: &Ask) -> Option<Found> {
    let exact = |name: &str| find(name, ask, None).filter(|f| f.face.eq_ignore_ascii_case(name));
    for face in faces {
        if let Some(f) = exact(face).or_else(|| like(face).iter().find_map(|n| exact(n))) {
            return Some(f);
        }
    }
    find(faces.first().map_or("", |f| f), ask, None)
}

/// Two bytes of a table of the font, and how long it must be.
fn table(face: *mut Face, tag: &[u8; 4], at: [usize; 3]) -> Option<[i32; 3]> {
    let mut data = [0u8; 96];
    let mut len = data.len() as c_ulong;
    // SAFETY: a buffer as long as told.
    let ok = unsafe { FT_Load_Sfnt_Table(face, u32::from_be_bytes(*tag) as c_ulong, 0, data.as_mut_ptr(), &mut len) } == 0;
    ok.then(|| at.map(|i| i32::from(u16::from_be_bytes([data[i], data[i + 1]]))))
}

impl Font {
    fn new(library: *mut c_void, faces: Vec<String>, ask: Ask, underline: bool, strike: bool) -> Font {
        let mut f = Font { ask, faces, files: Vec::new(), em64: ask.height64.abs(), metrics: FontMetrics::default(), underline, strike, glyphs: HashMap::new(), marked: HashMap::new() };
        let Some(first) = choose(&f.faces, &ask).and_then(|found| Opened::new(library, &found, &ask)) else {
            let h = (ask.height64.abs() + 32) / 64;
            f.metrics = FontMetrics { height: h, ascent: h * 4 / 5, descent: h - h * 4 / 5, cap64: h * 45, average_width: h / 2, max_width: h, ..f.metrics };
            return f;
        };
        // SAFETY: the face is open.
        let face = unsafe { &*first.face };
        let em = i32::from(face.em).max(1);
        // the cell of Windows is that of these two, and the others are of all systems
        let (up, down, average) = match table(first.face, b"OS/2", [74, 76, 2]) {
            Some([up, down, average]) if up + down > 0 => (up, down, average),
            _ => (i32::from(face.ascender), -i32::from(face.descender), em / 2),
        };
        if ask.height64 > 0 {
            f.em64 = ask.height64 * em / (up + down);
        }
        if !ask.smooth {
            // letters of whole pixels are cut for whole sizes
            f.em64 = (f.em64 + 32) / 64 * 64;
        }
        let px = |v: i32| (i64::from(v) * i64::from(f.em64) / i64::from(em) + 32) as i32 / 64;
        let (ascent, descent) = (px(up), px(down));
        f.metrics = FontMetrics {
            height: ascent + descent,
            ascent,
            descent,
            internal_leading: (ascent + descent - (f.em64 + 32) / 64).max(0),
            external_leading: 0,
            average_width: px(average).max(1),
            max_width: px(face.widest.into()).max(1),
            cap64: 0,
        };
        first.size(f.em64);
        f.files.push(first);
        f.metrics.cap64 = f.rasterize(library, 'H').height * 64;
        f
    }

    /// Draws a character with the first file that has it.
    fn rasterize(&mut self, library: *mut c_void, c: char) -> Glyph {
        let n = c as c_ulong;
        // SAFETY: the faces are open.
        let has = |f: &Opened| unsafe { FT_Get_Char_Index(f.face, n) } != 0;
        let at = self.files.iter().position(has).or_else(|| {
            let found = find(self.faces.first().map_or("", |f| f), &self.ask, Some(c))?;
            let file = Opened::new(library, &found, &self.ask)?;
            file.size(self.em64);
            has(&file).then(|| self.files.push(file))?;
            Some(self.files.len() - 1)
        });
        match self.files.get(at.unwrap_or(0)) {
            Some(file) => file.draw(c, self.ask.smooth),
            None => Glyph { advance: self.metrics.average_width, ..Glyph::default() },
        }
    }

    fn glyph(&mut self, library: *mut c_void, c: char) -> &Glyph {
        if !self.glyphs.contains_key(&c) {
            let g = self.rasterize(library, c);
            if self.glyphs.len() >= MOST {
                self.glyphs.clear();
            }
            self.glyphs.insert(c, g);
        }
        &self.glyphs[&c]
    }

    /// The glyph of a letter with its marks, which is `whole`, or of a character alone.
    fn unit(&mut self, library: *mut c_void, c: char, whole: &str) -> &Glyph {
        if whole.is_empty() {
            return self.glyph(library, c);
        }
        if !self.marked.contains_key(whole) {
            let mut all = self.glyph(library, c).clone();
            for mark in whole.chars().skip(1) {
                let m = self.glyph(library, mark).clone();
                all.add(&m);
            }
            if self.marked.len() >= MOST {
                self.marked.clear();
            }
            self.marked.insert(whole.into(), all);
        }
        &self.marked[whole]
    }
}

impl Opened {
    fn new(library: *mut c_void, found: &Found, ask: &Ask) -> Option<Opened> {
        let mut face = null_mut();
        // SAFETY: a path that ends in zero; the face is closed when dropped.
        let ok = !library.is_null() && unsafe { FT_New_Face(library, found.file.as_ptr(), found.index as c_long, &mut face) } == 0;
        ok.then(|| Opened { face, bold: ask.weight >= 600 && found.weight < 150, slant: ask.italic && found.slant == 0 })
    }

    fn size(&self, em64: i32) {
        // SAFETY: the face is open.
        unsafe { FT_Set_Char_Size(self.face, em64 as c_long, em64 as c_long, 72, 72) };
    }

    fn draw(&self, c: char, smooth: bool) -> Glyph {
        // SAFETY: the face is open, its slot stays until the next glyph, and the rows are as the bitmap says.
        unsafe {
            let index = FT_Get_Char_Index(self.face, c as c_ulong);
            if FT_Load_Glyph(self.face, index, NO_BITMAP | if smooth { LIGHT } else { MONO }) != 0 {
                return Glyph::default();
            }
            let slot = (*self.face).slot;
            if self.bold {
                FT_GlyphSlot_Embolden(slot);
            }
            if self.slant {
                FT_GlyphSlot_Oblique(slot);
            }
            let advance = ((*slot).advance[0] + 32 >> 6) as i32;
            if FT_Render_Glyph(slot, if smooth { 0 } else { 2 }) != 0 {
                return Glyph { advance, ..Glyph::default() };
            }
            let b = &(*slot).bitmap;
            let (w, h) = (b.width as usize, b.rows as usize);
            let mut bits = Vec::with_capacity(w * h);
            for y in 0..h {
                let row = b.buffer.offset(y as isize * b.pitch as isize);
                if b.mode == 1 {
                    bits.extend((0..w).map(|x| if *row.add(x / 8) >> (7 - x % 8) & 1 == 1 { 255 } else { 0 }));
                } else {
                    bits.extend_from_slice(core::slice::from_raw_parts(row, w));
                }
            }
            Glyph { left: (*slot).left, top: -(*slot).top, width: w as i32, height: h as i32, advance, bits }
        }
    }
}

impl Glyph {
    /// Another one over it, after its advance and without one of its own: that is where the fonts draw the marks back from.
    fn add(&mut self, m: &Glyph) {
        if m.bits.is_empty() {
            return;
        }
        let at = self.advance + m.left - if m.advance > 0 { (self.advance + m.advance) / 2 } else { 0 };
        let (x0, y0) = (self.left.min(at), self.top.min(m.top));
        let (x1, y1) = ((self.left + self.width).max(at + m.width), (self.top + self.height).max(m.top + m.height));
        let (w, h) = (x1 - x0, y1 - y0);
        let mut bits = vec![0u8; (w * h) as usize];
        for (g, left) in [(&*self, self.left), (m, at)] {
            for y in 0..g.height {
                for x in 0..g.width {
                    let to = &mut bits[((g.top + y - y0) * w + left + x - x0) as usize];
                    *to = (*to).max(g.bits[(y * g.width + x) as usize]);
                }
            }
        }
        (self.left, self.top, self.width, self.height, self.bits) = (x0, y0, w, h, bits);
    }
}

impl TextEngine for FreeType {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        let face = match spec.face {
            Text::Utf8(s) => s.to_owned(),
            Text::Utf16(s) => String::from_utf16_lossy(s),
        };
        let faces = face.split(',').map(|f| f.trim().trim_matches(['"', '\'']).to_owned()).filter(|f| !f.is_empty()).collect();
        let ask = Ask { height64: if spec.height64 == 0 { -12 * 64 } else { spec.height64 }, weight: spec.weight, italic: spec.italic, fixed: spec.fixed_pitch, smooth: spec.smoothing == Smoothing::Gray };
        let font = Some(Font::new(self.library, faces, ask, spec.underline, spec.strike));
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
        let library = self.library;
        let Some(f) = self.fonts[font.0 as usize].as_mut() else { return };
        out.fill(0);
        text.each(|r, c, whole| out[r.start] = f.unit(library, c, whole).advance * 64);
    }

    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, dx: Option<&[i32]>, color: Rgb) {
        let library = self.library;
        let Some(f) = self.fonts[font.0 as usize].as_mut() else { return };
        let (mut at, clip) = (x, t.clip());
        text.each(|r, c, whole| {
            let g = f.unit(library, c, whole);
            let (left, top) = (at + g.left, baseline + g.top);
            if !g.bits.is_empty() && left < clip[2] && top < clip[3] && left + g.width > clip[0] && top + g.height > clip[1] {
                t.mask(left, top, &Mask { width: g.width, height: g.height, stride: g.width as usize, depth: MaskDepth::A8, bits: &g.bits }, color);
            }
            at += dx.map_or(g.advance, |d| d[r].iter().sum());
        });
        let (thick, m) = ((f.em64 / 64 / 14).max(1), f.metrics);
        if f.underline {
            t.fill([x, baseline + thick, at, baseline + 2 * thick], color);
        }
        if f.strike {
            let y = baseline - m.cap64 / 64 / 2;
            t.fill([x, y, at, y + thick], color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(face: &str, height: i32, smoothing: Smoothing) -> FontSpec<'_> {
        FontSpec { face: Text::Utf8(face), height64: height * 64, weight: 400, italic: false, underline: false, strike: false, fixed_pitch: false, smoothing }
    }

    #[test]
    fn a_text_has_measures_and_letters() {
        let mut e = FreeType::default();
        for (face, smoothing) in [("Segoe UI, Arial", Smoothing::Gray), ("MS Sans Serif", Smoothing::Mono), ("No Such Face", Smoothing::Gray)] {
            let id = e.open(&spec(face, -16, smoothing));
            let m = e.metrics(id);
            assert!(m.height >= 16 && m.height < 30 && m.ascent > m.descent && (9 * 64..14 * 64).contains(&m.cap64), "{face}: {m:?}");
            let mut out = [0; 4];
            e.advances(id, Text::Utf8("iW\u{E9}"), &mut out);
            assert!(out[1] > 2 * out[0] && out[2] > 0 && out[3] == 0, "{face}: {out:?}");
            e.close(id);
        }
    }

    #[test]
    fn a_cell_is_as_high_as_it_was_asked() {
        let mut e = FreeType::default();
        let id = e.open(&spec("Arial", 20, Smoothing::Gray));
        assert!((19..=21).contains(&e.metrics(id).height));
    }

    #[test]
    fn letters_of_whole_pixels_have_no_grey() {
        let mut e = FreeType::default();
        let id = e.open(&spec("Arial", -11, Smoothing::Mono));
        let library = e.library;
        let g = e.fonts[id.0 as usize].as_mut().unwrap().glyph(library, 'S').clone();
        assert!(!g.bits.is_empty() && g.bits.iter().all(|b| *b == 0 || *b == 255));
    }

    #[test]
    fn a_character_of_another_font_is_drawn_and_marks_take_no_room() {
        let mut e = FreeType::default();
        let id = e.open(&spec("Arial", -24, Smoothing::Gray));
        let library = e.library;
        let f = e.fonts[id.0 as usize].as_mut().unwrap();
        assert!(!f.glyph(library, '\u{4E2D}').bits.is_empty() || f.files.len() == 1);
        let alone = f.glyph(library, '\u{5D1}').clone();
        let marked = f.unit(library, '\u{5D1}', "\u{5D1}\u{5B8}").clone();
        assert_eq!(alone.advance, marked.advance);
    }
}
