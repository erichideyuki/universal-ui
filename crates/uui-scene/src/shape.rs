// SPDX-License-Identifier: MPL-2.0

//! Shapes composed from the tier-0 operations of [`Target`]: rounded
//! rectangles, rings, thick lines, polygons, translucent fills and soft
//! shadows. Integer arithmetic only, no allocation.
//!
//! Coordinates with a `16` suffix are in sixteenths of a pixel.

use crate::{Mask, MaskDepth, Rect, Rgb, Target, mid};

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

/// Radii of the four corners, in pixels.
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

/// How much of the pixel (`x`, `y`) the rounded rectangle covers. `c` must be
/// already limited to `r`.
fn cover(r: Rect, c: Corners, x: i32, y: i32, s: Smoothing) -> u8 {
    if x < r[0] || y < r[1] || x >= r[2] || y >= r[3] {
        return 0;
    }
    let (rad, cx, cy) = if x < r[0] + c.tl && y < r[1] + c.tl {
        (c.tl, r[0] + c.tl, r[1] + c.tl)
    } else if x >= r[2] - c.tr && y < r[1] + c.tr {
        (c.tr, r[2] - c.tr, r[1] + c.tr)
    } else if x >= r[2] - c.br && y >= r[3] - c.br {
        (c.br, r[2] - c.br, r[3] - c.br)
    } else if x < r[0] + c.bl && y >= r[3] - c.bl {
        (c.bl, r[0] + c.bl, r[3] - c.bl)
    } else {
        return 255;
    };
    level(samples(x, y, |sx, sy| {
        let (dx, dy) = (sx - cx * 16, sy - cy * 16);
        dx * dx + dy * dy <= rad * rad * 256
    }), s)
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

/// Columns of row `y` where the corners start and end; between them the row
/// is fully covered.
fn solid_span(r: Rect, c: Corners, y: i32) -> (i32, i32) {
    let left = if y < r[1] + c.tl { c.tl } else if y >= r[3] - c.bl { c.bl } else { 0 };
    let right = if y < r[1] + c.tr { c.tr } else if y >= r[3] - c.br { c.br } else { 0 };
    (r[0] + left, r[2] - right)
}

/// Fills a rounded rectangle.
pub fn fill_round(t: &mut dyn Target, r: Rect, corners: Corners, brush: Brush, s: Smoothing) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) {
        return;
    }
    let c = corners.fit(r);
    let (height, mut y) = (r[3] - r[1], clip[1]);
    while y < clip[3] {
        let color = brush.row(y - r[1], height);
        let (x0, x1) = solid_span(r, c, y);
        // rows with the same colour and no corner go in one fill
        let mut end = y + 1;
        if (x0, x1) == (r[0], r[2]) {
            while end < clip[3] && solid_span(r, c, end) == (x0, x1) && brush.row(end - r[1], height) == color {
                end += 1;
            }
        }
        t.fill([x0, y, x1, end], color);
        for (from, to) in [(r[0], x0), (x1, r[2])] {
            let mut run = Run::new(from, y);
            for x in from..to {
                run.push(t, cover(r, c, x, y, s), color);
            }
            run.flush(t, color);
        }
        y = end;
    }
}

/// Fills a rounded rectangle with a translucent colour.
pub fn blend_round(t: &mut dyn Target, r: Rect, corners: Corners, color: Rgb, alpha: u8, s: Smoothing) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) || alpha == 0 {
        return;
    }
    let c = corners.fit(r);
    let mut y = clip[1];
    while y < clip[3] {
        let (x0, x1) = solid_span(r, c, y);
        // the rows without a corner go together
        let mut end = y + 1;
        while (x0, x1) == (r[0], r[2]) && end < clip[3] && solid_span(r, c, end) == (x0, x1) {
            end += 1;
        }
        veil(t, intersect([x0, y, x1, end], clip), color, alpha);
        for (from, to) in [(r[0], x0), (x1, r[2])] {
            let (from, to) = (from.max(clip[0]), to.min(clip[2]));
            let mut run = Run::new(from, y);
            for x in from..to {
                run.push(t, ((u32::from(cover(r, c, x, y, s)) * u32::from(alpha) + 127) / 255) as u8, color);
            }
            run.flush(t, color);
        }
        y = end;
    }
}

/// A translucent rectangle: the same coverage in every row.
fn veil(t: &mut dyn Target, r: Rect, color: Rgb, alpha: u8) {
    let row = [alpha; RUN];
    for y in r[1]..r[3] {
        let mut x = r[0];
        while x < r[2] {
            let width = (r[2] - x).min(RUN as i32);
            t.mask(x, y, &Mask { width, height: 1, stride: width as usize, depth: MaskDepth::A8, bits: &row[..width as usize] }, color);
            x += width;
        }
    }
}

/// Draws the border of a rounded rectangle, `width` pixels thick, inside `r`.
pub fn stroke_round(t: &mut dyn Target, r: Rect, corners: Corners, width: i32, color: Rgb, s: Smoothing) {
    let clip = intersect(r, t.clip());
    if is_empty(clip) || width <= 0 {
        return;
    }
    let c = corners.fit(r);
    let inner = inset(r, width);
    if is_empty(inner) {
        fill_round(t, r, corners, Brush::Solid(color), s);
        return;
    }
    let ci = c.inner(width).fit(inner);
    let left = c.tl.max(c.bl).max(width);
    let right = c.tr.max(c.br).max(width);
    let top = c.tl.max(c.tr).max(width);
    let bottom = c.bl.max(c.br).max(width);
    // straight sides
    t.fill([r[0] + left, r[1], r[2] - right, r[1] + width], color);
    t.fill([r[0] + left, r[3] - width, r[2] - right, r[3]], color);
    t.fill([r[0], r[1] + top, r[0] + width, r[3] - bottom], color);
    t.fill([r[2] - width, r[1] + top, r[2], r[3] - bottom], color);
    // corner blocks
    let mut block = |b: Rect| {
        let b = intersect(b, clip);
        for y in b[1]..b[3] {
            let mut run = Run::new(b[0], y);
            for x in b[0]..b[2] {
                let ring = cover(r, c, x, y, s).saturating_sub(cover(inner, ci, x, y, s));
                run.push(t, ring, color);
            }
            run.flush(t, color);
        }
    };
    let (xl, xr) = (r[0] + left, (r[2] - right).max(r[0] + left));
    let (yt, yb) = (r[1] + top, (r[3] - bottom).max(r[1] + top));
    block([r[0], r[1], xl, yt]);
    block([xr, r[1], r[2], yt]);
    block([r[0], yb, xl, r[3]]);
    block([xr, yb, r[2], r[3]]);
}

/// A soft shadow around `r`, to be painted before the surface that casts it:
/// `blur` is how far it spreads and `alpha` its opacity at the border.
pub fn shadow(t: &mut dyn Target, r: Rect, radius: i32, blur: i32, dy: i32, alpha: u8) {
    if blur <= 0 || alpha == 0 {
        return;
    }
    let r = [r[0], r[1] + dy, r[2], r[3] + dy];
    let clip = intersect(inset(r, -blur), t.clip());
    let rad = Corners::all(radius).fit(r).tl;
    let core = inset(r, rad);
    for y in clip[1]..clip[3] {
        let mut run = Run::new(clip[0], y);
        for x in clip[0]..clip[2] {
            // distance, in 1/16 pixel, from the pixel centre to the rounded border
            let dx = (core[0] - x).max(x + 1 - core[2]).max(0) * 16;
            let dy = (core[1] - y).max(y + 1 - core[3]).max(0) * 16;
            // most pixels are straight above, below or beside the border
            let d = if dx == 0 || dy == 0 { dx + dy } else { isqrt((dx * dx + dy * dy) as u32) as i32 } - rad * 16;
            let left = (blur * 16 - d.max(0)).max(0);
            // quadratic falloff
            let a = i64::from(left) * i64::from(left) * i64::from(alpha) / i64::from(blur * 16 * blur * 16);
            run.push(t, a as u8, 0);
        }
        run.flush(t, 0);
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

/// A disc.
pub fn disc16(t: &mut dyn Target, cx: i32, cy: i32, r: i32, color: Rgb, s: Smoothing) {
    sampled(t, around(cx - r, cy - r, cx + r, cy + r), color, s, circle(cx, cy, 0, r), |x, y| {
        (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r
    });
}

/// A circle outline of radius `r` (to the middle of the stroke), `w` thick.
pub fn ring16(t: &mut dyn Target, cx: i32, cy: i32, r: i32, w: i32, color: Rgb, s: Smoothing) {
    let (outer, inner) = (r + w / 2, (r - w / 2).max(0));
    sampled(t, around(cx - outer, cy - outer, cx + outer, cy + outer), color, s, circle(cx, cy, inner, outer), |x, y| {
        let d = (x - cx) * (x - cx) + (y - cy) * (y - cy);
        d <= outer * outer && d >= inner * inner
    });
}

/// Part of a circle outline, for circular progress: starts at the top and goes
/// clockwise. `from` and `sweep` are in 1/256 of a turn.
#[allow(clippy::too_many_arguments)]
pub fn arc16(t: &mut dyn Target, centre: (i32, i32), r: i32, w: i32, from: i32, sweep: i32, color: Rgb, s: Smoothing) {
    let (cx, cy) = centre;
    let (outer, inner) = (r + w / 2, (r - w / 2).max(0));
    let ring = circle(cx, cy, inner, outer);
    sampled(t, around(cx - outer, cy - outer, cx + outer, cy + outer), color, s, move |x, y| ring(x, y).filter(|all| !all), |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        let d = dx * dx + dy * dy;
        d <= outer * outer && d >= inner * inner && (turn(dx, dy) - from).rem_euclid(256) < sweep
    });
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
    let ((x0, y0), (x1, y1), h) = (from, to, w / 2);
    let (dx, dy) = (i64::from(x1 - x0), i64::from(y1 - y0));
    let len2 = dx * dx + dy * dy;
    let area = around(x0.min(x1) - h, y0.min(y1) - h, x0.max(x1) + h, y0.max(y1) + h);
    let within = move |x: i32, y: i32, reach: i32| {
        let rr = i64::from(reach) * i64::from(reach);
        let (px, py) = (i64::from(x - x0), i64::from(y - y0));
        let dot = px * dx + py * dy;
        if dot <= 0 {
            px * px + py * py <= rr
        } else if dot >= len2 {
            let (qx, qy) = (i64::from(x - x1), i64::from(y - y1));
            qx * qx + qy * qy <= rr
        } else {
            // distance to the line, |cross| / length, compared without dividing
            let cross = px * dy - py * dx;
            cross * cross <= rr * len2
        }
    };
    let quick = |x, y| {
        if !within(x, y, h + REACH) {
            Some(false)
        } else if h > REACH && within(x, y, h - REACH) {
            Some(true)
        } else {
            None
        }
    };
    sampled(t, area, color, s, quick, |x, y| within(x, y, h));
}

/// Most sides of a polygon.
const SIDES: usize = 32;

/// A filled polygon (even-odd rule) of at most 32 sides; more are ignored.
pub fn polygon16(t: &mut dyn Target, points: &[(i32, i32)], color: Rgb, s: Smoothing) {
    let points = &points[..points.len().min(SIDES)];
    let Some(&last) = points.last() else { return };
    let (mut x0, mut y0, mut x1, mut y1) = (last.0, last.1, last.0, last.1);
    for p in points {
        (x0, y0, x1, y1) = (x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1));
    }
    let clip = intersect(around(x0, y0, x1, y1), t.clip());
    for y in clip[1]..clip[3] {
        // where each of the four lines of samples of this row enters and leaves
        let mut cross = [[i32::MAX; SIDES]; 4];
        let mut count = [0; 4];
        for (row, sy) in [2, 6, 10, 14].into_iter().enumerate() {
            let y = y * 16 + sy;
            let mut a = last;
            for &b in points {
                if (a.1 > y) != (b.1 > y) {
                    cross[row][count[row]] = a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    count[row] += 1;
                }
                a = b;
            }
            cross[row][..count[row]].sort_unstable();
        }
        let mut x = clip[0];
        let mut run = Run::new(x, y);
        while x < clip[2] {
            // up to the next pixel a border crosses, all pixels are the same
            let mut n = 0;
            let mut same = clip[2];
            for (row, cross) in cross.iter().enumerate() {
                let cross = &cross[..count[row]];
                for sx in [2, 6, 10, 14] {
                    n += (cross.partition_point(|c| *c <= x * 16 + sx) & 1) as u32;
                }
                let next = cross.partition_point(|c| *c < x * 16);
                if let Some(c) = cross.get(next) {
                    same = same.min(c >> 4);
                }
            }
            if n == 16 && same > x + 1 {
                run.flush(t, color);
                t.fill([x, y, same, y + 1], color);
                x = same;
                run = Run::new(x, y);
            } else if n == 0 && same > x + 1 {
                run.flush(t, color);
                x = same;
                run = Run::new(x, y);
            } else {
                run.push(t, level(n, s), color);
                x += 1;
            }
        }
        run.flush(t, color);
    }
}
