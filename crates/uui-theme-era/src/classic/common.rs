// SPDX-License-Identifier: MPL-2.0

//! The parts of the common components, built from the eras' own pieces
//! (`ORIGEM-classic.md` names the source of each drawing).

use uui_scene::shape::{Corners, arc16, centred, inset, mix, ring16, stroke_round};
use uui_scene::{fit, mid};
use uui_theme::{CardKind, ColorRef, ColorRole, Common, Corner, Effect, Place, Rect, State, Style, Target, along, turn};

use crate::pixel::card_shadow;

use super::draw::{Point, dent, layer, outline};
use super::{Classic, ClassicEra, index::*, win32};

/// `value` thousandths of `len`.
fn part_of(len: i32, value: u16) -> i32 {
    (i64::from(len.max(0)) * i64::from(value.min(1000)) / 1000) as i32
}

impl Classic {
    /// The focus mark of a part that has no focus look of its own: dots `d`
    /// inside.
    pub(super) fn focus(&self, t: &mut dyn Target, r: Rect, d: i32, state: State, colors: &[ColorRef]) {
        if !state.has(State::FOCUSED) || state.has(State::DISABLED) {
            return;
        }
        self.dots(t, inset(r, self.px(d)), self.c(colors, WINDOW_TEXT));
    }

    /// Around a button of 10/11, clear of it by one line: solid, and not the dots that
    /// 3.11 and 9x have inside (Eric, 2026-12-28).
    pub(super) fn focus_out(&self, t: &mut dyn Target, r: Rect, corners: Corners, state: State, colors: &[ColorRef]) {
        if state.has(State::FOCUSED) && !state.has(State::DISABLED) {
            let (s, d) = (self.stroke(1), 3 * self.stroke(1));
            let more = |n: i32| n.saturating_add(d);
            let around = Corners { tl: more(corners.tl), tr: more(corners.tr), bl: more(corners.bl), br: more(corners.br) };
            stroke_round(t, inset(r, -d), around, 2 * s, self.c(colors, WINDOW_TEXT), self.smooth());
        }
    }

    /// A day of the calendar, with a line of the accent around today.
    fn day(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        self.row(t, r, Corner::Row, Common::CalendarDay, state, colors);
        if state.has(State::DEFAULT) && !self.flat() {
            self.frame(t, r, Corners::NONE, self.accent(colors));
        }
    }

    /// The black-framed raised box of the 3.11 tool bar.
    fn raised311(&self, t: &mut dyn Target, r: Rect, sunken: bool, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let s = self.stroke(1);
        t.fill(r, c(FACE));
        outline(t, r, s, c(WINDOW_FRAME));
        if sunken {
            dent(t, inset(r, s), s, c(SHADOW));
        } else {
            layer(t, inset(r, s), s, c(LIGHT), c(SHADOW));
        }
    }

    /// Rows of lists and side bars.
    fn row(&self, t: &mut dyn Target, r: Rect, corner: Corner, part: Common, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let selected = state.has(State::SELECTED);
        if self.flat() {
            self.row10(t, r, corner, part, state, colors);
            self.focus(t, r, 1, state, colors);
            return;
        }
        if selected {
            t.fill(r, c(HIGHLIGHT));
        }
        if state.has(State::FOCUSED) && !state.has(State::DISABLED) {
            self.dots(t, r, c(if selected { HIGHLIGHT_TEXT } else { WINDOW_TEXT }));
        }
    }

    /// Where a progress bar fills.
    fn progress_room(&self, r: Rect) -> Rect {
        let s = self.stroke(1);
        match self.era {
            ClassicEra::W311 | ClassicEra::W10 => inset(r, s),
            // B-pb: the blocks start one pixel inside the edge
            ClassicEra::W9x => inset(r, 2 * s),
        }
    }

    fn progress(&self, t: &mut dyn Target, r: Rect, from: i32, to: i32, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let s = self.stroke(1);
        let fill = if state.has(State::DISABLED) { c(GRAY_TEXT) } else { self.accent(colors) };
        let [x0, y0, x1, y1] = self.progress_room(r);
        match self.era {
            ClassicEra::W311 => {
                t.fill(r, c(WINDOW));
                t.fill([x0 + from, y0, (x0 + to).min(x1), y1], fill);
                outline(t, r, s, c(WINDOW_FRAME));
            }
            ClassicEra::W9x => {
                t.fill(r, c(FACE));
                self.thin(t, r, true, colors);
                // B-pb: a block is two thirds of the inside, with 2 between; one
                // that is reached is drawn whole
                let (block, gap) = ((2 * (y1 - y0) / 3).max(1), self.px(2));
                let mut x = x0;
                while x < x1 && x < x0 + to {
                    if x + block > x0 + from {
                        t.fill([x, y0, (x + block).min(x1), y1], fill);
                    }
                    x += block + gap;
                }
            }
            ClassicEra::W10 => self.progress10(t, r, [x0, y0, x1, y1], (from, to), state.has(State::DISABLED), colors),
        }
    }

    /// The ring of 10/11.
    fn ring(&self, t: &mut dyn Target, r: Rect, from: i32, sweep: i32, state: State, colors: &[ColorRef]) {
        let side = (r[2] - r[0]).min(r[3] - r[1]);
        let w = (side / 8).max(self.px(2));
        let centre = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let radius = (side - w) * 8 - 8;
        let smooth = self.smooth();
        // the colours of the progress bar
        let ink = self.tint(colors, if state.has(State::DISABLED) { win32::MARK_OFF } else { win32::DONE });
        let rest = self.tint(colors, win32::TO_DO);
        ring16(t, centre.0, centre.1, radius, w * 16, rest, smooth);
        arc16(t, centre, radius, w * 16, from, sweep, ink, smooth);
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
            ClassicEra::W10 => return self.thumb10(t, r, state, colors),
        }
        if disabled {
            t.fill(inset(r, self.px(3)), c(SHADOW));
        }
        self.focus(t, r, 3, state, colors);
    }

    /// One tab: the unselected ones start two pixels lower, the selected one
    /// joins the panel.
    fn tab(&self, t: &mut dyn Target, r: Rect, place: Place, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let on = state.has(State::SELECTED);
        let [x0, y0, x1, y1] = r;
        let s = self.stroke(1);
        if self.flat() {
            self.tab10(t, r, place, state, colors);
            self.focus(t, r, 3, state, colors);
            return;
        }
        let top = if on { y0 } else { y0 + self.px(2) };
        let bottom = if on { y1 } else { y1 - s };
        t.fill([x0, top + 2 * s, x1, bottom], c(FACE));
        t.fill([x0 + 2 * s, top, x1 - 2 * s, top + 2 * s], c(FACE));
        t.fill([x0 + s, top + s, x1 - s, top + 2 * s], c(FACE));
        let (light, dark) = if self.era == ClassicEra::W311 {
            (c(WINDOW_FRAME), c(WINDOW_FRAME))
        } else {
            (c(LIGHT), c(DARK_SHADOW))
        };
        t.fill([x0 + 2 * s, top, x1 - 2 * s, top + s], light);
        t.fill([x0 + s, top + s, x0 + 2 * s, top + 2 * s], light);
        t.fill([x0, top + 2 * s, x0 + s, bottom], light);
        t.fill([x1 - 2 * s, top + s, x1 - s, top + 2 * s], dark);
        t.fill([x1 - s, top + 2 * s, x1, bottom], dark);
        t.fill([x1 - 2 * s, top + 2 * s, x1 - s, bottom], c(SHADOW));
        if self.era == ClassicEra::W311 {
            t.fill([x0 + s, top + 2 * s, x0 + 2 * s, bottom], c(LIGHT));
        }
        self.focus(t, r, 4, state, colors);
    }

    /// The box with `+` or `-` of a tree node.
    fn tree_toggle(&self, t: &mut dyn Target, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let open = state.has(State::OPEN);
        if self.flat() {
            // a closed one is lighter, until it is pointed at
            let ink = if open || state.has(State::HOT) { c(WINDOW_TEXT) } else { mix(c(WINDOW), c(WINDOW_TEXT), 150) };
            self.sign(t, r, 6, if open { Point::Down } else { Point::Right }, ink);
            return;
        }
        let s = self.stroke(1);
        // the box takes the parity of the lines of its sign, so the sign is in
        // its exact middle
        let side = (r[2] - r[0]).min(r[3] - r[1]);
        let side = fit(side - ((side - s) & 1), self.tune.scale.px16(9));
        let b = centred(r, side, side);
        t.fill(b, c(WINDOW));
        outline(t, b, s, if self.era == ClassicEra::W311 { c(WINDOW_FRAME) } else { self.line(colors) });
        let long = fit(side, self.tune.scale.px16(5));
        t.fill(centred(b, long, s), c(WINDOW_TEXT));
        if !open {
            t.fill(centred(b, s, long), c(WINDOW_TEXT));
        }
    }

    /// The field of text: the frame of `ubox-ui-era` around the window colour.
    fn field(&self, t: &mut dyn Target, part: Common, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let disabled = state.has(State::DISABLED);
        let (s, corners) = (self.stroke(1), self.corners(Corner::Field));
        self.round(t, r, corners, c(if disabled { FACE } else { WINDOW }));
        if self.flat() && !matches!(part, Common::Field { .. }) {
            self.frame(t, r, corners, self.box_edge10(state, colors));
        } else {
            self.field_frame(t, r, state, colors);
        }
        if state.has(State::ERROR) && !disabled {
            self.frame(t, r, corners, self.color(ColorRole::Error));
        } else if self.era == ClassicEra::W311 && state.has(State::FOCUSED) && !disabled {
            outline(t, inset(r, s), s, self.accent(colors));
        }
    }

    fn card(&self, t: &mut dyn Target, kind: CardKind, r: Rect, state: State, colors: &[ColorRef]) {
        if self.flat() {
            if kind == CardKind::Elevated && self.effect(Effect::Shadow) > 0 {
                card_shadow(t, r, self.corners(Corner::Card).tl, self.tune.scale);
            }
            self.card10(t, r, kind == CardKind::Filled, state, colors);
        } else {
            self.card9x(t, r, kind, state, colors);
        }
        self.focus(t, r, 3, state, colors);
    }

    pub(super) fn common(&self, t: &mut dyn Target, part: Common, r: Rect, state: State, colors: &[ColorRef]) {
        let c = |i| self.c(colors, i);
        let [x0, y0, x1, y1] = r;
        let s = self.stroke(1);
        let w311 = self.era == ClassicEra::W311;
        match part {
            part if super::tools::is_tool_part(part) => self.tool_part(t, part, r, state, colors),
            Common::Button(kind) => self.button(t, self.button_box(r), kind, self.corners(Corner::Button), state, colors),
            Common::Fab => {
                let corners = self.corners(Corner::Fab);
                self.push(t, self.button_box(r), corners, state.with(State::DEFAULT), colors);
                if self.flat() { self.focus_out(t, self.button_box(r), corners, state, colors) } else { self.focus(t, r, 5, state, colors) }
            }
            // the same buttons; the standard one is the one of text
            Common::IconButton(kind) => self.button(t, r, kind.button(), self.corners(Corner::IconButton), state, colors),
            // a group is only where its buttons are
            Common::ToolGroup | Common::CaptionGroup | Common::SegmentTrack | Common::Scrim => {}
            Common::Switch { position } if self.flat() => self.switch10(t, r, position, state, colors),
            Common::Switch { position } => self.switch9x(t, r, position, state, colors),
            Common::SliderTrack { .. } => {
                // the two layers of the groove need four lines; one more when
                // the thumb, as tall as the area, has its middle in a pixel
                let least = 4 * s + ((y1 - y0 - 4 * s) & 1);
                let h = fit(y1 - y0, self.tune.scale.px16(4)).max(least).min(y1 - y0);
                let y = mid(y0, y1, h);
                let track = [x0, y, x1, y + h];
                if self.flat() {
                    self.channel10(t, track, colors);
                } else {
                    t.fill(track, c(WINDOW));
                    if w311 {
                        outline(t, track, s, c(WINDOW_FRAME));
                    } else {
                        self.bevel9x(t, track, true, colors);
                    }
                }
            }
            Common::SliderThumb => self.slider_thumb(t, r, state, colors),
            Common::Progress { value } => {
                let room = self.progress_room(r);
                self.progress(t, r, 0, part_of(room[2] - room[0], value), state, colors);
            }
            Common::ProgressBusy { clock } => {
                // a quarter of the bar running to the end
                let room = self.progress_room(r);
                let all = room[2] - room[0];
                let len = all / 4;
                let at = along(all + len, turn(clock, 2048)) - len;
                self.progress(t, r, at.max(0), (at + len).min(all), state, colors);
            }
            Common::ProgressRing { value } if !self.flat() => self.wheel(t, r, None, value, state, colors),
            Common::ProgressRingBusy { clock } if !self.flat() => self.wheel(t, r, Some(clock), 0, state, colors),
            Common::ProgressRing { value } => self.ring(t, r, 0, part_of(256, value), state, colors),
            Common::ProgressRingBusy { clock } => self.ring(t, r, along(256, turn(clock, 2048)), 64, state, colors),
            Common::Field { .. } | Common::Combo { .. } | Common::ListFrame => self.field(t, part, r, state, colors),
            Common::Select { .. } => {
                self.select10(t, r, state, colors);
                self.focus(t, r, 3, state, colors);
            }
            Common::WindowBack { caption, border } => self.window_back(t, r, caption, border, state, colors),
            Common::CaptionButton(button, place) => self.group_button(t, button, place, r, state, colors),
            Common::TabStrip => {
                t.fill(r, c(FACE));
                // the last row covers the top line of the panel, painted before
                let joint = match self.era {
                    ClassicEra::W9x => c(LIGHT),
                    ClassicEra::W311 => self.line(colors),
                    ClassicEra::W10 => self.tint(colors, win32::HAIR),
                };
                t.fill([x0, y1 - s, x1, y1], joint);
            }
            Common::Tab(place) => self.tab(t, r, place, state, colors),
            Common::TabPanel => {
                t.fill(r, c(FACE));
                match self.era {
                    ClassicEra::W9x => self.bevel9x(t, r, false, colors),
                    ClassicEra::W311 => outline(t, r, s, self.line(colors)),
                    ClassicEra::W10 => self.boxed(t, r, Corners::NONE, self.tint(colors, win32::TAB_ON), self.tint(colors, win32::HAIR)),
                }
            }
            Common::Segment(place) if !self.flat() => self.choice9x(t, r, true, matches!(place, Place::Middle | Place::Last), state, colors),
            Common::Chip if !self.flat() => self.choice9x(t, r, false, false, state, colors),
            Common::GridRow => self.side_item(t, r, state.without(State::HOT), colors),
            Common::GridHeader(place) => {
                let line = self.header9x(t, r, state.without(State::HOT), colors);
                t.fill([x0, y1 - s, x1, y1], line);
                if !place.is_last() {
                    t.fill([x1 - s, y0, x1, y1], line);
                }
                self.focus(t, r, 3, state, colors);
            }
            Common::Segment(place) => {
                let corners = place.corners(self.px(self.corner(Corner::Segment)));
                self.latch10(t, r, corners, matches!(place, Place::Middle | Place::Last), state, colors);
                self.focus_out(t, r, self.corners(Corner::Segment), state, colors);
            }
            Common::Chip => {
                let corners = self.corners(Corner::Chip);
                self.latch10(t, r, corners, false, state, colors);
                self.focus_out(t, r, corners, state, colors);
            }
            Common::Badge if self.flat() => self.round(t, r, Corners::FULL, self.accent(colors)),
            Common::Badge => {
                // the light line keeps it apart from a chosen item, which has the same colour
                t.fill(r, self.accent(colors));
                outline(t, r, s, self.on_accent(colors));
            }
            Common::Card(kind) => self.card(t, kind, r, state, colors),
            Common::ListRow => self.row(t, r, Corner::Row, part, state, colors),
            Common::SideItem | Common::RailItem | Common::NavigationItem if self.flat() => self.row(t, r, Corner::SideItem, part, state, colors),
            Common::SideItem | Common::RailItem | Common::NavigationItem => self.side_item(t, r, state, colors),
            Common::CalendarDay => self.day(t, r, state, colors),
            Common::ColumnHeader(place) => {
                let pushed = state.has(State::PUSHED) && !state.has(State::DISABLED);
                match self.era {
                    ClassicEra::W311 => self.raised311(t, r, pushed, colors),
                    ClassicEra::W9x => {
                        t.fill(r, c(FACE));
                        self.bevel9x(t, r, pushed, colors);
                    }
                    ClassicEra::W10 => self.header10(t, r, place.is_last(), state, colors),
                }
                self.focus(t, r, 3, state, colors);
            }
            // 3.11 shares black lines: the border of the field is the line around
            // the two, so they have one on the left and one between them
            Common::SpinButton { up } if w311 => {
                let inner = [x0 + s, y0, x1, y1 - if up { s } else { 0 }];
                t.fill(r, c(WINDOW_FRAME));
                t.fill(inner, c(FACE));
                if !state.has(State::PUSHED) || state.has(State::DISABLED) {
                    layer(t, inner, s, c(LIGHT), c(SHADOW));
                }
                self.spin_arrow(t, inner, up, state, colors);
            }
            Common::SpinButton { up } => {
                if self.flat() {
                    self.spin10(t, r, state, colors);
                } else {
                    self.field_button(t, r, state, colors);
                }
                self.spin_arrow(t, r, up, state, colors);
            }
            // across the longer side
            Common::Divider => self.separator(t, r, y1 - y0 > x1 - x0, colors),
            Common::ToolBar => {
                t.fill(r, c(FACE));
                // one line at the foot: the 23 pixels of 9x hold a button of 22
                if !self.flat() {
                    t.fill([x0, y1 - s, x1, y1], self.line(colors));
                }
            }
            Common::StatusBar => {
                t.fill(r, c(FACE));
                if self.era == ClassicEra::W9x {
                    let d = self.px(2);
                    self.thin(t, [x0 + d, y0 + d, x1 - d, y1 - s], true, colors);
                } else {
                    t.fill([x0, y0, x1, y0 + s], self.line(colors));
                }
            }
            // docs/temas.md §3.3: a surface of its own, and a line
            Common::SideBar => {
                let side = self.side(colors);
                t.fill(r, side);
                let line = if self.flat() || self.tuned(ColorRole::SideBar).is_some() { mix(side, c(SHADOW), 68) } else { self.faint(colors) };
                t.fill([x1 - s, y0, x1, y1], line);
            }
            Common::NavigationBar => {
                t.fill(r, self.ground(colors));
                t.fill([x0, y0, x1, y0 + s], self.line(colors));
            }
            Common::Tooltip => {
                let corners = self.corners(Corner::Tooltip);
                if self.flat() {
                    self.cast(t, r, corners.tl, colors);
                }
                if self.flat() {
                    self.boxed(t, r, corners, self.tint(colors, win32::TIP), self.tint(colors, win32::HAIR));
                } else {
                    self.boxed(t, r, corners, c(WINDOW), c(WINDOW_FRAME));
                }
            }
            Common::Dialog { .. } => {
                if w311 {
                    // the double black line of the 3.11 dialog
                    t.fill(r, self.ground(colors));
                    outline(t, r, s, c(WINDOW_FRAME));
                    outline(t, inset(r, self.px(3)), s, c(WINDOW_FRAME));
                } else {
                    self.surface(t, r, Corner::Dialog, self.ground(colors), colors);
                }
            }
            Common::Snackbar => self.surface(t, r, Corner::Snackbar, self.ground(colors), colors),
            Common::ExpanderHeader if !self.flat() => {
                let line = self.header9x(t, r, state, colors);
                outline(t, r, s, line);
                self.focus(t, r, 3, state, colors);
            }
            Common::ExpanderBody if !self.flat() => self.boxed(t, r, Corners::NONE, c(WINDOW), self.quiet(colors)),
            Common::ExpanderHeader => {
                let corners = self.corners(Corner::Button);
                self.push(t, r, corners, state.without(State::FOCUSED).without(State::DEFAULT), colors);
                self.focus(t, r, 4, state, colors);
            }
            Common::ExpanderBody => self.boxed(t, r, Corners::NONE, self.ground(colors), self.line(colors)),
            Common::TreeToggle => self.tree_toggle(t, r, state, colors),
            Common::TaskPaneHeader => self.push(t, r, self.corners(Corner::Button), state.without(State::DEFAULT), colors),
            Common::TaskPaneBody => self.boxed(t, r, Corners::NONE, c(WINDOW), self.line(colors)),
            // only 10/11 draws it
            Common::MenuTitle => {
                if !state.has(State::DISABLED) {
                    self.menu_title10(t, r, state, colors);
                }
                self.focus(t, r, 1, state, colors);
            }
            // `draws` is false for the rest; `Common` may grow
            _ => {}
        }
    }
}
