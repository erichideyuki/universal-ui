// SPDX-License-Identifier: MPL-2.0

//! The path: lines and curves, one after the other.

use alloc::vec::Vec;

use crate::RectF;
use crate::math::{Matrix, fixed, sqrt};
use crate::raster::Raster;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verb {
    Move,
    Line,
    Quadratic,
    Cubic,
    Close,
}

type Point = (f64, f64);

/// One command of a path, with where it starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Step {
    Move(Point),
    Line(Point, Point),
    Quadratic(Point, Point, Point),
    Cubic(Point, Point, Point, Point),
    /// From the last point to the first.
    Close(Point, Point),
}

/// Lines and curves, one after the other. It may be cleared and used again, which takes no new memory, and drawn any
/// number of times.
///
/// A command with a number that is not finite is left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    verbs: Vec<Verb>,
    points: Vec<Point>,
    /// The first point of the part that is open.
    start: Point,
    /// A line after a close starts where that part started.
    open: bool,
}

/// How much of a quarter of an ellipse is a control point, for one of `turn` (as its sine and cosine).
fn kappa(cos: f64, sin: f64) -> f64 {
    // the tangent of a half, twice: 4/3 of that of a quarter of the angle
    let half = sin / (1.0 + cos);
    4.0 / 3.0 * half / (1.0 + sqrt(1.0 + half * half))
}

impl Path {
    /// An empty path.
    pub const fn new() -> Path {
        Path { verbs: Vec::new(), points: Vec::new(), start: (0.0, 0.0), open: false }
    }

    /// Takes all out and keeps the memory.
    pub fn clear(&mut self) {
        self.verbs.clear();
        self.points.clear();
        (self.start, self.open) = ((0.0, 0.0), false);
    }

    /// Nothing is in it.
    pub fn is_empty(&self) -> bool {
        self.verbs.is_empty()
    }

    fn put(&mut self, verb: Verb, points: &[Point]) -> &mut Path {
        if points.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
            if !self.open && verb != Verb::Move {
                // without a start of its own it is that of the last part, or the first point told
                let start = if self.verbs.is_empty() { points[0] } else { self.start };
                self.move_to(start.0, start.1);
            }
            self.verbs.push(verb);
            self.points.extend_from_slice(points);
        }
        self
    }

    /// Starts a part.
    pub fn move_to(&mut self, x: f64, y: f64) -> &mut Path {
        let before = self.verbs.len();
        self.put(Verb::Move, &[(x, y)]);
        if self.verbs.len() > before {
            (self.start, self.open) = ((x, y), true);
        }
        self
    }

    /// A line.
    pub fn line_to(&mut self, x: f64, y: f64) -> &mut Path {
        self.put(Verb::Line, &[(x, y)])
    }

    /// A curve with one control point.
    pub fn quadratic_to(&mut self, control_x: f64, control_y: f64, x: f64, y: f64) -> &mut Path {
        self.put(Verb::Quadratic, &[(control_x, control_y), (x, y)])
    }

    /// A curve with two control points.
    pub fn cubic_to(&mut self, control_1_x: f64, control_1_y: f64, control_2_x: f64, control_2_y: f64, x: f64, y: f64) -> &mut Path {
        self.put(Verb::Cubic, &[(control_1_x, control_1_y), (control_2_x, control_2_y), (x, y)])
    }

    /// A part of an ellipse, as the arc of SVG: its radii, how many degrees it is turned, the long way or the short one,
    /// with the angle growing (`sweep`) or not, and where it ends. Radii that do not reach grow until they do.
    #[expect(clippy::too_many_arguments, reason = "the arc of SVG has them")]
    pub fn arc_to(&mut self, radius_x: f64, radius_y: f64, x_rotation: f64, large_arc: bool, sweep: bool, x: f64, y: f64) -> &mut Path {
        if self.is_empty() {
            return self.move_to(x, y);
        }
        let (from, rx, ry) = (self.last(), radius_x.abs(), radius_y.abs());
        if from == (x, y) {
            return self;
        }
        if !(rx > 0.0 && ry > 0.0 && rx.is_finite() && ry.is_finite() && x_rotation.is_finite()) {
            return self.line_to(x, y);
        }
        // to where the ellipse is the circle of radius 1 around the origin (SVG 2, B.2.4, by its geometry)
        let turn = Matrix::rotate(x_rotation);
        let circle = turn.inverse().unwrap_or_default().then(&Matrix::scale(1.0 / rx, 1.0 / ry));
        let ((ax, ay), (bx, by)) = (circle.apply(from.0, from.1), circle.apply(x, y));
        let (mx, my, dx, dy) = ((ax + bx) / 2.0, (ay + by) / 2.0, (bx - ax) / 2.0, (by - ay) / 2.0);
        let half = dx * dx + dy * dy;
        let grow = sqrt(half).max(1.0);
        // from the middle of the chord to the centre, at its side
        let aside = sqrt((grow * grow / half - 1.0).max(0.0)) * if large_arc == sweep { -1.0 } else { 1.0 };
        let centre = (mx - dy * aside, my + dx * aside);
        let back = Matrix::scale(grow * rx, grow * ry).then(&turn);
        let (cx, cy) = Matrix::scale(rx, ry).then(&turn).apply(centre.0, centre.1);
        let place = Matrix { e: cx, f: cy, ..back };
        let mut at = ((ax - centre.0) / grow, (ay - centre.1) / grow);
        let to = ((bx - centre.0) / grow, (by - centre.1) / grow);
        let sign = if sweep { 1.0 } else { -1.0 };
        // a quarter at a time, and what is left
        for _ in 0..4 {
            let next = (-at.1 * sign, at.0 * sign);
            let (cos, sin) = (at.0 * to.0 + at.1 * to.1, (at.0 * to.1 - at.1 * to.0) * sign);
            // what is left may come out a hair below zero, and is no whole turn
            let ends = cos > -1e-9 && sin > -1e-9;
            let (end, k) = if ends { (to, kappa(cos, sin)) } else { (next, kappa(0.0, 1.0)) };
            let p = place.apply(at.0 - at.1 * sign * k, at.1 + at.0 * sign * k);
            let q = place.apply(end.0 + end.1 * sign * k, end.1 - end.0 * sign * k);
            if ends {
                return self.cubic_to(p.0, p.1, q.0, q.1, x, y);
            }
            let e = place.apply(end.0, end.1);
            self.cubic_to(p.0, p.1, q.0, q.1, e.0, e.1);
            at = end;
        }
        self.line_to(x, y)
    }

    /// A line back to where this part started, and the end of it.
    pub fn close(&mut self) -> &mut Path {
        if self.open {
            self.verbs.push(Verb::Close);
            self.open = false;
        }
        self
    }

    /// A rectangle.
    pub fn rect(&mut self, [left, top, right, bottom]: RectF) -> &mut Path {
        self.move_to(left, top).line_to(right, top).line_to(right, bottom).line_to(left, bottom).close()
    }

    /// A rectangle with round corners, of at most half of its sides.
    pub fn round_rect(&mut self, [left, top, right, bottom]: RectF, radius: f64) -> &mut Path {
        let r = radius.min((right - left) / 2.0).min((bottom - top) / 2.0);
        if r.is_nan() || r <= 0.0 {
            return self.rect([left, top, right, bottom]);
        }
        let k = r * (1.0 - kappa(0.0, 1.0));
        self.move_to(left + r, top)
            .line_to(right - r, top)
            .cubic_to(right - k, top, right, top + k, right, top + r)
            .line_to(right, bottom - r)
            .cubic_to(right, bottom - k, right - k, bottom, right - r, bottom)
            .line_to(left + r, bottom)
            .cubic_to(left + k, bottom, left, bottom - k, left, bottom - r)
            .line_to(left, top + r)
            .cubic_to(left, top + k, left + k, top, left + r, top)
            .close()
    }

    /// The ellipse inside a rectangle.
    pub fn ellipse(&mut self, [left, top, right, bottom]: RectF) -> &mut Path {
        let (x, y, k) = ((left + right) / 2.0, (top + bottom) / 2.0, kappa(0.0, 1.0));
        let (kx, ky) = ((right - left) / 2.0 * k, (bottom - top) / 2.0 * k);
        self.move_to(right, y)
            .cubic_to(right, y + ky, x + kx, bottom, x, bottom)
            .cubic_to(x - kx, bottom, left, y + ky, left, y)
            .cubic_to(left, y - ky, x - kx, top, x, top)
            .cubic_to(x + kx, top, right, y - ky, right, y)
            .close()
    }

    /// All of another path, through a transform.
    pub fn append(&mut self, other: &Path, matrix: &Matrix) -> &mut Path {
        if other.is_empty() {
            return self;
        }
        let mut points = other.points.iter().map(|p| matrix.apply(p.0, p.1));
        self.verbs.extend_from_slice(&other.verbs);
        self.points.extend(&mut points);
        (self.start, self.open) = (matrix.apply(other.start.0, other.start.1), other.open);
        self
    }

    /// The rectangle around all its points, the control points too; `None` when it is empty.
    pub fn bounds(&self) -> Option<RectF> {
        let (x, y) = *self.points.first()?;
        Some(self.points.iter().fold([x, y, x, y], |r, p| [r[0].min(p.0), r[1].min(p.1), r[2].max(p.0), r[3].max(p.1)]))
    }

    /// Where the next command starts.
    pub(crate) fn last(&self) -> Point {
        if self.open { self.points.last().copied().unwrap_or_default() } else { self.start }
    }

    /// The commands, with where each starts.
    pub(crate) fn steps(&self) -> impl Iterator<Item = Step> + '_ {
        let (mut points, mut start, mut at) = (self.points.as_slice(), (0.0, 0.0), (0.0, 0.0));
        self.verbs.iter().map(move |verb| {
            let from = at;
            let (step, used) = match (verb, points) {
                (Verb::Move, [p, ..]) => {
                    (start, at) = (*p, *p);
                    (Step::Move(*p), 1)
                }
                (Verb::Line, [p, ..]) => {
                    at = *p;
                    (Step::Line(from, *p), 1)
                }
                (Verb::Quadratic, [c, p, ..]) => {
                    at = *p;
                    (Step::Quadratic(from, *c, *p), 2)
                }
                (Verb::Cubic, [c, d, p, ..]) => {
                    at = *p;
                    (Step::Cubic(from, *c, *d, *p), 3)
                }
                _ => {
                    at = start;
                    (Step::Close(from, start), 0)
                }
            };
            points = &points[used..];
            step
        })
    }

    /// Its lines in the device, every part closed.
    pub(crate) fn outline(&self, m: &Matrix, to: &mut Raster) {
        let place = |p: Point| {
            let (x, y) = m.apply(p.0, p.1);
            (fixed(x), fixed(y))
        };
        let (mut start, mut at) = ((0, 0), (0, 0));
        for step in self.steps() {
            match step {
                Step::Move(p) => {
                    to.edge(at, start);
                    start = place(p);
                    at = start;
                }
                Step::Line(_, p) => {
                    let p = place(p);
                    to.edge(at, p);
                    at = p;
                }
                Step::Quadratic(_, c, p) => {
                    let (c, p) = (place(c), place(p));
                    quadratic(at, c, p, to);
                    at = p;
                }
                Step::Cubic(_, c, d, p) => {
                    let (c, d, p) = (place(c), place(d), place(p));
                    cubic(at, c, d, p, to);
                    at = p;
                }
                Step::Close(..) => {
                    to.edge(at, start);
                    at = start;
                }
            }
        }
        to.edge(at, start);
    }
}

/// In how many lines a curve goes, as a power of two: `bend` is the largest second difference of its control points and
/// `of` what divides it, so that `bend / of` is how far one line would be.
fn halves(bend: i64, of: i64) -> u32 {
    // each time that the lines are twice as many, they are four times nearer
    const NEAR: i64 = (crate::math::TOLERANCE * crate::math::ONE as f64) as i64;
    let mut n = 0;
    while n < 9 && bend / of > NEAR << (2 * n) {
        n += 1;
    }
    n
}

fn bend(a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> i64 {
    let one = |a: i32, b: i32, c: i32| (i64::from(a) - 2 * i64::from(b) + i64::from(c)).abs();
    let (x, y) = (one(a.0, b.0, c.0), one(a.1, b.1, c.1));
    // not less than the distance, and at most 1.12 of it
    x.max(y) + x.min(y) / 2
}

fn quadratic(a: (i32, i32), b: (i32, i32), c: (i32, i32), to: &mut Raster) {
    let k = halves(bend(a, b, c), 4);
    let (n, mut last) = (1i64 << k, a);
    for i in 1..n {
        let (p, q, r) = ((n - i) * (n - i), 2 * i * (n - i), i * i);
        let one = |a: i32, b: i32, c: i32| ((i64::from(a) * p + i64::from(b) * q + i64::from(c) * r + (n * n / 2)) >> (2 * k)) as i32;
        let next = (one(a.0, b.0, c.0), one(a.1, b.1, c.1));
        to.edge(last, next);
        last = next;
    }
    to.edge(last, c);
}

fn cubic(a: (i32, i32), b: (i32, i32), c: (i32, i32), d: (i32, i32), to: &mut Raster) {
    // 6/8 of the largest of the two
    let k = halves(bend(a, b, c).max(bend(b, c, d)) * 3, 4);
    let (n, mut last) = (1i64 << k, a);
    for i in 1..n {
        let j = n - i;
        let (p, q, r, s) = (j * j * j, 3 * i * j * j, 3 * i * i * j, i * i * i);
        let one = |a: i32, b: i32, c: i32, d: i32| {
            ((i64::from(a) * p + i64::from(b) * q + i64::from(c) * r + i64::from(d) * s + (n * n * n / 2)) >> (3 * k)) as i32
        };
        let next = (one(a.0, b.0, c.0, d.0), one(a.1, b.1, c.1, d.1));
        to.edge(last, next);
        last = next;
    }
    to.edge(last, d);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Points of the curves are on the ellipse, and the arc has the length asked for.
    #[test]
    fn an_arc_is_on_its_ellipse() {
        for (large, sweep) in [(false, false), (false, true), (true, false), (true, true)] {
            // a circle of 10 through two points at a right angle seen from its centre
            let mut p = Path::new();
            p.move_to(10.0, 0.0).arc_to(10.0, 10.0, 0.0, large, sweep, 0.0, 10.0);
            let centre = if large == sweep { (10.0, 10.0) } else { (0.0, 0.0) };
            let mut cubics = 0;
            for step in p.steps() {
                let Step::Cubic(a, b, c, d) = step else { continue };
                cubics += 1;
                for i in 0..=8 {
                    let t = f64::from(i) / 8.0;
                    let one = |a: f64, b: f64, c: f64, d: f64| a * (1.0 - t).powi(3) + 3.0 * b * t * (1.0 - t).powi(2) + 3.0 * c * t * t * (1.0 - t) + d * t.powi(3);
                    let (x, y) = (one(a.0, b.0, c.0, d.0) - centre.0, one(a.1, b.1, c.1, d.1) - centre.1);
                    assert!((x.hypot(y) - 10.0).abs() < 0.01, "{large} {sweep}: {x} {y}");
                }
            }
            assert_eq!(cubics, if large { 3 } else { 1 }, "{large} {sweep}");
            assert_eq!(p.last(), (0.0, 10.0));
        }
        // too small a radius grows to half of the distance
        let mut p = Path::new();
        p.move_to(0.0, 0.0).arc_to(1.0, 1.0, 0.0, false, true, 40.0, 0.0);
        let r = p.bounds().unwrap();
        assert!((r[1] + 20.0).abs() < 0.01 && r[3] < 0.01, "{r:?}");
    }

    #[test]
    fn a_part_starts_where_it_should() {
        let mut p = Path::new();
        p.line_to(1.0, 2.0).line_to(f64::NAN, 3.0).line_to(4.0, 5.0).close().line_to(7.0, 8.0);
        assert_eq!(p.steps().collect::<Vec<_>>(), [
            Step::Move((1.0, 2.0)),
            Step::Line((1.0, 2.0), (1.0, 2.0)),
            Step::Line((1.0, 2.0), (4.0, 5.0)),
            Step::Close((4.0, 5.0), (1.0, 2.0)),
            Step::Move((1.0, 2.0)),
            Step::Line((1.0, 2.0), (7.0, 8.0)),
        ]);
        assert_eq!(p.bounds(), Some([1.0, 2.0, 7.0, 8.0]));
        // an empty path added in the middle of a part changes nothing
        let before = p.clone();
        assert_eq!(*p.append(&Path::new(), &Matrix::translate(5.0, 5.0)), before);
    }
}
