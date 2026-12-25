// SPDX-License-Identifier: MPL-2.0

//! `Paint::in_clips` against its definition: what is drawn, once for each clip.

use std::cell::Cell;
use std::rc::Rc;

use uui_core::shape::{Brush, Corners, Shape, Smoothing, arc16, blend_round, blend_stroke, disc16, fill_round, intersect, line16, polygon16, ring16, shadow, stroke_round, sweep16};
use uui_core::*;
use uui_render_soft::Pixels;
use uui_scene::{Axis, Image, ImageAlpha, Mask, MaskDepth, Pattern8};
use uui_testkit::{Plain, ui};

const SIZE: (i32, i32) = (64, 48);
const PLACE: Rect = [6, 5, 57, 42];
const BACK: Rgb = 0x406080;

/// What is the same turned over before it is sampled, and after, over the corners and away from them.
fn draw_even(t: &mut dyn Target) {
    let all = [0, 0, SIZE.0, SIZE.1];
    t.fill(all, 0xF0F0E0);
    t.pattern([0, 20, 30, 48], &[0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55], (0, 0), 0x102030, None);
    t.gradient([30, 0, 64, 12], 0xFF0000, 0x0000FF, Axis::Vertical);
    fill_round(t, [8, 8, 40, 24], Corners::all(6), Brush::Solid(0x209040), Smoothing::Smooth);
    fill_round(t, [2, 26, 50, 46], Corners::all(5), Brush::Vertical(0xFFFFFF, 0x808080), Smoothing::Smooth);
    blend_round(t, [30, 10, 60, 44], Corners::all(9), 0x8000FF, 90, Smoothing::Smooth);
    stroke_round(t, PLACE, Corners::all(4), 2, 0x000000, Smoothing::Smooth);
    shadow(t, [14, 14, 36, 30], 4, 5, 2, 90);
    t.veil([0, 4, 64, 9], 0xFF8000, 120);
    blend_stroke(t, [10, 30, 34, 40], Corners { tl: 5, tr: 2, br: 4, bl: 0 }, 3, 0xFF00FF, 140, Smoothing::Smooth);
    disc16(t, 50 * 16 + 3, 36 * 16 + 9, 7 * 16 + 5, 0xC02020, Smoothing::Smooth);
    disc16(t, 9 * 16 + 5, 11 * 16 + 1, 3 * 16 + 2, 0xC0F020, Smoothing::Hard);
    ring16(t, 24 * 16 + 11, 20 * 16 + 6, 8 * 16 + 3, 27, 0x7010F0, Smoothing::Smooth);
    line16(t, (3 * 16 + 5, 9 * 16), (55 * 16 + 2, 39 * 16 + 7), 25, 0x305000, Smoothing::Smooth);
    t.mask(5, 6, &Mask { width: 8, height: 3, stride: 8, depth: MaskDepth::A8, bits: &[200; 24] }, 0x00FFFF);
    upright(t, [44, 30, 60, 46], |t| t.mask(46, 33, &Mask { width: 11, height: 5, stride: 2, depth: MaskDepth::A1, bits: &[0xF0, 0, 0x80, 0, 0xE0, 0x20, 0x80, 0, 0xFF, 0xE0] }, 0));
    let pixels: Vec<u32> = (0..36).map(|i| 0xFF00_0000 | (i * 0x0007_0301)).collect();
    t.image(4, 36, &Image { width: 6, height: 6, stride: 6, alpha: ImageAlpha::Opaque, pixels: &pixels });
    t.invert([20, 0, 28, 48]);
    // under a clip of its own, as a text
    let old = t.clip();
    t.set_clip(intersect(old, [2, 14, 22, 37]));
    t.fill([0, 10, 60, 40], 0x506070);
    t.set_clip(old);
}

/// All that a target can be asked for.
fn draw(t: &mut dyn Target) {
    draw_even(t);
    for i in 0..4 {
        arc16(t, ((40 + i) * 16 + 7, (12 + 8 * i) * 16 + 5), 7 * 16 + 9, 33, 30 + 41 * i, 90 + 9 * i, 0x10A0F0, Smoothing::Smooth);
        sweep16(t, ((20 + i) * 16 + 9, (12 + 7 * i) * 16 + 2), 6 * 16 + 5, 29, 3000 + 9000 * i as u16, 21000, 0x90FFA0, Smoothing::Smooth);
    }
    polygon16(t, &[(4 * 16, 4 * 16), (30 * 16 + 3, 12 * 16), (12 * 16, 40 * 16)], 0x2020C0, Smoothing::Smooth);
}

struct Drawing {
    clips: Vec<Rect>,
    /// As the definition says, and not with `in_clips`.
    apart: bool,
    draw: fn(&mut dyn Target),
}

impl Widget for Drawing {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let old = cx.target.clip();
        if self.apart {
            for clip in &self.clips {
                cx.target.set_clip(intersect(old, *clip));
                (self.draw)(cx.target);
            }
            cx.target.set_clip(old);
        } else {
            cx.in_clips(&self.clips, |cx| (self.draw)(cx.target));
            assert_eq!(cx.target.clip(), old, "the clip is given back");
        }
    }
}

fn kinds() -> Vec<Vec<Rect>> {
    let round = |tl, tr, br, bl| corner_clips(PLACE, Corners { tl, tr, br, bl }, false);
    let bands = (0..12).map(|i| [0, 4 * i, SIZE.0, 4 * i + 4]).collect();
    vec![vec![], bands, vec![PLACE], vec![[0, 0, SIZE.0, SIZE.1]], vec![[40, -8, 90, 30]], vec![[9, 9, 9, 30]], round(9, 9, 9, 9), round(0, 0, 7, 3), vec![[0, 0, 20, 48], [20, 10, 64, 30]]]
}

fn painted(clips: &[Rect], apart: bool, draw: fn(&mut dyn Target), direction: Direction, strips: &[Rect]) -> Vec<u32> {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Drawing { clips: clips.to_vec(), apart, draw });
    ui.set_direction(direction);
    let mut data = vec![BACK; (SIZE.0 * SIZE.1) as usize];
    for strip in strips {
        let mut t = Pixels::new(&mut data, SIZE.0, SIZE.1);
        t.set_clip(*strip);
        ui.paint(&mut t);
    }
    data
}

#[test]
fn what_is_drawn_in_clips_is_what_each_of_them_shows() {
    let all = [0, 0, SIZE.0, SIZE.1];
    for clips in kinds() {
        for (draw, direction) in [(draw as fn(&mut dyn Target), Direction::Ltr), (draw_even, Direction::Rtl)] {
            let got = painted(&clips, false, draw, direction, &[all]);
            assert!(got == painted(&clips, true, draw, direction, &[all]), "{clips:?} {direction:?}");
            assert_eq!(got.iter().all(|p| *p == BACK), clips.iter().all(|c| shape::is_empty(*c)), "{clips:?}");
        }
    }
}

/// The screen is painted in strips and in the rectangles that changed: a pixel is the same in all of them.
#[test]
fn a_pixel_does_not_depend_on_what_is_painted_with_it() {
    let rows: Vec<Rect> = (0..24).map(|i| [0, 2 * i, SIZE.0, 2 * i + 2]).collect();
    let strips: [&[Rect]; 4] = [&rows, &[[0, 0, 64, 7], [0, 7, 64, 20], [0, 20, 64, 48]], &[[0, 0, 33, 48], [33, 0, 64, 31], [33, 31, 64, 48]], &[[0, 0, 64, 48], [9, 9, 50, 30], [20, 2, 40, 44], [30, 30, 31, 31]]];
    for clips in kinds() {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let whole = painted(&clips, false, draw, direction, &[[0, 0, SIZE.0, SIZE.1]]);
            for strips in strips {
                assert!(painted(&clips, false, draw, direction, strips) == whole, "{clips:?} {direction:?} {strips:?}");
            }
        }
    }
}

/// A target that keeps whole shapes, and counts them: solid ones and gradients.
struct Shapes<'a> {
    pixels: Pixels<'a>,
    solid: &'a Cell<u32>,
    others: &'a Cell<u32>,
}

impl Target for Shapes<'_> {
    fn bounds(&self) -> Rect {
        self.pixels.bounds()
    }
    fn clip(&self) -> Rect {
        self.pixels.clip()
    }
    fn set_clip(&mut self, clip: Rect) {
        self.pixels.set_clip(clip);
    }
    fn fill(&mut self, r: Rect, color: Rgb) {
        self.pixels.fill(r, color);
    }
    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.pixels.pattern(r, pattern, origin, fg, bg);
    }
    fn invert(&mut self, r: Rect) {
        self.pixels.invert(r);
    }
    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.pixels.mask(x, y, mask, color);
    }
    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.pixels.image(x, y, image);
    }
    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.pixels.gradient(r, from, to, axis);
    }
    fn shape(&mut self, shape: &Shape) -> bool {
        let count = if matches!(shape, Shape::Fill(_, _, Brush::Solid(_), _)) { self.solid } else { self.others };
        count.set(count.get() + 1);
        false
    }
}

/// A target of few colours dithers a gradient that it gets whole, and not one that comes by its rows. Which of the two
/// must not depend on the clip of the moment.
#[test]
fn a_gradient_in_a_frame_is_never_taken_whole() {
    fn two(t: &mut dyn Target) {
        fill_round(t, [20, 16, 44, 24], Corners::all(3), Brush::Solid(0xFF), Smoothing::Smooth);
        fill_round(t, [20, 26, 44, 34], Corners::all(3), Brush::Vertical(0xFF, 0xFF00), Smoothing::Smooth);
    }
    let shapes = |clips: Vec<Rect>| {
        let (solid, others) = (Cell::new(0), Cell::new(0));
        let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Drawing { clips, apart: false, draw: two });
        let mut data = vec![BACK; (SIZE.0 * SIZE.1) as usize];
        ui.paint(&mut Shapes { pixels: Pixels::new(&mut data, SIZE.0, SIZE.1), solid: &solid, others: &others });
        (solid.get(), others.get())
    };
    assert_eq!(shapes(vec![PLACE]), (1, 0));
    assert_eq!(shapes(corner_clips(PLACE, Corners::all(8), false)), (1, 0));
    // cut by a clip, neither can go whole
    assert_eq!(shapes(vec![[0, 0, 30, 48], [30, 0, 64, 30]]), (0, 0));
}

/// Rows in a frame with round corners. They go around them, or not when no corner shows, as those of `uui-lists`.
struct Framed(Rc<Cell<bool>>);

const FRAME: Rect = [10, 10, 50, 40];

impl Widget for Framed {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let clips = if self.0.get() { corner_clips(FRAME, Corners::all(5), false) } else { vec![FRAME] };
        // a part that would go out of the component, if the clips let it
        cx.in_clips(&clips, |cx| cx.common(Common::ListRow, [-20, 0, 80, SIZE.1], State::NONE));
    }
}

/// How far a component paints is learned in the first paint, and one that goes farther in a later one is painted again.
#[test]
fn clips_of_one_and_of_many_pieces_reach_as_far() {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(10));
    let corners = Rc::new(Cell::new(false));
    let id = ui.add(ui.root(), Framed(Rc::clone(&corners)));
    ui.set_grow(id, 1);
    ui.take_damage();
    let mut data = vec![BACK; (SIZE.0 * SIZE.1) as usize];
    for (round, clip) in [(false, [0, 0, SIZE.0, SIZE.1]), (true, [0, 0, SIZE.0, 20])] {
        corners.set(round);
        let mut t = Pixels::new(&mut data, SIZE.0, SIZE.1);
        t.set_clip(clip);
        ui.paint(&mut t);
        assert!(!ui.needs_paint(), "{clip:?}");
    }
}
