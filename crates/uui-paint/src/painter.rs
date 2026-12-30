// SPDX-License-Identifier: MPL-2.0

//! What a program draws with.

use alloc::rc::Rc;
use alloc::vec::Vec;

use uui_scene::shape::{intersect, is_empty};
use uui_scene::{Image, Mask, MaskDepth, Target};

use crate::RectF;
use crate::brush::{Brush, Filter, Ink};
use crate::clip::{Clip, Shape};
use crate::glyph::{Cache, Face, Glyph, GlyphSource, Work};
use crate::math::{Matrix, floor, share, times};
use crate::out::Out;
use crate::path::Path;
use crate::raster::FillRule;
use crate::stroke::{Stroke, outline};

/// What [`Painter::save`] keeps.
#[derive(Clone)]
struct State {
    matrix: Matrix,
    clip: Clip,
    alpha: u8,
    smooth: bool,
}

/// Draws paths, pictures and letters on a target, inside the clip it has. What is drawn later covers what was drawn before.
///
/// It starts in the pixels of the target. In a target that is turned over for a window from right to left, what is drawn
/// goes in [`uui_scene::upright`], as `uui_surfaces::Canvas` does.
///
/// The clip of the target is as it was when the painter is gone.
pub struct Painter<'a> {
    target: &'a mut dyn Target,
    cache: &'a mut Cache,
    state: State,
    saved: Vec<State>,
    /// The clip of the target at the start.
    whole: uui_scene::Rect,
}

impl Drop for Painter<'_> {
    fn drop(&mut self) {
        self.target.set_clip(self.whole);
    }
}

impl<'a> Painter<'a> {
    /// Draws on `target`, with what `cache` has from other times.
    pub fn new(target: &'a mut dyn Target, cache: &'a mut Cache) -> Painter<'a> {
        let whole = target.clip();
        let state = State { matrix: Matrix::IDENTITY, clip: Clip { area: whole, shape: None }, alpha: 255, smooth: true };
        Painter { target, cache, state, saved: Vec::new(), whole }
    }

    /// Keeps the transform, the clip, the opacity and [`Painter::anti_alias`], for [`Painter::restore`].
    pub fn save(&mut self) {
        self.saved.push(self.state.clone());
    }

    /// Goes back to the last [`Painter::save`]; without one it does nothing.
    pub fn restore(&mut self) {
        if let Some(state) = self.saved.pop() {
            self.state = state;
            self.target.set_clip(self.state.clip.area);
        }
    }

    /// Puts a transform before the one there is: what is drawn from here on goes through `matrix` first.
    pub fn transform(&mut self, matrix: Matrix) {
        self.state.matrix = matrix.then(&self.state.matrix);
    }

    /// From the units of the drawing to the pixels of the target.
    pub fn matrix(&self) -> Matrix {
        self.state.matrix
    }

    /// The pixels of the target where something may be seen: what is out of them needs no drawing.
    pub fn area(&self) -> uui_scene::Rect {
        self.state.clip.area
    }

    /// The same in the units of the drawing: the rectangle around it. `None` when nothing is seen.
    pub fn view(&self) -> Option<RectF> {
        let r = self.state.clip.area;
        let back = self.state.matrix.inverse().filter(|_| !is_empty(r))?;
        let r = r.map(f64::from);
        let points = [(r[0], r[1]), (r[2], r[1]), (r[0], r[3]), (r[2], r[3])].map(|p| back.apply(p.0, p.1));
        let (x, y) = points[0];
        Some(points.iter().fold([x, y, x, y], |r, p| [r[0].min(p.0), r[1].min(p.1), r[2].max(p.0), r[3].max(p.1)]))
    }

    /// What is drawn from here on has this share of its opacity, from 0 to 1, each thing by itself. For one opacity of many
    /// things together there is [`Painter::group`].
    pub fn opacity(&mut self, opacity: f64) {
        self.state.alpha = times(self.state.alpha, share(opacity));
    }

    /// Without it a pixel is painted whole or not at all. Letters are always smooth.
    pub fn anti_alias(&mut self, on: bool) {
        self.state.smooth = on;
    }

    /// From here on only what is inside a rectangle shows.
    pub fn clip_rect(&mut self, rect: RectF) {
        let mut path = core::mem::take(&mut self.cache.work.path);
        path.clear();
        path.rect(rect);
        self.clip_path(&path, FillRule::NonZero);
        self.cache.work.path = path;
    }

    /// From here on only what is inside a path shows.
    pub fn clip_path(&mut self, path: &Path, rule: FillRule) {
        let Work { raster, row: cut, .. } = &mut self.cache.work;
        raster.start();
        path.outline(&self.state.matrix, raster);
        let before = self.state.clip.clone();
        let area = intersect(raster.bounds(), before.area);
        let mut clip = Clip { area: if is_empty(area) { [0; 4] } else { area }, shape: None };
        if !is_empty(area) {
            let mut shape = Shape::new(area[1]);
            raster.rows(area, rule, self.state.smooth, &mut |y, row| match &before.shape {
                None => shape.add(y, row),
                Some(before) => {
                    before.cut(y, row, cut);
                    shape.add(y, cut);
                }
            });
            // most are rectangles on whole pixels
            if !shape.is_open(area) {
                clip.shape = Some(Rc::new(shape));
            }
        }
        self.state.clip = clip;
        self.target.set_clip(area);
    }

    /// Draws all that `paint` draws as one thing with one opacity. What it changes of the transform, the clip and the
    /// opacity ends with it.
    ///
    /// Up to four, one inside the other. In a target that knows no groups, or past those, each thing has the opacity by itself.
    pub fn group(&mut self, opacity: f64, paint: impl FnOnce(&mut Painter<'a>)) {
        let alpha = times(self.state.alpha, share(opacity));
        self.save();
        let depth = self.saved.len();
        let (area, started) = (self.state.clip.area, alpha < 255 && self.target.begin_group(self.state.clip.area));
        self.state.alpha = if started { 255 } else { alpha };
        paint(self);
        self.saved.truncate(depth);
        self.restore();
        if started {
            self.target.set_clip(area);
            self.target.end_group(alpha);
        }
    }

    /// Paints what is inside a path.
    pub fn fill(&mut self, path: &Path, brush: &Brush<'_>, rule: FillRule) {
        self.cache.work.raster.start();
        path.outline(&self.state.matrix, &mut self.cache.work.raster);
        let mut table = core::mem::take(&mut self.cache.work.table);
        if let Some(ink) = Ink::new(brush, &self.state.matrix, self.state.alpha, &mut table) {
            self.paint(&ink, rule);
        }
        self.cache.work.table = table;
    }

    /// Paints a line along a path.
    pub fn stroke(&mut self, path: &Path, brush: &Brush<'_>, stroke: &Stroke<'_>) {
        let Work { raster, pen, .. } = &mut self.cache.work;
        raster.start();
        outline(path, stroke, &self.state.matrix, pen, raster, self.state.clip.area);
        let mut table = core::mem::take(&mut self.cache.work.table);
        if let Some(ink) = Ink::new(brush, &self.state.matrix, self.state.alpha, &mut table) {
            self.paint(&ink, FillRule::NonZero);
        }
        self.cache.work.table = table;
    }

    /// Paints the part `source` of a picture, in its pixels, over all of the rectangle `to`. Nothing around that part shows
    /// at its edges.
    pub fn image(&mut self, image: &Image<'_>, source: RectF, to: RectF, filter: Filter) {
        let (w, h) = (source[2] - source[0], source[3] - source[1]);
        if !(w > 0.0 && h > 0.0) {
            return;
        }
        let matrix = Matrix::fit(source, to, crate::Fit::Fill).then(&self.state.matrix);
        let span = |from: f64, to: f64, most: i32| (floor(from).clamp(0, most.into()) as i32, floor(-to).saturating_neg().clamp(0, most.into()) as i32);
        let span = (span(source[0], source[2], image.width), span(source[1], source[3], image.height));
        let Some(ink) = Ink::picture(image, &matrix, span, filter, false, self.state.alpha) else { return };
        let Work { raster, path, .. } = &mut self.cache.work;
        path.clear();
        path.rect(to);
        raster.start();
        path.outline(&self.state.matrix, raster);
        self.paint(&ink, FillRule::NonZero);
    }

    /// The shape that is in the raster.
    fn paint(&mut self, ink: &Ink<'_>, rule: FillRule) {
        let Work { raster, out, row: cut, .. } = &mut self.cache.work;
        let clip = &self.state.clip;
        let mut out = Out::new(self.target, ink, out);
        raster.rows(clip.area, rule, self.state.smooth, &mut |y, row| match &clip.shape {
            None => out.row(y, row),
            Some(shape) => {
                shape.cut(y, row, cut);
                if !cut.is_empty() {
                    out.row(y, cut);
                }
            }
        });
        out.end();
    }

    /// Paints letters of a font of `source`, with this size in the units of the drawing. A font is known by its number from
    /// one drawing to the next, so two fonts never have the same.
    ///
    /// A letter goes to the nearest quarter of a pixel across, and to the nearest whole one down unless the text is turned.
    /// A letter in many colours is many of them, one over the other.
    pub fn glyphs(&mut self, source: &dyn GlyphSource, font: u32, size: f64, brush: &Brush<'_>, glyphs: &[Glyph]) {
        let mut table = core::mem::take(&mut self.cache.work.table);
        if let Some(ink) = Ink::new(brush, &self.state.matrix, self.state.alpha, &mut table) {
            match Face::new(font, &self.state.matrix, size) {
                Some(face) => self.masks(source, face, size, &ink, glyphs),
                None => self.outlines(source, font, size, &ink, glyphs),
            }
        }
        self.cache.work.table = table;
    }

    fn masks(&mut self, source: &dyn GlyphSource, face: Face, size: f64, ink: &Ink<'_>, glyphs: &[Glyph]) {
        let number = self.cache.face(face);
        for glyph in glyphs {
            let clip = &self.state.clip;
            let at = self.state.matrix.apply(glyph.x, glyph.y);
            // so far away that none of it is seen, and it need not be drawn to know it: 32 ems of the largest
            let near = |v: f64, from: i32, to: i32| v > f64::from(from) - 8192.0 && v < f64::from(to) + 8192.0;
            if !near(at.0, clip.area[0], clip.area[2]) || !near(at.1, clip.area[1], clip.area[3]) {
                continue;
            }
            let ((x, y), place) = face.place(at);
            let (kept, bits) = self.cache.glyph(source, number, glyph.id, place);
            if kept.large {
                self.outlines(source, face.font, size, ink, core::slice::from_ref(glyph));
                continue;
            }
            let (x, y) = (x + kept.left, y + kept.top);
            let r = intersect([x, y, x + kept.width, y + kept.height], clip.area);
            if is_empty(r) {
                continue;
            }
            let shape = clip.shape.as_ref().filter(|s| !s.is_open(r));
            if let (Ink::Solid(color, 255), None) = (ink, shape) {
                let mask = Mask { width: kept.width, height: kept.height, stride: kept.width as usize, depth: MaskDepth::A8, bits };
                self.target.mask(x, y, &mask, *color);
                continue;
            }
            // out of the cache, for the memory to work in is there too
            let first = (r[1] - y) as usize * kept.width as usize;
            let len = (r[3] - r[1]) as usize * kept.width as usize;
            let mut rows = core::mem::take(&mut self.cache.work.cover);
            rows.clear();
            rows.extend_from_slice(&self.cache.glyph(source, number, glyph.id, place).1[first..first + len]);
            let mut out = Out::new(self.target, ink, &mut self.cache.work.out);
            for (y, line) in (r[1]..r[3]).zip(rows.chunks_exact_mut(kept.width as usize)) {
                let line = &mut line[(r[0] - x) as usize..(r[2] - x) as usize];
                if let Some(shape) = shape {
                    shape.dim(y, r[0], line);
                }
                out.bytes(r[0], y, line);
            }
            self.cache.work.cover = rows;
        }
    }

    /// Letters too large to keep.
    fn outlines(&mut self, source: &dyn GlyphSource, font: u32, size: f64, ink: &Ink<'_>, glyphs: &[Glyph]) {
        let scale = size / source.units_per_em(font);
        let mut path = Path::new();
        for glyph in glyphs {
            path.clear();
            source.outline(font, glyph.id, &mut path);
            self.cache.work.raster.start();
            let place = Matrix::new(scale, 0.0, 0.0, -scale, glyph.x, glyph.y).then(&self.state.matrix);
            path.outline(&place, &mut self.cache.work.raster);
            self.paint(ink, FillRule::NonZero);
        }
    }
}
