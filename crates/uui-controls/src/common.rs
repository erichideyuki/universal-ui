// SPDX-License-Identifier: MPL-2.0

//! The small geometry the controls repeat.

use uui_core::Rect;

/// A rectangle of `w` by `h` at `x`, centred vertically in `r`.
pub(crate) fn middle(r: Rect, x: i32, w: i32, h: i32) -> Rect {
    let y = r[1] + (r[3] - r[1] - h) / 2;
    [x, y, x + w, y + h]
}
