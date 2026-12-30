// SPDX-License-Identifier: MPL-2.0

//! The matrix, and the few functions a processor or a platform would answer in its own way.

use crate::RectF;

/// Bits after the point of a device coordinate.
pub(crate) const BITS: u32 = 8;
/// A pixel in a device coordinate.
pub(crate) const ONE: i32 = 1 << BITS;
/// No device coordinate goes past this, so that the products below fit in 64 bits: two million pixels.
const FAR: f64 = (1 << 29) as f64;
/// How far a curve may be from the lines that draw it, in pixels.
pub(crate) const TOLERANCE: f64 = 0.05;

/// The whole number at or below.
pub(crate) fn floor(v: f64) -> i64 {
    let whole = v as i64;
    whole.saturating_sub(i64::from(whole as f64 > v))
}

/// The nearest whole number; a half goes up.
pub(crate) fn round(v: f64) -> i64 {
    floor(v + 0.5)
}

/// A device coordinate, in 1/256 of a pixel.
pub(crate) fn fixed(v: f64) -> i32 {
    round((v * f64::from(ONE)).clamp(-FAR, FAR)) as i32
}

/// A share from 0 to 1 in 255 steps.
pub(crate) fn share(v: f64) -> u8 {
    round(v.clamp(0.0, 1.0) * 255.0) as u8
}

/// `a * b / 255`, to the nearest.
#[inline(always)]
pub(crate) fn times(a: u8, b: u8) -> u8 {
    let v = u32::from(a) * u32::from(b) + 128;
    ((v + (v >> 8)) >> 8) as u8
}

/// The square root by Newton: four divisions, the same everywhere.
pub(crate) fn sqrt(v: f64) -> f64 {
    if v.is_nan() || v <= 0.0 {
        return 0.0;
    }
    // half the exponent: within 7 %
    let mut root = f64::from_bits((v.to_bits() >> 1) + 0x1FF8_0000_0000_0000);
    for _ in 0..4 {
        root = 0.5 * (root + v / root);
    }
    root
}

/// The whole part of a square root. `near` is a guess, of any value: the answer does not depend on it.
pub(crate) fn isqrt(v: u32, near: u32) -> u32 {
    if v == 0 {
        return 0;
    }
    let mut root = near.clamp(1, 0xFFFF);
    // a guess far away goes to twice the root at most, and then each step halves what is wrong, or better
    for _ in 0..20 {
        let next = (v / root).saturating_add(root) / 2;
        let near = next.abs_diff(root) <= 1;
        root = next.clamp(1, 0xFFFF);
        if near {
            break;
        }
    }
    while u64::from(root) * u64::from(root) > v.into() {
        root -= 1;
    }
    while u64::from(root + 1) * u64::from(root + 1) <= v.into() {
        root += 1;
    }
    root
}

/// Sine and cosine of an angle in degrees, exact at every quarter of a turn.
fn sin_cos(degrees: f64) -> (f64, f64) {
    if !degrees.is_finite() {
        return (0.0, 1.0);
    }
    let within = degrees - 360.0 * floor(degrees / 360.0) as f64;
    let quarter = round(within / 90.0);
    let r = (within - quarter as f64 * 90.0) * (core::f64::consts::PI / 180.0);
    let s = r * r;
    // the series of Taylor, for up to an eighth of a turn
    let sin = r * (1.0 - s / 6.0 * (1.0 - s / 20.0 * (1.0 - s / 42.0 * (1.0 - s / 72.0 * (1.0 - s / 110.0 * (1.0 - s / 156.0))))));
    let cos = 1.0 - s / 2.0 * (1.0 - s / 12.0 * (1.0 - s / 30.0 * (1.0 - s / 56.0 * (1.0 - s / 90.0 * (1.0 - s / 132.0 * (1.0 - s / 182.0))))));
    match quarter & 3 {
        0 => (sin, cos),
        1 => (cos, -sin),
        2 => (-sin, -cos),
        _ => (-cos, sin),
    }
}

/// How a drawing takes the place it is given ([`Matrix::fit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// All of the place, each side by itself.
    Fill,
    /// As large as it can be with all of it inside, in the middle.
    Contain,
    /// As small as it can be with no part of the place empty, in the middle; the rest is for a clip to cut.
    Cover,
    /// At its own size, in the middle.
    Preserve,
}

/// A transform: `x' = a·x + c·y + e` and `y' = b·x + d·y + f`, the order of a canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
#[expect(missing_docs, reason = "the names of the two lines above")]
pub struct Matrix {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Default for Matrix {
    fn default() -> Matrix {
        Matrix::IDENTITY
    }
}

impl Matrix {
    /// Changes nothing.
    pub const IDENTITY: Matrix = Matrix::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);

    /// The six numbers, in the order of a canvas.
    pub const fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Matrix {
        Matrix { a, b, c, d, e, f }
    }

    /// Moves.
    pub const fn translate(x: f64, y: f64) -> Matrix {
        Matrix::new(1.0, 0.0, 0.0, 1.0, x, y)
    }

    /// Makes larger or smaller; a negative number turns over.
    pub const fn scale(x: f64, y: f64) -> Matrix {
        Matrix::new(x, 0.0, 0.0, y, 0.0, 0.0)
    }

    /// Turns around the origin, in degrees, clockwise on the screen.
    pub fn rotate(degrees: f64) -> Matrix {
        let (sin, cos) = sin_cos(degrees);
        Matrix::new(cos, sin, -sin, cos, 0.0, 0.0)
    }

    /// Takes the rectangle `view` to `place`: the view box of a drawing.
    pub fn fit(view: RectF, place: RectF, fit: Fit) -> Matrix {
        let (w, h) = (view[2] - view[0], view[3] - view[1]);
        let (to_w, to_h) = (place[2] - place[0], place[3] - place[1]);
        let (x, y) = (if w > 0.0 { to_w / w } else { 1.0 }, if h > 0.0 { to_h / h } else { 1.0 });
        let (x, y) = match fit {
            Fit::Fill => (x, y),
            Fit::Contain => (x.min(y), x.min(y)),
            Fit::Cover => (x.max(y), x.max(y)),
            Fit::Preserve => (1.0, 1.0),
        };
        Matrix::new(x, 0.0, 0.0, y, place[0] + (to_w - w * x) / 2.0 - view[0] * x, place[1] + (to_h - h * y) / 2.0 - view[1] * y)
    }

    /// First this one, and then `next`.
    pub fn then(&self, next: &Matrix) -> Matrix {
        let (x, y) = next.apply(self.e, self.f);
        Matrix {
            a: next.a * self.a + next.c * self.b,
            b: next.b * self.a + next.d * self.b,
            c: next.a * self.c + next.c * self.d,
            d: next.b * self.c + next.d * self.d,
            e: x,
            f: y,
        }
    }

    /// Where a point goes.
    #[inline]
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }

    /// The transform back; `None` when all falls on a line.
    pub fn inverse(&self) -> Option<Matrix> {
        let det = self.a * self.d - self.b * self.c;
        if det == 0.0 || !det.is_finite() || !(1.0 / det).is_finite() {
            return None;
        }
        let m = Matrix::new(self.d / det, -self.b / det, -self.c / det, self.a / det, 0.0, 0.0);
        let (x, y) = m.apply(self.e, self.f);
        Some(Matrix { e: -x, f: -y, ..m })
    }

    /// The most it stretches one of the two sides.
    pub(crate) fn stretch(&self) -> f64 {
        sqrt((self.a * self.a + self.b * self.b).max(self.c * self.c + self.d * self.d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_and_turns_are_those_of_mathematics() {
        for i in 1..2000 {
            let v = f64::from(i) * 0.37 * if i % 3 == 0 { 1e-6 } else { 1e6 };
            assert!((sqrt(v) / v.sqrt() - 1.0).abs() < 1e-15, "{v}");
            let degrees = f64::from(i) * 1.7 - 900.0;
            let ((s, c), (want_s, want_c)) = (sin_cos(degrees), degrees.to_radians().sin_cos());
            assert!((s - want_s).abs() < 1e-13 && (c - want_c).abs() < 1e-13, "{degrees}");
        }
        assert_eq!([0.0, 90.0, 180.0, -90.0, 720.0].map(sin_cos), [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0), (0.0, 1.0)]);
    }

    #[test]
    fn a_whole_root_does_not_depend_on_the_guess() {
        for v in (0..u32::MAX).step_by(9_999_991).chain([0, 1, 2, 3, 4, 65_535, 65_536, u32::MAX]) {
            let want = f64::from(v).sqrt() as u32;
            for guess in [0, 1, 7, 300, 40_000, 65_535, u32::MAX] {
                assert_eq!(isqrt(v, guess), want, "{v} from {guess}");
            }
        }
    }

    #[test]
    fn a_product_of_shares_is_to_the_nearest() {
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                assert_eq!(u32::from(times(a, b)), (u32::from(a) * u32::from(b) * 2 + 255) / 510);
            }
        }
    }

    #[test]
    fn a_transform_and_its_inverse_give_the_point_back() {
        let m = Matrix::rotate(30.0).then(&Matrix::scale(2.0, -3.0)).then(&Matrix::translate(5.0, 7.0));
        let (x, y) = m.apply(11.0, 13.0);
        let (x, y) = m.inverse().unwrap().apply(x, y);
        assert!((x - 11.0).abs() < 1e-12 && (y - 13.0).abs() < 1e-12);
        assert_eq!(Matrix::scale(0.0, 1.0).inverse(), None);
        assert_eq!(Matrix::fit([0.0, 0.0, 10.0, 20.0], [0.0, 0.0, 100.0, 100.0], Fit::Contain), Matrix::new(5.0, 0.0, 0.0, 5.0, 25.0, 0.0));
        assert_eq!(Matrix::fit([0.0, 0.0, 10.0, 20.0], [0.0, 0.0, 100.0, 100.0], Fit::Cover), Matrix::new(10.0, 0.0, 0.0, 10.0, 0.0, -50.0));
    }
}
