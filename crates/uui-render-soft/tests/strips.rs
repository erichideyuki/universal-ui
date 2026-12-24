// SPDX-License-Identifier: MPL-2.0

//! Painting by strips gives the pixels of painting at once, whatever the size
//! of a strip and the format, and touches nothing outside what changed.

use uui_render_soft::{Bands, Pixel, Pixels, Rgb565, Rgba};
use uui_scene::shape::{self, Brush, Corners, Smoothing, intersect};
use uui_scene::{Axis, Image, ImageAlpha, Mask, MaskDepth, Rect, Target};

const SIZE: (i32, i32) = (150, 110);

struct Random(u32);

impl Random {
    fn from(&mut self, low: i32, high: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        low + (self.0 % (high - low) as u32) as i32
    }

    fn rect(&mut self) -> Rect {
        let (x, y) = (self.from(-20, 130), self.from(-20, 100));
        // some take all of the window
        if self.from(0, 12) == 0 { [-1, -1, 200, 200] } else { [x, y, x + self.from(0, 90), y + self.from(0, 90)] }
    }
}

/// The same drawing for the same seed: every operation, with clips.
fn draw(t: &mut dyn Target, seed: u32) {
    let mut random = Random(seed);
    let bits: Vec<u8> = (0..40 * 20).map(|_| [0, 0, 255, 255, random.from(0, 256)][random.0 as usize % 5] as u8).collect();
    let image: Vec<u32> = (0..30 * 20).map(|_| random.0.wrapping_add(random.from(0, 1 << 30) as u32)).map(|p| p & 0xFF00_0000 | ((p & 0xFF_FFFF) * (p >> 24) / 255) & 0x3F_3F3F).collect();
    let whole = t.clip();
    let mut groups = 0;
    for _ in 0..60 {
        // groups open and close among the rest, some inside others
        match random.from(0, 12) {
            0 => groups += i32::from(t.begin_group(random.rect())),
            1 if groups > 0 => {
                t.end_group([0, 255, random.from(0, 256) as u8][random.from(0, 3) as usize]);
                groups -= 1;
            }
            _ => {}
        }
        if random.from(0, 4) == 0 {
            let r = random.rect();
            t.set_clip(intersect(whole, r));
        } else {
            t.set_clip(whole);
        }
        let (r, a, b) = (random.rect(), random.from(0, 1 << 24) as u32, random.from(0, 1 << 24) as u32);
        let (x, y) = (r[0], r[1]);
        match random.from(0, 11) {
            0 | 1 => t.fill(r, a),
            2 => t.pattern(r, &[0xAA, 0x55, 0xF0, 0x0F, 1, 2, 3, 4], (x, 3), a, (b & 1 == 0).then_some(b)),
            3 => t.invert(r),
            // the same glyph many times, and parts of it
            4 => t.mask(x, y, &Mask { width: 33, height: 20, stride: 40, depth: MaskDepth::A8, bits: &bits }, a),
            5 => t.mask(x, y, &Mask { width: 33, height: 20, stride: 5, depth: MaskDepth::A1, bits: &bits[..100] }, a),
            6 => t.image(x, y, &Image { width: 28, height: 20, stride: 30, alpha: if b & 1 == 0 { ImageAlpha::Opaque } else { ImageAlpha::Premultiplied }, pixels: &image }),
            7 => t.gradient(r, a, b, if b & 1 == 0 { Axis::Vertical } else { Axis::Horizontal }),
            8 => t.veil(r, a, b as u8),
            9 => shape::fill_round(t, r, Corners::all(9), Brush::Vertical(a, b), Smoothing::Smooth),
            _ => {
                shape::shadow(t, r, 6, 9, 2, 80);
                shape::blend_round(t, r, Corners::top(12), a, 120, Smoothing::Smooth);
                shape::stroke_round(t, r, Corners::all(12), 2, b, Smoothing::Smooth);
                shape::line16(t, (x * 16, y * 16), (r[2] * 16, r[3] * 16), 30, a, Smoothing::Smooth);
                shape::polygon16(t, &[(x * 16, y * 16), (r[2] * 16, y * 16 + 100), (x * 16 + 90, r[3] * 16)], b, Smoothing::Smooth);
                shape::arc16(t, (x * 16, y * 16), 200, 40, 30, 150, b, Smoothing::Smooth);
            }
        }
    }
    (0..groups).for_each(|i| t.end_group(100 + i as u8));
    t.set_clip(whole);
}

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
