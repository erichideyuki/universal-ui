// SPDX-License-Identifier: MPL-2.0

//! Painting what changed a strip at a time.

use alloc::vec::Vec;

use uui_scene::shape::{intersect, is_empty};
use uui_scene::{Rect, Rgb, Target};

use crate::pixel::Pixel;
use crate::pixels::Pixels;
use crate::scene::Scene;

/// Paints rectangles of a window in a small buffer, a horizontal strip at a
/// time, and hands each strip to the host as soon as it is ready: no buffer has
/// the size of the window. One can serve all the windows of a program.
///
/// ```
/// use uui_render_soft::Bands;
/// use uui_scene::Target;
///
/// let mut bands = Bands::<u32>::new();
/// let mut screen = vec![0; 100 * 50];
/// bands.paint((100, 50), &[[10, 10, 90, 40]], 0xFFFFFF, |t| t.fill([20, 20, 30, 30], 0xFF0000), |r, pixels, stride| {
///     for (y, row) in (r[1]..r[3]).zip(pixels.chunks(stride)) {
///         let at = (y * 100 + r[0]) as usize;
///         screen[at..at + row.len()].copy_from_slice(row);
///     }
/// });
/// assert_eq!([screen[0], screen[10 * 100 + 10], screen[20 * 100 + 20]], [0, 0xFFFFFF, 0xFF0000]);
/// ```
pub struct Bands<P: Pixel = u32> {
    buffer: Vec<P>,
    /// What was below a group ([`Target::begin_group`]) in a strip.
    kept: Vec<P>,
    scene: Scene,
    rows: i32,
    bytes: usize,
}

impl<P: Pixel> Default for Bands<P> {
    fn default() -> Bands<P> {
        Bands::new()
    }
}

impl<P: Pixel> Bands<P> {
    /// Rows of a strip, at most, when nobody says another number: a scroll bar goes to the screen in one copy, for on
    /// Windows the call costs more than the pixels.
    pub const ROWS: i32 = 1024;
    /// Bytes of a strip, at most, when nobody says another number.
    pub const BYTES: usize = 64 * 1024;

    /// Bytes of the list of what is drawn kept for the next paint. A window full
    /// of images may need more for a moment; it is given back.
    const SCENE: usize = 256 * 1024;

    /// Strips of [`Bands::ROWS`] and [`Bands::BYTES`].
    pub const fn new() -> Bands<P> {
        Bands::with(Bands::<P>::ROWS, Bands::<P>::BYTES)
    }

    /// Strips of at most `rows` rows and `bytes` bytes, whichever comes first,
    /// and at least one row.
    pub const fn with(rows: i32, bytes: usize) -> Bands<P> {
        Bands { buffer: Vec::new(), kept: Vec::new(), scene: Scene::new(), rows, bytes }
    }

    /// Paints the rectangles `dirty` of a window of `size`, up to 32,767 pixels
    /// a side, over the colour `back`.
    ///
    /// `draw` draws the window, once for each rectangle and not once for each
    /// strip (what is drawn is kept as a list), with the rectangle as the clip of
    /// the target: `|t| ui.paint(t)`. `put` copies a strip to the screen: where
    /// it goes, its pixels, and how many from one row to the next.
    pub fn paint(&mut self, size: (i32, i32), dirty: &[Rect], back: Rgb, mut draw: impl FnMut(&mut dyn Target), mut put: impl FnMut(Rect, &[P], usize)) {
        let bounds = [0, 0, size.0, size.1];
        let mut groups = false;
        for r in dirty.iter().map(|r| intersect(*r, bounds)).filter(|r| !is_empty(*r)) {
            let width = (r[2] - r[0]) as usize;
            let rows = (self.bytes / (width * size_of::<P>())).min(self.rows as usize).max(1) as i32;
            let height = (r[3] - r[1]).min(rows);
            // what is in it is painted over; it never gets shorter, because to make it longer again would clear it
            let len = width * height as usize;
            if self.buffer.len() < len {
                self.buffer.resize(len, P::default());
            }
            if height == r[3] - r[1] {
                let mut target = Pixels::part(&mut self.buffer[..len], r, size).with(core::mem::take(&mut self.kept));
                target.fill(r, back);
                draw(&mut target);
                groups |= target.grouped();
                self.kept = target.done();
                put(r, &self.buffer[..len], width);
                continue;
            }
            self.scene.start(bounds, r);
            self.scene.fill(r, back);
            draw(&mut self.scene);
            groups |= self.scene.grouped();
            let (buffer, kept) = (&mut self.buffer, &mut self.kept);
            self.scene.paint(rows, |strip, paint| {
                let pixels = &mut buffer[..width * (strip[3] - strip[1]) as usize];
                let mut target = Pixels::part(pixels, strip, size).with(core::mem::take(kept));
                paint(&mut target);
                *kept = target.done();
                put(strip, pixels, width);
            });
            if self.scene.memory() > Bands::<P>::SCENE {
                self.scene = Scene::new();
            }
        }
        if !groups {
            // it was of a movement that is over
            self.kept = Vec::new();
        }
    }

    /// Memory it holds, in bytes.
    pub fn memory(&self) -> usize {
        (self.buffer.capacity() + self.kept.capacity()) * size_of::<P>() + self.scene.memory()
    }

    /// Gives the memory back; the next paint takes it again.
    pub fn release(&mut self) {
        *self = Bands::with(self.rows, self.bytes);
    }
}
