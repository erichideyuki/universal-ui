// SPDX-License-Identifier: MPL-2.0

//! What is true of any drawing, whatever it looks like.

use uui_paint::{Brush, Cache, Cap, Color, FillRule, Filter, Glyph, Join, Matrix, Painter, Path, Stop, Stroke};
use uui_render_soft::{Argb, Bands, Pixels, Rgb565, Rgba};
use uui_scene::{Image, ImageAlpha, Mirror, Target, upright};

mod scenes;
use scenes::{Letters, SCENES, SIDE, ball, solid, star};

const LEN: usize = (SIDE * SIDE) as usize;

fn paint(draw: impl FnOnce(&mut Painter<'_>)) -> Vec<u32> {
    let mut pixels = vec![0xFF_FFFF; LEN];
    draw(&mut Painter::new(&mut Pixels::new(&mut pixels, SIDE, SIDE), &mut Cache::new()));
    pixels
}

/// The darkness of a black drawing over white, in pixels.
fn area(pixels: &[u32]) -> f64 {
    pixels.iter().map(|p| f64::from(255 - (p & 0xFF)) / 255.0).sum()
}

fn at(pixels: &[u32], x: i32, y: i32) -> u32 {
    pixels[(y * SIDE + x) as usize]
}

fn rect(r: [f64; 4]) -> Path {
    let mut path = Path::new();
    path.rect(r);
    path
}

#[test]
fn a_rectangle_on_whole_pixels_is_a_fill() {
    for (r, whole) in [([3, 5, 40, 60], [3.0, 5.0, 40.0, 60.0]), ([-9, 80, 200, 81], [-9.0, 80.0, 200.0, 81.0]), ([0, 0, 96, 96], [-1e9, -1e9, 1e9, 1e9])] {
        let mut want = vec![0xFF_FFFF; LEN];
        Pixels::new(&mut want, SIDE, SIDE).fill(r, 0x12_3456);
        assert!(paint(|p| p.fill(&rect(whole), &solid(0x12_3456), FillRule::NonZero)) == want, "{r:?}");
        // and so are the clip of it, and a line as wide as it is high
        assert!(paint(|p| {
            p.clip_rect(whole);
            p.fill(&rect([-50.0, -50.0, 150.0, 150.0]), &solid(0x12_3456), FillRule::EvenOdd);
        }) == want);
        let mut line = Path::new();
        let middle = (whole[1] + whole[3]) / 2.0;
        line.move_to(whole[0], middle).line_to(whole[2], middle);
        assert!(paint(|p| p.stroke(&line, &solid(0x12_3456), &Stroke::new(whole[3] - whole[1]))) == want);
    }
    // a part of a pixel is that part
    let pixels = paint(|p| p.fill(&rect([10.25, 10.5, 12.0, 12.0]), &solid(0), FillRule::NonZero));
    assert_eq!([at(&pixels, 10, 10), at(&pixels, 11, 10), at(&pixels, 10, 11), at(&pixels, 11, 11)].map(|p| 255 - (p & 0xFF)), [96, 128, 191, 255]);
}

#[test]
fn the_area_is_that_of_geometry() {
    let mut circle = Path::new();
    circle.ellipse([8.3, 9.1, 88.3, 89.1]);
    let want = std::f64::consts::PI * 1600.0;
    let got = area(&paint(|p| p.fill(&circle, &solid(0), FillRule::NonZero)));
    assert!((got - want).abs() < 2.5, "{got} for {want}");
    // the line around it, thin or not, has its length times its width
    for width in [0.5, 1.0, 3.0, 9.0] {
        let want = std::f64::consts::PI * 80.0 * width;
        let got = area(&paint(|p| p.stroke(&circle, &solid(0), &Stroke::new(width))));
        assert!((got / want - 1.0).abs() < 0.015, "{width}: {got} for {want}");
    }
    let round = Stroke { cap: Cap::Round, join: Join::Round, ..Stroke::new(10.0) };
    let mut line = Path::new();
    line.move_to(20.0, 30.0).line_to(70.0, 50.0);
    let want = 10.0 * 50f64.hypot(20.0) + 25.0 * std::f64::consts::PI;
    let got = area(&paint(|p| p.stroke(&line, &solid(0), &round)));
    assert!((got - want).abs() < 1.5, "{got} for {want}");
}

#[test]
fn the_rules_differ_where_it_is_gone_around_twice() {
    let (nonzero, evenodd) = (FillRule::NonZero, FillRule::EvenOdd);
    let mut twice = rect([10.0, 10.0, 60.0, 60.0]);
    twice.rect([20.0, 20.0, 50.0, 50.0]);
    let mut hole = rect([10.0, 10.0, 60.0, 60.0]);
    hole.move_to(20.0, 20.0).line_to(20.0, 50.0).line_to(50.0, 50.0).line_to(50.0, 20.0).close();
    let fill = |path: &Path, rule| at(&paint(|p| p.fill(path, &solid(0), rule)), 35, 35);
    assert_eq!([fill(&twice, nonzero), fill(&twice, evenodd), fill(&hole, nonzero), fill(&hole, evenodd)], [0, 0xFF_FFFF, 0xFF_FFFF, 0xFF_FFFF]);
    let middle = |rule| at(&paint(|p| p.fill(&star(), &solid(0), rule)), 48, 50);
    assert_eq!([middle(nonzero), middle(evenodd)], [0, 0xFF_FFFF]);
}

#[test]
fn a_closed_line_has_a_corner_where_an_open_one_ends() {
    let mut path = Path::new();
    path.move_to(20.0, 20.0).line_to(70.0, 20.0).line_to(70.0, 70.0).line_to(20.0, 70.0).line_to(20.0, 20.0);
    let open = paint(|p| p.stroke(&path, &solid(0), &Stroke::new(8.0)));
    path.close();
    let closed = paint(|p| p.stroke(&path, &solid(0), &Stroke::new(8.0)));
    assert_eq!([at(&open, 17, 17), at(&closed, 17, 17), at(&open, 72, 17), at(&closed, 72, 17)], [0xFF_FFFF, 0, 0, 0]);
    // with whole pixels it is the frame, and nothing is painted twice
    let mut frame = rect([16.0, 16.0, 74.0, 74.0]);
    frame.rect([24.0, 24.0, 66.0, 66.0]);
    assert!(closed == paint(|p| p.fill(&frame, &solid(0), FillRule::EvenOdd)));
    let half = Brush::Solid(Color::rgba(0, 100));
    assert!(paint(|p| p.stroke(&path, &half, &Stroke::new(8.0))) == paint(|p| p.fill(&frame, &half, FillRule::EvenOdd)));
    // and between them, off by the rounding of a corner at most
    let moved = |p: &mut Painter<'_>| p.transform(Matrix::translate(0.3, 0.6));
    let (a, b) = (
        paint(|p| {
            moved(p);
            p.stroke(&path, &solid(0), &Stroke::new(8.0));
        }),
        paint(|p| {
            moved(p);
            p.fill(&frame, &solid(0), FillRule::EvenOdd);
        }),
    );
    assert!(a.iter().zip(&b).all(|(a, b)| (a & 0xFF).abs_diff(b & 0xFF) <= 1));
}

#[test]
fn dashes_are_as_long_as_they_say() {
    let mut line = Path::new();
    line.move_to(10.0, 20.0).line_to(90.0, 20.0);
    let dashed = |dash: &[f64], dash_offset: f64| paint(|p| p.stroke(&line, &solid(0), &Stroke { dash, dash_offset, ..Stroke::new(4.0) }));
    let row = |pixels: &[u32]| (10..90).map(|x| if at(pixels, x, 20) == 0 { '#' } else { '.' }).collect::<String>();
    assert_eq!(row(&dashed(&[6.0, 4.0], 0.0)), "######....".repeat(8));
    assert_eq!(row(&dashed(&[6.0, 4.0], 7.0)), "...######.".repeat(8));
    assert_eq!(row(&dashed(&[6.0, 4.0], -3.0)), "...######.".repeat(8));
    assert_eq!(row(&dashed(&[5.0], 0.0)), "#####.....".repeat(8));
    assert_eq!(row(&dashed(&[1.0, 1.0, 6.0], 0.0)), "#.######.#......".repeat(5));
    // what says nothing is a whole line, and what has no end does not take for ever
    for dash in [&[][..], &[0.0, 0.0], &[-1.0, 3.0], &[f64::NAN], &[1e-12, 1e-12]] {
        assert_eq!(row(&dashed(dash, 0.0)), "#".repeat(80), "{dash:?}");
    }
    // a dash goes on around a corner
    let path = Path::from_svg("M10 10H30V30").unwrap();
    let pixels = paint(|p| p.stroke(&path, &solid(0), &Stroke { dash: &[12.0, 5.0, 10.0, 100.0], ..Stroke::new(2.0) }));
    assert_eq!([(21, 9), (24, 9), (28, 9), (30, 9), (30, 16), (30, 18)].map(|(x, y)| at(&pixels, x, y) == 0), [true, false, true, true, true, false]);
}

/// Dashes that are not seen are not worked out, and those that are seen are the same ones.
#[test]
fn a_very_long_line_has_the_dashes_of_a_short_one() {
    for cap in [Cap::Butt, Cap::Round, Cap::Square] {
        let across = |from: f64, to: f64| {
            let mut line = Path::new();
            line.move_to(from, 30.0).line_to(to, 30.0);
            paint(|p| p.stroke(&line, &solid(0), &Stroke { cap, dash: &[9.0, 16.0], ..Stroke::new(6.0) }))
        };
        assert!(across(-100_000.0, 100_000.0) == across(-100.0, 200.0), "{cap:?}");
    }
    // the ends of these are so large that no gap is seen; one by one they were a hundred thousand half circles
    let mut line = Path::new();
    line.move_to(-1e6, 48.0).line_to(1e6, 48.0);
    let line = |dash: &[f64]| paint(|p| p.stroke(&line, &solid(0), &Stroke { cap: Cap::Round, dash, ..Stroke::new(1e5) }));
    assert!(line(&[62.0, 38.0]) == line(&[]));
}

/// A letter that is as large as a page is drawn, and not kept.
#[test]
fn a_letter_larger_than_a_letter_takes_no_memory() {
    struct Wide;
    impl uui_paint::GlyphSource for Wide {
        fn units_per_em(&self, _: u32) -> f64 {
            1000.0
        }
        fn outline(&self, _: u32, _: u32, path: &mut Path) {
            path.rect([0.0, 0.0, 40_000.0, 40_000.0]);
        }
    }
    let (mut cache, mut pixels) = (Cache::new(), vec![0xFF_FFFF; LEN]);
    // its origin is far to the left, and it reaches the drawing
    Painter::new(&mut Pixels::new(&mut pixels, SIDE, SIDE), &mut cache).glyphs(&Wide, 0, 100.0, &solid(0), &[Glyph { id: 1, x: -3950.0, y: 90.0 }]);
    assert_eq!([at(&pixels, 49, 5), at(&pixels, 51, 5), at(&pixels, 49, 91)], [0, 0xFF_FFFF, 0xFF_FFFF]);
    assert!(cache.glyph_bytes() < 1000);
}

#[test]
fn a_clip_by_a_path_is_the_path() {
    let all = rect([-10.0, -10.0, 200.0, 200.0]);
    for rule in [FillRule::NonZero, FillRule::EvenOdd] {
        let clipped = paint(|p| {
            p.clip_path(&star(), rule);
            p.fill(&all, &solid(0x20_4060), FillRule::NonZero);
        });
        assert!(clipped == paint(|p| p.fill(&star(), &solid(0x20_4060), rule)));
    }
    // two are what is in both, whatever the order, and one ends with its restore
    let two = |a: [f64; 4], b: [f64; 4]| {
        paint(|p| {
            p.save();
            p.clip_rect(a);
            p.clip_path(&rect(b), FillRule::NonZero);
            p.fill(&all, &solid(0), FillRule::NonZero);
            p.restore();
            p.fill(&rect([0.0, 90.0, 96.0, 96.0]), &solid(0), FillRule::NonZero);
        })
    };
    let mut want = rect([20.0, 10.0, 50.0, 40.0]);
    want.rect([0.0, 90.0, 96.0, 96.0]);
    let want = paint(|p| p.fill(&want, &solid(0), FillRule::NonZero));
    assert!(two([10.0, 10.0, 50.0, 70.0], [20.0, 0.0, 90.0, 40.0]) == want && two([20.0, 0.0, 90.0, 40.0], [10.0, 10.0, 50.0, 70.0]) == want);
    // nothing shows in an empty one, and the target has its own clip back
    let mut pixels = vec![7; LEN];
    let mut t = Pixels::new(&mut pixels, SIDE, SIDE);
    t.set_clip([5, 5, 50, 50]);
    let mut cache = Cache::new();
    let mut p = Painter::new(&mut t, &mut cache);
    p.clip_rect([60.0, 5.0, 90.0, 40.0]);
    p.fill(&all, &solid(0), FillRule::NonZero);
    p.glyphs(&Letters, 0, 40.0, &solid(0), &[Glyph { id: 0, x: 62.0, y: 30.0 }]);
    assert_eq!(p.view(), None);
    drop(p);
    assert_eq!(t.clip(), [5, 5, 50, 50]);
    assert!(pixels.iter().all(|p| *p == 7));
}

#[test]
fn a_letter_in_a_clip_is_cut_as_a_path_is() {
    // a large letter has no mask and is a path; here both go through the same clip, over half of the letter
    let half = [0.0, 0.0, 40.5, 96.0];
    let letter = |p: &mut Painter<'_>| p.glyphs(&Letters, 1, 80.0, &solid(0), &[Glyph { id: 5, x: 10.0, y: 80.0 }]);
    let whole = paint(letter);
    let cut = paint(|p| {
        p.clip_rect(half);
        letter(p);
    });
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (whole, cut) = (255 - (at(&whole, x, y) & 0xFF), 255 - (at(&cut, x, y) & 0xFF));
            match x {
                0..40 => assert_eq!(whole, cut),
                40 => assert!(cut.abs_diff(whole / 2) <= 1),
                _ => assert_eq!(cut, 0),
            }
        }
    }
}

#[test]
fn a_picture_at_its_size_is_itself() {
    let pixels = ball();
    let image = Image { width: 24, height: 24, stride: 24, alpha: ImageAlpha::Premultiplied, pixels: &pixels };
    let all = [0.0, 0.0, 24.0, 24.0];
    let mut want = vec![0xFF_FFFF; LEN];
    Pixels::new(&mut want, SIDE, SIDE).image(7, 9, &image);
    for filter in [Filter::Nearest, Filter::Smooth] {
        assert!(paint(|p| p.image(&image, all, [7.0, 9.0, 31.0, 33.0], filter)) == want, "{filter:?}");
        // four turns of a quarter around its middle
        assert!(paint(|p| {
            for _ in 0..4 {
                p.transform(Matrix::translate(-19.0, -21.0).then(&Matrix::rotate(90.0)).then(&Matrix::translate(19.0, 21.0)));
            }
            p.image(&image, all, [7.0, 9.0, 31.0, 33.0], filter);
        }) == want);
    }
    // a quarter of a turn puts each pixel in its place
    let turned = paint(|p| {
        p.transform(Matrix::new(0.0, 1.0, -1.0, 0.0, 40.0, 0.0));
        p.image(&image, all, [0.0, 0.0, 24.0, 24.0], Filter::Smooth);
    });
    let straight = paint(|p| p.image(&image, all, all, Filter::Smooth));
    assert!((0..24).all(|y| (0..24).all(|x| at(&straight, x, y) == at(&turned, 39 - y, x))));
}

#[test]
fn a_smaller_picture_is_the_mean_of_it() {
    // black and white one by one: gray at any size, with no bands
    let pixels: Vec<u32> = (0..320 * 320).map(|i| if (i % 320 + i / 320) % 2 == 0 { 0 } else { 0xFF_FFFF }).collect();
    let image = Image { width: 320, height: 320, stride: 320, alpha: ImageAlpha::Opaque, pixels: &pixels };
    for side in [80.0, 53.0, 20.0, 1.0] {
        let small = paint(|p| p.image(&image, [0.0, 0.0, 320.0, 320.0], [8.0, 8.0, 8.0 + side, 8.0 + side], Filter::Smooth));
        for i in 0..side as i32 * side as i32 {
            let v = at(&small, 8 + i % side as i32, 8 + i / side as i32) & 0xFF;
            assert!(v.abs_diff(128) <= 3, "{side}: {v} at {i}");
        }
    }
    // one colour stays that colour, larger, smaller and turned
    let image = Image { pixels: &vec![0x89_ABCD; 320 * 320], ..image };
    for (scale, turn) in [(0.013, 0.0), (0.2, 0.0), (0.2, 31.0), (3.7, 0.0), (1.0, 45.0)] {
        let pixels = paint(|p| {
            p.transform(Matrix::rotate(turn).then(&Matrix::scale(scale, scale)).then(&Matrix::translate(48.0, 48.0)));
            p.image(&image, [0.0, 0.0, 320.0, 320.0], [-160.0, -160.0, 160.0, 160.0], Filter::Smooth);
        });
        assert_eq!(at(&pixels, 48, 48), 0x89_ABCD, "{scale} {turn}");
    }
    // a part has nothing of what is around it
    let mut pixels = vec![0xFF_0000; 9];
    pixels[4] = 0x00_00FF;
    let image = Image { width: 3, height: 3, stride: 3, alpha: ImageAlpha::Opaque, pixels: &pixels };
    let part = paint(|p| p.image(&image, [1.0, 1.0, 2.0, 2.0], [0.0, 0.0, 96.0, 96.0], Filter::Smooth));
    assert!(part.iter().all(|p| *p == 0x00_00FF));
}

#[test]
fn a_group_has_one_opacity() {
    let two = |p: &mut Painter<'_>| {
        p.fill(&rect([10.0, 10.0, 60.0, 60.0]), &solid(0xFF_0000), FillRule::NonZero);
        p.fill(&rect([30.0, 30.0, 80.0, 80.0]), &solid(0x00_00FF), FillRule::NonZero);
    };
    let near = |a: u32, b: u32| (0..3).all(|i| (a >> (i * 8) & 0xFF).abs_diff(b >> (i * 8) & 0xFF) <= 1);
    let pixels = paint(|p| p.group(0.5, two));
    // what is below in the group does not show through what is above
    assert!(near(at(&pixels, 20, 20), 0xFF_7F7F) && near(at(&pixels, 40, 40), 0x7F_7FFF) && near(at(&pixels, 70, 70), 0x7F_7FFF));
    assert!(paint(|p| p.group(1.0, two)) == paint(two) && paint(|p| p.group(0.0, two)) == paint(|_| {}));
    // the opacity around it counts once, and what is inside ends with it
    let pixels = paint(|p| {
        p.opacity(0.5);
        p.group(0.5, |p| {
            p.save();
            p.save();
            p.clip_rect([0.0, 0.0, 50.0, 50.0]);
            two(p);
        });
        p.fill(&rect([90.0, 90.0, 96.0, 96.0]), &solid(0), FillRule::NonZero);
    });
    assert!(near(at(&pixels, 40, 40), 0xBF_BFFF) && at(&pixels, 70, 70) == 0xFF_FFFF && near(at(&pixels, 93, 93), 0x7F_7F7F), "{:06x}", at(&pixels, 40, 40));
}

#[test]
fn a_gradient_has_its_colours_at_its_places() {
    let stops = [Stop { at: 0.0, color: Color::rgb(0) }, Stop { at: 0.5, color: Color::rgb(0xFF_0000) }, Stop { at: 0.5, color: Color::rgb(0x00_00FF) }, Stop { at: 1.0, color: Color::rgb(0x00_00FF) }];
    let pixels = paint(|p| p.fill(&rect([0.0, 0.0, 96.0, 96.0]), &Brush::Linear { from: (8.0, 0.0), to: (88.0, 0.0), stops: &stops }, FillRule::NonZero));
    assert_eq!([0, 7, 47, 48, 95].map(|x| at(&pixels, x, 50)), [0, 0, 0xFC_0000, 0x00_00FF, 0x00_00FF]);
    assert!((9..48).all(|x| at(&pixels, x, 3) > at(&pixels, x - 1, 3)));
    let pixels = paint(|p| p.fill(&rect([0.0, 0.0, 96.0, 96.0]), &Brush::Radial { center: (48.0, 48.0), radius: 40.0, stops: &stops }, FillRule::NonZero));
    assert_eq!([(48, 48), (48, 29), (48, 26), (0, 0)].map(|(x, y)| at(&pixels, x, y) & 0xFF), [0, 0, 255, 255]);
    assert_eq!(at(&pixels, 30, 40), at(&pixels, 65, 55));
}

/// By strips of any height, in any format, and in any rectangle, what is painted is what is painted at once.
#[test]
fn strips_are_the_whole() {
    fn check<P: uui_render_soft::Pixel>() {
        let mut cache = Cache::new();
        for (name, scene) in SCENES {
            let mut whole = vec![P::new(0xFF_FFFF); LEN];
            scene(&mut Painter::new(&mut Pixels::new(&mut whole, SIDE, SIDE), &mut cache));
            for (rows, dirty) in [(1, [0, 0, 96, 96]), (7, [0, 0, 96, 96]), (32, [0, 0, 96, 96]), (5, [13, 9, 71, 88]), (200, [37, 40, 38, 95]), (9, [50, 0, 96, 50])] {
                let mut screen = [P::new(0xFF_FFFF); LEN];
                Bands::<P>::with(rows, 1 << 20).paint((SIDE, SIDE), &[dirty], 0xFF_FFFF, |t| scene(&mut Painter::new(t, &mut cache)), |r, pixels, stride| {
                    for (y, row) in (r[1]..r[3]).zip(pixels.chunks_exact(stride)) {
                        screen[(y * SIDE + r[0]) as usize..][..row.len()].copy_from_slice(row);
                    }
                });
                for y in dirty[1]..dirty[3] {
                    let line = (y * SIDE + dirty[0]) as usize..(y * SIDE + dirty[2]) as usize;
                    assert!(whole[line.clone()] == screen[line], "{name}, strips of {rows}, {dirty:?}, row {y}");
                }
            }
        }
    }
    check::<u32>();
    check::<Rgba>();
    check::<Rgb565>();
    check::<Argb>();
}

#[test]
fn the_cache_changes_no_pixel_and_keeps_its_limit() {
    let page = |p: &mut Painter<'_>| {
        for size in 8..30 {
            let glyphs: Vec<Glyph> = (0..30).map(|i| Glyph { id: i, x: f64::from(i) * 3.3, y: f64::from(size) * 3.0 }).collect();
            p.glyphs(&Letters, 0, f64::from(size), &solid(0), &glyphs);
        }
    };
    let want = paint(page);
    let mut cache = Cache::with_limit(20_000);
    for _ in 0..3 {
        let mut pixels = vec![0xFF_FFFF; LEN];
        page(&mut Painter::new(&mut Pixels::new(&mut pixels, SIDE, SIDE), &mut cache));
        assert!(pixels == want);
        assert!(cache.glyph_bytes() <= 20_000, "{}", cache.glyph_bytes());
    }
    let mut cache = Cache::new();
    let mut made = Vec::new();
    for _ in 0..2 {
        let mut pixels = vec![0xFF_FFFF; LEN];
        page(&mut Painter::new(&mut Pixels::new(&mut pixels, SIDE, SIDE), &mut cache));
        made.push(cache.glyphs_made());
    }
    assert!(made[0] > 300 && made[1] == made[0], "{made:?}");
}

/// Numbers that make no sense draw nothing that matters, and stop nothing.
#[test]
fn wild_numbers_do_no_harm() {
    let wild = [0.0, -0.0, 1e-300, 1e300, -1e300, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e9, -3.7e6, 0.1];
    for (i, a) in wild.into_iter().enumerate() {
        for (j, b) in wild.into_iter().enumerate() {
            let c = wild[(i * 3 + j) % wild.len()];
            paint(|p| {
                let mut path = Path::new();
                path.move_to(a, 4.0).line_to(50.0, b).quadratic_to(c, a, 60.0, 80.0).cubic_to(1.0, 2.0, b, 3.0, 10.0, c).arc_to(a, b, c, true, false, 30.0, 30.0).ellipse([a, 0.0, 40.0, b]);
                let stroke = Stroke { width: b.abs().min(1e4), dash: &[a, 2.0], dash_offset: c, miter_limit: a, join: Join::Round, cap: Cap::Round };
                p.save();
                p.transform(Matrix::new(1.0, c, 0.0, 1.0, a, 0.0));
                p.fill(&path, &solid(0), FillRule::NonZero);
                p.stroke(&path, &solid(0), &stroke);
                p.restore();
                p.stroke(&path, &Brush::Linear { from: (a, b), to: (c, 0.0), stops: &scenes::STOPS }, &stroke);
                p.fill(&path, &Brush::Radial { center: (a, b), radius: c, stops: &scenes::STOPS }, FillRule::EvenOdd);
                p.fill(&path, &Brush::Linear { from: (0.0, 0.0), to: (1.0, 0.0), stops: &[] }, FillRule::EvenOdd);
                let image = Image { width: 1, height: 1, stride: 1, alpha: ImageAlpha::Opaque, pixels: &[5] };
                p.image(&image, [a, b, c, 1.0], [0.0, a, b, 50.0], Filter::Smooth);
                p.image(&image, [0.0, 0.0, 1.0, 1.0], [0.0, a, b, 50.0], Filter::Smooth);
                p.glyphs(&Letters, 0, a, &solid(0), &[Glyph { id: 1, x: b, y: c }]);
                p.glyphs(&Letters, 0, 12.0, &solid(0), &[Glyph { id: 1, x: b, y: c }]);
                p.clip_rect([a, b, c, 9.0]);
                p.group(c, |p| p.fill(&path, &solid(0), FillRule::NonZero));
            });
        }
    }
}

/// In a window from right to left a drawing that must keep its sides is drawn upright, at the other side.
#[test]
fn a_drawing_is_upright_in_a_mirror() {
    for (name, scene) in SCENES {
        let mut want = vec![0xFF_FFFF; 2 * LEN];
        let mut got = want.clone();
        let (size, r) = ((2 * SIDE, SIDE), [0, 0, SIDE, SIDE]);
        let mut cache = Cache::new();
        let draw = |t: &mut dyn Target, x: i32, cache: &mut Cache| {
            let mut p = Painter::new(t, cache);
            p.transform(Matrix::translate(x.into(), 0.0));
            p.clip_rect([0.0, 0.0, SIDE.into(), SIDE.into()]);
            scene(&mut p);
        };
        draw(&mut Pixels::new(&mut want, size.0, size.1), SIDE, &mut cache);
        let mut t = Pixels::new(&mut got, size.0, size.1);
        upright(&mut Mirror { target: &mut t, sum: size.0 }, r, |t| draw(t, 0, &mut cache));
        assert!(want == got, "{name}");
    }
}
