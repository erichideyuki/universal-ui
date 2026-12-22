// SPDX-License-Identifier: MPL-2.0

//! Window frames: border, title band and caption buttons.
//!
//! 3.11 follows `ubox-ui-era`'s `paint_311` and 10/11 its `paint_10` (bridge
//! w11/01 at 96 DPI), pixel for pixel. They are written over [`Target`] so that
//! painting clips and allocates nothing: the painters of that crate need a
//! buffer of the whole window. 9x has no painter there; it comes from our
//! mockup.

use ubox_ui_era::{Frame10Colors, Frame10Style};
use uui_scene::Axis;
use uui_scene::shape::{blend, inset, intersect};
use uui_theme::{BorderKind, CaptionButton, ColorRef, Place, Rect, Rgb, State, Target, rgb};

use super::draw::{Point, triangle};
use super::{Classic, ClassicEra, index::*};
use crate::pixel::{layer, outline};

/// The radius of a 10/11 window at 96 DPI (w11/01 §1.2).
const RADIUS: i32 = 8;
/// The end of the 9x title gradient (mockup `CLASSIC.title2`).
const TITLE_END: Rgb = 0x1084D0;

/// The colours of the 10/11 frame: the DWM ones of w11/01, which are not in the
/// system colour table.
pub(super) fn colors10(active: bool) -> Frame10Colors {
    Frame10Colors::new(&Frame10Style::default(), active)
}

/// Pixels a rounded corner cuts from a row (the rule of `frame10`: a pixel is
/// kept when its centre is inside the circle).
fn rounded_inset(row: i32, height: i32, radius: i32) -> i32 {
    let radius = radius.min(height / 2).clamp(0, 4096);
    let from_edge = if row < radius {
        row
    } else if row >= height - radius {
        height - 1 - row
    } else {
        return 0;
    };
    let r2 = 4 * i64::from(radius) * i64::from(radius);
    let dy = i64::from(2 * (radius - from_edge) - 1);
    let mut x = 0;
    while x < radius {
        let dx = i64::from(2 * (radius - x) - 1);
        if dx * dx + dy * dy <= r2 {
            break;
        }
        x += 1;
    }
    x
}

/// The 10/11 border (translucent grey, rounded) and, above `bar_end`, the
/// title bar. The client area and what is outside the corners stay untouched.
fn frame10(t: &mut dyn Target, r: Rect, border: i32, bar_end: i32, state: State) {
    let colors = colors10(state.has(State::ACTIVE));
    let (line, alpha, bar) = (rgb(colors.border), colors.border_alpha, rgb(colors.bar));
    let [l, top, right, bottom] = r;
    let radius = if border > 0 { RADIUS } else { 0 };
    let inner_radius = (radius - border).max(0);
    let clip = intersect(r, t.clip());
    for y in clip[1]..clip[3] {
        let outer = rounded_inset(y - top, bottom - top, radius);
        let (x0, x1) = (l + outer, right - outer);
        let (it, ib) = (top + border, bottom - border);
        if y < it || y >= ib {
            blend(t, [x0, y, x1, y + 1], line, alpha);
            continue;
        }
        let cut = rounded_inset(y - it, ib - it, inner_radius);
        let (i0, i1) = (l + border + cut, right - border - cut);
        blend(t, [x0, y, i0, y + 1], line, alpha);
        blend(t, [i1, y, x1, y + 1], line, alpha);
        if y < bar_end {
            t.fill([i0, y, i1, y + 1], bar);
        }
    }
}

impl Classic {
    /// The 3.11 ring: the colour, the two black lines and, on a sizing frame,
    /// the notches.
    fn ring311(&self, t: &mut dyn Target, r: Rect, width: i32, ring: Rgb, notches: bool, colors: &[ColorRef]) {
        let black = self.c(colors, WINDOW_FRAME);
        let [x0, y0, x1, y1] = r;
        for edge in [[x0, y0, x1, y0 + width], [x0, y1 - width, x1, y1], [x0, y0, x0 + width, y1], [x1 - width, y0, x1, y1]] {
            t.fill(edge, ring);
        }
        for d in [0, width - 1] {
            outline(t, inset(r, d), black);
        }
        if notches {
            // where a diagonal drag begins
            let notch = ubox_ui_era::CAPTION_BUTTON_WIDTH + width;
            for x in [x0 + notch, x1 - notch - 1] {
                t.fill([x, y0, x + 1, y0 + width], black);
                t.fill([x, y1 - width, x + 1, y1], black);
            }
            for y in [y0 + notch, y1 - notch - 1] {
                t.fill([x0, y, x0 + width, y + 1], black);
                t.fill([x1 - width, y, x1, y + 1], black);
            }
        }
    }

    pub(super) fn window_border(&self, t: &mut dyn Target, kind: BorderKind, width: i32, r: Rect, state: State, colors: &[ColorRef]) {
        if width <= 0 {
            return;
        }
        let active = state.has(State::ACTIVE);
        if self.era == ClassicEra::W10 {
            return frame10(t, r, width, r[1], state);
        }
        let [x0, y0, x1, y1] = r;
        if kind == BorderKind::Thin || width == 1 {
            for edge in [[x0, y0, x1, y0 + width], [x0, y1 - width, x1, y1], [x0, y0, x0 + width, y1], [x1 - width, y0, x1, y1]] {
                t.fill(edge, self.c(colors, WINDOW_FRAME));
            }
            return;
        }
        let ring = self.c(
            colors,
            match (kind, self.era, active) {
                (BorderKind::Dialog, ClassicEra::W311, true) => ACTIVE_CAPTION,
                (BorderKind::Dialog, ClassicEra::W311, false) => INACTIVE_CAPTION,
                (_, _, true) => ACTIVE_BORDER,
                (_, _, false) => INACTIVE_BORDER,
            },
        );
        if self.era == ClassicEra::W311 {
            self.ring311(t, r, width, ring, kind == BorderKind::Sizing, colors);
        } else {
            for edge in [[x0, y0, x1, y0 + width], [x0, y1 - width, x1, y1], [x0, y0, x0 + width, y1], [x1 - width, y0, x1, y1]] {
                t.fill(edge, ring);
            }
            if width >= 2 {
                self.bevel_ring(t, r, colors);
            }
        }
    }

    /// The raised two-layer edge of a 9x window, without filling the inside.
    fn bevel_ring(&self, t: &mut dyn Target, r: Rect, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        layer(t, r, c(LIGHT), c(DARK_SHADOW));
        layer(t, inset(r, 1), c(FACE), c(SHADOW));
    }

    pub(super) fn window_back(&self, t: &mut dyn Target, r: Rect, caption: i32, border: i32, state: State, colors: &[ColorRef]) {
        let active = state.has(State::ACTIVE);
        let [x0, y0, x1, _] = r;
        let band = [x0 + border, y0 + border, x1 - border, y0 + border + caption];
        if self.era == ClassicEra::W10 {
            return frame10(t, r, border, band[3], state);
        }
        self.window_border(t, BorderKind::Sizing, border, r, state, colors);
        if caption <= 0 {
            return;
        }
        let index = if active { ACTIVE_CAPTION } else { INACTIVE_CAPTION };
        let fill = self.c(colors, index);
        if self.era == ClassicEra::W311 {
            // the last row of the band is the black line above the client
            t.fill([band[0], band[1], band[2], band[3] - 1], fill);
            t.fill([band[0], band[3] - 1, band[2], band[3]], self.c(colors, WINDOW_FRAME));
        } else if active && self.raw(colors, index) == self.table()[index] {
            t.gradient(band, fill, TITLE_END, Axis::Horizontal);
        } else {
            // a caller's own caption colour stays flat
            t.fill(band, fill);
        }
    }

    /// The caption button of `Common`, with what each look keeps inside the
    /// box: the black lines of 3.11, the gap before the 9x close and the rounded
    /// window corner of 10/11.
    pub(super) fn group_button(&self, t: &mut dyn Target, button: CaptionButton, place: Place, r: Rect, state: State, colors: &[ColorRef]) {
        let first = matches!(place, Place::First | Place::Only);
        let [x0, y0, x1, y1] = r;
        match self.era {
            ClassicEra::W311 => {
                let black = self.c(colors, WINDOW_FRAME);
                if button == CaptionButton::SystemMenu {
                    t.fill([x1 - 1, y0, x1, y1], black);
                    self.caption_button(t, button, [x0, y0, x1 - 1, y1], state, colors);
                } else {
                    // the line that separates the buttons from the title; the
                    // reference shows none between two buttons
                    if first {
                        t.fill([x0, y0, x0 + 1, y1], black);
                    }
                    self.caption_button(t, button, [x0 + i32::from(first), y0, x1, y1], state, colors);
                }
            }
            ClassicEra::W9x => {
                let gap = if button == CaptionButton::Close && x1 - x0 >= 18 { 2 } else { 0 };
                self.caption_button(t, button, [x0 + gap, y0, x1, y1], state, colors);
            }
            ClassicEra::W10 => {
                let corner = button == CaptionButton::Close && matches!(place, Place::Last | Place::Only);
                self.button10(t, button, r, state, corner);
            }
        }
    }

    pub(super) fn caption_button(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, state: State, colors: &[ColorRef]) {
        match self.era {
            ClassicEra::W311 => self.button311(t, button, r, state, colors),
            ClassicEra::W9x => self.button9x(t, button, r, state, colors),
            ClassicEra::W10 => self.button10(t, button, r, state, false),
        }
    }

    fn button311(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let disabled = state.has(State::DISABLED);
        let pushed = !disabled && state.has(State::PUSHED);
        t.fill(r, c(FACE));
        if button == CaptionButton::SystemMenu {
            let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
            t.fill([cx - 6, cy - 1, cx + 7, cy + 3], c(SHADOW));
            t.fill([cx - 7, cy - 2, cx + 6, cy + 2], c(WINDOW_FRAME));
            t.fill([cx - 6, cy - 1, cx + 5, cy + 1], c(LIGHT));
            if pushed || state.has(State::OPEN) || state.has(State::SELECTED) {
                t.invert(r);
            }
            return;
        }
        let (shadow, light) = (c(SHADOW), c(LIGHT));
        if pushed {
            t.fill([x0, y0, x1, y0 + 1], shadow);
            t.fill([x0, y0, x0 + 1, y1], shadow);
        } else {
            t.fill([x0, y0, x1 - 1, y0 + 1], light);
            t.fill([x0, y0, x0 + 1, y1 - 1], light);
            t.fill([x0 + 1, y0 + 1, x1 - 2, y0 + 2], light);
            t.fill([x0 + 1, y0 + 1, x0 + 2, y1 - 2], light);
            t.fill([x0, y1 - 1, x1, y1], shadow);
            t.fill([x1 - 1, y0, x1, y1], shadow);
            t.fill([x0 + 1, y1 - 2, x1, y1 - 1], shadow);
            t.fill([x1 - 2, y0 + 1, x1 - 1, y1], shadow);
        }
        let ink = c(if disabled { GRAY_TEXT } else { WINDOW_FRAME });
        let d = i32::from(pushed);
        let (cx, cy) = ((x0 + x1) / 2 + d, (y0 + y1) / 2 + d);
        match button {
            CaptionButton::Minimize => triangle(t, cx, cy + 1, 4, Point::Down, ink),
            CaptionButton::Maximize => triangle(t, cx, cy, 4, Point::Up, ink),
            CaptionButton::Restore => {
                triangle(t, cx, cy - 3, 3, Point::Up, ink);
                triangle(t, cx, cy + 3, 3, Point::Down, ink);
            }
            // 3.11 has no close or help button; these are ours
            CaptionButton::Close => cross(t, cx - 4, cy - 4, 8, 8, 2, ink),
            _ => question(t, cx - 3, cy - 4, ink),
        }
    }

    fn button9x(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let disabled = state.has(State::DISABLED);
        let pushed = !disabled && state.has(State::PUSHED);
        t.fill(r, c(FACE));
        if button == CaptionButton::SystemMenu {
            // a small window with a title, for an app without an icon
            let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
            t.fill([cx - 6, cy - 5, cx + 6, cy + 5], c(WINDOW));
            outline(t, [cx - 6, cy - 5, cx + 6, cy + 5], c(DARK_SHADOW));
            t.fill([cx - 5, cy - 4, cx + 5, cy - 2], c(ACTIVE_CAPTION));
            return;
        }
        self.bevel9x(t, r, pushed, colors);
        let d = i32::from(pushed);
        let (cx, cy) = ((x0 + x1) / 2 + d, (y0 + y1) / 2 + d);
        let mut glyph = |ink, o: i32| {
            let (cx, cy) = (cx + o, cy + o);
            match button {
                CaptionButton::Minimize => t.fill([cx - 4, cy + 2, cx + 2, cy + 4], ink),
                CaptionButton::Maximize => window_glyph(t, [cx - 5, cy - 4, cx + 4, cy + 4], ink),
                CaptionButton::Restore => {
                    window_glyph(t, [cx - 2, cy - 5, cx + 4, cy + 1], ink);
                    window_glyph(t, [cx - 5, cy - 1, cx + 1, cy + 4], ink);
                }
                CaptionButton::Close => cross(t, cx - 4, cy - 3, 8, 7, 2, ink),
                _ => question(t, cx - 3, cy - 4, ink),
            }
        };
        if disabled {
            glyph(c(LIGHT), 1);
            glyph(c(GRAY_TEXT), 0);
        } else {
            glyph(c(BUTTON_TEXT), 0);
        }
    }

    fn button10(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, state: State, corner: bool) {
        let colors = colors10(state.has(State::ACTIVE));
        let [x0, y0, x1, y1] = r;
        let close = button == CaptionButton::Close;
        let disabled = state.has(State::DISABLED);
        let (back, ink) = if disabled {
            (None, colors.close_disabled)
        } else if state.has(State::PUSHED) {
            if close {
                (Some(colors.close_pressed), colors.close_glyph)
            } else {
                (Some(colors.pressed), colors.hover_glyph)
            }
        } else if state.has(State::HOT) {
            if close {
                (Some(colors.close_hover), colors.close_glyph)
            } else {
                (Some(colors.hover), colors.hover_glyph)
            }
        } else {
            (None, colors.glyph)
        };
        if let Some(back) = back {
            for y in y0..y1 {
                // only the top of the button meets the window corner
                let cut = if corner && y - y0 < RADIUS { rounded_inset(y - y0, 4 * RADIUS, RADIUS - 1) } else { 0 };
                t.fill([x0, y, x1 - cut, y + 1], rgb(back));
            }
        }
        let ink = rgb(ink);
        // w11/01 §1.3: a 10 pixel glyph, stroke 1, in a box 29 high; a taller
        // button scales it (docs/scaffold.md A9)
        let g = ((10 * (y1 - y0) + 14) / 29).max(10);
        let (w, d) = ((g + 5) / 10, g / 5);
        let (gx, gy) = (x0 + (x1 - x0 - g) / 2, y0 + (y1 - y0 - g) / 2);
        let square = [gx, gy, gx + g, gy + g];
        let thick = |t: &mut dyn Target, r: Rect| (0..w).for_each(|i| outline(t, inset(r, i), ink));
        match button {
            CaptionButton::Minimize => {
                let y = y0 + (y1 - y0 - w) / 2;
                t.fill([gx, y, gx + g, y + w], ink);
            }
            CaptionButton::Maximize => thick(t, square),
            CaptionButton::Restore => {
                let (right, foot) = (gx + g, gy + g - d);
                thick(t, [gx, gy + d, right - d, gy + g]);
                t.fill([gx + d, gy, right, gy + w], ink);
                t.fill([right - w, gy, right, foot], ink);
                t.fill([gx + d, gy, gx + d + w, gy + d], ink);
                t.fill([right - d, foot - w, right, foot], ink);
            }
            CaptionButton::Close => cross(t, gx, gy, g, g, w, ink),
            CaptionButton::SystemMenu => outline(t, square, ink),
            CaptionButton::Help => question(t, gx + 2, gy + 1, ink),
        }
    }
}

/// A small window: an outline with a 2 pixel title.
fn window_glyph(t: &mut dyn Target, r: Rect, ink: Rgb) {
    outline(t, r, ink);
    t.fill([r[0], r[1], r[2], r[1] + 2], ink);
}

/// An X of `w` by `h`, each stroke `s` wide.
fn cross(t: &mut dyn Target, x: i32, y: i32, w: i32, h: i32, s: i32, ink: Rgb) {
    for i in 0..h {
        let a = i * (w - s) / (h - 1).max(1);
        t.fill([x + a, y + i, x + a + s, y + i + 1], ink);
        t.fill([x + w - s - a, y + i, x + w - a, y + i + 1], ink);
    }
}

/// A question mark, 6 by 9.
fn question(t: &mut dyn Target, x: i32, y: i32, ink: Rgb) {
    const ROWS: [u8; 9] = [0b011110, 0b110011, 0b000011, 0b000110, 0b001100, 0b001100, 0, 0b001100, 0b001100];
    for (j, row) in ROWS.iter().enumerate() {
        for i in 0..6 {
            if row >> (5 - i) & 1 == 1 {
                t.fill([x + i, y + j as i32, x + i + 1, y + j as i32 + 1], ink);
            }
        }
    }
}
