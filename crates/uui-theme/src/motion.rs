// SPDX-License-Identifier: MPL-2.0 AND BSD-3-Clause
//
// `busy_lines` and `busy_ring` have the times and the curves of Flutter,
// packages/flutter/lib/src/material/progress_indicator.dart, written again in
// integers. The licence is in ../ORIGEM.md.
// Copyright 2014 The Flutter Authors. All rights reserved.

//! Movement in integers: curves of time, and what is busy without a known end.
//! Shares go from 0 to [`ONE`].

/// The whole of a share.
pub const ONE: i32 = 1 << 16;

/// The part of `whole` that a phase has gone through.
pub fn along(whole: i32, phase: u16) -> i32 {
    ((i64::from(whole) * i64::from(phase)) >> 16) as i32
}

/// Where in a turn of `period` milliseconds a clock is, in 1/65536.
pub fn turn(clock: u32, period: u32) -> u16 {
    (u64::from(clock % period.max(1)) * ONE as u64 / u64::from(period.max(1))) as u16
}

/// A `cubic-bezier(x1, y1, x2, y2)` of a style sheet, in thousandths, at the
/// share `t` of the time.
pub fn bezier([x1, y1, x2, y2]: [i32; 4], t: i32) -> i32 {
    if t <= 0 || t >= ONE {
        return t.clamp(0, ONE);
    }
    cubic((0, 0), [x1, y1, x2, y2, 1000, 1000], t).clamp(0, ONE)
}

/// Where a cubic from a point, with two control points and an end, all in
/// thousandths, is when its `x` is the share `t`. It may be out of 0 to
/// [`ONE`].
pub(crate) fn cubic(from: (i32, i32), [x1, y1, x2, y2, x3, y3]: [i32; 6], t: i32) -> i32 {
    let at = |start: i32, a: i32, b: i32, end: i32, u: i64| {
        let (a, b, v) = (i64::from(a), i64::from(b), i64::from(ONE) - u);
        let third = (3 * u * v) >> 16;
        let inner = ((third * v) >> 16) * a + ((third * u) >> 16) * b;
        // most start at 0 and end at 1
        let start = if start == 0 { 0 } else { ((((v * v) >> 16) * v) >> 16) * i64::from(start) };
        let whole = (((u * u) >> 16) * u) >> 16;
        if end == 1000 { (inner + start) / 1000 + whole } else { (inner + start + whole * i64::from(end)) / 1000 }
    };
    // the time only grows along the curve
    let (mut low, mut high) = (0, i64::from(ONE));
    while high - low > 1 {
        let middle = (low + high) / 2;
        if at(from.0, x1, x2, x3, middle) <= i64::from(t) { low = middle } else { high = middle }
    }
    at(from.1, y1, y2, y3, low) as i32
}

/// The share of `from..to` that `now` is at.
fn within(now: u32, from: u32, to: u32) -> i32 {
    ((i64::from(now) - i64::from(from)).clamp(0, i64::from(to - from)) * i64::from(ONE) / i64::from(to - from)) as i32
}

/// The two lines that run along a busy bar at a time in milliseconds: the start
/// and the end of each, as shares of the bar. A line with the end at the start
/// is not there. They go round every 1800 ms.
pub fn busy_lines(clock: u32) -> [(i32, i32); 2] {
    let now = clock % 1800;
    let at = |from, to, curve| bezier(curve, within(now, from, to));
    [
        (at(333, 333 + 750, [400, 0, 1000, 1000]), at(0, 750, [200, 0, 800, 1000])),
        (at(1267, 1267 + 533, [100, 0, 450, 1000]), at(1000, 1000 + 567, [0, 0, 650, 1000])),
    ]
}

/// The arc that turns in a busy ring: where it starts, clockwise from the top,
/// and its length, in 1/65536 of a turn.
pub fn busy_ring(clock: u32) -> (u16, i32) {
    const EASE: [i32; 4] = [400, 0, 200, 1000];
    // the arc grows to three quarters and shrinks from behind
    let now = clock % 1333;
    let head = bezier(EASE, within(2 * now, 0, 1333));
    let tail = bezier(EASE, within(2 * now, 1333, 2666));
    let three_quarters = |v: i32| v * 3 / 4;
    // the quarter left is gone through all the time, so that each path ends
    // where the next one begins
    let start = three_quarters(tail) + i32::from(turn(now, 1333)) / 4 + i32::from(turn(clock, 2222));
    (start as u16, (three_quarters(head) - three_quarters(tail)).max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same curve with the numbers of the machine.
    fn exact([x1, y1, x2, y2]: [i32; 4], t: f64) -> f64 {
        let at = |a: i32, b: i32, u: f64| 3.0 * u * (1.0 - u) * (1.0 - u) * f64::from(a) / 1000.0 + 3.0 * u * u * (1.0 - u) * f64::from(b) / 1000.0 + u * u * u;
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..50 {
            let m = (low + high) / 2.0;
            if at(x1, x2, m) < t { low = m } else { high = m }
        }
        at(y1, y2, low)
    }

    #[test]
    fn a_curve_is_that_of_a_style_sheet() {
        for curve in [[400, 0, 200, 1000], [190, 1000, 220, 1000], [250, 100, 250, 1000], [0, 0, 650, 1000], [400, 0, 1000, 1000]] {
            let mut last = 0;
            for i in 0..=1000 {
                let (t, v) = (i * ONE / 1000, bezier(curve, i * ONE / 1000));
                let far = (f64::from(v) / f64::from(ONE) - exact(curve, f64::from(t) / f64::from(ONE))).abs();
                assert!(far < 0.001, "{curve:?} at {i}: {far}");
                assert!(v + 8 >= last, "{curve:?} goes back at {i}");
                last = v;
            }
            assert_eq!((bezier(curve, 0), bezier(curve, ONE)), (0, ONE));
        }
    }

    #[test]
    fn the_lines_run_to_the_end_and_go_round() {
        let mut last = busy_lines(0);
        assert_eq!(last, [(0, 0); 2]);
        for now in 1..1800 {
            let lines = busy_lines(now);
            for ((a, b), (c, d)) in lines.into_iter().zip(last) {
                assert!(a + 8 >= c && b + 8 >= d && a <= b + 8, "at {now}");
            }
            // the second is behind the first
            assert!(lines[1].1 <= lines[0].0 + 8, "at {now}");
            last = lines;
        }
        assert_eq!(busy_lines(1800), busy_lines(0));
    }

    #[test]
    fn the_ring_never_jumps() {
        let far = |a: u16, b: u16| i32::from(a.wrapping_sub(b).cast_signed()).abs();
        let mut last = busy_ring(0);
        for now in 1..40_000 {
            let (from, sweep) = busy_ring(now);
            assert!((0..=ONE * 3 / 4).contains(&sweep));
            assert!(far(from, last.0) < 400, "the start at {now}: {from} {last:?}");
            assert!((sweep - last.1).abs() < 400, "the length at {now}");
            last = (from, sweep);
        }
    }
}
