// SPDX-License-Identifier: MPL-2.0

//! What a clip lets show.

use alloc::rc::Rc;
use alloc::vec::Vec;

use uui_scene::Rect;

use crate::math::times;
use crate::raster::{Run, push};

/// A rectangle of pixels and, when the clip is not one, how much of each pixel of it shows.
#[derive(Clone)]
pub(crate) struct Clip {
    pub area: Rect,
    pub shape: Option<Rc<Shape>>,
}

/// The coverage of a clip as runs, which take little for a shape of any size.
#[derive(Default)]
pub(crate) struct Shape {
    top: i32,
    /// The first and the last of the runs of each row; rows that are alike have the same.
    rows: Vec<(u32, u32)>,
    runs: Vec<Run>,
}

impl Shape {
    /// An empty one that starts at a row.
    pub fn new(top: i32) -> Shape {
        Shape { top, ..Shape::default() }
    }

    /// Adds a row below those there are; the ones in between are empty.
    pub fn add(&mut self, y: i32, row: &[Run]) {
        self.rows.resize((y - self.top) as usize, (0, 0));
        let same = self.rows.last().copied().filter(|(from, to)| self.runs[*from as usize..*to as usize] == *row);
        self.rows.push(same.unwrap_or_else(|| {
            let from = self.runs.len() as u32;
            self.runs.extend_from_slice(row);
            (from, self.runs.len() as u32)
        }));
    }

    fn row(&self, y: i32) -> &[Run] {
        let (from, to) = usize::try_from(y - self.top).ok().and_then(|y| self.rows.get(y)).copied().unwrap_or_default();
        &self.runs[from as usize..to as usize]
    }

    /// Everything in a rectangle shows whole.
    pub fn is_open(&self, r: Rect) -> bool {
        (r[1]..r[3]).all(|y| self.row(y).iter().any(|run| run.cover == 255 && run.x0 <= r[0] && run.x1 >= r[2]))
    }

    /// The part of a row that shows, in `out`.
    pub fn cut(&self, y: i32, row: &[Run], out: &mut Vec<Run>) {
        out.clear();
        let mut clip = self.row(y);
        for run in row {
            while let [first, rest @ ..] = clip {
                if first.x1 > run.x0 {
                    break;
                }
                clip = rest;
            }
            for c in clip.iter().take_while(|c| c.x0 < run.x1) {
                push(out, run.x0.max(c.x0), run.x1.min(c.x1), times(run.cover, c.cover));
            }
        }
    }

    /// The same for the coverage of pixels one by one, from `x` on.
    pub fn dim(&self, y: i32, x: i32, cover: &mut [u8]) {
        let end = x + cover.len() as i32;
        let mut done = x;
        for c in self.row(y).iter().skip_while(|c| c.x1 <= x).take_while(|c| c.x0 < end) {
            let (from, to) = (c.x0.max(x), c.x1.min(end));
            cover[(done - x) as usize..(from - x) as usize].fill(0);
            if c.cover < 255 {
                cover[(from - x) as usize..(to - x) as usize].iter_mut().for_each(|v| *v = times(*v, c.cover));
            }
            done = to;
        }
        cover[(done - x) as usize..].fill(0);
    }
}
