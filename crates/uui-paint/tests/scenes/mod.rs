// SPDX-License-Identifier: MPL-2.0

//! The drawings of the tests, each of one command, and a font made here: used by the pictures, the strips, the digest and
//! the bench.
#![allow(dead_code, reason = "each user takes some of it")]

use uui_paint::{Brush, Cap, Color, FillRule, Filter, Fit, Glyph, GlyphSource, Join, Matrix, Painter, Path, Stop, Stroke};
use uui_scene::{Image, ImageAlpha};

/// The side of a drawing.
pub const SIDE: i32 = 96;

pub fn solid(rgb: u32) -> Brush<'static> {
    Brush::Solid(Color::rgb(rgb))
}

pub const STOPS: [Stop; 3] = [
    Stop { at: 0.0, color: Color::rgb(0xD0_2040) },
    Stop { at: 0.5, color: Color::rgba(0xFF_E060, 160) },
    Stop { at: 1.0, color: Color::rgb(0x10_50C0) },
];

/// Letters of our own, 1000 units to the em: rings, stems and arches of a size and a width that change with the number.
pub struct Letters;

impl GlyphSource for Letters {
    fn units_per_em(&self, _: u32) -> f64 {
        1000.0
    }

    fn outline(&self, font: u32, glyph: u32, path: &mut Path) {
        let (w, stem) = (380.0 + f64::from(glyph % 7) * 40.0, 70.0 + f64::from(font) * 30.0 + f64::from(glyph % 3) * 8.0);
        let ring = |p: &mut Path, r: [f64; 4], back: bool| {
            // eight curves, as a letter of a TrueType font has
            let (x, y, a, b) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0, (r[2] - r[0]) / 2.0, (r[3] - r[1]) / 2.0);
            const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
            const T: f64 = 0.414_213_562;
            let at = [(1.0, 0.0), (D, D), (0.0, 1.0), (-D, D), (-1.0, 0.0), (-D, -D), (0.0, -1.0), (D, -D)];
            let by = [(1.0, T), (T, 1.0), (-T, 1.0), (-1.0, T), (-1.0, -T), (-T, -1.0), (T, -1.0), (1.0, -T)];
            let put = |p: (f64, f64)| (x + a * p.0, y + b * p.1);
            p.move_to(put(at[0]).0, put(at[0]).1);
            for i in 0..8 {
                let (c, e) = if back { (by[7 - i], at[(7 - i) % 8]) } else { (by[i], at[(i + 1) % 8]) };
                let (c, e) = (put(c), put(e));
                p.quadratic_to(c.0, c.1, e.0, e.1);
            }
            p.close();
        };
        match glyph % 4 {
            0 => {
                ring(path, [40.0, -10.0, 40.0 + w, 510.0], false);
                ring(path, [40.0 + stem, 30.0, 40.0 + w - stem, 470.0], true);
            }
            1 => {
                path.rect([60.0, 0.0, 60.0 + stem, 700.0]);
                path.move_to(60.0 + stem, 380.0).quadratic_to(120.0 + stem, 510.0, w - 60.0, 505.0).quadratic_to(w + 40.0, 500.0, w + 40.0, 340.0);
                path.line_to(w + 40.0, 0.0).line_to(w + 40.0 - stem, 0.0).line_to(w + 40.0 - stem, 330.0);
                path.quadratic_to(w + 40.0 - stem, 440.0, w - 80.0, 440.0).quadratic_to(60.0 + stem, 430.0, 60.0 + stem, 280.0).close();
            }
            2 => {
                path.move_to(20.0, 0.0).line_to(w / 2.0, 700.0).line_to(w / 2.0 + stem, 700.0).line_to(w + stem, 0.0).line_to(w, 0.0);
                path.line_to(w * 0.8, 220.0).line_to(w * 0.3, 220.0).line_to(20.0 + stem, 0.0).close();
                path.move_to(w * 0.35, 280.0).line_to(w * 0.75, 280.0).line_to(w / 2.0 + stem / 2.0, 610.0).close();
            }
            _ => {
                path.rect([70.0, 0.0, 70.0 + stem, 505.0]);
                ring(path, [55.0, 600.0, 85.0 + stem, 630.0 + stem], false);
            }
        }
    }
}

/// A picture with opacity: a ball over nothing.
pub fn ball() -> Vec<u32> {
    (0..24 * 24)
        .map(|i| {
            let (x, y) = (i % 24 * 2 - 23, i / 24 * 2 - 23);
            let far = (x * x + y * y).min(23 * 23) as u32;
            let a = 255 - far * 255 / (23 * 23);
            a << 24 | (a * (x + 24) as u32 / 48) << 16 | (a * (y + 24) as u32 / 48) << 8 | (a / 2)
        })
        .collect()
}

pub fn star() -> Path {
    let mut path = Path::new();
    path.move_to(48.0, 6.0).line_to(74.0, 86.0).line_to(6.0, 36.0).line_to(90.0, 36.0).line_to(22.0, 86.0).close();
    path
}

pub type Scene = (&'static str, fn(&mut Painter<'_>));

/// One for each command, on a square of [`SIDE`].
pub const SCENES: [Scene; 14] = [
    ("fill_rules", |p| {
        let half = Matrix::scale(0.5, 0.95);
        p.save();
        p.transform(half);
        p.fill(&star(), &solid(0x20_60A0), FillRule::NonZero);
        p.restore();
        p.transform(half.then(&Matrix::translate(48.0, 0.0)));
        p.fill(&star(), &solid(0xA0_3020), FillRule::EvenOdd);
    }),
    ("curves", |p| {
        let path = Path::from_svg("M8 40 Q24 4 40 40 T72 40 C90 40 90 60 70 60 S40 90 20 84 A14 9 30 1 1 14 60 Z").unwrap();
        p.fill(&path, &Brush::Solid(Color::rgba(0x20_8040, 200)), FillRule::NonZero);
        let mut path = Path::new();
        path.ellipse([60.5, 4.25, 92.5, 24.0]).round_rect([60.0, 66.0, 92.0, 92.0], 8.0);
        p.fill(&path, &solid(0x40_4040), FillRule::NonZero);
    }),
    ("joins", |p| {
        for (i, join) in [Join::Miter, Join::Round, Join::Bevel].into_iter().enumerate() {
            let mut path = Path::new();
            let x = i as f64 * 31.0;
            path.move_to(x + 7.0, 40.0).line_to(x + 17.0, 12.0).line_to(x + 27.0, 40.0);
            p.stroke(&path, &solid(0x30_3070), &Stroke { join, ..Stroke::new(8.0) });
            path.clear();
            path.rect([x + 8.0, 56.0, x + 26.0, 84.0]);
            p.stroke(&path, &Brush::Solid(Color::rgba(0x30_3070, 128)), &Stroke { join, ..Stroke::new(6.5) });
        }
    }),
    ("caps", |p| {
        for (i, cap) in [Cap::Butt, Cap::Round, Cap::Square].into_iter().enumerate() {
            let mut path = Path::new();
            let y = 14.0 + i as f64 * 24.0;
            path.move_to(16.0, y).line_to(80.0, y);
            p.stroke(&path, &solid(0x70_3030), &Stroke { cap, ..Stroke::new(12.0) });
            path.clear();
            path.move_to(16.0, y + 12.0).line_to(16.0, y + 12.0);
            p.stroke(&path, &solid(0x30_7030), &Stroke { cap, ..Stroke::new(8.0) });
        }
        let mut path = Path::new();
        path.move_to(10.0, 90.0).cubic_to(30.0, 60.0, 60.0, 110.0, 88.0, 84.0);
        p.stroke(&path, &solid(0), &Stroke::new(0.75));
    }),
    ("dashes", |p| {
        let mut path = Path::new();
        path.round_rect([8.0, 8.0, 88.0, 50.0], 14.0);
        p.stroke(&path, &solid(0x20_2020), &Stroke { dash: &[9.0, 5.0], dash_offset: 3.0, ..Stroke::new(3.0) });
        path.clear();
        path.move_to(10.0, 66.0).line_to(88.0, 66.0);
        p.stroke(&path, &solid(0x20_2020), &Stroke { cap: Cap::Round, dash: &[0.0, 8.0], ..Stroke::new(4.0) });
        path.clear();
        path.move_to(10.0, 82.0).line_to(88.0, 82.0);
        p.stroke(&path, &solid(0x20_2020), &Stroke { dash: &[10.0, 3.0, 2.0], ..Stroke::new(5.0) });
    }),
    ("linear", |p| {
        let mut path = Path::new();
        path.ellipse([4.0, 4.0, 92.0, 60.0]);
        p.fill(&path, &Brush::Linear { from: (10.0, 10.0), to: (86.0, 54.0), stops: &STOPS }, FillRule::NonZero);
        path.clear();
        path.move_to(10.0, 80.0).line_to(86.0, 70.0);
        p.stroke(&path, &Brush::Linear { from: (30.0, 0.0), to: (60.0, 0.0), stops: &STOPS }, &Stroke { cap: Cap::Round, ..Stroke::new(12.0) });
    }),
    ("radial", |p| {
        p.transform(Matrix::rotate(20.0).then(&Matrix::scale(1.0, 0.6)).then(&Matrix::translate(48.0, 48.0)));
        let mut path = Path::new();
        path.rect([-40.0, -50.0, 40.0, 50.0]);
        p.fill(&path, &Brush::Radial { center: (5.0, -5.0), radius: 40.0, stops: &STOPS }, FillRule::NonZero);
    }),
    ("clip", |p| {
        p.clip_rect([6.5, 6.25, 90.0, 80.0]);
        p.clip_path(&star(), FillRule::NonZero);
        let mut path = Path::new();
        path.rect([0.0, 0.0, 96.0, 96.0]);
        p.fill(&path, &solid(0xC0_D8F0), FillRule::NonZero);
        for i in 0..12 {
            path.clear();
            path.rect([f64::from(i) * 8.0, 0.0, f64::from(i) * 8.0 + 3.3, 96.0]);
            p.fill(&path, &solid(0x10_4080), FillRule::NonZero);
        }
        p.glyphs(&Letters, 1, 30.0, &solid(0xC0_2020), &[Glyph { id: 0, x: 30.0, y: 60.0 }, Glyph { id: 5, x: 47.0, y: 60.0 }]);
    }),
    ("picture", |p| {
        let pixels = ball();
        let image = Image { width: 24, height: 24, stride: 24, alpha: ImageAlpha::Premultiplied, pixels: &pixels };
        let all = [0.0, 0.0, 24.0, 24.0];
        p.image(&image, all, [2.0, 2.0, 26.0, 26.0], Filter::Smooth);
        p.image(&image, all, [30.5, 2.0, 40.0, 11.0], Filter::Smooth);
        p.image(&image, [6.0, 6.0, 18.0, 18.0], [44.0, 2.0, 92.0, 44.0], Filter::Smooth);
        p.image(&image, [6.0, 6.0, 18.0, 18.0], [2.0, 48.0, 44.0, 92.0], Filter::Nearest);
        p.transform(Matrix::rotate(-25.0).then(&Matrix::translate(54.0, 66.0)));
        p.image(&image, all, [0.0, 0.0, 32.0, 24.0], Filter::Smooth);
    }),
    ("tiles", |p| {
        let pixels = [0xFF20_4060, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFE0_A020];
        let image = Image { width: 2, height: 2, stride: 2, alpha: ImageAlpha::Opaque, pixels: &pixels };
        let mut path = Path::new();
        path.ellipse([4.0, 4.0, 92.0, 92.0]);
        p.fill(&path, &Brush::Tiles { image: &image, matrix: Matrix::scale(5.0, 5.0).then(&Matrix::rotate(10.0)), filter: Filter::Nearest }, FillRule::NonZero);
    }),
    ("group", |p| {
        let two = |p: &mut Painter<'_>, x: f64| {
            let mut path = Path::new();
            path.ellipse([x, 8.0, x + 28.0, 50.0]);
            p.fill(&path, &solid(0xD0_3030), FillRule::NonZero);
            path.clear();
            path.rect([x + 8.0, 30.0, x + 40.0, 80.0]);
            p.fill(&path, &solid(0x30_30D0), FillRule::NonZero);
        };
        p.group(0.5, |p| two(p, 4.0));
        p.save();
        p.opacity(0.5);
        two(p, 52.0);
        p.restore();
    }),
    ("letters", |p| {
        let line = |y: f64, step: f64| (0..12).map(|i| Glyph { id: i, x: 4.0 + f64::from(i) * step, y }).collect::<Vec<_>>();
        p.glyphs(&Letters, 0, 12.0, &solid(0), &line(14.0, 7.3));
        p.glyphs(&Letters, 1, 20.0, &Brush::Linear { from: (0.0, 0.0), to: (96.0, 0.0), stops: &STOPS }, &line(36.0, 11.8));
        p.glyphs(&Letters, 0, 9.0, &Brush::Solid(Color::rgba(0x00_4000, 150)), &line(48.4, 5.6));
        p.transform(Matrix::rotate(-15.0).then(&Matrix::translate(2.0, 84.0)));
        p.glyphs(&Letters, 0, 14.0, &solid(0x30_3030), &line(0.0, 8.0));
    }),
    ("hard", |p| {
        p.anti_alias(false);
        p.fill(&star(), &solid(0x20_60A0), FillRule::EvenOdd);
        p.stroke(&star(), &solid(0), &Stroke::new(1.5));
    }),
    ("view_box", |p| {
        let path = Path::from_svg("M0 0H20V10H0Z M4 5L10 2L16 5L10 8Z").unwrap();
        for (i, fit) in [Fit::Fill, Fit::Contain, Fit::Cover, Fit::Preserve].into_iter().enumerate() {
            let (x, y) = ((i % 2) as f64 * 48.0 + 4.0, (i / 2) as f64 * 48.0 + 4.0);
            let place = [x, y, x + 40.0, y + 40.0];
            p.save();
            p.clip_rect(place);
            p.transform(Matrix::fit([0.0, 0.0, 20.0, 10.0], place, fit));
            p.fill(&path, &solid(0x60_3080), FillRule::EvenOdd);
            p.restore();
        }
    }),
];

/// FNV-1a of what is given.
pub fn digest(mut hash: u64, pixels: &[u32]) -> u64 {
    for byte in pixels.iter().flat_map(|p| p.to_le_bytes()) {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
    }
    hash
}

/// By the dice, the same on every machine.
struct Dice(u32);

impl Dice {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// In steps that no binary number has.
    fn from(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * (f64::from(self.next() % 10_007) / 10_007.0)
    }
}

/// Curves, lines, clips, brushes, pictures and letters with transforms of all kinds.
fn by_the_dice(p: &mut Painter<'_>, dice: &mut Dice) {
    let pixels = ball();
    let image = Image { width: 24, height: 24, stride: 24, alpha: ImageAlpha::Premultiplied, pixels: &pixels };
    for _ in 0..8 {
        p.save();
        let place = Matrix::translate(dice.from(0.0, 96.0), dice.from(0.0, 96.0));
        let size = Matrix::scale(dice.from(-1.5, 1.5), dice.from(0.2, 1.5));
        p.transform(size.then(&Matrix::rotate(dice.from(-400.0, 400.0))).then(&place));
        let mut path = Path::new();
        for _ in 0..3 {
            let mut at = || (dice.from(-60.0, 60.0), dice.from(-60.0, 60.0));
            let (a, b, c, d, e, f, g) = (at(), at(), at(), at(), at(), at(), at());
            path.move_to(a.0, a.1).cubic_to(b.0, b.1, c.0, c.1, d.0, d.1).quadratic_to(e.0, e.1, f.0, f.1);
            path.arc_to(g.0, g.1, a.0, dice.next() & 1 == 0, dice.next() & 1 == 0, b.0, c.1);
            if dice.next() & 1 == 0 {
                path.close();
            }
        }
        let color = Color::rgba(dice.next() & 0xFF_FFFF, dice.next() as u8 | 0x40);
        let stops = [Stop { at: 0.1, color }, Stop { at: 0.7, color: Color::rgba(dice.next() & 0xFF_FFFF, dice.next() as u8) }];
        let brush = match dice.next() % 5 {
            0 => Brush::Linear { from: (-20.0, dice.from(-9.0, 9.0)), to: (30.0, 5.0), stops: &stops },
            1 => Brush::Radial { center: (dice.from(-9.0, 9.0), 0.0), radius: 33.3, stops: &stops },
            2 => Brush::Tiles { image: &image, matrix: Matrix::scale(0.7, 1.3), filter: Filter::Smooth },
            _ => Brush::Solid(color),
        };
        let rule = if dice.next() & 1 == 0 { FillRule::NonZero } else { FillRule::EvenOdd };
        match dice.next() % 6 {
            0 | 1 => p.fill(&path, &brush, rule),
            2 => {
                let dash = [dice.from(0.5, 9.0), dice.from(0.5, 9.0)];
                let stroke = Stroke {
                    width: dice.from(0.1, 12.0),
                    cap: [Cap::Butt, Cap::Round, Cap::Square][dice.next() as usize % 3],
                    join: [Join::Miter, Join::Round, Join::Bevel][dice.next() as usize % 3],
                    dash: if dice.next() & 1 == 0 { &dash } else { &[] },
                    ..Stroke::default()
                };
                p.stroke(&path, &brush, &stroke);
            }
            3 => {
                p.clip_path(&path, rule);
                p.group(dice.from(0.0, 1.0), |p| p.image(&image, [1.5, 0.0, 24.0, 20.0], [-60.0, -60.0, 60.0, 50.0], Filter::Smooth));
            }
            4 => p.image(&image, [0.0, 0.0, 24.0, 24.0], [-9.0, -9.0, dice.from(-8.0, 50.0), 40.0], Filter::Smooth),
            _ => {
                let glyphs: Vec<Glyph> = (0..6).map(|i| Glyph { id: i, x: f64::from(i) * 11.1 - 30.0, y: 3.3 }).collect();
                p.glyphs(&Letters, dice.next() % 2, dice.from(6.0, 40.0), &brush, &glyphs);
            }
        }
        p.restore();
    }
}

/// One number for the pixels of every scene and of two hundred drawings by the dice.
pub fn whole_digest() -> u64 {
    let mut cache = uui_paint::Cache::new();
    let mut hash = 0xCBF2_9CE4_8422_2325;
    let mut draw = |scene: &mut dyn FnMut(&mut Painter<'_>)| {
        let mut pixels = vec![0xFF_FFFFu32; (SIDE * SIDE) as usize];
        scene(&mut Painter::new(&mut uui_render_soft::Pixels::new(&mut pixels, SIDE, SIDE), &mut cache));
        hash = digest(hash, &pixels);
    };
    for (_, scene) in SCENES {
        draw(&mut |p| scene(p));
    }
    let mut dice = Dice(0x1234_5678);
    for _ in 0..200 {
        draw(&mut |p| by_the_dice(p, &mut dice));
    }
    hash
}

/// What [`whole_digest`] answers everywhere. It changes when a drawing does, as the pictures do.
pub const DIGEST: u64 = 0x65AD_1095_2E4C_30FE;

/// A page of A4 at 96 dots an inch.
pub const PAGE: (i32, i32) = (794, 1123);

/// Its text: 3,000 letters of 11 points, 60 of them different, in twips as a document has them.
pub fn page_text(p: &mut Painter<'_>) {
    p.save();
    p.transform(Matrix::scale(1.0 / 15.0, 1.0 / 15.0));
    for line in 0..40 {
        let glyphs: Vec<Glyph> = (0..75).map(|i| Glyph { id: (line * 31 + i * 17) % 60, x: 1440.0 + f64::from(i) * 121.3, y: 1660.0 + f64::from(line) * 350.0 }).collect();
        p.glyphs(&Letters, 0, 220.0, &solid(0x20_2020), &glyphs);
    }
    p.restore();
}

/// 200 shapes of ten curves each, of some 100 pixels, one over the other.
pub fn curved_paths(p: &mut Painter<'_>, stroke: bool) {
    let mut path = Path::new();
    for i in 0..200 {
        let (x, y) = (f64::from(i % 14) * 50.0 + 20.0, f64::from(i / 14) * 70.0 + 20.0);
        path.clear();
        path.move_to(x + 50.0, y + 50.0);
        for k in 0..10 {
            let (a, b) = (f64::from(k * 37 % 100), f64::from((k * 61 + i) % 100));
            path.cubic_to(x + b, y + a, x + 100.0 - a, y + b, x + a, y + 100.0 - b);
        }
        path.close();
        let brush = Brush::Solid(Color::rgba((0x10_2030 * (i as u32 % 9 + 1)) & 0xFF_FFFF, 200));
        if stroke { p.stroke(&path, &brush, &Stroke::new(1.5)) } else { p.fill(&path, &brush, FillRule::EvenOdd) }
    }
}
