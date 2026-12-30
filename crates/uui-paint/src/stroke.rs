// SPDX-License-Identifier: MPL-2.0

//! The outline of a line with a width.
//!
//! It is made in the units of the drawing, so that a transform that stretches one side stretches the line too, and is
//! filled by the rule nonzero. Each side of a line is followed in the direction it goes, with the side at its left; both
//! sides, and the ends of an open one, make one outline that goes around each point it covers at least once.

use alloc::vec::Vec;

use uui_scene::Rect;

use crate::math::{Matrix, TOLERANCE, fixed, floor, round, sqrt};
use crate::path::{Path, Step};
use crate::raster::Raster;

/// How a line ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cap {
    /// At its last point.
    #[default]
    Butt,
    /// With half of a circle.
    Round,
    /// With half of a square.
    Square,
}

/// How a line turns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Join {
    /// With a corner, up to [`Stroke::miter_limit`].
    #[default]
    Miter,
    /// With a part of a circle.
    Round,
    /// With the corner cut.
    Bevel,
}

/// What a line looks like, in the units of the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke<'a> {
    /// Its width. With 0 there is no line.
    pub width: f64,
    /// Its ends, those of each dash too.
    pub cap: Cap,
    /// Its corners.
    pub join: Join,
    /// How many times the width a corner may reach; a longer one is cut.
    pub miter_limit: f64,
    /// The lengths of a dash, of a gap, and so on, again and again. Empty is a whole line.
    pub dash: &'a [f64],
    /// How far into the dashes the line starts.
    pub dash_offset: f64,
}

impl Default for Stroke<'_> {
    fn default() -> Self {
        Stroke { width: 1.0, cap: Cap::Butt, join: Join::Miter, miter_limit: 4.0, dash: &[], dash_offset: 0.0 }
    }
}

impl Stroke<'_> {
    /// A whole line of a width, with square corners and no more at its ends.
    pub fn new(width: f64) -> Self {
        Stroke { width, ..Stroke::default() }
    }
}

type Point = (f64, f64);

/// A corner of a line.
#[derive(Clone, Copy)]
struct Knot {
    at: Point,
    /// Where it goes from here.
    way: Point,
    /// How long it goes.
    long: f64,
    /// It comes from a curve, and is no corner of the path.
    soft: bool,
}

/// The memory to follow a line.
#[derive(Default)]
pub(crate) struct Pen {
    points: Vec<(Point, bool)>,
    knots: Vec<Knot>,
    dash: Vec<Knot>,
}

/// More dashes than this in a part of a path are seen as a whole line; it takes no less than it to draw them.
const DASHES: f64 = 50_000.0;

struct Sink<'a> {
    to: &'a mut Raster,
    matrix: &'a Matrix,
    half: f64,
    /// How far from the circle a chord may be, as [`Sink::arc`] tells it.
    near: f64,
    /// A length that nobody sees.
    tiny: f64,
    cap: Cap,
    join: Join,
    /// The square of it.
    limit: f64,
    first: Option<(i32, i32)>,
    last: (i32, i32),
    /// What is painted, with as much around it as a line may reach from its points.
    seen: [f64; 4],
}

fn dot(a: Point, b: Point) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

fn cross(a: Point, b: Point) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

impl Sink<'_> {
    fn put(&mut self, p: Point, off: Point) {
        let (x, y) = self.matrix.apply(p.0 + off.0 * self.half, p.1 + off.1 * self.half);
        let at = (fixed(x), fixed(y));
        match self.first {
            None => self.first = Some(at),
            Some(_) => self.to.edge(self.last, at),
        }
        self.last = at;
    }

    fn end(&mut self) {
        if let Some(first) = self.first.take() {
            self.to.edge(self.last, first);
        }
    }

    /// The points between `a` and `b` of the circle around `p`, less than half of it.
    fn arc(&mut self, p: Point, a: Point, b: Point, depth: u32) {
        // a chord is nearly a quarter of `1 - cos` away from the circle
        if depth == 0 || 1.0 - dot(a, b) <= self.near {
            return;
        }
        let sum = (a.0 + b.0, a.1 + b.1);
        let long = sqrt(dot(sum, sum));
        let middle = (sum.0 / long, sum.1 / long);
        self.arc(p, a, middle, depth - 1);
        self.put(p, middle);
        self.arc(p, middle, b, depth - 1);
    }

    /// The left side at a corner, from one way to the next one.
    fn turn(&mut self, a: &Knot, b: &Knot) {
        let (p, from, to) = (b.at, (-a.way.1, a.way.0), (-b.way.1, b.way.0));
        let (cos, sin) = (dot(a.way, b.way), cross(a.way, b.way));
        let corner = |s: &mut Self| s.put(p, ((from.0 + to.0) / (1.0 + cos), (from.1 + to.1) / (1.0 + cos)));
        if sin == 0.0 && cos > 0.0 {
            return self.put(p, from);
        }
        if sin > 0.0 {
            // the inner side: where both sides meet, or through the middle when one is too short for that
            if cos > -0.999 && self.half * sin <= (1.0 + cos) * a.long.min(b.long) {
                return corner(self);
            }
            self.put(p, from);
            self.put(p, (0.0, 0.0));
            return self.put(p, to);
        }
        if (b.soft || self.join == Join::Round) && cos < 1.0 {
            self.put(p, from);
            self.bow(p, a.way, from, to, cos);
            return self.put(p, to);
        }
        if self.join == Join::Miter && 2.0 <= self.limit * (1.0 + cos) {
            return corner(self);
        }
        self.put(p, from);
        self.put(p, to);
    }

    /// Up to half of a circle, by the side of `way`.
    fn bow(&mut self, p: Point, way: Point, from: Point, to: Point, cos: f64) {
        if cos > -0.9 {
            return self.arc(p, from, to, 8);
        }
        self.arc(p, from, way, 8);
        self.put(p, way);
        self.arc(p, way, to, 8);
    }

    /// From the left side to the right one, at the end of a line that goes `way`.
    fn finish(&mut self, p: Point, way: Point) {
        let (left, right) = ((-way.1, way.0), (way.1, -way.0));
        self.put(p, left);
        match self.cap {
            Cap::Butt => {}
            Cap::Square => {
                self.put(p, (left.0 + way.0, left.1 + way.1));
                self.put(p, (right.0 + way.0, right.1 + way.1));
            }
            Cap::Round => self.bow(p, way, left, right, -1.0),
        }
        self.put(p, right);
    }

    /// A dash, when some of it may be painted: a long line has thousands of them, and most are out of a page or of a strip of it.
    fn dash(&mut self, line: &[Knot]) {
        let mut r = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for k in line {
            let (x, y) = self.matrix.apply(k.at.0, k.at.1);
            r = [r[0].min(x), r[1].min(y), r[2].max(x), r[3].max(y)];
        }
        if r[0] < self.seen[2] && r[1] < self.seen[3] && r[2] > self.seen[0] && r[3] > self.seen[1] {
            self.open(line);
        }
    }

    /// An open line; the last knot is only its end.
    fn open(&mut self, line: &[Knot]) {
        let (Some(first), Some(last)) = (line.first(), line.last()) else { return };
        if line.len() == 1 && self.cap == Cap::Butt {
            return;
        }
        for (a, b) in line.windows(2).map(|w| (&w[0], &w[1])).take(line.len().saturating_sub(2)) {
            self.turn(a, b);
        }
        let end = if line.len() > 1 { line[line.len() - 2].way } else { first.way };
        self.finish(last.at, end);
        for i in (1..line.len().saturating_sub(1)).rev() {
            let (a, b) = back(&line[i - 1], &line[i]);
            self.turn(&a, &b);
        }
        self.finish(first.at, (-first.way.0, -first.way.1));
        self.end();
    }

    /// A line that comes back to its first knot.
    fn closed(&mut self, line: &[Knot]) {
        let n = line.len();
        for i in 0..n {
            self.turn(&line[(i + n - 1) % n], &line[i]);
        }
        self.end();
        for i in (0..n).rev() {
            let (a, b) = back(&line[(i + n - 1) % n], &line[i]);
            self.turn(&a, &b);
        }
        self.end();
    }
}

/// The corner `b`, after `a`, for who comes the other way: the two to give to [`Sink::turn`].
fn back(a: &Knot, b: &Knot) -> (Knot, Knot) {
    let turned = |k: &Knot| Knot { way: (-k.way.0, -k.way.1), at: b.at, soft: b.soft, long: k.long };
    (turned(b), turned(a))
}

/// The outline of the line `path` with the look `stroke`, in the device. Only `area` of it is painted.
pub(crate) fn outline(path: &Path, stroke: &Stroke<'_>, matrix: &Matrix, pen: &mut Pen, to: &mut Raster, area: Rect) {
    let stretch = matrix.stretch();
    if !(stroke.width > 0.0 && stroke.width.is_finite() && stretch > 0.0 && stretch.is_finite()) {
        return;
    }
    let half = stroke.width / 2.0;
    let limit = stroke.miter_limit.max(1.0);
    let near = 4.0 * TOLERANCE / (half * stretch);
    // the corners of a square end are 1.42 of half a width away, and those of a transform that slants 1.42 of that
    let reach = 1.5 * half * stretch * limit.max(1.5) + 2.0;
    let [left, top, right, bottom] = area.map(f64::from);
    let seen = [left - reach, top - reach, right + reach, bottom + reach];
    let mut sink = Sink { to, matrix, half, near, tiny: 1.0 / 1024.0 / stretch, cap: stroke.cap, join: stroke.join, limit: limit * limit, first: None, last: (0, 0), seen };
    let Pen { points, knots, dash } = pen;
    points.clear();
    let mut any = false;
    for step in path.steps() {
        match step {
            Step::Move(p) => {
                follow(points, false, any, stroke, knots, dash, &mut sink);
                points.push((p, false));
                any = false;
            }
            Step::Line(_, p) => {
                points.push((p, false));
                any = true;
            }
            Step::Quadratic(a, b, c) => {
                let bend = |a: f64, b: f64, c: f64| a - 2.0 * b + c;
                let n = lines(bend(a.0, b.0, c.0), bend(a.1, b.1, c.1), stretch / 4.0);
                for i in 1..n {
                    let t = f64::from(i) / f64::from(n);
                    let (p, q, r) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
                    points.push(((a.0 * p + b.0 * q + c.0 * r, a.1 * p + b.1 * q + c.1 * r), true));
                }
                points.push((c, false));
                any = true;
            }
            Step::Cubic(a, b, c, d) => {
                let bend = |a: f64, b: f64, c: f64| a - 2.0 * b + c;
                let (x, y) = (bend(a.0, b.0, c.0).abs().max(bend(b.0, c.0, d.0).abs()), bend(a.1, b.1, c.1).abs().max(bend(b.1, c.1, d.1).abs()));
                let n = lines(x, y, stretch * 0.75);
                for i in 1..n {
                    let t = f64::from(i) / f64::from(n);
                    let u = 1.0 - t;
                    let (p, q, r, s) = (u * u * u, 3.0 * t * u * u, 3.0 * t * t * u, t * t * t);
                    points.push(((a.0 * p + b.0 * q + c.0 * r + d.0 * s, a.1 * p + b.1 * q + c.1 * r + d.1 * s), true));
                }
                points.push((d, false));
                any = true;
            }
            Step::Close(_, p) => {
                points.push((p, false));
                follow(points, true, true, stroke, knots, dash, &mut sink);
                any = false;
            }
        }
    }
    follow(points, false, any, stroke, knots, dash, &mut sink);
}

/// In how many lines a curve goes, by its largest second difference and how far it is for one of them.
fn lines(x: f64, y: f64, scale: f64) -> u32 {
    let far = sqrt(x * x + y * y) * scale / TOLERANCE;
    (round(sqrt(far) + 0.5).clamp(1, 1024)) as u32
}

/// Draws a part of the path, whose points are taken out. `any` says that it has a line, however short.
fn follow(points: &mut Vec<(Point, bool)>, closed: bool, any: bool, stroke: &Stroke<'_>, knots: &mut Vec<Knot>, dash: &mut Vec<Knot>, sink: &mut Sink<'_>) {
    knots.clear();
    for (at, soft) in points.drain(..) {
        if let Some(last) = knots.last_mut() {
            let (x, y) = (at.0 - last.at.0, at.1 - last.at.1);
            let long = sqrt(x * x + y * y);
            // a point where the last one is says nothing of the way
            if long <= sink.tiny {
                last.soft &= soft;
                continue;
            }
            (last.way, last.long) = ((x / long, y / long), long);
        }
        knots.push(Knot { at, way: (1.0, 0.0), long: 0.0, soft });
    }
    if knots.is_empty() || !any {
        return;
    }
    // of a closed one the last point is the first
    let closed = closed && knots.len() > 2;
    let whole: f64 = knots.iter().map(|k| k.long).sum();
    let period: f64 = stroke.dash.iter().sum::<f64>() * if stroke.dash.len() % 2 == 1 { 2.0 } else { 1.0 };
    let dashed = period > 0.0 && period.is_finite() && stroke.dash.iter().all(|d| *d >= 0.0) && whole / period * (stroke.dash.len() as f64) < DASHES;
    if dashed && knots.len() > 1 {
        if !is_closed_by_caps(stroke, sink) {
            return dashes(knots, stroke, period, dash, sink);
        }
        sink.join = Join::Round;
    }
    if closed {
        knots.pop();
        sink.closed(knots);
    } else {
        sink.open(knots);
    }
    sink.join = stroke.join;
}

/// The round ends of the dashes are so large that they meet over every gap, and what is left at the sides is less than a curve is wrong
/// anyway: there is nothing to see of the dashes, but for the corners, which are round.
fn is_closed_by_caps(stroke: &Stroke<'_>, sink: &Sink<'_>) -> bool {
    let odd = stroke.dash.len() % 2 == 1;
    let gap = stroke.dash.iter().enumerate().filter(|(i, _)| odd || i % 2 == 1).fold(0.0, |most: f64, (_, d)| most.max(*d));
    // `gap² / 8r` for a gap much smaller than the radius
    stroke.cap == Cap::Round && gap * gap <= 2.0 * sink.near * sink.half * sink.half
}

fn dashes(line: &[Knot], stroke: &Stroke<'_>, period: f64, dash: &mut Vec<Knot>, sink: &mut Sink<'_>) {
    let offset = if stroke.dash_offset.is_finite() { stroke.dash_offset } else { 0.0 };
    let mut left = offset - period * floor(offset / period) as f64;
    // an offset so large that what is left of it means nothing
    if !(0.0..=period).contains(&left) {
        left = 0.0;
    }
    let mut i = 0;
    // `left` becomes what is still to go of the dash or gap `i`
    while left >= stroke.dash[i % stroke.dash.len()] && i < 2 * stroke.dash.len() {
        left -= stroke.dash[i % stroke.dash.len()];
        i += 1;
    }
    left = stroke.dash[i % stroke.dash.len()] - left;
    dash.clear();
    if i % 2 == 0 {
        dash.push(line[0]);
    }
    for (k, end) in line.iter().zip(&line[1..]) {
        let mut done = 0.0;
        while k.long - done > left {
            done += left;
            let at = Knot { at: (k.at.0 + k.way.0 * done, k.at.1 + k.way.1 * done), soft: false, ..*k };
            if i % 2 == 0 {
                put(dash, at);
                sink.dash(dash);
                dash.clear();
            } else {
                dash.push(at);
            }
            i += 1;
            left = stroke.dash[i % stroke.dash.len()];
        }
        left -= k.long - done;
        if i % 2 == 0 {
            put(dash, Knot { way: if end.long > 0.0 { end.way } else { k.way }, ..*end });
        }
    }
    sink.dash(dash);
}

/// Adds a knot to a dash, whose last one gets its length.
fn put(dash: &mut Vec<Knot>, knot: Knot) {
    if let Some(last) = dash.last_mut() {
        let (x, y) = (knot.at.0 - last.at.0, knot.at.1 - last.at.1);
        last.long = sqrt(x * x + y * y);
        if last.long == 0.0 {
            // it keeps the way of where it goes on
            last.way = knot.way;
            return;
        }
    }
    dash.push(knot);
}
