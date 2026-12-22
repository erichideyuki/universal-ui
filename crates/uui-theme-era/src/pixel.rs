// SPDX-License-Identifier: MPL-2.0

//! Drawing helpers and glyph tables the era themes share.

use uui_scene::{Mask, MaskDepth, Rect, Rgb, Target};
use uui_theme::{Sides, draw_sides};

// Pixel glyphs, our own (`docs/mockups/xp-like.html`).
pub(crate) const RESTORE: &[&str] =
    &["..XXXXXXX", "..XXXXXXX", "..X.....X", "XXXXXXX.X", "XXXXXXX.X", "X.....XXX", "X.....X..", "X.....X..", "XXXXXXX.."];
pub(crate) const HELP: &[&str] = &[".XXXX.", "XX..XX", "....XX", "...XX.", "..XX..", "..XX..", "......", "..XX..", "..XX.."];
pub(crate) const UP: &[&str] = &["...X...", "..XXX..", ".XXXXX.", "XXXXXXX"];
pub(crate) const DOWN: &[&str] = &["XXXXXXX", ".XXXXX.", "..XXX..", "...X..."];
pub(crate) const LEFT: &[&str] = &["...X", "..XX", ".XXX", "XXXX", ".XXX", "..XX", "...X"];
pub(crate) const RIGHT: &[&str] = &["X...", "XX..", "XXX.", "XXXX", "XXX.", "XX..", "X..."];
pub(crate) const CHECK_MARK: &[&str] = &["......XX", ".....XXX", "X...XXX.", "XX.XXX..", "XXXXX...", ".XXX....", "..X....."];
pub(crate) const MENU_CHECK: &[&str] = &[".....X", "....XX", "X..XX.", "XXXX..", ".XX...", "..X..."];

/// Paints a glyph table, at most 16 by 16, in the middle of `r`.
pub(crate) fn glyph(t: &mut dyn Target, rows: &[&str], r: Rect, color: Rgb) {
    let (w, h) = (rows[0].len() as i32, rows.len() as i32);
    let mut bits = [0u8; 32];
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            if c == b'X' {
                bits[y * 2 + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
    let (x, y) = ((r[0] + r[2] - w).div_euclid(2), (r[1] + r[3] - h).div_euclid(2));
    t.mask(x, y, &Mask { width: w, height: h, stride: 2, depth: MaskDepth::A1, bits: &bits[..rows.len() * 2] }, color);
}

/// One layer of relief: `a` on the top and left, `b` on the bottom and right.
pub(crate) fn layer(t: &mut dyn Target, r: Rect, a: Rgb, b: Rgb) {
    draw_sides(t, r, Sides::ALL, a, b);
}

/// The one-pixel outline of `r`.
pub(crate) fn outline(t: &mut dyn Target, r: Rect, color: Rgb) {
    layer(t, r, color, color);
}
