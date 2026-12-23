// SPDX-License-Identifier: MPL-2.0

//! The parts of the common components, and the ink of every label.

use uui_scene::shape::{Corners, arc16, blend, centred, disc16, intersect, mix, ring16};
use uui_scene::{fit, mid};
use uui_theme::{
    ButtonKind, CardKind, ColorRef, Common, FieldKind, IconButtonKind, Ink, Part, Place, Rect, Rgb, ScrollPart, State, Style, Target, TextRole,
};

use crate::draw::Glyph;
use crate::ripple::Layer;
use crate::tokens::T;
use crate::{WINDOW_RADIUS, Material, index};

/// Chosen: a toggle or a selected item.
fn chosen(s: State) -> bool {
    s.has(State::SELECTED) || s.has(State::CHECKED)
}

/// Colours of a button: container, if any, content, and opacity of the container when disabled.
type Look = (Option<T>, T, T);

fn button_look(kind: ButtonKind, on: bool) -> Look {
    match (kind, on) {
        (ButtonKind::Filled, false) => (Some(T::FilledFace), T::FilledInk, T::FilledOff),
        (ButtonKind::Filled, true) => (Some(T::FilledOnFace), T::FilledOnInk, T::FilledOff),
        (ButtonKind::Tonal, false) => (Some(T::TonalFace), T::TonalInk, T::TonalOff),
        (ButtonKind::Tonal, true) => (Some(T::TonalOnFace), T::TonalOnInk, T::TonalOff),
        (ButtonKind::Elevated, false) => (Some(T::ElevatedFace), T::ElevatedInk, T::ElevatedOff),
        (ButtonKind::Elevated, true) => (Some(T::ElevatedOnFace), T::ElevatedOnInk, T::ElevatedOff),
        (ButtonKind::Outlined, false) => (None, T::OutlinedInk, T::OutlinedOff),
        (ButtonKind::Outlined, true) => (Some(T::OutlinedOnFace), T::OutlinedOnInk, T::OutlinedOff),
        (ButtonKind::Text, false) => (None, T::TextInk, T::TonalOff),
        // Material has no chosen text button: it is a tonal one
        (ButtonKind::Text, true) => (Some(T::TonalFace), T::TonalInk, T::TonalOff),
    }
}

fn icon_look(kind: IconButtonKind, on: bool) -> Look {
    match (kind, on) {
        (IconButtonKind::Standard, false) => (None, T::IconInk, T::IconTonalOff),
        (IconButtonKind::Standard, true) => (None, T::IconOnInk, T::IconTonalOff),
        (IconButtonKind::Filled, false) => (Some(T::IconFilledFace), T::IconFilledInk, T::IconFilledOff),
        (IconButtonKind::Filled, true) => (Some(T::IconFilledOnFace), T::IconFilledOnInk, T::IconFilledOff),
        (IconButtonKind::Tonal, false) => (Some(T::IconTonalFace), T::IconTonalInk, T::IconTonalOff),
        (IconButtonKind::Tonal, true) => (Some(T::IconTonalOnFace), T::IconTonalOnInk, T::IconTonalOff),
        (IconButtonKind::Outlined, false) => (None, T::IconOutlinedInk, T::IconOutlinedOff),
        (IconButtonKind::Outlined, true) => (Some(T::IconOutlinedOnFace), T::IconOutlinedOnInk, T::IconOutlinedOff),
    }
}

/// An item of a list, a bar or a row of items: container when chosen, content, and content when chosen.
struct Item {
    shape: Corners,
    on_face: T,
}

impl Material {
    /// Colour of the label or icon on a part, as `0x00RRGGBB`. It follows
    /// what `draw` paints for the same state.
    pub(crate) fn ink(&self, part: Part, s: State, colors: &[ColorRef]) -> Rgb {
        let on = chosen(s);
        let pick = |rest: T, selected: T| if on { selected } else { rest };
        let token = match part {
            Part::PushButton => button_look(if s.has(State::DEFAULT) { ButtonKind::Filled } else { ButtonKind::Outlined }, on).1,
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => return self.dim(self.caption_ink(s, colors), s),
            Part::Caption | Part::Common(Common::WindowBack { .. }) => return self.caption_ink(s, colors),
            Part::MenuItem | Part::MenuCheck | Part::MenuArrow => if s.has(State::CHECKED) && part == Part::MenuItem || s.has(State::OPEN) { T::MenuOnInk } else { T::MenuInk },
            Part::DropButton | Part::Scroll { part: ScrollPart::ArrowStart | ScrollPart::ArrowEnd, .. } => T::SysOnSurfaceVariant,
            Part::Common(common) => match common {
                Common::Button(kind) => button_look(kind, on).1,
                Common::IconButton(kind) => icon_look(kind, on).1,
                Common::Fab => T::FabInk,
                Common::Segment(_) => pick(T::SegmentInk, T::SegmentOnInk),
                Common::ListRow | Common::Card(_) => pick(T::RowInk, T::RowOnInk),
                Common::Chip => pick(T::ChipInk, T::ChipOnInk),
                Common::SideItem | Common::RailItem => pick(T::RailInk, T::RailOnInk),
                Common::NavigationItem => pick(T::NavInk, T::NavOnInk),
                Common::Tab(_) => pick(T::TabInk, T::TabOnInk),
                Common::CalendarDay => pick(if s.has(State::DEFAULT) { T::TodayInk } else { T::DayInk }, T::DayOnInk),
                Common::Badge => T::BadgeInk,
                Common::Tooltip => T::TooltipInk,
                Common::Snackbar => T::SnackbarInk,
                Common::ColumnHeader(_) | Common::StatusBar | Common::TreeToggle | Common::NavButton => T::SysOnSurfaceVariant,
                Common::BreadcrumbSegment => pick(T::SysOnSurfaceVariant, T::RowOnInk),
                _ => T::SysOnSurface,
            },
            _ => T::SysOnSurface,
        };
        self.dim(self.rgb(token), s)
    }

    /// The container of a button with the layer of its state.
    #[allow(clippy::too_many_arguments)]
    fn container(&self, t: &mut dyn Target, r: Rect, shape: Corners, (face, ink, off): Look, s: State, press: Option<&Ink>) {
        match face {
            Some(_) if s.has(State::DISABLED) => self.veil(t, r, shape, off),
            _ => self.layer(t, Layer { r, shape, face: face.map(|f| self.rgb(f)), ink: self.rgb(ink) }, s, press),
        }
    }

    pub(crate) fn button(&self, t: &mut dyn Target, kind: ButtonKind, r: Rect, s: State, press: Option<&Ink>) {
        let (on, off) = (chosen(s), s.has(State::DISABLED));
        let radius = self.px(if on { T::ButtonOnShape } else { T::ButtonShape });
        let shape = Corners::all(radius);
        let raised = kind == ButtonKind::Elevated && !off;
        if raised {
            self.elevate(t, r, radius, T::ElevatedLevel);
        }
        self.container(t, r, shape, button_look(kind, on), s, press);
        if raised {
            self.edge_of(t, r, radius, T::ElevatedLevel);
        }
        if kind == ButtonKind::Outlined && !on {
            // the default button of a dialog, when it is not a filled one
            let default = s.has(State::DEFAULT) && !off;
            let (width, color) = if default { (2 * self.px(T::ButtonLine), T::SysPrimary) } else { (self.px(T::ButtonLine), T::OutlinedLine) };
            self.stroke(t, r, shape, width, self.rgb(color));
        }
        self.focus(t, r, shape, s, false);
    }

    fn icon_button(&self, t: &mut dyn Target, kind: IconButtonKind, r: Rect, s: State, press: Option<&Ink>) {
        let on = chosen(s);
        let shape = Corners::all(self.px(if on { T::IconButtonOnShape } else { T::IconButtonShape }));
        self.container(t, r, shape, icon_look(kind, on), s, press);
        if kind == IconButtonKind::Outlined && !on {
            self.stroke(t, r, shape, self.px(T::IconButtonLine), self.rgb(T::IconOutlinedLine));
        }
        self.focus(t, r, shape, s, false);
    }

    /// The circle that shows the state around a mark smaller than the pointer's target.
    fn halo(&self, t: &mut dyn Target, r: Rect, size: T, ink: Rgb, s: State) {
        // the parity of the mark, for one centre
        let grow = |from: i32, to: i32| self.px(size) + ((self.px(size) ^ (to - from)) & 1);
        let around = centred(r, grow(r[0], r[2]), grow(r[1], r[3]));
        // the focus has its ring
        self.layer(t, Layer { r: around, shape: Corners::FULL, face: None, ink }, s.without(State::FOCUSED), None);
    }

    pub(crate) fn check_box(&self, t: &mut dyn Target, r: Rect, s: State) {
        let (off, error) = (s.has(State::DISABLED), s.has(State::ERROR));
        let on = s.has(State::CHECKED) || s.has(State::MIXED);
        let side = (r[2] - r[0]).min(r[3] - r[1]);
        let b = centred(r, side, side);
        let shape = Corners::all(self.px(T::CheckShape));
        let active = s.has(State::HOT) || s.has(State::PUSHED) || s.has(State::FOCUSED);
        if on {
            let (face, ink) = if error { (T::CheckErrorFace, T::CheckErrorInk) } else { (T::CheckOnFace, T::CheckOnInk) };
            self.halo(t, b, T::CheckLayer, self.rgb(face), s);
            self.fill(t, b, shape, self.dim(self.rgb(face), s));
            let glyph = if s.has(State::MIXED) { Glyph::Dash } else { Glyph::Check };
            self.glyph(t, glyph, b, side, self.rgb(if off { T::CheckOffInk } else { ink }));
        } else {
            let line = if error { T::CheckErrorLine } else if active { T::CheckHotLine } else { T::CheckLineColor };
            self.halo(t, b, T::CheckLayer, self.rgb(if error { T::CheckErrorLine } else { T::SysOnSurface }), s);
            self.stroke(t, b, shape, self.px(T::CheckLine), self.dim(self.rgb(line), s));
        }
        self.focus(t, b, shape, s, false);
    }

    pub(crate) fn radio(&self, t: &mut dyn Target, r: Rect, s: State) {
        let on = s.has(State::CHECKED);
        let active = s.has(State::HOT) || s.has(State::PUSHED) || s.has(State::FOCUSED);
        let ink = self.rgb(if on { T::RadioOnInk } else if active { T::RadioHotInk } else { T::RadioInk });
        self.halo(t, r, T::RadioLayer, ink, s);
        // ring and dot around one exact centre: 20 wide, a line of 2, a dot of 10
        let (cx, cy) = Material::middle(r);
        let d = (r[2] - r[0]).min(r[3] - r[1]) * 16;
        let (line, color) = (self.tune.scale.stroke(2) * 16, self.dim(ink, s));
        ring16(t, cx, cy, (d - line) / 2, line, color, self.smoothing());
        if on {
            disc16(t, cx, cy, d / 4, color, self.smoothing());
        }
        self.focus(t, r, Corners::FULL, s, false);
    }

    fn switch(&self, t: &mut dyn Target, position: u16, r: Rect, s: State) {
        let off = s.has(State::DISABLED);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let pos = i32::from(position.min(1000));
        let on = pos >= 500;
        let active = s.has(State::HOT) || s.has(State::PUSHED) || s.has(State::FOCUSED);
        let shape = Corners::all(self.px(T::SwitchShape));
        let faded = mix(self.rgb(T::SysSurface), self.rgb(T::SysOnSurface), self.alpha(T::SwitchOffTrack));
        if on {
            self.fill(t, r, shape, if off { faded } else { self.rgb(T::SwitchOnTrack) });
        } else {
            let face = self.rgb(T::SwitchTrack);
            self.fill(t, r, shape, if off { mix(self.rgb(T::SysSurface), face, self.alpha(T::SwitchOffTrack)) } else { face });
            self.stroke(t, r, shape, self.px(T::SwitchLine), if off { faded } else { self.rgb(T::SwitchLineColor) });
        }
        // the handle grows as it travels, around a centre in 1/16 of a pixel
        let (small, big) = (self.px16(T::SwitchSize), self.px16(T::SwitchOnSize));
        let size = (small + (big - small) * pos / 1000).min(h * 16);
        let (cx, cy) = (r[0] * 16 + h * 8 + (w - h) * 16 * pos / 1000, (r[1] + r[3]) * 8);
        if !off {
            // the circle of the state goes around the handle; its place in whole pixels is enough
            let (x, y) = ((cx + 8) >> 4, h & 1);
            let square = [x - 1, mid(r[1], r[3], 2 + y), x + 1, mid(r[1], r[3], 2 + y) + 2 + y];
            self.halo(t, square, T::SwitchLayer, self.rgb(if on { T::SwitchOnTrack } else { T::SysOnSurface }), s);
        }
        let color = match (on, off) {
            (true, true) => self.rgb(T::SysSurface),
            (false, true) => self.rgb(T::UTextDisabled),
            (true, false) => self.rgb(if active { T::SwitchOnHotHandle } else { T::SwitchOnHandle }),
            (false, false) => self.rgb(if active { T::SwitchHotHandle } else { T::SwitchHandle }),
        };
        disc16(t, cx, cy, size / 2, color, self.smoothing());
        self.focus(t, r, shape, s, false);
    }

    /// The colour of a quiet part of a control, or what is left of it when disabled.
    fn rest(&self, color: T, share: T, s: State) -> Rgb {
        if s.has(State::DISABLED) { mix(self.rgb(T::SysSurface), self.rgb(T::SysOnSurface), self.alpha(share)) } else { self.rgb(color) }
    }

    fn slider_track(&self, t: &mut dyn Target, value: u16, r: Rect, s: State) {
        let thumb = self.px(T::SliderHandleWidth);
        // where the component puts the handle: it travels inside the track
        let at = r[0] + ((r[2] - r[0] - thumb) * i32::from(value.min(1000)) + 500) / 1000;
        let bar = centred(r, r[2] - r[0], fit(r[3] - r[1], self.px16(T::SliderTrack)));
        // a new value changes only what is beside the handle, the gap and the inner corner: it is all the slider repaints
        let gap = self.px(T::SliderGap);
        let near = self.px(T::SliderInner).min(self.dp(self.number(T::SliderGap) + self.number(T::SliderInner)) - gap);
        let far = (bar[3] - bar[1]) / 2;
        let old = t.clip();
        let done = [bar[0], bar[1], at - gap, bar[3]];
        if done[2] > done[0] {
            // a piece too short for its round end is a longer one, cut
            let whole = [done[0], done[1], done[2].max(bar[0] + 2 * far), done[3]];
            t.set_clip(intersect(old, done));
            self.fill(t, whole, Corners { tl: far, bl: far, tr: near, br: near }, self.dim(self.rgb(T::SliderDone), s));
        }
        let todo = [at + thumb + gap, bar[1], bar[2], bar[3]];
        if todo[2] > todo[0] {
            let whole = [todo[0].min(bar[2] - 2 * far), todo[1], todo[2], todo[3]];
            t.set_clip(intersect(old, todo));
            self.fill(t, whole, Corners { tl: near, bl: near, tr: far, br: far }, self.rest(T::SliderRest, T::SliderOffRest, s));
            // a dot where the track ends
            let (dot, space) = (self.px16(T::SliderStopSize), self.px16(T::SliderStopSpace));
            disc16(t, todo[2] * 16 - space - dot / 2, Material::middle(bar).1, dot / 2, self.dim(self.rgb(T::SliderStop), s), self.smoothing());
        }
        t.set_clip(old);
    }

    /// The bar filled between two places, with a gap at each side of the filled part.
    fn progress(&self, t: &mut dyn Target, r: Rect, from: i32, to: i32) {
        let gap = self.px(T::ProgressGap);
        let (from, to) = (r[0] + from, r[0] + to);
        let (a, b) = (from.max(r[0]), to.min(r[2]));
        let piece = |t: &mut dyn Target, a: i32, b: i32, color: T| {
            if b > a {
                self.fill(t, [a, r[1], b, r[3]], Corners::FULL, self.rgb(color));
            }
        };
        if b <= a {
            return piece(t, r[0], r[2], T::ProgressRest);
        }
        piece(t, r[0], from - gap, T::ProgressRest);
        piece(t, a, b, T::ProgressDone);
        piece(t, to + gap, r[2], T::ProgressRest);
    }

    /// The dot at the end of a bar whose end is known.
    fn progress_stop(&self, t: &mut dyn Target, r: Rect) {
        let d = self.px16(T::ProgressStopSize).min((r[3] - r[1]) * 16);
        disc16(t, r[2] * 16 - d / 2, Material::middle(r).1, d / 2, self.rgb(T::ProgressStop), self.smoothing());
    }

    /// A ring from `from`, `sweep` long, in 1/256 of a turn.
    fn progress_ring(&self, t: &mut dyn Target, r: Rect, from: i32, sweep: i32) {
        let (done, rest) = (self.rgb(T::ProgressDone), self.rgb(T::ProgressRest));
        let d = (r[2] - r[0]).min(r[3] - r[1]) * 16;
        let width = self.px16(T::RingWidth).min(d / 4).max(16);
        let (centre, radius) = (Material::middle(r), (d - width) / 2);
        if sweep <= 0 || sweep >= 256 {
            return ring16(t, centre.0, centre.1, radius, width, if sweep <= 0 { rest } else { done }, self.smoothing());
        }
        // the gap along the ring: its length over 2 pi r
        let gap = (self.px16(T::RingGap) * 41 / radius.max(1)).max(1);
        arc16(t, centre, radius, width, from, sweep, done, self.smoothing());
        if sweep + 2 * gap < 256 {
            arc16(t, centre, radius, width, from + sweep + gap, 256 - sweep - 2 * gap, rest, self.smoothing());
        }
    }

    fn field(&self, t: &mut dyn Target, kind: FieldKind, notch: Option<(i16, i16)>, r: Rect, s: State, press: Option<&Ink>) {
        // the text cursor and the line say that the user is in the field
        let over = s.only(State::HOT.with(State::DISABLED));
        let ink = self.rgb(T::SysOnSurface);
        match kind {
            FieldKind::Filled => {
                let shape = Corners::top(self.px(T::FilledFieldShape));
                let off = s.has(State::DISABLED);
                let (color, thick) = if s.has(State::ERROR) {
                    (T::FieldBarError, s.has(State::FOCUSED))
                } else if s.has(State::FOCUSED) || s.has(State::OPEN) {
                    (T::FieldBarFocusColor, true)
                } else {
                    (if s.has(State::HOT) { T::FieldBarHot } else { T::FieldBarColor }, false)
                };
                if off {
                    self.veil(t, r, shape, T::FilledFieldOff);
                } else {
                    self.layer(t, Layer { r, shape, face: Some(self.rgb(T::FilledFieldFace)), ink }, over, press);
                }
                let width = self.px(if thick && !off { T::FieldBarFocus } else { T::FieldBar });
                t.fill([r[0], r[3] - width, r[2], r[3]], self.rest(color, T::FieldBarOff, s));
            }
            FieldKind::Outlined => match notch {
                Some((start, w)) if w > 0 => {
                    // the border is drawn around the gap in three clips
                    let width = self.outline_width(s);
                    let (from, to) = (r[0] + i32::from(start), r[0] + i32::from(start) + i32::from(w));
                    let old = t.clip();
                    for part in [[r[0], r[1], from, r[1] + width], [to, r[1], r[2], r[1] + width], [r[0], r[1] + width, r[2], r[3]]] {
                        let clip = intersect(old, part);
                        if clip[2] > clip[0] && clip[3] > clip[1] {
                            t.set_clip(clip);
                            self.outline(t, r, s);
                        }
                    }
                    t.set_clip(old);
                }
                _ => self.outline(t, r, s),
            },
            FieldKind::Search => {
                let shape = Corners::all(self.px(T::SearchShape));
                if s.has(State::DISABLED) {
                    self.veil(t, r, shape, T::FilledFieldOff);
                } else {
                    self.layer(t, Layer { r, shape, face: Some(self.rgb(T::SearchFace)), ink }, over, press);
                }
                if s.has(State::ERROR) {
                    self.stroke(t, r, shape, self.px(T::FieldLine), self.rgb(T::SysError));
                }
                self.focus(t, r, shape, s, false);
            }
        }
    }

    /// A row-like item: the chosen fill, the state layer and the focus ring inside it.
    #[allow(clippy::too_many_arguments)]
    fn item(&self, t: &mut dyn Target, r: Rect, look: Item, ink: Rgb, s: State, press: Option<&Ink>) {
        let on = chosen(s);
        if on && s.has(State::DISABLED) {
            self.veil(t, r, look.shape, T::RowOff);
        } else {
            self.layer(t, Layer { r, shape: look.shape, face: on.then(|| self.rgb(look.on_face)), ink }, s, press);
        }
        self.focus(t, r, look.shape, s, true);
    }

    fn segment(&self, t: &mut dyn Target, place: Place, r: Rect, s: State, press: Option<&Ink>) {
        let shape = place.corners(self.px(T::SegmentShape).min((r[3] - r[1]) / 2));
        let ink = self.ink(Part::Common(Common::Segment(place)), s, &[]);
        self.item(t, r, Item { shape, on_face: T::SegmentOnFace }, ink, s, press);
        // each segment draws its right border; the left one of the next is
        // outside its rectangle and clipped away
        let width = self.px(T::SegmentLine);
        let old = t.clip();
        t.set_clip(intersect(old, r));
        let left = if matches!(place, Place::Middle | Place::Last) { width } else { 0 };
        self.stroke(t, [r[0] - left, r[1], r[2], r[3]], shape, width, self.rest(T::SegmentLineColor, T::SegmentOffLine, s));
        t.set_clip(old);
        self.focus(t, r, shape, s, true);
    }

    /// The pill of an item with its icon above its label: around the icon, which is where the component puts it, with
    /// the label 2 px below and the two in the middle of the item.
    fn pill(&self, r: Rect, width: T, height: T) -> Rect {
        let (icon, line) = (self.px(T::IconSize), self.dp(self.text(TextRole::Small).line));
        let y = mid(r[1], r[3], icon + self.dp(2) + line).max(r[1]);
        let (w, h) = (self.px(width).min(r[2] - r[0]), self.px(height));
        let (x, y) = (mid(r[0], r[2], w), mid(y, y + icon, h));
        [x, y.max(r[1]), x + w, (y + h).min(r[3])]
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn common(&self, t: &mut dyn Target, part: Common, r: Rect, s: State, colors: &[ColorRef], press: Option<&Ink>) {
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let (line, line_color) = (self.px(T::DividerLine), self.rgb(T::DividerColor));
        let bottom_line = |t: &mut dyn Target| t.fill([r[0], r[3] - line, r[2], r[3]], line_color);
        let top_line = |t: &mut dyn Target| t.fill([r[0], r[1], r[2], r[1] + line], line_color);
        let round = |token| Corners::all(self.px(token));
        let ink = || self.ink(Part::Common(part), s, colors);
        // a band or a mark with a state and nothing else
        let plain = |t: &mut dyn Target, shape: Corners, face: Option<T>| {
            self.layer(t, Layer { r, shape, face: face.map(|f| self.rgb(f)), ink: ink() }, s, press);
        };
        match part {
            Common::Button(kind) => self.button(t, kind, r, s, press),
            Common::IconButton(kind) => self.icon_button(t, kind, r, s, press),
            Common::Fab => {
                let shape = round(T::FabShape);
                if s.has(State::DISABLED) {
                    self.veil(t, r, shape, T::FilledOff);
                } else {
                    let level = if s.has(State::HOT) { T::FabHotLevel } else { T::FabLevel };
                    self.elevate(t, r, self.px(T::FabShape), level);
                    plain(t, shape, Some(T::FabFace));
                    self.edge_of(t, r, self.px(T::FabShape), level);
                }
                self.focus(t, r, shape, s, false);
            }
            Common::ToolGroup => self.fill(t, r, round(T::IconButtonShape), self.rgb(T::SysSurfaceContainerHigh)),
            Common::Switch { position } => self.switch(t, position, r, s),
            Common::SliderTrack { value } => self.slider_track(t, value, r, s),
            Common::SliderThumb => {
                self.fill(t, r, Corners::FULL, self.dim(self.rgb(T::SliderHandle), s));
                self.focus(t, r, Corners::FULL, s, false);
            }
            Common::Progress { value } => {
                self.progress(t, r, 0, w * i32::from(value.min(1000)) / 1000);
                self.progress_stop(t, r);
            }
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
            Common::Field { kind, notch } => self.field(t, kind, notch, r, s, press),
            Common::WindowBack { caption, border } => {
                // the contents go up to a thin contour; a maximized window has square corners and no contour
                let border = border.max(0);
                let radius = if border > 0 { self.dp(WINDOW_RADIUS) } else { 0 };
                let bottom = (r[1] + border + caption).min(r[3]);
                if caption > 0 {
                    self.fill(t, [r[0], r[1], r[2], bottom], Corners::top(radius), self.caption_back(s, colors));
                }
                if border > 0 {
                    self.stroke(t, r, Corners::all(radius), border, line_color);
                }
            }
            // the buttons sit on the band itself
            Common::CaptionGroup | Common::SegmentTrack => {}
            Common::CaptionButton(button, _) => self.caption_button(t, button, r, s, colors),
            Common::TabStrip => bottom_line(t),
            Common::Tab(_) => {
                let shape = round(T::TabShape);
                plain(t, shape, None);
                if chosen(s) {
                    // as wide as the label but for 2 at each side, and at least 24
                    let bar = (w - 2 * (self.px(T::UTabPad) + self.dp(2))).max(self.dp(24)).min(w);
                    let x = mid(r[0], r[2], bar);
                    self.fill(t, [x, r[3] - self.px(T::TabBar), x + bar, r[3]], Corners::top(self.px(T::TabBarShape)), self.dim(self.rgb(T::TabBarColor), s));
                }
                self.focus(t, r, shape, s, true);
            }
            Common::TabPanel => t.fill(r, self.rgb(T::UView)),
            Common::Segment(place) => self.segment(t, place, r, s, press),
            Common::Chip => {
                let (shape, on) = (round(T::ChipShape), chosen(s));
                self.container(t, r, shape, if on { (Some(T::ChipOnFace), T::ChipOnInk, T::ChipOnOff) } else { (None, T::ChipInk, T::ChipOnOff) }, s, press);
                if !on {
                    self.stroke(t, r, shape, self.px(T::ChipLine), self.rest(T::ChipLineColor, T::ChipOffLine, s));
                }
                self.focus(t, r, shape, s, false);
            }
            Common::Badge => self.fill(t, r, Corners::FULL, self.rgb(T::BadgeFace)),
            Common::Card(kind) => {
                let (face, radius) = match kind {
                    CardKind::Elevated => (T::ElevatedCardFace, T::ElevatedCardShape),
                    CardKind::Filled => (T::FilledCardFace, T::FilledCardShape),
                    CardKind::Outlined => (T::OutlinedCardFace, T::OutlinedCardShape),
                    // apart by the colour alone, over the backdrop
                    CardKind::Pane => (T::UView, T::FilledCardShape),
                };
                let (shape, level) = (round(radius), if s.has(State::HOT) { T::ElevatedCardHotLevel } else { T::ElevatedCardLevel });
                if kind == CardKind::Elevated {
                    self.elevate(t, r, self.px(radius), level);
                }
                plain(t, shape, Some(if chosen(s) { T::RowOnFace } else { face }));
                match kind {
                    CardKind::Elevated => self.edge_of(t, r, self.px(radius), level),
                    CardKind::Outlined => self.stroke(t, r, shape, self.px(T::OutlinedCardLine), self.rgb(T::OutlinedCardLineColor)),
                    CardKind::Filled | CardKind::Pane => {}
                }
                self.focus(t, r, shape, s, false);
            }
            Common::ListRow => self.item(t, r, Item { shape: round(T::RowShape), on_face: T::RowOnFace }, ink(), s, press),
            Common::ColumnHeader(place) => {
                plain(t, Corners::NONE, Some(T::UView));
                bottom_line(t);
                if !place.is_last() {
                    t.fill([r[2] - line, r[1] + h / 4, r[2], r[3] - h / 4], line_color);
                }
                self.focus(t, r, Corners::NONE, s, true);
            }
            Common::Divider => {
                if w >= h {
                    self.line(t, r, T::DividerLine, T::DividerColor);
                } else {
                    let x = mid(r[0], r[2], line);
                    t.fill([x, r[1], x + line, r[3]], line_color);
                }
            }
            Common::ToolBar | Common::CommandBar => t.fill(r, self.rgb(T::ToolBarFace)),
            Common::StatusBar => {
                t.fill(r, self.rgb(T::SysSurfaceContainerLow));
                top_line(t);
            }
            Common::SideBar | Common::TaskPane => t.fill(r, self.rgb(T::USideBar)),
            Common::SideItem => self.item(t, r, Item { shape: round(T::RailShape), on_face: T::RailOnFace }, ink(), s, press),
            Common::RailItem => self.item(t, self.pill(r, T::RailPillWidth, T::RailPillHeight), Item { shape: round(T::RailShape), on_face: T::RailOnFace }, ink(), s, press),
            Common::NavigationItem => self.item(t, self.pill(r, T::NavPillWidth, T::NavPillHeight), Item { shape: round(T::NavShape), on_face: T::NavOnFace }, ink(), s, press),
            Common::NavigationBar => {
                t.fill(r, self.rgb(T::NavBarFace));
                top_line(t);
            }
            Common::Tooltip => self.fill(t, r, round(T::TooltipShape), self.rgb(T::TooltipFace)),
            Common::Snackbar => self.surface(t, r, self.px(T::SnackbarShape), self.rgb(T::SnackbarFace), T::SnackbarLevel),
            Common::Dialog { .. } => self.surface(t, r, self.px(T::DialogShape), self.rgb(T::DialogFace), T::DialogLevel),
            Common::PopupList => self.surface(t, r, self.px(T::MenuShape), self.rgb(T::MenuFace), T::MenuLevel),
            Common::Scrim => blend(t, r, self.rgb(T::SysScrim), SCRIM),
            Common::ExpanderHeader => {
                plain(t, Corners::NONE, Some(T::UView));
                if !s.has(State::OPEN) {
                    bottom_line(t);
                }
                self.focus(t, r, Corners::NONE, s, true);
            }
            Common::ExpanderBody => {
                t.fill(r, self.rgb(T::UView));
                bottom_line(t);
            }
            Common::TreeToggle => {
                plain(t, Corners::FULL, None);
                let glyph = if s.has(State::OPEN) { Glyph::Down } else { Glyph::Right };
                self.glyph(t, glyph, r, self.px(T::ButtonIconSize), ink());
                self.focus(t, r, Corners::FULL, s, true);
            }
            Common::CalendarDay => {
                let (shape, on) = (round(T::DayShape), chosen(s));
                self.container(t, r, shape, (on.then_some(T::DayOnFace), if on { T::DayOnInk } else { T::DayInk }, T::RowOff), s, press);
                if !on && s.has(State::DEFAULT) {
                    self.stroke(t, r, shape, self.px(T::TodayLine), self.dim(self.rgb(T::TodayLineColor), s));
                }
                self.focus(t, r, shape, s, true);
            }
            Common::TaskPaneHeader => self.item(t, r, Item { shape: round(T::RailShape), on_face: T::RailOnFace }, ink(), s, press),
            Common::TaskPaneBody => self.fill(t, r, round(T::FilledCardShape), self.rgb(T::UView)),
            Common::NavButton => {
                plain(t, Corners::FULL, None);
                self.focus(t, r, Corners::FULL, s, true);
            }
            Common::Breadcrumb => {
                self.fill(t, r, round(T::SearchShape), self.rgb(T::SearchFace));
                self.focus(t, r, round(T::SearchShape), s, false);
            }
            Common::BreadcrumbSegment => self.item(t, r, Item { shape: round(T::IconButtonShape), on_face: T::RowOnFace }, ink(), s, press),
            // `Common` may grow: leave a visible outline until it is designed
            _ => self.stroke(t, r, round(T::CornerExtraSmall), line, self.system(colors, index::BTNSHADOW)),
        }
    }
}

/// The scrim: 32 %.
const SCRIM: u8 = 82;
