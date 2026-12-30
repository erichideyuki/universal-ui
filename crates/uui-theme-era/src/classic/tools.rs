// SPDX-License-Identifier: MPL-2.0

//! The ribbon and the movable toolbars (`docs/ribbon.md`). The relief of 3.11 and 9x is the one measured on two captures of
//! Word 97 (§3, "3.11 and 9x were measured"), in the order of light and shade of the mockup; 10/11 is our drawing.

use uui_scene::shape::{Corners, centred, inset};
use uui_scene::{fit, mid};
use uui_theme::{ColorRef, ColorRole, Common, Corner, Effect, Rect, Rgb, State, Style, Target, rgb};

use crate::pixel::{around, inner_side, on};

use super::draw::{Point, cross, layer, outline, triangle};
use super::{Classic, ClassicEra, index::*, win32};

/// The page of a tile is light whatever the colours are, and one of the sixteen.
const PAGE: Rgb = 0xFF_FFFF;

/// Where the black marks of the frame of a loose toolbar of 3.11 are, from its corners.
const MARK_AT: i32 = 22;

/// The soft shadow of 10/11 under what floats: blur, how far down and opacity.
const CAST: (i32, i32, u8) = (4, 2, 68);

/// Our choice: opacity of the layer behind the cross of 10/11, under the pointer and held.
const CLOSE_LAYER: (u8, u8) = (34, 60);

impl Classic {
    /// Sunken by one line: the light owns the corners it shares with the shade.
    fn sunken(&self, t: &mut dyn Target, r: Rect, colors: &[ColorRef]) {
        layer(t, r, self.stroke(1), self.c(colors, SHADOW), self.c(colors, LIGHT));
    }

    /// Raised by one line: the shade owns the corners.
    fn raised(&self, t: &mut dyn Target, r: Rect, colors: &[ColorRef]) {
        layer(t, r, self.stroke(1), self.c(colors, LIGHT), self.c(colors, SHADOW));
    }

    fn soft_cast(&self, t: &mut dyn Target, r: Rect) {
        if self.effect(Effect::Shadow) != 0 {
            let (blur, down, alpha) = CAST;
            around(t, r, 0, self.px(blur), self.px(down), alpha);
        }
    }

    /// The handle of 3.11 and 9x: two raised rules of 3 beside each other, light, face and shade, the light going on over
    /// the face at one end and the shade at the other. Along the longer side of `r`.
    fn rules(&self, t: &mut dyn Target, r: Rect, colors: &[ColorRef]) {
        let (s, light, face, shade) = (self.stroke(1), self.c(colors, LIGHT), self.c(colors, FACE), self.c(colors, SHADOW));
        let upright = r[3] - r[1] >= r[2] - r[0];
        let (long, wide) = if upright { (r[3] - r[1], r[2] - r[0]) } else { (r[2] - r[0], r[3] - r[1]) };
        let first = mid(0, wide, 6 * s);
        // `a` across the rules, `b` along them
        let mut piece = |a: i32, b0: i32, b1: i32, color: Rgb| {
            let q = if upright { [r[0] + a, r[1] + b0, r[0] + a + s, r[1] + b1] } else { [r[0] + b0, r[1] + a, r[0] + b1, r[1] + a + s] };
            t.fill(q, color);
        };
        for rule in 0..2 {
            let at = first + rule * 3 * s;
            piece(at, 0, long, light);
            piece(at + s, 0, long, face);
            piece(at + s, 0, s, light);
            piece(at + s, long - s, long, shade);
            piece(at + 2 * s, 0, long, shade);
        }
    }

    /// A tool of 3.11 and 9x: flat; raised by one under the pointer (ours), sunken when held, and sunken over a pattern of light
    /// and face when it is on.
    fn tool9x(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let off = state.has(State::DISABLED);
        let pushed = !off && (state.has(State::PUSHED) || state.has(State::OPEN));
        if pushed {
            self.sunken(t, r, colors);
        } else if on(state) {
            if !off {
                // face where the two have the same parity from the corner, light where not
                let (face, light) = (self.c(colors, FACE), self.c(colors, LIGHT));
                t.pattern(r, &uui_theme::checker(self.tune.scale.whole()), (r[0], r[1]), face, Some(light));
            }
            self.sunken(t, r, colors);
        } else if !off && state.has(State::HOT) {
            self.raised(t, r, colors);
        }
        self.focus(t, r, 3, state, colors);
    }

    /// The white field of a box of 3.11 and 9x in its 22: 3 from the top and 4 from the foot.
    fn box_field(&self, r: Rect) -> Rect {
        [r[0], r[1] + self.px(3), r[2], r[3] - self.px(4)]
    }

    fn tool_box9x(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let (s, off) = (self.stroke(1), state.has(State::DISABLED));
        let field = self.box_field(r);
        t.fill(field, c(if off { FACE } else { WINDOW }));
        if off {
            // with only the face there would be nothing but the arrow
            outline(t, field, s, c(WINDOW));
        }
        let button = [field[2] - s - self.px(9), field[1] + s, field[2] - s, field[3] - s];
        t.fill(button, c(FACE));
        triangle(t, button, self.px(3), Point::Down, c(if off { SHADOW } else { BUTTON_TEXT }));
        // the line around the field is outside it
        if !off && (state.has(State::HOT) || state.has(State::OPEN) || state.has(State::PUSHED)) {
            self.sunken(t, inset(field, -s), colors);
        }
        if state.has(State::FOCUSED) && !off {
            self.dots(t, [field[0] + s, field[1] + s, button[0] - s, field[3] - s], c(WINDOW_TEXT));
        }
    }

    /// The window of a loose toolbar of 3.11 and 9x: a frame of 4 and the title.
    fn loose9x(&self, t: &mut dyn Target, r: Rect, title: i32, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let (s, border) = (self.stroke(1), self.px(self.tools().loose_border));
        t.fill(r, c(FACE));
        if self.era == ClassicEra::W311 {
            // black, face of 2 and black, with the marks across the face
            let black = c(WINDOW_FRAME);
            outline(t, r, s, black);
            outline(t, inset(r, border - s), s, black);
            let (at, end) = (self.px(MARK_AT), border - s);
            if x1 - x0 > 2 * (at + s) && y1 - y0 > 2 * (at + s) {
                for x in [x0 + at, x1 - at - s] {
                    t.fill([x, y0 + s, x + s, y0 + end], black);
                    t.fill([x, y1 - end, x + s, y1 - s], black);
                }
                for y in [y0 + at, y1 - at - s] {
                    t.fill([x0 + s, y, x0 + end, y + s], black);
                    t.fill([x1 - end, y, x1 - s, y + s], black);
                }
            }
        } else {
            layer(t, r, s, c(FACE), c(DARK_SHADOW));
            layer(t, inset(r, s), s, c(LIGHT), c(SHADOW));
        }
        t.fill([x0 + border, y0 + border, x1 - border, (y0 + border + title).min(y1 - border)], c(ACTIVE_CAPTION));
    }

    /// The button that hides a loose toolbar, and its cross.
    fn loose_close9x(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let s = self.stroke(1);
        let pushed = state.has(State::PUSHED) && !state.has(State::DISABLED);
        t.fill(r, c(FACE));
        if pushed {
            layer(t, r, s, c(DARK_SHADOW), c(LIGHT));
            layer(t, inset(r, s), s, c(SHADOW), c(FACE));
        } else {
            layer(t, r, s, c(LIGHT), c(DARK_SHADOW));
            layer(t, inset(r, s), s, c(FACE), c(SHADOW));
        }
        let side = fit((r[2] - r[0]).min(r[3] - r[1]), self.tune.scale.px16(if self.era == ClassicEra::W311 { 8 } else { 7 }));
        let d = if pushed { s } else { 0 };
        let b = centred(r, side, side);
        cross(t, [b[0] + d, b[1] + d, b[2] + d, b[3] + d], 2 * s, c(if state.has(State::DISABLED) { SHADOW } else { BUTTON_TEXT }));
        if state.has(State::FOCUSED) && !state.has(State::DISABLED) {
            self.dots(t, inset(r, 2 * s), c(WINDOW_TEXT));
        }
    }

    /// The line of a tile under the pointer, one of the accent, and of the chosen one, two.
    fn tile(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let corners = self.corners(Corner::IconButton);
        self.round(t, r, corners, PAGE);
        let (s, off) = (self.stroke(1), state.has(State::DISABLED));
        let accent = self.accent(colors);
        if !off && (on(state) || state.has(State::HOT)) {
            self.frame(t, r, corners, accent);
            if on(state) {
                self.frame(t, inset(r, s), corners.inner(s), accent);
            }
        }
        if self.flat() {
            self.focus_out(t, r, corners, state, colors);
        } else {
            self.focus(t, r, 3, state, colors);
        }
    }

    /// Paints a part of a ribbon or of a toolbar of 3.11 and 9x.
    fn tool_part9x(&self, t: &mut dyn Target, part: Common, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let s = self.stroke(1);
        match part {
            Common::Ribbon { over } => {
                t.fill(r, c(FACE));
                self.raised(t, r, colors);
                // the tab of 3.11 has a black line, which goes on
                if self.era == ClassicEra::W311 {
                    t.fill([x0, y0, x1, y0 + s], c(WINDOW_FRAME));
                } else if over && self.effect(Effect::Shadow) != 0 {
                    t.fill([x0 + s, y1, x1 + s, y1 + s], c(DARK_SHADOW));
                    t.fill([x1, y0 + s, x1 + s, y1], c(DARK_SHADOW));
                }
            }
            Common::Tool { .. } => self.tool9x(t, r, state, colors),
            Common::ToolBox => self.tool_box9x(t, r, state, colors),
            // shade and light, one each, along the longer side
            Common::ToolSeparator => {
                if x1 - x0 <= y1 - y0 {
                    let x = mid(x0, x1, 2 * s);
                    t.fill([x, y0, x + s, y1], c(SHADOW));
                    t.fill([x + s, y0, x + 2 * s, y1], c(LIGHT));
                } else {
                    let y = mid(y0, y1, 2 * s);
                    t.fill([x0, y, x1, y + s], c(SHADOW));
                    t.fill([x0, y + s, x1, y + 2 * s], c(LIGHT));
                }
            }
            Common::ToolHandle => self.rules(t, r, colors),
            Common::ToolDock { .. } => t.fill(r, c(FACE)),
            Common::MovableBar { .. } => {
                t.fill(r, c(FACE));
                self.raised(t, r, colors);
            }
            Common::LooseBar { title } => self.loose9x(t, r, title, colors),
            Common::LooseClose => self.loose_close9x(t, r, state, colors),
            Common::Gallery { open } => {
                t.fill(r, c(WINDOW));
                if open {
                    outline(t, r, s, c(WINDOW_FRAME));
                } else {
                    self.bevel9x(t, r, true, colors);
                }
            }
            Common::GalleryTile => self.tile(t, r, state, colors),
            _ => {}
        }
    }

    /// The same of 10/11.
    fn tool_part10(&self, t: &mut dyn Target, part: Common, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let (s, off) = (self.stroke(1), state.has(State::DISABLED));
        match part {
            Common::Ribbon { over } => {
                if over {
                    self.soft_cast(t, r);
                }
                // the colour of the current tab, and its line
                t.fill(r, self.tint(colors, win32::TAB_ON));
                let line = self.tint(colors, win32::HAIR);
                t.fill([x0, y0, x1, y0 + s], line);
                t.fill([x0, y1 - s, x1, y1], line);
            }
            Common::Tool { place, column } => {
                let corners = place.joined(self.corners(Corner::IconButton).tl, column);
                // one with its menu open is as one held
                let state = state.when(state.has(State::OPEN), State::PUSHED);
                self.tool10(t, r, Corners::NONE, state, colors);
                self.focus_out(t, r, corners, state, colors);
            }
            Common::ToolBox => {
                self.boxed(t, r, Corners::NONE, c(if off { FACE } else { WINDOW }), self.box_edge10(state, colors));
                let room = [(x1 - self.px(13)).max(x0), y0, x1 - self.px(3), y1];
                let ink = c(if off { GRAY_TEXT } else { BUTTON_TEXT });
                self.sign(t, room, 7, Point::Down, ink);
                self.focus_out(t, r, Corners::NONE, state, colors);
            }
            Common::ToolSeparator => {
                let q = if y1 - y0 >= x1 - x0 {
                    let x = mid(x0, x1, s);
                    [x, y0, x + s, y1]
                } else {
                    let y = mid(y0, y1, s);
                    [x0, y, x1, y + s]
                };
                t.fill(q, self.line(colors));
            }
            Common::ToolHandle => {
                let mut pen = crate::pixel::Pen::new(t, self, (), state, colors);
                pen.grip_dots(r, c(GRAY_TEXT));
            }
            Common::ToolDock { side } => {
                t.fill(r, self.tint(colors, win32::TAB));
                let line = self.tint(colors, win32::HAIR);
                let mut pen = crate::pixel::Pen::new(t, self, (), state, colors);
                pen.sides(r, inner_side(side), line);
            }
            Common::MovableBar { .. } => t.fill(r, self.tint(colors, win32::TAB)),
            Common::LooseBar { title } => {
                self.soft_cast(t, r);
                self.boxed(t, r, Corners::NONE, self.tint(colors, win32::TAB_ON), self.tint(colors, win32::FIELD_EDGE));
                t.fill([x0 + s, y0 + s, x1 - s, (y0 + s + title).min(y1 - s)], self.tint(colors, win32::BOX_PUSHED));
            }
            Common::LooseClose => {
                if !off && (state.has(State::HOT) || state.has(State::PUSHED)) {
                    let share = if state.has(State::PUSHED) { CLOSE_LAYER.1 } else { CLOSE_LAYER.0 };
                    t.veil(r, c(BUTTON_TEXT), share);
                }
                let ink = c(if off { GRAY_TEXT } else { BUTTON_TEXT });
                crate::pixel::Pen::new(t, self, (), state, colors).small_cross(r, ink);
                self.focus_out(t, r, Corners::NONE, state, colors);
            }
            Common::Gallery { open } => {
                if open {
                    self.soft_cast(t, r);
                }
                self.boxed(t, r, Corners::NONE, c(WINDOW), self.tint(colors, win32::FIELD_EDGE));
            }
            Common::GalleryTile => self.tile(t, r, state, colors),
            _ => {}
        }
    }

    pub(super) fn tool_part(&self, t: &mut dyn Target, part: Common, r: Rect, state: State, colors: &[ColorRef]) {
        if self.flat() {
            self.tool_part10(t, part, r, state, colors);
        } else {
            self.tool_part9x(t, part, r, state, colors);
        }
    }

    /// The inks of a drawing of the app: the old systems have paper, something bright and the cyan of their icons.
    pub(super) fn tool_inks(&self, part: Common, state: State) -> uui_theme::DrawingInks {
        let colors = uui_theme::Theme::default_colors(self);
        let line = rgb(uui_theme::Theme::label(self, uui_theme::Part::Common(part), state, &[]).color);
        let off = state.has(State::DISABLED);
        let accent = if off { line } else if self.flat() { self.color(ColorRole::Accent) } else { self.accent(colors) };
        let old = !self.flat() && !off;
        let fill = if self.flat() { Some(uui_scene::shape::mix(self.color(ColorRole::View), accent, 97)) } else { old.then_some(0x00_FFFF) };
        uui_theme::DrawingInks { line, accent, fill, paper: old.then_some(PAGE), bright: old.then_some(0xFF_FF00) }
    }
}

/// Whether a part is one of a ribbon or of a movable toolbar.
pub(super) const fn is_tool_part(part: Common) -> bool {
    matches!(
        part,
        Common::Ribbon { .. }
            | Common::Tool { .. }
            | Common::ToolBox
            | Common::ToolSeparator
            | Common::ToolHandle
            | Common::ToolDock { .. }
            | Common::MovableBar { .. }
            | Common::LooseBar { .. }
            | Common::LooseClose
            | Common::Gallery { .. }
            | Common::GalleryTile
    )
}
