// SPDX-License-Identifier: MPL-2.0

//! The parts of the common components, built from the eras' own pieces
//! (`ORIGEM-classic.md` names the source of each drawing).

use uui_scene::shape::{Brush, Corners, Smoothing, arc16, disc16, fill_round, inset, ring16, shadow};
use uui_theme::{ButtonKind, CardKind, ColorRef, Common, IconButtonKind, Rect, Rgb, State, Target};

use super::draw::{Point, dots, triangle};
use super::{Classic, ClassicEra, ERROR, index::*};
use crate::pixel::outline;

/// The shadow of a floating surface of the flat look.
pub(super) fn soft_shadow(t: &mut dyn Target, r: Rect) {
    shadow(t, r, 0, 8, 2, 70);
}

/// A 1 pixel line across the longer side of `r`, in its middle.
fn mid_line(r: Rect, offset: i32) -> Rect {
    if r[3] - r[1] > r[2] - r[0] {
        let x = (r[0] + r[2]) / 2 + offset - 1;
        [x, r[1], x + 1, r[3]]
    } else {
        let y = (r[1] + r[3]) / 2 + offset - 1;
        [r[0], y, r[2], y + 1]
    }
}

/// `value` thousandths of `len`.
fn part_of(len: i32, value: u16) -> i32 {
    (i64::from(len.max(0)) * i64::from(value.min(1000)) / 1000) as i32
}

impl Classic {
    /// The focus mark of a part that has no focus look of its own: dots inside
    /// (3.11 and 9x), a highlight line (10/11).
    fn focus(&self, t: &mut dyn Target, r: Rect, d: i32, state: State, colors: &[ColorRef]) {
        if !state.has(State::FOCUSED) || state.has(State::DISABLED) {
            return;
        }
        if self.flat() {
            outline(t, inset(r, d - 1), self.c(colors, HIGHLIGHT));
        } else {
            dots(t, inset(r, d), self.c(colors, WINDOW_TEXT));
        }
    }

    /// A tool button: nothing at rest on 9x and 10/11, always raised on 3.11.
    fn tool(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let disabled = state.has(State::DISABLED);
        let on = state.has(State::CHECKED) || state.has(State::SELECTED);
        let pushed = !disabled && state.has(State::PUSHED);
        let hot = !disabled && state.has(State::HOT);
        match self.era {
            ClassicEra::W311 => self.raised311(t, r, pushed || on, colors),
            ClassicEra::W9x => {
                if on {
                    // the lighter face of a latched button
                    t.fill(r, self.tone(colors, LIGHT, 128));
                }
                if pushed || on {
                    self.thin(t, r, true, colors);
                } else if hot {
                    self.thin(t, r, false, colors);
                }
            }
            ClassicEra::W10 => {
                if pushed || on {
                    t.fill(r, self.tone(colors, SHADOW, 96));
                } else if hot {
                    t.fill(r, self.hover10(colors));
                }
                if on {
                    t.fill([r[0] + 4, r[3] - 2, r[2] - 4, r[3]], c(HIGHLIGHT));
                }
            }
        }
        self.focus(t, r, 2, state, colors);
    }

    /// The black-framed raised box of the 3.11 tool bar.
    fn raised311(&self, t: &mut dyn Target, r: Rect, sunken: bool, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        t.fill(r, c(FACE));
        outline(t, r, c(WINDOW_FRAME));
        let [x0, y0, x1, y1] = inset(r, 1);
        if sunken {
            t.fill([x0, y0, x1, y0 + 1], c(SHADOW));
            t.fill([x0, y0, x0 + 1, y1], c(SHADOW));
        } else {
            t.fill([x0, y0, x1 - 1, y0 + 1], c(LIGHT));
            t.fill([x0, y0, x0 + 1, y1 - 1], c(LIGHT));
            t.fill([x0, y1 - 1, x1, y1], c(SHADOW));
            t.fill([x1 - 1, y0, x1, y1], c(SHADOW));
        }
    }

    /// A button that stays in: segments and chips.
    fn latch(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let on = state.has(State::SELECTED) || state.has(State::CHECKED);
        if self.flat() {
            self.push(t, r, state.without(State::FOCUSED), colors);
            if on {
                t.fill(inset(r, 1), self.tone(colors, LIGHT, 255));
                t.fill([r[0] + 4, r[3] - 3, r[2] - 4, r[3] - 1], self.c(colors, HIGHLIGHT));
            }
        } else {
            self.push(t, r, state.when(on, State::PUSHED).without(State::FOCUSED), colors);
            if on && self.era == ClassicEra::W9x {
                t.fill(inset(r, 2), self.tone(colors, LIGHT, 128));
            } else if on {
                t.fill(inset(r, 2), self.tone(colors, SHADOW, 96));
            }
        }
        self.focus(t, r, 3, state, colors);
    }

    /// Rows of lists and side bars.
    fn row(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let selected = state.has(State::SELECTED);
        let hot = state.has(State::HOT) && !state.has(State::DISABLED);
        if self.flat() {
            if selected {
                t.fill(r, self.tone(colors, SHADOW, 64));
                let d = (r[3] - r[1]) / 4;
                t.fill([r[0], r[1] + d, r[0] + 3, r[3] - d], c(HIGHLIGHT));
            } else if hot {
                t.fill(r, self.hover10(colors));
            }
        } else if selected {
            t.fill(r, c(HIGHLIGHT));
        }
        if state.has(State::FOCUSED) && !state.has(State::DISABLED) {
            dots(t, r, c(if selected && !self.flat() { HIGHLIGHT_TEXT } else { WINDOW_TEXT }));
        }
    }

    fn progress(&self, t: &mut dyn Target, r: Rect, from: i32, to: i32, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let fill = c(if state.has(State::DISABLED) { GRAY_TEXT } else { HIGHLIGHT });
        let [x0, y0, x1, y1] = r;
        match self.era {
            ClassicEra::W311 => {
                t.fill(r, c(WINDOW));
                t.fill([(x0 + 1 + from).min(x1 - 1), y0 + 1, (x0 + 1 + to).min(x1 - 1), y1 - 1], fill);
                outline(t, r, c(WINDOW_FRAME));
            }
            ClassicEra::W9x => {
                t.fill(r, c(FACE));
                self.thin(t, r, true, colors);
                // blocks of 8 with 2 between
                let mut x = x0 + 3;
                while x + 8 <= x1 - 3 {
                    if x + 4 >= x0 + 3 + from && x + 4 < x0 + 3 + to {
                        t.fill([x, y0 + 3, x + 8, y1 - 3], fill);
                    }
                    x += 10;
                }
            }
            ClassicEra::W10 => {
                let y = (y0 + y1) / 2;
                t.fill([x0, y, x1, y + 1], c(SHADOW));
                t.fill([x0 + from, y - 1, (x0 + to).min(x1), y + 2], fill);
            }
        }
    }

    fn ring(&self, t: &mut dyn Target, r: Rect, from: i32, sweep: i32, state: State, colors: &[ColorRef]) {
        let side = (r[2] - r[0]).min(r[3] - r[1]);
        let w = (side / 8).max(2);
        let centre = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let radius = (side - w) * 8 - 8;
        let smooth = if self.flat() { Smoothing::Smooth } else { Smoothing::Hard };
        let ink = self.c(colors, if state.has(State::DISABLED) { GRAY_TEXT } else { HIGHLIGHT });
        ring16(t, centre.0, centre.1, radius, w * 16, self.c(colors, SHADOW), smooth);
        arc16(t, centre, radius, w * 16, from, sweep, ink, smooth);
    }

    fn switch(&self, t: &mut dyn Target, r: Rect, position: u16, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let disabled = state.has(State::DISABLED);
        let on = position >= 500;
        let pill = Corners::FULL;
        let edge = if disabled { c(GRAY_TEXT) } else if on { c(HIGHLIGHT) } else { c(SHADOW) };
        let face = if on {
            edge
        } else if state.has(State::HOT) && !disabled {
            self.hover10(colors)
        } else {
            c(WINDOW)
        };
        fill_round(t, r, pill, Brush::Solid(edge), Smoothing::Smooth);
        fill_round(t, inset(r, 1), pill, Brush::Solid(face), Smoothing::Smooth);
        let h = r[3] - r[1];
        let radius = (h - 8).max(4) * 8;
        let cx = (r[0] + h / 2 + part_of(r[2] - r[0] - h, position)) * 16;
        let thumb = if on { c(HIGHLIGHT_TEXT) } else if disabled { c(GRAY_TEXT) } else { c(SHADOW) };
        disc16(t, cx, (r[1] + r[3]) * 8, radius, thumb, Smoothing::Smooth);
        if state.has(State::FOCUSED) && !disabled {
            dots(t, inset(r, 3), c(WINDOW_TEXT));
        }
    }

    fn slider_thumb(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let disabled = state.has(State::DISABLED);
        match self.era {
            ClassicEra::W311 => self.raised311(t, r, false, colors),
            ClassicEra::W9x => {
                t.fill(r, c(FACE));
                self.bevel9x(t, r, false, colors);
            }
            ClassicEra::W10 => {
                let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
                let radius = (r[2] - r[0]).min(r[3] - r[1]) * 8;
                disc16(t, cx, cy, radius, c(SHADOW), Smoothing::Smooth);
                disc16(t, cx, cy, radius - 16, c(FACE), Smoothing::Smooth);
                let inner = if state.has(State::HOT) || state.has(State::PUSHED) { radius * 7 / 10 } else { radius * 6 / 10 };
                disc16(t, cx, cy, inner, c(if disabled { GRAY_TEXT } else { HIGHLIGHT }), Smoothing::Smooth);
            }
        }
        if !self.flat() {
            if disabled {
                t.fill(inset(r, 3), c(SHADOW));
            }
            self.focus(t, r, 3, state, colors);
        } else if state.has(State::FOCUSED) && !disabled {
            outline(t, r, c(HIGHLIGHT));
        }
    }

    /// One tab: the unselected ones start two pixels lower, the selected one
    /// joins the panel.
    fn tab(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let on = state.has(State::SELECTED);
        let [x0, y0, x1, y1] = r;
        if self.flat() {
            if !on && state.has(State::HOT) && !state.has(State::DISABLED) {
                t.fill(inset(r, 2), self.hover10(colors));
            }
            if on {
                t.fill([x0 + 6, y1 - 3, x1 - 6, y1], c(HIGHLIGHT));
            }
        } else {
            let top = if on { y0 } else { y0 + 2 };
            let bottom = if on { y1 } else { y1 - 1 };
            t.fill([x0, top + 2, x1, bottom], c(FACE));
            t.fill([x0 + 2, top, x1 - 2, top + 2], c(FACE));
            t.fill([x0 + 1, top + 1, x1 - 1, top + 2], c(FACE));
            let (light, dark) = if self.era == ClassicEra::W311 {
                (c(WINDOW_FRAME), c(WINDOW_FRAME))
            } else {
                (c(LIGHT), c(DARK_SHADOW))
            };
            t.fill([x0 + 2, top, x1 - 2, top + 1], light);
            t.fill([x0 + 1, top + 1, x0 + 2, top + 2], light);
            t.fill([x0, top + 2, x0 + 1, bottom], light);
            t.fill([x1 - 2, top + 1, x1 - 1, top + 2], dark);
            t.fill([x1 - 1, top + 2, x1, bottom], dark);
            if self.era == ClassicEra::W9x {
                t.fill([x1 - 2, top + 2, x1 - 1, bottom], c(SHADOW));
            } else {
                t.fill([x0 + 1, top + 2, x0 + 2, bottom], c(LIGHT));
                t.fill([x1 - 2, top + 2, x1 - 1, bottom], c(SHADOW));
            }
        }
        self.focus(t, r, 4, state, colors);
    }

    /// The box with `+` or `-` of a tree node.
    fn tree_toggle(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let (cx, cy) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        let open = state.has(State::OPEN);
        if self.flat() {
            let ink = c(if state.has(State::HOT) { HIGHLIGHT } else { BUTTON_TEXT });
            let point = if open { Point::Down } else { Point::Right };
            triangle(t, cx, cy, 4, point, ink);
            return;
        }
        let b = [cx - 4, cy - 4, cx + 5, cy + 5];
        t.fill(b, c(WINDOW));
        outline(t, b, c(if self.era == ClassicEra::W311 { WINDOW_FRAME } else { SHADOW }));
        t.fill([cx - 2, cy, cx + 3, cy + 1], c(WINDOW_TEXT));
        if !open {
            t.fill([cx, cy - 2, cx + 1, cy + 3], c(WINDOW_TEXT));
        }
    }

    /// The field of text: the frame of `ubox-ui-era` around the window colour.
    fn field(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let disabled = state.has(State::DISABLED);
        t.fill(r, c(if disabled { FACE } else { WINDOW }));
        self.field_frame(t, r, state, colors);
        if state.has(State::ERROR) && !disabled {
            outline(t, r, ERROR);
        } else if self.era == ClassicEra::W311 && state.has(State::FOCUSED) && !disabled {
            outline(t, inset(r, 1), c(HIGHLIGHT));
        }
    }

    fn card(&self, t: &mut dyn Target, kind: CardKind, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let selected = state.has(State::SELECTED);
        // the flat look keeps the face light and marks the selection
        let fill = match (selected, self.flat()) {
            (true, false) => c(HIGHLIGHT),
            (true, true) => self.tone(colors, SHADOW, 64),
            (false, _) if self.flat() && state.has(State::HOT) => self.hover10(colors),
            _ => c(WINDOW),
        };
        match self.era {
            ClassicEra::W311 => {
                if kind == CardKind::Elevated {
                    t.fill([r[0] + 2, r[3], r[2] + 2, r[3] + 2], c(WINDOW_FRAME));
                    t.fill([r[2], r[1] + 2, r[2] + 2, r[3]], c(WINDOW_FRAME));
                }
                t.fill(r, fill);
                outline(t, r, c(WINDOW_FRAME));
            }
            ClassicEra::W9x => {
                t.fill(r, fill);
                if kind == CardKind::Elevated {
                    self.bevel9x(t, r, false, colors);
                } else {
                    self.thin(t, r, false, colors);
                    if kind == CardKind::Outlined {
                        outline(t, r, c(SHADOW));
                    }
                }
            }
            ClassicEra::W10 => {
                if kind == CardKind::Elevated {
                    soft_shadow(t, r);
                }
                t.fill(r, fill);
                outline(t, r, self.tone(colors, SHADOW, 96));
                if selected {
                    t.fill([r[0], r[1] + 8, r[0] + 3, r[3] - 8], c(HIGHLIGHT));
                }
            }
        }
        self.focus(t, r, 3, state, colors);
    }

    pub(super) fn common(&self, t: &mut dyn Target, part: Common, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let w311 = self.era == ClassicEra::W311;
        let line: Rgb = c(if w311 { WINDOW_FRAME } else { SHADOW });
        match part {
            Common::Button(ButtonKind::Text) => {
                if self.era == ClassicEra::W311 {
                    // flat at rest, so that it is not another tool button
                    if state.has(State::PUSHED) || state.has(State::HOT) {
                        self.raised311(t, r, state.has(State::PUSHED), colors);
                    }
                    self.focus(t, r, 3, state, colors);
                } else {
                    self.tool(t, r, state, colors);
                }
            }
            Common::Button(kind) => {
                let state = state.when(kind == ButtonKind::Filled, State::DEFAULT);
                self.push(t, r, state, colors);
                self.focus(t, r, 4, state, colors);
            }
            Common::Fab => {
                self.push(t, r, state.with(State::DEFAULT), colors);
                self.focus(t, r, 5, state, colors);
            }
            Common::IconButton(IconButtonKind::Standard) => self.tool(t, r, state, colors),
            Common::IconButton(kind) => {
                let on = state.has(State::CHECKED) || state.has(State::SELECTED);
                let state = state.when(on, State::PUSHED).when(kind == IconButtonKind::Filled, State::DEFAULT);
                self.push(t, r, state, colors);
                self.focus(t, r, 4, state, colors);
            }
            // a group is only where its buttons are
            Common::ToolGroup | Common::CaptionGroup | Common::SegmentTrack | Common::Scrim => {}
            Common::Switch { position } => self.switch(t, r, position, state, colors),
            Common::SliderTrack { value } => {
                let y = (y0 + y1) / 2;
                let track = [x0, y - 2, x1, y + 2];
                if self.flat() {
                    t.fill(track, c(SHADOW));
                    let fill = c(if state.has(State::DISABLED) { GRAY_TEXT } else { HIGHLIGHT });
                    t.fill([x0, y - 2, x0 + part_of(x1 - x0, value), y + 2], fill);
                } else {
                    t.fill(track, c(WINDOW));
                    if w311 {
                        outline(t, track, c(WINDOW_FRAME));
                    } else {
                        self.bevel9x(t, track, true, colors);
                    }
                }
            }
            Common::SliderThumb => self.slider_thumb(t, r, state, colors),
            Common::Progress { value } => {
                let room = if self.era == ClassicEra::W9x { x1 - x0 - 6 } else { x1 - x0 - 2 * i32::from(w311) };
                self.progress(t, r, 0, part_of(room, value), state, colors);
            }
            Common::ProgressBusy { phase } => {
                // a quarter of the bar running to the end
                let len = (x1 - x0) / 4;
                let at = (x1 - x0 + len) * i32::from(phase) / 256 - len;
                self.progress(t, r, at.max(0), (at + len).min(x1 - x0), state, colors);
            }
            Common::ProgressRing { value } => self.ring(t, r, 0, part_of(256, value), state, colors),
            Common::ProgressRingBusy { phase } => self.ring(t, r, i32::from(phase), 64, state, colors),
            Common::Field { .. } => self.field(t, r, state, colors),
            Common::WindowBack { caption, border } => self.window_back(t, r, caption, border, state, colors),
            Common::CaptionButton(button, place) => self.group_button(t, button, place, r, state, colors),
            Common::TabStrip => {
                t.fill(r, c(FACE));
                // the last row covers the top line of the panel, painted before
                let joint = match self.era {
                    ClassicEra::W311 => WINDOW_FRAME,
                    ClassicEra::W9x => LIGHT,
                    ClassicEra::W10 => SHADOW,
                };
                t.fill([x0, y1 - 1, x1, y1], c(joint));
            }
            Common::Tab => self.tab(t, r, state, colors),
            Common::TabPanel => {
                t.fill(r, c(FACE));
                match self.era {
                    ClassicEra::W311 => outline(t, r, c(WINDOW_FRAME)),
                    ClassicEra::W9x => self.bevel9x(t, r, false, colors),
                    ClassicEra::W10 => outline(t, r, c(SHADOW)),
                }
            }
            Common::Segment(_) | Common::Chip => self.latch(t, r, state, colors),
            Common::Badge => {
                let fill = c(HIGHLIGHT);
                if self.flat() {
                    fill_round(t, r, Corners::FULL, Brush::Solid(fill), Smoothing::Smooth);
                } else {
                    t.fill(r, fill);
                }
            }
            Common::Card(kind) => self.card(t, kind, r, state, colors),
            Common::ListRow => self.row(t, r, state, colors),
            Common::SideItem | Common::RailItem | Common::NavigationItem => self.row(t, r, state, colors),
            Common::CalendarDay => {
                self.row(t, r, state, colors);
                if state.has(State::DEFAULT) {
                    outline(t, r, c(HIGHLIGHT));
                }
            }
            Common::ColumnHeader => {
                let pushed = state.has(State::PUSHED) && !state.has(State::DISABLED);
                match self.era {
                    ClassicEra::W311 => self.raised311(t, r, pushed, colors),
                    ClassicEra::W9x => {
                        t.fill(r, c(FACE));
                        self.bevel9x(t, r, pushed, colors);
                    }
                    ClassicEra::W10 => {
                        let hot = state.has(State::HOT) && !state.has(State::DISABLED);
                        t.fill(r, if pushed { self.tone(colors, SHADOW, 96) } else if hot { self.hover10(colors) } else { c(WINDOW) });
                        t.fill([x1 - 1, y0, x1, y1], self.tone(colors, SHADOW, 96));
                        t.fill([x0, y1 - 1, x1, y1], c(SHADOW));
                    }
                }
                self.focus(t, r, 3, state, colors);
            }
            Common::Divider => {
                if self.era == ClassicEra::W9x {
                    t.fill(mid_line(r, 0), c(SHADOW));
                    t.fill(mid_line(r, 1), c(LIGHT));
                } else {
                    t.fill(mid_line(r, 0), line);
                }
            }
            Common::ToolBar => {
                t.fill(r, c(FACE));
                match self.era {
                    ClassicEra::W311 => t.fill([x0, y1 - 1, x1, y1], c(WINDOW_FRAME)),
                    ClassicEra::W9x => {
                        t.fill([x0, y0, x1, y0 + 1], c(LIGHT));
                        t.fill([x0, y1 - 2, x1, y1 - 1], c(SHADOW));
                        t.fill([x0, y1 - 1, x1, y1], c(LIGHT));
                    }
                    ClassicEra::W10 => {}
                }
            }
            Common::StatusBar => {
                t.fill(r, c(FACE));
                if self.era == ClassicEra::W9x {
                    self.thin(t, [x0 + 2, y0 + 2, x1 - 2, y1 - 1], true, colors);
                } else {
                    t.fill([x0, y0, x1, y0 + 1], line);
                }
            }
            // docs/temas.md §3.3: the rail takes the window colour
            Common::SideBar => t.fill(r, c(if w311 { WINDOW } else { FACE })),
            Common::NavigationBar => {
                t.fill(r, c(if w311 { WINDOW } else { FACE }));
                t.fill([x0, y0, x1, y0 + 1], line);
            }
            Common::Tooltip => {
                if self.flat() {
                    soft_shadow(t, r);
                }
                t.fill(r, c(WINDOW));
                outline(t, r, c(if self.flat() { SHADOW } else { WINDOW_FRAME }));
            }
            Common::Dialog => {
                if w311 {
                    // the double black line of the 3.11 dialog
                    t.fill(r, c(WINDOW));
                    outline(t, r, c(WINDOW_FRAME));
                    outline(t, inset(r, 3), c(WINDOW_FRAME));
                } else {
                    self.surface(t, r, c(FACE), colors);
                }
            }
            Common::Snackbar => self.surface(t, r, c(if w311 { WINDOW } else { FACE }), colors),
            Common::ExpanderHeader => {
                self.push(t, r, state.without(State::FOCUSED).without(State::DEFAULT), colors);
                self.focus(t, r, 4, state, colors);
            }
            Common::ExpanderBody => {
                t.fill(r, c(if w311 { WINDOW } else { FACE }));
                outline(t, r, line);
            }
            Common::TreeToggle => self.tree_toggle(t, r, state, colors),
            Common::TaskPaneHeader => self.push(t, r, state.without(State::DEFAULT), colors),
            Common::TaskPaneBody => {
                t.fill(r, c(WINDOW));
                outline(t, r, line);
            }
            // `draws` is false for the rest; `Common` may grow
            _ => {}
        }
    }
}
