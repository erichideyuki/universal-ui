// SPDX-License-Identifier: MPL-2.0

//! The parts of the common components, and the ink of every label.

use uui_scene::shape::{Corners, arc16, blend, centred, inset, intersect, mix, ring16};
use uui_theme::{ButtonKind, CardKind, ColorRef, Common, FieldKind, IconButtonKind, Part, Place, Rect, Rgb, ScrollPart, State, Target};

use crate::draw::Glyph;
use crate::measures::{FULL, layer};
use crate::{Flavour, Material, index};

/// Width of the slider thumb part; the bar it shows is narrower.
pub(crate) const THUMB: i32 = 12;

/// Chosen: a toggle or a selected item.
fn chosen(s: State) -> bool {
    s.has(State::SELECTED) || s.has(State::CHECKED)
}

/// Part of `r` from `a` to `b`, in pixels from its left.
fn span(r: Rect, a: i32, b: i32) -> Rect {
    let w = r[2] - r[0];
    [r[0] + a.clamp(0, w), r[1], r[0] + b.clamp(0, w), r[3]]
}

impl Material {
    /// Colour of the label or icon on a part, as `0x00RRGGBB`. It follows
    /// what `draw` paints for the same state.
    pub(crate) fn ink(&self, part: Part, s: State, colors: &[ColorRef]) -> Rgb {
        let c = self.c;
        let selected = chosen(s);
        let hovered_close = |b| b == uui_theme::CaptionButton::Close && (s.has(State::HOT) || s.has(State::PUSHED));
        let ink = match part {
            Part::PushButton => return self.ink(Part::Common(Common::Button(if s.has(State::DEFAULT) { ButtonKind::Filled } else { ButtonKind::Outlined })), s, colors),
            Part::CaptionButton(b) | Part::Common(Common::CaptionButton(b, _)) => {
                if hovered_close(b) { c.on_error } else { self.caption_ink(s, colors) }
            }
            Part::Caption | Part::Common(Common::WindowBack { .. }) => return self.caption_ink(s, colors),
            Part::MenuItem | Part::MenuCheck | Part::MenuArrow => {
                if !(s.has(State::CHECKED) || s.has(State::OPEN)) {
                    c.on_surface
                } else if self.flavour() == Flavour::Reference {
                    c.primary
                } else {
                    c.on_secondary_container
                }
            }
            Part::DropButton | Part::Scroll { part: ScrollPart::ArrowStart | ScrollPart::ArrowEnd, .. } => c.on_surface_variant,
            Part::Common(common) => match common {
                Common::Button(kind) => match kind {
                    _ if selected => c.on_secondary_container,
                    ButtonKind::Filled => c.on_primary,
                    ButtonKind::Tonal => c.on_secondary_container,
                    _ => c.primary,
                },
                Common::IconButton(kind) => match kind {
                    IconButtonKind::Filled => c.on_primary,
                    IconButtonKind::Tonal => c.on_secondary_container,
                    _ if selected => c.on_secondary_container,
                    _ => c.on_surface_variant,
                },
                Common::Fab => if self.flavour() == Flavour::Reference { c.on_primary_container } else { c.on_primary },
                Common::Segment(_) | Common::ListRow | Common::Card(_) => if selected { c.on_secondary_container } else { c.on_surface },
                Common::Chip => if selected { c.on_secondary_container } else { c.on_surface_variant },
                Common::SideItem => if selected { c.on_secondary_container } else { c.on_surface_variant },
                Common::RailItem | Common::NavigationItem => match (selected, self.flavour()) {
                    // the reference pill covers only the icon; the label is below it
                    (true, Flavour::Reference) => c.on_surface,
                    (true, _) => c.on_secondary_container,
                    _ => c.on_surface_variant,
                },
                Common::Tab => if selected { c.primary } else { c.on_surface_variant },
                Common::CalendarDay => if selected { c.on_primary } else if s.has(State::DEFAULT) { c.primary } else { c.on_surface },
                Common::Badge => c.on_error,
                Common::Tooltip | Common::Snackbar => c.surface,
                Common::ColumnHeader | Common::StatusBar | Common::TreeToggle | Common::BreadcrumbSegment | Common::NavButton => c.on_surface_variant,
                _ => c.on_surface,
            },
            _ => c.on_surface,
        };
        self.dim(ink, s)
    }

    pub(crate) fn button(&self, t: &mut dyn Target, kind: ButtonKind, r: Rect, s: State) {
        let (m, c) = (self.m, self.c);
        let radius = m.r.btn;
        let shape = Corners::all(radius);
        let off = s.has(State::DISABLED);
        let selected = chosen(s);
        let face = match kind {
            _ if selected => Some(c.secondary_container),
            ButtonKind::Filled => Some(c.primary),
            ButtonKind::Tonal => Some(c.secondary_container),
            ButtonKind::Elevated => Some(c.surface_low),
            ButtonKind::Outlined | ButtonKind::Text => None,
        };
        match face {
            Some(_) if off => blend_box(self, t, r, shape),
            Some(face) if kind == ButtonKind::Elevated && !selected => self.surface(t, r, radius, face, 1),
            Some(face) => self.fill(t, r, radius, face),
            None => {}
        }
        if kind == ButtonKind::Outlined && !selected {
            let default = s.has(State::DEFAULT) && !off;
            let line = if off { mix(c.surface, c.on_surface, layer::DISABLED_BOX) } else if default { c.primary } else { c.outline };
            self.stroke(t, r, radius, if default { 2 } else { 1 }, line);
        }
        let ink = self.ink(Part::Common(Common::Button(kind)), s, &[]);
        self.state_layer(t, r, shape, ink, s);
        // on a filled face the ring is inside, in the colour that reads there
        if kind == ButtonKind::Filled && !selected {
            self.focus(t, r, radius, c.on_primary, s, 2);
        } else {
            self.focus(t, r, radius, c.primary, s, 0);
        }
    }

    pub(crate) fn check_box(&self, t: &mut dyn Target, r: Rect, s: State) {
        let c = self.c;
        let side = (r[2] - r[0]).min(r[3] - r[1]);
        let focused = s.has(State::FOCUSED) && !s.has(State::DISABLED);
        // the focus ring takes the outer two pixels
        let gap = if focused { 3 } else { 0 };
        let b = centred(r, side - 2 * gap, side - 2 * gap);
        let on = s.has(State::CHECKED) || s.has(State::MIXED);
        let fill = self.dim(if s.has(State::ERROR) { c.error } else { c.primary }, s);
        if on {
            self.fill(t, b, 2, fill);
            self.state_layer(t, b, Corners::all(2), c.on_primary, s);
            let glyph = if s.has(State::MIXED) { Glyph::Dash } else { Glyph::Check };
            self.glyph(t, glyph, b, b[2] - b[0], c.on_primary);
        } else {
            self.state_layer(t, b, Corners::all(2), c.primary, s);
            let line = if s.has(State::ERROR) { c.error } else { c.on_surface_variant };
            self.stroke(t, b, 2, 2, self.dim(line, s));
        }
        self.focus(t, r, 4, c.primary, s, 0);
    }

    pub(crate) fn radio(&self, t: &mut dyn Target, r: Rect, s: State) {
        let c = self.c;
        let side = (r[2] - r[0]).min(r[3] - r[1]);
        let focused = s.has(State::FOCUSED) && !s.has(State::DISABLED);
        let gap = if focused { 3 } else { 0 };
        let b = centred(r, side - 2 * gap, side - 2 * gap);
        let on = s.has(State::CHECKED);
        let line = self.dim(if on { c.primary } else { c.on_surface_variant }, s);
        self.state_layer(t, b, Corners::FULL, c.primary, s);
        self.stroke(t, b, FULL, 2, line);
        if on {
            let dot = (b[2] - b[0]) / 2;
            self.fill(t, centred(b, dot, dot), FULL, line);
        }
        self.focus(t, r, FULL, c.primary, s, 0);
    }

    fn switch(&self, t: &mut dyn Target, position: u16, r: Rect, s: State) {
        let (m, c) = (self.m, self.c);
        let off_state = s.has(State::DISABLED);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let pos = i32::from(position.min(1000));
        let on = pos >= 500;
        let radius = m.r.sw;
        if on {
            let track = if off_state { mix(c.surface, c.on_surface, layer::DISABLED_BOX) } else { c.primary };
            self.fill(t, r, radius, track);
        } else {
            self.fill(t, r, radius, self.dim_box(c.surface_highest, s));
            self.stroke(t, r, radius, 2, self.dim(c.outline, s));
        }
        // the handle grows as it travels: h/2 off, 3h/4 on, more when held
        let (small, big) = if self.flavour() == Flavour::Reference { (h / 2, h * 3 / 4) } else { (h - 10, h - 6) };
        let size = if s.has(State::PUSHED) && !off_state { h - 4 } else { small + (big - small) * pos / 1000 };
        let centre = r[0] + h / 2 + (w - h) * pos / 1000;
        let handle = [centre - size / 2, r[1] + (h - size) / 2, centre - size / 2 + size, r[1] + (h - size) / 2 + size];
        let color = match (on, off_state) {
            (true, true) => c.surface,
            (false, true) => self.disabled_ink(),
            (true, false) => c.on_primary,
            (false, false) if s.has(State::HOT) => c.on_surface_variant,
            (false, false) => c.outline,
        };
        let knob = if radius == FULL { FULL } else { (radius - (h - size) / 2).max(2) };
        self.fill(t, handle, knob, color);
        self.focus(t, r, radius, if on { c.on_primary } else { c.primary }, s, if on { 2 } else { 0 });
    }

    fn dim_box(&self, color: Rgb, s: State) -> Rgb {
        if s.has(State::DISABLED) { mix(self.c.surface, self.c.on_surface, layer::DISABLED_BOX) } else { color }
    }

    fn slider_track(&self, t: &mut dyn Target, value: u16, r: Rect, s: State) {
        let (m, c) = (self.m, self.c);
        let w = r[2] - r[0];
        // where the thumb's centre is: it travels inside the track
        let at = THUMB / 2 + (w - THUMB) * i32::from(value.min(1000)) / 1000;
        let h = m.track.min(r[3] - r[1]);
        let bar = centred(r, w, h);
        let active = self.dim(c.primary, s);
        let rest = if s.has(State::DISABLED) { mix(c.surface, c.on_surface, layer::DISABLED_BOX) } else { c.secondary_container };
        if self.flavour() == Flavour::Reference {
            // a gap around the thumb, small corners next to it
            let gap = THUMB / 2 + 2;
            let done = span(bar, 0, at - gap);
            if done[2] > done[0] {
                self.fill_corners(t, done, Corners { tl: h / 2, bl: h / 2, tr: 2, br: 2 }, active);
            }
            let todo = span(bar, at + gap, w);
            if todo[2] > todo[0] {
                self.fill_corners(t, todo, Corners { tl: 2, bl: 2, tr: h / 2, br: h / 2 }, rest);
            }
        } else {
            self.fill(t, bar, h / 2, rest);
            self.fill(t, span(bar, 0, at), h / 2, active);
        }
    }

    fn slider_thumb(&self, t: &mut dyn Target, r: Rect, s: State) {
        let c = self.c;
        let width = if self.flavour() == Flavour::Reference { 4 } else { 6 };
        let focused = s.has(State::FOCUSED) && !s.has(State::DISABLED);
        let inner = if focused { 4 } else { 0 };
        let bar = centred(r, width, r[3] - r[1] - 2 * inner);
        let color = if s.has(State::PUSHED) || s.has(State::HOT) { mix(c.primary, c.on_surface, 50) } else { c.primary };
        self.fill(t, bar, 2, self.dim(color, s));
        self.focus(t, r, FULL, c.primary, s, 0);
    }

    fn progress(&self, t: &mut dyn Target, r: Rect, from: i32, to: i32) {
        let c = self.c;
        let radius = (r[3] - r[1]) / 2;
        self.fill(t, r, radius, c.secondary_container);
        let done = span(r, from, to);
        if done[2] > done[0] {
            self.fill(t, done, radius, c.primary);
        }
    }

    /// A ring from `from`, `sweep` long, in 1/256 of a turn.
    fn progress_ring(&self, t: &mut dyn Target, r: Rect, from: i32, sweep: i32) {
        let c = self.c;
        let d = (r[2] - r[0]).min(r[3] - r[1]);
        let width = (d / 10).max(2) * 16;
        let centre = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let radius = d * 8 - width / 2 - 8;
        ring16(t, centre.0, centre.1, radius, width, c.secondary_container, self.smoothing());
        if sweep > 0 {
            arc16(t, centre, radius, width, from, sweep, c.primary, self.smoothing());
        }
    }

    fn field(&self, t: &mut dyn Target, kind: FieldKind, notch: Option<(i16, i16)>, r: Rect, s: State) {
        let (m, c) = (self.m, self.c);
        match kind {
            FieldKind::Filled => {
                let shape = if self.flavour() == Flavour::Reference { Corners::top(m.r.field) } else { Corners::all(m.r.field) };
                let rest = c.on_surface_variant;
                let (line, width) = self.field_line(s, rest);
                let back = self.dim_box(c.surface_highest, s);
                // the line under the field follows the curve of its corners
                self.fill_corners(t, r, shape, line);
                self.fill_corners(t, [r[0], r[1], r[2], r[3] - width], shape, back);
                self.state_layer(t, r, shape, c.on_surface, s.without(State::PUSHED));
            }
            FieldKind::Outlined => {
                let (line, width) = self.field_line(s, c.outline);
                match notch {
                    Some((start, w)) if w > 0 => {
                        // the border is drawn around the gap in three clips
                        let (from, to) = (r[0] + i32::from(start), r[0] + i32::from(start) + i32::from(w));
                        let old = t.clip();
                        for part in [[r[0], r[1], from, r[1] + width], [to, r[1], r[2], r[1] + width], [r[0], r[1] + width, r[2], r[3]]] {
                            let clip = intersect(old, part);
                            if clip[2] > clip[0] && clip[3] > clip[1] {
                                t.set_clip(clip);
                                self.stroke(t, r, m.r.field, width, line);
                            }
                        }
                        t.set_clip(old);
                    }
                    _ => self.stroke(t, r, m.r.field, width, line),
                }
            }
            FieldKind::Search => {
                self.fill(t, r, m.r.search, self.dim_box(c.surface_high, s));
                self.state_layer(t, r, Corners::all(m.r.search), c.on_surface, s.without(State::PUSHED));
                if s.has(State::ERROR) {
                    self.stroke(t, r, m.r.search, 1, c.error);
                }
                self.focus(t, r, m.r.search, c.primary, s, 0);
            }
        }
    }

    /// A row-like item: the chosen fill, the state layer and the focus ring.
    fn item(&self, t: &mut dyn Target, r: Rect, radius: i32, s: State) {
        let c = self.c;
        let shape = Corners::all(radius);
        let selected = chosen(s);
        if selected {
            if s.has(State::DISABLED) {
                blend_box(self, t, r, shape);
            } else {
                self.fill(t, r, radius, c.secondary_container);
            }
        }
        self.state_layer(t, r, shape, if selected { c.on_secondary_container } else { c.on_surface }, s);
        self.focus(t, r, radius, c.primary, s, 0);
    }

    fn segment(&self, t: &mut dyn Target, place: Place, r: Rect, s: State) {
        let (m, c) = (self.m, self.c);
        let radius = m.r.btn.min((r[3] - r[1]) / 2);
        let shape = place.corners(radius);
        let off = s.has(State::DISABLED);
        if chosen(s) {
            if off {
                blend_box(self, t, r, shape);
            } else {
                self.fill_corners(t, r, shape, c.secondary_container);
            }
        }
        self.state_layer(t, r, shape, c.on_surface, s);
        let line = if off { mix(c.surface, c.on_surface, layer::DISABLED_BOX) } else { c.outline };
        // each segment draws its right border; the left one of the next is
        // outside its rectangle and clipped away
        let old = t.clip();
        t.set_clip(intersect(old, r));
        let left = i32::from(matches!(place, Place::Middle | Place::Last));
        uui_scene::shape::stroke_round(t, [r[0] - left, r[1], r[2], r[3]], shape, 1, line, self.smoothing());
        t.set_clip(old);
        if s.has(State::FOCUSED) && !off {
            uui_scene::shape::stroke_round(t, inset(r, 2), shape.inner(2), 2, c.primary, self.smoothing());
        }
    }

    pub(crate) fn common(&self, t: &mut dyn Target, part: Common, r: Rect, s: State, colors: &[ColorRef]) {
        let (m, c) = (self.m, self.c);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let bottom_line = |t: &mut dyn Target| t.fill([r[0], r[3] - 1, r[2], r[3]], c.outline_variant);
        let top_line = |t: &mut dyn Target| t.fill([r[0], r[1], r[2], r[1] + 1], c.outline_variant);
        match part {
            Common::Button(kind) => self.button(t, kind, r, s),
            Common::IconButton(kind) => {
                let radius = m.r.ibtn;
                let shape = Corners::all(radius);
                let face = match kind {
                    IconButtonKind::Filled => Some(c.primary),
                    IconButtonKind::Tonal => Some(c.secondary_container),
                    _ if chosen(s) => Some(c.secondary_container),
                    _ => None,
                };
                match face {
                    Some(_) if s.has(State::DISABLED) => blend_box(self, t, r, shape),
                    Some(face) => self.fill(t, r, radius, face),
                    None => {}
                }
                if kind == IconButtonKind::Outlined {
                    self.stroke(t, r, radius, 1, self.dim_box(c.outline, s));
                }
                let ink = self.ink(Part::Common(part), s, colors);
                self.state_layer(t, r, shape, ink, s);
                let filled = kind == IconButtonKind::Filled;
                self.focus(t, r, radius, if filled { c.on_primary } else { c.primary }, s, if filled { 2 } else { 0 });
            }
            Common::Fab => {
                let face = if self.flavour() == Flavour::Reference { c.primary_container } else { c.primary };
                if s.has(State::DISABLED) {
                    blend_box(self, t, r, Corners::all(m.r.fab));
                } else {
                    self.elevate(t, r, m.r.fab, 3);
                    self.fill(t, r, m.r.fab, face);
                }
                let ink = self.ink(Part::Common(part), s, colors);
                self.state_layer(t, r, Corners::all(m.r.fab), ink, s);
                self.focus(t, r, m.r.fab, ink, s, 2);
            }
            Common::ToolGroup => self.fill(t, r, m.r.ibtn, c.surface_high),
            Common::Switch { position } => self.switch(t, position, r, s),
            Common::SliderTrack { value } => self.slider_track(t, value, r, s),
            Common::SliderThumb => self.slider_thumb(t, r, s),
            Common::Progress { value } => self.progress(t, r, 0, w * i32::from(value.min(1000)) / 1000),
            Common::ProgressBusy { phase } => {
                let len = w * 2 / 5;
                let start = (w + len) * i32::from(phase) / 256 - len;
                self.progress(t, r, start, start + len);
            }
            Common::ProgressRing { value } => self.progress_ring(t, r, 0, 256 * i32::from(value.min(1000)) / 1000),
            Common::ProgressRingBusy { phase } => {
                // the arc breathes between a quarter and three quarters
                let p = i32::from(phase);
                self.progress_ring(t, r, p, 64 + (128 - (p - 128).abs()));
            }
            Common::Field { kind, notch } => self.field(t, kind, notch, r, s),
            Common::WindowBack { caption, border } => {
                let back = self.caption_back(s, colors);
                let border = border.max(0);
                let band = (border + caption).min(h);
                t.fill([r[0], r[1], r[2], r[1] + band], back);
                if border > 0 {
                    t.fill([r[0], r[1] + band, r[0] + border, r[3]], back);
                    t.fill([r[2] - border, r[1] + band, r[2], r[3]], back);
                    t.fill([r[0] + border, r[3] - border, r[2] - border, r[3]], back);
                    self.stroke(t, r, 0, 1, if s.has(State::ACTIVE) { c.outline } else { c.outline_variant });
                }
            }
            // the buttons sit on the band itself
            Common::CaptionGroup | Common::SegmentTrack => {}
            Common::CaptionButton(button, _) => self.caption_button(t, button, r, s, colors),
            Common::TabStrip => bottom_line(t),
            Common::Tab => {
                let shape = Corners::top(m.r.bar);
                self.state_layer(t, r, shape, if chosen(s) { c.primary } else { c.on_surface }, s);
                if chosen(s) {
                    let bar = [r[0] + 8.min(w / 4), r[3] - 3, r[2] - 8.min(w / 4), r[3]];
                    let radius = if self.flavour() == Flavour::Reference { 3 } else { 0 };
                    self.fill_corners(t, bar, Corners::top(radius), self.dim(c.primary, s));
                }
                self.focus(t, r, m.r.bar, c.primary, s, 1);
            }
            Common::TabPanel => t.fill(r, c.surface),
            Common::Segment(place) => self.segment(t, place, r, s),
            Common::Chip => {
                let shape = Corners::all(m.r.chip);
                let off = s.has(State::DISABLED);
                if chosen(s) {
                    if off {
                        blend_box(self, t, r, shape);
                    } else {
                        self.fill(t, r, m.r.chip, c.secondary_container);
                    }
                } else {
                    let line = if off { mix(c.surface, c.on_surface, layer::DISABLED_BOX) } else { c.outline };
                    self.stroke(t, r, m.r.chip, 1, line);
                }
                self.state_layer(t, r, shape, c.on_surface_variant, s);
                self.focus(t, r, m.r.chip, c.primary, s, 0);
            }
            Common::Badge => self.fill(t, r, FULL, c.error),
            Common::Card(kind) => {
                let radius = m.r.card;
                let selected = chosen(s);
                let face = if selected { c.secondary_container } else if kind == CardKind::Elevated { c.surface_low } else { c.surface };
                match kind {
                    CardKind::Elevated => self.surface(t, r, radius, face, 1),
                    CardKind::Filled => self.fill(t, r, radius, face),
                    CardKind::Outlined => {
                        self.fill(t, r, radius, face);
                        self.stroke(t, r, radius, 1, c.outline_variant);
                    }
                }
                self.state_layer(t, r, Corners::all(radius), c.on_surface, s);
                self.focus(t, r, radius, c.primary, s, 0);
            }
            Common::ListRow => self.item(t, r, m.r.list, s),
            Common::ColumnHeader => {
                t.fill(r, c.surface);
                self.state_layer(t, r, Corners::NONE, c.on_surface, s);
                bottom_line(t);
                t.fill([r[2] - 1, r[1] + h / 4, r[2], r[3] - h / 4], c.outline_variant);
                self.focus(t, r, 0, c.primary, s, 0);
            }
            Common::Divider => {
                if w >= h {
                    let y = r[1] + (h - 1) / 2;
                    t.fill([r[0], y, r[2], y + 1], c.outline_variant);
                } else {
                    let x = r[0] + (w - 1) / 2;
                    t.fill([x, r[1], x + 1, r[3]], c.outline_variant);
                }
            }
            Common::ToolBar | Common::CommandBar => t.fill(r, c.surface_low),
            Common::StatusBar => {
                t.fill(r, c.surface_low);
                top_line(t);
            }
            Common::SideBar | Common::TaskPane => t.fill(r, c.surface_low),
            Common::SideItem => self.item(t, r, m.r.rail_open, s),
            Common::RailItem | Common::NavigationItem => {
                if self.flavour() == Flavour::Reference {
                    // a pill around the icon; the label goes below it
                    let pw = 56.min(w);
                    let x = r[0] + (w - pw) / 2;
                    let y = r[1] + 4.min(h / 8);
                    self.item(t, [x, y, x + pw, (y + 32).min(r[3])], FULL, s);
                } else {
                    self.item(t, r, m.r.rail_item, s);
                }
            }
            Common::NavigationBar => {
                t.fill(r, c.surface_low);
                top_line(t);
            }
            // inverse surface, so that it stands out in light and dark
            Common::Tooltip => {
                self.elevate(t, r, m.r.bar, 2);
                self.fill(t, r, m.r.bar, c.on_surface);
            }
            Common::Snackbar => {
                self.elevate(t, r, m.r.bar, 3);
                self.fill(t, r, m.r.bar, c.on_surface);
            }
            Common::Dialog => self.surface(t, r, m.dialog_radius, c.surface_high, 3),
            Common::Scrim => blend(t, r, 0, layer::SCRIM),
            Common::ExpanderHeader => {
                t.fill(r, c.surface);
                self.state_layer(t, r, Corners::NONE, c.on_surface, s);
                if !s.has(State::OPEN) {
                    bottom_line(t);
                }
                self.focus(t, r, 0, c.primary, s, 0);
            }
            Common::ExpanderBody => {
                t.fill(r, c.surface);
                bottom_line(t);
            }
            Common::TreeToggle => {
                self.state_layer(t, r, Corners::FULL, c.on_surface, s);
                let glyph = if s.has(State::OPEN) { Glyph::Down } else { Glyph::Right };
                self.glyph(t, glyph, r, m.sicon, self.ink(Part::Common(part), s, colors));
                self.focus(t, r, FULL, c.primary, s, 0);
            }
            Common::CalendarDay => {
                let radius = m.r.ibtn;
                if chosen(s) {
                    self.fill(t, r, radius, self.dim(c.primary, s));
                } else if s.has(State::DEFAULT) {
                    self.stroke(t, r, radius, 1, self.dim(c.primary, s));
                }
                self.state_layer(t, r, Corners::all(radius), if chosen(s) { c.on_primary } else { c.on_surface }, s);
                self.focus(t, r, radius, if chosen(s) { c.on_primary } else { c.primary }, s, if chosen(s) { 2 } else { 0 });
            }
            Common::TaskPaneHeader => {
                self.item(t, r, m.r.rail_item, s);
            }
            Common::TaskPaneBody => self.fill(t, r, m.r.card, c.surface),
            Common::NavButton => {
                self.state_layer(t, r, Corners::FULL, c.on_surface, s);
                self.focus(t, r, FULL, c.primary, s, 0);
            }
            Common::Breadcrumb => {
                self.fill(t, r, m.r.search, c.surface_high);
                self.focus(t, r, m.r.search, c.primary, s, 0);
            }
            Common::BreadcrumbSegment => self.item(t, r, m.r.ibtn, s),
            // `Common` may grow: leave a visible outline until it is designed
            _ => self.stroke(t, r, m.r.bar, 1, self.system(colors, index::BTNSHADOW)),
        }
    }
}

/// The container of a disabled filled control.
fn blend_box(theme: &Material, t: &mut dyn Target, r: Rect, shape: Corners) {
    uui_scene::shape::blend_round(t, r, shape, theme.c.on_surface, layer::DISABLED_BOX, theme.smoothing());
}
