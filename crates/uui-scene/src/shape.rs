// SPDX-License-Identifier: MPL-2.0

//! Shapes composed from the tier-0 operations of [`Target`]: rounded
//! rectangles, rings, thick lines, polygons, translucent fills and soft
//! shadows. Integer arithmetic only, no allocation.
//!
//! Coordinates with a `16` suffix are in sixteenths of a pixel.

use crate::{Mask, MaskDepth, Rect, Rgb, Target, mid};

/// Pixels of one opacity that [`blend_with`] paints together.
const LONG: usize = 16;

/// Pixels a coverage row holds before it is sent to the target.
const RUN: usize = 128;

/// Mixes two colours; `t` goes from 0 (`a`) to 255 (`b`).
pub const fn mix(a: Rgb, b: Rgb, t: u8) -> Rgb {
    const fn channel(a: u32, b: u32, t: u32) -> u32 {
        (a * (255 - t) + b * t + 127) / 255
    }
    let t = t as u32;
    channel(a >> 16 & 0xFF, b >> 16 & 0xFF, t) << 16
        | channel(a >> 8 & 0xFF, b >> 8 & 0xFF, t) << 8
        | channel(a & 0xFF, b & 0xFF, t)
}

/// `r` shrunk by `d` on every side (grown when `d` is negative).
pub const fn inset(r: Rect, d: i32) -> Rect {
    [r[0] + d, r[1] + d, r[2] - d, r[3] - d]
}

/// What of `r` is not between the sides of `inner`: at its left, right, top and bottom.
pub fn sides_of(r: Rect, inner: Rect) -> [Rect; 4] {
    let (x0, x1) = (inner[0].clamp(r[0], r[2]), inner[2].clamp(r[0], r[2]));
    [[r[0], r[1], x0, r[3]], [x1, r[1], r[2], r[3]], [x0, r[1], x1, inner[1].min(r[3])], [x0, inner[3].max(r[1]), x1, r[3]]]
}

/// `r` turned over, left for right, where the two edges of the whole add up to `sum`: the
/// width of a window, or `a[0] + a[2]` for what turns over inside `a`. Twice is `r` again.
pub const fn mirrored(r: Rect, sum: i32) -> Rect {
    [sum - r[2], r[1], sum - r[0], r[3]]
}

/// A rectangle of this size in the middle of `r`.
pub const fn centred(r: Rect, w: i32, h: i32) -> Rect {
    let (x, y) = (mid(r[0], r[2], w), mid(r[1], r[3], h));
    [x, y, x + w, y + h]
}

/// The largest square in the middle of `r`, no larger than `most`.
pub fn square(r: Rect, most: i32) -> Rect {
    let side = (r[2] - r[0]).min(r[3] - r[1]).min(most).max(0);
    centred(r, side, side)
}

/// Intersection of two rectangles; may be empty (right <= left).
pub fn intersect(a: Rect, b: Rect) -> Rect {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

/// True when the rectangle has no pixel.
pub const fn is_empty(r: Rect) -> bool {
    r[2] <= r[0] || r[3] <= r[1]
}

/// True when the point is inside the rectangle.
pub const fn contains(r: Rect, x: i32, y: i32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}

/// How curved borders are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Smoothing {
    /// Partial coverage on the border pixels.
    #[default]
    Smooth,
    /// Covered or not, no intermediate colour (the era mode).
    Hard,
}

/// Radii of the four corners, in pixels. Left is right, and right is left, in what is
/// drawn through a [`Mirror`](crate::Mirror).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Corners {
    /// Top left.
    pub tl: i32,
    /// Top right.
    pub tr: i32,
    /// Bottom right.
    pub br: i32,
    /// Bottom left.
    pub bl: i32,
}

impl Corners {
    /// Square corners.
    pub const NONE: Corners = Corners::all(0);
    /// A radius that always gives a pill or a circle.
    pub const FULL: Corners = Corners::all(i32::MAX);

    /// The same radius on the four corners.
    pub const fn all(r: i32) -> Corners {
        Corners { tl: r, tr: r, br: r, bl: r }
    }

    /// Rounds only the two top corners.
    pub const fn top(r: i32) -> Corners {
        Corners { tl: r, tr: r, br: 0, bl: 0 }
    }

    /// Rounds only the two bottom corners.
    pub const fn bottom(r: i32) -> Corners {
        Corners { tl: 0, tr: 0, br: r, bl: r }
    }

    /// Rounds only the two left corners.
    pub const fn left(r: i32) -> Corners {
        Corners { tl: r, tr: 0, br: 0, bl: r }
    }

    /// Rounds only the two right corners.
    pub const fn right(r: i32) -> Corners {
        Corners { tl: 0, tr: r, br: r, bl: 0 }
    }

    /// Radii of a rectangle `d` pixels inside this one.
    pub const fn inner(self, d: i32) -> Corners {
        const fn less(r: i32, d: i32) -> i32 {
            if r == i32::MAX {
                r
            } else if r > d {
                r - d
            } else {
                0
            }
        }
        Corners { tl: less(self.tl, d), tr: less(self.tr, d), br: less(self.br, d), bl: less(self.bl, d) }
    }

    /// The same with left and right changed over.
    pub const fn mirrored(self) -> Corners {
        Corners { tl: self.tr, tr: self.tl, br: self.bl, bl: self.br }
    }

    /// The squares of `r` where its corners are; empty where there is none.
    pub fn squares(self, r: Rect) -> [Rect; 4] {
        let c = self.fit(r);
        [
            [r[0], r[1], r[0] + c.tl, r[1] + c.tl],
            [r[2] - c.tr, r[1], r[2], r[1] + c.tr],
            [r[2] - c.br, r[3] - c.br, r[2], r[3]],
            [r[0], r[3] - c.bl, r[0] + c.bl, r[3]],
        ]
    }

    /// Radii limited to half of the shortest side of `r`.
    fn fit(self, r: Rect) -> Corners {
        let most = ((r[2] - r[0]).min(r[3] - r[1]) / 2).max(0);
        let f = |v: i32| v.clamp(0, most);
        Corners { tl: f(self.tl), tr: f(self.tr), br: f(self.br), bl: f(self.bl) }
    }
}

/// What fills a shape. Gradients are always vertical, over the whole
/// rectangle of the shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brush {
    /// One colour.
    Solid(Rgb),
    /// From the top colour to the bottom colour.
    Vertical(Rgb, Rgb),
    /// Two gradients, one for each half of the height (the "gloss").
    Gloss(Rgb, Rgb, Rgb, Rgb),
    /// A vertical gradient in bands of the given height.
    Banded(Rgb, Rgb, i32),
}

impl Brush {
    /// Colour of row `y` of a shape `height` rows high.
    pub fn row(self, y: i32, height: i32) -> Rgb {
        let ramp = |a, b, y: i32, h: i32| {
            if h <= 1 { a } else { mix(a, b, (y.clamp(0, h - 1) * 255 / (h - 1)) as u8) }
        };
        match self {
            Brush::Solid(c) => c,
            Brush::Vertical(a, b) => ramp(a, b, y, height),
            Brush::Gloss(a, b, c, d) => {
                let half = height / 2;
                if y < half { ramp(a, b, y, half) } else { ramp(c, d, y - half, height - half) }
            }
            Brush::Banded(a, b, band) => {
                let band = band.max(1);
                ramp(a, b, y / band, (height + band - 1) / band)
            }
        }
    }
}

/// A shape as one value, for a target that keeps it ([`Target::shape`]). The
/// functions of this module draw each of them; the fields are their parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// [`fill_round`].
    Fill(Rect, Corners, Brush, Smoothing),
    /// [`blend_round`].
    Blend(Rect, Corners, Rgb, u8, Smoothing),
    /// [`stroke_round`].
    Stroke(Rect, Corners, i32, Rgb, Smoothing),
    /// [`shadow`].
    Shadow(Rect, i32, i32, i32, u8),
    /// [`disc16`].
    Disc(i32, i32, i32, Rgb, Smoothing),
    /// [`ring16`].
    Ring(i32, i32, i32, i32, Rgb, Smoothing),
    /// [`arc16`].
    Arc((i32, i32), i32, i32, i32, i32, Rgb, Smoothing),
    /// [`sweep16`].
    Sweep((i32, i32), i32, i32, u16, i32, Rgb, Smoothing),
    /// [`line16`].
    Line((i32, i32), (i32, i32), i32, Rgb, Smoothing),
}

impl Shape {
    /// Draws it.
    pub fn draw(&self, t: &mut dyn Target) {
        match *self {
            Shape::Fill(r, corners, brush, s) => fill_round(t, r, corners, brush, s),
            Shape::Blend(r, corners, color, alpha, s) => blend_round(t, r, corners, color, alpha, s),
            Shape::Stroke(r, corners, width, color, s) => stroke_round(t, r, corners, width, color, s),
            Shape::Shadow(r, radius, blur, dy, alpha) => shadow(t, r, radius, blur, dy, alpha),
            Shape::Disc(cx, cy, r, color, s) => disc16(t, cx, cy, r, color, s),
            Shape::Ring(cx, cy, r, w, color, s) => ring16(t, cx, cy, r, w, color, s),
            Shape::Arc(centre, r, w, from, sweep, color, s) => arc16(t, centre, r, w, from, sweep, color, s),
            Shape::Sweep(centre, r, w, from, sweep, color, s) => sweep16(t, centre, r, w, from, sweep, color, s),
            Shape::Line(from, to, w, color, s) => line16(t, from, to, w, color, s),
        }
    }

    /// The same, `dx` and `dy` pixels away.
    pub fn moved(self, dx: i32, dy: i32) -> Shape {
        let rect = |r: Rect| [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy];
        let (dx16, dy16) = (dx * 16, dy * 16);
        match self {
            Shape::Fill(r, corners, brush, s) => Shape::Fill(rect(r), corners, brush, s),
            Shape::Blend(r, corners, color, alpha, s) => Shape::Blend(rect(r), corners, color, alpha, s),
            Shape::Stroke(r, corners, width, color, s) => Shape::Stroke(rect(r), corners, width, color, s),
            Shape::Shadow(r, radius, blur, down, alpha) => Shape::Shadow(rect(r), radius, blur, down, alpha),
            Shape::Disc(cx, cy, r, color, s) => Shape::Disc(cx + dx16, cy + dy16, r, color, s),
            Shape::Ring(cx, cy, r, w, color, s) => Shape::Ring(cx + dx16, cy + dy16, r, w, color, s),
            Shape::Arc((cx, cy), r, w, from, sweep, color, s) => Shape::Arc((cx + dx16, cy + dy16), r, w, from, sweep, color, s),
            Shape::Sweep((cx, cy), r, w, from, sweep, color, s) => Shape::Sweep((cx + dx16, cy + dy16), r, w, from, sweep, color, s),
            Shape::Line(a, b, w, color, s) => Shape::Line((a.0 + dx16, a.1 + dy16), (b.0 + dx16, b.1 + dy16), w, color, s),
        }
    }

    /// The same turned over, left for right, as [`mirrored`] does it with a rectangle. An arc
    /// may differ by a sample at its border.
    pub fn mirrored(self, sum: i32) -> Shape {
        let rect = |r: Rect| mirrored(r, sum);
        let point = |p: (i32, i32)| (sum * 16 - p.0, p.1);
        match self {
            Shape::Fill(r, corners, brush, s) => Shape::Fill(rect(r), corners.mirrored(), brush, s),
            Shape::Blend(r, corners, color, alpha, s) => Shape::Blend(rect(r), corners.mirrored(), color, alpha, s),
            Shape::Stroke(r, corners, width, color, s) => Shape::Stroke(rect(r), corners.mirrored(), width, color, s),
            Shape::Shadow(r, radius, blur, down, alpha) => Shape::Shadow(rect(r), radius, blur, down, alpha),
            Shape::Disc(cx, cy, r, color, s) => Shape::Disc(sum * 16 - cx, cy, r, color, s),
            Shape::Ring(cx, cy, r, w, color, s) => Shape::Ring(sum * 16 - cx, cy, r, w, color, s),
            // it goes clockwise, so it starts where it ended
            Shape::Arc(centre, r, w, from, sweep, color, s) => Shape::Arc(point(centre), r, w, -(from + sweep), sweep, color, s),
            Shape::Sweep(centre, r, w, from, sweep, color, s) => {
                let sweep = sweep.max(0);
                Shape::Sweep(point(centre), r, w, from.wrapping_add(sweep as u16).wrapping_neg(), sweep, color, s)
            }
            Shape::Line(a, b, w, color, s) => Shape::Line(point(a), point(b), w, color, s),
        }
    }

    /// A rectangle that holds all it paints.
    pub fn bounds(&self) -> Rect {
        match *self {
            Shape::Fill(r, ..) | Shape::Blend(r, ..) | Shape::Stroke(r, ..) => r,
            Shape::Shadow(r, _, blur, dy, _) => inset([r[0], r[1] + dy, r[2], r[3] + dy], -blur),
            Shape::Disc(cx, cy, r, ..) => around(cx - r, cy - r, cx + r, cy + r),
            Shape::Ring(cx, cy, r, w, ..) | Shape::Arc((cx, cy), r, w, ..) | Shape::Sweep((cx, cy), r, w, ..) => {
                let r = r + w / 2;
                around(cx - r, cy - r, cx + r, cy + r)
            }
            Shape::Line(a, b, w, ..) => around(a.0.min(b.0) - w / 2, a.1.min(b.1) - w / 2, a.0.max(b.0) + w / 2, a.1.max(b.1) + w / 2),
        }
    }
}

/// Coverage row under construction, sent to the target in runs.
struct Run {
    x: i32,
    y: i32,
    len: usize,
    cover: [u8; RUN],
}

impl Run {
    fn new(x: i32, y: i32) -> Run {
        Run { x, y, len: 0, cover: [0; RUN] }
    }

    fn push(&mut self, t: &mut dyn Target, c: u8, color: Rgb) {
        self.cover[self.len] = c;
        self.len += 1;
        if self.len == RUN {
            self.flush(t, color);
        }
    }

    fn flush(&mut self, t: &mut dyn Target, color: Rgb) {
        if self.cover[..self.len].iter().any(|c| *c != 0) {
            let mask = Mask { width: self.len as i32, height: 1, stride: self.len, depth: MaskDepth::A8, bits: &self.cover[..self.len] };
            t.mask(self.x, self.y, &mask, color);
        }
        self.x += self.len as i32;
        self.len = 0;
    }
}

/// Paints `color` over `r` with opacity `alpha` (state layers, scrims).
pub fn blend(t: &mut dyn Target, r: Rect, color: Rgb, alpha: u8) {
    blend_round(t, r, Corners::NONE, color, alpha, Smoothing::Smooth);
}

/// Coverage of 16 samples as 0 to 255.
const fn level(n: u32, s: Smoothing) -> u8 {
    match s {
        Smoothing::Smooth => (n * 255 / 16) as u8,
        Smoothing::Hard => if n >= 8 { 255 } else { 0 },
    }
}

/// Number of the 16 samples of a pixel that `inside` accepts.
fn samples(x: i32, y: i32, inside: impl Fn(i32, i32) -> bool) -> u32 {
    let mut n = 0;
    for sy in [2, 6, 10, 14] {
        for sx in [2, 6, 10, 14] {
            n += u32::from(inside(x * 16 + sx, y * 16 + sy));
        }
    }
    n
}

/// Where the four lines of samples of a row of pixels cross a quarter of circle
/// with its centre at the corner of a pixel: how far from the centre, in
/// sixteenths, or -1 when the line passes outside.
#[derive(Clone, Copy)]
struct Quarter([i32; 4]);

impl Quarter {
    /// `away` rows from the centre, 0 for the one that touches it; `near` is the
    /// one of a row beside it.
    fn new(radius: i32, away: i32, near: Quarter) -> Quarter {
        let mut last = near.0[0];
        Quarter([2, 6, 10, 14].map(|s| {
            last = half_chord(radius * 16 * radius * 16, away * 16 + s, last);
            last
        }))
    }

    /// Samples inside, of the pixel `away` columns from the centre.
    fn count(&self, away: i32) -> u32 {
        self.0.iter().map(|e| upto(e - away * 16)).sum::<i32>() as u32
    }

    /// Pixels from the centre on that are all inside, and those that have
    /// some of them inside.
    fn reach(&self) -> (i32, i32) {
        let [a, b, c, d] = self.0;
        ((a.min(b).min(c).min(d) - 14).div_euclid(16) + 1, (a.max(b).max(c).max(d) - 2).div_euclid(16) + 1)
    }
}

/// Half of what a horizontal line `away` from the centre crosses of a circle,
/// given the square of its radius; -1 when it does not cross it. `near` is the
/// answer for a line beside it, or -1: a few steps from there cost less than a
/// square root.
fn half_chord(square: i32, away: i32, near: i32) -> i32 {
    let left = square - away * away;
    if left < 0 {
        return -1;
    }
    if near <= 0 {
        return isqrt(left as u32) as i32;
    }
    let mut e = near;
    while e * e > left {
        e -= 1;
    }
    while (e + 1) * (e + 1) <= left {
        e += 1;
    }
    e
}

/// How many of the samples of a pixel, at 2, 6, 10 and 14, are not after `v`.
const fn upto(v: i32) -> i32 {
    let n = (v + 2) >> 2;
    if n < 0 { 0 } else if n > 4 { 4 } else { n }
}

/// One side of a row of a rounded rectangle. Columns count from the centre of
/// the corner to the outside.
#[derive(Clone, Copy)]
struct Side {
    radius: i32,
    arc: Quarter,
    /// Columns all covered, and those that have some coverage.
    full: i32,
    some: i32,
}

/// A row of pixels of a rounded rectangle.
struct Row {
    /// Columns of the centres of the corners.
    centres: (i32, i32),
    sides: [Side; 2],
    smoothing: Smoothing,
}

impl Row {
    /// `c` must be already limited to `r`, and `y` inside it. `near` is a row
    /// beside this one.
    fn new(r: Rect, c: Corners, y: i32, smoothing: Smoothing, near: Option<&Row>) -> Row {
        let side = |i: usize, top: i32, bottom: i32| {
            let (radius, away) = if y < r[1] + top {
                (top, r[1] + top - 1 - y)
            } else if y >= r[3] - bottom {
                (bottom, y - (r[3] - bottom))
            } else {
                return Side { radius: 0, arc: Quarter([-1; 4]), full: 0, some: 0 };
            };
            let arc = Quarter::new(radius, away, near.map_or(Quarter([-1; 4]), |n| n.sides[i].arc));
            let (mut full, mut some) = arc.reach();
            if smoothing == Smoothing::Hard {
                while full < some && level(arc.count(full), smoothing) != 0 {
                    full += 1;
                }
                some = full;
            }
            Side { radius, arc, full, some }
        };
        let left = side(0, c.tl, c.bl);
        let right = if (c.tl, c.bl) == (c.tr, c.br) { left } else { side(1, c.tr, c.br) };
        Row { centres: (r[0] + left.radius, r[2] - right.radius), sides: [left, right], smoothing }
    }

    /// Columns all covered.
    fn full(&self) -> (i32, i32) {
        (self.centres.0 - self.sides[0].full, self.centres.1 + self.sides[1].full)
    }

    /// Columns with some coverage.
    fn some(&self) -> (i32, i32) {
        (self.centres.0 - self.sides[0].some, self.centres.1 + self.sides[1].some)
    }

    /// Coverage of a column.
    fn at(&self, x: i32) -> u8 {
        let (side, away) = if x < self.centres.0 { (&self.sides[0], self.centres.0 - 1 - x) } else if x >= self.centres.1 { (&self.sides[1], x - self.centres.1) } else { return 255 };
        if away < side.full {
            255
        } else if away >= side.some {
            0
        } else {
            level(side.arc.count(away), self.smoothing)
        }
    }
}

/// Rows from `y` to `end` with no corner.
fn straight_rows(r: Rect, c: Corners, y: i32, end: i32) -> i32 {
    if y < r[1] + c.tl.max(c.tr) { 0 } else { (end.min(r[3] - c.bl.max(c.br)) - y).max(0) }
}

/// Fills a rounded rectangle.
pub fn fill_round(t: &mut dyn Target, r: Rect, corners: Corners, brush: Brush, s: Smoothing) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) {
        return;
    }
    if t.shape(&Shape::Fill(r, corners, brush, s)) {
        return;
    }
    let c = corners.fit(r);
    let (height, mut y) = (r[3] - r[1], clip[1]);
    let mut last = None;
    while y < clip[3] {
        let color = brush.row(y - r[1], height);
        let straight = straight_rows(r, c, y, clip[3]);
        if straight > 0 {
            // rows with the same colour and no corner go in one fill
            let end = match brush {
                Brush::Solid(_) => y + straight,
                _ => (y + 1..y + straight).find(|y| brush.row(y - r[1], height) != color).unwrap_or(y + straight),
            };
            t.fill([r[0], y, r[2], end], color);
            y = end;
            continue;
        }
        let row = Row::new(r, c, y, s, last.as_ref());
        let ((x0, x1), (from, to)) = (row.full(), row.some());
        t.fill([x0, y, x1, y + 1], color);
        for (from, to) in [(from, x0), (x1, to)] {
            edge(t, (from.max(clip[0]), to.min(clip[2])), y, color, |x| row.at(x));
        }
        last = Some(row);
        y += 1;
    }
}

/// A run of pixels of row `y`, with the coverage `cover` gives.
fn edge(t: &mut dyn Target, (from, to): (i32, i32), y: i32, color: Rgb, cover: impl Fn(i32) -> u8) {
    let mut run = Run::new(from, y);
    for x in from..to {
        run.push(t, cover(x), color);
    }
    run.flush(t, color);
}

/// `of` as much as `alpha`.
const fn part(of: u8, alpha: u8) -> u8 {
    ((of as u32 * alpha as u32 + 127) / 255) as u8
}

/// Fills a rounded rectangle with a translucent colour.
pub fn blend_round(t: &mut dyn Target, r: Rect, corners: Corners, color: Rgb, alpha: u8, s: Smoothing) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) || alpha == 0 {
        return;
    }
    if t.shape(&Shape::Blend(r, corners, color, alpha, s)) {
        return;
    }
    let c = corners.fit(r);
    let (mut y, mut last) = (clip[1], None);
    while y < clip[3] {
        // the rows without a corner go together
        let straight = straight_rows(r, c, y, clip[3]);
        if straight > 0 {
            t.veil([r[0], y, r[2], y + straight], color, alpha);
            y += straight;
            continue;
        }
        let row = Row::new(r, c, y, s, last.as_ref());
        let ((x0, x1), (from, to)) = (row.full(), row.some());
        t.veil([x0, y, x1, y + 1], color, alpha);
        for (from, to) in [(from, x0), (x1, to)] {
            edge(t, (from.max(clip[0]), to.min(clip[2])), y, color, |x| part(row.at(x), alpha));
        }
        last = Some(row);
        y += 1;
    }
}

/// Fills a rounded rectangle with a colour whose opacity is not the same
/// everywhere: `alpha` gets a column, a row and the pixels from there on.
pub fn blend_with(t: &mut dyn Target, r: Rect, corners: Corners, color: Rgb, s: Smoothing, alpha: &mut dyn FnMut(i32, i32, &mut [u8])) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) {
        return;
    }
    let (c, mut last) = (corners.fit(r), None);
    for y in clip[1]..clip[3] {
        let row = Row::new(r, c, y, s, last.as_ref());
        let ((x0, x1), (from, to)) = (row.full(), row.some());
        let (mut x, to) = (from.max(clip[0]), to.min(clip[2]));
        while x < to {
            let mut cover = [0; RUN];
            let n = (to - x).min(RUN as i32);
            let cover = &mut cover[..n as usize];
            alpha(x, y, cover);
            if x < x0 || x + n > x1 {
                for (c, x) in cover.iter_mut().zip(x..) {
                    *c = part(*c, row.at(x));
                }
            }
            // long runs of one opacity cost less as a veil
            let mut at = 0;
            while at < cover.len() {
                let same = |from: usize| cover[from..].iter().take_while(|c| **c == cover[from]).count();
                let run = same(at);
                let end = if run >= LONG {
                    if cover[at] != 0 {
                        t.veil([x + at as i32, y, x + (at + run) as i32, y + 1], color, cover[at]);
                    }
                    at + run
                } else {
                    let mut end = at + run;
                    while end < cover.len() {
                        match same(end) {
                            run if run >= LONG => break,
                            run => end += run,
                        }
                    }
                    let bits = &cover[at..end];
                    t.mask(x + at as i32, y, &Mask { width: bits.len() as i32, height: 1, stride: bits.len(), depth: MaskDepth::A8, bits }, color);
                    end
                };
                at = end;
            }
            x += n;
        }
        last = Some(row);
    }
}

/// Draws the border of a rounded rectangle, `width` pixels thick, inside `r`.
pub fn stroke_round(t: &mut dyn Target, r: Rect, corners: Corners, width: i32, color: Rgb, s: Smoothing) {
    blend_stroke(t, r, corners, width, color, 255, s);
}

/// The same with an opacity.
pub fn blend_stroke(t: &mut dyn Target, r: Rect, corners: Corners, width: i32, color: Rgb, alpha: u8, s: Smoothing) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) || width <= 0 || alpha == 0 {
        return;
    }
    let solid = alpha == 255;
    let c = corners.fit(r);
    let inner = inset(r, width);
    if is_empty(inner) {
        if solid {
            fill_round(t, r, corners, Brush::Solid(color), s);
        } else {
            blend_round(t, r, corners, color, alpha, s);
        }
        return;
    }
    if solid && t.shape(&Shape::Stroke(r, corners, width, color, s)) {
        return;
    }
    let ci = c.inner(width).fit(inner);
    let left = c.tl.max(c.bl).max(width);
    let right = c.tr.max(c.br).max(width);
    let top = c.tl.max(c.tr).max(width);
    let bottom = c.bl.max(c.br).max(width);
    // straight sides
    for side in [
        [r[0] + left, r[1], r[2] - right, r[1] + width],
        [r[0] + left, r[3] - width, r[2] - right, r[3]],
        [r[0], r[1] + top, r[0] + width, r[3] - bottom],
        [r[2] - width, r[1] + top, r[2], r[3] - bottom],
    ] {
        if solid {
            t.fill(side, color);
        } else {
            t.veil(side, color, alpha);
        }
    }
    // the rows of the corners, without what the sides painted
    let (xl, xr) = (r[0] + left, (r[2] - right).max(r[0] + left));
    let (yt, yb) = (r[1] + top, (r[3] - bottom).max(r[1] + top));
    let (mut last, mut last_within) = (None, None);
    for y in (clip[1]..yt.min(clip[3])).chain(yb.max(clip[1])..clip[3]) {
        let out = Row::new(r, c, y, s, last.as_ref());
        let within = (y >= inner[1] && y < inner[3]).then(|| Row::new(inner, ci, y, s, last_within.as_ref()));
        let ring = |x| out.at(x).saturating_sub(within.as_ref().filter(|_| x >= inner[0] && x < inner[2]).map_or(0, |i| i.at(x)));
        // up to where the hole is whole
        let (hole, some) = (within.as_ref().map_or((xl, xr), Row::full), out.some());
        for (from, to) in [(some.0.max(r[0]), hole.0.min(xl)), (hole.1.max(xr), some.1.min(r[2]))] {
            edge(t, (from.max(clip[0]), to.min(clip[2])), y, color, |x| part(ring(x), alpha));
        }
        (last, last_within) = (Some(out), within);
    }
}

/// A soft shadow around `r`, to be painted before the surface that casts it:
/// `blur` is how far it spreads and `alpha` its opacity at the border.
pub fn shadow(t: &mut dyn Target, r: Rect, radius: i32, blur: i32, dy: i32, alpha: u8) {
    if blur <= 0 || alpha == 0 || r[2] < r[0] || r[3] < r[1] {
        return;
    }
    if t.shape(&Shape::Shadow(r, radius, blur, dy, alpha)) {
        return;
    }
    let r = [r[0], r[1] + dy, r[2], r[3] + dy];
    let clip = intersect(inset(r, -blur), t.clip());
    let rad = Corners::all(radius).fit(r).tl;
    let core = inset(r, rad);
    let far = blur * 16;
    // opacity of a pixel at a distance from the core, in 1/16 pixel
    let fade = |d: i32| {
        let left = (far - (d - rad * 16).max(0)).max(0) as u32;
        // quadratic falloff
        let (square, all) = (left * left, (far * far) as u32);
        if blur < 256 { (square * u32::from(alpha) / all) as u8 } else { (u64::from(square) * u64::from(alpha) / u64::from(all)) as u8 }
    };
    // the same some columns and rows away; most pixels are straight above, below or beside it
    let opacity = |dx: i32, dy: i32| {
        let (dx, dy) = (dx * 16, dy * 16);
        fade(if dx == 0 || dy == 0 { dx + dy } else { isqrt((dx * dx + dy * dy) as u32) as i32 })
    };
    // the two sides of a row are the same, and so are the rows beside the core
    let (mut side, mut known) = ([0; RUN], None);
    for y in clip[1]..clip[3] {
        let away = (core[1] - y).max(y + 1 - core[3]).max(0);
        if known != Some(away) {
            known = Some(away);
            // the root goes on from the column before: a few steps cost less than another
            let mut d = away * 16;
            for (column, a) in (1..=rad + blur).zip(&mut side) {
                let square = (column * column + away * away) * 256;
                while (d + 1) * (d + 1) <= square {
                    d += 1;
                }
                *a = fade(d);
            }
        }
        let at = |column: i32| side.get(column as usize - 1).copied().unwrap_or_else(|| opacity(column, away));
        edge(t, (clip[0], clip[2].min(core[0])), y, 0, |x| at(core[0] - x));
        t.veil([core[0], y, core[2], y + 1], 0, opacity(0, away));
        edge(t, (clip[0].max(core[2]), clip[2]), y, 0, |x| at(x + 1 - core[2]));
    }
}

/// Integer square root, rounded down.
pub const fn isqrt(v: u32) -> u32 {
    v.isqrt()
}

/// A pixel is all on one side of a border when its centre is farther than this
/// from it: half the diagonal of a pixel, in sixteenths, rounded up. Only the
/// pixels near a border are sampled; it is what keeps icons cheap on old
/// machines (from our `poc/janela/src/vector.rs`).
const REACH: i32 = 12;

/// Paints the pixels of `area` (in pixels) whose samples `inside` accepts.
/// `quick` answers for a whole pixel from its centre: all in, all out, or
/// `None` when it must be sampled.
fn sampled(t: &mut dyn Target, area: Rect, color: Rgb, s: Smoothing, quick: impl Fn(i32, i32) -> Option<bool>, inside: impl Fn(i32, i32) -> bool) {
    let clip = intersect(area, t.clip());
    for y in clip[1]..clip[3] {
        let mut run = Run::new(clip[0], y);
        for x in clip[0]..clip[2] {
            let c = match quick(x * 16 + 8, y * 16 + 8) {
                Some(all) => u8::from(all) * 255,
                None => level(samples(x, y, &inside), s),
            };
            run.push(t, c, color);
        }
        run.flush(t, color);
    }
}

/// Smallest pixel rectangle around a box given in sixteenths.
const fn around(x0: i32, y0: i32, x1: i32, y1: i32) -> Rect {
    [x0 >> 4, y0 >> 4, (x1 >> 4) + 1, (y1 >> 4) + 1]
}

/// Quick test of a ring between two radii (a disc when `inner` is 0).
fn circle(cx: i32, cy: i32, inner: i32, outer: i32) -> impl Fn(i32, i32) -> Option<bool> {
    let square = |v: i32| v.max(0) * v.max(0);
    move |x, y| {
        let d = (x - cx) * (x - cx) + (y - cy) * (y - cy);
        if d >= square(outer + REACH) || (inner > REACH && d <= square(inner - REACH)) {
            Some(false)
        } else if d <= square(outer - REACH) && outer > REACH && (inner == 0 || d >= square(inner + REACH)) {
            Some(true)
        } else {
            None
        }
    }
}

/// Paints what is between two columns of samples on each line of samples: `line`
/// answers with the first and the last inside, in sixteenths, and the first and
/// the last of a hole in it. The first is after the last when there is none.
fn spans(t: &mut dyn Target, area: Rect, color: Rgb, s: Smoothing, mut line: impl FnMut(i32) -> [(i32, i32); 2]) {
    let clip = intersect(area, t.clip());
    for y in clip[1]..clip[3] {
        let lines = [2, 6, 10, 14].map(|sy| line(y * 16 + sy));
        let some = lines.iter().map(|l| l[0]).filter(|l| l.0 <= l.1);
        let Some((from, to)) = some.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))) else { continue };
        // the pixels with a sample between the two
        let (from, to) = (((from + 1) >> 4).max(clip[0]), (((to - 2) >> 4) + 1).min(clip[2]));
        // those with all of them, where no line has a hole
        let enter = lines.iter().map(|l| if l[0].0 <= l[0].1 && l[1].0 > l[1].1 { l[0].0 } else { i32::MAX }).max().unwrap_or(i32::MAX);
        let leave = lines.iter().map(|l| l[0].1).min().unwrap_or(0);
        let (mut x0, mut x1) = (to, to);
        if enter < leave {
            let all = (((enter + 13) >> 4).max(from), (((leave - 14) >> 4) + 1).min(to));
            if all.0 < all.1 {
                (x0, x1) = all;
            }
        }
        let cover = |x: i32| {
            let count = |(from, to): (i32, i32)| if from > to { 0 } else { upto(to - x * 16) - upto(from - 1 - x * 16) };
            level(lines.iter().map(|[all, hole]| count(*all) - count(*hole)).sum::<i32>() as u32, s)
        };
        edge(t, (from, x0), y, color, cover);
        if x0 < x1 {
            t.fill([x0, y, x1, y + 1], color);
        }
        edge(t, (x1, to), y, color, cover);
    }
}

/// No sample.
const EMPTY: (i32, i32) = (0, -1);

/// The columns of a circle on a line of samples, given the square of its radius.
/// `last` is what it was for the line before.
fn chord((cx, cy): (i32, i32), square: i32, y: i32, last: &mut i32) -> (i32, i32) {
    *last = half_chord(square, y - cy, *last);
    if *last < 0 { EMPTY } else { (cx - *last, cx + *last) }
}

/// A disc.
pub fn disc16(t: &mut dyn Target, cx: i32, cy: i32, r: i32, color: Rgb, s: Smoothing) {
    if t.shape(&Shape::Disc(cx, cy, r, color, s)) {
        return;
    }
    let mut last = -1;
    spans(t, around(cx - r, cy - r, cx + r, cy + r), color, s, |y| [chord((cx, cy), r * r, y, &mut last), EMPTY]);
}

/// A circle outline of radius `r` (to the middle of the stroke), `w` thick.
pub fn ring16(t: &mut dyn Target, cx: i32, cy: i32, r: i32, w: i32, color: Rgb, s: Smoothing) {
    if t.shape(&Shape::Ring(cx, cy, r, w, color, s)) {
        return;
    }
    let (outer, inner) = (r + w / 2, (r - w / 2).max(0));
    let (mut last, mut last_hole) = (-1, -1);
    spans(t, around(cx - outer, cy - outer, cx + outer, cy + outer), color, s, |y| {
        // the border of the hole belongs to the ring
        [chord((cx, cy), outer * outer, y, &mut last), chord((cx, cy), inner * inner - 1, y, &mut last_hole)]
    });
}

/// Part of a circle outline, for circular progress: starts at the top and goes
/// clockwise. `from` and `sweep` are in 1/256 of a turn.
#[allow(clippy::too_many_arguments)]
pub fn arc16(t: &mut dyn Target, centre: (i32, i32), r: i32, w: i32, from: i32, sweep: i32, color: Rgb, s: Smoothing) {
    if t.shape(&Shape::Arc(centre, r, w, from, sweep, color, s)) {
        return;
    }
    let (cx, cy) = centre;
    let (outer, inner) = (r + w / 2, (r - w / 2).max(0));
    let ring = circle(cx, cy, inner, outer);
    sampled(t, around(cx - outer, cy - outer, cx + outer, cy + outer), color, s, move |x, y| ring(x, y).filter(|all| !all), |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        let d = dx * dx + dy * dy;
        d <= outer * outer && d >= inner * inner && (turn(dx, dy) - from).rem_euclid(256) < sweep
    });
}

/// Sines of the first quarter of a turn in 64 steps, in 1/4096.
const SINES: [i32; 65] = [
    0, 101, 201, 301, 401, 501, 601, 700, 799, 897, 995, 1092, 1189,
    1285, 1380, 1474, 1567, 1660, 1751, 1842, 1931, 2019, 2106, 2191, 2276, 2359,
    2440, 2520, 2598, 2675, 2751, 2824, 2896, 2967, 3035, 3102, 3166, 3229, 3290,
    3349, 3406, 3461, 3513, 3564, 3612, 3659, 3703, 3745, 3784, 3822, 3857, 3889,
    3920, 3948, 3973, 3996, 4017, 4036, 4052, 4065, 4076, 4085, 4091, 4095, 4096,
];

/// The point at distance `r` in a direction, in 1/65536 of a turn clockwise from
/// the top: `r` times the sine and minus the cosine.
pub fn towards(turn: u16, r: i32) -> (i32, i32) {
    // a sine from 0 to 65536 of a quarter
    let sine = |v: i32| {
        let (i, part) = ((v >> 8) as usize, v & 255);
        SINES[i] * 256 + (SINES[(i + 1).min(64)] - SINES[i]) * part
    };
    let (quarter, v) = (turn >> 14, i32::from(turn & 0x3FFF));
    let of = |v: i32| ((i64::from(r) * i64::from(sine(v)) + (1 << 19)) >> 20) as i32;
    let (a, b) = (of(v), of(0x4000 - v));
    [(a, -b), (b, a), (-a, b), (-b, -a)][quarter as usize]
}

/// Part of a circle outline with round ends, for what moves: like [`arc16`],
/// with `from` and `sweep` in 1/65536 of a turn and the angles exact.
#[allow(clippy::too_many_arguments)]
pub fn sweep16(t: &mut dyn Target, centre: (i32, i32), r: i32, w: i32, from: u16, sweep: i32, color: Rgb, s: Smoothing) {
    if sweep >= 1 << 16 {
        return ring16(t, centre.0, centre.1, r, w, color, s);
    }
    if t.shape(&Shape::Sweep(centre, r, w, from, sweep, color, s)) {
        return;
    }
    let ((cx, cy), sweep) = (centre, sweep.max(0));
    let (outer, inner, end) = (r + w / 2, (r - w / 2).max(0), from.wrapping_add(sweep as u16));
    let (a, b) = (towards(from, 4096), towards(end, 4096));
    let ends = [towards(from, r), towards(end, r)].map(|e| (cx + e.0, cy + e.1));
    let (mut last, mut last_hole, mut last_end) = (-1, -1, [-1; 2]);
    let clip = intersect(around(cx - outer, cy - outer, cx + outer, cy + outer), t.clip());
    for y in clip[1]..clip[3] {
        // what each line of samples has inside, from left to right and apart
        let mut lines = [Pieces::<6>::NONE; 4];
        for (line, sy) in lines.iter_mut().zip([2, 6, 10, 14]) {
            let sy = y * 16 + sy;
            let py = sy - cy;
            let all = chord(centre, outer * outer, sy, &mut last);
            if all.0 <= all.1 {
                // the border of the hole belongs to the ring
                let hole = chord(centre, inner * inner - 1, sy, &mut last_hole);
                // clockwise of the first, and before the second
                let one = beside(a.1, a.0 * py, true);
                let two = beside(b.1, b.0 * py + 1, false);
                let sides = if hole.0 <= hole.1 { [(all.0, hole.0 - 1), (hole.1 + 1, all.1)] } else { [all, EMPTY] };
                let mut keep = |from: i32, to: i32| {
                    for side in sides {
                        line.add((side.0.max(from), side.1.min(to)));
                    }
                };
                let (one, two) = ((cx + one.0, cx + one.1), (cx + two.0, cx + two.1));
                if sweep <= 1 << 15 {
                    keep(one.0.max(two.0), one.1.min(two.1));
                } else {
                    keep(one.0, one.1);
                    keep(two.0, two.1);
                }
            }
            for (e, last) in ends.iter().zip(&mut last_end) {
                line.add(chord(*e, w * w / 4, sy, last));
            }
            line.join();
        }
        // the pixels with a sample inside
        let mut parts = Pieces::<24>::NONE;
        for piece in lines.iter().flat_map(Pieces::iter) {
            parts.add((((piece.0 + 1) >> 4).max(clip[0]), ((piece.1 - 2) >> 4).min(clip[2] - 1)));
        }
        parts.join();
        for (from, to) in parts.iter() {
            for from in (from..=to).step_by(RUN) {
                let mut row = [0; RUN];
                let row = &mut row[..(to + 1 - from).min(RUN as i32) as usize];
                for piece in lines.iter().flat_map(Pieces::iter) {
                    count_samples(row, from * 16, piece);
                }
                edge(t, (from, from + row.len() as i32), y, color, |x| level(row[(x - from) as usize].into(), s));
            }
        }
    }
}

/// Adds to a row of pixels, which starts at `base`, the samples of a line of it
/// between two places.
fn count_samples(row: &mut [u8], base: i32, (from, to): (i32, i32)) {
    let (from, to) = (((from - base + 1) >> 2).max(0), ((to - base - 2) >> 2).min(row.len() as i32 * 4 - 1));
    if from > to {
        return;
    }
    let (first, last) = ((from >> 2) as usize, (to >> 2) as usize);
    if first == last {
        row[first] += (to - from + 1) as u8;
        return;
    }
    row[first] += 4 - (from & 3) as u8;
    row[first + 1..last].iter_mut().for_each(|n| *n += 4);
    row[last] += (to & 3) as u8 + 1;
}

/// Pieces of a line, each with its first and its last place.
#[derive(Clone, Copy)]
struct Pieces<const N: usize> {
    all: [(i32, i32); N],
    len: usize,
}

impl<const N: usize> Pieces<N> {
    const NONE: Pieces<N> = Pieces { all: [EMPTY; N], len: 0 };

    /// Keeps them in the order of their starts.
    fn add(&mut self, piece: (i32, i32)) {
        if piece.0 > piece.1 || self.len == N {
            return;
        }
        let mut at = self.len;
        while at > 0 && self.all[at - 1].0 > piece.0 {
            self.all[at] = self.all[at - 1];
            at -= 1;
        }
        self.all[at] = piece;
        self.len += 1;
    }

    /// Those that touch become one.
    fn join(&mut self) {
        let mut n = 0;
        for i in 0..self.len {
            if n > 0 && self.all[i].0 <= self.all[n - 1].1 + 1 {
                self.all[n - 1].1 = self.all[n - 1].1.max(self.all[i].1);
            } else {
                self.all[n] = self.all[i];
                n += 1;
            }
        }
        self.len = n;
    }

    fn iter(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.all[..self.len].iter().copied()
    }
}

/// The numbers `x` with `k * x <= limit` (or, when not `below`, `>=`): the first
/// and the last.
fn beside(k: i32, limit: i32, below: bool) -> (i32, i32) {
    const FAR: i32 = 1 << 24;
    let floor = |a: i32, b: i32| a.div_euclid(b);
    let (left, right) = (|to: i32| (-FAR, to), |from: i32| (from, FAR));
    match (k, below) {
        (0, _) if (limit >= 0) == below || limit == 0 => (-FAR, FAR),
        (0, _) => (FAR, -FAR),
        (k, true) if k > 0 => left(floor(limit, k)),
        (k, true) => right(-floor(limit, -k)),
        (k, false) if k > 0 => right(-floor(-limit, k)),
        (k, false) => left(floor(-limit, -k)),
    }
}

/// Direction of a vector in 1/256 of a turn, clockwise from the top.
/// Linear inside each octant pair, which is enough to cut an arc.
fn turn(dx: i32, dy: i32) -> i32 {
    let (ax, ay) = (dx.abs(), dy.abs());
    if ax + ay == 0 {
        return 0;
    }
    match (dx >= 0, dy < 0) {
        (true, true) => ax * 64 / (ax + ay),
        (true, false) => 64 + ay * 64 / (ax + ay),
        (false, false) => 128 + ax * 64 / (ax + ay),
        (false, true) => (192 + ay * 64 / (ax + ay)) % 256,
    }
}

/// A line of thickness `w` with round ends.
pub fn line16(t: &mut dyn Target, from: (i32, i32), to: (i32, i32), w: i32, color: Rgb, s: Smoothing) {
    if t.shape(&Shape::Line(from, to, w, color, s)) {
        return;
    }
    let ((x0, y0), (x1, y1), h) = (from, to, w / 2);
    let area = around(x0.min(x1) - h, y0.min(y1) - h, x0.max(x1) + h, y0.max(y1) + h);
    let (dx, dy) = (i64::from(x1 - x0), i64::from(y1 - y0));
    let len2 = dx * dx + dy * dy;
    // the distance to the line is |cross| / length: it is compared without dividing
    let most = (h.unsigned_abs() as u64 * h.unsigned_abs() as u64 * len2 as u64).isqrt() as i64;
    let (mut last_a, mut last_b) = (-1, -1);
    spans(t, area, color, s, |y| {
        // the disc at each end, and the band between them, which are one piece
        let (a, b) = (chord((x0, y0), h * h, y, &mut last_a), chord((x1, y1), h * h, y, &mut last_b));
        let py = i64::from(y - y0);
        let (beside, along) = (multiples(dy, py * dx - most, py * dx + most), multiples(dx, -py * dy, len2 - py * dy));
        let (from, to) = (beside.0.max(along.0), beside.1.min(along.1));
        let mut all = if len2 == 0 || from > to { EMPTY } else { (x0 + from as i32, x0 + to as i32) };
        for end in [a, b] {
            if all.0 > all.1 {
                all = end;
            } else if end.0 <= end.1 {
                all = (all.0.min(end.0), all.1.max(end.1));
            }
        }
        [all, EMPTY]
    });
}

/// The first and the last number whose product by `k` is between `from` and `to`.
fn multiples(k: i64, from: i64, to: i64) -> (i64, i64) {
    // small numbers divide much faster in a processor of 32 bits
    let floor = |a: i64, b: i64| match (i32::try_from(a), i32::try_from(b)) {
        (Ok(a), Ok(b)) => a.div_euclid(b).into(),
        _ => a.div_euclid(b),
    };
    match k {
        0 if from <= 0 && to >= 0 => (i64::from(i32::MIN), i64::from(i32::MAX)),
        0 => (0, -1),
        k if k > 0 => (-floor(-from, k), floor(to, k)),
        k => (-floor(to, -k), floor(-from, -k)),
    }
}

/// Most sides of a polygon: enough for the outline of a wave or of a shape made
/// of curves, cut into short lines.
pub const SIDES: usize = 256;

/// Most sides of a small one, such as those of an icon, which asks for less room.
const FEW: usize = 32;

/// A filled polygon (even-odd rule) of at most [`SIDES`] sides; more are ignored.
pub fn polygon16(t: &mut dyn Target, points: &[(i32, i32)], color: Rgb, s: Smoothing) {
    let points = &points[..points.len().min(SIDES)];
    let clip = intersect(polygon_bounds(points), t.clip());
    if is_empty(clip) || t.polygon(points, color, s) {
        return;
    }
    if points.len() <= FEW { polygon_rows::<FEW>(t, points, clip, color, s) } else { polygon_rows::<SIDES>(t, points, clip, color, s) }
}

fn polygon_rows<const N: usize>(t: &mut dyn Target, points: &[(i32, i32)], clip: Rect, color: Rgb, s: Smoothing) {
    // where each of the four lines of samples of a row enters and leaves
    let mut cross = [[0; N]; 4];
    // the sides that cross some line of the row: of many sides, few do
    let mut near = [0u8; N];
    for y in clip[1]..clip[3] {
        let mut count = [0; 4];
        let mut sides = 0;
        let mut a = points[points.len() - 1].1;
        for (i, b) in points.iter().enumerate() {
            if a.min(b.1) <= y * 16 + 14 && a.max(b.1) > y * 16 + 2 {
                near[sides] = i as u8;
                sides += 1;
            }
            a = b.1;
        }
        for ((cross, count), sy) in cross.iter_mut().zip(&mut count).zip([2, 6, 10, 14]) {
            let y = y * 16 + sy;
            for i in near[..sides].iter().map(|i| usize::from(*i)) {
                let (a, b) = (points[if i == 0 { points.len() } else { i } - 1], points[i]);
                if (a.1 > y) != (b.1 > y) {
                    let (down, across, height) = (y - a.1, b.0 - a.0, b.1 - a.1);
                    // a product of 32 bits divides much faster, and is enough up to
                    // some 2900 pixels a side
                    cross[*count] = a.0 + down.checked_mul(across).map_or_else(|| (i64::from(down) * i64::from(across) / i64::from(height)) as i32, |p| p / height);
                    *count += 1;
                }
            }
            cross[..*count].sort_unstable();
        }
        let lines = || cross.iter().zip(count).filter(|(_, n)| *n > 0).map(|(c, n)| &c[..n]);
        let Some((from, to)) = lines().map(|c| (c[0], c[c.len() - 1])).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))) else { continue };
        // the pixels with some sample between the first and the last
        let (from, to) = (((from + 1) >> 4).max(clip[0]), (((to - 3) >> 4) + 1).min(clip[2]));
        // of a row in several pieces, each adds to the pixels it is in: a wave has many
        if count != [2; 4] {
            for start in (from..to).step_by(RUN) {
                let n = (to - start).min(RUN as i32);
                let mut cover = [0; RUN];
                for pair in lines().flat_map(|c| c.as_chunks::<2>().0) {
                    // the first and the last pixel may have only some of the line, and those between have all of it
                    let (first, last) = (((pair[0] - 15) >> 4) + 1 - start, ((pair[1] - 3) >> 4) - start);
                    let of = |x: i32| (upto(pair[1] - 1 - (x + start) * 16) - upto(pair[0] - 1 - (x + start) * 16)) as u8;
                    for (i, x) in [first, last].into_iter().enumerate() {
                        if (0..n).contains(&x) && (i == 0 || first != last) {
                            cover[x as usize] += of(x);
                        }
                    }
                    if last > first + 1 {
                        cover[(first + 1).clamp(0, n) as usize..last.clamp(0, n) as usize].iter_mut().for_each(|c| *c += 4);
                    }
                }
                edge(t, (start, start + n), y, color, |x| level(cover[(x - start) as usize].into(), s));
            }
            continue;
        }
        // those with all of them, when the row is one piece
        let (mut x0, mut x1) = (to, to);
        {
            let (enter, leave) = lines().fold((i32::MIN, i32::MAX), |(a, b), c| (a.max(c[0]), b.min(c[1])));
            let all = (((enter + 13) >> 4).max(from), (((leave - 15) >> 4) + 1).min(to));
            if all.0 < all.1 {
                (x0, x1) = all;
            }
        }
        let cover = |x: i32| {
            let mut n = 0;
            for (cross, count) in cross.iter().zip(count) {
                for i in (0..count).step_by(2) {
                    n += upto(cross[i + 1] - 1 - x * 16) - upto(cross[i] - 1 - x * 16);
                }
            }
            level(n as u32, s)
        };
        edge(t, (from, x0), y, color, cover);
        if x0 < x1 {
            t.fill([x0, y, x1, y + 1], color);
        }
        edge(t, (x1, to), y, color, cover);
    }
}

/// A rectangle, in pixels, that holds a polygon.
pub fn polygon_bounds(points: &[(i32, i32)]) -> Rect {
    let all = points.iter().map(|p| (p.0, p.1, p.0, p.1)).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
    all.map_or([0; 4], |(x0, y0, x1, y1)| around(x0, y0, x1, y1))
}
