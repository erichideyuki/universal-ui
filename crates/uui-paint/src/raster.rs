// SPDX-License-Identifier: MPL-2.0

//! From lines to coverage, a row at a time.
//!
//! Each line adds, to the pixels it crosses in a row, the area it leaves at its right, with the sign of its direction; the sum
//! from the left is the coverage. That is exact for the lines as they are in 1/256 of a pixel. Where a line is in a row
//! comes from the line alone, never from the row before, so that a picture is the same whatever part of it is painted.

use alloc::vec::Vec;

use uui_scene::Rect;

use crate::math::{BITS, ONE};

/// What is inside a path that crosses itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FillRule {
    /// All that is gone around, unless as many times one way as the other.
    #[default]
    NonZero,
    /// What is gone around an odd number of times.
    EvenOdd,
}

/// Pixels `x0..x1` of a row with the same coverage, which is never 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub x0: i32,
    pub x1: i32,
    pub cover: u8,
}

/// Adds a run at the end of a row.
#[inline]
pub(crate) fn push(row: &mut Vec<Run>, x0: i32, x1: i32, cover: u8) {
    if cover == 0 || x0 >= x1 {
        return;
    }
    match row.last_mut() {
        Some(last) if last.x1 == x0 && last.cover == cover => last.x1 = x1,
        _ => row.push(Run { x0, x1, cover }),
    }
}

/// A line that goes down, and 1 or -1 for the way it was told.
#[derive(Clone, Copy)]
struct Edge {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    way: i32,
}

/// One that crosses the row.
struct Live {
    edge: Edge,
    /// Across for each step down, in 1/2^32.
    slope: i64,
    /// Where it is at the top of the row.
    x: i32,
}

impl Live {
    fn at(&self, y: i32) -> i32 {
        let e = &self.edge;
        if y == e.y1 { e.x1 } else { e.x0 + ((i64::from(y - e.y0) * self.slope) >> 32) as i32 }
    }
}

/// The full coverage of a pixel, in the sum of a row.
const FULL: i32 = 1 << (2 * BITS + 1);

/// The lines of what is being drawn, and the memory to draw it.
#[derive(Default)]
pub(crate) struct Raster {
    edges: Vec<Edge>,
    live: Vec<Live>,
    /// What is added to the coverage from each pixel on.
    sums: Vec<i32>,
    /// A bit for each pixel of `sums` that has something.
    marks: Vec<u32>,
    row: Vec<Run>,
    left: i32,
    right: i32,
}

impl Raster {
    /// Forgets the lines.
    pub fn start(&mut self) {
        self.edges.clear();
        (self.left, self.right) = (i32::MAX, i32::MIN);
    }

    /// A line, in 1/256 of a pixel. Those of a shape go around it.
    #[inline]
    pub fn edge(&mut self, a: (i32, i32), b: (i32, i32)) {
        if a.1 == b.1 {
            return;
        }
        self.left = self.left.min(a.0).min(b.0);
        self.right = self.right.max(a.0).max(b.0);
        let (a, b, way) = if a.1 < b.1 { (a, b, 1) } else { (b, a, -1) };
        self.edges.push(Edge { x0: a.0, y0: a.1, x1: b.0, y1: b.1, way });
    }

    /// The pixels it may touch.
    pub fn bounds(&self) -> Rect {
        let (top, bottom) = self.edges.iter().fold((i32::MAX, i32::MIN), |(t, b), e| (t.min(e.y0), b.max(e.y1)));
        if top > bottom {
            return [0; 4];
        }
        [self.left >> BITS, top >> BITS, (self.right + ONE - 1) >> BITS, (bottom + ONE - 1) >> BITS]
    }

    /// Calls `row` with each row of `area` that has something, from the top. Without `smooth` a pixel is covered or not.
    pub fn rows(&mut self, area: Rect, rule: FillRule, smooth: bool, row: &mut dyn FnMut(i32, &[Run])) {
        let b = self.bounds();
        let r = uui_scene::shape::intersect(b, area);
        if uui_scene::shape::is_empty(r) {
            return;
        }
        let width = (r[2] - r[0]) as usize;
        self.sums.clear();
        self.sums.resize(width + 1, 0);
        self.marks.clear();
        self.marks.resize(width / 32 + 1, 0);
        self.edges.sort_unstable_by_key(|e| e.y0);
        self.live.clear();
        let (mut next, origin) = (0, r[0] << BITS);
        for y in r[1]..r[3] {
            let (top, bottom) = (y << BITS, (y + 1) << BITS);
            while let Some(e) = self.edges.get(next).filter(|e| e.y0 < bottom) {
                next += 1;
                if e.y1 > top {
                    let slope = (i64::from(e.x1 - e.x0) << 32) / i64::from(e.y1 - e.y0);
                    let mut live = Live { edge: *e, slope, x: e.x0 };
                    if e.y0 < top {
                        live.x = live.at(top);
                    }
                    self.live.push(live);
                }
            }
            if self.live.is_empty() {
                continue;
            }
            let (sums, marks) = (&mut self.sums[..], &mut self.marks[..]);
            self.live.retain_mut(|l| {
                let (from, to) = (l.edge.y0.max(top), l.edge.y1.min(bottom));
                let x = l.at(to);
                add(sums, marks, (l.x - origin, x - origin), to - from, l.edge.way);
                l.x = x;
                l.edge.y1 > bottom
            });
            self.row.clear();
            let (mut sum, mut from) = (0i32, 0usize);
            for (i, word) in self.marks.iter_mut().enumerate() {
                let mut bits = core::mem::take(word);
                while bits != 0 {
                    let x = i * 32 + bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    push(&mut self.row, r[0] + from as i32, r[0] + x as i32, cover(sum, rule, smooth));
                    sum = sum.wrapping_add(core::mem::take(&mut self.sums[x]));
                    from = x;
                }
            }
            if from < width {
                push(&mut self.row, r[0] + from as i32, r[0] + width as i32, cover(sum, rule, smooth));
            }
            if !self.row.is_empty() {
                row(y, &self.row);
            }
        }
    }
}

/// The coverage of a sum.
#[inline]
fn cover(sum: i32, rule: FillRule, smooth: bool) -> u8 {
    let v = match rule {
        FillRule::NonZero => sum.unsigned_abs().min(FULL as u32),
        FillRule::EvenOdd => {
            let v = sum.unsigned_abs() % (2 * FULL as u32);
            v.min(2 * FULL as u32 - v)
        }
    };
    if smooth {
        ((v * 255 + FULL as u32 / 2) >> (2 * BITS + 1)) as u8
    } else if v * 2 >= FULL as u32 {
        255
    } else {
        0
    }
}

/// Adds the part of a line that is in a row: it goes from `xs.0` to `xs.1`, in 1/256 of a pixel from the first of
/// `sums`, while it goes down `high`. What is before the first pixel counts for it whole, and what is past the last, not.
#[inline]
fn add(sums: &mut [i32], marks: &mut [u32], xs: (i32, i32), high: i32, way: i32) {
    let end = (sums.len() as i32 - 1) << BITS;
    let mut put = |x: i32, v: i32| {
        if v != 0 {
            let at = x as usize;
            sums[at] = sums[at].wrapping_add(v * way);
            marks[at / 32] |= 1 << (at % 32);
        }
    };
    let (x0, x1) = if xs.0 <= xs.1 { xs } else { (xs.1, xs.0) };
    if x0 >= end {
        return;
    }
    if x1 <= 0 {
        return put(0, high * 2 * ONE);
    }
    if x0 >= 0 && (x0 >> BITS == x1 >> BITS || x1 == (x0 & !(ONE - 1)) + ONE) {
        // most of them: within a pixel
        let (cell, beside) = (x0 >> BITS, (x0 & (ONE - 1)) + x1 - (x0 & !(ONE - 1)));
        put(cell, high * (2 * ONE - beside));
        return put(cell + 1, high * beside);
    }
    // how much of the height is before a place, from the left end; the same for a place whatever is asked before
    let share = (i64::from(high) << 24) / i64::from(x1 - x0);
    let before = |x: i32| if x >= x1 { high } else { ((i64::from(x - x0) * share) >> 24) as i32 };
    let (mut x, mut done) = (x0, 0);
    if x0 < 0 {
        (x, done) = (0, before(0));
        put(0, done * 2 * ONE);
    }
    while x < x1.min(end) {
        let cell = x >> BITS;
        let next = ((cell + 1) << BITS).min(x1);
        let to = before(next);
        let beside = (x - (cell << BITS)) + (next - (cell << BITS));
        put(cell, (to - done) * (2 * ONE - beside));
        put(cell + 1, (to - done) * beside);
        (x, done) = (next, to);
    }
}
