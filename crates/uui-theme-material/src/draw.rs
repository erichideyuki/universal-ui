// SPDX-License-Identifier: MPL-2.0 AND Apache-2.0
//
// The check mark that is drawn along its line and turns into a dash (`Material::mark`) is ported from androidx/androidx (commit 3dba9d2e,
// compose/material3: Checkbox.kt), written again in whole numbers and with the points of our own mark. The licence is in ../ORIGEM.md.
// Copyright 2021 The Android Open Source Project.

//! Drawing helpers of the theme: layers, outlines, focus rings and the few
//! glyphs (our own lines), all inside the rectangle given.

use alloc::vec::Vec;

use uui_scene::shape::{Brush, Corners, Smoothing, blend_round, fill_round, inset, intersect, isqrt, line16, stroke_round};
use uui_scene::{Mask, MaskDepth, mid, upright};
use uui_theme::{Moving, ONE, Rect, Rgb, State, Target, between, quarter_turn};

use crate::Material;
use crate::motion::ring_width;
use crate::tokens::T;

/// A small mark drawn with lines.
#[derive(Clone, Copy)]
pub(crate) enum Glyph {
    Check,
    Dash,
    Down,
    Up,
    Left,
    Right,
    Minimize,
    Maximize,
    Restore,
    Close,
    Help,
    System,
}

/// One published shadow: how far down, how blurred and how much larger than the surface.
struct Cast {
    down: i32,
    blur: i32,
    spread: i32,
}

/// Height of the levels 1 to 5 with their key and ambient shadows (material-web, Apache-2.0, `elevation/internal`), in logical
/// pixels.
const LEVELS: [(i32, Cast, Cast); 5] = [
    (1, Cast { down: 1, blur: 2, spread: 0 }, Cast { down: 1, blur: 3, spread: 1 }),
    (3, Cast { down: 1, blur: 2, spread: 0 }, Cast { down: 2, blur: 6, spread: 2 }),
    (6, Cast { down: 1, blur: 3, spread: 0 }, Cast { down: 4, blur: 8, spread: 3 }),
    (8, Cast { down: 2, blur: 3, spread: 0 }, Cast { down: 6, blur: 10, spread: 4 }),
    (12, Cast { down: 4, blur: 4, spread: 0 }, Cast { down: 8, blur: 12, spread: 6 }),
];
/// Opacities of the two: 30 % and 15 %.
const KEY: i32 = 77;
const AMBIENT: i32 = 38;

/// The height of a surface: that of a token, or on its way from one to another.
#[derive(Clone, Copy)]
pub(crate) struct Height {
    pub from: i32,
    pub to: i32,
    /// How far it is.
    pub share: i32,
}

fn level(height: i32) -> Option<&'static (i32, Cast, Cast)> {
    (height > 0).then(|| LEVELS.iter().find(|l| l.0 >= height).unwrap_or(&LEVELS[4]))
}

/// How far the shadow of a surface at this height goes, in logical pixels.
pub(crate) fn reach(height: i32) -> i32 {
    level(height).map_or(0, |(_, _, a)| a.down + a.blur + a.spread)
}

/// Columns of a shadow beside the core of its surface that need no memory of their own.
const SIDE: usize = 192;

/// A blurred rounded rectangle, in 1/16 of a pixel.
struct Soft {
    /// The rectangle without its corners: the distance is measured from it.
    core: Rect,
    radius: i32,
    blur: i32,
    /// One over twice the blur, in 1/2^32, rounded up.
    slope: u32,
    alpha: i32,
}

impl Soft {
    fn new(r: Rect, radius: i32, [down, blur, spread, alpha]: [i32; 4]) -> Soft {
        // the radius grows as much as the rectangle, so the core does not change
        let core = inset(r, radius).map(|v| v * 16);
        Soft { core: [core[0], core[1] + down, core[2], core[3] + down], radius: radius * 16 + spread, blur, slope: u32::MAX / (2 * blur).max(2) as u32 + 1, alpha }
    }

    /// Signed distances from the middle of a pixel to the core.
    fn away(from: i32, to: i32, at: i32) -> i32 {
        let at = at * 16 + 8;
        (from - at).max(at - to)
    }

    /// Tells the opacity of each of `n` columns beside the core, from it out, in a row `dy` above or below it; those
    /// after the last one told have none.
    fn beside(&self, dy: i32, n: usize, mut each: impl FnMut(usize, i32)) {
        if self.blur == 0 || self.alpha == 0 {
            return;
        }
        let dy = dy.max(0);
        let mut far = isqrt((64 + dy * dy) as u32) as i32;
        let mut step = 0;
        for i in 0..n {
            if far >= self.radius + self.blur {
                return;
            }
            each(i, self.shade(far));
            // the root for the next column: it grows as much as for this one, or a little more
            let dx = i as i32 * 16 + 24;
            let (square, from) = (dx * dx + dy * dy, far);
            far += step;
            while far * far > square {
                far -= 1;
            }
            while (far + 1) * (far + 1) <= square {
                far += 1;
            }
            step = far - from;
        }
    }

    /// The opacity at a distance from the core.
    fn shade(&self, out: i32) -> i32 {
        // half at the border, nothing at `blur` from it, along a smooth step
        let left = (self.radius + self.blur - out).clamp(0, 2 * self.blur);
        let s = self.share(left);
        self.alpha * (s * s / 256 * (768 - 2 * s) / 256) / 256
    }

    /// `left * 256 / (2 * blur)`, for a `left` up to `2 * blur`: it is asked for each pixel, and a division is what costs
    /// the most on old machines.
    fn share(&self, left: i32) -> i32 {
        ((u64::from(left as u32 * 256) * u64::from(self.slope)) >> 32) as i32
    }
}

/// How light a colour is, up to 65025: the relative luminance of WCAG 2, with 7/10 of a square and 3/10 of a cube in place of its curve.
pub(crate) fn light(c: Rgb) -> u32 {
    let part = |shift: u32| {
        let v = c >> shift & 0xFF;
        v * v * (7 * 255 + 3 * v) / 2550
    };
    (2126 * part(16) + 7152 * part(8) + 722 * part(0)) / 10_000
}

/// The contrast of two colours, as WCAG 2 says, in thousandths.
pub(crate) fn contrast(a: Rgb, b: Rgb) -> u32 {
    const FLARE: u32 = 3251;
    let (a, b) = (light(a) + FLARE, light(b) + FLARE);
    a.max(b) * 1000 / a.min(b)
}

impl Material {
    pub(crate) fn smoothing(&self) -> Smoothing {
        if self.number(T::USmooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth }
    }

    pub(crate) fn fill(&self, t: &mut dyn Target, r: Rect, shape: Corners, color: Rgb) {
        fill_round(t, r, shape, Brush::Solid(color), self.smoothing());
    }

    pub(crate) fn stroke(&self, t: &mut dyn Target, r: Rect, shape: Corners, width: i32, color: Rgb) {
        stroke_round(t, r, shape, width, color, self.smoothing());
    }

    /// The content colour at an opacity: the container and the lines of what is disabled.
    pub(crate) fn veil(&self, t: &mut dyn Target, r: Rect, shape: Corners, share: T) {
        blend_round(t, r, shape, self.rgb(T::SysOnSurface), self.alpha(share), self.smoothing());
    }

    /// Paints with an opacity, as one thing.
    pub(crate) fn faded(&self, t: &mut dyn Target, r: Rect, alpha: u8, paint: impl FnOnce(&mut dyn Target)) {
        if alpha == 255 {
            paint(t);
        } else if alpha > 0 {
            if t.begin_group(r) {
                paint(t);
                t.end_group(alpha);
            } else if alpha > 127 {
                paint(t);
            }
        }
    }

    /// The focus ring, outside a control or inside an item that touches its neighbours. It grows from its inner side.
    pub(crate) fn focus(&self, t: &mut dyn Target, r: Rect, shape: Corners, m: &Moving<'_>, inside: bool) {
        let s = m.state();
        if s.has(State::FOCUSED) && !s.has(State::DISABLED) {
            let whole = self.px(T::FocusThickness);
            let width = ring_width(whole, m.fade.shape(State::FOCUSED));
            let out = self.px(if inside { T::FocusInner } else { T::FocusOuter }) + width;
            self.stroke(t, inset(r, -out), shape.inner(-out), width, self.rgb(T::SysSecondary));
        }
    }

    /// The two shadows of a surface at the height of a token, in one blend for each pixel. What the surface covers
    /// is not painted.
    pub(crate) fn elevate(&self, t: &mut dyn Target, r: Rect, radius: i32, height: Height) {
        let ends = [level(height.from), level(height.to)];
        if self.number(T::UShadow) == 0 || ends.iter().all(Option::is_none) {
            return;
        }
        let radius = radius.min((r[2] - r[0]).min(r[3] - r[1]) / 2);
        // each number of a shadow between those of the two levels, in 1/16 of a pixel; at no height it is under the surface
        let cast = |ambient: bool, whole: i32| {
            let [a, b] = ends.map(|l| l.map_or([0; 4], |(_, k, a)| {
                let c = if ambient { a } else { k };
                [self.dp(c.down) * 16, self.dp(c.blur) * 16, self.dp(c.spread) * 16, whole]
            }));
            core::array::from_fn(|i| between(a[i], b[i], height.share))
        };
        let (key, ambient): ([i32; 4], [i32; 4]) = (cast(false, KEY), cast(true, AMBIENT));
        let soft = [Soft::new(r, radius, key), Soft::new(r, radius, ambient)];
        let far = (ambient[0] + ambient[1] + ambient[2] + 15) >> 4;
        let clip = intersect(inset(r, -far), t.clip());
        let color = self.rgb(T::SysShadow);
        // both shadows have the sides of the core of the surface, so a row is the same from its two ends, and the rows beside the core
        // are all the same
        let n = (radius + far).max(0) as usize;
        let (left, right) = (r[0] + radius, r[2] - radius);
        let (mut small, mut large) = ([[0; SIDE]; 2], Vec::new());
        let (side, turned) = if n <= SIDE {
            let [side, turned] = &mut small;
            (&mut side[..n], &mut turned[..n])
        } else {
            large.resize(2 * n, 0);
            large.split_at_mut(n)
        };
        let both = |a: i32, b: i32| (a + b - a * b / 255) as u8;
        let mut known = None;
        for y in clip[1]..clip[3] {
            let dy = [0, 1].map(|i| Soft::away(soft[i].core[1], soft[i].core[3], y));
            if known != Some(dy.map(|d| d.max(0))) {
                known = Some(dy.map(|d| d.max(0)));
                side.fill(0);
                soft[0].beside(dy[0], n, |i, a| side[i] = a as u8);
                soft[1].beside(dy[1], n, |i, a| side[i] = both(side[i].into(), a));
                turned.copy_from_slice(side);
                turned.reverse();
            }
            // what the surface hides: all of a row, but for its corners
            let from = if y < r[1] + radius || y >= r[3] - radius { 0 } else { radius as usize };
            for (x, cover) in [(left - n as i32, &turned[..n - from]), (right + from as i32, &side[from..])] {
                if !cover.is_empty() {
                    t.mask(x, y, &Mask { width: cover.len() as i32, height: 1, stride: cover.len(), depth: MaskDepth::A8, bits: cover }, color);
                }
            }
            if y < r[1] || y >= r[3] {
                // straight above and below, the shadow does not change along the row
                t.veil([left, y, right, y + 1], color, both(soft[0].shade(dy[0]), soft[1].shade(dy[1])));
            }
        }
    }

    /// The height that a token says.
    pub(crate) fn height(&self, token: T) -> Height {
        let v = self.number(token);
        Height { from: v, to: v, share: ONE }
    }

    /// The height of a surface that rises under the pointer; a press takes it back. A spring that goes past its ends does not take it along.
    pub(crate) fn lifted(&self, rest: T, hot: T, m: &Moving<'_>) -> Height {
        Height { from: self.number(rest), to: self.number(hot), share: ((i64::from(m.fade.shape(State::HOT).clamp(0, ONE)) * i64::from((ONE - m.fade.of(State::PUSHED)).clamp(0, ONE))) >> 16) as i32 }
    }

    /// A raised surface: with shadows off, a line tells it from what is behind.
    pub(crate) fn surface(&self, t: &mut dyn Target, r: Rect, radius: i32, color: Rgb, height: T) {
        let height = self.height(height);
        self.elevate(t, r, radius, height);
        self.fill(t, r, Corners::all(radius), color);
        self.edge_of(t, r, radius, height);
    }

    /// That line.
    pub(crate) fn edge_of(&self, t: &mut dyn Target, r: Rect, radius: i32, height: Height) {
        if self.number(T::UShadow) == 0 && height.to > 0 {
            self.stroke(t, r, Corners::all(radius), self.px(T::DividerLine), self.rgb(T::DividerColor));
        }
    }

    /// `color`, or the disabled ink when the state says so.
    pub(crate) fn dim(&self, color: Rgb, state: State) -> Rgb {
        if state.has(State::DISABLED) { self.rgb(T::UTextDisabled) } else { color }
    }

    /// The middle of a rectangle, in 1/16 of a pixel.
    pub(crate) fn middle(r: Rect) -> (i32, i32) {
        ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8)
    }

    /// A horizontal line in the middle of `r`.
    pub(crate) fn line(&self, t: &mut dyn Target, r: Rect, width: T, color: T) {
        let y = mid(r[1], r[3], self.px(width));
        t.fill([r[0], y, r[2], y + self.px(width)], self.rgb(color));
    }

    /// The mark of a check box, drawn from its start up to a share of its length. `dash` is how far it is from a check to a dash.
    pub(crate) fn mark(&self, t: &mut dyn Target, r: Rect, size: i32, color: Rgb, dash: i32, share: i32) {
        if t.mirrored() {
            return upright(t, r, |t| self.mark(t, r, size, color, dash, share));
        }
        let size = size.min(r[2] - r[0]).min(r[3] - r[1]);
        let (ox, oy) = ((r[0] + r[2]) * 8 - size * 8, (r[1] + r[3]) * 8 - size * 8);
        let p = |a: (i32, i32), b: (i32, i32)| (ox + between(a.0 * size, b.0 * size, dash), oy + between(a.1 * size, b.1 * size, dash));
        let points = [p((3, 8), (3, 8)), p((6, 12), (8, 8)), p((13, 4), (13, 8))];
        let long = |a: (i32, i32), b: (i32, i32)| isqrt(((b.0 - a.0) * (b.0 - a.0) + (b.1 - a.1) * (b.1 - a.1)) as u32) as i32;
        let (first, second) = (long(points[0], points[1]), long(points[1], points[2]));
        let mut left = uui_theme::part_of(first + second, share.clamp(0, ONE));
        let width = (size * 16 / 11).max(18);
        // a dash is one line, with nothing darker where two would meet
        let (points, lengths) = if dash >= ONE { ([points[0], points[2], points[2]], [first + second, 0]) } else { (points, [first, second]) };
        for (pair, length) in points.windows(2).zip(lengths) {
            if left > 0 {
                let at = |a: i32, b: i32| a + (b - a) * left.min(length) / length.max(1);
                line16(t, pair[0], (at(pair[0].0, pair[1].0), at(pair[0].1, pair[1].1)), width, color, self.smoothing());
            }
            left -= length;
        }
    }

    /// An arrow that turns: `turned` is how far it is from `from`, clockwise; [`ONE`] is a quarter of a turn.
    pub(crate) fn arrow(&self, t: &mut dyn Target, from: Glyph, r: Rect, size: i32, color: Rgb, turned: i32) {
        let size = size.min(r[2] - r[0]).min(r[3] - r[1]);
        // from the middle of the box of 16 units, in 1/16 of a pixel
        let mut points = match from {
            Glyph::Right => [(-2, -4), (2, 0), (-2, 4)],
            _ => [(-4, -2), (0, 2), (4, -2)],
        }
        .map(|(x, y)| (x * size, y * size));
        let mut left = turned;
        while left > 0 {
            points = points.map(|p| quarter_turn(p, left));
            left -= ONE;
        }
        let (cx, cy) = Material::middle(r);
        let points = points.map(|(x, y)| (cx + x, cy + y));
        let width = (size * 16 / 11).max(18);
        for pair in points.windows(2) {
            line16(t, pair[0], pair[1], width, color, self.smoothing());
        }
    }

    /// A glyph in a square of `size` pixels in the middle of `r`.
    pub(crate) fn glyph(&self, t: &mut dyn Target, g: Glyph, r: Rect, size: i32, color: Rgb) {
        // these two are the same in a window from right to left
        if matches!(g, Glyph::Check | Glyph::Help) && t.mirrored() {
            return upright(t, r, |t| self.glyph(t, g, r, size, color));
        }
        let size = size.min(r[2] - r[0]).min(r[3] - r[1]);
        // the drawing lives in a box of 16 units, centred
        let (ox, oy) = ((r[0] + r[2]) * 8 - size * 8, (r[1] + r[3]) * 8 - size * 8);
        let p = |x: i32, y: i32| (ox + x * size, oy + y * size);
        let width = (size * 16 / 11).max(18);
        let s = self.smoothing();
        let mut path = |points: &[(i32, i32)]| {
            for pair in points.windows(2) {
                line16(t, p(pair[0].0, pair[0].1), p(pair[1].0, pair[1].1), width, color, s);
            }
        };
        match g {
            Glyph::Check => path(&[(3, 8), (6, 12), (13, 4)]),
            Glyph::Dash | Glyph::Minimize => path(&[(3, 8), (13, 8)]),
            Glyph::Down => path(&[(4, 6), (8, 10), (12, 6)]),
            Glyph::Up => path(&[(4, 10), (8, 6), (12, 10)]),
            Glyph::Left => path(&[(10, 4), (6, 8), (10, 12)]),
            Glyph::Right => path(&[(6, 4), (10, 8), (6, 12)]),
            Glyph::Maximize => path(&[(3, 3), (13, 3), (13, 13), (3, 13), (3, 3)]),
            Glyph::Restore => {
                path(&[(3, 5), (11, 5), (11, 13), (3, 13), (3, 5)]);
                path(&[(5, 5), (5, 3), (13, 3), (13, 11), (11, 11)]);
            }
            Glyph::Close => {
                path(&[(4, 4), (12, 12)]);
                path(&[(12, 4), (4, 12)]);
            }
            Glyph::Help => {
                path(&[(5, 5), (7, 3), (10, 3), (11, 5), (11, 6), (8, 9), (8, 10)]);
                path(&[(8, 13), (8, 13)]);
            }
            Glyph::System => path(&[(3, 3), (13, 3), (13, 13), (3, 13), (3, 3), (3, 6), (13, 6)]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shadow_is_as_dark_as_its_distances_say() {
        for (blur, alpha) in [(0, KEY), (1, KEY), (2, 255), (7, AMBIENT), (32, KEY), (48, AMBIENT), (96, 3), (129, AMBIENT), (192, AMBIENT), (768, 255), (2047, AMBIENT), (192, 0)] {
            for radius in [0, 5, 16, 200, 4000] {
                let s = Soft::new([0, 0, 1000, 1000], radius / 16, [0, blur, radius % 16, alpha]);
                assert!((0..=2 * blur).all(|left| s.share(left) == left * 256 / (2 * blur).max(1)), "{blur}");
                for dy in [-900, -8, 0, 1, 8, 9, 24, 40, 100, 1000, 3999, 4001, 6000] {
                    let n = ((radius + blur) / 16 + 9) as usize;
                    let mut seen = alloc::vec![0; n];
                    s.beside(dy, n, |i, a| seen[i] = a);
                    for (i, a) in seen.iter().enumerate() {
                        let (dx, dy) = (i64::from(i as i32 * 16 + 8), i64::from(dy.max(0)));
                        let out = ((dx * dx + dy * dy) as u64).isqrt() as i32;
                        let part = (s.radius + blur - out).clamp(0, 2 * blur) * 256 / (2 * blur).max(1);
                        assert_eq!(*a, alpha * (part * part / 256 * (768 - 2 * part) / 256) / 256, "blur {blur}, radius {radius}, {i} beside and {dy} below");
                    }
                }
            }
        }
    }
}
