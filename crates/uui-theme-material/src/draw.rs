// SPDX-License-Identifier: MPL-2.0

//! Drawing helpers of the theme: layers, outlines, focus rings and the few
//! glyphs (our own lines), all inside the rectangle given.

use uui_scene::shape::{Brush, Corners, Smoothing, blend_round, fill_round, inset, intersect, isqrt, line16, stroke_round};
use uui_scene::{Mask, MaskDepth, mid};
use uui_theme::{Rect, Rgb, State, Target};

use crate::Material;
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

fn level(height: i32) -> Option<&'static (i32, Cast, Cast)> {
    (height > 0).then(|| LEVELS.iter().find(|l| l.0 >= height).unwrap_or(&LEVELS[4]))
}

/// How far the shadow of a surface at this height goes, in logical pixels.
pub(crate) fn reach(height: i32) -> i32 {
    level(height).map_or(0, |(_, _, a)| a.down + a.blur + a.spread)
}

/// A blurred rounded rectangle, in 1/16 of a pixel.
struct Soft {
    /// The rectangle without its corners: the distance is measured from it.
    core: Rect,
    radius: i32,
    blur: i32,
    alpha: i32,
}

impl Soft {
    fn new(r: Rect, radius: i32, cast: &Cast, alpha: i32, dp: impl Fn(i32) -> i32) -> Soft {
        let (down, spread) = (dp(cast.down), dp(cast.spread));
        // the radius grows as much as the rectangle, so the core does not change
        let core = inset([r[0], r[1] + down, r[2], r[3] + down], radius);
        Soft { core: core.map(|v| v * 16), radius: (radius + spread) * 16, blur: dp(cast.blur) * 16, alpha }
    }

    /// Signed distances from the middle of a pixel to the core.
    fn away(from: i32, to: i32, at: i32) -> i32 {
        let at = at * 16 + 8;
        (from - at).max(at - to)
    }

    fn at(&self, dx: i32, dy: i32) -> i32 {
        let out = if dx <= 0 || dy <= 0 { dx.max(dy) } else { isqrt((dx * dx + dy * dy) as u32) as i32 };
        // half at the border, nothing at `blur` from it, along a smooth step
        let left = (self.radius + self.blur - out).clamp(0, 2 * self.blur);
        let s = left * 256 / (2 * self.blur).max(1);
        self.alpha * (s * s / 256 * (768 - 2 * s) / 256) / 256
    }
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

    /// The focus ring, outside a control or inside an item that touches its neighbours.
    pub(crate) fn focus(&self, t: &mut dyn Target, r: Rect, shape: Corners, s: State, inside: bool) {
        if s.has(State::FOCUSED) && !s.has(State::DISABLED) {
            let width = self.px(T::FocusThickness);
            let out = self.px(if inside { T::FocusInner } else { T::FocusOuter }) + width;
            self.stroke(t, inset(r, -out), shape.inner(-out), width, self.rgb(T::SysSecondary));
        }
    }

    /// The two shadows of a surface at the height of a token, in one blend for each pixel. What the surface covers
    /// is not painted.
    pub(crate) fn elevate(&self, t: &mut dyn Target, r: Rect, radius: i32, height: T) {
        let Some((_, key, ambient)) = level(self.number(height)).filter(|_| self.number(T::UShadow) != 0) else { return };
        let radius = radius.min((r[2] - r[0]).min(r[3] - r[1]) / 2);
        let soft = [(key, KEY), (ambient, AMBIENT)].map(|(cast, alpha)| Soft::new(r, radius, cast, alpha, |v| self.dp(v)));
        let far = self.dp(ambient.down) + self.dp(ambient.blur) + self.dp(ambient.spread);
        let clip = intersect(inset(r, -far), t.clip());
        let color = self.rgb(T::SysShadow);
        for y in clip[1]..clip[3] {
            let dy = [0, 1].map(|i| Soft::away(soft[i].core[1], soft[i].core[3], y));
            let at = |x: i32| {
                let [a, b] = [0, 1].map(|i| soft[i].at(Soft::away(soft[i].core[0], soft[i].core[2], x), dy[i]));
                (a + b - a * b / 255) as u8
            };
            // what the surface hides: all of a row, but for its corners
            let hidden = if y < r[1] || y >= r[3] {
                (r[0], r[0])
            } else if y < r[1] + radius || y >= r[3] - radius {
                (r[0] + radius, r[2] - radius)
            } else {
                (r[0], r[2])
            };
            // straight above and below, the shadow does not change along the row
            let flat = if dy[0] >= 0 && dy[1] >= 0 { (r[0] + radius, r[2] - radius) } else { (0, 0) };
            let same = at(flat.0);
            for (from, to) in [(clip[0], hidden.0.min(clip[2])), (hidden.1.max(clip[0]), clip[2])] {
                let mut x = from;
                while x < to {
                    let mut row = [0; 64];
                    let n = (to - x).min(64) as usize;
                    for (px, a) in (x..).zip(&mut row[..n]) {
                        *a = if px >= flat.0 && px < flat.1 { same } else { at(px) };
                    }
                    if row[..n].iter().any(|a| *a != 0) {
                        t.mask(x, y, &Mask { width: n as i32, height: 1, stride: n, depth: MaskDepth::A8, bits: &row[..n] }, color);
                    }
                    x += n as i32;
                }
            }
        }
    }

    /// A raised surface: with shadows off, a line tells it from what is behind.
    pub(crate) fn surface(&self, t: &mut dyn Target, r: Rect, radius: i32, color: Rgb, height: T) {
        self.elevate(t, r, radius, height);
        self.fill(t, r, Corners::all(radius), color);
        self.edge_of(t, r, radius, height);
    }

    /// That line.
    pub(crate) fn edge_of(&self, t: &mut dyn Target, r: Rect, radius: i32, height: T) {
        if self.number(T::UShadow) == 0 && self.number(height) > 0 {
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

    /// A glyph in a square of `size` pixels in the middle of `r`.
    pub(crate) fn glyph(&self, t: &mut dyn Target, g: Glyph, r: Rect, size: i32, color: Rgb) {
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
