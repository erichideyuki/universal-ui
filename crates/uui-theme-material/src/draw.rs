// SPDX-License-Identifier: MPL-2.0

//! Drawing helpers of the theme: layers, outlines, focus rings and the few
//! glyphs (our own lines), all inside the rectangle given.

use uui_scene::shape::{Brush, Corners, Smoothing, blend_round, fill_round, inset, line16, mix, shadow, stroke_round};
use uui_theme::{Rect, Rgb, State, Target};

use crate::Material;
use crate::measures::layer;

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

impl Material {
    pub(crate) fn smoothing(&self) -> Smoothing {
        if self.low_res { Smoothing::Hard } else { Smoothing::Smooth }
    }

    pub(crate) fn fill(&self, t: &mut dyn Target, r: Rect, radius: i32, color: Rgb) {
        fill_round(t, r, Corners::all(radius), Brush::Solid(color), self.smoothing());
    }

    pub(crate) fn fill_corners(&self, t: &mut dyn Target, r: Rect, c: Corners, color: Rgb) {
        fill_round(t, r, c, Brush::Solid(color), self.smoothing());
    }

    pub(crate) fn stroke(&self, t: &mut dyn Target, r: Rect, radius: i32, width: i32, color: Rgb) {
        stroke_round(t, r, Corners::all(radius), width, color, self.smoothing());
    }

    /// The state layer of hover or press, over whatever is there.
    pub(crate) fn state_layer(&self, t: &mut dyn Target, r: Rect, c: Corners, color: Rgb, state: State) {
        if state.has(State::DISABLED) {
            return;
        }
        let alpha = if state.has(State::PUSHED) {
            layer::PUSHED
        } else if state.has(State::HOT) {
            layer::HOVER
        } else {
            return;
        };
        blend_round(t, r, c, color, alpha, self.smoothing());
    }

    /// The focus ring: two pixels, `gap` inside the rectangle.
    pub(crate) fn focus(&self, t: &mut dyn Target, r: Rect, radius: i32, color: Rgb, state: State, gap: i32) {
        if state.has(State::FOCUSED) && !state.has(State::DISABLED) {
            let radius = if radius == i32::MAX { radius } else { (radius - gap).max(0) };
            self.stroke(t, inset(r, gap), radius, 2, color);
        }
    }

    /// Elevation: a shadow in the reference flavour, nothing in the others.
    pub(crate) fn elevate(&self, t: &mut dyn Target, r: Rect, radius: i32, level: i32) {
        if self.m.shadow {
            let radius = radius.min((r[2] - r[0]).min(r[3] - r[1]) / 2);
            shadow(t, r, radius, level * 3, level, layer::SHADOW);
        }
    }

    /// A raised surface: shadow in the reference, outline in the others.
    pub(crate) fn surface(&self, t: &mut dyn Target, r: Rect, radius: i32, color: Rgb, level: i32) {
        self.elevate(t, r, radius, level);
        self.fill(t, r, radius, color);
        if !self.m.shadow {
            self.stroke(t, r, radius, 1, self.c.outline_variant);
        }
    }

    pub(crate) fn disabled_ink(&self) -> Rgb {
        mix(self.c.surface, self.c.on_surface, layer::DISABLED_INK)
    }

    /// `color`, or the disabled ink when the state says so.
    pub(crate) fn dim(&self, color: Rgb, state: State) -> Rgb {
        if state.has(State::DISABLED) { self.disabled_ink() } else { color }
    }

    /// A glyph in a square of `size` pixels in the middle of `r`.
    pub(crate) fn glyph(&self, t: &mut dyn Target, g: Glyph, r: Rect, size: i32, color: Rgb) {
        let size = size.min(r[2] - r[0]).min(r[3] - r[1]);
        // the drawing lives in a box of 16 units, centred
        let (ox, oy) = ((r[0] + r[2]) * 8 - size * 8, (r[1] + r[3]) * 8 - size * 8);
        let p = |x: i32, y: i32| (ox + x * size, oy + y * size);
        let width = (size * 16 / 10).max(18);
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
