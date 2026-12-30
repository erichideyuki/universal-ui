// SPDX-License-Identifier: MPL-2.0

//! Painting by strips gives the pixels of painting at once, whatever the size
//! of a strip and the format, and touches nothing outside what changed.

use uui_render_soft::{Argb, Bands, Pixel, Pixels, Rgb565, Rgba};
use uui_scene::{Mask, MaskDepth, Rect, Target};

mod drawing;
use drawing::{Random, SIZE, draw};

fn strips<P: Pixel>(limits: (i32, usize), dirty: &[Rect], seed: u32) -> Vec<P> {
    // what is not painted has a colour of its own
    let mut screen = vec![P::new(0x12_3456); (SIZE.0 * SIZE.1) as usize];
    let mut bands = Bands::<P>::with(limits.0, limits.1);
    // twice: the second uses the memory of the first
    for seed in [seed ^ 0x55, seed] {
        bands.paint(SIZE, dirty, 0xFF_FFFF, |t| draw(t, seed), |r, pixels, stride| {
            assert!(r[3] - r[1] == 1 || (r[3] - r[1] <= limits.0 && size_of_val(pixels) <= limits.1), "{r:?}");
            for (y, row) in (r[1]..r[3]).zip(pixels.chunks_exact(stride)) {
                screen[(y * SIZE.0 + r[0]) as usize..][..row.len()].copy_from_slice(row);
            }
        });
    }
    screen
}

fn same<P: Pixel>() {
    for seed in 1..60 {
        let mut random = Random(seed * 7919);
        let (x, y) = (random.from(0, 100), random.from(0, 80));
        let dirty = if seed % 2 == 0 { [[0, 0, SIZE.0, SIZE.1]].to_vec() } else { [[x, y, x + 41, y + 57], [0, 0, 30, 9]].to_vec() };
        let mut whole = vec![P::new(0x12_3456); (SIZE.0 * SIZE.1) as usize];
        let mut t = Pixels::new(&mut whole, SIZE.0, SIZE.1);
        for r in &dirty {
            t.set_clip(*r);
            t.fill(*r, 0xFF_FFFF);
            draw(&mut t, seed);
        }
        for limits in [(1000, 1 << 20), (16, 1 << 20), (7, 1 << 20), (64, 3000), (1, 1)] {
            let strips = strips::<P>(limits, &dirty, seed);
            let wrong = (0..whole.len()).find(|i| whole[*i] != strips[*i]).map(|i| (i as i32 % SIZE.0, i as i32 / SIZE.0));
            assert_eq!(wrong, None, "seed {seed}, strips {limits:?}, {dirty:?}");
        }
    }
}

#[test]
fn strips_are_the_whole_in_32_bits() {
    same::<u32>();
}

#[test]
fn strips_are_the_whole_in_the_order_of_a_canvas() {
    same::<Rgba>();
}

#[test]
fn strips_are_the_whole_in_16_bits() {
    same::<Rgb565>();
}

#[test]
fn the_canvas_has_the_same_colours() {
    let dirty = [[0, 0, SIZE.0, SIZE.1]];
    let (a, b) = (strips::<u32>((16, 1 << 20), &dirty, 5), strips::<Rgba>((16, 1 << 20), &dirty, 5));
    assert!(a.iter().zip(&b).all(|(a, b)| a.rgb() == b.rgb() && b.0 >> 24 == 255));
}

/// The strip keeps its length from a paint to the next one: nothing of what was in it may show, and the host gets as many
/// pixels as the rectangle has.
#[test]
fn a_small_paint_after_a_large_one_is_only_its_own() {
    let mut bands = Bands::<u32>::with(16, 1 << 20);
    for (i, r) in [[0, 0, 60, 40], [3, 2, 10, 9], [0, 0, 50, 16], [5, 5, 6, 6], [0, 0, 60, 40]].into_iter().enumerate() {
        let (back, mut seen) = (i as u32 + 1, 0);
        bands.paint((60, 40), &[r], back, |_| {}, |to, pixels, stride| {
            assert_eq!((stride as i32, pixels.len() as i32), (r[2] - r[0], (r[2] - r[0]) * (to[3] - to[1])));
            assert!(pixels.iter().all(|p| *p == back));
            seen += pixels.len();
        });
        assert_eq!(seen as i32, (r[2] - r[0]) * (r[3] - r[1]));
    }
}

#[test]
fn a_repeated_glyph_is_kept_once() {
    let glyph = [9u8; 400];
    let mut bands = Bands::<u32>::with(16, 1 << 20);
    let mut paint = |many: i32| {
        bands.release();
        bands.paint((800, 600), &[[0, 0, 800, 600]], 0, |t| {
            (0..many).for_each(|i| t.mask(i % 40 * 20, i / 40 * 20, &Mask { width: 20, height: 20, stride: 20, depth: MaskDepth::A8, bits: &glyph }, 1));
        }, |_, _, _| {});
        bands.memory()
    };
    let (few, many) = (paint(10), paint(1000));
    assert!(many - few < 1000 * 48, "{few} and {many} bytes");
}

#[test]
fn a_veil_is_a_mask_of_one_coverage() {
    fn same<P: Pixel>() {
        for (alpha, color) in (0..=255u8).flat_map(|a| [(a, 0), (a, 0x12_80FE)]) {
            let below = || (0..64u32).map(|i| P::new(i * 0x04_0304)).collect::<Vec<P>>();
            let (mut veil, mut mask) = (below(), below());
            P::veil(&mut veil, color, alpha);
            P::cover(&mut mask, &[alpha; 64], color);
            assert_eq!(veil, mask, "{alpha} of {color:06x}");
        }
    }
    same::<u32>();
    same::<Rgba>();
    same::<Rgb565>();
}

#[test]
fn a_group_has_one_opacity_for_all_that_is_in_it() {
    fn check<P: Pixel>() {
        for limits in [(1000, 1 << 20), (7, 1 << 20)] {
            let paint = |alpha: Option<u8>| {
                let (mut screen, mut bands) = (vec![P::default(); 40 * 30], Bands::<P>::with(limits.0, limits.1));
                bands.paint((40, 30), &[[0, 0, 40, 30]], 0xFFFFFF, |t| {
                    let grouped = alpha.is_some_and(|_| t.begin_group([5, 5, 35, 25]));
                    assert_eq!(grouped, alpha.is_some());
                    // all of it is covered twice, and a fill of all of a strip hides nothing in a group
                    t.set_clip([5, 5, 35, 25]);
                    t.fill([0, 0, 40, 30], 0x0000FF);
                    t.fill([10, 0, 40, 30], 0xFF0000);
                    t.set_clip([0, 0, 40, 30]);
                    if let Some(alpha) = alpha {
                        t.end_group(alpha);
                    }
                }, |r, pixels, stride| {
                    for (y, row) in (r[1]..r[3]).zip(pixels.chunks_exact(stride)) {
                        screen[(y * 40 + r[0]) as usize..][..row.len()].copy_from_slice(row);
                    }
                });
                screen
            };
            assert_eq!(paint(Some(255)), paint(None));
            assert!(paint(Some(0)).iter().all(|p| *p == P::new(0xFFFFFF)));
            let half = paint(Some(128));
            let near = |at: usize, want: u32| (0..3).all(|c| (half[at].rgb() >> (c * 8) & 0xFF).abs_diff(want >> (c * 8) & 0xFF) < 9);
            assert!(near(6 * 40 + 6, 0x8080FF) && near(6 * 40 + 20, 0xFF8080) && near(2 * 40 + 2, 0xFFFFFF), "{:?}", half[6 * 40 + 20]);
        }
    }
    check::<u32>();
    check::<Rgba>();
    check::<Rgb565>();
}

/// A movement ends, and so does the memory it took.
#[test]
fn the_memory_of_a_group_is_given_back() {
    let mut bands = Bands::<u32>::new();
    let mut paint = |group: bool| {
        bands.paint((300, 300), &[[0, 0, 300, 300]], 0, |t| {
            if group && t.begin_group([0, 0, 300, 300]) {
                t.fill([0, 0, 50, 300], 9);
                t.end_group(80);
            }
        }, |_, _, _| {});
        bands.memory()
    };
    let before = paint(false);
    assert!(paint(true) > before + 60_000);
    assert!(paint(false) < before + 1000);
}

/// A picture drawn over nothing and shown over a colour is what is drawn over the colour, up to the rounding of the second mix.
#[test]
fn what_is_drawn_apart_is_the_same_when_it_is_shown() {
    for seed in 1..40 {
        // `invert` depends on what is below, and is not a drawing over it
        let paint = |t: &mut dyn Target| {
            let mut random = Random(seed * 7919);
            for _ in 0..5 {
                let (r, a) = (random.rect(), random.from(0, 1 << 24) as u32);
                match random.from(0, 3) {
                    0 => t.veil(r, a, random.0 as u8),
                    1 => uui_scene::shape::fill_round(t, r, uui_scene::shape::Corners::all(9), uui_scene::shape::Brush::Solid(a), uui_scene::shape::Smoothing::Smooth),
                    _ => t.image(r[0], r[1], &uui_scene::Image { width: 2, height: 1, stride: 2, alpha: uui_scene::ImageAlpha::Premultiplied, pixels: &[0x8040_2010, 0x3000_0030] }),
                }
            }
            if t.begin_group([10, 10, 90, 90]) {
                t.fill([20, 20, 80, 80], 0x40_80C0);
                t.end_group(100);
            }
        };
        let len = (SIZE.0 * SIZE.1) as usize;
        let (mut apart, mut below, mut direct) = (vec![Argb::default(); len], vec![0xC0_A080u32; len], vec![0xC0_A080u32; len]);
        paint(&mut Pixels::new(&mut apart, SIZE.0, SIZE.1));
        assert!(apart.iter().all(|p| (0..3).all(|i| p.0 >> (i * 8) & 0xFF <= p.0 >> 24)), "a colour is brighter than its opacity");
        let pixels: Vec<u32> = apart.iter().map(|p| p.0).collect();
        Pixels::new(&mut below, SIZE.0, SIZE.1).image(0, 0, &uui_scene::Image { width: SIZE.0, height: SIZE.1, stride: SIZE.0 as usize, alpha: uui_scene::ImageAlpha::Premultiplied, pixels: &pixels });
        paint(&mut Pixels::new(&mut direct, SIZE.0, SIZE.1));
        let far = below.iter().zip(&direct).flat_map(|(a, b)| (0..3).map(move |i| (a >> (i * 8) & 0xFF).abs_diff(b >> (i * 8) & 0xFF))).max().unwrap();
        assert!(far <= 3, "seed {seed}: {far}");
    }
}
