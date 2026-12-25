// SPDX-License-Identifier: MPL-2.0

//! What a window does: moves what scrolled, paints what changed and copies it to the screen.

use uui_core::{Rect, Rgb, Slide, Target, Ui, shape};
use uui_render_soft::{Bands, Pixel, Pixels, slide};
use uui_scene::{Axis, Image, Mask, Pattern8};

use crate::{area, back};

/// How a window is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A buffer of the whole window is kept: what changed is painted in it and
    /// copied.
    Whole,
    /// By strips, going through the tree once for each. Only to compare: the
    /// tree expects to paint a rectangle once.
    Walk,
    /// By strips, going through the tree once.
    Bands,
}

/// A window of pixels `P` and the screen it goes to.
pub struct Host<P: Pixel> {
    size: (i32, i32),
    way: Way,
    /// Rows and bytes of a strip.
    strip: (i32, usize),
    kept: Vec<P>,
    bands: Bands<P>,
    screen: Vec<P>,
    copied: u64,
    changed: Vec<Rect>,
    slides: Vec<Slide>,
    /// Pixels moved on the screen by the last paint.
    slid: u64,
    /// It cannot move pixels.
    pub paints: bool,
}

impl<P: Pixel> Host<P> {
    pub fn new(width: i32, height: i32, way: Way, strip: (i32, usize)) -> Host<P> {
        let len = (width * height) as usize;
        let kept = if way == Way::Whole { vec![P::default(); len] } else { Vec::new() };
        Host { size: (width, height), way, strip, kept, bands: Bands::with(strip.0, strip.1), screen: vec![P::default(); len], copied: 0, changed: Vec::new(), slides: Vec::new(), slid: 0, paints: false }
    }

    fn take(&mut self, ui: &mut Ui) {
        if self.paints {
            self.slides.clear();
            ui.take_damage_in(&mut self.changed);
        } else {
            ui.take_slides(P::TILE, &mut self.slides, &mut self.changed);
        }
    }

    pub fn present(&mut self, ui: &mut Ui) {
        let (w, h) = self.size;
        self.take(ui);
        self.slid = 0;
        for s in &self.slides {
            self.slid += area(&[s.from()]);
            slide(&mut self.screen, w as usize, s.from(), s.dx, s.dy);
            if self.way == Way::Whole {
                slide(&mut self.kept, w as usize, s.from(), s.dx, s.dy);
            }
        }
        let changed = &self.changed;
        self.copied = area(changed);
        let back = back(ui);
        let screen = &mut self.screen;
        let mut put = |r: Rect, pixels: &[P], stride: usize| {
            for (y, from) in (r[1]..r[3]).zip(pixels.chunks(stride)) {
                screen[(y * w + r[0]) as usize..(y * w + r[2]) as usize].copy_from_slice(&from[..(r[2] - r[0]) as usize]);
            }
        };
        match self.way {
            Way::Whole => {
                for &r in changed {
                    let mut t = Pixels::new(&mut self.kept, w, h);
                    t.set_clip(r);
                    t.fill(r, back);
                    ui.paint(&mut t);
                    put(r, &self.kept[(r[1] * w + r[0]) as usize..], w as usize);
                }
            }
            Way::Walk => {
                for &r in changed {
                    let width = (r[2] - r[0]) as usize;
                    let rows = (self.strip.1 / size_of::<P>() / width).clamp(1, self.strip.0 as usize);
                    for y in (r[1]..r[3]).step_by(rows) {
                        let r = [r[0], y, r[2], (y + rows as i32).min(r[3])];
                        self.kept.resize(width * (r[3] - r[1]) as usize, P::default());
                        let mut t = Pixels::part(&mut self.kept, r, self.size);
                        t.fill(r, back);
                        ui.paint(&mut t);
                        put(r, &self.kept, width);
                    }
                }
            }
            Way::Bands => self.bands.paint(self.size, changed, back, |t| ui.paint(t), put),
        }
    }

    /// Paints in a whole buffer and answers how many pixels were written, some
    /// of them many times.
    pub fn count(&mut self, ui: &mut Ui) -> u64 {
        let (w, h) = self.size;
        let mut written = 0;
        let mut all = vec![0u32; (w * h) as usize];
        self.take(ui);
        for &r in &self.changed {
            let back = back(ui);
            let mut pixels = Pixels::new(&mut all, w, h);
            pixels.set_clip(r);
            pixels.fill(r, back);
            let mut t = Counter { pixels, written: area(&[r]) };
            ui.paint(&mut t);
            written += t.written;
        }
        written
    }

    /// Memory of the screen, which a real one has in the video card.
    pub fn screen_bytes(&self) -> usize {
        size_of_val(self.screen.as_slice())
    }

    pub fn screen(&self) -> impl Iterator<Item = Rgb> {
        self.screen.iter().map(|p| p.rgb())
    }

    /// Pixels copied to the screen by the last [`Host::present`].
    pub fn copied(&self) -> u64 {
        self.copied
    }

    /// Pixels moved on the screen by it.
    pub fn slid(&self) -> u64 {
        self.slid
    }

    /// Memory of the buffers and of what is kept between paints, without the
    /// screen.
    pub fn bytes(&self) -> usize {
        self.kept.capacity() * size_of::<P>() + self.bands.memory()
    }
}

struct Counter<'a> {
    pixels: Pixels<'a>,
    written: u64,
}

impl Counter<'_> {
    fn add(&mut self, r: Rect) {
        let r = shape::intersect(r, self.pixels.clip());
        if !shape::is_empty(r) {
            self.written += area(&[r]);
        }
    }
}

impl Target for Counter<'_> {
    fn bounds(&self) -> Rect {
        self.pixels.bounds()
    }
    fn clip(&self) -> Rect {
        self.pixels.clip()
    }
    fn set_clip(&mut self, clip: Rect) {
        self.pixels.set_clip(clip);
    }
    fn fill(&mut self, r: Rect, color: Rgb) {
        self.add(r);
        self.pixels.fill(r, color);
    }
    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.add(r);
        self.pixels.pattern(r, pattern, origin, fg, bg);
    }
    fn invert(&mut self, r: Rect) {
        self.add(r);
        self.pixels.invert(r);
    }
    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.add([x, y, x + mask.width, y + mask.height]);
        self.pixels.mask(x, y, mask, color);
    }
    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.add([x, y, x + mask.width, y + mask.height]);
        self.pixels.mask_back(x, y, mask, color);
    }
    fn mirrored(&self) -> bool {
        self.pixels.mirrored()
    }
    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.add([x, y, x + image.width, y + image.height]);
        self.pixels.image(x, y, image);
    }
    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.add(r);
        self.pixels.gradient(r, from, to, axis);
    }
    fn begin_group(&mut self, r: Rect) -> bool {
        // kept once and mixed once
        self.add(r);
        self.add(r);
        self.pixels.begin_group(r)
    }
    fn end_group(&mut self, alpha: u8) {
        self.pixels.end_group(alpha);
    }
}
