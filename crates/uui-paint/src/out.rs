// SPDX-License-Identifier: MPL-2.0

//! From coverage to the operations of a target.

use alloc::vec::Vec;

use uui_scene::{Image, ImageAlpha, Mask, MaskDepth, Target};

use crate::brush::{Ink, dimmed};
use crate::math::times;
use crate::raster::Run;

/// Rows kept back, and memory for one.
#[derive(Default)]
pub(crate) struct Buffers {
    block: Vec<Run>,
    bytes: Vec<u8>,
    words: Vec<u32>,
}

/// Takes the coverage of a shape, a row at a time from the top. Rows that are alike go to the target as one rectangle for each
/// run, for most of what is drawn has straight sides.
pub(crate) struct Out<'a> {
    pub target: &'a mut dyn Target,
    pub ink: &'a Ink<'a>,
    buffers: &'a mut Buffers,
    /// The rows of `block`.
    rows: (i32, i32),
}

/// From this many pixels on a run of a row is a rectangle and not a part of a mask.
const LONG: i32 = 16;

impl<'a> Out<'a> {
    pub fn new(target: &'a mut dyn Target, ink: &'a Ink<'a>, buffers: &'a mut Buffers) -> Out<'a> {
        buffers.block.clear();
        Out { target, ink, buffers, rows: (0, 0) }
    }

    /// A row of a shape.
    pub fn row(&mut self, y: i32, row: &[Run]) {
        if let Ink::Shade(shade) = self.ink {
            let mut rest = row;
            while let Some(first) = rest.first() {
                // those that touch
                let count = 1 + rest.windows(2).take_while(|w| w[0].x1 == w[1].x0).count();
                let (group, after) = rest.split_at(count);
                let words = &mut self.buffers.words;
                words.resize((group[count - 1].x1 - first.x0) as usize, 0);
                shade.row(first.x0, y, words);
                for run in group.iter().filter(|r| r.cover < 255) {
                    words[(run.x0 - first.x0) as usize..(run.x1 - first.x0) as usize].iter_mut().for_each(|p| *p = dimmed(*p, run.cover));
                }
                picture(self.target, first.x0, y, words);
                rest = after;
            }
            return;
        }
        if self.rows.1 == y && self.buffers.block == row {
            self.rows.1 += 1;
            return;
        }
        self.end();
        self.buffers.block.extend_from_slice(row);
        self.rows = (y, y + 1);
    }

    /// The coverage of pixels one by one, from (`x`, `y`) on.
    pub fn bytes(&mut self, x: i32, y: i32, cover: &mut [u8]) {
        match self.ink {
            Ink::Solid(color, alpha) => {
                if *alpha < 255 {
                    cover.iter_mut().for_each(|c| *c = times(*c, *alpha));
                }
                mask(self.target, x, y, cover, *color);
            }
            Ink::Shade(shade) => {
                let words = &mut self.buffers.words;
                words.resize(cover.len(), 0);
                shade.row(x, y, words);
                words.iter_mut().zip(cover).for_each(|(p, c)| *p = dimmed(*p, *c));
                picture(self.target, x, y, words);
            }
        }
    }

    /// Paints what was kept back.
    pub fn end(&mut self) {
        let Ink::Solid(color, alpha) = *self.ink else { return };
        let Buffers { block, bytes, .. } = &mut *self.buffers;
        let (y0, y1) = self.rows;
        bytes.clear();
        let mut from = 0;
        for run in block.iter() {
            let cover = times(run.cover, alpha);
            let end = from + bytes.len() as i32;
            if run.x1 - run.x0 >= LONG || y1 - y0 > 1 {
                if !bytes.is_empty() {
                    mask(self.target, from, y0, bytes, color);
                    bytes.clear();
                }
                let r = [run.x0, y0, run.x1, y1];
                match cover {
                    0 => {}
                    255 => self.target.fill(r, color),
                    _ => self.target.veil(r, color, cover),
                }
                continue;
            }
            if run.x0 != end && !bytes.is_empty() {
                mask(self.target, from, y0, bytes, color);
                bytes.clear();
            }
            if bytes.is_empty() {
                from = run.x0;
            }
            bytes.resize((run.x1 - from) as usize, cover);
        }
        if !bytes.is_empty() {
            mask(self.target, from, y0, bytes, color);
        }
        block.clear();
    }
}

fn mask(target: &mut dyn Target, x: i32, y: i32, cover: &[u8], color: u32) {
    target.mask(x, y, &Mask { width: cover.len() as i32, height: 1, stride: cover.len(), depth: MaskDepth::A8, bits: cover }, color);
}

fn picture(target: &mut dyn Target, x: i32, y: i32, pixels: &[u32]) {
    target.image(x, y, &Image { width: pixels.len() as i32, height: 1, stride: pixels.len(), alpha: ImageAlpha::Premultiplied, pixels });
}
