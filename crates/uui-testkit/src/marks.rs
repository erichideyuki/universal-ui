// SPDX-License-Identifier: MPL-2.0

//! Whether a mark is in the middle of its box, at every scale.

use uui_core::{Part, Rect, Rgb, Scale, State, Style};

use crate::{Shot, shot};

/// The scales every theme is tested at: 100 % to 300 %.
pub const SCALES: [Scale; 7] =
    [Scale::ONE, Scale::ratio(5, 4), Scale::ratio(3, 2), Scale::ratio(7, 4), Scale::ratio(2, 1), Scale::ratio(9, 4), Scale::ratio(3, 1)];

/// Around the part painted by [`part_shot`], in pixels.
pub const MARGIN: i32 = 12;

/// Paints one part of a theme over a flat colour, `w` by `h` display pixels
/// with [`MARGIN`] around. The theme must already have its scale.
pub fn part_shot(style: &dyn Style, part: Part, (w, h): (i32, i32), state: State, back: Rgb) -> Shot {
    shot(w + 2 * MARGIN, h + 2 * MARGIN, back, |t| {
        style.draw(t, part, [MARGIN, MARGIN, MARGIN + w, MARGIN + h], state, style.default_colors());
    })
}

/// The smallest rectangle around the pixels `is` accepts.
pub fn extent(shot: &Shot, is: impl Fn(Rgb) -> bool) -> Option<Rect> {
    let mut out: Option<Rect> = None;
    for y in 0..shot.height {
        for x in 0..shot.width {
            if is(shot.at(x, y)) {
                let r = out.get_or_insert([x, y, x + 1, y + 1]);
                *r = [r[0].min(x), r[1].min(y), r[2].max(x + 1), r[3].max(y + 1)];
            }
        }
    }
    out
}

/// Where the middle of what differs between two paintings is, weighted by how
/// much each pixel differs, in 1/64 of a pixel: it sees the half pixel that
/// smoothing hides from [`extent`]. For a mark, paint its box without and with
/// it.
pub fn weight_centre(a: &Shot, b: &Shot) -> Option<(i32, i32)> {
    let channel = |c: Rgb, s: u32| i64::from(c >> s & 0xFF);
    let (mut sum, mut sx, mut sy) = (0i64, 0i64, 0i64);
    for y in 0..a.height {
        for x in 0..a.width {
            let (p, q) = (a.at(x, y), b.at(x, y));
            let w: i64 = [0, 8, 16].iter().map(|s| (channel(p, *s) - channel(q, *s)).abs()).sum();
            sum += w;
            sx += w * i64::from(2 * x + 1);
            sy += w * i64::from(2 * y + 1);
        }
    }
    (sum > 0).then(|| ((sx * 32 / sum) as i32, (sy * 32 / sum) as i32))
}
