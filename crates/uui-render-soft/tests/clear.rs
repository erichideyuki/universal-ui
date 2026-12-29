// SPDX-License-Identifier: MPL-2.0

//! What is seen through: the opacity of each pixel, told by two paints.

use uui_render_soft::{Rgba, paint_clear, straight};
use uui_scene::shape::intersect;
use uui_scene::{Mask, MaskDepth, Rect, Target};

const SIZE: (i32, i32) = (24, 16);
const ALL: Rect = [0, 0, SIZE.0, SIZE.1];
/// All of it is painted here.
const BODY: Rect = [6, 4, 18, 12];
const INK: u32 = 0x0020_40FF;

/// A body with a shadow around it: a veil at each side, a little stronger towards it.
fn sheet(t: &mut dyn Target) {
    (0..4).for_each(|i| t.veil([2 + i, 1 + i, 22 - i, 15 - i], 0, 30));
    t.fill(BODY, INK);
    let bits = [0, 60, 128, 200, 255, 90];
    t.mask(20, 2, &Mask { width: 3, height: 2, stride: 3, depth: MaskDepth::A8, bits: &bits }, 0x00FF_8000);
}

fn whole(opaque: Rect) -> Vec<u32> {
    let mut image = vec![0x1234_5678; (SIZE.0 * SIZE.1) as usize];
    paint_clear(&mut image, SIZE, ALL, opaque, sheet);
    image
}

#[test]
fn two_paints_tell_the_opacity() {
    let image = whole([0; 4]);
    let at = |x: i32, y: i32| image[(y * SIZE.0 + x) as usize];
    assert_eq!((at(0, 0), at(23, 15), at(20, 2) & 0x00FF_FFFF), (0, 0, 0));
    assert_eq!(at(10, 8), 0xFF00_0000 | INK);
    // the shadow has no colour, and gets stronger towards the body
    let shadow: Vec<u32> = (2..6).map(|x| at(x, 8)).collect();
    assert!(shadow.iter().all(|p| p & 0x00FF_FFFF == 0) && shadow.is_sorted() && (28..=32).contains(&(shadow[0] >> 24)), "{shadow:x?}");
    // half of orange, multiplied: its red is the opacity
    assert_eq!(at(22, 2), 0x8080_4000);
    // no channel is ever more
    assert!(image.iter().all(|p| [16, 8, 0].iter().all(|s| p >> s & 0xFF <= p >> 24)));
}

#[test]
fn what_is_known_to_be_opaque_is_painted_once_and_the_same() {
    assert_eq!(whole(BODY), whole([0; 4]));
    let mut asked = Vec::new();
    paint_clear(&mut vec![0; (SIZE.0 * SIZE.1) as usize], SIZE, ALL, BODY, |t| asked.push(t.clip()));
    // once for all of it, over black, and then only around the body
    assert_eq!(asked[0], ALL);
    let around: i32 = asked[1..].iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum();
    assert_eq!(around, 24 * 16 - 12 * 8);
    assert!(asked[1..].iter().all(|r| { let c = intersect(*r, BODY); c[0] >= c[2] || c[1] >= c[3] }), "{asked:?}");
}

#[test]
fn a_part_painted_again_is_that_of_the_whole_and_touches_nothing_else() {
    let want = whole([0; 4]);
    for r in [[0, 3, 24, 9], [3, 2, 9, 7], [7, 5, 12, 10], [20, 1, 24, 5], [0, 0, 1, 1]] {
        for opaque in [[0; 4], BODY, [30, 30, 40, 40]] {
            let mut image = vec![0x1234_5678; want.len()];
            paint_clear(&mut image, SIZE, r, opaque, sheet);
            for (i, p) in image.iter().enumerate() {
                let (x, y) = (i as i32 % SIZE.0, i as i32 / SIZE.0);
                let inside = (r[0]..r[2]).contains(&x) && (r[1]..r[3]).contains(&y);
                assert_eq!(*p, if inside { want[i] } else { 0x1234_5678 }, "{x}, {y} of {r:?}, opaque {opaque:?}");
            }
        }
    }
}

#[test]
fn a_canvas_multiplies_it_back_to_the_same_pixel() {
    let image: Vec<u32> = (0..256u32).flat_map(|a| (0..=a).map(move |c| a << 24 | c << 16 | (a - c) << 8 | (c / 2))).collect();
    let mut out = vec![Rgba(7)];
    straight(&image, image.len() as i32, [0, 0, image.len() as i32, 1], &mut out);
    assert_eq!(out.len(), image.len());
    for (p, Rgba(s)) in image.iter().zip(&out) {
        let alpha = s >> 24;
        let back = |shift: u32| ((s >> shift & 0xFF) * alpha + 127) / 255;
        assert_eq!(*p, alpha << 24 | back(0) << 16 | back(8) << 8 | back(16), "{p:08x} is {s:08x}");
    }
}

#[test]
fn the_rows_of_a_part_are_one_after_the_other() {
    let image = [0, 1, 2, 3, 4, 5].map(|n| 0xFF00_0000 | n << 16 | 0x0A00 | 0x0B);
    let mut out = Vec::new();
    straight(&image, 3, [1, 0, 3, 2], &mut out);
    // red, green, blue and opacity, from the lowest byte
    assert_eq!(out, [1, 2, 4, 5].map(|n| Rgba(0xFF0B_0A00 | n)));
    assert_eq!(out[0].0.to_le_bytes(), [1, 0x0A, 0x0B, 0xFF]);
    straight(&image, 3, [2, 1, 2, 2], &mut out);
    assert!(out.is_empty());
}
