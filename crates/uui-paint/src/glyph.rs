// SPDX-License-Identifier: MPL-2.0

//! Letters from their outlines, and the masks of those seen before.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::math::{Matrix, floor, round};
use crate::out::Buffers;
use crate::path::Path;
use crate::raster::{FillRule, Raster, Run};
use crate::stroke::Pen;

/// How much darker the edges of a letter are than what they cover, in 1/256: a pixel covered by half gets a quarter of this
/// more. Colours are mixed as they are, without a gamma; at the size of a text, thin stems that fall between two pixels
/// come out pale, and this gives some of it back. It is one number for every machine, so that a text is the same on all of them.
///
/// With 32 a page in Liberation Sans has the ink of the same page in Chrome on Windows, to 1 % (`docs/drawing.md`).
pub const TEXT_CONTRAST: u32 = 32;

/// The coverage of a letter with [`TEXT_CONTRAST`].
const CONTRAST: [u8; 256] = {
    let (mut table, mut i) = ([0; 256], 0u32);
    while i < 256 {
        table[i as usize] = (i + (i * (255 - i) * TEXT_CONTRAST + 255 * 128) / (255 * 256)) as u8;
        i += 1;
    }
    table
};

/// Where the outlines of letters come from: the fonts of the app.
pub trait GlyphSource {
    /// How many units of the outlines of a font make its size: 1,000 or 2,048 in most.
    fn units_per_em(&self, font: u32) -> f64;

    /// Adds the outline of a letter to `path`, which is empty, in units of the font with y going up. One that has none,
    /// as a space, adds nothing. It is asked once while the mask is kept.
    fn outline(&self, font: u32, glyph: u32, path: &mut Path);
}

/// A letter and the place of its origin on the line, in the units of the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    /// Its number in the font.
    pub id: u32,
    /// Its origin, across.
    pub x: f64,
    /// Its origin, down.
    pub y: f64,
}

/// A font as it is drawn: its number, and what makes its outlines pixels for one em, in 1/65536.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Face {
    pub font: u32,
    matrix: [i32; 4],
}

impl Face {
    /// `None` when it is so large that its letters are drawn as paths.
    pub fn new(font: u32, m: &Matrix, size: f64) -> Option<Face> {
        const LARGE: f64 = 256.0;
        let sides = [m.a, m.b, m.c, m.d].map(|v| v * size);
        // y goes up in a font
        sides.iter().all(|v| v.abs() <= LARGE).then(|| Face { font, matrix: [sides[0], sides[1], -sides[2], -sides[3]].map(|v| round(v * 65536.0) as i32) })
    }

    /// Its letters stand on a row of pixels.
    pub fn is_level(&self) -> bool {
        self.matrix[1] == 0
    }

    /// Where a letter is drawn: the pixel, and which of the quarters of it across and down.
    pub fn place(&self, (x, y): (f64, f64)) -> ((i32, i32), u32) {
        let quarter = |v: f64| {
            let v = round(v.clamp(-1e6, 1e6) * 4.0);
            ((v >> 2) as i32, (v & 3) as u32)
        };
        let (x, across) = quarter(x);
        let (y, down) = if self.is_level() { (floor(y.clamp(-1e6, 1e6) + 0.5) as i32, 0) } else { quarter(y) };
        ((x, y), across | down << 2)
    }
}

/// A mask, with its place from the pixel of the origin.
#[derive(Clone, Copy, Default)]
pub(crate) struct Kept {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    at: usize,
    /// It has no mask, and is drawn as a path each time.
    pub large: bool,
}

/// Masks and where they are.
#[derive(Default)]
struct Store {
    glyphs: BTreeMap<(u32, u32), Kept>,
    bytes: Vec<u8>,
}

impl Store {
    /// What a mask takes besides its pixels, more or less.
    const EACH: usize = 48;

    fn size(&self) -> usize {
        self.bytes.len() + self.glyphs.len() * Store::EACH
    }
}

/// What a [`Painter`](crate::Painter) keeps from a drawing to the next one: the masks of the letters, and memory to work in. One serves all the
/// drawings of a program; the numbers of the fonts have to mean the same in all of them.
pub struct Cache {
    /// What was used since the last time it was full, and what was used before that and not since.
    new: Store,
    old: Store,
    faces: Vec<Face>,
    limit: usize,
    made: usize,
    pub(crate) work: Work,
}

/// Memory to work in.
#[derive(Default)]
pub(crate) struct Work {
    pub raster: Raster,
    pub pen: Pen,
    pub out: Buffers,
    pub table: Vec<u32>,
    pub path: Path,
    pub row: Vec<Run>,
    pub cover: Vec<u8>,
}

impl Default for Cache {
    fn default() -> Cache {
        Cache::new()
    }
}

impl Cache {
    /// Masks of up to 1 MB: the letters of some pages in some sizes.
    pub fn new() -> Cache {
        Cache::with_limit(1 << 20)
    }

    /// Masks of up to so many bytes. The ones not seen for longest go first, half of them at a time.
    pub fn with_limit(bytes: usize) -> Cache {
        Cache { new: Store::default(), old: Store::default(), faces: Vec::new(), limit: bytes, made: 0, work: Work::default() }
    }

    /// Bytes of the masks it has.
    pub fn glyph_bytes(&self) -> usize {
        self.new.size() + self.old.size()
    }

    /// How many masks were made since it is there: what was not found.
    pub fn glyphs_made(&self) -> usize {
        self.made
    }

    /// Forgets the masks, as when a number is given to another font.
    pub fn clear(&mut self) {
        (self.new, self.old) = (Store::default(), Store::default());
        self.faces.clear();
    }

    /// The number of a face in the keys.
    pub(crate) fn face(&mut self, face: Face) -> u32 {
        // the last ones are asked for most
        if let Some(i) = self.faces.iter().rposition(|f| *f == face) {
            return i as u32;
        }
        if self.faces.len() == 1024 {
            self.clear();
        }
        self.faces.push(face);
        self.faces.len() as u32 - 1
    }

    /// The mask of a letter in one of the 16 places of a pixel.
    pub(crate) fn glyph(&mut self, source: &dyn GlyphSource, face: u32, glyph: u32, place: u32) -> (Kept, &[u8]) {
        let key = (face << 4 | place, glyph);
        let kept = match self.new.glyphs.get(&key) {
            Some(kept) => *kept,
            None => self.keep(source, key),
        };
        (kept, &self.new.bytes[kept.at..][..(kept.width * kept.height) as usize])
    }

    fn keep(&mut self, source: &dyn GlyphSource, key: (u32, u32)) -> Kept {
        let mut kept = match self.old.glyphs.get(&key) {
            Some(kept) => {
                let bits = &self.old.bytes[kept.at..][..(kept.width * kept.height) as usize];
                self.work.cover.clear();
                self.work.cover.extend_from_slice(bits);
                *kept
            }
            None => {
                self.made += 1;
                self.draw(source, key)
            }
        };
        if self.new.size() + self.work.cover.len() + Store::EACH > self.limit / 2 {
            self.old = core::mem::take(&mut self.new);
        }
        kept.at = self.new.bytes.len();
        self.new.bytes.extend_from_slice(&self.work.cover);
        self.new.glyphs.insert(key, kept);
        kept
    }

    /// Draws a mask in `work.cover`.
    fn draw(&mut self, source: &dyn GlyphSource, (place, glyph): (u32, u32)) -> Kept {
        let face = self.faces[(place >> 4) as usize];
        let Work { raster, path, cover, .. } = &mut self.work;
        path.clear();
        source.outline(face.font, glyph, path);
        let em = 65536.0 * source.units_per_em(face.font);
        let [a, b, c, d] = face.matrix.map(|v| f64::from(v) / em);
        raster.start();
        path.outline(&Matrix::new(a, b, c, d, f64::from(place & 3) / 4.0, f64::from(place >> 2 & 3) / 4.0), raster);
        // a letter is much smaller; a word in one, or an outline that goes far out of its em, takes no memory here
        const LARGE: i64 = 1 << 18;
        let r = raster.bounds();
        cover.clear();
        if i64::from(r[2] - r[0]) * i64::from(r[3] - r[1]) > LARGE {
            return Kept { large: true, ..Kept::default() };
        }
        if uui_scene::shape::is_empty(r) {
            return Kept::default();
        }
        let width = (r[2] - r[0]) as usize;
        cover.resize(width * (r[3] - r[1]) as usize, 0);
        raster.rows(r, FillRule::NonZero, true, &mut |y, row| {
            let line = &mut cover[(y - r[1]) as usize * width..][..width];
            for run in row {
                line[(run.x0 - r[0]) as usize..(run.x1 - r[0]) as usize].fill(CONTRAST[run.cover as usize]);
            }
        });
        Kept { left: r[0], top: r[1], width: r[2] - r[0], height: r[3] - r[1], at: 0, large: false }
    }
}
