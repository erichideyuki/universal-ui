// SPDX-License-Identifier: MPL-2.0

//! The shapes against their definition: 16 samples in each pixel, each inside
//! or outside. What draws them never samples a pixel; it must give the same.

use uui_scene::shape::{Brush, Corners, Shape, Smoothing, contains, fill_round, inset, intersect, is_empty, polygon16, towards, SIDES};
use uui_scene::{Axis, Image, Mask, Mirror, Offset, Pattern8, Rect, Rgb, Target};

const SIZE: i32 = 64;

/// How much was painted of each pixel.
struct Cover {
    pixels: Vec<u8>,
    clip: Rect,
}

impl Cover {
    fn new() -> Cover {
        Cover { pixels: vec![0; (SIZE * SIZE) as usize], clip: [0, 0, SIZE, SIZE] }
    }

    fn at(&mut self, x: i32, y: i32, cover: u8) {
        if cover > 0 && contains(self.clip, x, y) {
            let p = &mut self.pixels[(y * SIZE + x) as usize];
            assert_eq!(*p, 0, "{x},{y} is painted twice");
            *p = cover;
        }
    }
}

impl Target for Cover {
    fn bounds(&self) -> Rect {
        [0, 0, SIZE, SIZE]
    }
    fn clip(&self) -> Rect {
        self.clip
    }
    fn set_clip(&mut self, clip: Rect) {
        self.clip = intersect(clip, self.bounds());
    }
    fn fill(&mut self, r: Rect, _: Rgb) {
        for y in r[1].max(0)..r[3].min(SIZE) {
            (r[0].max(0)..r[2].min(SIZE)).for_each(|x| self.at(x, y, 255));
        }
    }
    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, _: Rgb) {
        for (row, line) in (0..mask.height).zip(mask.bits.chunks(mask.stride)) {
            (0..mask.width).for_each(|i| self.at(x + i, y + row, line[i as usize]));
        }
    }
    fn pattern(&mut self, _: Rect, _: &Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {
        panic!("a shape has no pattern");
    }
    fn invert(&mut self, _: Rect) {
        panic!("a shape inverts nothing");
    }
    fn image(&mut self, _: i32, _: i32, _: &Image<'_>) {
        panic!("a shape has no image");
    }
    fn gradient(&mut self, _: Rect, _: Rgb, _: Rgb, _: Axis) {
        panic!("a shape says its gradient in fills");
    }
}

struct Random(u32);

impl Random {
    fn from(&mut self, low: i32, high: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        low + (self.0 % (high - low) as u32) as i32
    }
}

fn level(samples: usize, s: Smoothing) -> u8 {
    match s {
        Smoothing::Smooth => (samples * 255 / 16) as u8,
        Smoothing::Hard => u8::from(samples >= 8) * 255,
    }
}

/// The coverage of a pixel, by its definition.
fn sampled(x: i32, y: i32, s: Smoothing, inside: impl Fn(i64, i64) -> bool) -> u8 {
    let at = [2, 6, 10, 14];
    level(at.iter().flat_map(|sy| at.iter().map(move |sx| (x * 16 + sx, y * 16 + sy))).filter(|(x, y)| inside((*x).into(), (*y).into())).count(), s)
}

/// A point of 1/16 in a rounded rectangle.
fn round(r: Rect, c: Corners, x: i64, y: i64) -> bool {
    let most = ((r[2] - r[0]).min(r[3] - r[1]) / 2).max(0);
    let [tl, tr, br, bl] = [c.tl, c.tr, c.br, c.bl].map(|v| i64::from(v.clamp(0, most)) * 16);
    let [l, t, r, b] = r.map(|v| i64::from(v) * 16);
    if x < l || x >= r || y < t || y >= b {
        return false;
    }
    let corners = [(tl, l + tl, t + tl, x < l + tl && y < t + tl), (tr, r - tr, t + tr, x >= r - tr && y < t + tr), (br, r - br, b - br, x >= r - br && y >= b - br), (bl, l + bl, b - bl, x < l + bl && y >= b - bl)];
    corners.iter().all(|(radius, cx, cy, here)| !here || (x - cx).pow(2) + (y - cy).pow(2) <= radius * radius)
}

/// What the definition says of a pixel.
fn wanted(shape: &Shape, x: i32, y: i32) -> u8 {
    let square = |v: i32| i64::from(v) * i64::from(v);
    match *shape {
        Shape::Fill(r, c, _, s) => sampled(x, y, s, |x, y| round(r, c, x, y)),
        Shape::Blend(r, c, _, alpha, s) => part(sampled(x, y, s, |x, y| round(r, c, x, y)), alpha),
        Shape::Stroke(r, c, w, _, s) => {
            let hole = inset(r, w);
            let out = sampled(x, y, s, |x, y| round(r, c, x, y));
            if is_empty(hole) { out } else { out.saturating_sub(sampled(x, y, s, |x, y| round(hole, c.inner(w), x, y))) }
        }
        Shape::Disc(cx, cy, r, _, s) => sampled(x, y, s, |x, y| (x - i64::from(cx)).pow(2) + (y - i64::from(cy)).pow(2) <= square(r)),
        Shape::Ring(cx, cy, r, w, _, s) => {
            let (outer, inner) = (r + w / 2, (r - w / 2).max(0));
            sampled(x, y, s, |x, y| (square(inner)..=square(outer)).contains(&((x - i64::from(cx)).pow(2) + (y - i64::from(cy)).pow(2))))
        }
        Shape::Line(a, b, w, _, s) => {
            let [ax, ay, bx, by] = [a.0, a.1, b.0, b.1].map(i64::from);
            let (dx, dy, h) = (bx - ax, by - ay, i64::from(w / 2));
            sampled(x, y, s, |x, y| {
                let dot = (x - ax) * dx + (y - ay) * dy;
                if dot <= 0 {
                    (x - ax).pow(2) + (y - ay).pow(2) <= h * h
                } else if dot >= dx * dx + dy * dy {
                    (x - bx).pow(2) + (y - by).pow(2) <= h * h
                } else {
                    ((x - ax) * dy - (y - ay) * dx).pow(2) <= h * h * (dx * dx + dy * dy)
                }
            })
        }
        Shape::Shadow(..) | Shape::Arc(..) | Shape::Sweep(..) => unreachable!("not made here"),
    }
}

fn part(cover: u8, alpha: u8) -> u8 {
    ((u32::from(cover) * u32::from(alpha) + 127) / 255) as u8
}

fn any(random: &mut Random, kind: i32) -> Shape {
    let s = if random.from(0, 3) == 0 { Smoothing::Hard } else { Smoothing::Smooth };
    let (x, y) = (random.from(-10, 40), random.from(-10, 40));
    let r = [x, y, x + random.from(1, 60), y + random.from(1, 60)];
    let mut radius = || {
        let any = [0, i32::MAX, random.from(1, 8), random.from(1, 30)];
        any[random.from(0, 4) as usize]
    };
    let c = if kind % 2 == 0 { Corners::all(radius()) } else { Corners { tl: radius(), tr: radius(), br: radius(), bl: radius() } };
    let (a, b) = ((random.from(-100, 1100), random.from(-100, 1100)), (random.from(-100, 1100), random.from(-100, 1100)));
    let (size, width) = (random.from(0, 400), random.from(0, 90));
    match kind % 6 {
        0 => Shape::Fill(r, c, Brush::Solid(1), s),
        1 => Shape::Blend(r, c, 1, random.from(1, 256) as u8, s),
        2 => Shape::Stroke(r, c, random.from(1, 8), 1, s),
        3 => Shape::Disc(a.0, a.1, size, 1, s),
        4 => Shape::Ring(a.0, a.1, size, width, 1, s),
        // level, upright, a point and any other
        _ => Shape::Line(a, [(b.0, a.1), (a.0, b.1), a, b][random.from(0, 4) as usize], width, 1, s),
    }
}

#[test]
fn a_shape_is_its_samples() {
    let mut random = Random(0x9E37_79B9);
    for n in 0..3000 {
        let shape = any(&mut random, n);
        let mut t = Cover::new();
        if n % 5 == 0 {
            t.set_clip([random.from(0, 30), random.from(0, 30), random.from(30, 64), random.from(30, 64)]);
        }
        shape.draw(&mut t);
        for (i, got) in (0..).zip(&t.pixels) {
            let (x, y) = (i % SIZE, i / SIZE);
            let want = if contains(t.clip, x, y) { wanted(&shape, x, y) } else { 0 };
            assert_eq!(*got, want, "{x},{y} of {shape:?} in {:?}", t.clip);
            assert!(want == 0 || contains(shape.bounds(), x, y), "{x},{y} is outside of the bounds of {shape:?}");
        }
    }
}

#[test]
fn a_polygon_is_its_samples() {
    let mut random = Random(0x0BAD_CAFE);
    for n in 0..2000 {
        let s = if n % 3 == 0 { Smoothing::Hard } else { Smoothing::Smooth };
        let mut points: Vec<(i32, i32)> = (0..random.from(1, 9)).map(|_| (random.from(-200, 1200), random.from(-200, 1200))).collect();
        if n % 4 == 0 {
            // a slanted band, one piece in every row
            let (x, y, w, up) = (random.from(-100, 600), random.from(500, 1100), random.from(1, 700), random.from(1, 500));
            points = vec![(x, y), (x + up, y - up), (x + up + w, y - up), (x + w, y)];
        }
        if n % 40 == 1 {
            // many sides: a round thing with teeth
            let (cx, cy, r, teeth, sides) = (random.from(0, 1000), random.from(0, 1000), random.from(40, 500), random.from(1, 40), random.from(3, SIDES as i32 + 1));
            let far = |i: i32| r + r / 4 * (i * teeth % sides) / sides;
            points = (0..sides).map(|i| (towards((i * 65535 / sides) as u16, far(i)), (cx, cy))).map(|(p, c)| (p.0 + c.0, p.1 + c.1)).collect();
        }
        let mut t = Cover::new();
        polygon16(&mut t, &points, 1, s);
        for (i, got) in (0..).zip(&t.pixels) {
            let (x, y) = (i % SIZE, i / SIZE);
            let want = sampled(x, y, s, |x, y| {
                let edges = points.iter().zip(points.iter().cycle().skip(points.len() - 1));
                let left = edges.filter(|(b, a)| (i64::from(a.1) > y) != (i64::from(b.1) > y)).map(|(b, a)| i64::from(a.0) + (y - i64::from(a.1)) * i64::from(b.0 - a.0) / i64::from(b.1 - a.1));
                left.filter(|c| *c <= x).count() % 2 == 1
            });
            assert_eq!(*got, want, "{x},{y} of {points:?}");
        }
    }
}

#[test]
fn a_shape_moves_with_its_target() {
    let mut random = Random(77);
    for n in 0..300 {
        let shape = any(&mut random, n);
        let (mut one, mut other) = (Cover::new(), Cover::new());
        shape.moved(-7, 3).draw(&mut one);
        shape.draw(&mut Offset { target: &mut other, x: 7, y: -3 });
        assert!(one.pixels == other.pixels, "{shape:?}");
    }
}

#[test]
fn a_shadow_fades_from_its_border() {
    let mut t = Cover::new();
    Shape::Shadow([20, 20, 44, 40], 6, 10, 2, 100).draw(&mut t);
    let at = |x: i32, y: i32| t.pixels[(y * SIZE + x) as usize];
    assert_eq!([at(32, 30), at(20, 30), at(43, 30), at(32, 52), at(9, 30)], [100, 100, 100, 0, 0]);
    let column: Vec<u8> = (42..52).map(|y| at(32, y)).collect();
    assert!(column.is_sorted_by(|a, b| a >= b) && column[0] > 60 && column[9] < 5, "{column:?}");
    // the two sides are the same
    assert!((0..SIZE).all(|y| (0..32).all(|d| at(32 + d, y) == at(31 - d, y))));
}

#[test]
fn nothing_is_painted_twice_by_a_gradient() {
    let mut t = Cover::new();
    fill_round(&mut t, [4, 4, 60, 50], Corners::all(12), Brush::Gloss(1, 2, 3, 4), Smoothing::Smooth);
    assert_eq!(t.pixels[(30 * SIZE + 30) as usize], 255);
}

#[test]
fn a_polygon_may_be_larger_than_a_screen() {
    // half of a square of 10000 pixels, seen at two places of its long side
    let far = 10_000 * 16;
    for at in [100, 9000] {
        let mut t = Cover::new();
        polygon16(&mut Offset { target: &mut t, x: at, y: at }, &[(0, 0), (far, far), (0, far)], 1, Smoothing::Smooth);
        for (x, y) in (0..SIZE).flat_map(|y| (0..SIZE).map(move |x| (x, y))).filter(|(x, y)| x != y) {
            assert_eq!(t.pixels[(y * SIZE + x) as usize], if x < y { 255 } else { 0 }, "{x},{y} at {at}");
        }
    }
}

/// The arc with round ends, against its definition with the numbers of the machine: the samples of a line at the
/// very edge may fall on the other side.
#[test]
fn a_sweep_is_an_arc_with_round_ends() {
    let mut random = Random(0x1234_5678);
    for _ in 0..600 {
        let (c, r, w) = ((random.from(200, 800), random.from(200, 800)), random.from(60, 400), random.from(16, 90));
        let (from, sweep) = (random.from(0, 1 << 16) as u16, random.from(0, 1 << 16));
        let shape = Shape::Sweep(c, r, w, from, sweep, 1, Smoothing::Smooth);
        let mut t = Cover::new();
        shape.draw(&mut t);
        let turn = core::f64::consts::TAU / 65536.0;
        let end = |at: f64| (f64::from(c.0) + f64::from(r) * (at * turn).sin(), f64::from(c.1) - f64::from(r) * (at * turn).cos());
        let ends = [end(from.into()), end(f64::from(from) + f64::from(sweep))];
        let half = f64::from(w / 2);
        for (i, got) in (0..).zip(&t.pixels) {
            let (x, y) = (i % SIZE, i / SIZE);
            let want = sampled(x, y, Smoothing::Smooth, |x, y| {
                let (x, y) = (x as f64, y as f64);
                let (dx, dy) = (x - f64::from(c.0), y - f64::from(c.1));
                let at = (dx.atan2(-dy) / turn - f64::from(from)).rem_euclid(65536.0);
                ((dx.hypot(dy) - f64::from(r)).abs() <= half && at <= sweep.into()) || ends.iter().any(|e| (x - e.0).hypot(y - e.1) <= half)
            });
            assert!(got.abs_diff(want) <= 80, "{x},{y} of {shape:?}: {got} and not {want}");
            assert!(*got == 0 || contains(shape.bounds(), x, y), "{x},{y} is outside of the bounds of {shape:?}");
        }
    }
}

/// With the same opacity everywhere it is the plain translucent fill.
#[test]
fn an_opacity_that_does_not_change_is_a_blend() {
    let mut random = Random(77);
    for _ in 0..300 {
        let (x, y) = (random.from(-10, 40), random.from(-10, 40));
        let (r, c) = ([x, y, x + random.from(1, 300), y + random.from(1, 60)], Corners::all(random.from(0, 30)));
        let (alpha, mut a, mut b) = (random.from(1, 256) as u8, Cover::new(), Cover::new());
        uui_scene::shape::blend_with(&mut a, r, c, 1, Smoothing::Smooth, &mut |_, _, row| row.fill(alpha));
        uui_scene::shape::blend_round(&mut b, r, c, 1, alpha, Smoothing::Smooth);
        assert_eq!(a.pixels, b.pixels, "{r:?} {c:?} {alpha}");
    }
}

/// Turned over whole, or row by row through a mirror, a shape is its picture turned over.
#[test]
fn a_shape_turns_over_with_its_target() {
    let mut random = Random(99);
    for n in 0..600 {
        let shape = any(&mut random, n);
        let (mut plain, mut whole, mut rows) = (Cover::new(), Cover::new(), Cover::new());
        shape.draw(&mut plain);
        plain.pixels.as_chunks_mut::<{ SIZE as usize }>().0.iter_mut().for_each(|r| r.reverse());
        shape.mirrored(SIZE).draw(&mut whole);
        shape.draw(&mut Offset { target: &mut Mirror { target: &mut rows, sum: SIZE }, x: 0, y: 0 });
        assert!(plain.pixels == whole.pixels && plain.pixels == rows.pixels, "{shape:?}");
    }
}
