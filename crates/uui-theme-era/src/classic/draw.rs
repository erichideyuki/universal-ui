// SPDX-License-Identifier: MPL-2.0

//! The parts a personality asks for: the control families of `ubox-ui-era`
//! written over [`Target`], scroll bars, menus and bevels.

use uui_scene::shape::{inset, mix};
use uui_theme::{ColorRef, Edge, Part, Rect, Rgb, ScrollPart, State, Target};

use super::{Classic, ClassicEra, index::*, lit};
use crate::pixel::{layer, outline};

/// 8 by 8 checker, for the 9x scroll track.
const CHECKER: [u8; 8] = [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55];

/// A solid triangle pointing up, down, left or right, `n` rows deep.
#[derive(Clone, Copy)]
pub(super) enum Point {
    Up,
    Down,
    Left,
    Right,
}

pub(super) fn triangle(t: &mut dyn Target, cx: i32, cy: i32, n: i32, point: Point, color: Rgb) {
    for i in 0..n {
        let half = match point {
            Point::Up | Point::Left => i,
            Point::Down | Point::Right => n - 1 - i,
        };
        let at = i - n / 2;
        match point {
            Point::Up | Point::Down => t.fill([cx - half, cy + at, cx + half + 1, cy + at + 1], color),
            Point::Left | Point::Right => t.fill([cx + at, cy - half, cx + at + 1, cy + half + 1], color),
        }
    }
}

/// The dotted rectangle of the keyboard focus.
pub(super) fn dots(t: &mut dyn Target, r: Rect, color: Rgb) {
    let [x0, y0, x1, y1] = r;
    if x1 - x0 < 2 || y1 - y0 < 2 {
        return;
    }
    for side in [[x0, y0, x1, y0 + 1], [x0, y1 - 1, x1, y1], [x0, y0 + 1, x0 + 1, y1 - 1], [x1 - 1, y0 + 1, x1, y1 - 1]] {
        t.pattern(side, &CHECKER, (0, 0), color, None);
    }
}

impl Classic {
    /// The 9x two-layer bevel of `ubox-ui-era`.
    pub(super) fn bevel9x(&self, t: &mut dyn Target, r: Rect, sunken: bool, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let (a, b, cc, d) = if sunken {
            (c(SHADOW), c(LIGHT), c(DARK_SHADOW), c(FACE))
        } else {
            (c(LIGHT), c(DARK_SHADOW), c(FACE), c(SHADOW))
        };
        layer(t, r, a, b);
        layer(t, inset(r, 1), cc, d);
    }

    /// The thin one-pixel relief of tool buttons and status bars.
    pub(super) fn thin(&self, t: &mut dyn Target, r: Rect, sunken: bool, colors: &[ColorRef]) {
        let (light, shadow) = (self.c(colors, LIGHT), self.c(colors, SHADOW));
        let (a, b) = if sunken { (shadow, light) } else { (light, shadow) };
        layer(t, r, a, b);
    }

    /// Half way between the face and the shadow: hover and selection of the
    /// flat look, the lighter face of a latched button.
    pub(super) fn tone(&self, colors: &[ColorRef], with: usize, t: u8) -> Rgb {
        mix(self.c(colors, FACE), self.c(colors, with), t)
    }

    /// The hover fill of the flat look.
    pub(super) fn hover10(&self, colors: &[ColorRef]) -> Rgb {
        self.tone(colors, SHADOW, 40)
    }

    /// The push button of `ubox-ui-era`. 3.11 leaves the four corner pixels to
    /// what is behind.
    pub(super) fn push(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let disabled = state.has(State::DISABLED);
        let pushed = !disabled && state.has(State::PUSHED);
        let focused = !disabled && state.has(State::FOCUSED);
        let default = !disabled && state.has(State::DEFAULT);
        match self.era {
            ClassicEra::W311 => {
                let frame = c(WINDOW_FRAME);
                let border = if default { 2 } else { 1 };
                t.fill([x0 + 1, y0, x1 - 1, y0 + border], frame);
                t.fill([x0 + 1, y1 - border, x1 - 1, y1], frame);
                t.fill([x0, y0 + 1, x0 + border, y1 - 1], frame);
                t.fill([x1 - border, y0 + 1, x1, y1 - 1], frame);
                let [a, b, cc, d] = inset(r, border);
                let (shadow, light) = (c(SHADOW), c(LIGHT));
                t.fill([a, b, cc, d], c(FACE));
                if pushed {
                    t.fill([a, b, cc, b + 1], shadow);
                    t.fill([a, b, a + 1, d], shadow);
                } else {
                    t.fill([a, b, cc - 1, b + 1], light);
                    t.fill([a, b, a + 1, d - 1], light);
                    t.fill([a, d - 2, cc, d], shadow);
                    t.fill([cc - 2, b, cc, d], shadow);
                    t.fill([a + 1, b + 1, cc - 2, b + 2], light);
                    t.fill([a + 1, b + 1, a + 2, d - 2], light);
                }
            }
            ClassicEra::W9x => {
                t.fill(r, c(FACE));
                let mut inner = r;
                if default || focused {
                    outline(t, r, c(DARK_SHADOW));
                    inner = inset(r, 1);
                }
                if pushed {
                    outline(t, inner, c(SHADOW));
                } else {
                    self.bevel9x(t, inner, false, colors);
                }
            }
            ClassicEra::W10 => {
                let edge = if focused || default { c(HIGHLIGHT) } else { c(SHADOW) };
                let face = if pushed {
                    c(SHADOW)
                } else if state.has(State::HOT) && !disabled {
                    self.hover10(colors)
                } else {
                    c(FACE)
                };
                t.fill(r, face);
                outline(t, r, edge);
            }
        }
    }

    /// The diagonal tick of `ubox-ui-era`.
    pub(super) fn check_mark(&self, t: &mut dyn Target, r: Rect, ink: Rgb) {
        // a box is square; a smaller side keeps the tick inside another shape
        let size = (r[2] - r[0]).min(r[3] - r[1]);
        let (x0, y0) = (r[0], r[1]);
        let middle = size * 2 / 5;
        for i in 0..size - 4 {
            let x = x0 + 2 + i;
            let y = if i <= middle - 2 {
                y0 + size / 2 - 1 + i
            } else {
                y0 + size / 2 - 1 + (middle - 2) - (i - (middle - 2))
            };
            t.fill([x, y, x + 1, y + 2], ink);
        }
    }

    pub(super) fn check_box(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let size = (x1 - x0).min(y1 - y0);
        let (checked, mixed) = (state.has(State::CHECKED), state.has(State::MIXED));
        let disabled = state.has(State::DISABLED);
        let inner = if disabled || mixed || state.has(State::PUSHED) { c(FACE) } else { c(WINDOW) };
        let ink = if disabled || mixed { c(GRAY_TEXT) } else { c(WINDOW_TEXT) };
        match self.era {
            ClassicEra::W311 => {
                t.fill(r, c(WINDOW_FRAME));
                t.fill(inset(r, 1), inner);
                if checked || mixed {
                    for i in 2..size - 2 {
                        t.fill([x0 + i, y0 + i, x0 + i + 1, y0 + i + 1], ink);
                        t.fill([x0 + size - 1 - i, y0 + i, x0 + size - i, y0 + i + 1], ink);
                    }
                }
            }
            ClassicEra::W9x => {
                t.fill(r, inner);
                self.bevel9x(t, r, true, colors);
                if checked || mixed {
                    self.check_mark(t, r, ink);
                }
            }
            ClassicEra::W10 => {
                let hot = state.has(State::HOT) && !disabled;
                t.fill(r, inner);
                outline(t, r, c(if hot { HIGHLIGHT } else { SHADOW }));
                if mixed {
                    let y = y0 + size / 2;
                    t.fill([x0 + 3, y, x0 + size - 3, y + 1], c(GRAY_TEXT));
                } else if checked {
                    self.check_mark(t, r, ink);
                }
            }
        }
    }

    /// The 12 by 12 radio of `ubox-ui-era`, centred in `r`.
    pub(super) fn radio(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        const RING: [&str; 12] = [
            "....XXXX....",
            "..XX....XX..",
            ".X........X.",
            ".X........X.",
            "X..........X",
            "X..........X",
            "X..........X",
            "X..........X",
            ".X........X.",
            ".X........X.",
            "..XX....XX..",
            "....XXXX....",
        ];
        const DOT: [&str; 4] = [".XX.", "XXXX", "XXXX", ".XX."];
        let c = |i| self.c(colors, i);
        let checked = state.has(State::CHECKED);
        let disabled = state.has(State::DISABLED);
        let hot = state.has(State::HOT) && !disabled;
        let (x0, y0) = (r[0] + (r[2] - r[0] - 12) / 2, r[1] + (r[3] - r[1] - 12) / 2);
        let inner = if disabled || state.has(State::PUSHED) { c(FACE) } else { c(WINDOW) };
        for (y, row) in RING.iter().enumerate() {
            let cells = row.as_bytes();
            let first = cells.iter().position(|&b| b == b'X').unwrap_or(0);
            let last = cells.iter().rposition(|&b| b == b'X').unwrap_or(0);
            for (x, &cell) in cells.iter().enumerate().take(last + 1).skip(first) {
                let color = if cell != b'X' {
                    inner
                } else {
                    match self.era {
                        ClassicEra::W311 => c(WINDOW_FRAME),
                        ClassicEra::W9x => c(if x + y < 11 { SHADOW } else { LIGHT }),
                        ClassicEra::W10 => c(if !disabled && (checked || hot) { HIGHLIGHT } else { SHADOW }),
                    }
                };
                let (px, py) = (x0 + x as i32, y0 + y as i32);
                t.fill([px, py, px + 1, py + 1], color);
            }
        }
        if checked {
            let dot = if disabled {
                c(GRAY_TEXT)
            } else if self.flat() {
                c(HIGHLIGHT)
            } else {
                c(WINDOW_TEXT)
            };
            for (y, row) in DOT.iter().enumerate() {
                for (x, &cell) in row.as_bytes().iter().enumerate() {
                    if cell == b'X' {
                        let (px, py) = (x0 + 4 + x as i32, y0 + 4 + y as i32);
                        t.fill([px, py, px + 1, py + 1], dot);
                    }
                }
            }
        }
    }

    pub(super) fn group(&self, t: &mut dyn Target, r: Rect, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        match self.era {
            ClassicEra::W311 => outline(t, r, c(WINDOW_FRAME)),
            ClassicEra::W9x => {
                outline(t, [x0 + 1, y0 + 1, x1, y1], c(LIGHT));
                outline(t, [x0, y0, x1 - 1, y1 - 1], c(SHADOW));
            }
            ClassicEra::W10 => outline(t, r, c(SHADOW)),
        }
    }

    pub(super) fn field_frame(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        match self.era {
            ClassicEra::W311 => outline(t, r, c(WINDOW_FRAME)),
            ClassicEra::W9x => self.bevel9x(t, r, true, colors),
            ClassicEra::W10 => {
                let focused = state.has(State::FOCUSED) && !state.has(State::DISABLED);
                outline(t, r, c(if focused { HIGHLIGHT } else { SHADOW }));
            }
        }
    }

    pub(super) fn drop_button(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let face = c(FACE);
        let disabled = state.has(State::DISABLED);
        let pressed = !disabled && state.has(State::PUSHED);
        let inner = match self.era {
            ClassicEra::W311 => {
                t.fill(r, c(WINDOW_FRAME));
                let inner = inset(r, 1);
                t.fill(inner, face);
                if !pressed {
                    layer(t, inner, c(LIGHT), c(SHADOW));
                }
                inner
            }
            ClassicEra::W9x => {
                t.fill(r, face);
                if pressed {
                    outline(t, r, c(SHADOW));
                } else {
                    self.bevel9x(t, r, false, colors);
                }
                r
            }
            ClassicEra::W10 => {
                let fill = if pressed {
                    c(SHADOW)
                } else if state.has(State::HOT) && !disabled {
                    self.hover10(colors)
                } else {
                    face
                };
                t.fill(r, fill);
                outline(t, r, c(SHADOW));
                r
            }
        };
        let ink = c(if disabled { GRAY_TEXT } else { BUTTON_TEXT });
        let (cx, cy) = ((inner[0] + inner[2]) / 2, (inner[1] + inner[3]) / 2);
        for d in 0..4 {
            t.fill([cx - 3 + d, cy - 1 + d, cx + 4 - d, cy + d], ink);
        }
    }

    /// An arrow, the thumb or the track of a scroll bar. 3.11 is w311/29 T-20:
    /// one black line is shared by neighbours, drawn by the thumb and the
    /// track, so an arrow has a line only on its outer end.
    fn scroll(&self, t: &mut dyn Target, part: ScrollPart, vertical: bool, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let disabled = state.has(State::DISABLED);
        let pushed = !disabled && state.has(State::PUSHED);
        // T-19 and T-20: the 3.11 thumb does not change while held
        let arrow = matches!(part, ScrollPart::ArrowStart | ScrollPart::ArrowEnd);
        match (self.era, part) {
            (ClassicEra::W311, ScrollPart::Track) => {
                // T-16: the pressed stretch is inverted; T-21: white when disabled
                let fill = if disabled { c(LIGHT) } else { c(SCROLLBAR) };
                t.fill(r, if pushed { !fill & 0x00FF_FFFF } else { fill });
                outline(t, r, c(WINDOW_FRAME));
            }
            (ClassicEra::W311, _) => {
                let mut inner = inset(r, 1);
                if arrow {
                    // the missing line is the one the track draws
                    match (part == ScrollPart::ArrowStart, vertical) {
                        (true, true) => inner[3] = r[3],
                        (false, true) => inner[1] = r[1],
                        (true, false) => inner[2] = r[2],
                        (false, false) => inner[0] = r[0],
                    }
                }
                let frame = c(WINDOW_FRAME);
                for side in [
                    [r[0], r[1], r[2], inner[1]],
                    [r[0], inner[3], r[2], r[3]],
                    [r[0], inner[1], inner[0], inner[3]],
                    [inner[2], inner[1], r[2], inner[3]],
                ] {
                    t.fill(side, frame);
                }
                let [x0, y0, x1, y1] = inner;
                t.fill(inner, c(FACE));
                if arrow && pushed {
                    t.fill([x0, y0, x1, y0 + 1], c(SHADOW));
                    t.fill([x0, y0, x0 + 1, y1], c(SHADOW));
                } else {
                    t.fill([x0, y0, x1 - 1, y0 + 1], c(LIGHT));
                    t.fill([x0, y0, x0 + 1, y1 - 1], c(LIGHT));
                    let shadow = c(SHADOW);
                    t.fill([x1 - 1, y0, x1, y1], shadow);
                    t.fill([x1 - 2, y0 + 1, x1 - 1, y1], shadow);
                    t.fill([x0, y1 - 1, x1, y1], shadow);
                    t.fill([x0 + 1, y1 - 2, x1, y1 - 1], shadow);
                }
                if arrow {
                    let (ox, oy) = (x0 + i32::from(pushed), y0 + i32::from(pushed));
                    let start = part == ScrollPart::ArrowStart;
                    if disabled {
                        arrow311(t, ox + 1, oy + 1, start, vertical, c(LIGHT));
                        arrow311(t, ox, oy, start, vertical, c(SHADOW));
                    } else {
                        arrow311(t, ox, oy, start, vertical, c(WINDOW_FRAME));
                    }
                }
            }
            (ClassicEra::W9x, ScrollPart::Track) => {
                if pushed {
                    t.fill(r, c(DARK_SHADOW));
                } else {
                    t.pattern(r, &CHECKER, (0, 0), c(LIGHT), Some(c(SCROLLBAR)));
                }
            }
            (ClassicEra::W10, ScrollPart::Track) => {
                t.fill(r, if pushed { c(SHADOW) } else { self.hover10(colors) });
            }
            (era, _) => {
                if era == ClassicEra::W9x {
                    t.fill(r, c(FACE));
                    if arrow && pushed {
                        outline(t, r, c(SHADOW));
                    } else {
                        self.bevel9x(t, r, false, colors);
                    }
                } else {
                    let hot = !disabled && state.has(State::HOT);
                    let fill = match (arrow, pushed, hot) {
                        (_, true, _) => c(GRAY_TEXT),
                        (true, _, true) => self.tone(colors, SHADOW, 96),
                        (true, _, _) => c(FACE),
                        (false, _, true) => c(GRAY_TEXT),
                        (false, _, _) => c(SHADOW),
                    };
                    t.fill(r, fill);
                }
                if arrow {
                    let d = i32::from(pushed && era == ClassicEra::W9x);
                    let (cx, cy) = ((r[0] + r[2]) / 2 + d, (r[1] + r[3]) / 2 + d);
                    let start = part == ScrollPart::ArrowStart;
                    let point = match (vertical, start) {
                        (true, true) => Point::Up,
                        (true, false) => Point::Down,
                        (false, true) => Point::Left,
                        (false, false) => Point::Right,
                    };
                    if disabled {
                        if era == ClassicEra::W9x {
                            triangle(t, cx + 1, cy + 1, 4, point, c(LIGHT));
                        }
                        triangle(t, cx, cy, 4, point, c(GRAY_TEXT));
                    } else {
                        triangle(t, cx, cy, 4, point, c(if pushed && era == ClassicEra::W10 { LIGHT } else { BUTTON_TEXT }));
                    }
                }
            }
        }
    }

    /// Frame and background of a popup menu, and the other floating surfaces.
    pub(super) fn surface(&self, t: &mut dyn Target, r: Rect, fill: Rgb, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        match self.era {
            ClassicEra::W311 => {
                // a hard black shadow two pixels down and right, outside
                t.fill([r[0] + 2, r[3], r[2] + 2, r[3] + 2], c(WINDOW_FRAME));
                t.fill([r[2], r[1] + 2, r[2] + 2, r[3]], c(WINDOW_FRAME));
                t.fill(r, fill);
                outline(t, r, c(WINDOW_FRAME));
            }
            ClassicEra::W9x => {
                t.fill(r, fill);
                self.bevel9x(t, r, false, colors);
            }
            ClassicEra::W10 => {
                super::common::soft_shadow(t, r);
                t.fill(r, fill);
                outline(t, r, c(SHADOW));
            }
        }
    }

    pub(super) fn part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        match part {
            Part::DialogFace => t.fill(r, c(if self.era == ClassicEra::W311 { WINDOW } else { FACE })),
            Part::PushButton => self.push(t, r, state, colors),
            Part::CheckBox => self.check_box(t, r, state, colors),
            Part::RadioButton => self.radio(t, r, state, colors),
            Part::GroupBox => self.group(t, r, colors),
            Part::FieldFrame => self.field_frame(t, r, state, colors),
            Part::DropButton => self.drop_button(t, r, state, colors),
            Part::Scroll { part, vertical } => self.scroll(t, part, vertical, r, state, colors),
            Part::SizeGrip => {
                // diagonal ridges from the bottom-right corner
                for d in [3, 7, 11] {
                    for i in 0..d {
                        let (px, py) = (x1 - d + i, y1 - 1 - i);
                        t.fill([px, py, px + 1, py + 1], c(SHADOW));
                        if !self.flat() {
                            t.fill([px - 1, py, px, py + 1], c(LIGHT));
                        }
                    }
                }
            }
            Part::FocusRect => dots(t, r, c(WINDOW_TEXT)),
            Part::Edge(edge) => self.edge(t, edge, r, colors),
            Part::MenuBar => {
                let w311 = self.era == ClassicEra::W311;
                t.fill(r, c(if w311 { MENU } else { FACE }));
                if w311 {
                    t.fill([x0, y1 - 1, x1, y1], c(WINDOW_FRAME));
                }
            }
            Part::MenuItem => {
                if lit(state) {
                    t.fill(r, if self.flat() { self.tone(colors, SHADOW, 96) } else { c(HIGHLIGHT) });
                }
            }
            Part::MenuPopup => self.surface(t, r, c(MENU), colors),
            Part::MenuSeparator => {
                let y = (y0 + y1) / 2 - 1;
                match self.era {
                    ClassicEra::W311 => t.fill([x0, y, x1, y + 1], c(WINDOW_FRAME)),
                    ClassicEra::W9x => {
                        t.fill([x0, y, x1, y + 1], c(SHADOW));
                        t.fill([x0, y + 1, x1, y + 2], c(LIGHT));
                    }
                    ClassicEra::W10 => t.fill([x0, y, x1, y + 1], c(SHADOW)),
                }
            }
            Part::MenuCheck => {
                let ink = rgb_of(self, state, colors);
                let (cx, cy) = (x0 + (x1 - x0 - 7) / 2, y0 + (y1 - y0 - 7) / 2);
                for (dx, dy) in [(0, 3), (1, 4), (2, 5), (3, 4), (4, 3), (5, 2), (6, 1)] {
                    t.fill([cx + dx, cy + dy - 1, cx + dx + 1, cy + dy + 2], ink);
                }
            }
            Part::MenuArrow => triangle(t, (x0 + x1) / 2, (y0 + y1) / 2, 4, Point::Right, rgb_of(self, state, colors)),
            // WindowBorder, Caption, CaptionButton and Common are dispatched
            // before this
            _ => {}
        }
    }

    fn edge(&self, t: &mut dyn Target, edge: Edge, r: Rect, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let shadow = c(SHADOW);
        let (outer, inner) = match self.era {
            ClassicEra::W9x => ([(c(LIGHT_3D), c(DARK_SHADOW)), (shadow, c(LIGHT))], [(c(LIGHT), shadow), (c(DARK_SHADOW), c(LIGHT_3D))]),
            ClassicEra::W311 => ([(c(LIGHT), shadow), (shadow, c(LIGHT))], [(c(LIGHT), shadow), (shadow, c(LIGHT))]),
            ClassicEra::W10 => ([(shadow, shadow); 2], [(shadow, shadow); 2]),
        };
        uui_theme::draw_edge(t, r, edge, outer, inner, c(FACE));
    }
}

/// The label colour of a menu item in this state.
fn rgb_of(theme: &Classic, state: State, colors: &[ColorRef]) -> Rgb {
    uui_theme::rgb(uui_theme::Theme::label(theme, Part::MenuItem, state, colors).color)
}

/// The scroll arrows with a stem of w311/29 T-20, on the 15 by 15 interior.
fn arrow311(t: &mut dyn Target, x: i32, y: i32, start: bool, vertical: bool, color: Rgb) {
    // (line along the pointing axis, first and last across) for the start arrow
    // and for the end arrow
    const START: [(i32, i32, i32); 7] = [(4, 7, 7), (5, 6, 8), (6, 5, 9), (7, 4, 10), (8, 6, 8), (9, 6, 8), (10, 6, 8)];
    const END: [(i32, i32, i32); 7] = [(4, 6, 8), (5, 6, 8), (6, 6, 8), (7, 4, 10), (8, 5, 9), (9, 6, 8), (10, 7, 7)];
    for (along, from, to) in if start { START } else { END } {
        if vertical {
            t.fill([x + from, y + along, x + to + 1, y + along + 1], color);
        } else {
            t.fill([x + along, y + from, x + along + 1, y + to + 1], color);
        }
    }
}
