// SPDX-License-Identifier: MPL-2.0

//! From the units of a design to the pixels of a display.
//!
//! Themes and apps speak in logical pixels (1/96 inch). Layout and painting
//! run in the pixels of the display: each measure is converted once, before
//! it is added to anything, so equal controls stay equal wherever they land.
//! A sum or a position is never converted (`docs/tecnica-de-desenho.md`).

/// Display pixels per logical pixel, in 16.16 fixed point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scale(u32);

impl Default for Scale {
    fn default() -> Scale {
        Scale::ONE
    }
}

impl Scale {
    /// One to one.
    pub const ONE: Scale = Scale(1 << 16);

    /// `n / d`, between 1/4 and 16; a zero divisor gives [`Scale::ONE`].
    pub const fn ratio(n: u32, d: u32) -> Scale {
        if d == 0 {
            return Scale::ONE;
        }
        let s = (((n as u64) << 16) + d as u64 / 2) / d as u64;
        Scale(if s < 1 << 14 { 1 << 14 } else if s > 1 << 20 { 1 << 20 } else { s as u32 })
    }

    /// From dots per inch; 96 is one to one.
    pub const fn dpi(dpi: u32) -> Scale {
        Scale::ratio(dpi, 96)
    }

    /// The scale in 1/65536.
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// `v` times `unit` over 65536, to the nearest, halves away from zero.
    /// Values with no limit stay as they are.
    const fn times(self, v: i32, unit: i64) -> i32 {
        if v >= UNLIMITED || v <= -UNLIMITED {
            return v;
        }
        let p = v as i64 * self.0 as i64 * unit;
        let half = 1 << 15;
        // never past what has no limit, so that a larger measure stays larger
        limited(if p >= 0 { (p + half) >> 16 } else { -((-p + half) >> 16) })
    }

    /// A size, a gap or a padding, in display pixels. What is not zero does
    /// not become zero.
    #[inline]
    pub const fn px(self, v: i32) -> i32 {
        if self.0 == Scale::ONE.0 { v } else { self.scaled(v) }
    }

    /// Not in every place that asks: it is not short.
    #[inline(never)]
    const fn scaled(self, v: i32) -> i32 {
        match self.times(v, 1) {
            0 if v > 0 => 1,
            0 if v < 0 => -1,
            p => p,
        }
    }

    /// The thickness of a line: rounded down, at least 1.
    pub const fn stroke(self, v: i32) -> i32 {
        if v <= 0 {
            return 0;
        }
        if v >= UNLIMITED || self.0 == Scale::ONE.0 {
            return v;
        }
        let p = limited((v as i64 * self.0 as i64) >> 16);
        if p < 1 { 1 } else { p }
    }

    /// In 1/16 of a display pixel, for the round shapes of [`crate::shape`].
    pub const fn px16(self, v: i32) -> i32 {
        self.times(v, 16)
    }

    /// In 1/64 of a display pixel, for text.
    pub const fn px64(self, v: i32) -> i32 {
        self.times(v, 64)
    }

    /// How many times a drawing made of whole pixels grows: 1 up to 1.99.
    pub const fn whole(self) -> i32 {
        let n = (self.0 >> 16) as i32;
        if n < 1 { 1 } else { n }
    }

    /// Back to logical pixels, to the nearest.
    pub const fn logical(self, px: i32) -> i32 {
        if px >= UNLIMITED || px <= -UNLIMITED {
            return px;
        }
        let (n, half) = ((px as i64) << 16, self.0 as i64 / 2);
        (if n >= 0 { (n + half) / self.0 as i64 } else { (n - half) / self.0 as i64 }) as i32
    }
}

/// From here on a value means "no limit" or "as round as possible".
const UNLIMITED: i32 = 1 << 20;

const fn limited(p: i64) -> i32 {
    let most = UNLIMITED as i64;
    (if p > most { most } else if p < -most { -most } else { p }) as i32
}

/// Where a thing of length `size` starts to be in the middle of `from..to`.
/// When the space left is odd, the extra pixel goes to the end.
pub const fn mid(from: i32, to: i32, size: i32) -> i32 {
    from + (to - from - size).div_euclid(2)
}

/// The size nearest to `want16` (in 1/16) that can be exactly in the middle of
/// `room`: it has the same parity. At least 1, or 0 in no room.
pub const fn fit(room: i32, want16: i32) -> i32 {
    if room <= 0 || want16 <= 0 {
        return 0;
    }
    let odd = room & 1;
    // the nearest odd or even number; a tie goes down
    let n = ((want16 - odd * 16 + 15).div_euclid(32)) * 2 + odd;
    let n = if n < 1 { 2 - odd } else { n };
    if n > room { room } else { n }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_measure_is_rounded_once() {
        let s = Scale::dpi(120);
        assert_eq!([s.px(22), s.px(23), s.px(1), s.px(0), s.px(-2), s.px(i32::MAX)], [28, 29, 1, 0, -3, i32::MAX]);
        assert_eq!([100, 125, 150, 175, 200].map(|p| Scale::ratio(p, 100).stroke(1)), [1, 1, 1, 1, 2]);
        assert_eq!([100, 125, 150, 175, 200].map(|p| Scale::ratio(p, 100).stroke(2)), [2, 2, 3, 3, 4]);
        assert_eq!(s.px16(9), 180);
        assert_eq!(s.logical(28), 22);
    }

    /// It is answered without a calculation, which would give the same.
    #[test]
    fn one_to_one_changes_nothing() {
        for v in [0, 1, 2, 100, 4096, 70_000, UNLIMITED - 1, UNLIMITED, UNLIMITED + 1, i32::MAX] {
            assert_eq!([Scale::ONE.px(v), Scale::ONE.scaled(v), Scale::ONE.stroke(v)], [v; 3]);
            assert_eq!([Scale::ONE.px(-v), Scale::ONE.scaled(-v), Scale::ONE.stroke(-v)], [-v, -v, 0]);
        }
    }

    #[test]
    fn a_larger_measure_is_never_smaller() {
        let steps: [i32; 14] = [1, 2, 100, 4096, 60_000, 70_000, 600_000, 700_000, UNLIMITED - 1, UNLIMITED, UNLIMITED + 1, 1 << 24, i32::MAX - 1, i32::MAX];
        for scale in [Scale::ratio(1, 4), Scale::ONE, Scale::dpi(120), Scale::ratio(2, 1), Scale::ratio(16, 1)] {
            for w in steps.windows(2) {
                for f in [Scale::px, Scale::stroke, Scale::px16, Scale::px64] {
                    assert!(f(scale, w[0]) <= f(scale, w[1]), "{w:?} at {scale:?}");
                    assert!(scale.px(-w[0]) >= scale.px(-w[1]), "-{w:?} at {scale:?}");
                }
            }
        }
    }

    #[test]
    fn what_fits_has_the_parity_of_the_room() {
        for room in 1..60 {
            for want in 1..=room * 16 {
                let n = fit(room, want);
                assert!(n >= 1 && n <= room && (room - n) % 2 == 0, "{n} in {room}");
                assert!((n * 16 - want).abs() <= 16 || n <= 2, "{want} became {n} in {room}");
            }
        }
        assert_eq!([fit(20, 160), fit(18, 144), fit(13, 96), fit(23, 256)], [10, 8, 5, 15]);
        assert_eq!([mid(0, 23, 13), mid(0, 5, 8)], [5, -2]);
    }
}
