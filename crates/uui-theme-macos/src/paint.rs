// SPDX-License-Identifier: MPL-2.0

//! The drawing of every part. Rectangles come from the components; state is
//! theirs, only the pixels are decided here.

use uui_scene::shape::{
    Brush, Corners, Smoothing, arc16, blend_round, disc16, fill_round, inset, intersect, is_empty, line16, mix, ring16, shadow, square, stroke_round,
};
use uui_scene::{Mask, MaskDepth, Scale, fit, mid};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, Edge, Effect, FieldKind, IconButtonKind,
    Part, Place, Rect, Rgb, ScrollPart, Size, State, Style, Target, Token, draw_edge, rgb,
};

use crate::measures as m;
use crate::{Macos, emphasized, highlighted};

/// Colour of the label of a button of `kind`; `normal` is the button text.
pub(crate) fn button_label(theme: &Macos, kind: ButtonKind, state: State, normal: ColorRef) -> ColorRef {
    let accented = kind == ButtonKind::Filled || (kind != ButtonKind::Text && state.has(State::DEFAULT));
    if accented {
        rgb(theme.color(ColorRole::OnAccent))
    } else if kind == ButtonKind::Text {
        let link = theme.color(ColorRole::Link);
        rgb(if state.has(State::PUSHED) { mix(link, theme.palette().text, 77) } else { link })
    } else {
        normal
    }
}

/// What a part needs to paint itself.
struct Pen<'a> {
    theme: &'a Macos,
    p: &'a crate::Palette,
    scale: Scale,
    smooth: Smoothing,
    shadows: bool,
    accent: Rgb,
    on_accent: Rgb,
    t: &'a mut dyn Target,
    state: State,
    colors: &'a [ColorRef],
}

/// The square a mark is drawn in, by its exact middle: all in sixteenths.
#[derive(Clone, Copy)]
struct Mark {
    x: i32,
    y: i32,
    side: i32,
}

impl Mark {
    /// In the middle of `r`, with a side of `side` sixteenths or what fits.
    fn new(r: Rect, side: i32) -> Mark {
        Mark { x: (r[0] + r[2]) * 8, y: (r[1] + r[3]) * 8, side: side.min((r[2] - r[0]).min(r[3] - r[1]) * 16) }
    }

    /// A point in hundredths of the square. It is measured from the middle, so
    /// that the rounding is the same on both sides.
    fn at(self, (x, y): (i32, i32)) -> (i32, i32) {
        (self.x + self.side * (x - 50) / 100, self.y + self.side * (y - 50) / 100)
    }
}

/// The middle and the diameter, in pixels, of `r` when this radius makes it a
/// circle. Circles are drawn from their exact middle.
fn circle(r: Rect, radius: i32) -> Option<(i32, i32, i32)> {
    let side = r[2] - r[0];
    (side == r[3] - r[1] && radius >= side - side / 2).then_some(((r[0] + r[2]) * 8, (r[1] + r[3]) * 8, side))
}

/// `radius` less `d`; a capsule stays a capsule.
fn inner(radius: i32, d: i32) -> i32 {
    Corners::all(radius).inner(d).tl
}

/// The same row of coverage on every row of `r`; `level` answers for a column.
fn columns(t: &mut dyn Target, r: Rect, level: impl Fn(i32) -> u8) {
    let r = intersect(r, t.clip());
    let mut x = r[0];
    while x < r[2] {
        let mut bits = [0; 64];
        let n = (r[2] - x).min(64);
        for (i, b) in bits[..n as usize].iter_mut().enumerate() {
            *b = level(x + i as i32);
        }
        for y in r[1]..r[3] {
            t.mask(x, y, &Mask { width: n, height: 1, stride: 64, depth: MaskDepth::A8, bits: &bits }, 0);
        }
        x += n;
    }
}

/// The shadow of an opaque surface `r`, without what the surface covers. Only
/// the corners work out a distance for each pixel.
fn soft_shadow(t: &mut dyn Target, r: Rect, radius: i32, blur: i32, dy: i32, alpha: u8) {
    let cast = [r[0], r[1] + dy, r[2], r[3] + dy];
    let far = inset(cast, -blur);
    let old = t.clip();
    if blur <= 0 || is_empty(intersect(far, old)) {
        return;
    }
    // the falloff of `shape::shadow`, for a whole number of pixels
    let level = |d: i32| {
        let left = i64::from((blur - d.max(0)).max(0));
        (left * left * i64::from(alpha) / (i64::from(blur) * i64::from(blur))) as u8
    };
    let core = inset(cast, radius);
    for y in far[1].max(old[1])..r[1].min(old[3]) {
        let a = level(cast[1] - y);
        columns(t, [core[0], y, core[2], y + 1], |_| a);
    }
    for y in r[3].max(old[1])..far[3].min(old[3]) {
        let a = level(y + 1 - cast[3]);
        columns(t, [core[0], y, core[2], y + 1], |_| a);
    }
    columns(t, [far[0], core[1], core[0], core[3]], |x| level(cast[0] - x));
    columns(t, [core[2], core[1], far[2], core[3]], |x| level(x + 1 - cast[2]));
    for corner in [
        [far[0], far[1], core[0], core[1]],
        [core[2], far[1], far[2], core[1]],
        [far[0], core[3], core[0], far[3]],
        [core[2], core[3], far[2], far[3]],
    ] {
        let clip = intersect(old, corner);
        if !is_empty(clip) {
            t.set_clip(clip);
            shadow(t, r, radius, blur, dy, alpha);
        }
    }
    t.set_clip(old);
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

    /// A measure of the theme in display pixels.
    fn px(&self, v: i32) -> i32 {
        self.scale.px(v)
    }

    /// The thickness of a line.
    fn line(&self, v: i32) -> i32 {
        self.scale.stroke(v)
    }

    /// A corner in display pixels.
    fn corner(&self, corner: Corner) -> i32 {
        self.px(self.theme.corner(corner))
    }

    /// Radius of a button: a capsule from the height the document gives, unless
    /// the app chose a radius.
    fn button_radius(&self, r: Rect) -> i32 {
        let own = self.theme.tuning().get(Token::Corner(Corner::Button)).is_none();
        if own && r[3] - r[1] >= self.px(m::CAPSULE_FROM) { i32::MAX } else { self.corner(Corner::Button) }
    }

    /// The strip of height `h`, in logical pixels, exactly in the middle of `r`.
    fn band(&self, r: Rect, h: i32) -> Rect {
        let h = fit(r[3] - r[1], self.scale.px16(h));
        let y = mid(r[1], r[3], h);
        [r[0], y, r[2], y + h]
    }

    /// The square of a mark `side` logical pixels wide in the middle of `r`.
    fn mark(&self, r: Rect, side: i32) -> Mark {
        Mark::new(r, self.scale.px16(side))
    }

    /// Strokes joining the points, which are hundredths of the square of the
    /// mark; `width` is in sixteenths of a logical pixel.
    fn polyline(&mut self, b: Mark, points: &[(i32, i32)], width: i32, color: Rgb) {
        let width = self.px(width);
        for pair in points.windows(2) {
            line16(self.t, b.at(pair[0]), b.at(pair[1]), width, color, self.smooth);
        }
    }

    fn fill(&mut self, r: Rect, radius: i32, color: Rgb) {
        match circle(r, radius) {
            Some((x, y, side)) => disc16(self.t, x, y, side * 8, color, self.smooth),
            None => fill_round(self.t, r, Corners::all(radius), Brush::Solid(color), self.smooth),
        }
    }

    /// A line `width` display pixels thick inside the border of `r`.
    fn stroke(&mut self, r: Rect, radius: i32, width: i32, color: Rgb) {
        match circle(r, radius) {
            Some((x, y, side)) if side > 2 * width => ring16(self.t, x, y, side * 8 - width * 8, width * 16, color, self.smooth),
            _ => stroke_round(self.t, r, Corners::all(radius), width, color, self.smooth),
        }
    }

    /// The faint shadow right under a small raised shape, `alpha` dark.
    fn lift(&mut self, r: Rect, radius: i32, alpha: u8) {
        if self.shadows {
            let d = self.line(1);
            blend_round(self.t, [r[0], r[1] + d, r[2], r[3] + d], Corners::all(radius), 0, alpha, self.smooth);
        }
    }

    fn layer(&mut self, r: Rect, radius: i32, alpha: u8) {
        blend_round(self.t, r, Corners::all(radius), self.p.ink, alpha, self.smooth);
    }

    /// Fill and a line around it, the line translucent over the fill.
    fn framed(&mut self, r: Rect, radius: i32, face: Rgb, line: Rgb) {
        self.fill(r, radius, face);
        let width = self.line(1);
        self.stroke(r, radius, width, line);
    }

    /// A glass surface: nearly the window colour, a thin contour and a darker
    /// bottom line in place of a shadow outside the rectangle.
    fn glass(&mut self, r: Rect, radius: i32, face: Rgb) {
        let line = mix(face, self.p.ink, self.p.glass_line_alpha);
        self.framed(r, radius, face, line);
        if self.shadows {
            let (old, width) = (self.t.clip(), self.line(1));
            self.t.set_clip(intersect(old, [r[0], r[3] - width, r[2], r[3]]));
            self.stroke(r, radius, width, mix(line, 0, 20));
            self.t.set_clip(old);
        }
    }

    /// The hover and press layer.
    fn feedback(&mut self, r: Rect, radius: i32) {
        if self.disabled() {
            return;
        }
        let alpha = if self.has(State::PUSHED) { 31 } else if self.has(State::HOT) { 15 } else { return };
        self.layer(r, radius, alpha);
    }

    /// The focus ring of a row, a tab or a segment, inside `r`, over a face of
    /// colour `under`.
    fn ring(&mut self, r: Rect, radius: i32, under: Rgb) {
        if !self.has(State::FOCUSED) || self.disabled() {
            return;
        }
        let accent = self.accent;
        if under == accent {
            // a ring of the accent on the accent does not show: a light one inside
            let (gap, width) = (self.line(1), self.line(2));
            self.stroke(inset(r, gap), inner(radius, gap), width, mix(accent, m::KNOB, 160));
        } else {
            let width = self.line(m::FOCUS_RING);
            self.stroke(r, radius, width, mix(under, accent, m::FOCUS_ALPHA));
        }
    }

    /// The focus ring around a control: outside `r`, where it covers nothing of
    /// it. What fills a list or a bar from side to side has no room there and
    /// takes [`Pen::ring`].
    fn halo(&mut self, r: Rect, radius: i32) {
        if self.has(State::FOCUSED) && !self.disabled() {
            let width = self.px(m::FOCUS_RING);
            self.stroke(inset(r, -width), inner(radius, -width), width, mix(self.p.window, self.accent, m::FOCUS_ALPHA));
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
            mix(face, self.p.ink, if face == self.accent { 38 } else { 26 })
        } else if self.has(State::HOT) {
            mix(face, self.p.ink, 10)
        } else {
            face
        }
    }

    fn button(&mut self, r: Rect, accent: bool) {
        let radius = self.button_radius(r);
        let toggled = self.has(State::CHECKED) || self.has(State::OPEN) || self.has(State::SELECTED);
        let face = if self.disabled() {
            self.faded(self.p.button)
        } else if accent {
            self.accent
        } else if toggled {
            mix(self.p.button, self.p.ink, 36)
        } else {
            self.p.button
        };
        let face = self.pressed(face);
        self.fill(r, radius, face);
        self.halo(r, radius);
    }

    fn text_button(&mut self, r: Rect) {
        let radius = self.button_radius(r);
        self.feedback(r, radius);
        self.halo(r, radius);
    }

    fn icon_button(&mut self, r: Rect, kind: IconButtonKind) {
        let full = self.corner(Corner::IconButton);
        let on = self.has(State::CHECKED) || self.has(State::SELECTED) || self.has(State::OPEN);
        match kind {
            IconButtonKind::Standard => {
                if on && !self.disabled() {
                    self.layer(r, full, 31);
                }
                self.feedback(r, full);
            }
            IconButtonKind::Filled => {
                let face = self.pressed(self.faded(self.accent));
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
        self.halo(r, full);
    }

    fn check(&mut self, r: Rect, radio: bool) {
        let (size, corner) = if radio { (Size::Radio, i32::MAX) } else { (Size::Check, self.corner(Corner::Check)) };
        let b = square(r, self.px(self.theme.size(size)));
        let mark = Mark::new(b, i32::MAX);
        let mixed = !radio && self.has(State::MIXED);
        let on = self.has(State::CHECKED) || mixed;
        let face = if !on { self.faded(self.p.field) } else if self.disabled() { self.p.text_disabled } else { self.accent };
        let face = self.pressed(face);
        self.fill(b, corner, face);
        if !on {
            let line = if self.has(State::HOT) { mix(self.p.border, self.p.ink, 60) } else { self.p.border };
            let width = self.line(1);
            self.stroke(b, corner, width, self.faded(line));
        } else if radio {
            disc16(self.t, mark.x, mark.y, mark.side * 3 / 14, self.on_accent, self.smooth);
        } else if mixed {
            self.polyline(mark, &[(27, 50), (73, 50)], 32, self.on_accent);
        } else {
            self.polyline(mark, &[(23, 52), (42, 72), (77, 28)], 30, self.on_accent);
        }
        self.halo(b, corner);
    }

    fn switch(&mut self, r: Rect, position: u16) {
        let track = self.band(r, self.theme.size(Size::SwitchHeight));
        let position = i32::from(position.min(1000));
        let face = self.faded(mix(self.p.track, self.accent, (position * 255 / 1000) as u8));
        self.fill(track, i32::MAX, face);
        // without a line the off track hardly shows on the window colour
        let line = self.line(1);
        self.stroke(track, i32::MAX, line, mix(face, self.p.ink, self.p.glass_line_alpha));
        // as wide as it is high, so it is in the middle at every scale
        let way = inset(track, line);
        let side = way[3] - way[1];
        let x = way[0] + ((way[2] - way[0] - side).max(0) * position + 500) / 1000;
        self.knob([x, way[1], x + side, way[3]]);
        self.halo(track, i32::MAX);
    }

    /// A white disc with a soft edge inside `b`.
    fn knob(&mut self, b: Rect) {
        self.lift(b, i32::MAX, 40);
        let face = if self.has(State::PUSHED) { mix(m::KNOB, 0, 15) } else { m::KNOB };
        let face = self.faded(face);
        self.fill(b, i32::MAX, face);
        let width = self.line(1);
        self.stroke(b, i32::MAX, width, mix(face, 0, 30));
    }

    fn slider_thumb(&mut self, r: Rect) {
        let b = inset(square(r, self.px(self.theme.size(Size::SliderThumb))), self.line(1));
        self.knob(b);
        self.halo(b, i32::MAX);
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
            self.fill([r[0], r[1], r[0] + w.max(r[3] - r[1]).min(r[2] - r[0]), r[3]], i32::MAX, self.faded(self.accent));
        }
    }

    fn busy(&mut self, r: Rect, phase: u8) {
        let line = self.band(r, self.theme.size(Size::Progress));
        let track = self.track();
        self.fill(line, i32::MAX, track);
        let (w, seg) = (line[2] - line[0], (line[2] - line[0]) * 3 / 10);
        let x = line[0] - seg + (w + seg) * i32::from(phase) / 255;
        let part = intersect([x, line[1], x + seg, line[3]], line);
        if part[2] > part[0] {
            self.fill(part, i32::MAX, self.faded(self.accent));
        }
    }

    fn ring_progress(&mut self, r: Rect, from: i32, sweep: i32) {
        let Mark { x, y, side } = Mark::new(r, i32::MAX);
        let width = (side / 9).max(self.scale.px16(2));
        let radius = (side - width) / 2;
        let track = self.track();
        ring16(self.t, x, y, radius, width, track, self.smooth);
        if sweep > 0 {
            let color = self.faded(self.accent);
            arc16(self.t, (x, y), radius, width, from, sweep.min(256), color, self.smooth);
        }
    }

    fn field(&mut self, r: Rect, kind: FieldKind) {
        let radius = if kind == FieldKind::Search { i32::MAX } else { self.corner(Corner::Field) };
        if kind == FieldKind::Search {
            self.layer(r, radius, self.p.search_fill_alpha);
        } else {
            self.framed(r, radius, self.faded(self.color(5)), self.faded(self.p.field_line));
        }
        if self.has(State::ERROR) {
            let width = self.line(1);
            self.stroke(r, radius, width, self.p.error);
        }
        self.halo(r, radius);
    }

    fn drop_arrows(&mut self, r: Rect) {
        let b = self.mark(r, 12);
        let color = if self.disabled() { self.color(17) } else { self.color(18) };
        self.polyline(b, &[(27, 37), (50, 14), (73, 37)], 24, color);
        self.polyline(b, &[(27, 63), (50, 86), (73, 63)], 24, color);
    }

    /// A chevron pointing right, or down when `down`.
    fn chevron(&mut self, r: Rect, down: bool, color: Rgb) {
        let b = self.mark(r, 10);
        let points: &[(i32, i32)] = if down { &[(12, 32), (50, 68), (88, 32)] } else { &[(32, 12), (68, 50), (32, 88)] };
        self.polyline(b, points, 26, color);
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
        let (d, radius) = (self.px(2), self.corner(Corner::MenuItem));
        let r = [r[0], r[1] + d, r[2], r[3] - d];
        if self.has(State::OPEN) && !self.disabled() {
            self.layer(r, radius, 31);
        }
        if self.has(State::FOCUSED) && !self.has(State::OPEN) {
            self.ring(r, radius, self.color(4));
        }
    }

    fn menu_item(&mut self, r: Rect) {
        let radius = self.corner(Corner::MenuItem);
        if highlighted(self.state) {
            let face = self.color(13);
            let face = if self.has(State::PUSHED) { mix(face, 0, 26) } else { face };
            self.fill(r, radius, face);
        } else if self.has(State::OPEN) && !self.disabled() {
            let d = self.px(2);
            self.layer([r[0], r[1] + d, r[2], r[3] - d], radius, 31);
        }
        if self.has(State::FOCUSED) && !highlighted(self.state) && !self.disabled() {
            self.ring(r, radius, self.color(4));
        }
    }

    fn elevated(&mut self, r: Rect, corner: Corner, (blur, dy, alpha): m::Shadow, face: Rgb, line: Rgb) {
        let radius = self.corner(corner).min((r[3] - r[1]) / 2).min((r[2] - r[0]) / 2);
        if self.shadows {
            let (blur, dy) = (self.px(blur), self.px(dy));
            soft_shadow(self.t, r, radius, blur, dy, alpha);
        }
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
        let b = self.light(r, face, rim);
        if lit && (self.has(State::HOT) || self.has(State::PUSHED)) {
            let ink = mix(face, 0, m::GLYPH_ALPHA);
            match button {
                CaptionButton::Close => {
                    self.polyline(b, &[(32, 32), (68, 68)], 22, ink);
                    self.polyline(b, &[(68, 32), (32, 68)], 22, ink);
                }
                CaptionButton::Minimize => self.polyline(b, &[(25, 50), (75, 50)], 24, ink),
                CaptionButton::Maximize => {
                    self.polyline(b, &[(25, 50), (75, 50)], 24, ink);
                    self.polyline(b, &[(50, 25), (50, 75)], 24, ink);
                }
                _ => {
                    self.polyline(b, &[(28, 46), (54, 46), (54, 72)], 22, ink);
                    self.polyline(b, &[(72, 54), (46, 54), (46, 28)], 22, ink);
                }
            }
        }
    }

    /// The disc of a window button; the answer is where its glyph goes.
    fn light(&mut self, r: Rect, face: Rgb, rim: Rgb) -> Mark {
        let (b, width) = (square(r, self.px(m::LIGHT_SIZE)), self.line(1));
        self.fill(b, i32::MAX, face);
        self.stroke(b, i32::MAX, width, rim);
        Mark::new(b, i32::MAX)
    }

    fn grey_help(&mut self, r: Rect) {
        let (face, rim) = if self.theme.dark { m::GREY_LIGHT.1 } else { m::GREY_LIGHT.0 };
        let b = self.light(r, face, rim);
        let ink = self.p.text;
        self.polyline(b, &[(36, 35), (44, 26), (58, 26), (64, 37), (50, 51), (50, 59)], 20, ink);
        self.polyline(b, &[(50, 73), (50, 74)], 26, ink);
    }

    /// The band behind the title and the contour of the window, round on the
    /// four corners. Nothing else of the client area is touched: who has
    /// contents there clips them to the bottom corners.
    fn window_back(&mut self, r: Rect, caption: i32, border: i32) {
        let title = self.color(if self.has(State::ACTIVE) { 2 } else { 3 });
        // a maximized window has square corners and no contour
        let radius = if border > 0 { self.px(m::WINDOW_RADIUS) } else { 0 };
        let corners = Corners::top(radius);
        let bottom = (r[1] + border + caption).min(r[3]);
        if caption > 0 {
            fill_round(self.t, [r[0], r[1], r[2], bottom], corners, Brush::Solid(title), self.smooth);
        }
        if border <= 0 {
            return;
        }
        let side = self.color(15);
        self.t.fill([r[0], bottom, r[0] + border, r[3]], side);
        self.t.fill([r[2] - border, bottom, r[2], r[3]], side);
        self.t.fill([r[0], r[3] - border, r[2], r[3]], side);
        let line = mix(title, self.p.contour, self.p.contour_alpha);
        let width = self.line(1);
        stroke_round(self.t, r, Corners::all(radius), width, line, self.smooth);
        if self.p.inner_line_alpha > 0 {
            let old = self.t.clip();
            // only along the top: it fades out with the corners
            self.t.set_clip(intersect(old, [r[0], r[1], r[2], r[1] + radius]));
            let light = mix(title, m::KNOB, self.p.inner_line_alpha);
            stroke_round(self.t, inset(r, width), corners.inner(width), width, light, self.smooth);
            self.t.set_clip(old);
        }
    }

    fn scroll(&mut self, r: Rect, part: ScrollPart, vertical: bool) {
        match part {
            ScrollPart::Track => self.layer(r, 0, 8),
            ScrollPart::Thumb => {
                let (side, end) = (self.px(3), self.px(2));
                let (dx, dy) = if vertical { (side, end) } else { (end, side) };
                let t = [r[0] + dx, r[1] + dy, r[2] - dx, r[3] - dy];
                let alpha = if self.disabled() { 40 } else if self.has(State::PUSHED) || self.has(State::HOT) { 140 } else { 90 };
                self.layer(t, i32::MAX, alpha);
            }
            // this theme has no arrows; a consumer that asks for them gets a mark
            ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
                self.layer(r, 0, 8);
                let b = self.mark(r, 9);
                let start = part == ScrollPart::ArrowStart;
                let tip = if start { 30 } else { 70 };
                let base = 100 - tip;
                let color = if self.disabled() { self.color(17) } else { self.p.tool_icon };
                if vertical {
                    self.polyline(b, &[(15, base), (50, tip), (85, base)], 24, color);
                } else {
                    self.polyline(b, &[(base, 15), (tip, 50), (base, 85)], 24, color);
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
        stroke_round(self.t, r, Corners::NONE, width, face, self.smooth);
        let line = mix(face, self.p.contour, self.p.contour_alpha);
        let width = width.min(self.line(1));
        stroke_round(self.t, r, Corners::NONE, width, line, self.smooth);
    }

    /// A horizontal or a vertical hairline, as the rectangle is shaped.
    fn hairline(&mut self, r: Rect, color: Rgb) {
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let line = self.line(1).min(w).min(h);
        if w >= h {
            let y = mid(r[1], r[3], line);
            self.t.fill([r[0], y, r[2], y + line], color);
        } else {
            let x = mid(r[0], r[2], line);
            self.t.fill([x, r[1], x + line, r[3]], color);
        }
    }

    /// A side-bar, rail or navigation item: a quiet grey behind the current one.
    fn item(&mut self, r: Rect) {
        let radius = self.corner(Corner::SideItem);
        if self.has(State::SELECTED) {
            self.fill(r, radius, self.p.side_selected);
        } else if !self.disabled() && (self.has(State::PUSHED) || self.has(State::HOT)) {
            // less than the current item, which is quiet already
            self.layer(r, radius, if self.has(State::PUSHED) { 12 } else { 6 });
        }
        self.ring(r, radius, self.p.side_bar);
    }

    /// A segment of a capsule, or a tab (the same look).
    fn segment(&mut self, r: Rect, place: Option<Place>) {
        let on = self.has(State::SELECTED) || self.has(State::CHECKED);
        let gap = self.px(2);
        let (pill, radius) = (inset(r, gap), inner(self.corner(Corner::Segment), gap));
        if on {
            let face = self.faded(self.p.segment_on);
            self.lift(pill, radius, 30);
            self.framed(pill, radius, face, mix(face, self.p.ink, self.p.glass_line_alpha));
            self.ring(pill, radius, face);
            return;
        }
        if matches!(place, Some(Place::Middle | Place::Last)) {
            let (d, width) = (self.px(6), self.line(1));
            self.t.fill([r[0], r[1] + d, r[0] + width, r[3] - d], mix(self.p.window, self.p.ink, 45));
        }
        self.feedback(pill, radius);
        self.ring(pill, radius, self.p.window);
    }

    /// A panel a little apart from the window.
    fn panel(&mut self, r: Rect) {
        let radius = self.corner(Corner::Card);
        self.framed(r, radius, self.p.card, self.p.card_line);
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
                let (radius, face) = (self.corner(Corner::Fab), self.pressed(self.faded(self.accent)));
                self.fill(r, radius, face);
                self.halo(r, radius);
            }
            Common::ToolGroup => {
                // around the corners of its buttons
                let radius = self.corner(Corner::IconButton).saturating_add(self.px(self.theme.size(Size::ToolGroupPad)));
                self.glass(r, radius, p.glass);
            }
            Common::Switch { position } => self.switch(r, position),
            Common::SliderTrack { value } => self.bar(self.band(r, m::SLIDER_LINE), value),
            Common::SliderThumb => self.slider_thumb(r),
            Common::Progress { value } => self.bar(self.band(r, self.theme.size(Size::Progress)), value),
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
            Common::Tab(_) => self.segment(r, None),
            Common::TabPanel | Common::TaskPaneBody => self.panel(r),
            Common::SegmentTrack => self.layer(r, self.corner(Corner::Segment), 20),
            Common::Segment(place) => self.segment(r, Some(place)),
            Common::Chip => {
                let on = self.has(State::CHECKED) || self.has(State::SELECTED);
                let radius = self.corner(Corner::Chip);
                self.layer(r, radius, if on { 36 } else { 15 });
                self.feedback(r, radius);
                self.halo(r, radius);
            }
            Common::Badge => {
                let face = self.faded(self.accent);
                self.fill(r, i32::MAX, face);
            }
            Common::Card(kind) => {
                let radius = self.corner(Corner::Card);
                match kind {
                    CardKind::Elevated => self.elevated(r, Corner::Card, m::CARD_SHADOW, p.view, p.card_line),
                    CardKind::Filled | CardKind::Outlined | CardKind::Pane => self.framed(r, radius, p.view, p.card_line),
                }
                self.feedback(r, radius);
                self.halo(r, radius);
            }
            Common::ListRow => {
                let radius = self.corner(Corner::Row);
                if self.has(State::SELECTED) {
                    let face = if emphasized(self.state) { self.color(13) } else { p.side_selected };
                    self.fill(r, radius, face);
                    self.ring(r, radius, face);
                } else {
                    self.feedback(r, radius);
                    self.ring(r, radius, p.view);
                }
            }
            Common::ColumnHeader(place) => {
                self.t.fill(r, self.color(5));
                self.feedback(r, 0);
                let (line, d) = (self.line(1), self.px(4));
                if !place.is_last() {
                    self.t.fill([r[2] - line, r[1] + d, r[2], r[3] - d], p.line);
                }
                self.t.fill([r[0], r[3] - line, r[2], r[3]], p.line);
                self.ring(r, 0, p.view);
            }
            Common::Divider => self.hairline(r, p.line),
            // on whatever is behind: the window, a pane or a card
            Common::ToolBar => {}
            Common::CommandBar | Common::TaskPane => self.t.fill(r, self.color(15)),
            Common::StatusBar | Common::NavigationBar => {
                self.t.fill(r, self.color(15));
                self.t.fill([r[0], r[1], r[2], r[1] + self.line(1)], p.line);
            }
            // to the edge of the window, without a divider
            Common::SideBar => self.t.fill(r, p.side_bar),
            Common::SideItem => self.item(r),
            Common::RailItem | Common::NavigationItem => {
                let d = self.px(2);
                self.item([r[0] + d, r[1], r[2] - d, r[3]]);
            }
            Common::PopupList => self.elevated(r, Corner::Menu, m::MENU_SHADOW, self.color(4), p.menu_line),
            Common::Tooltip => self.elevated(r, Corner::Tooltip, m::CARD_SHADOW, p.menu, p.menu_line),
            Common::MenuTitle => self.menu_title(r),
            Common::Dialog { .. } => self.elevated(r, Corner::Dialog, m::DIALOG_SHADOW, p.menu, p.menu_line),
            Common::Snackbar => self.elevated(r, Corner::Snackbar, m::CARD_SHADOW, p.menu, p.menu_line),
            Common::Scrim => blend_round(self.t, r, Corners::NONE, 0, m::SCRIM_ALPHA, self.smooth),
            Common::ExpanderHeader => {
                let (radius, line) = (self.corner(Corner::Card), self.line(1));
                let corners = if self.has(State::OPEN) { Corners::top(radius) } else { Corners::all(radius) };
                fill_round(self.t, r, corners, Brush::Solid(p.card), self.smooth);
                stroke_round(self.t, r, corners, line, p.card_line, self.smooth);
                self.feedback(r, radius);
                self.ring(r, radius, p.card);
            }
            Common::ExpanderBody => {
                let (corners, line) = (Corners::bottom(self.corner(Corner::Card)), self.line(1));
                fill_round(self.t, r, corners, Brush::Solid(p.card), self.smooth);
                // the header already draws the line on top
                let old = self.t.clip();
                self.t.set_clip(intersect(old, r));
                stroke_round(self.t, [r[0], r[1] - line, r[2], r[3]], corners, line, p.card_line, self.smooth);
                self.t.set_clip(old);
            }
            Common::TreeToggle => {
                let color = if self.disabled() { self.color(17) } else if emphasized(self.state) { self.color(14) } else { p.text_dim };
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
                        let width = self.line(1);
                        self.stroke(b, i32::MAX, width, self.faded(self.accent));
                    }
                    self.ring(b, i32::MAX, p.view);
                }
            }
            Common::TaskPaneHeader => {
                let radius = self.corner(Corner::Row);
                self.feedback(r, radius);
                self.ring(r, radius, p.window);
            }
            Common::NavButton => {
                let face = self.pressed(self.faded(p.glass));
                self.glass(r, i32::MAX, face);
                self.halo(r, i32::MAX);
            }
            Common::Breadcrumb => {
                let radius = self.corner(Corner::Field);
                self.framed(r, radius, p.field, p.field_line);
                self.halo(r, radius);
            }
            Common::BreadcrumbSegment => {
                let radius = self.corner(Corner::Field);
                self.feedback(r, radius);
                self.ring(r, radius, p.field);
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
    let mut pen = Pen {
        theme,
        p: theme.palette(),
        scale: theme.tuning().scale,
        smooth: if theme.effect(Effect::Smooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth },
        shadows: theme.effect(Effect::Shadow) != 0,
        accent: theme.color(ColorRole::Accent),
        on_accent: theme.color(ColorRole::OnAccent),
        t,
        state,
        colors,
    };
    let p = pen.p;
    match part {
        Part::DialogFace => pen.t.fill(r, pen.color(15)),
        Part::PushButton => {
            let accent = pen.has(State::DEFAULT);
            pen.button(r, accent);
        }
        Part::CheckBox => pen.check(r, false),
        Part::RadioButton => pen.check(r, true),
        Part::GroupBox => pen.panel(r),
        Part::FieldFrame => {
            let line = if pen.has(State::ERROR) { p.error } else { pen.faded(p.field_line) };
            let (radius, width) = (pen.corner(Corner::Field), pen.line(1));
            pen.stroke(r, radius, width, line);
            pen.halo(r, radius);
        }
        Part::DropButton => pen.drop_arrows(r),
        Part::Scroll { part, vertical } => pen.scroll(r, part, vertical),
        Part::SizeGrip => {
            let b = Mark::new(r, i32::MAX);
            for from in [20, 45, 70] {
                pen.polyline(b, &[(from, 90), (90, from)], 16, p.text_dim);
            }
        }
        Part::FocusRect => {
            let (radius, width) = (pen.corner(Corner::Check), pen.line(m::FOCUS_RING));
            pen.stroke(r, radius, width, mix(p.window, pen.accent, m::FOCUS_ALPHA));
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
            pen.elevated(r, Corner::Menu, m::MENU_SHADOW, face, p.menu_line);
        }
        Part::MenuSeparator => {
            let side = pen.px(9).min((r[2] - r[0]) / 4);
            pen.hairline([r[0] + side, r[1], r[2] - side, r[3]], mix(pen.color(4), p.ink, 30));
        }
        Part::MenuCheck => {
            let b = pen.mark(r, 12);
            let ink = pen.menu_ink();
            pen.polyline(b, &[(15, 52), (40, 78), (85, 22)], 28, ink);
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
