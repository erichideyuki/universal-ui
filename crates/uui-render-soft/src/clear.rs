// SPDX-License-Identifier: MPL-2.0

//! Painting what is seen through: a popup with a shadow and round corners, or a bar
//! that flies over the content of somebody else.

use alloc::vec;
use alloc::vec::Vec;

use uui_scene::shape::{intersect, is_empty, sides_of};
use uui_scene::{Rect, Rgb, Target};

use crate::pixel::Rgba;
use crate::pixels::Pixels;

/// Paints the rectangle `r` of an `image` of `size`, with the opacity of each pixel.
/// `r` is inside the image, which has `size.0 * size.1` pixels.
///
/// `draw` paints nothing where there is nothing, so the same drawing over black and
/// over white tells how opaque each pixel is: over black it is the colour already
/// multiplied by it. What is in `opaque` is known to be so, and is painted once.
///
/// The pixels are `0xAARRGGBB` with the colour multiplied by the opacity, as
/// `UpdateLayeredWindow` takes them; [`straight`] makes them those of a canvas.
///
/// ```
/// let mut image = [0; 2];
/// uui_render_soft::paint_clear(&mut image, (2, 1), [0, 0, 2, 1], [0; 4], |t| t.fill([0, 0, 1, 1], 0x2040FF));
/// assert_eq!(image, [0xFF2040FF, 0]);
/// ```
pub fn paint_clear(image: &mut [u32], size: (i32, i32), r: Rect, opaque: Rect, mut draw: impl FnMut(&mut dyn Target)) {
    let at = |x: i32, y: i32| (y * size.0 + x) as usize;
    let mut over = |pixels: &mut [u32], r: Rect, back: Rgb| {
        pixels.fill(back);
        draw(&mut Pixels::part(pixels, r, size));
    };
    let buffer = |r: Rect| vec![0; ((r[2] - r[0]) * (r[3] - r[1])) as usize];
    if r[2] - r[0] == size.0 {
        // the rows are those of the image: as when it opens
        over(&mut image[at(0, r[1])..at(0, r[3])], r, 0);
    } else {
        let mut black = buffer(r);
        over(&mut black, r, 0);
        (r[1]..r[3]).zip(black.chunks((r[2] - r[0]) as usize)).for_each(|(y, row)| image[at(r[0], y)..at(r[2], y)].copy_from_slice(row));
    }
    for q in sides_of(r, opaque).into_iter().filter(|q| !is_empty(*q)) {
        let mut white = buffer(q);
        over(&mut white, q, 0x00FF_FFFF);
        for (y, row) in (q[1]..q[3]).zip(white.chunks((q[2] - q[0]) as usize)) {
            for (p, white) in image[at(q[0], y)..at(q[2], y)].iter_mut().zip(row) {
                let less = |shift: u32| (white >> shift & 0xFF).saturating_sub(*p >> shift & 0xFF);
                let alpha = 255 - less(16).max(less(8)).max(less(0));
                // a channel is never more than the opacity
                let channel = |shift: u32| (*p >> shift & 0xFF).min(alpha) << shift;
                *p = alpha << 24 | channel(16) | channel(8) | channel(0);
            }
        }
    }
    let c = intersect(r, opaque);
    (c[1]..c[3]).for_each(|y| image[at(c[0], y)..at(c[2].max(c[0]), y)].iter_mut().for_each(|p| *p |= 0xFF00_0000));
}

/// Puts in `out` the rectangle `r` of an image `width` wide made by [`paint_clear`], row
/// after row with nothing between them, as `ImageData` of a canvas takes it: the
/// colour of each pixel by itself, and its opacity. What was in `out` goes.
///
/// A canvas keeps the colour multiplied again, and that gives the same pixel.
pub fn straight(image: &[u32], width: i32, r: Rect, out: &mut Vec<Rgba>) {
    out.clear();
    if is_empty(r) {
        return;
    }
    out.reserve(((r[2] - r[0]) * (r[3] - r[1])) as usize);
    for y in r[1]..r[3] {
        let row = (y * width) as usize;
        out.extend(image[row + r[0] as usize..row + r[2] as usize].iter().map(|p| Rgba(apart(*p))));
    }
}

/// `0xAARRGGBB` multiplied by the opacity to `0xAABBGGRR`, which is red, green, blue and
/// opacity in memory, not multiplied.
fn apart(p: u32) -> u32 {
    let alpha = p >> 24;
    let turned = |[r, g, b]: [u32; 3]| alpha << 24 | b << 16 | g << 8 | r;
    let [r, g, b] = [p >> 16 & 0xFF, p >> 8 & 0xFF, p & 0xFF];
    match alpha {
        0 => 0,
        255 => turned([r, g, b]),
        _ => turned([r, g, b].map(|c| ((c * 255 + alpha / 2) / alpha).min(255))),
    }
}
