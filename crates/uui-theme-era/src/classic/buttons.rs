// SPDX-License-Identifier: MPL-2.0

//! The kinds of button that these systems do not have, and the switch: our own
//! drawing (Eric, 2026-12-28; `ORIGEM-classic.md`).
//!
//! The standard button is the push button of the system. The elevated one is
//! light, with the relief of the system. Filled, tonal and outlined are flat, and
//! the one of text has nothing at rest. In 3.11 and 9x a press changes the relief
//! and never the colour, and nothing answers to the pointer but what has no face.

use uui_scene::shape::{Corners, inset, mix};
use uui_theme::{ButtonKind, CardKind, ColorRef, ColorRole, Rect, Rgb, ScreenColors, State, Target};

use crate::pixel::switch_block;

use super::draw::{layer, outline};
use super::{Classic, ClassicEra, index::*};

/// The light grey of the navigation on a screen of 256 colours.
pub(super) const PALE: Rgb = 0xECECEC;
/// The same under the pointer.
const PALE_HOT: Rgb = 0xDCDCDC;
/// The shade of a filled button of 3.11, and of a tonal one.
const DEEP: Rgb = 0x000048;
const DUSK: Rgb = 0x6890C0;
/// What a screen of 256 colours has to be asked for.
pub(super) const PALETTE: [Rgb; 4] = [PALE, PALE_HOT, DEEP, DUSK];
/// Three that every screen of 256 colours has (the static colours of the system), and one of sixteen.
const SKY: Rgb = 0xA6CAF0;
const MIDDLE: Rgb = 0xA0A0A4;
const TEAL: Rgb = 0x008080;

impl Classic {
    /// How many colours there are to choose from. With one of the app the others
    /// are made from it, and the screen takes the nearest.
    pub(super) fn few(&self) -> ScreenColors {
        use ColorRole::{Accent, Line, Selection, SideBar, Text, View, Window};
        let own = [Accent, Line, Selection, SideBar, Text, View, Window].into_iter().any(|r| self.tuned(r).is_some());
        if own { ScreenColors::Many } else { self.screen }
    }

    /// One colour for each sort of screen; `many` and the last as numbers of the table or whole.
    fn by(&self, many: Rgb, c256: Rgb, c16: Rgb) -> Rgb {
        match self.few() {
            ScreenColors::Many => many,
            ScreenColors::C256 => c256,
            ScreenColors::C16 => c16,
        }
    }

    /// The face of the tonal button: with sixteen colours there is no soft blue.
    fn tonal(&self, colors: &[ColorRef]) -> Rgb {
        if self.few() == ScreenColors::C16 { TEAL } else { self.soft(colors) }
    }

    /// The shade of a relief of 3.11: a darker tone of the face, where there is one.
    fn shade(&self, colors: &[ColorRef], kind: ButtonKind, face: Rgb) -> Rgb {
        let own = match kind {
            ButtonKind::Filled => DEEP,
            ButtonKind::Tonal => DUSK,
            _ => MIDDLE,
        };
        self.by(mix(face, 0, 84), own, self.c(colors, SHADOW))
    }

    /// The light face of a button of ours, that of one that is off, and its line.
    fn light(&self, colors: &[ColorRef]) -> Rgb {
        let view = self.c(colors, WINDOW);
        self.by(self.pale(colors, 36), view, view)
    }

    fn off(&self, colors: &[ColorRef]) -> (Rgb, Rgb) {
        let (view, line) = (self.c(colors, WINDOW), self.c(colors, SHADOW));
        (self.by(self.pale(colors, 61), view, view), self.by(self.pale(colors, 170), line, line))
    }

    /// The line at the end of the navigation and between the rows of the grid.
    pub(super) fn faint(&self, colors: &[ColorRef]) -> Rgb {
        let line = self.c(colors, SHADOW);
        self.by(mix(self.c(colors, WINDOW), line, 86), self.c(colors, FACE), line)
    }

    /// The accent softened, behind what is chosen and in the tonal button.
    pub(super) fn soft(&self, colors: &[ColorRef]) -> Rgb {
        let accent = self.accent(colors);
        self.by(mix(self.c(colors, WINDOW), accent, 51), SKY, accent)
    }

    /// Between the colour of the contents and that of the faces.
    pub(super) fn pale(&self, colors: &[ColorRef], share: u8) -> Rgb {
        mix(self.c(colors, WINDOW), self.c(colors, FACE), share)
    }

    /// The surface of the navigation: a grey apart from the contents, lighter
    /// than the face of the windows.
    pub(super) fn side(&self, colors: &[ColorRef]) -> Rgb {
        self.tuned(ColorRole::SideBar).unwrap_or_else(|| {
            let (view, line) = (self.c(colors, WINDOW), self.c(colors, SHADOW));
            if self.flat() { self.tint(colors, super::win32::BOX) } else { self.by(mix(view, line, 24), PALE, self.c(colors, FACE)) }
        })
    }

    /// An item of the navigation in 3.11 and 9x: the accent softened behind the
    /// chosen one, whose icon has it whole.
    pub(super) fn side_item(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        if state.has(State::SELECTED) {
            t.fill(r, self.tuned(ColorRole::Selection).unwrap_or_else(|| self.soft(colors)));
        } else if state.has(State::HOT) && !state.has(State::DISABLED) {
            let (side, line) = (self.side(colors), self.c(colors, SHADOW));
            t.fill(r, self.by(mix(side, line, 24), PALE_HOT, side));
            if self.few() == ScreenColors::C16 {
                outline(t, r, self.stroke(1), line);
            }
        }
        if state.has(State::FOCUSED) && !state.has(State::DISABLED) {
            let full = state.has(State::SELECTED) && self.few() == ScreenColors::C16;
            self.dots(t, r, self.c(colors, if full { HIGHLIGHT_TEXT } else { WINDOW_TEXT }));
        }
    }

    /// The line of a box of ours: black, less hard.
    fn dark_line(&self, colors: &[ColorRef]) -> Rgb {
        let dark = self.c(colors, DARK_SHADOW);
        self.by(mix(dark, self.c(colors, LIGHT), 64), dark, dark)
    }

    pub(super) fn button(&self, t: &mut dyn Target, r: Rect, kind: ButtonKind, corners: Corners, state: State, colors: &[ColorRef]) {
        let on = state.has(State::CHECKED) || state.has(State::SELECTED);
        if kind == ButtonKind::Standard {
            // a toggle button that is on stays down
            self.push(t, r, corners, state.when(on, State::PUSHED), colors);
        } else if self.flat() {
            self.kind10(t, r, kind, corners, state.when(on, State::CHECKED), colors);
        } else {
            self.kind9x(t, r, kind, state.when(on, State::CHECKED), colors);
        }
        if state.has(State::FOCUSED) && !state.has(State::DISABLED) {
            let full = kind == ButtonKind::Filled || kind == ButtonKind::Tonal && self.few() == ScreenColors::C16;
            let ink = if full { self.on_accent(colors) } else { self.c(colors, WINDOW_TEXT) };
            self.dots(t, inset(r, self.px(4)), ink);
        }
    }

    fn kind9x(&self, t: &mut dyn Target, r: Rect, kind: ButtonKind, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let s = self.stroke(1);
        let w311 = self.era == ClassicEra::W311;
        let (on, pushed, inner) = (state.has(State::CHECKED), state.has(State::PUSHED), inset(r, s));
        if state.has(State::DISABLED) {
            if kind != ButtonKind::Text {
                let (face, line) = self.off(colors);
                t.fill(r, face);
                outline(t, r, s, line);
            }
            return;
        }
        let light = if on && self.few() != ScreenColors::C16 { self.soft(colors) } else { self.light(colors) };
        if kind == ButtonKind::Elevated {
            if w311 {
                let border = self.stroke(if state.has(State::DEFAULT) { 2 } else { 1 });
                // the shade is a darker tone of the face
                self.push311(t, r, border, pushed, (light, self.shade(colors, kind, light)), colors);
            } else {
                t.fill(inner, light);
                outline(t, r, s, self.dark_line(colors));
                if pushed {
                    outline(t, inner, s, c(SHADOW));
                } else {
                    layer(t, inner, s, c(LIGHT), c(SHADOW));
                }
            }
            return;
        }
        let (face, line) = match kind {
            ButtonKind::Filled => (Some(self.accent(colors)), None),
            ButtonKind::Tonal => (Some(self.tonal(colors)), None),
            ButtonKind::Outlined => (Some(light), Some(c(SHADOW))),
            _ if on && self.few() != ScreenColors::C16 => (Some(self.soft(colors)), None),
            // lighter than the face of a window and darker than the contents
            _ if on || pushed || state.has(State::HOT) => (Some(self.by(self.tone(colors, LIGHT, 160), PALE_HOT, c(FACE))), None),
            _ => (None, None),
        };
        if let Some(face) = face {
            t.fill(r, face);
            if let Some(line) = line {
                outline(t, r, s, line);
            }
            // one that is on and has no other sign of it stays down
            if pushed || (on && (kind == ButtonKind::Tonal || self.few() == ScreenColors::C16 && kind != ButtonKind::Filled)) {
                let shade = if w311 { self.shade(colors, kind, face) } else { c(SHADOW) };
                layer(t, inner, s, shade, c(LIGHT));
            }
        }
    }

    /// The quiet line around what these systems do not have.
    pub(super) fn quiet(&self, colors: &[ColorRef]) -> Rgb {
        let line = self.c(colors, SHADOW);
        self.by(mix(self.c(colors, WINDOW), line, 176), MIDDLE, line)
    }

    /// A chip, or a segment `joined` to the one before, of 3.11 and 9x: white with
    /// a quiet line. A chip that is on has the accent softened; a segment, a grey.
    pub(super) fn choice9x(&self, t: &mut dyn Target, r: Rect, segment: bool, joined: bool, state: State, colors: &[ColorRef]) {
        let on = state.has(State::SELECTED) || state.has(State::CHECKED);
        let (off, s) = (state.has(State::DISABLED), self.stroke(1));
        let (face, line) = match () {
            () if off && on => (self.by(self.pale(colors, 110), PALE_HOT, self.c(colors, FACE)), self.off(colors).1),
            () if off => self.off(colors),
            () if on && segment => (self.by(self.pale(colors, 154), SKY, self.accent(colors)), self.quiet(colors)),
            () if on => (self.soft(colors), self.accent(colors)),
            () if state.has(State::HOT) => (self.side(colors), self.quiet(colors)),
            () => (self.c(colors, WINDOW), self.quiet(colors)),
        };
        t.fill(r, face);
        outline(t, r, s, line);
        if joined {
            // the line between two is that of the one before
            t.fill([r[0], r[1] + s, r[0] + s, r[3] - s], face);
        }
        if state.has(State::PUSHED) && !off {
            layer(t, inset(r, s), s, self.c(colors, SHADOW), self.c(colors, LIGHT));
        }
        if state.has(State::FOCUSED) && !off {
            let full = on && self.few() == ScreenColors::C16;
            self.dots(t, inset(r, self.px(3)), self.c(colors, if full { HIGHLIGHT_TEXT } else { WINDOW_TEXT }));
        }
    }

    /// A card of 3.11 and 9x: white with a quiet line, and a hard shadow under the
    /// elevated one. The filled one is grey, lighter than the windows of 9x.
    pub(super) fn card9x(&self, t: &mut dyn Target, r: Rect, kind: CardKind, state: State, colors: &[ColorRef]) {
        let chosen = state.has(State::SELECTED);
        if kind == CardKind::Elevated {
            let line = self.c(colors, SHADOW);
            let (d, shade) = (self.px(2), self.by(mix(self.ground(colors), 0, 43), line, line));
            t.fill([r[0] + d, r[3], r[2] + d, r[3] + d], shade);
            t.fill([r[2], r[1] + d, r[2] + d, r[3]], shade);
        }
        let own = self.tuned(ColorRole::Selection);
        let face = if chosen { own.unwrap_or_else(|| self.soft(colors)) } else if kind == CardKind::Filled { self.by(self.pale(colors, 142), PALE_HOT, self.c(colors, FACE)) } else { self.c(colors, WINDOW) };
        t.fill(r, face);
        outline(t, r, self.stroke(1), if chosen { self.accent(colors) } else { self.quiet(colors) });
    }

    /// The header of a column of the data grid, or of a box that opens: flat, with
    /// lines. The one of a list keeps the relief of the system.
    pub(super) fn header9x(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) -> Rgb {
        let off = state.has(State::DISABLED);
        let share = if !off && state.has(State::PUSHED) { 154 } else if !off && state.has(State::HOT) { 40 } else { 77 };
        let own = if share == 154 { self.c(colors, FACE) } else if share == 40 { PALE_HOT } else { PALE };
        let face = self.c(colors, FACE);
        t.fill(r, self.by(self.pale(colors, share), own, face));
        self.quiet(colors)
    }

    /// Our switch: a box with a line and a block that slides in it. The one of
    /// 10/11 with square corners.
    pub(super) fn switch9x(&self, t: &mut dyn Target, r: Rect, position: u16, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let (on, off) = (position >= 500, state.has(State::DISABLED));
        let (face, line, block) = match (on, off) {
            (true, false) => (self.accent(colors), self.accent(colors), self.on_accent(colors)),
            (true, true) => (c(SHADOW), c(SHADOW), c(WINDOW)),
            (false, true) => (c(WINDOW), c(SHADOW), c(SHADOW)),
            (false, false) => (c(WINDOW), self.dark_line(colors), self.by(mix(c(SHADOW), c(DARK_SHADOW), 64), c(SHADOW), c(SHADOW))),
        };
        t.fill(r, face);
        outline(t, r, self.stroke(1), line);
        t.fill(switch_block(r, 3 * self.stroke(1), position), block);
    }
}
