// SPDX-License-Identifier: MPL-2.0

//! Pixels of the 7-like theme.

use uui_scene::shape::{Brush, Corners, arc16, blend, blend_round, inset, intersect, is_empty, mix, ring16, square};
use uui_scene::{Rect, Rgb, Target, fit, mid};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, FieldKind, Part, Place, ScrollPart, Sides, Size, State, Style, Token, along, turn,
};

use super::{Glass, ICON_COLUMN, PALETTE, Palette, SevenLike, TAB_RISE, index, table};
use crate::pixel::{Pen, Way, runs, switch_block, way};

const RADIUS_CAPTION: i32 = 4;
const RADIUS_GROUP: i32 = 4;
/// Corner of what is inside a control: the filled part, the focus outline.
const RADIUS_INNER: i32 = 2;
const TICK: i32 = 7;
const ARROW: i32 = 4;
const DOT: i32 = 5;
const GROOVE: i32 = 4;
/// The shine of the frame ends here, from the top of the window (§5.1).
const SHINE: i32 = 15;
/// Band of the no-effect gradient (§2).
const BAND: i32 = 4;

// Alpha of level 1 (§2): 0.66 shine, 0.58 body, 0.80 inactive.
const ALPHA_SHINE: u8 = 168;
const ALPHA_BODY: u8 = 148;
const ALPHA_INACTIVE: u8 = 204;
/// Our choice: opacity of the scrim.
const ALPHA_SCRIM: u8 = 64;

const UPRIGHT: Sides = Sides(Sides::LEFT.0 | Sides::RIGHT.0);

type Ctx<'a> = Pen<'a, SevenLike, Palette>;

mod tools;

/// The colour of what is written on a selection of one solid colour, that of an
/// app that chose it; on its own the theme selects with a pale face.
pub(super) fn solid_selection(theme: &SevenLike) -> Option<Rgb> {
    let tune = theme.tuning();
    tune.get(Token::Color(ColorRole::Selection)).map(|_| tune.color_or(ColorRole::OnSelection, PALETTE.white))
}

/// Paints a part.
pub(super) fn draw(theme: &SevenLike, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
    let p = theme.palette();
    let tinted;
    let colors = if theme.tinted() {
        tinted = table(&p);
        &tinted
    } else {
        colors
    };
    let mut c = Ctx::new(t, theme, p, s, colors);
    // those of the ribbon have what is around them of their own
    if let Part::Common(common) = part && tools::draw(&mut c, common, r) {
        return Drawn::Done;
    }
    c.float_shadow(part, r);
    // with the outline of the focus around it
    let around = if s.has(State::FOCUSED) { -(c.one + c.scale.stroke(2)) } else { 0 };
    if is_empty(intersect(inset(r, around), c.t.clip())) {
        return Drawn::Done;
    }
    c.part(part, r, s)
}

/// Colour of a title button glyph.
pub(super) fn glyph_color(p: &Palette, close: bool, s: State) -> Rgb {
    let lit = s.has(State::ACTIVE) || s.has(State::HOT) || s.has(State::PUSHED);
    if s.has(State::DISABLED) || !lit {
        p.mist_500
    } else if close {
        p.white
    } else {
        p.mist_900
    }
}

impl Ctx<'_> {
    fn plain(&self) -> bool {
        self.theme.glass == Glass::Plain
    }

    /// The two-tone gloss; one gradient without effect.
    fn gloss(&self, [a, b, c, d]: [Rgb; 4]) -> Brush {
        if self.plain() { Brush::Vertical(a, d) } else { Brush::Gloss(a, b, c, d) }
    }

    /// The ordinary vertical gradient; 4 px bands without effect.
    fn ramp(&self, a: Rgb, b: Rgb) -> Brush {
        if self.plain() { Brush::Banded(a, b, self.px(BAND)) } else { Brush::Vertical(a, b) }
    }

    fn soft_box(&mut self, r: Rect, radius: i32, edge: Rgb, brush: Brush) {
        self.framed(r, Corners::all(radius), brush, edge);
    }

    /// The colour of a line between contents.
    fn line(&self) -> Rgb {
        self.role(ColorRole::Line, self.p.mist_200)
    }

    fn error(&self) -> Rgb {
        self.role(ColorRole::Error, self.p.red_high)
    }

    /// The solid focus outline: 2 px, 1 px inside the border.
    fn focus(&mut self, r: Rect, s: State) {
        if s.has(State::FOCUSED) {
            self.ring_in(inset(r, 2 * self.one), self.px(RADIUS_INNER), self.p.sky_500);
        }
    }

    /// The same around a button, clear of it by 1 px: from 7 on it is outside (Eric, 2026-12-28).
    fn focus_out(&mut self, r: Rect, radius: i32, s: State) {
        if s.has(State::FOCUSED) && !s.has(State::DISABLED) {
            let d = self.one + self.scale.stroke(2);
            self.ring_in(inset(r, -d), radius.saturating_add(d), self.p.sky_500);
        }
    }

    fn ring_in(&mut self, r: Rect, radius: i32, color: Rgb) {
        self.stroke(r, Corners::all(radius), self.scale.stroke(2), color);
    }

    /// A member of a joined group: the left edge of a member that is not the
    /// first is the divider; the right edge of one that is not the last is left
    /// to its neighbour.
    fn joined(&mut self, r: Rect, place: Place, radius: i32, edge: Rgb, brush: Brush) {
        let over = if matches!(place, Place::First | Place::Middle) { self.one } else { 0 };
        self.within(r, |c| c.framed([r[0], r[1], r[2] + over, r[3]], place.corners(radius), brush, edge));
    }

    fn button(&mut self, r: Rect, radius: i32, s: State) {
        if s.has(State::DISABLED) {
            self.soft_box(r, radius, self.p.mist_300, Brush::Solid(self.p.mist_50));
            return;
        }
        let (edge, tones) = button_look(&self.p, s);
        self.soft_box(r, radius, edge, self.gloss(tones));
    }

    /// The buttons of the common components. Only the standard one is the button of
    /// the theme; the elevated one has its face and a shadow, and the others are flat.
    fn kind_button(&mut self, r: Rect, kind: ButtonKind, radius: i32, s: State) {
        let p = self.p;
        let on = s.has(State::SELECTED) || s.has(State::CHECKED);
        let (off, pushed, hot) = (s.has(State::DISABLED), s.has(State::PUSHED), s.has(State::HOT));
        let corners = Corners::all(radius);
        match kind {
            ButtonKind::Text => self.tool(r, radius, s),
            ButtonKind::Standard => self.button(r, radius, s),
            ButtonKind::Elevated => {
                if !off && !pushed {
                    let ground = self.system(index::BTN_FACE);
                    self.round([r[0], r[1] + self.one, r[2], r[3]], corners, Brush::Solid(mix(ground, 0, 48)));
                }
                self.button([r[0], r[1], r[2], r[3] - self.one], radius, s);
            }
            _ if off => self.soft_box(r, radius, p.mist_300, Brush::Solid(p.mist_50)),
            ButtonKind::Filled => self.round(r, corners, Brush::Solid(if pushed { p.sky_700 } else if hot { p.sky_500 } else { p.sky_600 })),
            ButtonKind::Tonal => self.round(r, corners, Brush::Solid(if pushed || on { p.sky_300 } else if hot { p.sky_100 } else { p.sky_200 })),
            ButtonKind::Outlined => {
                let (edge, face) = match () {
                    () if pushed => (p.sky_600, p.sky_200),
                    () if on => (p.sky_300, p.sky_100),
                    () if hot => (p.sky_400, p.mist_50),
                    () => (p.mist_500, self.system(index::WINDOW)),
                };
                self.soft_box(r, radius, edge, Brush::Solid(face));
            }
        }
        self.focus_out(r, radius, s);
    }

    /// Tool and command buttons: nothing at rest.
    fn tool(&mut self, r: Rect, radius: i32, s: State) {
        let p = self.p;
        let on = s.has(State::SELECTED) || s.has(State::CHECKED) || s.has(State::OPEN);
        if !s.has(State::DISABLED) {
            if s.has(State::PUSHED) {
                self.round(r, Corners::all(radius), Brush::Solid(p.sky_200));
            } else if s.has(State::HOT) && s.has(State::CHECKED) {
                self.soft_box(r, radius, p.sky_400, Brush::Solid(p.sky_100));
            } else if s.has(State::HOT) {
                self.round(r, Corners::all(radius), Brush::Solid(p.sky_100));
            } else if on {
                self.soft_box(r, radius, p.sky_300, Brush::Solid(p.sky_100));
            }
        }
    }

    /// Check box and radio button.
    fn check(&mut self, r: Rect, radio: bool, s: State) {
        let p = self.p;
        let r = square(r, self.size(if radio { Size::Radio } else { Size::Check }));
        let on = s.has(State::CHECKED) || s.has(State::MIXED);
        let (mut edge, a, b) = if s.has(State::DISABLED) {
            let face = if on { p.mist_300 } else { p.mist_50 };
            (p.mist_300, face, face)
        } else if s.has(State::PUSHED) {
            (p.sky_600, p.sky_200, p.sky_100)
        } else if on && s.has(State::HOT) {
            (p.sky_700, p.sky_500, p.sky_600)
        } else if on {
            (p.sky_800, p.sky_600, p.sky_700)
        } else if s.has(State::HOT) {
            (p.sky_500, p.sky_50, p.sky_100)
        } else {
            (p.mist_500, p.raise, p.mist_50)
        };
        let focused = s.has(State::FOCUSED) && !s.has(State::DISABLED);
        if focused {
            edge = p.sky_600;
        }
        let corners = if radio { Corners::FULL } else { Corners::all(self.corner(Corner::Check)) };
        self.framed(r, corners, self.ramp(a, b), edge);
        // the focus on the box itself is the second line of a focused field
        if focused {
            self.stroke(inset(r, self.one), corners.inner(self.one), self.one, p.sky_300);
        }
        // a pushed box has a light face: the mark turns dark to stay visible
        let mark = if s.has(State::PUSHED) && !s.has(State::DISABLED) { if self.theme.dark { p.white } else { p.sky_800 } } else { p.white };
        if !on {
        } else if radio {
            self.dot(r, DOT, mark);
        } else if s.has(State::MIXED) {
            self.bar(r, 8, 3, mark);
        } else {
            self.tick(r, TICK, mark);
        }
    }

    /// Border of a field and, for the common component, its interior.
    fn field(&mut self, r: Rect, kind: FieldKind, s: State, interior: Option<Rgb>) {
        let p = self.p;
        let edge = match () {
            () if s.has(State::DISABLED) => p.mist_300,
            () if s.has(State::ERROR) => self.error(),
            () if s.has(State::FOCUSED) => p.sky_600,
            () if s.has(State::HOT) => p.sky_400,
            () if kind == FieldKind::Search => p.glass_edge,
            () => p.mist_400,
        };
        let corners = Corners::all(self.corner(Corner::Field));
        if let Some(face) = interior {
            self.framed(r, corners, Brush::Solid(if s.has(State::DISABLED) { p.mist_50 } else { face }), edge);
        } else {
            self.stroke(r, corners, self.one, edge);
        }
        if s.has(State::FOCUSED) && !s.has(State::DISABLED) {
            let inner = if s.has(State::ERROR) { p.red_shine } else { p.sky_200 };
            self.stroke(inset(r, self.one), corners.inner(self.one), self.one, inner);
        }
    }

    /// The frame: everything outside the client area (§5.1). `caption` is the
    /// title band below the border.
    fn frame(&mut self, r: Rect, caption: i32, border: i32, active: bool) {
        let p = self.p;
        let radius = if border > 0 { self.px(super::WINDOW_RADIUS) } else { 0 };
        let corners = Corners::all(radius);
        let (height, shine_end) = (r[3] - r[1], self.px(SHINE));
        let (shine, body, light) = if active {
            (
                Brush::Vertical(p.glass_100, self.system(index::ACTIVE_CAPTION)),
                Brush::Vertical(p.glass_300, self.system(index::GRADIENT_ACTIVE_CAPTION)),
                p.glass_light,
            )
        } else {
            (Brush::Solid(self.system(index::INACTIVE_CAPTION)), Brush::Vertical(p.frost_mid, self.system(index::GRADIENT_INACTIVE_CAPTION)), p.raise)
        };
        let (plain, n) = (self.plain(), self.one);
        let look = |y: i32| {
            let row = y - r[1];
            let color = match () {
                () if plain => if active { p.glass_300 } else { p.frost_mid },
                () if border > 0 && row >= n && row < 2 * n => light,
                () if row < shine_end => shine.row(row, shine_end),
                () => body.row(row - shine_end, height - shine_end),
            };
            let alpha = match (active, row < shine_end) {
                (false, _) => ALPHA_INACTIVE,
                (true, true) => ALPHA_SHINE,
                (true, false) => ALPHA_BODY,
            };
            let whole = y < r[1] + border + caption || y >= r[3] - border;
            let rounded = row < radius || y >= r[3] - radius;
            (color, alpha, whole, rounded)
        };
        // the gradient is long and has few colours: most rows go in groups
        let clip = intersect(r, self.t.clip());
        runs(clip[1]..clip[3], look, |from, to, (color, alpha, whole, rounded)| {
            let spans = if whole { [(r[0], r[2]), (0, 0)] } else { [(r[0], r[0] + border), (r[2] - border, r[2])] };
            for (left, right) in spans {
                let piece = [left, from, right, to];
                match (self.theme.glass == Glass::Translucent, rounded) {
                    (true, true) => self.within(piece, |c| blend_round(c.t, r, corners, color, alpha, c.smooth)),
                    (true, false) => blend(self.t, piece, color, alpha),
                    (false, true) => self.within(piece, |c| c.round(r, corners, Brush::Solid(color))),
                    (false, false) => self.fill(piece, color),
                }
            }
        });
        let (edge, line) = if active { (p.glass_edge, p.glass_line) } else { (p.frost_edge, p.frost_edge) };
        let inner = [r[0] + border, r[1] + border + caption, r[2] - border, r[3] - border];
        if border > 0 {
            self.stroke(r, corners, n, edge);
            if !is_empty(inner) {
                self.sides(inset(inner, -n), Sides::ALL, line);
            }
        } else if caption > 0 {
            self.fill([r[0], inner[1] - n, r[2], inner[1]], line);
        }
    }

    fn caption_button(&mut self, r: Rect, button: CaptionButton, place: Place, s: State) {
        if button == CaptionButton::SystemMenu {
            return;
        }
        let p = self.p;
        let close = button == CaptionButton::Close;
        let (pushed, hot) = (s.has(State::PUSHED), s.has(State::HOT));
        let active = s.has(State::ACTIVE);
        // hover and push light an inactive window's buttons like an active one's
        let lit = !s.has(State::DISABLED) && (active || pushed || hot);
        let brush = if self.plain() {
            Brush::Solid(match () {
                () if !lit => p.mist_100,
                () if close && pushed => p.red_low,
                () if close && hot => p.red_light,
                () if close => p.red_high,
                () if pushed => p.sky_400,
                () if hot => p.sky_300,
                () => p.sky_200,
            })
        } else {
            self.gloss(match () {
                () if !lit => [p.raise, p.mist_50, p.mist_100, p.mist_200],
                () if close && pushed => [p.red_high, p.red_low, p.red_low, p.red_edge],
                () if close && hot => [p.red_shine, p.red_shine, p.red_light, p.red_high],
                () if close => [p.red_shine, p.red_light, p.red_high, p.red_low],
                () if pushed => [p.sky_200, p.sky_300, p.sky_400, p.sky_500],
                () if hot => [p.raise, p.sky_50, p.sky_300, p.sky_400],
                () => [p.raise, p.sky_50, p.sky_200, p.sky_300],
            })
        };
        let edge = if active { p.glass_edge } else { p.frost_edge };
        self.joined(r, place, self.px(RADIUS_CAPTION), edge, brush);
        let size = if button == CaptionButton::Help { (6, 9) } else { (9, 9) };
        self.caption_glyph(button, r, size, glyph_color(&p, close, s));
        self.focus(r, s);
    }

    fn scroll(&mut self, part: ScrollPart, vertical: bool, r: Rect, s: State) {
        let p = self.p;
        // the track with its inner line, and what is beside it
        let line = if vertical { Sides::LEFT } else { Sides::TOP };
        let body = if vertical { [r[0] + self.one, r[1], r[2], r[3]] } else { [r[0], r[1] + self.one, r[2], r[3]] };
        let disabled = s.has(State::DISABLED);
        let pushed = s.has(State::PUSHED) && !disabled;
        let hot = s.has(State::HOT) && !disabled;
        let (edge, a, b) = match () {
            () if pushed => (p.sky_600, p.sky_200, p.sky_100),
            () if hot => (p.sky_400, p.sky_50, p.sky_200),
            () => (p.mist_400, p.mist_50, p.mist_200),
        };
        let radius = self.corner(Corner::Button);
        if part != ScrollPart::Thumb {
            self.fill(r, p.mist_100);
            self.sides(r, line, p.mist_200);
        }
        match part {
            // the stretch that is held
            ScrollPart::Track if pushed => self.fill(body, p.mist_300),
            ScrollPart::Track => {}
            ScrollPart::Thumb => {
                if !disabled {
                    self.soft_box(body, radius, edge, self.ramp(a, b));
                    self.grip(body, vertical, p.mist_400);
                }
            }
            ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
                if pushed || hot {
                    self.soft_box(body, radius, edge, self.ramp(a, b));
                }
                let ink = match () {
                    () if disabled => p.mist_300,
                    () if pushed => p.sky_800,
                    () if hot => p.sky_700,
                    () => p.mist_700,
                };
                self.arrow(body, way(vertical, part == ScrollPart::ArrowStart), ARROW, None, ink);
            }
        }
    }

    /// The green trough and its continuous fill; `from`/`to` are in thousandths
    /// of the inside.
    fn progress(&mut self, r: Rect, from: i32, to: i32) {
        let p = self.p;
        self.soft_box(r, self.px(3), p.mist_400, Brush::Solid(p.mist_100));
        let i = inset(r, 2 * self.one);
        let at = |v: i32| i[0] + (i[2] - i[0]).max(0) * v.clamp(0, 1000) / 1000;
        let brush = self.gloss([p.green_shine, p.green_high, p.green_mid, p.green_low]);
        self.round([at(from), i[1], at(to), i[3]], Corners::all(self.px(RADIUS_INNER)), brush);
    }

    fn ring(&mut self, r: Rect, from: i32, sweep: i32) {
        let d = (r[2] - r[0]).min(r[3] - r[1]);
        let width = (d / 8).max(self.px(2));
        let centre = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let radius = (d - width).max(0) * 8;
        ring16(self.t, centre.0, centre.1, radius, width * 16, self.p.mist_200, self.smooth);
        if sweep > 0 {
            arc16(self.t, centre, radius, width * 16, from, sweep, self.p.green_mid, self.smooth);
        }
    }

    /// The border and the face of a chosen item (§5.3): of a pane, a list, a
    /// tree, a calendar, a card. Deeper in the list the keyboard is on.
    fn chosen(&self, s: State) -> (Rgb, Brush) {
        let p = &self.p;
        match () {
            () if s.has(State::DISABLED) => (p.mist_300, Brush::Solid(p.mist_100)),
            () if solid_selection(self.theme).is_some() => {
                let color = self.system(index::HIGHLIGHT);
                (color, Brush::Solid(color))
            }
            () if s.has(State::EMPHASIZED) => (p.sky_500, self.ramp(p.sky_200, p.sky_300)),
            () => (p.sky_400, Brush::Solid(p.sky_200)),
        }
    }

    /// An item one can choose: of a list, a tree, a pane, a view.
    fn item(&mut self, r: Rect, corner: Corner, s: State) {
        let (p, radius) = (self.p, self.corner(corner));
        if s.has(State::SELECTED) {
            let (edge, face) = self.chosen(s);
            self.soft_box(r, radius, edge, face);
        } else if !s.has(State::DISABLED) && (s.has(State::HOT) || s.has(State::PUSHED)) {
            self.soft_box(r, radius, p.sky_100, Brush::Solid(p.sky_50));
        }
        self.focus(r, s);
    }

    /// A band with a gradient and a line at one side: command and details bars.
    fn band(&mut self, r: Rect, side: Sides) {
        self.round(r, Corners::NONE, self.ramp(self.p.sky_50, self.p.sky_100));
        self.sides(r, side, self.p.sky_200);
    }

    /// The blue face of the back button, also of the filled icon button.
    fn nav_face(&mut self, r: Rect, radius: i32, s: State) {
        let p = self.p;
        let (pushed, hot) = (s.has(State::PUSHED), s.has(State::HOT));
        let brush = if self.plain() {
            Brush::Solid(match () {
                () if pushed => p.sky_700,
                () if hot => p.sky_500,
                () => p.sky_600,
            })
        } else {
            self.gloss(match () {
                () if pushed => [p.sky_400, p.sky_500, p.sky_700, p.sky_800],
                () if hot => [p.sky_300, p.sky_300, p.sky_500, p.sky_600],
                () => [p.sky_300, p.sky_400, p.sky_600, p.sky_700],
            })
        };
        self.soft_box(r, radius, p.sky_800, brush);
        self.focus_out(r, radius, s);
    }

    /// Our switch: a box with a block that slides in it.
    fn switch(&mut self, r: Rect, position: u16, s: State) {
        let p = self.p;
        let (disabled, hot, radius) = (s.has(State::DISABLED), s.has(State::HOT), self.corner(Corner::Button));
        let (edge, face, block) = match (disabled, position >= 500) {
            (true, true) => (p.mist_300, Brush::Solid(p.mist_300), p.white),
            (true, false) => (p.mist_300, Brush::Solid(p.mist_50), p.mist_300),
            (false, true) => (p.sky_800, self.gloss([p.sky_400, p.sky_500, p.sky_600, p.sky_700]), p.white),
            (false, false) => (if hot { p.sky_500 } else { p.mist_500 }, Brush::Solid(self.system(index::WINDOW)), p.mist_700),
        };
        self.soft_box(r, radius, edge, face);
        self.round(switch_block(r, 3 * self.one, position), Corners::all(self.px(RADIUS_INNER)), Brush::Solid(block));
        if s.has(State::FOCUSED) {
            self.ring_in(r, radius, p.sky_500);
        }
    }

    fn tab(&mut self, r: Rect, s: State) {
        let p = self.p;
        let top = Corners::top(self.corner(Corner::Button));
        let hot = !s.has(State::DISABLED) && (s.has(State::HOT) || s.has(State::PUSHED));
        if s.has(State::SELECTED) {
            // one row past the rectangle, clipped away: no bottom border
            self.within(r, |c| c.framed([r[0], r[1], r[2], r[3] + c.one], top, Brush::Solid(p.paper), p.mist_400));
            self.focus(r, s);
        } else {
            let low = [r[0], r[1] + self.px(TAB_RISE), r[2], r[3]];
            let (edge, a, b) = if hot { (p.sky_400, p.sky_50, p.sky_100) } else { (p.mist_400, p.mist_50, p.mist_100) };
            self.framed(low, top, self.ramp(a, b), edge);
            self.sides(r, Sides::BOTTOM, p.mist_400);
            self.focus(low, s);
        }
    }

    fn card(&mut self, r: Rect, kind: CardKind, s: State) {
        let p = self.p;
        let active = !s.has(State::DISABLED);
        let (edge, face) = match () {
            () if active && s.has(State::SELECTED) && solid_selection(self.theme).is_none() => (p.sky_600, Brush::Solid(p.sky_200)),
            () if s.has(State::SELECTED) => self.chosen(s),
            () if active && s.has(State::PUSHED) => (p.sky_400, Brush::Solid(p.sky_100)),
            () if active && s.has(State::HOT) => (p.sky_300, Brush::Solid(p.sky_50)),
            () if kind == CardKind::Filled => (p.mist_200, Brush::Solid(p.mist_200)),
            () => (if kind == CardKind::Pane { p.mist_300 } else { p.mist_400 }, Brush::Solid(self.role(ColorRole::View, p.paper))),
        };
        let radius = self.corner(Corner::Card);
        self.soft_box(r, radius, edge, face);
        // without its shadow, a heavier foot marks the raised card
        if kind == CardKind::Elevated && !self.lifts_cards() {
            let (n, side) = (self.one, radius.min((r[2] - r[0]) / 2));
            self.fill([r[0] + side, r[3] - 2 * n, r[2] - side, r[3] - n], edge);
        }
        self.focus(r, s);
    }

    /// A button inside a field, of a list or of a number: flat, and apart from
    /// the text by a line.
    fn field_button(&mut self, r: Rect, line: Sides, s: State) {
        let p = self.p;
        let (face, color) = match () {
            () if s.has(State::DISABLED) => (None, p.mist_200),
            () if s.has(State::PUSHED) || s.has(State::OPEN) => (Some(p.sky_100), p.sky_300),
            () if s.has(State::HOT) => (Some(p.sky_50), p.sky_300),
            () => (None, p.mist_200),
        };
        if let Some(face) = face {
            self.fill(r, face);
        }
        self.sides(r, line, color);
    }

    fn part(&mut self, part: Part, r: Rect, s: State) -> Drawn {
        let p = self.p;
        let disabled = s.has(State::DISABLED);
        let ink = |own: Rgb| if disabled { p.grey_text } else { own };
        match part {
            Part::DialogFace => self.fill(r, self.system(index::BTN_FACE)),
            // the button of a program, whose window ends where it does: the outline is inside
            Part::PushButton => {
                self.button(r, self.corner(Corner::Button), s);
                self.focus(r, s.without(if disabled { State::FOCUSED } else { State::NONE }));
            }
            Part::CheckBox => self.check(r, false, s),
            Part::RadioButton => self.check(r, true, s),
            Part::GroupBox => self.stroke(r, Corners::all(self.px(RADIUS_GROUP)), self.one, p.mist_300),
            Part::FieldFrame => self.field(r, FieldKind::Outlined, s, None),
            Part::DropButton => {
                self.field_button(r, Sides::LEFT, s);
                self.arrow([r[0] + self.one, r[1], r[2], r[3]], Way::Down, ARROW, None, ink(p.mist_700));
            }
            Part::Scroll { part, vertical } => self.scroll(part, vertical, r, s),
            Part::SizeGrip => self.size_grip(r, p.mist_500),
            Part::FocusRect => self.ring_in(r, self.px(RADIUS_INNER), p.sky_500),
            Part::Edge(e) => {
                let outer = [(p.mist_200, p.mist_500), (p.mist_500, p.mist_200)];
                let inner = [(p.raise, p.mist_300), (p.mist_300, p.raise)];
                let face = self.system(index::BTN_FACE);
                uui_theme::draw_edge(self.t, r, e, outer, inner, face);
            }
            Part::WindowBorder { kind, width } => {
                let active = s.has(State::ACTIVE);
                if kind == BorderKind::Thin {
                    self.sides(r, Sides::ALL, if active { p.glass_edge } else { p.frost_edge });
                } else {
                    self.frame(r, 0, width, active);
                }
            }
            // the title sits on the frame, which `WindowBack` paints
            Part::Caption => {}
            Part::CaptionButton(button) => self.caption_button(r, button, Place::Only, s),
            Part::MenuBar => {
                self.fill(r, self.role(ColorRole::Window, p.mist_50));
                self.sides(r, Sides::BOTTOM, self.line());
            }
            // an option of a drop-down list is a row of a list
            Part::MenuItem if s.has(State::EMPHASIZED) => self.item(r, Corner::Row, s.with(State::SELECTED).without(State::EMPHASIZED)),
            Part::MenuItem => {
                if s.has(State::SELECTED) || s.has(State::HOT) || s.has(State::OPEN) {
                    let edge = if disabled { p.mist_300 } else { p.sky_300 };
                    let brush = if disabled { Brush::Solid(p.mist_100) } else { self.ramp(p.sky_50, p.sky_100) };
                    self.soft_box(r, self.corner(Corner::MenuItem), edge, brush);
                }
                self.focus(r, s);
            }
            Part::MenuPopup => {
                let radius = self.corner(Corner::Menu);
                self.soft_box(r, radius, p.mist_500, Brush::Solid(self.system(index::MENU)));
                let d = radius.max(self.one);
                let x = r[0] + self.one + self.px(ICON_COLUMN);
                self.within(inset(r, self.one), |c| {
                    c.fill([r[0] + c.one, r[1] + d, x, r[3] - d], p.mist_50);
                    c.fill([x, r[1] + d, x + c.one, r[3] - d], c.line());
                });
            }
            Part::MenuSeparator => {
                // 4 px after the icon column of an item that starts at the menu padding
                let x = r[0] + self.px(ICON_COLUMN) + self.px(5);
                self.within([x, r[1], r[2], r[3]], |c| c.middle_line(r, c.line()));
            }
            Part::MenuCheck => self.tick(r, TICK, ink(p.mist_900)),
            Part::MenuArrow => self.arrow(r, Way::Right, ARROW, None, ink(p.mist_900)),
            Part::Common(common) => return self.common(common, r, s),
            _ => return Drawn::NotDrawn,
        }
        Drawn::Done
    }

    #[allow(clippy::too_many_lines)]
    fn common(&mut self, part: Common, r: Rect, s: State) -> Drawn {
        let p = self.p;
        let disabled = s.has(State::DISABLED);
        let (pushed, hot) = (s.has(State::PUSHED) && !disabled, s.has(State::HOT) && !disabled);
        let radius = self.corner(match part {
            Common::IconButton(_) => Corner::IconButton,
            Common::Fab => Corner::Fab,
            Common::Segment(_) => Corner::Segment,
            Common::Chip => Corner::Chip,
            Common::Breadcrumb => Corner::Field,
            Common::Tooltip => Corner::Tooltip,
            Common::Dialog { .. } => Corner::Dialog,
            Common::Snackbar => Corner::Snackbar,
            Common::PopupList => Corner::Menu,
            _ => Corner::Button,
        });
        match part {
            Common::Button(kind) => self.kind_button(r, kind, radius, s),
            Common::Fab => {
                self.button(r, radius, s.with(State::DEFAULT));
                self.focus_out(r, radius, s);
            }
            Common::IconButton(kind) => self.kind_button(r, kind.button(), radius, s),
            Common::ToolGroup | Common::SegmentTrack => {}
            Common::Switch { position } => self.switch(r, position, s),
            Common::SliderTrack { value } => {
                let h = fit(r[3] - r[1], self.scale.px16(GROOVE));
                let y = mid(r[1], r[3], h);
                let inner = self.px(RADIUS_INNER);
                self.soft_box([r[0], y, r[2], y + h], inner, if disabled { p.mist_300 } else { p.mist_400 }, Brush::Solid(p.mist_100));
                let brush = if disabled { Brush::Solid(p.mist_300) } else { self.ramp(p.sky_600, p.sky_700) };
                let x = r[0] + (r[2] - r[0]) * i32::from(value.min(1000)) / 1000;
                self.round([r[0], y, x, y + h], Corners::all(inner), brush);
            }
            Common::SliderThumb => {
                self.button(r, radius, s);
                self.focus(r, s.without(if disabled { State::FOCUSED } else { State::NONE }));
            }
            Common::Progress { value } => self.progress(r, 0, i32::from(value)),
            Common::ProgressBusy { clock } => {
                // a quarter of the trough, from outside to outside
                let start = along(1250, turn(clock, 2048)) - 250;
                self.progress(r, start, start + 250);
            }
            Common::ProgressRing { value } => self.ring(r, 0, i32::from(value.min(1000)) * 256 / 1000),
            Common::ProgressRingBusy { clock } => self.ring(r, along(256, turn(clock, 2048)), 64),
            Common::Field { kind, .. } => self.field(r, kind, s, Some(self.system(index::WINDOW))),
            Common::WindowBack { caption, border } => self.frame(r, caption, border, s.has(State::ACTIVE)),
            Common::CaptionGroup => {
                let edge = if s.has(State::ACTIVE) { p.glass_edge } else { p.frost_edge };
                self.stroke(r, Corners::all(self.px(RADIUS_CAPTION)), self.one, edge);
            }
            Common::CaptionButton(button, place) => self.caption_button(r, button, place, s),
            // the strip owns the top line of the panel, so that the selected tab can open it
            Common::TabStrip => self.sides(r, Sides::BOTTOM, p.mist_400),
            Common::Tab(_) => self.tab(r, s),
            Common::TabPanel => {
                self.fill(r, p.paper);
                self.sides(r, Sides(UPRIGHT.0 | Sides::BOTTOM.0), p.mist_400);
            }
            Common::Segment(place) => {
                let chosen = s.has(State::SELECTED) || s.has(State::CHECKED);
                let (edge, tones) = if disabled {
                    (p.mist_300, [if chosen { p.mist_200 } else { p.mist_50 }; 4])
                } else {
                    button_look(&p, s.without(State::DEFAULT).when(chosen, State::PUSHED))
                };
                self.joined(r, place, radius, edge, self.gloss(tones));
                self.focus_out(r, radius, s);
            }
            Common::Chip => {
                if (s.has(State::CHECKED) || s.has(State::SELECTED)) && !pushed && !hot {
                    let (edge, face) = if disabled { (p.mist_300, p.mist_100) } else { (p.sky_300, p.sky_100) };
                    self.soft_box(r, radius, edge, Brush::Solid(face));
                } else {
                    self.button(r, radius, s);
                }
                self.focus_out(r, radius, s);
            }
            Common::Badge => self.round(r, Corners::FULL, Brush::Solid(if disabled { p.mist_400 } else { self.error() })),
            Common::Card(kind) => self.card(r, kind, s),
            Common::ListRow => self.item(r, Corner::Row, s),
            Common::CalendarDay => {
                self.item(r, Corner::Row, s);
                if s.has(State::DEFAULT) {
                    self.stroke(r, Corners::all(self.corner(Corner::Row)), self.one, p.sky_600);
                }
            }
            Common::ColumnHeader(place) => {
                let (a, b) = match () {
                    () if pushed => (p.sky_100, p.sky_200),
                    () if hot => (p.sky_50, p.sky_100),
                    () => (p.raise, p.mist_50),
                };
                self.round(r, Corners::NONE, self.ramp(a, b));
                let end = if place.is_last() { Sides(0) } else { Sides::RIGHT };
                self.sides(r, Sides(end.0 | Sides::BOTTOM.0), self.line());
                self.focus(r, s);
            }
            Common::SpinButton { up } => {
                self.field_button(r, Sides(Sides::LEFT.0 | if up { Sides::BOTTOM.0 } else { 0 }), s);
                let ink = if s.has(State::DISABLED) { p.grey_text } else { p.mist_700 };
                let room = [r[0] + self.one, r[1], r[2], r[3] - if up { self.one } else { 0 }];
                self.arrow(room, if up { Way::Up } else { Way::Down }, ARROW - 1, None, ink);
            }
            Common::Divider => self.middle_line(r, self.line()),
            Common::ToolBar | Common::CommandBar => self.band(r, Sides::BOTTOM),
            Common::StatusBar | Common::NavigationBar => self.band(r, Sides::TOP),
            Common::SideBar | Common::TaskPane => {
                let side = self.role(ColorRole::SideBar, p.side);
                self.fill(r, side);
                self.sides(r, Sides::RIGHT, mix(side, 0, 31));
            }
            Common::SideItem | Common::RailItem | Common::NavigationItem => self.item(r, Corner::SideItem, s),
            Common::PopupList => self.soft_box(r, radius, p.mist_500, Brush::Solid(self.role(ColorRole::View, p.paper))),
            Common::Tooltip => self.soft_box(r, radius, p.mist_500, Brush::Solid(p.paper)),
            Common::Dialog { .. } => self.soft_box(r, radius, p.glass_edge, Brush::Solid(self.system(index::BTN_FACE))),
            Common::Snackbar => self.soft_box(r, radius, p.sky_300, self.ramp(p.sky_50, p.sky_100)),
            Common::Scrim => {
                if self.plain() {
                    self.t.pattern(r, &[0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55], (0, 0), p.mist_500, None);
                } else {
                    blend(self.t, r, p.mist_900, ALPHA_SCRIM);
                }
            }
            Common::ExpanderHeader | Common::TaskPaneHeader => {
                self.fill(r, p.paper);
                if hot || pushed {
                    self.soft_box(r, radius, p.sky_200, Brush::Solid(p.sky_50));
                } else {
                    self.sides(r, Sides::BOTTOM, self.line());
                }
                self.focus(r, s);
            }
            Common::ExpanderBody | Common::TaskPaneBody => self.fill(r, p.paper),
            Common::TreeToggle => {
                let ink = match () {
                    () if disabled => p.grey_text,
                    // on the selection of its row, as the label
                    () if s.has(State::SELECTED) => solid_selection(self.theme).unwrap_or(self.role(ColorRole::OnSelection, p.mist_900)),
                    () if hot || pushed => p.sky_600,
                    () => p.mist_700,
                };
                self.arrow(r, if s.has(State::OPEN) { Way::Down } else { Way::Right }, ARROW, Some(1), ink);
                if s.has(State::FOCUSED) {
                    self.stroke(r, Corners::all(self.px(RADIUS_INNER)), self.one, p.sky_500);
                }
            }
            Common::NavButton => {
                let c = square(r, i32::MAX);
                if disabled {
                    let brush = if self.plain() { Brush::Solid(p.mist_100) } else { self.gloss([p.raise, p.mist_50, p.mist_100, p.mist_200]) };
                    self.framed(c, Corners::FULL, brush, p.glass_edge);
                } else {
                    self.nav_face(c, i32::MAX, s);
                }
            }
            Common::Breadcrumb => {
                let edge = if s.has(State::FOCUSED) { p.sky_600 } else { p.glass_edge };
                self.soft_box(r, radius, edge, Brush::Solid(self.role(ColorRole::View, p.paper)));
            }
            Common::BreadcrumbSegment => {
                let inner = self.px(RADIUS_INNER);
                if pushed || s.has(State::OPEN) {
                    self.soft_box(r, inner, p.sky_400, Brush::Solid(p.sky_200));
                } else if hot {
                    self.soft_box(r, inner, p.sky_300, Brush::Solid(p.sky_100));
                }
                if s.has(State::FOCUSED) {
                    self.ring_in(r, inner, p.sky_500);
                }
            }
            _ => return Drawn::NotDrawn,
        }
        Drawn::Done
    }
}

/// Border and gloss tones of an enabled push button (§5).
fn button_look(p: &Palette, s: State) -> (Rgb, [Rgb; 4]) {
    let default = s.has(State::DEFAULT);
    match () {
        () if s.has(State::PUSHED) => (p.sky_600, [p.sky_100, p.sky_200, p.sky_200, p.sky_300]),
        // a toggle button that is on stays down, a little lighter
        () if s.has(State::CHECKED) && s.has(State::HOT) => (p.sky_600, [p.sky_50, p.sky_200, p.sky_200, p.sky_200]),
        () if s.has(State::CHECKED) => (p.sky_600, [p.sky_50, p.sky_100, p.sky_100, p.sky_200]),
        () if s.has(State::HOT) => (if default { p.sky_600 } else { p.sky_400 }, [p.raise, p.sky_50, p.sky_100, p.sky_200]),
        () => (if default { p.sky_600 } else { p.mist_500 }, [p.raise, p.mist_50, p.mist_100, p.mist_200]),
    }
}
