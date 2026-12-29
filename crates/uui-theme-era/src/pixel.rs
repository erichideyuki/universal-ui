// SPDX-License-Identifier: MPL-2.0

//! Drawing helpers and glyphs the XP-like and the 7-like share.
//!
//! The glyphs are ours and are made of whole pixels, from a few parameters and
//! not from tables: at any scale they have the parity of the box they are in
//! ([`fit`]), so the same space is left on opposite sides.

use uui_scene::shape::{Brush, Corners, Smoothing, disc16, fill_round, inset, intersect, is_empty, line16, mix, shadow, stroke_round};
use uui_scene::{Rect, Rgb, Scale, Target, fit, mid, upright};
use uui_theme::{CaptionButton, CardKind, ColorRef, ColorRole, Common, Corner, DockSide, Effect, Part, Sides, Size, State, Style, Token, Tuning, Value, rgb};

/// The side of a dock that is towards the document.
pub(crate) fn inner_side(side: DockSide) -> Sides {
    match side {
        DockSide::Top => Sides::BOTTOM,
        DockSide::Bottom => Sides::TOP,
        DockSide::Start => Sides::RIGHT,
        DockSide::End => Sides::LEFT,
    }
}

/// Whether a tool is to show that it is on: chosen, or checked.
pub(crate) fn on(s: State) -> bool {
    s.has(State::CHECKED) || s.has(State::SELECTED)
}

/// The colour the app gave to the accent, when it changed it.
pub(crate) fn accent(tune: &Tuning) -> Option<Rgb> {
    match tune.get(Token::Color(ColorRole::Accent)) {
        Some(Value::Color(c)) => Some(c),
        _ => None,
    }
}

/// A step of the scale around an accent: lighter (up to 255, white) or, when
/// negative, darker.
pub(crate) fn shade(accent: Rgb, by: i32) -> Rgb {
    if by >= 0 { mix(accent, 0x00FF_FFFF, by as u8) } else { mix(accent, 0, -by as u8) }
}

/// The colours of the system table a token also changes.
const TOKENS: [(usize, ColorRole); 9] = [
    (4, ColorRole::View),
    (5, ColorRole::View),
    (7, ColorRole::Text),
    (8, ColorRole::Text),
    (13, ColorRole::Selection),
    (14, ColorRole::OnSelection),
    (15, ColorRole::Window),
    (17, ColorRole::TextDisabled),
    (18, ColorRole::Text),
];

/// Entry `i` of the table of the consumer, or of `own` past its end. A token
/// the app changed wins.
pub(crate) fn system(tune: &Tuning, colors: &[ColorRef], own: &[ColorRef], i: usize) -> Rgb {
    let c = rgb(colors.get(i).copied().unwrap_or(own[i]));
    TOKENS.iter().find(|t| t.0 == i).map_or(c, |t| tune.color_or(t.1, c))
}

/// How far the shadow of a raised card spreads, how far down it goes, and its opacity: the one of the Windows themes from XP to 10/11.
const CARD_BLUR: i32 = 6;
const CARD_DOWN: i32 = 2;
const CARD_ALPHA: u8 = 24;
/// How far, in logical pixels, that shadow is painted outside the card.
pub(crate) const CARD_REACH: i32 = CARD_BLUR + CARD_DOWN;

/// The shadow of a raised card.
pub(crate) fn card_shadow(t: &mut dyn Target, r: Rect, radius: i32, scale: Scale) {
    let down = scale.px(CARD_DOWN);
    around(t, r, radius, scale.px(CARD_REACH) - down, down, CARD_ALPHA);
}

/// A soft shadow under a surface that covers its middle: only the four bands around it are computed. The corners still show what is under
/// them.
pub(crate) fn around(t: &mut dyn Target, r: Rect, radius: i32, blur: i32, dy: i32, alpha: u8) {
    let (hole, clip) = (inset(r, radius.min((r[2] - r[0]).min(r[3] - r[1]) / 2)), t.clip());
    let [x0, y0, x1, y1] = inset(r, -(blur + dy));
    for band in [[x0, y0, x1, hole[1]], [x0, hole[3], x1, y1], [x0, hole[1], hole[0], hole[3]], [hole[2], hole[1], x1, hole[3]]] {
        let band = intersect(band, clip);
        if !is_empty(band) {
            t.set_clip(band);
            shadow(t, r, radius, blur, dy, alpha);
        }
    }
    t.set_clip(clip);
}

/// Where a pointed glyph points.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way {
    Up,
    Down,
    Left,
    Right,
}

/// The arrow of the scroll buttons.
pub(crate) const fn way(vertical: bool, start: bool) -> Way {
    match (vertical, start) {
        (true, true) => Way::Up,
        (true, false) => Way::Down,
        (false, true) => Way::Left,
        (false, false) => Way::Right,
    }
}

/// What a painter needs: the target, the theme with its scale and tokens, its
/// palette and the state asked. The shapes here are the ones the XP-like and
/// the 7-like have in common.
pub(crate) struct Pen<'a, T, P> {
    pub t: &'a mut dyn Target,
    pub theme: &'a T,
    /// The palette, with the accent of the app.
    pub p: P,
    pub s: State,
    pub colors: &'a [ColorRef],
    pub smooth: Smoothing,
    pub scale: Scale,
    /// A line of one logical pixel.
    pub one: i32,
}

impl<'a, T: Style, P> Pen<'a, T, P> {
    pub fn new(t: &'a mut dyn Target, theme: &'a T, p: P, s: State, colors: &'a [ColorRef]) -> Self {
        let scale = theme.tuning().scale;
        let smooth = if theme.effect(Effect::Smooth) > 0 { Smoothing::Smooth } else { Smoothing::Hard };
        Pen { t, theme, p, s, colors, smooth, scale, one: scale.stroke(1) }
    }

    pub fn has(&self, s: State) -> bool {
        self.s.has(s)
    }

    pub fn px(&self, v: i32) -> i32 {
        self.scale.px(v)
    }

    /// A measure of the theme.
    pub fn size(&self, s: Size) -> i32 {
        self.scale.px(self.theme.size(s))
    }

    /// Paints with the clip narrowed to `r`.
    pub fn within(&mut self, r: Rect, f: impl FnOnce(&mut Self)) {
        let old = self.t.clip();
        let new = intersect(old, r);
        if !is_empty(new) {
            self.t.set_clip(new);
            f(self);
            self.t.set_clip(old);
        }
    }

    /// The radius of a corner.
    pub fn corner(&self, c: Corner) -> i32 {
        self.scale.px(self.theme.corner(c))
    }

    /// Colour of a role the app may have changed; `own` is the palette's.
    pub fn role(&self, role: ColorRole, own: Rgb) -> Rgb {
        self.theme.tuning().color_or(role, own)
    }

    pub fn system(&self, i: usize) -> Rgb {
        system(self.theme.tuning(), self.colors, self.theme.default_colors(), i)
    }

    pub fn fill(&mut self, r: Rect, color: Rgb) {
        if !is_empty(r) {
            self.t.fill(r, color);
        }
    }

    /// Lines of one logical pixel along the sides of `r`, inside it.
    pub fn sides(&mut self, r: Rect, sides: Sides, color: Rgb) {
        let [x0, y0, x1, y1] = r;
        let n = self.one;
        for (side, line) in [(Sides::LEFT, [x0, y0, x0 + n, y1]), (Sides::RIGHT, [x1 - n, y0, x1, y1]), (Sides::TOP, [x0, y0, x1, y0 + n]), (Sides::BOTTOM, [x0, y1 - n, x1, y1])] {
            if sides.0 & side.0 != 0 {
                self.fill(line, color);
            }
        }
    }

    pub fn round(&mut self, r: Rect, c: Corners, brush: Brush) {
        fill_round(self.t, r, c, brush, self.smooth);
    }

    pub fn stroke(&mut self, r: Rect, c: Corners, width: i32, color: Rgb) {
        stroke_round(self.t, r, c, width, color, self.smooth);
    }

    /// A shape with a border of one logical pixel and `face` inside.
    ///
    /// The border shape goes below the face and not as a ring around it, or
    /// what is behind would show through where the two smooth corners meet.
    /// Only the rows with corners need it whole: between them it is two lines.
    pub fn framed(&mut self, r: Rect, c: Corners, face: Brush, border: Rgb) {
        let band = c.tl.max(c.tr).max(c.br).max(c.bl).max(self.one);
        if band < (r[3] - r[1]) / 2 {
            for ends in [[r[0], r[1], r[2], r[1] + band], [r[0], r[3] - band, r[2], r[3]]] {
                self.within(ends, |p| p.round(r, c, Brush::Solid(border)));
            }
            self.sides([r[0], r[1] + band, r[2], r[3] - band], Sides(Sides::LEFT.0 | Sides::RIGHT.0), border);
        } else {
            self.round(r, c, Brush::Solid(border));
        }
        self.round(inset(r, self.one), c.inner(self.one), face);
    }

    /// Whether a raised card has its shadow: where the edges are smooth, unless the app turned the shadows on or off.
    pub fn lifts_cards(&self) -> bool {
        match self.theme.tuning().get(Token::Effect(Effect::Shadow)) {
            Some(Value::Number(n)) => n > 0,
            _ => self.theme.effect(Effect::Smooth) > 0,
        }
    }

    /// The shadow of a raised card and, for an app that turns it on, of what floats: the period themes have none of their own there.
    pub fn float_shadow(&mut self, part: Part, r: Rect) {
        if part == Part::Common(Common::Card(CardKind::Elevated)) {
            if self.lifts_cards() {
                let radius = self.corner(Corner::Card);
                card_shadow(self.t, r, radius, self.scale);
            }
            return;
        }
        let corner = match part {
            Part::MenuPopup | Part::Common(Common::PopupList) => Corner::Menu,
            Part::Common(Common::Tooltip) => Corner::Tooltip,
            Part::Common(Common::Snackbar) => Corner::Snackbar,
            Part::Common(Common::Dialog { .. }) => Corner::Dialog,
            _ => return,
        };
        if self.theme.effect(Effect::Shadow) > 0 {
            let (radius, blur, dy) = (self.corner(corner), self.px(3), self.one);
            shadow(self.t, r, radius, blur, dy, 70);
        }
    }

    /// A disc of `size` logical pixels around the exact middle of `r`.
    pub fn dot(&mut self, r: Rect, size: i32, color: Rgb) {
        disc16(self.t, (r[0] + r[2]) * 8, (r[1] + r[3]) * 8, self.scale.px16(size) / 2, color, self.smooth);
    }

    /// A rectangle of about this size, in logical pixels, in the exact middle
    /// of `r`.
    pub fn bar(&mut self, r: Rect, w: i32, h: i32, color: Rgb) {
        let b = self.middle(r, w, h);
        self.fill(b, color);
    }

    fn middle(&self, r: Rect, w: i32, h: i32) -> Rect {
        let (w, h) = (fit(r[2] - r[0], self.scale.px16(w)), fit(r[3] - r[1], self.scale.px16(h)));
        let (x, y) = (mid(r[0], r[2], w), mid(r[1], r[3], h));
        [x, y, x + w, y + h]
    }

    /// A line across the middle of `r`, along its longer side.
    pub fn middle_line(&mut self, r: Rect, color: Rgb) {
        let n = self.one;
        if r[3] - r[1] > r[2] - r[0] {
            let x = mid(r[0], r[2], n);
            self.fill([x, r[1], x + n, r[3]], color);
        } else {
            let y = mid(r[1], r[3], n);
            self.fill([r[0], y, r[2], y + n], color);
        }
    }

    /// The dots of the handle of a movable toolbar, two rows of four about 7 by 16 in the middle of `r`, along its longer
    /// side.
    pub fn grip_dots(&mut self, r: Rect, color: Rgb) {
        let upright = r[3] - r[1] >= r[2] - r[0];
        let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let radius = self.scale.px16(1) + self.scale.px16(1) / 8;
        for across in [-self.scale.px16(7) / 4, self.scale.px16(7) / 4] {
            for along in [-6i32, -2, 2, 6] {
                let along = self.scale.px16(along.abs()) * along.signum();
                let (x, y) = if upright { (cx + across, cy + along) } else { (cx + along, cy + across) };
                // nothing of it outside a handle that is too small
                self.within(r, |c| disc16(c.t, x, y, radius, color, c.smooth));
            }
        }
    }

    /// A line as long as `r` is, in the middle of it along its longer side.
    pub fn tool_line(&mut self, r: Rect, color: Rgb) {
        let (n, w, h) = (self.one, r[2] - r[0], r[3] - r[1]);
        if h >= w {
            let x = mid(r[0], r[2], n);
            self.fill([x, r[1], x + n, r[3]], color);
        } else {
            let y = mid(r[1], r[3], n);
            self.fill([r[0], y, r[2], y + n], color);
        }
    }

    /// The cross of the button that hides a loose toolbar.
    pub fn small_cross(&mut self, r: Rect, color: Rgb) {
        let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let (half, width) = (self.scale.px16(3), self.scale.px16(5) / 4);
        for side in [-half, half] {
            self.within(r, |c| line16(c.t, (cx - half, cy - side), (cx + half, cy + side), width, color, c.smooth));
        }
    }

    /// A pointed glyph about `size` logical pixels long, from its flat side to
    /// its tip: a full triangle, or two lines of `line` pixels.
    pub fn arrow(&mut self, r: Rect, way: Way, size: i32, line: Option<i32>, color: Rgb) {
        let upright = matches!(way, Way::Up | Way::Down);
        let (across, along) = if upright { (r[2] - r[0], r[3] - r[1]) } else { (r[3] - r[1], r[2] - r[0]) };
        let line = line.map(|v| self.scale.stroke(v));
        // one or two pixels at the tip, for the parity of the box
        let tip = 2 - (across & 1);
        let mut long = self.fit_up(along, size);
        // how far from the middle the ends are
        let reach = |long: i32| long - line.unwrap_or(1);
        while long > 2 && tip + 2 * reach(long) > across {
            long -= 2;
        }
        let (start, half) = (mid(0, across, tip), reach(long).max(0));
        let head = mid(0, along, long);
        // rows from the tip
        for i in 0..long {
            let (near, far) = (line.map_or(0, |n| (i - n + 1).max(0)), i.min(half));
            let row = if matches!(way, Way::Up | Way::Left) { head + i } else { head + long - 1 - i };
            let mut span = |from: i32, to: i32| {
                self.fill(if upright { [r[0] + from, r[1] + row, r[0] + to, r[1] + row + 1] } else { [r[0] + row, r[1] + from, r[0] + row + 1, r[1] + to] }, color);
            };
            if near == 0 {
                span(start - far, start + tip + far);
            } else {
                span(start - far, start - near + 1);
                span(start + tip + near - 1, start + tip + far);
            }
        }
    }

    /// A check mark about `size` logical pixels wide: a short arm down to the
    /// right and a long one up, in a window from right to left too.
    pub fn tick(&mut self, r: Rect, size: i32, color: Rgb) {
        let w = self.fit_up(r[2] - r[0], size);
        let arm = (w * 2 + 3) / 7;
        let rise = (w - 1 - arm).max(0);
        // the thickness gives the height the parity of the box
        let thick = fit(r[3] - r[1] - rise, self.scale.px16(3));
        let (x, foot) = (mid(r[0], r[2], w), mid(r[1], r[3], rise + thick) + rise);
        upright(self.t, r, |t| {
            for i in 0..w {
                let top = foot - (i - arm).abs();
                t.fill([x + i, top, x + i + 1, top + thick], color);
            }
        });
    }

    /// [`fit`] for `size` logical pixels, with a tie going up: the small
    /// glyphs are hard to see one pixel smaller.
    fn fit_up(&self, room: i32, size: i32) -> i32 {
        fit(room, self.scale.px16(size) + 1)
    }

    /// The lines in the middle of a scroll thumb, where they fit.
    pub fn grip(&mut self, r: Rect, vertical: bool, color: Rgb) {
        let (long, wide) = if vertical { (r[3] - r[1], r[2] - r[0]) } else { (r[2] - r[0], r[3] - r[1]) };
        let n = self.one;
        // three lines, or four when only so they are in the middle
        let (count, step) = match (long & 1, n & 1) {
            (a, b) if a == b || a == 0 && b == 0 => (3, 2 * n),
            (0, _) => (4, 2 * n + 1),
            _ => (4, 2 * n - 1),
        };
        let span = count * n + (count - 1) * (step - n);
        if span + self.px(6) > long {
            return;
        }
        let w = fit(wide, self.scale.px16(7));
        let (a, b) = (mid(0, wide, w), mid(0, long, span));
        for i in 0..count {
            let at = b + i * step;
            self.fill(if vertical { [r[0] + a, r[1] + at, r[0] + a + w, r[1] + at + n] } else { [r[0] + at, r[1] + a, r[0] + at + n, r[1] + a + w] }, color);
        }
    }

    /// Six dots in a triangle, from the bottom right corner.
    pub fn size_grip(&mut self, r: Rect, color: Rgb) {
        let (dot, step) = (self.px(2), self.px(4));
        for (i, j) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (0, 2)] {
            let (x, y) = (r[2] - self.one - dot - i * step, r[3] - self.one - dot - j * step);
            if x >= r[0] && y >= r[1] {
                self.fill([x, y, x + dot, y + dot], color);
            }
        }
    }

    /// The outline of a window: a line around it and a thicker one on top.
    fn pane(&mut self, r: Rect, color: Rgb) {
        self.sides(r, Sides::ALL, color);
        self.fill([r[0], r[1], r[2], r[1] + self.px(2)], color);
    }

    /// The glyph of a caption button, in the middle of it: `w` by `h` logical
    /// pixels.
    pub fn caption_glyph(&mut self, button: CaptionButton, r: Rect, (w, h): (i32, i32), color: Rgb) {
        let b = self.middle(r, w, h);
        let thick = self.px(2);
        match button {
            CaptionButton::SystemMenu => {}
            CaptionButton::Minimize => self.fill([b[0], b[3] - thick, b[2], b[3]], color),
            CaptionButton::Maximize => self.pane(b, color),
            CaptionButton::Restore => {
                let d = self.px(2);
                let front = [b[0], b[1] + d + self.one, b[2] - d, b[3]];
                let back = [b[0] + d, b[1], b[2], b[3] - d - self.one];
                // the part of the one behind that the front one leaves in sight
                for seen in [[back[0], back[1], back[2], front[1]], [front[2], front[1], back[2], back[3]]] {
                    self.within(seen, |p| p.pane(back, color));
                }
                self.pane(front, color);
            }
            CaptionButton::Close => {
                let (w, h) = (b[2] - b[0], b[3] - b[1]);
                let reach = self.px(3) - 1;
                // both diagonals, in half pixels from the middle
                for y in 0..h {
                    let on = (2 * y + 1 - h).abs() * (w - 1) / (h - 1).max(1);
                    let (near, far) = ((on - reach).max(0), (on + reach).min(w - 1));
                    // columns x with near <= |2x + 1 - w| <= far
                    let first = |d: i32| (w - 1 + d + 1).div_euclid(2);
                    let (from, to) = (first(near), (w - 1 + far).div_euclid(2) + 1);
                    let row = b[1] + y;
                    self.fill([b[0] + from, row, b[0] + to, row + 1], color);
                    self.fill([b[2] - to, row, b[2] - from, row + 1], color);
                }
            }
            CaptionButton::Help => {
                let (w, h) = (b[2] - b[0], b[3] - b[1]);
                let stem = fit(w, self.scale.px16(2));
                let x = mid(b[0], b[2], stem);
                let bend = b[1] + h * 5 / 9;
                let one = self.one;
                let bars = [
                    [b[0] + one, b[1], b[2] - one, b[1] + thick],
                    [b[0], b[1] + one, b[0] + thick, b[1] + one + thick],
                    [b[2] - thick, b[1] + one, b[2], bend - one],
                    [x, bend - thick, b[2] - one, bend],
                    [x, bend - thick, x + stem, b[3] - thick - one],
                    [x, b[3] - thick, x + stem, b[3]],
                ];
                upright(self.t, r, |t| bars.into_iter().filter(|q| !is_empty(*q)).for_each(|q| t.fill(q, color)));
            }
        }
    }
}

/// Paints `rows` in groups that `look` gives the same answer for: each with its
/// first row, the row after the last and the answer.
pub(crate) fn runs<L: PartialEq>(rows: core::ops::Range<i32>, look: impl Fn(i32) -> L, mut paint: impl FnMut(i32, i32, L)) {
    let mut y = rows.start;
    while y < rows.end {
        let l = look(y);
        let mut end = y + 1;
        while end < rows.end && look(end) == l {
            end += 1;
        }
        paint(y, end, l);
        y = end;
    }
}

/// The block of our switch in its box `r`, `d` from the edges and a little wider
/// than high.
pub(crate) fn switch_block(r: Rect, d: i32, position: u16) -> Rect {
    let (room, height) = (r[2] - r[0] - 2 * d, r[3] - r[1] - 2 * d);
    let wide = (height * 5 / 4).min(room);
    let x = r[0] + d + (i64::from(room - wide) * i64::from(position.min(1000)) / 1000) as i32;
    [x, r[1] + d, x + wide, r[3] - d]
}
