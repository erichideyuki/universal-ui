// SPDX-License-Identifier: MPL-2.0
//! The painting helpers the components and the themes share (rounded rectangles, outlines, the stepped shadow of the
//! Material 3 reference, icons and text), as functions on a `Canvas`: they take the fonts, the colours and the clip
//! as parameters and know nothing of an app (`lite.rs`, `configurator.rs`). The first six are the geometry helpers
//! that used to live in `lite.rs`, moved without change. Destination: `uui-scene` helpers / `uui-theme-material`.
use crate::canvas::{Canvas, Font, Rect};
use crate::lite_icons::{self as icons, Ic};

pub(crate) fn cut(r: Rect, by: Rect) -> Rect {
    [r[0].max(by[0]), r[1].max(by[1]), r[2].min(by[2]), r[3].min(by[3])]
}

fn isqrt(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Quanto a linha `i` de um canto de raio `r` recua da borda, sem suavização.
pub(crate) fn inset(r: i32, i: i32) -> i32 {
    if i >= r {
        return 0;
    }
    let d2 = 2 * r - 2 * i - 1;
    r - (isqrt(4 * r * r - d2 * d2) + 1) / 2
}

pub(crate) const fn all(r: i32) -> [i32; 4] {
    [r, r, r, r]
}

/// How a text is placed by `text`: `LEFT` starts at `x`, `CENTER` is centred on `x`, `RIGHT` ends at `x`.
pub const LEFT: u8 = 0;
pub const CENTER: u8 = 1;
pub const RIGHT: u8 = 2;

pub fn fill(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, color: u32) {
    cv.fill([x, y, x + w, y + h], color);
}

/// A rounded rectangle; `r` is [top-left, top-right, bottom-right, bottom-left].
pub fn rr4(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: [i32; 4], color: u32) {
    if w <= 0 || h <= 0 || !cv.visible([x, y, x + w, y + h]) {
        return;
    }
    let m = w.min(h) / 2;
    let [tl, tr, br, bl] = r.map(|v| v.clamp(0, m));
    let (top, bot) = (tl.max(tr), bl.max(br));
    cv.fill([x + tl, y, x + w - tr, y + top], color);
    cv.fill([x, y + tl, x + tl, y + top], color);
    cv.fill([x + w - tr, y + tr, x + w, y + top], color);
    cv.fill([x + bl, y + h - bot, x + w - br, y + h], color);
    cv.fill([x, y + h - bot, x + bl, y + h - bl], color);
    cv.fill([x + w - br, y + h - bot, x + w, y + h - br], color);
    for (bx, by, cx, cy, rad) in [(x, y, x + tl, y + tl, tl), (x + w - tr, y, x + w - tr, y + tr, tr), (x + w - br, y + h - br, x + w - br, y + h - br, br), (x, y + h - bl, x + bl, y + h - bl, bl)] {
        if rad > 0 {
            cv.disc_in([bx, by, bx + rad, by + rad], cx * 16, cy * 16, rad * 16, color);
        }
    }
    cv.fill([x, y + top, x + w, y + h - bot], color);
}

pub fn rr(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
    rr4(cv, x, y, w, h, all(r), color);
}

/// With an outline: the whole shape in the outline colour and, inside, the fill.
#[allow(clippy::too_many_arguments)]
pub fn rrs(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: i32, fill: u32, stroke: Option<u32>, sw: i32) {
    let Some(stroke) = stroke else { return rr(cv, x, y, w, h, r, fill) };
    let r = r.min(w.min(h) / 2);
    rr(cv, x, y, w, h, r, stroke);
    rr(cv, x + sw, y + sw, w - 2 * sw, h - 2 * sw, (r - sw).max(0), fill);
}

/// Darkens what is already drawn in the shape (`alpha` of 256): shadow and scrim.
pub fn shade(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: i32, alpha: u32) {
    let r = r.min(w.min(h) / 2).max(0);
    let keep = 256 - alpha;
    let clip = cv.clip;
    for i in 0..h {
        let py = y + i;
        if py < clip[1] || py >= clip[3] {
            continue;
        }
        let ins = if i < r { inset(r, i) } else if i >= h - r { inset(r, h - 1 - i) } else { 0 };
        let (x0, x1) = ((x + ins).max(clip[0]), (x + w - ins).min(clip[2]));
        if x0 >= x1 {
            continue;
        }
        let row = (py * cv.w) as usize;
        for p in &mut cv.pixels[row + x0 as usize..row + x1 as usize] {
            *p = ((*p & 0xFF00FF) * keep >> 8 & 0xFF00FF) | ((*p & 0xFF00) * keep >> 8 & 0xFF00);
        }
    }
}

/// The shadow of the Material 3 reference (`enabled` is the style's `shadow` token: the Lite has none, it uses an
/// outline).
#[allow(clippy::too_many_arguments)]
pub fn shadow(cv: &mut Canvas, enabled: bool, x: i32, y: i32, w: i32, h: i32, r: i32, level: i32) {
    if !enabled {
        return;
    }
    let r = r.min(w.min(h) / 2);
    for g in [level * 2, level * 3 / 2, level, level / 2] {
        shade(cv, x - g, y - g + level, w + 2 * g, h + 2 * g, r + g, 14);
    }
}

/// An icon of `size` pixels centred in the box.
#[allow(clippy::too_many_arguments)]
pub fn icon(cv: &mut Canvas, ic: Ic, x: i32, y: i32, w: i32, h: i32, color: u32, size: i32) {
    icons::draw(cv, ic, (2 * x + w) * 8, (2 * y + h) * 8, size, color, false);
}

/// Text centred vertically on `cy`; `align` as above. Returns the width.
pub fn text(cv: &mut Canvas, font: &Font, x: i32, cy: i32, text: &str, color: u32, align: u8) -> i32 {
    let w = font.width(text);
    let x = match align {
        LEFT => x,
        CENTER => x - w / 2,
        _ => x - w,
    };
    cv.text(font, x, cy - (font.height + 1) / 2, text, color);
    w
}

/// Text on one line that does not pass `width` (cut, with an ellipsis).
pub fn text_fit(cv: &mut Canvas, font: &Font, x: i32, cy: i32, width: i32, text: &str, color: u32) {
    cv.text_fit(font, x, cy - (font.height + 1) / 2, width, text, color);
}

/// The rectangle of `r` grown by `by` on every side.
pub fn grow(r: Rect, by: i32) -> Rect {
    [r[0] - by, r[1] - by, r[2] + by, r[3] + by]
}
