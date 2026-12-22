// SPDX-License-Identifier: MPL-2.0

//! The drawing of every part. Rectangles come from the components; state is
//! theirs, only the pixels are decided here.

use uui_scene::shape::{Brush, Corners, Smoothing, arc16, blend_round, disc16, fill_round, inset, intersect, line16, mix, ring16, shadow, square, stroke_round};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, CardKind, ColorRef, Common, Drawn, Edge, FieldKind, IconButtonKind,
    Part, Place, Rect, Rgb, ScrollPart, State, Target, draw_edge, rgb,
};

use crate::measures as m;
use crate::{Macos, highlighted};

const SMOOTH: Smoothing = Smoothing::Smooth;

/// Colour of the label of a button of `kind`; `normal` is the button text.
pub(crate) fn button_label(theme: &Macos, kind: ButtonKind, state: State, normal: ColorRef) -> ColorRef {
    let accented = kind == ButtonKind::Filled || (kind != ButtonKind::Text && state.has(State::DEFAULT));
    if accented {
        rgb(m::ON_ACCENT)
    } else if kind == ButtonKind::Text {
        let p = theme.palette();
        rgb(if state.has(State::PUSHED) { mix(theme.accent, p.text, 77) } else { theme.accent })
    } else {
        normal
    }
}

/// What a part needs to paint itself.
struct Pen<'a> {
    theme: &'a Macos,
    p: &'static crate::Palette,
    t: &'a mut dyn Target,
    state: State,
    colors: &'a [ColorRef],
}

/// Radius that makes a capsule of `r` from the height the document gives.
fn button_radius(r: Rect) -> i32 {
    if r[3] - r[1] >= m::CAPSULE_FROM { i32::MAX } else { m::CONTROL_RADIUS }
}

/// The strip of height `h` in the middle of `r`.
fn band(r: Rect, h: i32) -> Rect {
    let h = h.min(r[3] - r[1]);
    let y = r[1] + (r[3] - r[1] - h) / 2;
    [r[0], y, r[2], y + h]
}

/// A point at (`x`, `y`) hundredths of the square `b`, in sixteenths.
fn at(b: Rect, x: i32, y: i32) -> (i32, i32) {
    let side = (b[2] - b[0]) * 16;
    (b[0] * 16 + side * x / 100, b[1] * 16 + side * y / 100)
}

/// Strokes joining the points, which are hundredths of the square `b`.
fn polyline(t: &mut dyn Target, b: Rect, points: &[(i32, i32)], width16: i32, color: Rgb) {
    for pair in points.windows(2) {
        line16(t, at(b, pair[0].0, pair[0].1), at(b, pair[1].0, pair[1].1), width16, color, SMOOTH);
    }
}

impl Pen<'_> {
    fn color(&self, index: usize) -> Rgb {
        rgb(self.colors.get(index).copied().unwrap_or(self.theme.colors[index]))
    }

    fn disabled(&self) -> bool {
        self.state.has(State::DISABLED)
    }

    fn has(&self, s: State) -> bool {
        self.state.has(s)
    }

    fn fill(&mut self, r: Rect, radius: i32, color: Rgb) {
        fill_round(self.t, r, Corners::all(radius), Brush::Solid(color), SMOOTH);
    }

    fn stroke(&mut self, r: Rect, radius: i32, width: i32, color: Rgb) {
        stroke_round(self.t, r, Corners::all(radius), width, color, SMOOTH);
    }

    fn layer(&mut self, r: Rect, radius: i32, alpha: u8) {
        blend_round(self.t, r, Corners::all(radius), self.p.ink, alpha, SMOOTH);
    }

    /// Fill and a line around it, the line translucent over the fill.
    fn framed(&mut self, r: Rect, radius: i32, face: Rgb, line: Rgb) {
        self.fill(r, radius, face);
        self.stroke(r, radius, 1, line);
    }

    /// A glass surface: nearly the window colour, a thin contour and a darker
    /// bottom edge in place of a shadow outside the rectangle.
    fn glass(&mut self, r: Rect, radius: i32, face: Rgb) {
        let line = mix(face, self.p.ink, self.p.glass_line_alpha);
        self.fill(r, radius, mix(face, 0, 20));
        self.framed([r[0], r[1], r[2], r[3] - 1], radius, face, line);
    }

    /// The hover and press layer.
    fn feedback(&mut self, r: Rect, radius: i32) {
        if self.disabled() {
            return;
        }
        let alpha = if self.has(State::PUSHED) { 31 } else if self.has(State::HOT) { 15 } else { return };
        self.layer(r, radius, alpha);
    }

    /// The focus ring, inside `r`, over a face of colour `under`.
    fn ring(&mut self, r: Rect, radius: i32, under: Rgb) {
        if !self.has(State::FOCUSED) || self.disabled() {
            return;
        }
        let accent = self.theme.accent;
        if under == accent {
            // a ring of the accent on the accent does not show: a light one inside
            self.stroke(inset(r, 1), radius.saturating_sub(1), 2, mix(accent, m::KNOB, 160));
        } else {
            self.stroke(r, radius, m::FOCUS_RING, mix(under, accent, m::FOCUS_ALPHA));
        }
    }

    /// `color`, washed out towards the window when disabled.
    fn faded(&self, color: Rgb) -> Rgb {
        if self.disabled() { mix(color, self.p.window, 140) } else { color }
    }

    /// Colour of a face darkened by the pointer.
    fn pressed(&self, face: Rgb) -> Rgb {
        if self.disabled() {
            face
        } else if self.has(State::PUSHED) {
            mix(face, self.p.ink, if face == self.theme.accent { 38 } else { 26 })
        } else if self.has(State::HOT) {
            mix(face, self.p.ink, 10)
        } else {
            face
        }
    }

    fn button(&mut self, r: Rect, accent: bool) {
        let radius = button_radius(r);
        let toggled = self.has(State::CHECKED) || self.has(State::OPEN) || self.has(State::SELECTED);
        let face = if self.disabled() {
            self.faded(self.p.button)
        } else if accent {
            self.theme.accent
        } else if toggled {
            mix(self.p.button, self.p.ink, 36)
        } else {
            self.p.button
        };
        let face = self.pressed(face);
        self.fill(r, radius, face);
        self.ring(r, radius, face);
    }

    fn text_button(&mut self, r: Rect) {
        self.feedback(r, button_radius(r));
        self.ring(r, button_radius(r), self.p.window);
    }

    fn icon_button(&mut self, r: Rect, kind: IconButtonKind) {
        let full = i32::MAX;
        let on = self.has(State::CHECKED) || self.has(State::SELECTED) || self.has(State::OPEN);
        match kind {
            IconButtonKind::Standard => {
                if on && !self.disabled() {
                    self.layer(r, full, 31);
                }
                self.feedback(r, full);
            }
            IconButtonKind::Filled => {
                let face = self.pressed(self.faded(self.theme.accent));
                self.fill(r, full, face);
            }
            IconButtonKind::Tonal => {
                let face = if on { mix(self.p.button, self.p.ink, 36) } else { self.p.button };
                let face = self.pressed(self.faded(face));
                self.fill(r, full, face);
            }
            IconButtonKind::Outlined => {
                let face = if on { mix(self.p.glass, self.p.ink, 36) } else { self.p.glass };
                let face = self.pressed(self.faded(face));
                self.glass(r, full, face);
            }
        }
        let under = if kind == IconButtonKind::Filled { self.theme.accent } else { self.p.window };
        self.ring(r, full, under);
    }

    fn check(&mut self, r: Rect, radio: bool) {
        let b = square(r, m::size(uui_theme::Size::Check));
        let mixed = !radio && self.has(State::MIXED);
        let on = self.has(State::CHECKED) || mixed;
        let radius = if radio { i32::MAX } else { m::CHECK_RADIUS };
        let face = if !on { self.faded(self.p.field) } else if self.disabled() { self.p.text_disabled } else { self.theme.accent };
        let face = self.pressed(face);
        self.fill(b, radius, face);
        if !on {
            let line = if self.has(State::HOT) { mix(self.p.border, self.p.ink, 60) } else { self.p.border };
            self.stroke(b, radius, 1, self.faded(line));
        } else if radio {
            disc16(self.t, (b[0] + b[2]) * 8, (b[1] + b[3]) * 8, (b[2] - b[0]) * 16 * 3 / 14, m::ON_ACCENT, SMOOTH);
        } else if mixed {
            polyline(self.t, b, &[(27, 50), (73, 50)], 32, m::ON_ACCENT);
        } else {
            polyline(self.t, b, &[(23, 52), (42, 72), (77, 28)], 30, m::ON_ACCENT);
        }
        self.ring(b, radius, face);
    }

    fn switch(&mut self, r: Rect, position: u16) {
        let track = band(r, m::size(uui_theme::Size::SwitchHeight));
        let position = i32::from(position.min(1000));
        let face = self.faded(mix(self.p.track, self.theme.accent, (position * 255 / 1000) as u8));
        self.fill(track, i32::MAX, face);
        // without a line the off track hardly shows on the window colour
        self.stroke(track, i32::MAX, 1, mix(face, self.p.ink, self.p.glass_line_alpha));
        let side = track[3] - track[1] - 2;
        let x = track[0] + 1 + (track[2] - track[0] - 2 - side) * position / 1000;
        let knob = [x, track[1] + 1, x + side, track[1] + 1 + side];
        self.knob(knob);
        self.ring(track, i32::MAX, face);
    }

    /// A white disc with a soft edge inside `b`.
    fn knob(&mut self, b: Rect) {
        blend_round(self.t, [b[0], b[1] + 1, b[2], b[3] + 1], Corners::FULL, 0, 40, SMOOTH);
        let face = if self.has(State::PUSHED) { mix(m::KNOB, 0, 15) } else { m::KNOB };
        let face = self.faded(face);
        self.fill(b, i32::MAX, face);
        self.stroke(b, i32::MAX, 1, mix(face, 0, 30));
    }

    fn slider_thumb(&mut self, r: Rect) {
        let b = inset(square(r, m::size(uui_theme::Size::SliderThumb)), 1);
        self.knob(b);
        self.ring(b, i32::MAX, m::KNOB);
    }

    /// The empty part of a slider or progress.
    fn track(&self) -> Rgb {
        mix(self.p.track, self.p.ink, m::TRACK_SHADE)
    }

    /// A rounded track filled from the left up to `value` thousandths.
    fn bar(&mut self, r: Rect, value: u16) {
        let track = self.track();
        self.fill(r, i32::MAX, track);
        let w = (r[2] - r[0]) * i32::from(value.min(1000)) / 1000;
        if w > 0 {
            self.fill([r[0], r[1], r[0] + w.max(r[3] - r[1]).min(r[2] - r[0]), r[3]], i32::MAX, self.faded(self.theme.accent));
        }
    }

    fn busy(&mut self, r: Rect, phase: u8) {
        let line = band(r, m::size(uui_theme::Size::Progress));
        let track = self.track();
        self.fill(line, i32::MAX, track);
        let (w, seg) = (line[2] - line[0], (line[2] - line[0]) * 3 / 10);
        let x = line[0] - seg + (w + seg) * i32::from(phase) / 255;
        let part = intersect([x, line[1], x + seg, line[3]], line);
        if part[2] > part[0] {
            self.fill(part, i32::MAX, self.faded(self.theme.accent));
        }
    }

    fn ring_progress(&mut self, r: Rect, from: i32, sweep: i32) {
        let b = square(r, i32::MAX);
        let side = (b[2] - b[0]) * 16;
        let (centre, width) = (((b[0] + b[2]) * 8, (b[1] + b[3]) * 8), (side / 9).max(32));
        let radius = (side - width) / 2;
        let track = self.track();
        ring16(self.t, centre.0, centre.1, radius, width, track, SMOOTH);
        if sweep > 0 {
            let color = self.faded(self.theme.accent);
            arc16(self.t, centre, radius, width, from, sweep.min(256), color, SMOOTH);
        }
    }

    fn field(&mut self, r: Rect, kind: FieldKind) {
        let radius = if kind == FieldKind::Search { i32::MAX } else { m::CONTROL_RADIUS };
        let under = if kind == FieldKind::Search {
            blend_round(self.t, r, Corners::all(radius), self.p.ink, self.p.search_fill_alpha, SMOOTH);
            mix(self.p.window, self.p.ink, self.p.search_fill_alpha)
        } else {
            let face = self.faded(self.color(5));
            self.framed(r, radius, face, self.faded(self.p.field_line));
            face
        };
        if self.has(State::ERROR) {
            self.stroke(r, radius, 1, self.p.error);
        }
        self.ring(r, radius, under);
    }

    fn drop_arrows(&mut self, r: Rect) {
        let b = square(r, 12);
        let color = if self.disabled() { self.color(17) } else { self.color(18) };
        polyline(self.t, b, &[(27, 37), (50, 14), (73, 37)], 24, color);
        polyline(self.t, b, &[(27, 63), (50, 86), (73, 63)], 24, color);
    }

    /// A chevron pointing right, or down when `down`.
    fn chevron(&mut self, r: Rect, down: bool, color: Rgb) {
        let b = square(r, 10);
        let points: &[(i32, i32)] = if down { &[(12, 33), (50, 70), (88, 33)] } else { &[(33, 12), (70, 50), (33, 88)] };
        polyline(self.t, b, points, 26, color);
    }

    /// The colour of a mark inside a menu item.
    fn menu_ink(&self) -> Rgb {
        if self.disabled() {
            self.color(17)
        } else if highlighted(self.state) {
            self.color(14)
        } else {
            self.color(7)
        }
    }

    /// A title of the menu bar: no highlight under the pointer, a quiet fill
    /// while its menu is open.
    fn menu_title(&mut self, r: Rect) {
        let r = [r[0], r[1] + 2, r[2], r[3] - 2];
        if self.has(State::OPEN) && !self.disabled() {
            self.layer(r, 4, 31);
        }
        if self.has(State::FOCUSED) && !self.has(State::OPEN) {
            self.ring(r, 4, self.color(4));
        }
    }

    fn menu_item(&mut self, r: Rect) {
        if highlighted(self.state) {
            let face = self.color(13);
            let face = if self.has(State::PUSHED) { mix(face, 0, 26) } else { face };
            self.fill(r, m::HIGHLIGHT_RADIUS, face);
        } else if self.has(State::OPEN) && !self.disabled() {
            self.layer([r[0], r[1] + 2, r[2], r[3] - 2], 4, 31);
        }
        if self.has(State::FOCUSED) && !highlighted(self.state) && !self.disabled() {
            self.ring(r, m::HIGHLIGHT_RADIUS, self.color(4));
        }
    }

    fn elevated(&mut self, r: Rect, radius: i32, (blur, dy, alpha): m::Shadow, face: Rgb, line: Rgb) {
        let radius = radius.min((r[3] - r[1]) / 2).min((r[2] - r[0]) / 2);
        shadow(self.t, r, radius, blur, dy, alpha);
        self.framed(r, radius, face, line);
    }

    fn traffic_light(&mut self, r: Rect, button: CaptionButton) {
        let light = match button {
            CaptionButton::Close => m::RED,
            CaptionButton::Minimize => m::YELLOW,
            CaptionButton::Maximize | CaptionButton::Restore => m::GREEN,
            CaptionButton::Help => return self.grey_help(r),
            CaptionButton::SystemMenu => return,
        };
        // the pointer over the group brings the colours back to an inactive window
        let lit = !self.disabled() && (self.has(State::ACTIVE) || self.has(State::HOT) || self.has(State::PUSHED));
        let (mut face, mut rim) = if lit { light } else if self.theme.dark { m::GREY_LIGHT.1 } else { m::GREY_LIGHT.0 };
        if self.has(State::PUSHED) && lit {
            (face, rim) = (mix(face, 0, 45), mix(rim, 0, 45));
        }
        let b = square(r, m::LIGHT_SIZE);
        self.fill(b, i32::MAX, face);
        self.stroke(b, i32::MAX, 1, rim);
        if lit && (self.has(State::HOT) || self.has(State::PUSHED)) {
            let ink = mix(face, 0, m::GLYPH_ALPHA);
            match button {
                CaptionButton::Close => {
                    polyline(self.t, b, &[(32, 32), (68, 68)], 22, ink);
                    polyline(self.t, b, &[(68, 32), (32, 68)], 22, ink);
                }
                CaptionButton::Minimize => polyline(self.t, b, &[(25, 50), (75, 50)], 24, ink),
                CaptionButton::Maximize => {
                    polyline(self.t, b, &[(25, 50), (75, 50)], 24, ink);
                    polyline(self.t, b, &[(50, 25), (50, 75)], 24, ink);
                }
                _ => {
                    polyline(self.t, b, &[(28, 46), (54, 46), (54, 72)], 22, ink);
                    polyline(self.t, b, &[(72, 54), (46, 54), (46, 28)], 22, ink);
                }
            }
        }
    }

    fn grey_help(&mut self, r: Rect) {
        let (face, rim) = if self.theme.dark { m::GREY_LIGHT.1 } else { m::GREY_LIGHT.0 };
        let b = square(r, m::LIGHT_SIZE);
        self.fill(b, i32::MAX, face);
        self.stroke(b, i32::MAX, 1, rim);
        let ink = self.p.text;
        polyline(self.t, b, &[(36, 36), (44, 27), (58, 27), (64, 38), (50, 52), (50, 60)], 20, ink);
        polyline(self.t, b, &[(50, 74), (50, 75)], 26, ink);
    }

    /// The band behind the title and the contour of the window. The client
    /// area is not touched, so only the top corners are rounded here: the
    /// bottom ones need the host to clip the window.
    fn window_back(&mut self, r: Rect, caption: i32, border: i32) {
        let title = self.color(if self.has(State::ACTIVE) { 2 } else { 3 });
        // a maximized window has square corners and no contour
        let radius = if border > 0 { m::WINDOW_RADIUS } else { 0 };
        let corners = Corners::top(radius);
        let bottom = (r[1] + border + caption).min(r[3]);
        fill_round(self.t, [r[0], r[1], r[2], bottom], corners, Brush::Solid(title), SMOOTH);
        if border <= 0 {
            return;
        }
        let side = self.color(15);
        self.t.fill([r[0], bottom, r[0] + border, r[3]], side);
        self.t.fill([r[2] - border, bottom, r[2], r[3]], side);
        self.t.fill([r[0], r[3] - border, r[2], r[3]], side);
        let line = mix(title, self.p.contour, self.p.contour_alpha);
        stroke_round(self.t, r, corners, 1, line, SMOOTH);
        if self.p.inner_line_alpha > 0 {
            let old = self.t.clip();
            // only along the top: it fades out with the corners
            self.t.set_clip(intersect(old, [r[0], r[1], r[2], r[1] + radius]));
            let light = mix(title, m::KNOB, self.p.inner_line_alpha);
            stroke_round(self.t, [r[0] + 1, r[1] + 1, r[2] - 1, r[3] - 1], corners.inner(1), 1, light, SMOOTH);
            self.t.set_clip(old);
        }
    }

    fn scroll(&mut self, r: Rect, part: ScrollPart, vertical: bool) {
        match part {
            ScrollPart::Track => self.layer(r, 0, 8),
            ScrollPart::Thumb => {
                let t = if vertical { [r[0] + 3, r[1] + 2, r[2] - 3, r[3] - 2] } else { [r[0] + 2, r[1] + 3, r[2] - 2, r[3] - 3] };
                let alpha = if self.disabled() { 40 } else if self.has(State::PUSHED) || self.has(State::HOT) { 140 } else { 90 };
                self.layer(t, i32::MAX, alpha);
            }
            // this theme has no arrows; a consumer that asks for them gets a mark
            ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
                self.layer(r, 0, 8);
                let b = square(r, 9);
                let start = part == ScrollPart::ArrowStart;
                let tip = if start { 30 } else { 70 };
                let base = 100 - tip;
                let color = if self.disabled() { self.color(17) } else { self.p.tool_icon };
                if vertical {
                    polyline(self.t, b, &[(15, base), (50, tip), (85, base)], 24, color);
                } else {
                    polyline(self.t, b, &[(base, 15), (tip, 50), (base, 85)], 24, color);
                }
            }
        }
    }

    /// The generic bevel in the colours of this theme.
    fn edge(&mut self, r: Rect, e: Edge) {
        let (face, light, dark) = (self.color(15), self.color(20), self.p.border);
        let layer = [(light, dark), (dark, light)];
        draw_edge(self.t, r, e, layer, layer, face);
    }

    fn window_border(&mut self, r: Rect, _: BorderKind, width: i32) {
        let face = self.color(15);
        stroke_round(self.t, r, Corners::NONE, width, face, SMOOTH);
        let line = mix(face, self.p.contour, self.p.contour_alpha);
        stroke_round(self.t, r, Corners::NONE, width.min(1), line, SMOOTH);
    }

    /// A horizontal or a vertical hairline, as the rectangle is shaped.
    fn hairline(&mut self, r: Rect, color: Rgb) {
        if r[2] - r[0] >= r[3] - r[1] {
            let y = (r[1] + r[3]) / 2;
            self.t.fill([r[0], y, r[2], y + 1], color);
        } else {
            let x = (r[0] + r[2]) / 2;
            self.t.fill([x, r[1], x + 1, r[3]], color);
        }
    }

    /// A side-bar, rail or navigation item: a quiet grey behind the current one.
    fn item(&mut self, r: Rect, side_inset: i32) {
        let b = [r[0] + side_inset, r[1], r[2] - side_inset, r[3]];
        if self.has(State::SELECTED) {
            self.fill(b, m::ITEM_RADIUS, self.p.side_selected);
        } else {
            self.feedback(b, m::ITEM_RADIUS);
        }
        self.ring(b, m::ITEM_RADIUS, self.p.side_bar);
    }

    /// A segment of a capsule, or a tab (the same look).
    fn segment(&mut self, r: Rect, place: Option<Place>) {
        let on = self.has(State::SELECTED) || self.has(State::CHECKED);
        let pill = inset(r, 2);
        if on {
            let face = self.faded(self.p.segment_on);
            blend_round(self.t, [pill[0], pill[1] + 1, pill[2], pill[3] + 1], Corners::FULL, 0, 30, SMOOTH);
            self.framed(pill, i32::MAX, face, mix(face, self.p.ink, self.p.glass_line_alpha));
            self.ring(pill, i32::MAX, face);
            return;
        }
        if matches!(place, Some(Place::Middle | Place::Last)) {
            self.t.fill([r[0], r[1] + 6, r[0] + 1, r[3] - 6], mix(self.p.window, self.p.ink, 45));
        }
        self.feedback(pill, i32::MAX);
        self.ring(pill, i32::MAX, self.p.window);
    }

    fn common(&mut self, r: Rect, common: Common) -> Drawn {
        let p = self.p;
        match common {
            Common::Button(ButtonKind::Text) => self.text_button(r),
            Common::Button(kind) => {
                let accent = kind == ButtonKind::Filled || self.has(State::DEFAULT);
                self.button(r, accent);
            }
            Common::IconButton(kind) => self.icon_button(r, kind),
            Common::Fab => {
                let face = self.pressed(self.faded(self.theme.accent));
                self.fill(r, i32::MAX, face);
                self.ring(r, i32::MAX, self.theme.accent);
            }
            Common::ToolGroup => self.glass(r, i32::MAX, p.glass),
            Common::Switch { position } => self.switch(r, position),
            Common::SliderTrack { value } => self.bar(band(r, m::SLIDER_LINE), value),
            Common::SliderThumb => self.slider_thumb(r),
            Common::Progress { value } => self.bar(band(r, m::size(uui_theme::Size::Progress)), value),
            Common::ProgressBusy { phase } => self.busy(r, phase),
            Common::ProgressRing { value } => self.ring_progress(r, 0, i32::from(value.min(1000)) * 256 / 1000),
            Common::ProgressRingBusy { phase } => self.ring_progress(r, i32::from(phase), 70),
            Common::Field { kind, notch: _ } => self.field(r, kind),
            Common::WindowBack { caption, border } => self.window_back(r, caption, border),
            // the lights stand on the title band itself
            Common::CaptionGroup => {}
            Common::CaptionButton(button, _) => self.traffic_light(r, button),
            // the selected tab is a pill on the window; no track of its own
            Common::TabStrip => {}
            Common::Tab => self.segment(r, None),
            Common::TabPanel => self.framed(r, m::CARD_RADIUS, p.card, p.card_line),
            Common::SegmentTrack => self.layer(r, i32::MAX, 20),
            Common::Segment(place) => self.segment(r, Some(place)),
            Common::Chip => {
                let on = self.has(State::CHECKED) || self.has(State::SELECTED);
                self.layer(r, m::CHIP_RADIUS, if on { 36 } else { 15 });
                self.feedback(r, m::CHIP_RADIUS);
                self.ring(r, m::CHIP_RADIUS, p.window);
            }
            Common::Badge => {
                let face = self.faded(self.theme.accent);
                self.fill(r, i32::MAX, face);
            }
            Common::Card(kind) => {
                match kind {
                    CardKind::Elevated => self.elevated(r, m::CARD_RADIUS, m::CARD_SHADOW, p.view, p.card_line),
                    CardKind::Filled | CardKind::Outlined => self.framed(r, m::CARD_RADIUS, p.view, p.card_line),
                }
                self.feedback(r, m::CARD_RADIUS);
                self.ring(r, m::CARD_RADIUS, p.view);
            }
            Common::ListRow => {
                if self.has(State::SELECTED) {
                    let face = if self.disabled() { p.text_disabled } else { self.color(13) };
                    self.fill(r, m::HIGHLIGHT_RADIUS, face);
                    self.ring(r, m::HIGHLIGHT_RADIUS, face);
                } else {
                    self.feedback(r, m::HIGHLIGHT_RADIUS);
                    self.ring(r, m::HIGHLIGHT_RADIUS, p.view);
                }
            }
            Common::ColumnHeader => {
                self.t.fill(r, self.color(5));
                self.feedback(r, 0);
                self.t.fill([r[2] - 1, r[1] + 4, r[2], r[3] - 4], p.line);
                self.t.fill([r[0], r[3] - 1, r[2], r[3]], p.line);
                self.ring(r, 0, p.view);
            }
            Common::Divider => self.hairline(r, p.line),
            Common::ToolBar | Common::CommandBar | Common::TaskPane => self.t.fill(r, self.color(15)),
            Common::StatusBar | Common::NavigationBar => {
                self.t.fill(r, self.color(15));
                self.t.fill([r[0], r[1], r[2], r[1] + 1], p.line);
            }
            // to the edge of the window, without a divider
            Common::SideBar => self.t.fill(r, p.side_bar),
            Common::SideItem => {
                let side = m::ITEM_INSET.min((r[2] - r[0]) / 16);
                self.item(r, side);
            }
            Common::RailItem | Common::NavigationItem => self.item(r, 2),
            Common::Tooltip => self.elevated(r, m::CONTROL_RADIUS, m::CARD_SHADOW, p.menu, p.menu_line),
            Common::MenuTitle => self.menu_title(r),
            Common::Dialog => self.elevated(r, m::DIALOG_RADIUS, m::DIALOG_SHADOW, p.menu, p.menu_line),
            Common::Snackbar => self.elevated(r, m::CARD_RADIUS, m::CARD_SHADOW, p.menu, p.menu_line),
            Common::Scrim => blend_round(self.t, r, Corners::NONE, 0, m::SCRIM_ALPHA, SMOOTH),
            Common::ExpanderHeader => {
                let radius = m::CARD_RADIUS;
                let corners = if self.has(State::OPEN) { Corners::top(radius) } else { Corners::all(radius) };
                fill_round(self.t, r, corners, Brush::Solid(p.card), SMOOTH);
                stroke_round(self.t, r, corners, 1, p.card_line, SMOOTH);
                self.feedback(r, radius);
                self.ring(r, radius, p.card);
            }
            Common::ExpanderBody => {
                let corners = Corners::bottom(m::CARD_RADIUS);
                fill_round(self.t, r, corners, Brush::Solid(p.card), SMOOTH);
                // the header already draws the line on top
                let old = self.t.clip();
                self.t.set_clip(intersect(old, [r[0], r[1], r[2], r[3]]));
                stroke_round(self.t, [r[0], r[1] - 1, r[2], r[3]], corners, 1, p.card_line, SMOOTH);
                self.t.set_clip(old);
            }
            Common::TreeToggle => {
                let color = if self.disabled() { self.color(17) } else if self.has(State::SELECTED) { self.color(14) } else { p.text_dim };
                self.chevron(r, self.has(State::OPEN), color);
            }
            Common::CalendarDay => {
                let b = square(r, i32::MAX);
                if self.has(State::SELECTED) {
                    let face = self.faded(self.color(13));
                    self.fill(b, i32::MAX, face);
                    self.ring(b, i32::MAX, face);
                } else {
                    self.feedback(b, i32::MAX);
                    if self.has(State::DEFAULT) {
                        self.stroke(b, i32::MAX, 1, self.faded(self.theme.accent));
                    }
                    self.ring(b, i32::MAX, p.view);
                }
            }
            Common::TaskPaneHeader => {
                self.feedback(r, m::HIGHLIGHT_RADIUS);
                self.ring(r, m::HIGHLIGHT_RADIUS, p.window);
            }
            Common::TaskPaneBody => self.framed(r, m::CARD_RADIUS, p.card, p.card_line),
            Common::NavButton => {
                let face = self.pressed(self.faded(p.glass));
                self.glass(r, i32::MAX, face);
                self.ring(r, i32::MAX, face);
            }
            Common::Breadcrumb => {
                self.framed(r, m::CONTROL_RADIUS, p.field, p.field_line);
                self.ring(r, m::CONTROL_RADIUS, p.field);
            }
            Common::BreadcrumbSegment => {
                self.feedback(r, m::HIGHLIGHT_RADIUS);
                self.ring(r, m::HIGHLIGHT_RADIUS, p.field);
            }
            _ => return Drawn::NotDrawn,
        }
        Drawn::Done
    }
}

pub(crate) fn draw(theme: &Macos, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
    if r[2] <= r[0] || r[3] <= r[1] {
        return Drawn::Done;
    }
    let mut pen = Pen { theme, p: theme.palette(), t, state, colors };
    let p = pen.p;
    match part {
        Part::DialogFace => pen.t.fill(r, pen.color(15)),
        Part::PushButton => {
            let accent = pen.has(State::DEFAULT);
            pen.button(r, accent);
        }
        Part::CheckBox => pen.check(r, false),
        Part::RadioButton => pen.check(r, true),
        Part::GroupBox => pen.framed(r, m::CARD_RADIUS, p.card, p.card_line),
        Part::FieldFrame => {
            let line = if pen.has(State::ERROR) { p.error } else { pen.faded(p.field_line) };
            pen.stroke(r, m::CONTROL_RADIUS, 1, line);
            pen.ring(r, m::CONTROL_RADIUS, p.field);
        }
        Part::DropButton => pen.drop_arrows(r),
        Part::Scroll { part, vertical } => pen.scroll(r, part, vertical),
        Part::SizeGrip => {
            let b = square(r, i32::MAX);
            for from in [20, 45, 70] {
                polyline(pen.t, b, &[(from, 90), (90, from)], 16, p.text_dim);
            }
        }
        Part::FocusRect => {
            let ring = mix(p.window, theme.accent, m::FOCUS_ALPHA);
            pen.stroke(r, m::CHECK_RADIUS, m::FOCUS_RING, ring);
        }
        Part::Edge(e) => pen.edge(r, e),
        Part::WindowBorder { kind, width } => pen.window_border(r, kind, width),
        // nothing is specific to the band: no line, no gradient
        Part::Caption => {}
        Part::CaptionButton(button) => pen.traffic_light(r, button),
        Part::MenuBar => pen.t.fill(r, pen.color(30)),
        Part::MenuItem => pen.menu_item(r),
        Part::MenuPopup => {
            let face = pen.color(4);
            pen.elevated(r, m::MENU_RADIUS, m::MENU_SHADOW, face, p.menu_line);
        }
        Part::MenuSeparator => {
            let side = 9.min((r[2] - r[0]) / 4);
            pen.hairline([r[0] + side, r[1], r[2] - side, r[3]], mix(pen.color(4), p.ink, 30));
        }
        Part::MenuCheck => {
            let b = square(r, 12);
            let ink = pen.menu_ink();
            polyline(pen.t, b, &[(15, 52), (40, 78), (85, 22)], 28, ink);
        }
        Part::MenuArrow => {
            let ink = pen.menu_ink();
            pen.chevron(r, false, ink);
        }
        Part::Common(common) => return pen.common(r, common),
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}
