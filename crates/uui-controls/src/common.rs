// SPDX-License-Identifier: MPL-2.0

//! The small geometry the controls repeat.

use uui_core::{Common, Paint, Part, Rect, mid, upright};

/// A rectangle of `w` by `h` at `x`, centred vertically in `r`.
pub(crate) fn middle(r: Rect, x: i32, w: i32, h: i32) -> Rect {
    let y = mid(r[1], r[3], h);
    [x, y, x + w, y + h]
}

/// Paints a ring, which turns clockwise in every window.
pub(crate) fn ring(cx: &mut Paint<'_>, part: Common, r: Rect) {
    let (env, state) = (&*cx.env, cx.state);
    upright(cx.target, r, |t| env.part(t, Part::Common(part), r, state));
}
