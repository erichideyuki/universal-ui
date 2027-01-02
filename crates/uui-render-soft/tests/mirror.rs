// SPDX-License-Identifier: MPL-2.0

//! Drawing from right to left: the picture is that of left to right turned over, and what is
//! upright in it is the same, moved.

use uui_render_soft::{Bands, Pixel, Pixels, Rgb565, Rgba};
use uui_scene::shape::{self, Brush, Corners, Shape, Smoothing};
use uui_scene::{Axis, Image, ImageAlpha, Mask, MaskDepth, Mirror, Offset, Pattern8, Rect, Rgb, Scale, Scaled, Target, Tinted, upright};

mod drawing;
use drawing::{Random, SIZE, draw};

const W: i32 = SIZE.0;

/// A picture on a ground that is the same turned over, and has few equal pixels near.
fn paint<P: Pixel>(paint: impl FnOnce(&mut dyn Target)) -> Vec<P> {
    let mut data: Vec<P> = (0..W * SIZE.1).map(|i| P::new((((i % W).min(W - 1 - i % W) * 3) + (i / W * 0x201)) as u32)).collect();
    paint(&mut Pixels::new(&mut data, W, SIZE.1));
    data
}

fn mirrored<P: Pixel>(f: impl FnOnce(&mut dyn Target)) -> Vec<P> {
    paint(|t| f(&mut Mirror { target: t, sum: W }))
}

fn turned_over<P: Pixel>(mut picture: Vec<P>) -> Vec<P> {
    picture.as_chunks_mut::<{ W as usize }>().0.iter_mut().for_each(|r| r.reverse());
    picture
}

/// The largest difference of a component of a pixel, and how many differ.
fn far<P: Pixel>(a: &[P], b: &[P]) -> (u32, usize) {
    let of = |a: P, b: P| [0, 8, 16].map(|s| (a.rgb() >> s & 0xFF).abs_diff(b.rgb() >> s & 0xFF)).into_iter().max().unwrap_or(0);
    let each = || a.iter().zip(b).map(|(a, b)| of(*a, *b));
    (each().max().unwrap_or(0), each().filter(|d| *d > 0).count())
}

/// One thing drawn by the dice, the same for the same seed, that is exactly its picture turned over.
fn exact(t: &mut dyn Target, seed: u32) {
    let mut random = Random(seed * 7919);
    let bits: Vec<u8> = (0..300 * 9).map(|_| random.from(0, 256) as u8).collect();
    if seed.is_multiple_of(3) {
        let r = random.rect();
        t.set_clip(r);
    }
    let (r, a, b) = (random.rect(), random.from(0, 1 << 24) as u32, random.from(0, 1 << 24) as u32);
    let s = if b & 1 == 0 { Smoothing::Smooth } else { Smoothing::Hard };
    let corners = Corners { tl: random.from(0, 20), tr: random.from(0, 20), br: random.from(0, 20), bl: random.from(0, 20) };
    let (p, q) = ((r[0] * 16 + random.from(0, 16), r[1] * 16 + 5), (r[2] * 16 + random.from(0, 16), r[3] * 16 - 3));
    match seed % 13 {
        0 => t.fill(r, a),
        1 => t.pattern(r, &[0xA0, 0x57, 0xF0, 0x0F, 1, 2, 3, 4], (r[0] + 3, 3), a, (b & 1 == 0).then_some(b)),
        2 => t.invert(r),
        // wider than a piece, and with an end of the row that is not used
        3 => t.mask(r[0], r[1], &Mask { width: random.from(1, 290), height: 9, stride: 300, depth: MaskDepth::A8, bits: &bits }, a),
        4 => t.mask(r[0], r[1], &Mask { width: random.from(1, 290), height: 9, stride: 40, depth: MaskDepth::A1, bits: &bits }, a),
        5 => t.veil(r, a, b as u8),
        6 => shape::fill_round(t, r, corners, Brush::Solid(a), s),
        7 => shape::blend_round(t, r, corners, a, b as u8, s),
        8 => shape::stroke_round(t, r, corners, random.from(1, 9), a, s),
        9 => shape::blend_stroke(t, r, corners, random.from(1, 9), a, b as u8, s),
        10 => shape::shadow(t, r, 6, random.from(1, 20), 2, 200),
        11 => shape::ring16(t, p.0, p.1, 200 + r[2], 30, a, s),
        _ => shape::line16(t, p, q, 40, a, s),
    }
}

#[test]
fn each_operation_is_its_picture_turned_over() {
    fn check<P: Pixel>() {
        for seed in 1..1500 {
            let (want, got) = (turned_over(paint::<P>(|t| exact(t, seed))), mirrored::<P>(|t| exact(t, seed)));
            assert!(want == got, "seed {seed}, operation {}: {:?}", seed % 13, far(&want, &got));
        }
    }
    check::<u32>();
    check::<Rgb565>();
}

/// What goes by the rows of the window: a gradient from the top, in one format that mixes no colours.
#[test]
fn a_gradient_from_the_top_is_the_same() {
    let f = |t: &mut dyn Target| {
        t.gradient([10, 5, 60, 90], 0x10_2030, 0xF0_E0A0, Axis::Vertical);
        shape::fill_round(t, [70, 5, 140, 90], Corners::left(12), Brush::Gloss(1, 0x80_8080, 0xFF_FFFF, 0xFF), Smoothing::Smooth);
    };
    assert!(turned_over(paint::<u32>(f)) == mirrored::<u32>(f));
}

/// At a border or a tie one sample may fall on the other side: 1 of the 16 of a pixel, on each line of them.
#[test]
fn what_is_cut_by_a_slope_is_turned_over_but_for_a_sample() {
    let mut random = Random(0x1234_5678);
    let mut most = [(0, 0); 4];
    for n in 0..1200 {
        let mut p = || (random.from(0, W * 16), random.from(0, SIZE.1 * 16));
        let points = [p(), p(), p(), p()];
        let (r, w, from, sweep) = (random.from(60, 600), random.from(20, 90), random.from(0, 1 << 16), random.from(0, 1 << 16));
        let f = |t: &mut dyn Target| {
            t.fill([0, 0, W, SIZE.1], 0);
            match n % 4 {
                0 => shape::polygon16(t, &points, 0xFF_FFFF, Smoothing::Smooth),
                1 => shape::arc16(t, points[0], r, w, from >> 8, sweep >> 8, 0xFF_FFFF, Smoothing::Smooth),
                2 => shape::sweep16(t, points[0], r, w, from as u16, sweep, 0xFF_FFFF, Smoothing::Smooth),
                _ => t.gradient([w, 3, w + (sweep >> 9), 60], 0, 0xFF_FFFF, Axis::Horizontal),
            }
        };
        let (d, many) = far(&turned_over(paint::<u32>(f)), &mirrored::<u32>(f));
        let most = &mut most[n % 4];
        *most = (most.0.max(d), most.1.max(many));
    }
    println!("polygon, arc, sweep, gradient: {most:?}");
    assert!(most[..3].iter().all(|m| m.0 <= 64) && most[3].0 <= 1, "{most:?}");
}

#[test]
fn an_image_keeps_its_pixels() {
    let pixels: Vec<u32> = (0..30 * 8).map(|i| 0xFF00_0000 | (i * 0x01_0307)).collect();
    let image = Image { width: 28, height: 8, stride: 30, alpha: ImageAlpha::Opaque, pixels: &pixels };
    for x in [-9, 0, 40, W - 10] {
        assert!(mirrored::<Rgb565>(|t| t.image(x, 5, &image)) == paint::<Rgb565>(|t| t.image(W - x - 28, 5, &image)));
    }
}

/// Every place undoes itself, so two mirrors about the same axis are none, in every format: the dithering too.
#[test]
fn two_mirrors_are_none() {
    fn check<P: Pixel>() {
        for seed in 1..60 {
            let got = mirrored::<P>(|t| draw(&mut Mirror { target: t, sum: W }, seed));
            assert!(got == paint::<P>(|t| draw(t, seed)), "seed {seed}");
        }
    }
    check::<u32>();
    check::<Rgba>();
    check::<Rgb565>();
}

#[test]
fn a_mirror_on_strips_is_that_on_the_whole() {
    fn check<P: Pixel>() {
        for seed in 1..60 {
            let whole = mirrored::<P>(|t| {
                t.fill([0, 0, W, SIZE.1], 0xFF_FFFF);
                draw(t, seed);
            });
            for limits in [(1000, 1 << 20), (7, 1 << 20)] {
                let mut screen = vec![P::default(); whole.len()];
                Bands::<P>::with(limits.0, limits.1).paint(SIZE, &[[0, 0, W, SIZE.1]], 0xFF_FFFF, |t| draw(&mut Mirror { target: t, sum: W }, seed), |r, pixels, stride| {
                    for (y, row) in (r[1]..r[3]).zip(pixels.chunks_exact(stride)) {
                        screen[(y * W + r[0]) as usize..][..row.len()].copy_from_slice(row);
                    }
                });
                assert!(whole == screen, "seed {seed}, strips {limits:?}");
            }
        }
    }
    check::<u32>();
    check::<Rgba>();
    check::<Rgb565>();
}

/// The upper right half of a square: it is another thing turned over.
static GLYPH: Mask<'static> = Mask {
    width: 5,
    height: 5,
    stride: 6,
    depth: MaskDepth::A8,
    bits: &[255, 255, 200, 255, 255, 9, 0, 255, 255, 150, 255, 9, 0, 0, 255, 255, 90, 9, 0, 0, 0, 255, 255, 9, 0, 0, 0, 0, 255, 9],
};

/// Where `sign` is drawn, inside `PLACE`.
const PLACE: Rect = [20, 10, 80, 60];

/// Things that have a side: letters, a tick, a polygon, an arc, a pattern and a group.
fn sign(t: &mut dyn Target) {
    t.mask(24, 14, &GLYPH, 0xAA_1100);
    t.mask(30, 14, &Mask { width: 11, height: 3, stride: 2, depth: MaskDepth::A1, bits: &[0xF0, 0x20, 0x81, 0x40, 0xFF, 0] }, 7);
    shape::line16(t, (400, 500), (500, 600), 30, 0xFF, Smoothing::Smooth);
    shape::line16(t, (500, 600), (700, 380), 30, 0xFF, Smoothing::Smooth);
    shape::polygon16(t, &[(800, 200), (1003, 333), (777, 555)], 0xFF00, Smoothing::Smooth);
    shape::arc16(t, (1000, 700), 120, 40, 20, 77, 0x12_3456, Smoothing::Smooth);
    shape::sweep16(t, (1000, 700), 60, 20, 999, 30_000, 0x65_4321, Smoothing::Smooth);
    t.pattern([22, 50, 37, 58], &[1, 3, 7, 15, 31, 63, 127, 255], (22, 50), 1, Some(2));
    if t.begin_group([40, 45, 60, 58]) {
        t.gradient([40, 45, 60, 58], 0xFF, 0xFF_0000, Axis::Horizontal);
        t.end_group(99);
    }
}

/// `sign` as `through` lets it reach a mirrored target, and what it has to be: that of left to right, moved to the
/// mirrored place.
fn check_upright(name: &str, through: impl Fn(&mut dyn Target, &mut dyn FnMut(&mut dyn Target))) {
    let clear = |t: &mut dyn Target| t.fill([0, 0, W, SIZE.1], 0xEE_EEEE);
    let got = mirrored::<u32>(|t| {
        clear(t);
        through(t, &mut |t| {
            assert!(t.mirrored(), "{name} does not say that it is mirrored");
            upright(t, PLACE, |t| {
                assert!(!t.mirrored());
                // one inside the other is the same
                upright(t, [21, 11, 50, 40], sign);
            });
        });
    });
    let by = W - PLACE[0] - PLACE[2];
    let want = paint::<u32>(|t| {
        clear(t);
        through(&mut Offset { target: t, x: -by, y: 0 }, &mut |t| {
            assert!(!t.mirrored());
            upright(t, PLACE, sign);
        });
    });
    assert!(got == want, "{name}: {:?}", far(&got, &want));
    assert!(want != paint::<u32>(|t| clear(t)));
}

#[test]
fn what_is_upright_is_only_moved() {
    check_upright("nothing", |t, f| f(t));
    check_upright("Scaled", |t, f| f(&mut Scaled::new(t, Scale::dpi(120))));
    check_upright("Offset", |t, f| {
        let there = &mut Offset { target: t, x: 13, y: -7 };
        f(&mut Offset { target: there, x: -13, y: 7 });
    });
    check_upright("both", |t, f| f(&mut Offset { target: &mut Scaled::new(t, Scale::ONE), x: 0, y: 0 }));
}

/// A wrapper that knows nothing of `mask_back` draws the same.
#[test]
fn a_target_may_forget_to_pass_a_mask_on() {
    struct Forgets<'a>(&'a mut dyn Target);
    impl Target for Forgets<'_> {
        fn bounds(&self) -> Rect {
            self.0.bounds()
        }
        fn mirrored(&self) -> bool {
            self.0.mirrored()
        }
        fn clip(&self) -> Rect {
            self.0.clip()
        }
        fn set_clip(&mut self, clip: Rect) {
            self.0.set_clip(clip);
        }
        fn fill(&mut self, r: Rect, color: Rgb) {
            self.0.fill(r, color);
        }
        fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
            self.0.pattern(r, pattern, origin, fg, bg);
        }
        fn invert(&mut self, r: Rect) {
            self.0.invert(r);
        }
        fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
            self.0.mask(x, y, mask, color);
        }
        fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
            self.0.image(x, y, image);
        }
        fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
            self.0.gradient(r, from, to, axis);
        }
    }
    for seed in (1..1500).filter(|s| matches!(s % 13, 3 | 4)) {
        assert!(mirrored::<u32>(|t| exact(&mut Forgets(t), seed)) == mirrored::<u32>(|t| exact(t, seed)), "seed {seed}");
    }
    let glyph = |t: &mut dyn Target| upright(t, PLACE, |t| t.mask(24, 14, &GLYPH, 9));
    assert!(mirrored::<u32>(|t| glyph(&mut Forgets(t))) == mirrored::<u32>(glyph));
}

/// The letters of a mirrored window come to the renderer as they do in one that is not: the same bytes, once.
#[test]
fn a_glyph_is_not_copied() {
    #[derive(Default)]
    struct Heard(Vec<(i32, i32, usize, usize)>);
    impl Target for Heard {
        fn bounds(&self) -> Rect {
            [0, 0, W, SIZE.1]
        }
        fn clip(&self) -> Rect {
            self.bounds()
        }
        fn set_clip(&mut self, _: Rect) {}
        fn fill(&mut self, _: Rect, _: Rgb) {}
        fn pattern(&mut self, _: Rect, _: &Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {}
        fn invert(&mut self, _: Rect) {}
        fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, _: Rgb) {
            self.0.push((x, y, mask.bits.as_ptr() as usize, mask.bits.len()));
        }
        fn mask_back(&mut self, _: i32, _: i32, _: &Mask<'_>, _: Rgb) {
            panic!("a letter turned over");
        }
        fn image(&mut self, _: i32, _: i32, _: &Image<'_>) {}
        fn gradient(&mut self, _: Rect, _: Rgb, _: Rgb, _: Axis) {}
    }
    let mut heard = Heard::default();
    let mirror = &mut Mirror { target: &mut heard, sum: W };
    upright(&mut Scaled::new(mirror, Scale::ONE), PLACE, |t| t.mask(24, 14, &GLYPH, 9));
    assert_eq!(heard.0, [(W - PLACE[2] + 24 - PLACE[0], 14, GLYPH.bits.as_ptr() as usize, GLYPH.bits.len())]);
}

/// Everything on a target of one colour has it, and a letter in a mirrored window is not turned over by it.
#[test]
fn a_target_of_one_colour_gives_it_to_all() {
    let paint = |tinted: bool| {
        let mut data = vec![0u32; (W * SIZE.1) as usize];
        let mut pixels = Pixels::new(&mut data, W, SIZE.1);
        let mirror = &mut Mirror { target: &mut pixels, sum: W };
        let draw = |t: &mut dyn Target, colors: [Rgb; 2]| {
            t.fill([3, 3, 20, 9], colors[0]);
            shape::fill_round(t, [30, 3, 60, 20], Corners::all(5), Brush::Vertical(colors[0], colors[1]), Smoothing::Smooth);
            upright(t, PLACE, |t| t.mask(24, 14, &GLYPH, colors[1]));
        };
        if tinted { draw(&mut Tinted { target: mirror, color: 0x0012_3456 }, [0x00FF_0000, 0x0000_FF00]) } else { draw(mirror, [0x0012_3456; 2]) }
        data
    };
    assert_eq!(paint(true), paint(false));
}

/// A pattern anchored at the corner of the window is noted, also in what is upright: it does not go with what moves.
#[test]
fn a_pattern_of_the_window_is_noted() {
    let noted = |origin: (i32, i32), up: bool| {
        let (mut data, mut noted) = (vec![0u32; (W * SIZE.1) as usize], 0);
        let mut pixels = Pixels::new(&mut data, W, SIZE.1);
        let mirror = &mut Mirror { target: &mut pixels, sum: W };
        let t = &mut Scaled::new(mirror, Scale::ONE);
        let f = |t: &mut dyn Target| t.pattern([3, 3, 20, 20], &[0x55; 8], origin, 1, None);
        if up { upright(t, PLACE, f) } else { f(t) }
        if let Some(n) = t.anchored() {
            noted = *n;
        }
        noted
    };
    assert_eq!([noted((0, 0), false), noted((0, 0), true), noted((3, 3), false), noted((3, 3), true)], [1, 1, 0, 0]);
}

#[test]
fn a_shape_turned_over_twice_is_itself() {
    let (c, s) = (Corners { tl: 1, tr: 2, br: 3, bl: 4 }, Smoothing::Smooth);
    for shape in [
        Shape::Fill([1, 2, 30, 40], c, Brush::Vertical(1, 2), s),
        Shape::Blend([1, 2, 30, 40], c, 1, 9, s),
        Shape::Stroke([1, 2, 30, 40], c, 2, 1, s),
        Shape::Shadow([1, 2, 30, 40], 3, 4, 5, 6),
        Shape::Disc(33, 44, 55, 1, s),
        Shape::Ring(33, 44, 55, 6, 1, s),
        Shape::Arc((33, 44), 55, 6, 20, 77, 1, s),
        Shape::Sweep((33, 44), 55, 6, 60_000, 30_000, 1, s),
        Shape::Line((1, 2), (30, 40), 3, 1, s),
    ] {
        assert_eq!(shape.mirrored(151).mirrored(151), shape);
        assert_ne!(shape.mirrored(151), shape);
    }
}

/// A target that draws on another one and forgets to say that it is mirrored would turn the letters over: this
/// looks for them in the source of every crate. Such a target asks the other one for its bounds.
#[test]
fn every_wrapper_passes_mirrored_on() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut wrappers = Vec::new();
    for file in std::fs::read_dir(crates).unwrap().filter_map(|c| std::fs::read_dir(c.unwrap().path().join("src")).ok()).flatten() {
        let Ok(text) = std::fs::read_to_string(file.unwrap().path()) else { continue };
        for (at, _) in text.match_indices(" Target for ") {
            let block = &text[at..];
            let block = &block[..block.find("\n}").unwrap_or(block.len())];
            let bounds = block.split("fn bounds(&self) -> Rect {").nth(1).and_then(|b| b.split('}').next());
            if bounds.is_some_and(|b| b.contains(".bounds()")) {
                let name = block.split([' ', '<']).nth(3).unwrap().to_owned();
                assert!(block.contains("fn mirrored(&self)"), "{name} does not pass `mirrored` on");
                assert!(block.contains("fn scale(&self)") || name == "Counter", "{name} does not pass `scale` on");
                wrappers.push(name);
            }
        }
    }
    wrappers.sort();
    // that of `Clouded` is in `uui-docs/tests/glass.rs`, and that of `Glazed` in `uui-glass/tests/mirror.rs`
    assert_eq!(wrappers, ["Clouded", "Counter", "Cut", "Glazed", "Mirror", "Offset", "Scaled", "Thin", "Tinted", "Veil", "Veil"], "a new one needs a test of a glyph in it");
}
