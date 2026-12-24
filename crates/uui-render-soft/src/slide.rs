// SPDX-License-Identifier: MPL-2.0

//! Moving pixels inside a buffer.

use uui_scene::Rect;

/// Moves the pixels in `from` of a buffer, `stride` pixels from one row to the next, `dx` to the
/// right and `dy` down. Where they were is left as it was. Both places are inside the
/// buffer; they may overlap.
///
/// ```
/// let mut pixels = [1, 2, 3, 4, 5, 6];
/// uui_render_soft::slide(&mut pixels, 2, [0, 0, 2, 2], 0, 1);
/// assert_eq!(pixels, [1, 2, 1, 2, 3, 4]);
/// ```
pub fn slide<P: Copy>(pixels: &mut [P], stride: usize, from: Rect, dx: i32, dy: i32) {
    if from[0] >= from[2] || from[1] >= from[3] {
        return;
    }
    let mut row = |y: i32| {
        let at = |x: i32, y: i32| y as usize * stride + x as usize;
        pixels.copy_within(at(from[0], y)..at(from[2], y), at(from[0] + dx, y + dy));
    };
    // the rows that go over others come after them
    if dy > 0 { (from[1]..from[3]).rev().for_each(&mut row) } else { (from[1]..from[3]).for_each(&mut row) }
}
