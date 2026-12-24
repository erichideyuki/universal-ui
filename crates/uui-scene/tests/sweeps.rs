// SPDX-License-Identifier: MPL-2.0

//! The arc with round ends against its definition, sample by sample.

use uui_scene::shape::{Smoothing, sweep16};
use uui_scene::{Mask, MaskDepth, Rect, Rgb, Target};

const SIDE: i32 = 72;

struct Cover([u8; (SIDE * SIDE) as usize]);

impl Target for Cover {
    fn bounds(&self) -> Rect {
        [0, 0, SIDE, SIDE]
    }
    fn clip(&self) -> Rect {
        [0, 0, SIDE, SIDE]
    }
    fn set_clip(&mut self, _: Rect) {}
    fn fill(&mut self, r: Rect, _: Rgb) {
        for y in r[1].max(0)..r[3].min(SIDE) {
            for x in r[0].max(0)..r[2].min(SIDE) {
                self.0[(y * SIDE + x) as usize] = 255;
            }
        }
    }
    fn pattern(&mut self, _: Rect, _: &uui_scene::Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {
    }
    fn invert(&mut self, _: Rect) {}
    fn mask(&mut self, x: i32, y: i32, m: &Mask<'_>, _: Rgb) {
        assert_eq!(m.depth, MaskDepth::A8);
        for j in 0..m.height {
            for i in 0..m.width {
                let (px, py) = (x + i, y + j);
                if (0..SIDE).contains(&px) && (0..SIDE).contains(&py) {
                    self.0[(py * SIDE + px) as usize] =
                        m.bits[(j as usize) * m.stride + i as usize];
                }
            }
        }
    }
    fn image(&mut self, _: i32, _: i32, _: &uui_scene::Image<'_>) {}
    fn gradient(&mut self, _: Rect, _: Rgb, _: Rgb, _: uui_scene::Axis) {}
}

const SINES: [i32; 65] = [
    0, 101, 201, 301, 401, 501, 601, 700, 799, 897, 995, 1092, 1189, 1285, 1380, 1474, 1567, 1660,
    1751, 1842, 1931, 2019, 2106, 2191, 2276, 2359, 2440, 2520, 2598, 2675, 2751, 2824, 2896, 2967,
    3035, 3102, 3166, 3229, 3290, 3349, 3406, 3461, 3513, 3564, 3612, 3659, 3703, 3745, 3784, 3822,
    3857, 3889, 3920, 3948, 3973, 3996, 4017, 4036, 4052, 4065, 4076, 4085, 4091, 4095, 4096,
];

fn towards(turn: u16, r: i32) -> (i32, i32) {
    let sine = |v: i32| {
        let (i, part) = ((v >> 8) as usize, v & 255);
        SINES[i] * 256 + (SINES[(i + 1).min(64)] - SINES[i]) * part
    };
    let (quarter, v) = (turn >> 14, i32::from(turn & 0x3FFF));
    let of = |v: i32| ((i64::from(r) * i64::from(sine(v)) + (1 << 19)) >> 20) as i32;
    let (a, b) = (of(v), of(0x4000 - v));
    [(a, -b), (b, a), (-a, b), (-b, -a)][quarter as usize]
}

fn by_definition(
    (cx, cy): (i32, i32),
    r: i32,
    w: i32,
    from: u16,
    sweep: i32,
    s: Smoothing,
) -> Cover {
    let (outer, inner, end) = (
        r + w / 2,
        (r - w / 2).max(0),
        from.wrapping_add(sweep as u16),
    );
    let (a, b) = (towards(from, 4096), towards(end, 4096));
    let ends = [towards(from, r), towards(end, r)];
    let after = |(ax, ay): (i32, i32), (x, y): (i32, i32)| ax * y - ay * x >= 0;
    let mut out = Cover([0; (SIDE * SIDE) as usize]);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let mut n = 0;
            for sy in [2, 6, 10, 14] {
                for sx in [2, 6, 10, 14] {
                    let p = (x * 16 + sx - cx, y * 16 + sy - cy);
                    let d = p.0 * p.0 + p.1 * p.1;
                    let (one, two) = (after(a, p), !after(b, p));
                    let turned = if sweep <= 1 << 15 {
                        one && two
                    } else {
                        one || two
                    };
                    n += u32::from(
                        (turned && d <= outer * outer && d >= inner * inner)
                            || ends
                                .iter()
                                .any(|e| (p.0 - e.0).pow(2) + (p.1 - e.1).pow(2) <= w * w / 4),
                    );
                }
            }
            out.0[(y * SIDE + x) as usize] = if s == Smoothing::Hard {
                u8::from(n >= 8) * 255
            } else {
                (n * 255 / 16) as u8
            };
        }
    }
    out
}

#[test]
fn an_arc_has_the_samples_of_its_definition() {
    let mut checked = 0;
    for (r, w) in [
        (18 * 16, 64),
        (100, 40),
        (30 * 16 + 5, 50),
        (64, 128),
        (9 * 16, 24),
    ] {
        for from in (0..=65535u32).step_by(1777) {
            for sweep in [
                0, 1, 700, 9000, 16384, 32767, 32768, 32769, 45000, 60000, 65535,
            ] {
                for s in [Smoothing::Smooth, Smoothing::Hard] {
                    let centre = (36 * 16 + (from % 16) as i32, 36 * 16 + 8);
                    let mut got = Cover([0; (SIDE * SIDE) as usize]);
                    sweep16(&mut got, centre, r, w, from as u16, sweep, 0, s);
                    let want = by_definition(centre, r, w, from as u16, sweep, s);
                    if let Some(i) = (0..want.0.len()).find(|i| want.0[*i] != got.0[*i]) {
                        panic!(
                            "r {r} w {w} from {from} sweep {sweep}: at {}, {} is {} and not {}",
                            i as i32 % SIDE,
                            i as i32 / SIDE,
                            got.0[i],
                            want.0[i]
                        );
                    }
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 3000);
}
