// SPDX-License-Identifier: MPL-2.0

//! Window frames: border, title band and caption buttons.
//!
//! 3.11 follows `ubox-ui-era`'s `paint_311` and 10/11 its `paint_10` (bridge
//! w11/01 at 96 DPI), pixel for pixel. They are written over [`Target`] so that
//! painting clips and allocates nothing: the painters of that crate need a
//! buffer of the whole window. 9x has no painter there; it comes from our
//! mockup.

use ubox_ui_era::{Frame10Colors, Frame10Style};
use uui_scene::shape::{blend, centred, inset, intersect};
use uui_scene::{Axis, Scale, fit, mid, upright};
use uui_theme::{BorderKind, CaptionButton, ColorRef, Place, Rect, Rgb, State, Target, rgb};

use super::draw::{Point, cross, cut, dent, layer, outline, triangle};
use super::{Classic, ClassicEra, index::*};

/// The radius of a 10/11 window at 96 DPI (w11/01 §1.2).
const RADIUS: i32 = 8;
/// The end of the 9x title gradient (mockup `CLASSIC.title2`).
const TITLE_END: Rgb = 0x1084D0;

/// The colours of the 10/11 frame: the DWM ones of w11/01, which are not in the
/// system colour table. Those of the dark mode go with a dark window.
fn colors10(active: bool, dark: bool, square: bool) -> Frame10Colors {
    // in 10 the title is on white, or on black
    let bar = square.then_some(if dark { 0 } else { 0xFF_FFFF });
    let mut c = Frame10Colors::new(&Frame10Style { dark, active_bar: bar, ..Frame10Style::default() }, active);
    if square {
        c.bar = if active || !dark { bar.unwrap_or(c.bar) } else { 0x2B_2B2B };
        c.border_alpha = 190;
    }
    c
}

/// The side of a glyph of the 10/11 buttons, w11/01 §1.3 and §2: from the scale
/// alone, by the steps measured (10, 12, 15, 15 and 20 pixels from 100 to
/// 200 %), and above that the same steps of each whole scale.
fn glyph10(scale: Scale) -> i32 {
    let (most, n) = (scale.px16(10) / 16, scale.whole());
    [15 * n, 12 * n].into_iter().find(|side| *side <= most).unwrap_or(10 * n)
}

/// Pixels a rounded corner cuts from a row (the rule of `frame10`).
fn rounded_inset(row: i32, height: i32, radius: i32) -> i32 {
    let radius = radius.min(height / 2).max(0);
    let from_edge = row.min(height - 1 - row);
    if from_edge < radius { cut(from_edge, 2 * radius) } else { 0 }
}

/// The 10/11 border (translucent grey, rounded) and, above `bar_end`, the
/// title bar. The client area and what is outside the corners stay untouched.
fn frame10(t: &mut dyn Target, r: Rect, border: i32, radius: i32, bar_end: i32, colors: &Frame10Colors) {
    let (line, alpha, bar) = (rgb(colors.border), colors.border_alpha, rgb(colors.bar));
    let [l, top, right, bottom] = r;
    let radius = if border > 0 { radius } else { 0 };
    let inner_radius = (radius - border).max(0);
    let clip = intersect(r, t.clip());
    let (it, ib) = (top + border, bottom - border);
    // between the corners all rows are the same
    let straight = [top + radius.max(border), bottom - radius.max(border)];
    let mut y = clip[1];
    while y < clip[3] {
        let mut end = y + 1;
        if y >= straight[0] && y < straight[1] {
            end = if y < bar_end { bar_end.min(straight[1]) } else { straight[1] }.min(clip[3]);
        }
        let outer = rounded_inset(y - top, bottom - top, radius);
        let (x0, x1) = (l + outer, right - outer);
        if y < it || y >= ib {
            blend(t, [x0, y, x1, end], line, alpha);
        } else {
            let cut = rounded_inset(y - it, ib - it, inner_radius);
            let (i0, i1) = (l + border + cut, right - border - cut);
            blend(t, [x0, y, i0, end], line, alpha);
            blend(t, [i1, y, x1, end], line, alpha);
            if y < bar_end {
                t.fill([i0, y, i1, end], bar);
            }
        }
        y = end;
    }
}

impl Classic {
    /// The 3.11 ring: the colour, the two black lines and, on a sizing frame,
    /// the notches.
    fn ring311(&self, t: &mut dyn Target, r: Rect, width: i32, ring: Rgb, notches: bool, colors: &[ColorRef]) {
        let black = self.c(colors, WINDOW_FRAME);
        let s = self.stroke(1);
        let [x0, y0, x1, y1] = r;
        layer(t, r, width, ring, ring);
        for d in [0, width - s] {
            outline(t, inset(r, d), s, black);
        }
        if notches {
            // where a diagonal drag begins
            let notch = self.px(ubox_ui_era::CAPTION_BUTTON_WIDTH) + width;
            for x in [x0 + notch, x1 - notch - s] {
                t.fill([x, y0, x + s, y0 + width], black);
                t.fill([x, y1 - width, x + s, y1], black);
            }
            for y in [y0 + notch, y1 - notch - s] {
                t.fill([x0, y, x0 + width, y + s], black);
                t.fill([x1 - width, y, x1, y + s], black);
            }
        }
    }

    pub(super) fn frame_colors(&self, active: bool, colors: &[ColorRef]) -> Frame10Colors {
        colors10(active, self.night(colors), self.square)
    }

    fn frame_radius(&self) -> i32 {
        if self.square { 0 } else { self.px(RADIUS) }
    }

    pub(super) fn window_border(&self, t: &mut dyn Target, kind: BorderKind, width: i32, r: Rect, state: State, colors: &[ColorRef]) {
        if width <= 0 {
            return;
        }
        let active = state.has(State::ACTIVE);
        if self.era == ClassicEra::W10 {
            return frame10(t, r, width, self.frame_radius(), r[1], &self.frame_colors(active, colors));
        }
        if kind == BorderKind::Thin || width <= self.stroke(1) {
            return outline(t, r, width, self.c(colors, WINDOW_FRAME));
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
            layer(t, r, width, ring, ring);
            // the raised two-layer edge, without filling the inside
            let (s, c) = (self.stroke(1), |i| self.c(colors, i));
            if width >= 2 * s {
                // the brightest line is the second one, as on Windows 95 (a window of its notepad beside ours, 2027-01-01): at the very edge it is a line of its own
                layer(t, r, s, c(LIGHT_3D), c(DARK_SHADOW));
                layer(t, inset(r, s), s, c(LIGHT), c(SHADOW));
            }
        }
    }

    pub(super) fn window_back(&self, t: &mut dyn Target, r: Rect, caption: i32, border: i32, state: State, colors: &[ColorRef]) {
        let active = state.has(State::ACTIVE);
        let [x0, y0, x1, _] = r;
        let band = [x0 + border, y0 + border, x1 - border, y0 + border + caption];
        if self.era == ClassicEra::W10 {
            return frame10(t, r, border, self.frame_radius(), band[3], &self.frame_colors(active, colors));
        }
        self.window_border(t, BorderKind::Sizing, border, r, state, colors);
        if caption <= 0 {
            return;
        }
        let index = if active { ACTIVE_CAPTION } else { INACTIVE_CAPTION };
        let fill = self.c(colors, index);
        if self.era == ClassicEra::W311 {
            // the band ends in the black line above the client
            let s = self.stroke(1);
            t.fill(band, fill);
            t.fill([band[0], band[3] - s, band[2], band[3]], self.c(colors, WINDOW_FRAME));
        } else if active && self.raw(colors, index) == self.table[index] {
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
        let s = self.stroke(1);
        match self.era {
            ClassicEra::W311 => {
                let black = self.c(colors, WINDOW_FRAME);
                if button == CaptionButton::SystemMenu {
                    t.fill([x1 - s, y0, x1, y1], black);
                    self.caption_button(t, button, [x0, y0, x1 - s, y1], state, colors);
                } else {
                    // the line that separates the buttons from the title; the
                    // reference shows none between two buttons
                    if first {
                        t.fill([x0, y0, x0 + s, y1], black);
                    }
                    self.caption_button(t, button, [x0 + if first { s } else { 0 }, y0, x1, y1], state, colors);
                }
            }
            ClassicEra::W9x => {
                let gap = if button == CaptionButton::Close && x1 - x0 >= self.px(18) { self.px(2) } else { 0 };
                self.caption_button(t, button, [x0 + gap, y0, x1, y1], state, colors);
            }
            ClassicEra::W10 => {
                let corner = button == CaptionButton::Close && matches!(place, Place::Last | Place::Only);
                self.button10(t, button, r, state, corner, colors);
            }
        }
    }

    pub(super) fn caption_button(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, state: State, colors: &[ColorRef]) {
        match self.era {
            ClassicEra::W311 => self.button311(t, button, r, state, colors),
            ClassicEra::W9x => self.button9x(t, button, r, state, colors),
            ClassicEra::W10 => self.button10(t, button, r, state, false, colors),
        }
    }

    fn button311(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let disabled = state.has(State::DISABLED);
        let pushed = !disabled && state.has(State::PUSHED);
        let (scale, s) = (self.tune.scale, self.stroke(1));
        t.fill(r, c(FACE));
        if button == CaptionButton::SystemMenu {
            // a light bar with a black outline and a shadow
            let bar = centred(r, fit(x1 - x0, scale.px16(14)), fit(y1 - y0, scale.px16(4)));
            let bar = [bar[0], bar[1], bar[2] - s, bar[3]];
            t.fill([bar[0] + s, bar[1] + s, bar[2] + s, bar[3] + s], c(SHADOW));
            t.fill(bar, c(WINDOW_FRAME));
            t.fill(inset(bar, s), c(LIGHT));
            if pushed || state.has(State::OPEN) || state.has(State::SELECTED) {
                t.invert(r);
            }
            return;
        }
        if pushed {
            dent(t, r, s, c(SHADOW));
        } else {
            layer(t, r, s, c(LIGHT), c(SHADOW));
            layer(t, inset(r, s), s, c(LIGHT), c(SHADOW));
        }
        let ink = c(if disabled { GRAY_TEXT } else { WINDOW_FRAME });
        let d = if pushed { s } else { 0 };
        let room = [x0 + d, y0 + d, x1 + d, y1 + d];
        match button {
            CaptionButton::Minimize => self.pointer(t, room, Point::Down, ink),
            CaptionButton::Maximize => self.pointer(t, room, Point::Up, ink),
            CaptionButton::Restore => {
                // one above the other, with the middle between them
                let (n, gap) = (self.px(3), fit(y1 - y0, scale.px16(3)));
                let y = mid(room[1], room[3], gap);
                triangle(t, [room[0], y - n, room[2], y], n, Point::Up, ink);
                triangle(t, [room[0], y + gap, room[2], y + gap + n], n, Point::Down, ink);
            }
            // 3.11 has no close or help button; these are ours
            CaptionButton::Close => cross(t, self.glyph_box(room, 8, 8), scale.stroke(2), ink),
            _ => question(t, room, scale.px16(1), ink),
        }
    }

    /// A box of about `w` by `h` in the exact middle of `room`; between two
    /// sizes, the larger one.
    fn glyph_box(&self, room: Rect, w: i32, h: i32) -> Rect {
        let near = |room, want| fit(room, self.tune.scale.px16(want) + 8);
        centred(room, near(room[2] - room[0], w), near(room[3] - room[1], h))
    }

    fn button9x(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let disabled = state.has(State::DISABLED);
        let pushed = !disabled && state.has(State::PUSHED);
        let (scale, s) = (self.tune.scale, self.stroke(1));
        t.fill(r, c(FACE));
        if button == CaptionButton::SystemMenu {
            // a small window with a title, for an app without an icon
            let b = self.glyph_box(r, 12, 10);
            t.fill(b, c(WINDOW));
            outline(t, b, s, c(DARK_SHADOW));
            t.fill([b[0] + s, b[1] + s, b[2] - s, b[1] + 3 * s], c(ACTIVE_CAPTION));
            return;
        }
        self.bevel9x(t, r, pushed, colors);
        if !pushed {
            // those of a title have this line lighter than the face (Windows 95, 2027-01-01)
            layer(t, inset(r, s), s, c(LIGHT_3D), c(SHADOW));
        }
        let d = if pushed { s } else { 0 };
        let mut glyph = |ink, o: i32| {
            let d = d + o;
            let room = [x0 + d, y0 + d, x1 + d, y1 + d];
            let title = scale.stroke(2);
            let b = self.glyph_box(room, 9, 8);
            match button {
                CaptionButton::Minimize => {
                    let w = fit(x1 - x0, scale.px16(6));
                    let x = mid(room[0], room[2], w);
                    t.fill([x, b[3] - title, x + w, b[3]], ink);
                }
                CaptionButton::Maximize => window_glyph(t, b, s, title, ink),
                CaptionButton::Restore => restore_glyph(t, b, self.px(3), s, title, ink),
                CaptionButton::Close => cross(t, self.glyph_box(room, 8, 8), title, ink),
                _ => question(t, room, scale.px16(1), ink),
            }
        };
        if disabled {
            glyph(c(LIGHT), s);
            glyph(c(GRAY_TEXT), 0);
        } else {
            glyph(c(BUTTON_TEXT), 0);
        }
    }

    fn button10(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, state: State, corner: bool, table: &[ColorRef]) {
        let colors = self.frame_colors(state.has(State::ACTIVE), table);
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
            // only the top of the button meets the window corner
            let radius = if corner && !self.square { self.px(RADIUS) - self.px(1) } else { 0 };
            let foot = (y0 + radius).min(y1);
            for y in y0..foot {
                t.fill([x0, y, x1 - cut(y - y0, 2 * radius), y + 1], rgb(back));
            }
            t.fill([x0, foot, x1, y1], rgb(back));
        }
        let ink = rgb(ink);
        // it does not grow with a button as tall as its row (docs/scaffold.md A9)
        let g = glyph10(self.tune.scale);
        let (w, d) = (self.stroke(1), g / 5);
        let square = centred(r, g, g);
        match button {
            CaptionButton::Minimize => t.fill(centred(r, g, w), ink),
            CaptionButton::Maximize => outline(t, square, w, ink),
            CaptionButton::Restore => restore_glyph(t, square, d, w, w, ink),
            CaptionButton::Close => cross(t, square, w, ink),
            CaptionButton::SystemMenu => outline(t, square, self.stroke(1), ink),
            CaptionButton::Help => question(t, r, g * 8 / 5, ink),
        }
    }
}

/// A small window: an outline `s` thick with a title of `title`.
fn window_glyph(t: &mut dyn Target, r: Rect, s: i32, title: i32, ink: Rgb) {
    outline(t, r, s, ink);
    t.fill([r[0], r[1], r[2], r[1] + title], ink);
}

/// Two windows, the front one `d` down and left of what shows of the other.
fn restore_glyph(t: &mut dyn Target, r: Rect, d: i32, s: i32, title: i32, ink: Rgb) {
    let [x0, y0, x1, y1] = r;
    window_glyph(t, [x0, y0 + d, x1 - d, y1], s, title, ink);
    t.fill([x0 + d, y0, x1, y0 + title], ink);
    t.fill([x0 + d, y0, x0 + d + s, y0 + d], ink);
    t.fill([x1 - s, y0, x1, y1 - d], ink);
    t.fill([x1 - d, y1 - d - s, x1, y1 - d], ink);
}

/// A question mark of 6 by 9 cells of `cell16` (in 1/16 of a pixel) in the
/// middle of `room`. Where the parities differ, the columns part by one pixel in
/// the middle and the stem is one pixel shorter. It never turns over.
fn question(t: &mut dyn Target, room: Rect, cell16: i32, ink: Rgb) {
    // row, and the columns it goes from and to
    const RUNS: [(i32, i32, i32); 9] = [(0, 1, 5), (1, 0, 2), (1, 4, 6), (2, 4, 6), (3, 3, 5), (4, 2, 4), (5, 2, 4), (7, 2, 4), (8, 2, 4)];
    let at = |n: i32| (n * cell16 + 8) >> 4;
    let (half, high) = (at(3), at(9));
    let (part, less) = ((room[2] - room[0]) & 1, (room[3] - room[1] - high) & 1);
    let (x, y) = (mid(room[0], room[2], 2 * half + part), mid(room[1], room[3], high - less));
    let left = |n: i32| x + half - at(3 - n);
    let right = |n: i32| x + half + part + at(n - 3);
    let row = |n: i32| y + at(n) - if n > 4 { less } else { 0 };
    upright(t, room, |t| {
        for (j, from, to) in RUNS {
            t.fill([if from < 4 { left(from.min(3)) } else { right(from) }, row(j), if to > 2 { right(to) } else { left(to) }, row(j + 1)], ink);
        }
    });
}
