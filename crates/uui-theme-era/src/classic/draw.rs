// SPDX-License-Identifier: MPL-2.0

//! The parts a personality asks for: the control families of `ubox-ui-era`
//! written over [`Target`], scroll bars, menus and bevels.

use uui_scene::shape::{Brush, Corners, Smoothing, centred, disc16, fill_round, inset, intersect, is_empty, line16, mix, ring16, shadow, stroke_round};
use uui_scene::{Pattern8, fit, mid, upright};
use uui_theme::{Bevel, ColorRef, ColorRole, Corner, Edge, Effect, Part, Rect, Rgb, ScrollPart, Sides, State, Style, Target};

use super::{Classic, ClassicEra, index::*, lit, win32};

/// How far the soft shadow of the flat look spreads, and with its descent.
const SHADOW_BLUR: i32 = 8;
pub(super) const SHADOW_REACH: i32 = 10;

/// Where an arrow points.
#[derive(Clone, Copy)]
pub(super) enum Point {
    Up,
    Down,
    Left,
    Right,
}

/// An arrow `n` pixels deep in the middle of `room`: a point `head` deep, which
/// opens one pixel to each side per row, and a stem `stem` wide. The rows have
/// the parity of the room, so both halves are equal.
fn arrow(t: &mut dyn Target, room: Rect, (n, head, stem): (i32, i32, i32), point: Point, color: Rgb) {
    let upright = matches!(point, Point::Up | Point::Down);
    let ([a0, a1], [c0, c1]) = if upright { ([room[1], room[3]], [room[0], room[2]]) } else { ([room[0], room[2]], [room[1], room[3]]) };
    let tip = 2 - ((c1 - c0) & 1);
    let start = mid(a0, a1, n);
    for i in 0..n {
        let from_tip = if matches!(point, Point::Up | Point::Left) { i } else { n - 1 - i };
        let w = if from_tip < head { tip + 2 * from_tip } else { stem };
        let (a, c) = (start + i, mid(c0, c1, w));
        t.fill(if upright { [c, a, c + w, a + 1] } else { [a, c, a + 1, c + w] }, color);
    }
}

/// A solid triangle, exactly `n` rows deep.
pub(super) fn triangle(t: &mut dyn Target, room: Rect, n: i32, point: Point, color: Rgb) {
    arrow(t, room, (n, n, 0), point, color);
}

/// One layer of relief, `w` thick: `a` on the top and left, `b` on the bottom
/// and right, which own the shared corners.
pub(super) fn layer(t: &mut dyn Target, r: Rect, w: i32, a: Rgb, b: Rgb) {
    let [x0, y0, x1, y1] = r;
    t.fill([x0, y0, x1, y0 + w], a);
    t.fill([x0, y0, x0 + w, y1], a);
    t.fill([x0, y1 - w, x1, y1], b);
    t.fill([x1 - w, y0, x1, y1], b);
}

/// The top and left lines alone, whole: a button of 3.11 held down.
pub(super) fn dent(t: &mut dyn Target, r: Rect, w: i32, color: Rgb) {
    t.fill([r[0], r[1], r[2], r[1] + w], color);
    t.fill([r[0], r[1], r[0] + w, r[3]], color);
}

/// The outline of `r`, `w` thick, inside it.
pub(super) fn outline(t: &mut dyn Target, r: Rect, w: i32, color: Rgb) {
    layer(t, r, w, color, color);
}

/// Pixels a circle `d` wide leaves out at the start of its row `row`: a pixel
/// is inside when its centre is (the rule of the frames of `ubox-ui-era`; it
/// also gives its 12 pixel radio).
pub(super) fn cut(row: i32, d: i32) -> i32 {
    let half = |v: i32| i64::from(2 * v + 1 - d);
    let room = i64::from(d) * i64::from(d) - half(row) * half(row);
    (0..d / 2).find(|x| half(*x) * half(*x) <= room).unwrap_or(d / 2)
}

/// A circle `d` wide by whole pixels.
fn disc(t: &mut dyn Target, x: i32, y: i32, d: i32, color: Rgb) {
    for row in 0..d {
        let a = cut(row, d);
        t.fill([x + a, y + row, x + d - a, y + row + 1], color);
    }
}

/// An X over the whole of `r`, which is square or nearly so, each stroke `w`
/// wide. The rows go in pairs from both ends, so it is symmetrical.
pub(super) fn cross(t: &mut dyn Target, r: Rect, w: i32, color: Rgb) {
    let [x0, y0, x1, y1] = r;
    let most = (x1 - x0 - w) / 2;
    for i in 0..(y1 - y0 + 1) / 2 {
        let a = i.min(most);
        for y in [y0 + i, y1 - 1 - i] {
            t.fill([x0 + a, y, x0 + a + w, y + 1], color);
            t.fill([x1 - a - w, y, x1 - a, y + 1], color);
        }
    }
}

/// `n` thousandths of the smaller side of `r`, in 1/16 of a pixel.
fn share16(r: Rect, n: i32) -> i32 {
    ((r[2] - r[0]).min(r[3] - r[1]) * 16 * n + 500) / 1000
}

impl Classic {
    /// Whether the curves have grey levels.
    pub(super) fn smooth(&self) -> Smoothing {
        if self.flat() && self.effect(Effect::Smooth) != 0 { Smoothing::Smooth } else { Smoothing::Hard }
    }

    /// The corners the flat look gives to a part; none in 3.11 and 9x.
    pub(super) fn corners(&self, corner: Corner) -> Corners {
        if self.flat() { Corners::all(self.px(self.corner(corner))) } else { Corners::NONE }
    }

    pub(super) fn round(&self, t: &mut dyn Target, r: Rect, corners: Corners, color: Rgb) {
        fill_round(t, r, corners, Brush::Solid(color), self.smooth());
    }

    /// A face with an outline of one line.
    pub(super) fn boxed(&self, t: &mut dyn Target, r: Rect, corners: Corners, face: Rgb, edge: Rgb) {
        let s = self.stroke(1);
        self.round(t, r, corners, edge);
        self.round(t, inset(r, s), corners.inner(s), face);
    }

    /// The outline alone.
    pub(super) fn frame(&self, t: &mut dyn Target, r: Rect, corners: Corners, edge: Rgb) {
        stroke_round(t, r, corners, self.stroke(1), edge, self.smooth());
    }

    /// The dotted rectangle of the keyboard focus. The dots start at its corner
    /// and grow with the whole part of the scale.
    pub(super) fn dots(&self, t: &mut dyn Target, r: Rect, color: Rgb) {
        let [x0, y0, x1, y1] = r;
        let s = self.stroke(1);
        if x1 - x0 < 2 * s || y1 - y0 < 2 * s {
            return;
        }
        let dots = self.checker();
        for side in [[x0, y0, x1, y0 + s], [x0, y1 - s, x1, y1], [x0, y0 + s, x0 + s, y1 - s], [x1 - s, y0 + s, x1, y1 - s]] {
            t.pattern(side, &dots, (x0, y0), color, None);
        }
    }

    /// A checker of 1, 2 or 4 pixels: what fits the eight of a pattern.
    fn checker(&self) -> Pattern8 {
        match self.tune.scale.whole() {
            1 => [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55],
            2 | 3 => [0xCC, 0xCC, 0x33, 0x33, 0xCC, 0xCC, 0x33, 0x33],
            _ => [0xF0, 0xF0, 0xF0, 0xF0, 0x0F, 0x0F, 0x0F, 0x0F],
        }
    }

    /// A triangle about four pixels deep in the middle of `room`; where the
    /// middle needs an odd number, five.
    pub(super) fn pointer(&self, t: &mut dyn Target, room: Rect, point: Point, color: Rgb) {
        let (w, h) = (room[2] - room[0], room[3] - room[1]);
        let (along, across) = if matches!(point, Point::Up | Point::Down) { (h, w) } else { (w, h) };
        triangle(t, room, fit(along, (self.tune.scale.px16(4) + 8).min(across * 8)), point, color);
    }

    /// The arrow of what drops, unfolds or opens a menu: a chevron in the flat
    /// look, `wide` between the ends of its line and half as deep, and a triangle
    /// in the others.
    pub(super) fn sign(&self, t: &mut dyn Target, room: Rect, wide: i32, point: Point, color: Rgb) {
        if !self.flat() {
            self.pointer(t, room, point, color);
            return;
        }
        let side = (room[2] - room[0]).min(room[3] - room[1]);
        let arm = (self.tune.scale.px16(wide) / 2).min(side * 6);
        let line = (self.tune.scale.px16(5) / 4).max(16);
        let (cx, cy) = ((room[0] + room[2]) * 8, (room[1] + room[3]) * 8);
        let (tip, ends) = match point {
            Point::Up => ((0, -arm / 2), [(-arm, arm / 2), (arm, arm / 2)]),
            Point::Down => ((0, arm / 2), [(-arm, -arm / 2), (arm, -arm / 2)]),
            Point::Left => ((-arm / 2, 0), [(arm / 2, -arm), (arm / 2, arm)]),
            Point::Right => ((arm / 2, 0), [(-arm / 2, -arm), (-arm / 2, arm)]),
        };
        for end in ends {
            line16(t, (cx + end.0, cy + end.1), (cx + tip.0, cy + tip.1), line, color, self.smooth());
        }
    }

    /// The tick, `want16` wide, its lowest point at a third. A pixel drawing,
    /// except in the smooth look. It is the same in a window from right to left.
    fn tick(&self, t: &mut dyn Target, r: Rect, want16: i32, thick: i32, ink: Rgb) {
        if t.mirrored() {
            return upright(t, r, |t| self.tick(t, r, want16, thick, ink));
        }
        if self.smooth() == Smoothing::Smooth {
            let w = self.tune.scale.px16(3) / 2;
            let long = want16 - w;
            let (dip, x, y) = (long * 3 / 8, (r[0] + r[2]) * 8 - long / 2, (r[1] + r[3]) * 8 + long * 5 / 16);
            line16(t, (x, y - dip), (x + dip, y), w, ink, Smoothing::Smooth);
            line16(t, (x + dip, y), (x + long, y - (long - dip)), w, ink, Smoothing::Smooth);
            return;
        }
        let (w, th) = (fit(r[2] - r[0], want16), self.tune.scale.stroke(thick));
        // the height, `w - 1 - dip + th`, takes the parity of the room
        let dip = (w + 1) / 3;
        let dip = dip - ((w - 1 - dip + th - (r[3] - r[1])) & 1);
        let (x, y) = (mid(r[0], r[2], w), mid(r[1], r[3], w - 1 - dip + th));
        for i in 0..w {
            // down to the lowest point, then up to the end
            let top = y + w - 1 - dip - (i - dip).abs();
            t.fill([x + i, top, x + i + 1, top + th], ink);
        }
    }

    /// A line across the middle of `r`: etched in 9x, where there is room.
    pub(super) fn separator(&self, t: &mut dyn Target, r: Rect, upright: bool, colors: &[ColorRef]) {
        let s = self.stroke(1);
        let [x0, y0, x1, y1] = r;
        let (from, to) = if upright { (x0, x1) } else { (y0, y1) };
        let etched = self.era == ClassicEra::W9x && to - from >= 2 * s;
        let at = mid(from, to, if etched { 2 * s } else { s }).max(from);
        let line = |a: i32| if upright { [a, y0, a + s, y1] } else { [x0, a, x1, a + s] };
        t.fill(line(at), self.line(colors));
        if etched {
            t.fill(line(at + s), self.c(colors, LIGHT));
        }
    }

    /// The shadow of a floating surface: two pixels of black, down and right, in
    /// 3.11; soft in 10/11.
    pub(super) fn cast(&self, t: &mut dyn Target, r: Rect, radius: i32, colors: &[ColorRef]) {
        if self.era == ClassicEra::W9x || self.effect(Effect::Shadow) == 0 {
            return;
        }
        if !self.flat() {
            let (d, black) = (self.px(2), self.c(colors, WINDOW_FRAME));
            t.fill([r[0] + d, r[3], r[2] + d, r[3] + d], black);
            t.fill([r[2], r[1] + d, r[2] + d, r[3]], black);
            return;
        }
        let blur = self.px(SHADOW_BLUR);
        let dy = self.px(SHADOW_REACH) - blur;
        // the surface covers the middle, so only the four bands around it are
        // computed; the corners still show what is under them
        let (hole, clip) = (inset(r, radius.min((r[2] - r[0]).min(r[3] - r[1]) / 2)), t.clip());
        let [x0, y0, x1, y1] = inset(r, -(blur + dy));
        for band in [[x0, y0, x1, hole[1]], [x0, hole[3], x1, y1], [x0, hole[1], hole[0], hole[3]], [hole[2], hole[1], x1, hole[3]]] {
            let band = intersect(band, clip);
            if !is_empty(band) {
                t.set_clip(band);
                shadow(t, r, radius, blur, dy, 70);
            }
        }
        t.set_clip(clip);
    }

    /// The 9x two-layer bevel of `ubox-ui-era`.
    pub(super) fn bevel9x(&self, t: &mut dyn Target, r: Rect, sunken: bool, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let (a, b, cc, d) = if sunken {
            (c(SHADOW), c(LIGHT), c(DARK_SHADOW), c(FACE))
        } else {
            (c(LIGHT), c(DARK_SHADOW), c(FACE), c(SHADOW))
        };
        let s = self.stroke(1);
        layer(t, r, s, a, b);
        layer(t, inset(r, s), s, cc, d);
    }

    /// The thin relief of tool buttons and status bars.
    pub(super) fn thin(&self, t: &mut dyn Target, r: Rect, sunken: bool, colors: &[ColorRef]) {
        let (light, shadow) = (self.c(colors, LIGHT), self.c(colors, SHADOW));
        let (a, b) = if sunken { (shadow, light) } else { (light, shadow) };
        layer(t, r, self.stroke(1), a, b);
    }

    /// Between the face and another colour: the lighter face of a latched button.
    pub(super) fn tone(&self, colors: &[ColorRef], with: usize, t: u8) -> Rgb {
        mix(self.c(colors, FACE), self.c(colors, with), t)
    }

    /// The push button of `ubox-ui-era`. 3.11 leaves the four corners to what
    /// is behind; `corners` are those of the flat look.
    pub(super) fn push(&self, t: &mut dyn Target, r: Rect, corners: Corners, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let disabled = state.has(State::DISABLED);
        let pushed = !disabled && state.has(State::PUSHED);
        let focused = !disabled && state.has(State::FOCUSED);
        let default = !disabled && state.has(State::DEFAULT);
        let s = self.stroke(1);
        match self.era {
            ClassicEra::W311 => {
                let frame = c(WINDOW_FRAME);
                let border = self.stroke(if default { 2 } else { 1 });
                t.fill([x0 + s, y0, x1 - s, y0 + border], frame);
                t.fill([x0 + s, y1 - border, x1 - s, y1], frame);
                t.fill([x0, y0 + s, x0 + border, y1 - s], frame);
                t.fill([x1 - border, y0 + s, x1, y1 - s], frame);
                let inner = inset(r, border);
                let [a, b, cc, d] = inner;
                let (shadow, light) = (c(SHADOW), c(LIGHT));
                t.fill(inner, c(FACE));
                if pushed {
                    dent(t, inner, s, shadow);
                } else {
                    t.fill([a, b, cc - s, b + s], light);
                    t.fill([a, b, a + s, d - s], light);
                    t.fill([a, d - 2 * s, cc, d], shadow);
                    t.fill([cc - 2 * s, b, cc, d], shadow);
                    t.fill([a + s, b + s, cc - 2 * s, b + 2 * s], light);
                    t.fill([a + s, b + s, a + 2 * s, d - 2 * s], light);
                }
            }
            ClassicEra::W9x => {
                t.fill(r, c(FACE));
                let mut inner = r;
                if default || focused {
                    outline(t, r, s, c(DARK_SHADOW));
                    inner = inset(r, s);
                }
                if pushed {
                    outline(t, inner, s, c(SHADOW));
                } else {
                    self.bevel9x(t, inner, false, colors);
                }
            }
            ClassicEra::W10 => self.push10(t, r, corners, state, colors),
        }
    }

    pub(super) fn check_box(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let s = self.stroke(1);
        let (checked, mixed) = (state.has(State::CHECKED), state.has(State::MIXED));
        let disabled = state.has(State::DISABLED);
        let inner = if disabled || mixed || state.has(State::PUSHED) { c(FACE) } else { c(WINDOW) };
        let ink = if disabled || mixed { c(GRAY_TEXT) } else { c(WINDOW_TEXT) };
        match self.era {
            ClassicEra::W311 => {
                t.fill(r, c(WINDOW_FRAME));
                t.fill(inset(r, s), inner);
                if checked || mixed {
                    let want = share16(r, 692);
                    cross(t, centred(r, fit(r[2] - r[0], want), fit(r[3] - r[1], want)), s, ink);
                }
            }
            ClassicEra::W9x => {
                t.fill(r, inner);
                self.bevel9x(t, r, true, colors);
                if checked || mixed {
                    self.tick(t, r, share16(r, 692), 2, ink);
                }
            }
            ClassicEra::W10 => {
                let (fill, edge) = self.mark10(state, colors);
                self.boxed(t, r, self.corners(Corner::Check), fill, edge);
                let ink = if disabled { c(WINDOW) } else { self.on_accent(colors) };
                if mixed {
                    let (w, h) = (fit(r[2] - r[0], share16(r, 538)), fit(r[3] - r[1], s * 16));
                    t.fill(centred(r, w, h), ink);
                } else if checked {
                    self.tick(t, r, share16(r, if self.smooth() == Smoothing::Smooth { 650 } else { 692 }), 1, ink);
                }
            }
        }
    }

    /// The radio button, as wide as `r`. At 12 pixels it is that of
    /// `ubox-ui-era`; at 13 it shares the centre of a check box.
    pub(super) fn radio(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let checked = state.has(State::CHECKED);
        let disabled = state.has(State::DISABLED);
        let s = self.stroke(1);
        let d = (r[2] - r[0]).min(r[3] - r[1]);
        let (fill10, edge10) = self.mark10(state.without(State::MIXED), colors);
        let inner = if self.flat() {
            fill10
        } else if disabled || state.has(State::PUSHED) {
            c(FACE)
        } else {
            c(WINDOW)
        };
        // the ring, on the side of the light and on the other
        let (lit, dark) = match self.era {
            ClassicEra::W311 => (c(WINDOW_FRAME), c(WINDOW_FRAME)),
            ClassicEra::W9x => (c(SHADOW), c(LIGHT)),
            ClassicEra::W10 => (edge10, edge10),
        };
        let ink = if self.flat() {
            // the dot is a hole in a full circle
            if disabled { c(WINDOW) } else { self.on_accent(colors) }
        } else if disabled {
            c(GRAY_TEXT)
        } else {
            c(WINDOW_TEXT)
        };
        if self.smooth() == Smoothing::Smooth {
            let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
            disc16(t, cx, cy, (d - s) * 8, inner, Smoothing::Smooth);
            ring16(t, cx, cy, (d - s) * 8, s * 16, lit, Smoothing::Smooth);
            if checked {
                // 5 of 13
                disc16(t, cx, cy, d * 40 / 13, ink, Smoothing::Smooth);
            }
            return;
        }
        let [x0, y0, ..] = centred(r, d, d);
        for i in 0..d {
            let (a, y) = (cut(i, d), y0 + i);
            // where the light ends in this row
            let turn = (d - 1 - i).clamp(a, d - a);
            t.fill([x0 + a, y, x0 + turn, y + 1], lit);
            t.fill([x0 + turn, y, x0 + d - a, y + 1], dark);
        }
        disc(t, x0 + s, y0 + s, d - 2 * s, inner);
        if checked {
            let dot = fit(d, d * 16 / 3);
            disc(t, mid(x0, x0 + d, dot), mid(y0, y0 + d, dot), dot, ink);
        }
    }

    pub(super) fn group(&self, t: &mut dyn Target, r: Rect, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let s = self.stroke(1);
        match self.era {
            ClassicEra::W311 => outline(t, r, s, self.line(colors)),
            ClassicEra::W9x => {
                outline(t, [x0 + s, y0 + s, x1, y1], s, c(LIGHT));
                outline(t, [x0, y0, x1 - s, y1 - s], s, self.line(colors));
            }
            ClassicEra::W10 => outline(t, r, s, self.tint(colors, win32::GROUP)),
        }
    }

    pub(super) fn field_frame(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        match self.era {
            ClassicEra::W311 => outline(t, r, self.stroke(1), c(WINDOW_FRAME)),
            ClassicEra::W9x => self.bevel9x(t, r, true, colors),
            ClassicEra::W10 => self.text_frame10(t, r, state, colors),
        }
    }

    /// The face of a button inside a field, of a list or of a number: raised,
    /// except in 10/11.
    pub(super) fn field_button(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let (s, face) = (self.stroke(1), c(FACE));
        let disabled = state.has(State::DISABLED);
        let pressed = !disabled && state.has(State::PUSHED);
        match self.era {
            ClassicEra::W311 => {
                t.fill(r, c(WINDOW_FRAME));
                let inner = inset(r, s);
                t.fill(inner, face);
                if !pressed {
                    layer(t, inner, s, c(LIGHT), c(SHADOW));
                }
            }
            ClassicEra::W9x => {
                t.fill(r, face);
                if pressed {
                    outline(t, r, s, c(SHADOW));
                } else {
                    self.bevel9x(t, r, false, colors);
                }
            }
            ClassicEra::W10 => self.drop10(t, r, state, colors),
        }
    }

    fn drop_button(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        self.field_button(t, r, state, colors);
        // the room of the arrow: the outline of 3.11 is not part of it
        let room = if self.era == ClassicEra::W311 { inset(r, self.stroke(1)) } else { r };
        self.sign(t, room, 8, Point::Down, self.c(colors, if state.has(State::DISABLED) { GRAY_TEXT } else { BUTTON_TEXT }));
    }

    /// The arrow of a spin button: that of the drop button, in half the height.
    pub(super) fn spin_arrow(&self, t: &mut dyn Target, room: Rect, up: bool, state: State, colors: &[ColorRef]) {
        let ink = self.c(colors, if state.has(State::DISABLED) { GRAY_TEXT } else { BUTTON_TEXT });
        // the sign of 10/11 is 4 rows deep
        let deep = fit(room[3] - room[1], self.tune.scale.px16(if self.flat() { 4 } else { 3 }));
        triangle(t, room, deep, if up { Point::Up } else { Point::Down }, ink);
    }

    /// An arrow, the thumb or the track of a scroll bar. 3.11 is w311/29 T-20:
    /// one black line is shared by neighbours, drawn by the thumb and the
    /// track, so an arrow has a line only on its outer end.
    fn scroll(&self, t: &mut dyn Target, part: ScrollPart, vertical: bool, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let disabled = state.has(State::DISABLED);
        let pushed = !disabled && state.has(State::PUSHED);
        let s = self.stroke(1);
        let start = part == ScrollPart::ArrowStart;
        let point = match (vertical, start) {
            (true, true) => Point::Up,
            (true, false) => Point::Down,
            (false, true) => Point::Left,
            (false, false) => Point::Right,
        };
        // T-19 and T-20: the 3.11 thumb does not change while held
        let arrow = matches!(part, ScrollPart::ArrowStart | ScrollPart::ArrowEnd);
        match (self.era, part) {
            (ClassicEra::W311, ScrollPart::Track) => {
                // T-16: the pressed stretch is inverted; T-21: white when disabled
                let fill = if disabled { c(LIGHT) } else { c(SCROLLBAR) };
                t.fill(r, if pushed { !fill & 0x00FF_FFFF } else { fill });
                outline(t, r, s, c(WINDOW_FRAME));
            }
            (ClassicEra::W311, _) => {
                let mut inner = inset(r, s);
                if arrow {
                    // the missing line is the one the track draws
                    match point {
                        Point::Up => inner[3] = r[3],
                        Point::Down => inner[1] = r[1],
                        Point::Left => inner[2] = r[2],
                        Point::Right => inner[0] = r[0],
                    }
                }
                t.fill(r, c(WINDOW_FRAME));
                t.fill(inner, c(FACE));
                if arrow && pushed {
                    dent(t, inner, s, c(SHADOW));
                } else {
                    layer(t, inner, s, c(LIGHT), c(SHADOW));
                    layer(t, inset(inner, s), s, c(FACE), c(SHADOW));
                }
                if arrow {
                    let d = if pushed { s } else { 0 };
                    let glyph = [inner[0] + d, inner[1] + d, inner[2] + d, inner[3] + d];
                    if disabled {
                        self.arrow311(t, [glyph[0] + s, glyph[1] + s, glyph[2] + s, glyph[3] + s], point, c(LIGHT));
                        self.arrow311(t, glyph, point, c(SHADOW));
                    } else {
                        self.arrow311(t, glyph, point, c(WINDOW_FRAME));
                    }
                }
            }
            (ClassicEra::W9x, ScrollPart::Track) => {
                if pushed {
                    t.fill(r, c(DARK_SHADOW));
                } else {
                    t.pattern(r, &self.checker(), (0, 0), c(LIGHT), Some(c(SCROLLBAR)));
                }
            }
            (ClassicEra::W10, ScrollPart::Track) => self.scroll_ground10(t, r, vertical, pushed, colors),
            (ClassicEra::W10, _) if arrow => {
                self.scroll_ground10(t, r, vertical, pushed, colors);
                if disabled || Classic::scroll_live(state) {
                    self.pointer(t, self.scroll_room(r, vertical), point, self.scroll_ink10(state, colors));
                }
            }
            (ClassicEra::W10, _) => self.scroll_thumb10(t, r, vertical, state, colors),
            (ClassicEra::W9x, _) => {
                t.fill(r, c(FACE));
                if arrow && pushed {
                    outline(t, r, s, c(SHADOW));
                } else {
                    self.bevel9x(t, r, false, colors);
                }
                if arrow {
                    let at = |d: i32| [r[0] + d, r[1] + d, r[2] + d, r[3] + d];
                    if disabled {
                        self.pointer(t, at(s), point, c(LIGHT));
                        self.pointer(t, r, point, c(GRAY_TEXT));
                    } else {
                        self.pointer(t, at(if pushed { s } else { 0 }), point, c(BUTTON_TEXT));
                    }
                }
            }
        }
    }

    /// The scroll arrow with a stem of w311/29 T-20: 7 deep, 4 of them the
    /// point, and a stem of 3.
    fn arrow311(&self, t: &mut dyn Target, room: Rect, point: Point, color: Rgb) {
        let (w, h) = (room[2] - room[0], room[3] - room[1]);
        let (along, across) = if matches!(point, Point::Up | Point::Down) { (h, w) } else { (w, h) };
        let scale = self.tune.scale;
        let n = fit(along, scale.px16(7));
        arrow(t, room, (n, (n * 4 + 3) / 7, fit(across, scale.px16(3))), point, color);
    }

    /// Frame and background of a popup menu, and the other floating surfaces.
    pub(super) fn surface(&self, t: &mut dyn Target, r: Rect, corner: Corner, fill: Rgb, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let corners = self.corners(corner);
        self.cast(t, r, corners.tl, colors);
        match self.era {
            ClassicEra::W311 => self.boxed(t, r, corners, fill, c(WINDOW_FRAME)),
            ClassicEra::W9x => {
                t.fill(r, fill);
                self.bevel9x(t, r, false, colors);
            }
            ClassicEra::W10 => self.boxed(t, r, corners, fill, self.tint(colors, win32::GROUP)),
        }
    }

    pub(super) fn part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, _, x1, y1] = r;
        let s = self.stroke(1);
        match part {
            Part::DialogFace => t.fill(r, self.ground(colors)),
            Part::PushButton => self.push(t, self.button_box(r), self.corners(Corner::Button), state, colors),
            Part::CheckBox => self.check_box(t, r, state, colors),
            Part::RadioButton => self.radio(t, r, state, colors),
            Part::GroupBox => self.group(t, r, colors),
            Part::FieldFrame => self.field_frame(t, r, state, colors),
            Part::DropButton => self.drop_button(t, r, state, colors),
            Part::Scroll { part, vertical } => self.scroll(t, part, vertical, r, state, colors),
            Part::SizeGrip => {
                // diagonal ridges from the bottom-right corner
                for d in [3, 7, 11].map(|d| self.px(d)) {
                    for i in 0..d {
                        let (x, y) = (x1 - d + i, y1 - 1 - i);
                        t.fill([x, y, (x + s).min(x1), y + 1], c(SHADOW));
                        if !self.flat() {
                            t.fill([x - s, y, x, y + 1], c(LIGHT));
                        }
                    }
                }
            }
            Part::FocusRect => self.dots(t, r, c(WINDOW_TEXT)),
            Part::Edge(edge) => self.edge(t, edge, r, colors),
            Part::MenuBar => {
                let w311 = self.era == ClassicEra::W311;
                t.fill(r, if w311 { c(MENU) } else { self.ground(colors) });
                if w311 {
                    t.fill([x0, y1 - s, x1, y1], self.line(colors));
                }
            }
            Part::MenuItem => {
                if lit(state) {
                    if self.flat() && !state.has(State::EMPHASIZED) {
                        let fill = self.tuned(ColorRole::Selection).unwrap_or(self.tint(colors, win32::MENU_LIT));
                        self.round(t, r, self.corners(Corner::MenuItem), fill);
                    } else {
                        t.fill(r, c(HIGHLIGHT));
                    }
                }
            }
            Part::MenuPopup => self.surface(t, r, Corner::Menu, if self.flat() { self.tint(colors, win32::MENU_BACK) } else { c(MENU) }, colors),
            Part::MenuSeparator => self.separator(t, r, false, colors),
            Part::MenuCheck => self.tick(t, r, self.tune.scale.px16(7) + 8, 3, rgb_of(self, state, colors)),
            Part::MenuArrow => self.sign(t, r, 8, Point::Right, rgb_of(self, state, colors)),
            // WindowBorder, Caption, CaptionButton and Common are dispatched
            // before this
            _ => {}
        }
    }

    /// The generic bevel: `uui_theme::draw_edge`, with layers of any thickness.
    fn edge(&self, t: &mut dyn Target, edge: Edge, mut r: Rect, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let (s, shadow) = (self.stroke(1), c(SHADOW));
        let (outer, inner) = match self.era {
            ClassicEra::W9x => ([(c(LIGHT_3D), c(DARK_SHADOW)), (shadow, c(LIGHT))], [(c(LIGHT), shadow), (c(DARK_SHADOW), c(LIGHT_3D))]),
            ClassicEra::W311 => ([(c(LIGHT), shadow), (shadow, c(LIGHT))], [(c(LIGHT), shadow), (shadow, c(LIGHT))]),
            ClassicEra::W10 => ([(shadow, shadow); 2], [(shadow, shadow); 2]),
        };
        for (bevel, [raised, sunken]) in [(edge.outer, outer), (edge.inner, inner)] {
            let (a, b) = match bevel {
                Bevel::None => continue,
                Bevel::Raised => raised,
                Bevel::Sunken => sunken,
            };
            let [x0, y0, x1, y1] = r;
            for (side, line, color) in [
                (Sides::TOP, [x0, y0, x1, y0 + s], a),
                (Sides::LEFT, [x0, y0, x0 + s, y1], a),
                (Sides::BOTTOM, [x0, y1 - s, x1, y1], b),
                (Sides::RIGHT, [x1 - s, y0, x1, y1], b),
            ] {
                if edge.sides.0 & side.0 != 0 {
                    t.fill(line, color);
                }
            }
            let d = |side: Sides| if edge.sides.0 & side.0 != 0 { s } else { 0 };
            r = [x0 + d(Sides::LEFT), y0 + d(Sides::TOP), x1 - d(Sides::RIGHT), y1 - d(Sides::BOTTOM)];
        }
        if edge.fill {
            t.fill(r, c(FACE));
        }
    }
}

/// The label colour of a menu item in this state.
fn rgb_of(theme: &Classic, state: State, colors: &[ColorRef]) -> Rgb {
    uui_theme::rgb(uui_theme::Theme::label(theme, Part::MenuItem, state, colors).color)
}
