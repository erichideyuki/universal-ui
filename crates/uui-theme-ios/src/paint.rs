// SPDX-License-Identifier: MPL-2.0

//! The drawing of every part. Rectangles come from the components; state is
//! theirs, only the pixels are decided here.

use uui_scene::shape::{Brush, Corners, Smoothing, arc16, disc16, inset, intersect, is_empty, line16, mix, ring16, shadow, square, stroke_round, fill_round};
use uui_scene::{Mask, MaskDepth, Scale, fit, mid};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, Edge, Effect, FieldKind, IconButtonKind, Part,
    Place, Rect, Rgb, ScrollPart, Size, State, Style, Target, Theme, Token, draw_edge, rgb,
};

use crate::cupertino::{self as c, Argb, argb};
use crate::squircle::{self, Veil, wash};
use crate::{Ios, held, measures as m, toggled};

/// True for a button filled with the accent.
pub(crate) fn is_filled(kind: ButtonKind, state: State) -> bool {
    kind == ButtonKind::Filled || (kind != ButtonKind::Text && state.has(State::DEFAULT))
}

/// What a part needs to paint itself.
struct Pen<'a> {
    theme: &'a Ios,
    p: &'a crate::Palette,
    scale: Scale,
    smooth: Smoothing,
    shadows: bool,
    accent: Rgb,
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

/// Two layers as one, so that a shape is painted once: `top` over `bottom`.
fn layers(bottom: Argb, top: Argb) -> Argb {
    if top.alpha() == 0 {
        return bottom;
    }
    let (over, under) = (u32::from(top.alpha()) * 255, u32::from(bottom.alpha()) * (255 - u32::from(top.alpha())));
    let whole = over + under;
    let part = |i: u32| (((top.0 >> i & 255) * over + (bottom.0 >> i & 255) * under + whole / 2) / whole) << i;
    argb(part(16) | part(8) | part(0), ((whole + 127) / 255) as u8)
}

/// `radius` less `d`; a capsule stays a capsule.
fn inner(radius: i32, d: i32) -> i32 {
    Corners::all(radius).inner(d).tl
}

impl Pen<'_> {
    fn color(&self, index: usize) -> Rgb {
        rgb(self.colors.get(index).copied().unwrap_or(self.theme.colors[index]))
    }

    fn has(&self, s: State) -> bool {
        self.state.has(s)
    }

    fn disabled(&self) -> bool {
        self.has(State::DISABLED)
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

    /// Radius of a button: the small and the medium sizes of the original are
    /// capsules, unless the app chose a radius.
    fn button_radius(&self, r: Rect) -> i32 {
        let own = self.theme.tuning().get(Token::Corner(Corner::Button)).is_none();
        if own && r[3] - r[1] < self.px(c::BUTTON) { i32::MAX } else { self.corner(Corner::Button) }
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

    // ----- surfaces -----

    fn fill(&mut self, r: Rect, radius: i32, color: Rgb) {
        self.tint(r, radius, argb(color, 255));
    }

    /// Fills with a colour that may let what is behind through.
    fn tint(&mut self, r: Rect, radius: i32, color: Argb) {
        match circle(r, radius) {
            Some((x, y, side)) => disc16(&mut Veil { target: self.t, alpha: color.alpha() }, x, y, side * 8, color.rgb(), self.smooth),
            None => squircle::fill(self.t, r, Corners::all(radius), Brush::Solid(color.rgb()), color.alpha(), self.smooth),
        }
    }

    /// A line `width` display pixels thick inside the border of `r`.
    fn stroke(&mut self, r: Rect, radius: i32, width: i32, color: Argb) {
        match circle(r, radius) {
            Some((x, y, side)) if side > 2 * width => {
                ring16(&mut Veil { target: self.t, alpha: color.alpha() }, x, y, side * 8 - width * 8, width * 16, color.rgb(), self.smooth);
            }
            _ => squircle::stroke(self.t, r, Corners::all(radius), width, (color.rgb(), color.alpha()), self.smooth),
        }
    }

    /// The thinnest line there is, one pixel of the display at any scale, in
    /// the middle of `r` along its longest side.
    fn hairline(&mut self, r: Rect, color: Argb) {
        let line = if r[2] - r[0] >= r[3] - r[1] {
            let y = mid(r[1], r[3], 1);
            [r[0], y, r[2], y + 1]
        } else {
            let x = mid(r[0], r[2], 1);
            [x, r[1], x + 1, r[3]]
        };
        wash(self.t, line, color.rgb(), color.alpha());
    }

    /// The shadow of `r`, outside it.
    fn cast(&mut self, r: Rect, radius: i32, (blur, dy, alpha): m::Shadow) {
        if self.shadows {
            let radius = radius.min((r[3] - r[1]) / 2).min((r[2] - r[0]) / 2);
            let (blur, down) = (self.px(blur), self.px(dy));
            soft_shadow(self.t, r, radius, blur, down, alpha);
        }
    }

    /// A surface that floats.
    fn floating(&mut self, r: Rect, corner: Corner, face: Rgb) {
        let radius = self.corner(corner);
        self.cast(r, radius, m::MENU_SHADOW);
        self.fill(r, radius, face);
        self.stroke(r, radius, 1, self.p.menu_line);
    }

    /// The hairline of what is told from its surroundings by a shadow, where the
    /// shadow is not seen: over a dark view, or without shadows.
    fn raised_line(&mut self, r: Rect, radius: i32) {
        if self.theme.dark || !self.shadows {
            self.stroke(r, radius, 1, self.p.menu_line);
        }
    }

    // ----- states -----

    /// The pointer over, or a press on, what has no face at rest.
    fn feedback(&mut self, r: Rect, radius: i32) {
        if self.disabled() {
            return;
        }
        if self.has(State::PUSHED) {
            self.tint(r, radius, self.p.fills[1]);
        } else if self.has(State::HOT) {
            self.tint(r, radius, self.p.fills[3]);
        }
    }

    /// A face with the layer of the pointer over it.
    fn hot(&self, face: Argb) -> Argb {
        let over = self.has(State::HOT) && !self.has(State::PUSHED) && !self.disabled();
        layers(face, argb(self.p.ink, if over { m::HOT_ALPHA } else { 0 }))
    }

    fn focus(&self) -> Argb {
        argb(c::focus_color(self.accent), c::FOCUS_OPACITY)
    }

    /// The focus ring inside `r`: of a row, a tab or a segment.
    fn ring(&mut self, r: Rect, radius: i32) {
        if self.has(State::FOCUSED) && !self.disabled() {
            let width = self.line(c::FOCUS_RING);
            self.stroke(r, radius, width, self.focus());
        }
    }

    /// The focus ring around a control: outside `r`, where it covers nothing of
    /// it.
    fn halo(&mut self, r: Rect, radius: i32) {
        if self.has(State::FOCUSED) && !self.disabled() {
            let width = self.px(c::FOCUS_RING);
            self.stroke(inset(r, -width), inner(radius, -width), width, self.focus());
        }
    }

    // ----- controls -----

    /// The face of a button. Held, it fades to 0.4.
    fn face(&mut self, r: Rect, radius: i32, face: Argb) {
        let face = if self.disabled() {
            self.p.fills[2]
        } else if self.has(State::PUSHED) {
            face.times(c::PRESSED_OPACITY)
        } else {
            face
        };
        self.tint(r, radius, self.hot(face));
        self.halo(r, radius);
    }

    /// The accent at the opacity of a tinted button.
    fn tinted(&self) -> Argb {
        argb(self.accent, c::TINTED_OPACITY[usize::from(self.theme.dark)])
    }

    fn button(&mut self, r: Rect, kind: ButtonKind) {
        let radius = self.button_radius(r);
        if is_filled(kind, self.state) {
            return self.face(r, radius, argb(self.accent, 255));
        }
        match kind {
            ButtonKind::Text => {
                // nothing at rest; held, only the label fades
                if toggled(self.state) && !self.disabled() {
                    self.tint(r, radius, self.tinted());
                }
                if !self.has(State::PUSHED) {
                    self.feedback(r, radius);
                }
                self.halo(r, radius);
            }
            ButtonKind::Elevated => {
                // a face that lets the shadow through would show its middle
                if !self.has(State::PUSHED) && !self.disabled() {
                    self.cast(r, radius, m::CARD_SHADOW);
                }
                self.face(r, radius, argb(self.p.view, 255));
                if !self.has(State::PUSHED) && !self.disabled() {
                    self.raised_line(r, radius);
                }
            }
            _ => {
                let on = kind == ButtonKind::Tonal || toggled(self.state);
                self.face(r, radius, if on { self.tinted() } else { self.p.fills[2] });
            }
        }
    }

    fn icon_button(&mut self, r: Rect, kind: IconButtonKind) {
        let radius = self.corner(Corner::IconButton);
        let on = toggled(self.state);
        match kind {
            IconButtonKind::Filled => self.face(r, radius, argb(self.accent, 255)),
            IconButtonKind::Tonal => self.face(r, radius, self.tinted()),
            _ if on && !self.disabled() => self.face(r, radius, self.tinted()),
            IconButtonKind::Outlined => self.face(r, radius, self.p.fills[2]),
            IconButtonKind::Standard => {
                if !self.has(State::PUSHED) {
                    self.feedback(r, radius);
                }
                self.halo(r, radius);
            }
        }
    }

    /// The face of a check box or a radio button that is on.
    fn check_fill(&self) -> Rgb {
        let own = c::SYSTEM_BLUE.get(self.theme.dark).rgb();
        if self.accent == own { c::CHECK_FILL.get(self.theme.dark).rgb() } else { self.accent }
    }

    fn check(&mut self, r: Rect, radio: bool) {
        let dark = self.theme.dark;
        let (size, corner) = if radio { (Size::Radio, i32::MAX) } else { (Size::Check, self.corner(Corner::Check)) };
        let b = square(r, self.px(self.theme.size(size)));
        let mark = Mark::new(b, i32::MAX);
        let mixed = !radio && self.has(State::MIXED);
        let on = self.has(State::CHECKED) || mixed;
        if on && !self.disabled() {
            let face = self.check_fill();
            self.fill(b, corner, face);
        } else if dark {
            let (top, bottom) = c::CHECK_DARK_FACE[usize::from(self.disabled())];
            let brush = Brush::Vertical(mix(self.p.view, m::KNOB, top), mix(self.p.view, m::KNOB, bottom));
            squircle::fill(self.t, b, Corners::all(corner), brush, 255, self.smooth);
        } else {
            // disabled, the white has half of its opacity
            self.tint(b, corner, argb(m::KNOB, if self.disabled() { 128 } else { 255 }));
        }
        if !on || self.disabled() {
            let line = match (radio, self.disabled()) {
                (false, false) => c::CHECK_LINE.get(dark),
                (false, true) => c::CHECK_LINE_DISABLED,
                (true, false) => c::RADIO_LINE.get(dark),
                // a line of 0.3 in the original: a whole pixel would show more
                // than the line of a button that can be pressed
                (true, true) => c::RADIO_LINE_DISABLED.times(77),
            };
            let line = if self.has(State::HOT) && !self.disabled() { argb(self.p.ink, 90) } else { line };
            self.stroke(b, corner, 1, line);
        }
        let held = self.has(State::PUSHED) && !self.disabled();
        let overlay = argb(self.p.ink, c::CHECK_PRESSED);
        // under the dot of a radio button, over the tick of a check box
        if held && radio {
            self.tint(b, corner, overlay);
        }
        if on {
            let ink = if self.disabled() {
                c::CHECK_MARK_DISABLED.get(dark).over(mix(self.p.view, m::KNOB, if dark { 28 } else { 128 }))
            } else {
                match self.theme.given(ColorRole::OnAccent) {
                    Some(own) => own,
                    None => c::CHECK_MARK.get(dark).rgb(),
                }
            };
            if radio {
                disc16(self.t, mark.x, mark.y, mark.side * c::RADIO_DOT / 2000, ink, self.smooth);
            } else {
                self.polyline(mark, if mixed { &c::CHECK_DASH } else { &c::CHECK_TICK }, c::CHECK_STROKE * 16 * self.theme.size(Size::Check) / c::CHECK, ink);
            }
        }
        if held && !radio {
            self.tint(b, corner, overlay);
        } else {
            self.tint(b, corner, self.hot(argb(0, 0)));
        }
        self.halo(b, corner);
    }

    fn switch(&mut self, r: Rect, position: u16) {
        let track = self.band(r, self.theme.size(Size::SwitchHeight));
        let share = i32::from(position.min(1000));
        let whole = if self.disabled() { c::SWITCH_DISABLED_OPACITY } else { 255 };
        let part = |share: i32| (share * i32::from(whole) / 1000) as u8;
        let face = layers(self.p.fills[1].times(part(1000 - share)), argb(self.p.switch_on, part(share)));
        self.tint(track, i32::MAX, self.hot(face));
        // all in sixteenths: the thumb is 1.5 from the track on every side
        let height = (track[3] - track[1]) * 16;
        let side = height * c::THUMB / c::SWITCH.1;
        let gap = (height - side) / 2;
        let longer = if self.has(State::PUSHED) && !self.disabled() { self.scale.px16(c::THUMB_EXTENSION) } else { 0 };
        let travel = ((track[2] - track[0]) * 16 - 2 * gap - side - longer).max(0);
        let from = track[0] * 16 + gap + side / 2 + travel * share / 1000;
        let y = track[1] * 8 + track[3] * 8;
        let half = self.scale.px16(1) / 2;
        if self.shadows {
            // the original cuts the shadow at the border of the track
            self.knob((from, from + longer), y, side + 2 * half, argb(0, c::THUMB_BORDER));
            self.knob((from, from + longer), y + gap, side, argb(0, c::SWITCH_SHADOWS[0].2 / 2 + c::SWITCH_SHADOWS[1].2));
        }
        let face = if self.disabled() { mix(self.p.view, m::KNOB, whole) } else { m::KNOB };
        self.knob((from, from + longer), y, side, argb(face, 255));
        self.halo(track, i32::MAX);
    }

    /// A round knob, `side` wide, longer when its two middles differ.
    fn knob(&mut self, (from, to): (i32, i32), y: i32, side: i32, color: Argb) {
        let mut veil = Veil { target: self.t, alpha: color.alpha() };
        if from == to {
            disc16(&mut veil, from, y, side / 2, color.rgb(), self.smooth);
        } else {
            line16(&mut veil, (from, y), (to, y), side, color.rgb(), self.smooth);
        }
    }

    fn slider_thumb(&mut self, r: Rect) {
        let b = square(r, self.px(self.theme.size(Size::SliderThumb)));
        self.cast(b, i32::MAX, m::KNOB_SHADOW);
        let Mark { x, y, side } = Mark::new(b, i32::MAX);
        if self.shadows {
            // the two shadows with hardly a blur, in the place of the nearer one
            let down = self.scale.px16(c::SLIDER_SHADOWS[1].0);
            self.knob((x, x), y + down, side, argb(0, c::SLIDER_SHADOWS[1].2));
        }
        let ink = if self.has(State::PUSHED) { 20 } else if self.has(State::HOT) { 10 } else { 0 };
        self.knob((x, x), y, side, argb(mix(m::KNOB, 0, if self.disabled() { 0 } else { ink }), 255));
        self.halo(b, i32::MAX);
    }

    /// The thin line of a slider; the part with the accent ends under the middle
    /// of the thumb. Both have round ends.
    fn slider_track(&mut self, r: Rect, value: u16) {
        let line = self.band(r, c::SLIDER_LINE);
        let thumb = self.px(self.theme.size(Size::SliderThumb)).min(r[2] - r[0]);
        let x = r[0] + thumb / 2 + (r[2] - r[0] - thumb) * i32::from(value.min(1000)) / 1000;
        self.tint([x, line[1], line[2], line[3]], i32::MAX, self.p.fills[0]);
        let face = self.on_fill();
        self.tint([line[0], line[1], x, line[3]], i32::MAX, face);
    }

    /// The accent of a slider or a progress bar.
    fn on_fill(&self) -> Argb {
        argb(self.accent, if self.disabled() { 128 } else { 255 })
    }

    /// A rounded track filled from the left up to `value` thousandths.
    fn bar(&mut self, r: Rect, value: u16) {
        self.tint(r, i32::MAX, self.p.fills[0]);
        let w = (r[2] - r[0]) * i32::from(value.min(1000)) / 1000;
        if w > 0 {
            let to = r[0] + w.max(r[3] - r[1]).min(r[2] - r[0]);
            self.tint([r[0], r[1], to, r[3]], i32::MAX, self.on_fill());
        }
    }

    fn busy(&mut self, r: Rect, phase: u8) {
        let line = self.band(r, self.theme.size(Size::Progress));
        self.tint(line, i32::MAX, self.p.fills[0]);
        let (w, seg) = (line[2] - line[0], (line[2] - line[0]) * 3 / 10);
        let x = line[0] - seg + (w + seg) * i32::from(phase) / 255;
        let part = intersect([x, line[1], x + seg, line[3]], line);
        if !is_empty(part) {
            self.tint(part, i32::MAX, self.on_fill());
        }
    }

    fn progress_ring(&mut self, r: Rect, value: u16) {
        let Mark { x, y, side } = Mark::new(r, i32::MAX);
        let width = (side / 8).max(self.scale.px16(2));
        let radius = (side - width) / 2;
        let back = self.p.fills[0];
        ring16(&mut Veil { target: self.t, alpha: back.alpha() }, x, y, radius, width, back.rgb(), self.smooth);
        let sweep = i32::from(value.min(1000)) * 256 / 1000;
        if sweep > 0 {
            let face = self.on_fill();
            arc16(&mut Veil { target: self.t, alpha: face.alpha() }, (x, y), radius, width, 0, sweep, face.rgb(), self.smooth);
        }
    }

    /// The activity indicator: eight ticks, from a third of the radius to the
    /// whole of it, a fifth of it wide.
    fn ticks(&mut self, r: Rect, phase: u8) {
        let Mark { x, y, side } = Mark::new(r, i32::MAX);
        let radius = side / 2;
        let half = radius / 10;
        let (near, far) = (radius / 3 + half, radius - half);
        let ahead = usize::from(phase) * 8 / 256;
        let color = c::TICK.get(self.theme.dark).rgb();
        // 181 / 256 is the sine of 45 degrees
        let turned = |v: i32, i: usize| {
            let d = (v * 181 + 128) / 256;
            let (dx, dy) = [(0, -v), (d, -d), (v, 0), (d, d), (0, v), (-d, d), (-v, 0), (-d, -d)][i];
            (x + dx, y + dy)
        };
        for i in 0..8 {
            let alpha = c::TICK_ALPHA[(i + 8 - ahead) % 8];
            line16(&mut Veil { target: self.t, alpha }, turned(near, i), turned(far, i), 2 * half, color, self.smooth);
        }
    }

    fn field(&mut self, r: Rect, kind: FieldKind) {
        let radius = if kind == FieldKind::Search { self.search_radius() } else { self.corner(Corner::Field) };
        if kind == FieldKind::Outlined {
            let face = match self.color(5) {
                _ if self.disabled() => self.p.field_disabled,
                view if view == self.p.view => self.p.field,
                other => other,
            };
            self.fill(r, radius, face);
        } else {
            self.tint(r, radius, self.p.fills[2]);
        }
        self.field_line(r, radius, kind == FieldKind::Outlined);
        self.halo(r, radius);
    }

    /// Radius of a search field, unless the app chose one for the fields.
    fn search_radius(&self) -> i32 {
        let own = self.theme.tuning().get(Token::Corner(Corner::Field)).is_none();
        if own { self.px(c::SEARCH_CORNER) } else { self.corner(Corner::Field) }
    }

    /// The face of a group: the view, or the next background when the group
    /// stands on another one, which has the colour of the view.
    fn group_face(&self) -> Rgb {
        if self.has(State::NESTED) { self.p.nested } else { self.p.view }
    }

    /// An inset group.
    fn group(&mut self, r: Rect) {
        self.fill(r, self.corner(Corner::Card), self.group_face());
    }

    fn field_line(&mut self, r: Rect, radius: i32, line: bool) {
        if self.has(State::ERROR) {
            let width = self.line(1);
            self.stroke(r, radius, width, argb(self.p.error, 255));
        } else if line {
            let hot = self.has(State::HOT) && !self.disabled();
            self.stroke(r, radius, 1, if hot { argb(self.p.ink, 110) } else { self.p.field_line });
        }
    }

    /// The two chevrons of a button that opens a list.
    fn drop_arrows(&mut self, r: Rect) {
        let b = self.mark(r, 14);
        let color = if self.disabled() { self.color(17) } else { self.theme.held(self.theme.color(ColorRole::Link), self.state) };
        self.polyline(b, &[(27, 36), (50, 13), (73, 36)], 28, color);
        self.polyline(b, &[(27, 64), (50, 87), (73, 64)], 28, color);
    }

    /// A chevron pointing right, or down when `down`.
    fn chevron(&mut self, r: Rect, down: bool, color: Rgb) {
        let b = self.mark(r, 12);
        let points: &[(i32, i32)] = if down { &[(10, 30), (50, 70), (90, 30)] } else { &[(30, 10), (70, 50), (30, 90)] };
        self.polyline(b, points, 32, color);
    }

    // ----- menus -----

    fn menu_item(&mut self, r: Rect, radius: i32) {
        if self.disabled() {
            return;
        }
        let [pushed, focused, hot] = c::MENU_LAYER_ALPHA;
        // what the keyboard is on, or what is open; the pointer alone shows less
        let current = self.has(State::SELECTED) || self.has(State::OPEN) || self.has(State::EMPHASIZED);
        let alpha = if self.has(State::PUSHED) {
            pushed
        } else if current {
            focused
        } else if self.has(State::HOT) {
            hot
        } else {
            0
        };
        self.tint(r, radius, argb(c::MENU_LAYER.get(self.theme.dark).rgb(), alpha));
        if !current {
            self.ring(r, radius);
        }
    }

    // ----- the window -----

    /// A neutral disc with its sign, which is always there: without the colours
    /// of another system, the sign is what tells the buttons apart.
    fn window_button(&mut self, r: Rect, button: CaptionButton) {
        if button == CaptionButton::SystemMenu {
            return;
        }
        let b = square(r, self.px(m::BUTTON_SIZE));
        let live = self.has(State::ACTIVE) || self.has(State::HOT) || self.has(State::PUSHED);
        let look = if self.disabled() || !live { 0 } else if self.has(State::PUSHED) { 3 } else if self.has(State::HOT) { 2 } else { 1 };
        let face = self.p.buttons[look];
        self.fill(b, i32::MAX, face);
        let b = Mark::new(b, i32::MAX);
        let ink = mix(face, self.p.text, if look == 0 { 90 } else if look == 1 { 170 } else { 230 });
        let w = 22;
        match button {
            CaptionButton::Close => {
                self.polyline(b, &[(33, 33), (67, 67)], w, ink);
                self.polyline(b, &[(67, 33), (33, 67)], w, ink);
            }
            CaptionButton::Minimize => self.polyline(b, &[(28, 50), (72, 50)], w, ink),
            CaptionButton::Maximize => {
                self.polyline(b, &[(52, 31), (69, 31), (69, 48)], w, ink);
                self.polyline(b, &[(48, 69), (31, 69), (31, 52)], w, ink);
            }
            CaptionButton::Restore => {
                self.polyline(b, &[(56, 27), (56, 44), (73, 44)], w, ink);
                self.polyline(b, &[(44, 73), (44, 56), (27, 56)], w, ink);
            }
            _ => {
                self.polyline(b, &[(37, 37), (43, 28), (57, 28), (63, 38), (50, 50), (50, 58)], 20, ink);
                self.polyline(b, &[(50, 72), (50, 73)], 26, ink);
            }
        }
    }

    /// The band behind the title and the contour of the window, round on the
    /// four corners. Nothing else of the client area is touched: the host
    /// clips the contents of the bottom corners, with arcs.
    fn window_back(&mut self, r: Rect, caption: i32, border: i32) {
        let title = self.color(if self.has(State::ACTIVE) { 2 } else { 3 });
        // a maximized window has square corners and no contour
        let radius = if border > 0 { self.px(m::WINDOW_RADIUS) } else { 0 };
        let corners = Corners::top(radius);
        let bottom = (r[1] + border + caption).min(r[3]);
        fill_round(self.t, [r[0], r[1], r[2], bottom], corners, Brush::Solid(title), self.smooth);
        if border <= 0 {
            return;
        }
        let side = self.color(15);
        self.t.fill([r[0], bottom, r[0] + border, r[3]], side);
        self.t.fill([r[2] - border, bottom, r[2], r[3]], side);
        self.t.fill([r[0], r[3] - border, r[2], r[3]], side);
        let width = self.line(1);
        stroke_round(self.t, r, Corners::all(radius), width, self.p.contour, self.smooth);
    }

    fn window_border(&mut self, r: Rect, _: BorderKind, width: i32) {
        let face = self.color(15);
        stroke_round(self.t, r, Corners::NONE, width, face, self.smooth);
        let width = width.min(self.line(1));
        stroke_round(self.t, r, Corners::NONE, width, self.p.contour, self.smooth);
    }

    fn scroll(&mut self, r: Rect, part: ScrollPart, vertical: bool) {
        match part {
            // only the thumb shows
            ScrollPart::Track => {}
            ScrollPart::Thumb => {
                let live = !self.disabled() && (self.has(State::PUSHED) || self.has(State::HOT));
                let thick = self.px(if live { c::SCROLL_THUMB.1 } else { c::SCROLL_THUMB.0 });
                let gap = self.px(c::SCROLL_MARGIN);
                // it keeps to the far side and grows towards the contents
                let b = if vertical {
                    [r[2] - gap - thick, r[1] + gap, r[2] - gap, r[3] - gap]
                } else {
                    [r[0] + gap, r[3] - gap - thick, r[2] - gap, r[3] - gap]
                };
                let color = c::SCROLL_BAR.get(self.theme.dark);
                self.tint(intersect(b, r), i32::MAX, if self.disabled() { color.times(100) } else { color });
            }
            // this theme has no arrows; a consumer that asks for them gets a mark
            ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
                let b = self.mark(r, 9);
                let tip = if part == ScrollPart::ArrowStart { 30 } else { 70 };
                let base = 100 - tip;
                let color = if self.disabled() { self.color(17) } else { self.p.text_dim };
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
        let (face, light, dark) = (self.color(15), self.color(20), self.p.text_disabled);
        let layer = [(light, dark), (dark, light)];
        draw_edge(self.t, r, e, layer, layer, face);
    }

    // ----- the other common parts -----

    /// An item of a side bar or of a rail.
    fn item(&mut self, r: Rect) {
        let radius = self.corner(Corner::SideItem);
        if self.has(State::SELECTED) && !self.disabled() {
            self.tint(r, radius, self.p.fills[0]);
        } else {
            self.feedback(r, radius);
        }
        self.ring(r, radius);
    }

    /// A segment of a sliding control, or a tab (the same look).
    fn segment(&mut self, r: Rect, place: Place) {
        let gap = self.px(c::SEGMENT_GAP);
        // the corner of the thumb is that of the track less the gap
        let (pill, radius) = (inset(r, gap), inner(self.corner(Corner::Segment), gap));
        if self.has(State::SELECTED) || self.has(State::CHECKED) {
            let old = self.t.clip();
            // the shadow of the thumb does not leave its segment
            self.t.set_clip(intersect(old, r));
            self.cast(pill, radius, m::SEGMENT_SHADOW);
            if self.shadows {
                self.tint(inset(pill, -1), radius.saturating_add(1), argb(0, c::THUMB_BORDER));
            }
            self.t.set_clip(old);
            let face = self.p.segment_on;
            self.fill(pill, radius, if self.disabled() { mix(self.p.window, face, 128) } else { face });
            self.ring(pill, radius);
            return;
        }
        // no line beside the chosen one, on either side
        if matches!(place, Place::Middle | Place::Last) && !self.has(State::AFTER_SELECTED) {
            let (d, width) = (gap + self.px(c::SEGMENT_LINE_INSET), self.line(1));
            wash(self.t, [r[0], r[1] + d, r[0] + width, r[3] - d], c::SEGMENT_LINE.rgb(), c::SEGMENT_LINE.alpha());
        }
        if self.has(State::HOT) && !self.has(State::PUSHED) {
            self.feedback(pill, radius);
        }
        self.ring(pill, radius);
    }

    /// A band across the window with a hairline on the side of the contents.
    fn band_bar(&mut self, r: Rect, top: bool) {
        self.t.fill(r, self.p.bar);
        let y = if top { r[1] } else { r[3] - 1 };
        self.hairline([r[0], y, r[2], y + 1], self.p.bar_line);
    }

    fn day(&mut self, r: Rect) {
        // a little apart from its neighbours
        let b = inset(square(r, i32::MAX), self.px(3).min((r[2] - r[0]).min(r[3] - r[1]) / 8));
        if self.has(State::SELECTED) {
            let face = argb(self.accent, if self.disabled() { 100 } else { 255 });
            self.tint(b, i32::MAX, self.hot(face));
        } else {
            self.feedback(b, i32::MAX);
        }
        self.halo(b, i32::MAX);
    }

    fn common(&mut self, r: Rect, common: Common) -> Drawn {
        let (p, group) = (self.p, self.group_face());
        match common {
            Common::Button(kind) => self.button(r, kind),
            Common::IconButton(kind) => self.icon_button(r, kind),
            Common::Fab => {
                let radius = self.corner(Corner::Fab);
                if !self.has(State::PUSHED) && !self.disabled() {
                    self.cast(r, radius, m::CARD_SHADOW);
                }
                self.face(r, radius, argb(self.accent, 255));
            }
            // the buttons of a bar stand on the bar
            Common::ToolGroup => {}
            Common::Switch { position } => self.switch(r, position),
            Common::SliderTrack { value } => self.slider_track(r, value),
            Common::SliderThumb => self.slider_thumb(r),
            Common::Progress { value } => self.bar(self.band(r, self.theme.size(Size::Progress)), value),
            Common::ProgressBusy { phase } => self.busy(r, phase),
            Common::ProgressRing { value } => self.progress_ring(r, value),
            Common::ProgressRingBusy { phase } => self.ticks(r, phase),
            Common::Field { kind, notch: _ } => self.field(r, kind),
            Common::WindowBack { caption, border } => self.window_back(r, caption, border),
            Common::CaptionGroup => {}
            Common::CaptionButton(button, _) => self.window_button(r, button),
            Common::TabStrip | Common::SegmentTrack => self.tint(r, self.corner(Corner::Segment), p.fills[2]),
            Common::Tab(place) | Common::Segment(place) => self.segment(r, place),
            Common::TabPanel | Common::TaskPaneBody => self.fill(r, self.corner(Corner::Card), p.view),
            Common::Chip => {
                let face = if toggled(self.state) { self.tinted() } else { p.fills[2] };
                self.face(r, self.corner(Corner::Chip), face);
            }
            Common::Badge => self.tint(r, i32::MAX, argb(p.error, if self.disabled() { 128 } else { 255 })),
            Common::Card(kind) => {
                let radius = self.corner(Corner::Card);
                if kind == CardKind::Elevated {
                    self.cast(r, radius, m::CARD_SHADOW);
                }
                self.fill(r, radius, group);
                match kind {
                    CardKind::Outlined => self.stroke(r, radius, 1, argb(p.line, 255)),
                    CardKind::Elevated => self.raised_line(r, radius),
                    _ => {}
                }
                self.feedback(r, radius);
                self.halo(r, radius);
            }
            // an inset group, which has no line; the rows show the focus
            Common::ListFrame => {
                self.group(r);
                if self.has(State::ERROR) {
                    let (radius, width) = (self.corner(Corner::Card), self.line(1));
                    self.stroke(r, radius, width, argb(p.error, 255));
                }
            }
            Common::ListRow => {
                let radius = self.corner(Corner::Row);
                if self.has(State::SELECTED) || (self.has(State::PUSHED) && !self.disabled()) {
                    self.fill(r, radius, p.row);
                } else {
                    self.feedback(r, radius);
                }
                self.ring(r, radius);
            }
            Common::ColumnHeader(place) => {
                let face = if self.has(State::NESTED) { p.nested } else { self.color(5) };
                self.t.fill(r, face);
                self.feedback(r, 0);
                let d = self.px(8);
                if !place.is_last() {
                    self.t.fill([r[2] - 1, r[1] + d, r[2], r[3] - d], p.line);
                }
                self.t.fill([r[0], r[3] - 1, r[2], r[3]], p.line);
                self.ring(r, 0);
            }
            Common::Divider => self.hairline(r, argb(p.line, 255)),
            // on whatever is behind: a navigation bar has a background only over
            // contents that scroll under it
            Common::ToolBar => {}
            Common::TaskPane => self.t.fill(r, self.color(15)),
            Common::CommandBar => self.band_bar(r, false),
            Common::StatusBar | Common::NavigationBar => self.band_bar(r, true),
            Common::SideBar => {
                self.t.fill(r, p.side_bar);
                self.hairline([r[2] - 1, r[1], r[2], r[3]], argb(p.line, 255));
            }
            Common::SideItem | Common::RailItem => self.item(r),
            // the current one is told by its colour alone
            Common::NavigationItem => {
                let (radius, d) = (self.corner(Corner::SideItem), self.px(2));
                let b = inset(r, d);
                self.feedback(b, radius);
                self.ring(b, radius);
            }
            Common::PopupList => self.floating(r, Corner::Menu, self.color(4)),
            Common::Tooltip => self.floating(r, Corner::Tooltip, p.menu),
            Common::Snackbar => self.floating(r, Corner::Snackbar, p.menu),
            Common::MenuTitle => {
                let d = self.px(3);
                self.menu_item([r[0], r[1] + d, r[2], r[3] - d], self.px(m::corner(Corner::Tooltip)));
            }
            Common::Dialog { .. } => self.fill(r, self.corner(Corner::Dialog), p.dialog),
            Common::Scrim => {
                let color = c::BARRIER.get(self.theme.dark);
                wash(self.t, r, color.rgb(), color.alpha());
            }
            Common::ExpanderHeader => {
                let radius = self.corner(Corner::Card);
                let corners = if self.has(State::OPEN) { Corners::top(radius) } else { Corners::all(radius) };
                squircle::fill(self.t, r, corners, Brush::Solid(group), 255, self.smooth);
                if self.has(State::HOT) && !self.disabled() {
                    // a press shows nothing in the original
                    squircle::fill(self.t, r, corners, Brush::Solid(p.fills[3].rgb()), p.fills[3].alpha(), self.smooth);
                }
                self.ring(r, radius);
            }
            Common::ExpanderBody => {
                let corners = Corners::bottom(self.corner(Corner::Card));
                squircle::fill(self.t, r, corners, Brush::Solid(group), 255, self.smooth);
                let start = r[0] + self.px(self.theme.size(Size::CardPad)).min((r[2] - r[0]) / 2);
                self.hairline([start, r[1], r[2], r[1] + 1], argb(p.line, 255));
            }
            Common::TreeToggle => {
                let color = if self.disabled() {
                    self.color(17)
                } else if self.has(State::SELECTED) {
                    // the accent is too weak on the grey of a chosen row
                    p.text
                } else {
                    self.accent
                };
                self.chevron(r, self.has(State::OPEN), color);
            }
            Common::CalendarDay => self.day(r),
            Common::TaskPaneHeader => {
                let radius = self.corner(Corner::SideItem);
                self.feedback(r, radius);
                self.ring(r, radius);
            }
            Common::NavButton => self.face(r, i32::MAX, p.fills[2]),
            Common::Breadcrumb => {
                // it stands beside a search field
                let radius = self.search_radius();
                self.tint(r, radius, p.fills[2]);
                self.halo(r, radius);
            }
            Common::BreadcrumbSegment => {
                let radius = self.corner(Corner::Field);
                self.feedback(r, radius);
                self.ring(r, radius);
            }
            _ => return Drawn::NotDrawn,
        }
        Drawn::Done
    }
}

pub(crate) fn draw(theme: &Ios, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
    if is_empty(r) {
        return Drawn::Done;
    }
    let mut pen = Pen {
        theme,
        p: theme.palette(),
        scale: theme.tuning().scale,
        smooth: if theme.effect(Effect::Smooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth },
        shadows: theme.effect(Effect::Shadow) != 0,
        accent: theme.color(ColorRole::Accent),
        t,
        state: if held(state) { state } else { state.without(State::PUSHED) },
        colors,
    };
    let p = pen.p;
    match part {
        Part::DialogFace => pen.t.fill(r, pen.color(15)),
        Part::PushButton => pen.button(r, ButtonKind::Outlined),
        Part::CheckBox => pen.check(r, false),
        Part::RadioButton => pen.check(r, true),
        Part::GroupBox => pen.group(r),
        Part::FieldFrame => {
            let radius = pen.corner(Corner::Field);
            pen.field_line(r, radius, true);
            pen.halo(r, radius);
        }
        Part::DropButton => pen.drop_arrows(r),
        Part::Scroll { part, vertical } => pen.scroll(r, part, vertical),
        Part::SizeGrip => {
            // in the corner of the window, however high the bar is
            let side = pen.px(14).min(r[2] - r[0]).min(r[3] - r[1]);
            let off = pen.px(3).min(r[2] - r[0] - side).min(r[3] - r[1] - side); // clear of the round corner
            let b = Mark::new([r[2] - off - side, r[3] - off - side, r[2] - off, r[3] - off], i32::MAX);
            for from in [20, 45, 70] {
                pen.polyline(b, &[(from, 90), (90, from)], 16, p.text_dim);
            }
        }
        Part::FocusRect => {
            let (radius, width) = (pen.corner(Corner::Check), pen.line(c::FOCUS_RING));
            pen.stroke(r, radius, width, pen.focus());
        }
        Part::Edge(e) => pen.edge(r, e),
        Part::WindowBorder { kind, width } => pen.window_border(r, kind, width),
        // nothing is specific to the band: no line, no gradient
        Part::Caption => {}
        Part::CaptionButton(button) => pen.window_button(r, button),
        Part::MenuBar => pen.t.fill(r, pen.color(30)),
        Part::MenuItem => pen.menu_item(r, pen.corner(Corner::MenuItem)),
        Part::MenuPopup => pen.floating(r, Corner::Menu, pen.color(4)),
        // a thick band between two groups
        Part::MenuSeparator => {
            let color = c::MENU_DIVIDER.get(theme.dark);
            wash(pen.t, r, color.rgb(), color.alpha());
        }
        Part::MenuCheck => {
            let b = pen.mark(r, 16);
            let ink = rgb(theme.label(part, state, colors).color);
            pen.polyline(b, &[(15, 53), (39, 78), (85, 22)], 32, ink);
        }
        Part::MenuArrow => {
            let ink = rgb(theme.label(part, state, colors).color);
            pen.chevron(r, false, ink);
        }
        Part::Common(common) => return pen.common(r, common),
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}
