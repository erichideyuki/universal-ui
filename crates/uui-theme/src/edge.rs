// SPDX-License-Identifier: MPL-2.0

//! The generic bevel, drawn the same way by every theme.

use uui_scene::{Rect, Rgb, Target};

use crate::{Bevel, Edge, Sides};

/// The asked sides of one layer of relief, `a` on the top and left, `b` on the
/// bottom and right; the bottom and right own the shared corners.
pub fn draw_sides(t: &mut dyn Target, r: Rect, sides: Sides, a: Rgb, b: Rgb) {
    let [x0, y0, x1, y1] = r;
    for (side, line, color) in [
        (Sides::TOP, [x0, y0, x1, y0 + 1], a),
        (Sides::LEFT, [x0, y0, x0 + 1, y1], a),
        (Sides::BOTTOM, [x0, y1 - 1, x1, y1], b),
        (Sides::RIGHT, [x1 - 1, y0, x1, y1], b),
    ] {
        if sides.0 & side.0 != 0 {
            t.fill(line, color);
        }
    }
}

/// The two colours of a layer: top and left, bottom and right.
pub type Pair = (Rgb, Rgb);

/// The generic bevel. `outer` and `inner` give the colours of the layer when
/// raised and when sunken. Only the sides drawn move the next layer and the
/// face in.
pub fn draw_edge(t: &mut dyn Target, mut r: Rect, e: Edge, outer: [Pair; 2], inner: [Pair; 2], face: Rgb) {
    for (bevel, [raised, sunken]) in [(e.outer, outer), (e.inner, inner)] {
        let (a, b) = match bevel {
            Bevel::None => continue,
            Bevel::Raised => raised,
            Bevel::Sunken => sunken,
        };
        draw_sides(t, r, e.sides, a, b);
        let d = |side: Sides| i32::from(e.sides.0 & side.0 != 0);
        r = [r[0] + d(Sides::LEFT), r[1] + d(Sides::TOP), r[2] - d(Sides::RIGHT), r[3] - d(Sides::BOTTOM)];
    }
    if e.fill {
        t.fill(r, face);
    }
}
