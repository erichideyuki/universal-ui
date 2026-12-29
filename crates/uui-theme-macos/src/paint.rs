// SPDX-License-Identifier: MPL-2.0

//! The drawing of every part. Rectangles come from the components; state is
//! theirs, only the pixels are decided here.

use uui_scene::shape::{
    Brush, Corners, Smoothing, arc16, blend, blend_round, blend_stroke, disc16, fill_round, inset, intersect, is_empty, line16, mix, ring16, sweep16, shadow, square, stroke_round,
};
use uui_scene::{Mask, MaskDepth, Scale, fit, mid, upright};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, Edge, Effect, Fade, FieldKind, IconButtonKind, Mark as PartMark, ONE,
    Part, Place, Rect, Rgb, ScrollPart, Size, State, Style, Target, Token, DockSide, draw_edge, rgb, busy_lines, busy_ring, part_of, quarter_turn,
};

use crate::measures as m;
use crate::{Macos, emphasized, highlighted};

/// Colour of the label of a button of `kind`; `normal` is the button text.
pub(crate) fn button_label(theme: &Macos, kind: ButtonKind, state: State, normal: ColorRef) -> ColorRef {
    let accented = kind == ButtonKind::Filled || (kind == ButtonKind::Standard && state.has(State::DEFAULT));
    if accented {
        rgb(theme.color(ColorRole::OnAccent))
    } else if matches!(kind, ButtonKind::Text | ButtonKind::Tonal | ButtonKind::Elevated) {
        let link = theme.color(ColorRole::Link);
        rgb(if state.has(State::PUSHED) { mix(link, theme.palette().text, 77) } else { link })
    } else {
        normal
    }
}

mod tools;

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
    /// Where the state goes, and how far it has come.
    state: State,
    fade: Fade,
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

    /// A rectangle with the same middle from side to side, which is all that [`upright`] asks.
    fn across(self) -> Rect {
        [self.x / 8, 0, 0, 0]
    }

    fn path(self, t: &mut dyn Target, points: &[(i32, i32)], width: i32, color: Rgb, smooth: Smoothing) {
        for pair in points.windows(2) {
            line16(t, self.at(pair[0]), self.at(pair[1]), width, color, smooth);
        }
    }
}

/// The middle and the diameter, in pixels, of `r` when this radius makes it a
/// circle. Circles are drawn from their exact middle.
fn circle(r: Rect, radius: i32) -> Option<(i32, i32, i32)> {
    let side = r[2] - r[0];
    (side == r[3] - r[1] && radius >= side - side / 2).then_some(((r[0] + r[2]) * 8, (r[1] + r[3]) * 8, side))
}

/// A share as an opacity.
fn opacity(share: i32) -> u8 {
    part_of(255, share.clamp(0, ONE)) as u8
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
        let left = (blur - d.max(0)).max(0);
        (left * left * i32::from(alpha) / (blur * blur)) as u8
    };
    let core = inset(cast, radius);
    for y in far[1].max(old[1])..r[1].min(old[3]) {
        t.veil([core[0], y, core[2], y + 1], 0, level(cast[1] - y));
    }
    for y in r[3].max(old[1])..far[3].min(old[3]) {
        t.veil([core[0], y, core[2], y + 1], 0, level(y + 1 - cast[3]));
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
        b.path(self.t, points, width, color, self.smooth);
    }

    /// The same for a mark that is not turned over in a window from right to left: a tick.
    fn upright(&mut self, b: Mark, points: &[(i32, i32)], width: i32, color: Rgb) {
        let (width, smooth) = (self.px(width), self.smooth);
        upright(self.t, b.across(), |t| b.path(t, points, width, color, smooth));
    }

    /// The body `r` of a panel as the foot of a taller shape, so that its corners are
    /// whole when there is little of it: then it
    /// also shows behind the header, whose foot is round. The shape, and what is seen of it.
    fn slab(r: Rect, radius: i32) -> (Rect, Rect) {
        let radius = radius.min((r[2] - r[0]) / 2);
        // a corner takes up to one and a half of its radius
        let over = radius + radius / 2;
        if r[3] - r[1] >= over { (r, r) } else { ([r[0], r[3] - 3 * radius, r[2], r[3]], [r[0], r[1] - over, r[2], r[3]]) }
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

    /// An opacity on its way from that of one state to that of another; at rest,
    /// that of the state.
    fn alpha(&self, look: impl Fn(State) -> u8) -> u8 {
        self.fade.number(|s| i32::from(look(s))).clamp(0, 255) as u8
    }

    /// The hover and press layer.
    fn feedback(&mut self, r: Rect, radius: i32) {
        self.feedback_but(r, radius, |_| false);
    }

    /// The same for what shows none in some states.
    fn feedback_but(&mut self, r: Rect, radius: i32, none: impl Fn(State) -> bool) {
        let alpha = self.alpha(|s| {
            if none(s) || s.has(State::DISABLED) {
                0
            } else if s.has(State::PUSHED) {
                31
            } else if s.has(State::HOT) {
                15
            } else {
                0
            }
        });
        if alpha > 0 {
            self.layer(r, radius, alpha);
        }
    }

    /// The focus ring of a row, inside `r`, over a face of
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
        let seen = opacity(self.fade.of(State::FOCUSED));
        if seen > 0 && !self.disabled() {
            let width = self.px(m::FOCUS_RING);
            let (r, radius, color) = (inset(r, -width), inner(radius, -width), mix(self.p.window, self.accent, m::FOCUS_ALPHA));
            if seen == 255 {
                self.stroke(r, radius, width, color);
            } else {
                blend_stroke(self.t, r, Corners::all(radius), width, color, seen, self.smooth);
            }
        }
    }

    /// `color`, washed out towards the window when disabled.
    fn faded(&self, color: Rgb) -> Rgb {
        if self.disabled() { mix(color, self.p.window, 140) } else { color }
    }

    /// Colour of a face darkened by the pointer.
    fn pressed(&self, face: Rgb) -> Rgb {
        let shade = self.alpha(|s| {
            if s.has(State::DISABLED) {
                0
            } else if s.has(State::PUSHED) {
                if face == self.accent { 38 } else { 26 }
            } else if s.has(State::HOT) {
                10
            } else {
                0
            }
        });
        mix(face, self.p.ink, shade)
    }

    fn button(&mut self, r: Rect, accent: bool) {
        let radius = self.button_radius(r);
        let toggled = self.has(State::CHECKED) || self.has(State::OPEN) || self.has(State::SELECTED);
        let face = if self.disabled() {
            self.faded(self.p.button)
        } else if accent {
            if self.has(State::OPEN) { mix(self.accent, self.p.ink, 38) } else { self.accent }
        } else if toggled {
            mix(self.p.button, self.p.ink, 36)
        } else {
            self.p.button
        };
        let face = self.pressed(face);
        self.fill(r, radius, face);
        self.halo(r, radius);
    }

    /// The accent softened over the contents.
    fn tonal(&self, on: bool) -> Rgb {
        mix(self.light_face(), self.accent, if on { 74 } else { 41 })
    }

    /// The face of a button that is not grey: that of the contents, and in the dark scheme, where those are darker than the window, the glass.
    fn light_face(&self) -> Rgb {
        if self.theme.dark { self.p.glass } else { self.p.view }
    }

    /// The kinds the system does not have: light with a shadow, softly tinted,
    /// and a line around.
    fn kind_button(&mut self, r: Rect, kind: ButtonKind) {
        let radius = self.button_radius(r);
        let on = self.has(State::CHECKED) || self.has(State::OPEN) || self.has(State::SELECTED);
        let face = if kind == ButtonKind::Tonal || on { self.tonal(on) } else { self.light_face() };
        let face = self.pressed(if self.disabled() { self.faded(self.p.button) } else { face });
        match kind {
            ButtonKind::Tonal => self.fill(r, radius, face),
            ButtonKind::Elevated if !self.disabled() => {
                let (blur, dy, most) = m::BUTTON_SHADOW;
                let cast = self.alpha(|s| if s.has(State::PUSHED) { 0 } else { most });
                if self.shadows {
                    let (blur, dy) = (self.px(blur), self.px(dy));
                    soft_shadow(self.t, r, radius.min((r[3] - r[1]) / 2), blur, dy, cast);
                }
                self.framed(r, radius, face, mix(face, self.p.ink, self.p.glass_line_alpha));
            }
            _ => self.framed(r, radius, face, self.p.field_line),
        }
        self.halo(r, radius);
    }

    /// Half of a split button: the whole one, seen only here, and a line where the second begins.
    fn split_half(&mut self, r: Rect, kind: ButtonKind, second: bool) {
        let (old, far, h) = (self.t.clip(), self.px(m::FOCUS_RING + m::BUTTON_SHADOW.0 + m::BUTTON_SHADOW.1), r[3] - r[1]);
        let mut seen = inset(r, -far);
        let mut whole = r;
        if second {
            (seen[0], whole[0]) = (r[0], r[0] - h);
        } else {
            (seen[2], whole[2]) = (r[2], r[2] + h);
        }
        self.t.set_clip(intersect(old, seen));
        self.kind(whole, kind);
        self.t.set_clip(old);
        if second && kind != ButtonKind::Text {
            let (d, w) = (h / 5, self.line(1));
            let accent = kind == ButtonKind::Filled || (kind == ButtonKind::Standard && self.has(State::DEFAULT));
            let (ink, alpha) = if accent && !self.disabled() { (self.on_accent, 100) } else { (self.p.ink, 40) };
            blend(self.t, [r[0], r[1] + d, r[0] + w, r[3] - d], ink, alpha);
        }
    }

    fn kind(&mut self, r: Rect, kind: ButtonKind) {
        match kind {
            ButtonKind::Text => self.text_button(r),
            ButtonKind::Standard => self.button(r, self.has(State::DEFAULT)),
            ButtonKind::Elevated | ButtonKind::Tonal | ButtonKind::Outlined => self.kind_button(r, kind),
            ButtonKind::Filled => self.button(r, true),
        }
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
                let face = if self.disabled() { self.faded(self.p.button) } else { self.tonal(on) };
                let face = self.pressed(face);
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
        // how much of the mark there is; one mark that becomes the other is there all the time
        let part = |bit| self.fade.of(bit).clamp(0, ONE);
        let on = (part(State::CHECKED) + if radio { 0 } else { part(State::MIXED) }).min(ONE);
        let dash = mixed || (!radio && !self.has(State::CHECKED) && part(State::MIXED) > 0);
        let off = self.pressed(self.faded(self.p.field));
        let full = self.pressed(if self.disabled() { self.p.text_disabled } else { self.accent });
        let face = mix(off, full, opacity(on));
        self.fill(b, corner, face);
        if on < ONE {
            let line = mix(self.p.border, self.p.ink, self.alpha(|s| if s.has(State::HOT) { 60 } else { 0 }));
            let width = self.line(1);
            self.stroke(b, corner, width, mix(self.faded(line), full, opacity(on)));
        }
        if on > 0 {
            // the mark comes with its face, a little smaller at first
            let ink = mix(face, self.on_accent, opacity(on));
            let mark = Mark { side: mark.side - part_of(mark.side * 3 / 10, ONE - on), ..mark };
            if radio {
                disc16(self.t, mark.x, mark.y, mark.side * 3 / 14, ink, self.smooth);
            } else if dash {
                self.polyline(mark, &[(27, 50), (73, 50)], 32, ink);
            } else {
                self.upright(mark, &[(23, 52), (42, 72), (77, 28)], 30, ink);
            }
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
        let face = mix(m::KNOB, 0, self.alpha(|s| if s.has(State::PUSHED) { 15 } else { 0 }));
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

    fn busy(&mut self, r: Rect, clock: u32) {
        let line = self.band(r, self.theme.size(Size::Progress));
        let track = self.track();
        self.fill(line, i32::MAX, track);
        let (color, old) = (self.faded(self.accent), self.t.clip());
        let (x, y, w, h) = (line[0] * 16, (line[1] + line[3]) * 8, line[2] - line[0], (line[3] - line[1]) * 16);
        self.t.set_clip(intersect(old, line));
        // in sixteenths of a pixel, so that a slow line does not go in jumps
        let place = |share: i32| x + ((i64::from(w) * i64::from(share)) >> 12) as i32;
        for (a, b) in busy_lines(clock).map(|(a, b)| (place(a), place(b))) {
            let h = h.min(b - a);
            if h > 0 {
                line16(self.t, (a + h / 2, y), (b - h / 2, y), h, color, self.smooth);
            }
        }
        self.t.set_clip(old);
    }

    fn busy_ring(&mut self, r: Rect, clock: u32) {
        self.ring_progress(r, 0, 0);
        let Mark { x, y, side } = Mark::new(r, i32::MAX);
        let width = (side / 9).max(self.scale.px16(2));
        let ((from, sweep), color) = (busy_ring(clock), self.faded(self.accent));
        sweep16(self.t, (x, y), (side - width) / 2, width, from, sweep, color, self.smooth);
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

    /// A chevron pointing right, or down when it is open; it turns between them.
    fn chevron(&mut self, r: Rect, open: i32, color: Rgb) {
        let b = self.mark(r, 10);
        match open {
            0 => self.polyline(b, &[(32, 12), (68, 50), (32, 88)], 26, color),
            ONE => self.polyline(b, &[(12, 32), (50, 68), (88, 32)], 26, color),
            _ => {
                let width = self.px(26);
                let [from, tip, to] = [(32, 12), (68, 50), (32, 88)].map(|p| {
                    let (x, y) = b.at(p);
                    let (x, y) = quarter_turn((x - b.x, y - b.y), open);
                    (b.x + x, b.y + y)
                });
                line16(self.t, from, tip, width, color, self.smooth);
                line16(self.t, tip, to, width, color, self.smooth);
            }
        }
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
        self.upright(b, &[(36, 35), (44, 26), (58, 26), (64, 37), (50, 51), (50, 59)], 20, ink);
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
                let alpha = self.alpha(|s| if s.has(State::DISABLED) { 40 } else if s.has(State::PUSHED) || s.has(State::HOT) { 140 } else { 90 });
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

    /// Where the pill goes in its segment.
    fn pill_of(&self, r: Rect) -> (Rect, i32) {
        let gap = self.px(2);
        (inset(r, gap), inner(self.corner(Corner::Segment), gap))
    }

    fn pill_face(&self) -> Rgb {
        self.faded(self.p.segment_on)
    }

    /// The pill under the chosen segment `r`.
    fn pill(&mut self, r: Rect) {
        let ((pill, radius), face) = (self.pill_of(r), self.pill_face());
        self.lift(pill, radius, 30);
        self.framed(pill, radius, face, mix(face, self.p.ink, self.p.glass_line_alpha));
    }

    /// A segment of a capsule, or a tab (the same look), without the pill.
    fn segment(&mut self, r: Rect, place: Option<Place>) {
        let (pill, radius) = self.pill_of(r);
        let chosen = |s: State| s.has(State::SELECTED) || s.has(State::CHECKED);
        let line = self.alpha(|s| if chosen(s) { 0 } else { 255 });
        if line > 0 && matches!(place, Some(Place::Middle | Place::Last)) {
            let (d, width) = (self.px(6), self.line(1));
            blend(self.t, [r[0], r[1] + d, r[0] + width, r[3] - d], mix(self.p.window, self.p.ink, 45), line);
        }
        self.feedback_but(pill, radius, chosen);
        // around the pill, as around every button
        self.halo(pill, radius);
    }

    /// A panel a little apart from the window.
    fn panel(&mut self, r: Rect) {
        let radius = self.corner(Corner::Card);
        self.framed(r, radius, self.p.card, self.p.card_line);
    }

    fn common(&mut self, r: Rect, common: Common) -> Drawn {
        let p = self.p;
        if self.tool_part(r, common) {
            return Drawn::Done;
        }
        match common {
            Common::Button(kind) => self.kind(r, kind),
            Common::JoinedButton { kind, place, .. } => self.split_half(r, kind, place.is_last()),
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
            Common::ProgressBusy { clock } => self.busy(r, clock),
            Common::ProgressRing { value } => self.ring_progress(r, 0, i32::from(value.min(1000)) * 256 / 1000),
            Common::ProgressRingBusy { clock } => self.busy_ring(r, clock),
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
            Common::Mark(PartMark::Segment) => self.pill(r),
            Common::Chip => {
                let on = self.has(State::CHECKED) || self.has(State::SELECTED);
                let radius = self.corner(Corner::Chip);
                if on && !self.disabled() {
                    let face = self.tonal(false);
                    self.fill(r, radius, face);
                } else {
                    self.layer(r, radius, if on { 36 } else { 15 });
                }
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
                    // apart from the window and from the contents: from the one nearer to the ink
                    CardKind::Filled => {
                        let under = if self.theme.dark { p.window.max(p.view) } else { p.window.min(p.view) };
                        self.fill(r, radius, mix(under, p.ink, m::CARD_FILL));
                    }
                    CardKind::Outlined | CardKind::Pane => self.framed(r, radius, p.view, p.card_line),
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
                // on its way it is `MIXED` where the corners of the panel are all in its body
                let corners = if self.has(State::MIXED) || self.fade.of(State::OPEN) >= ONE { Corners::top(radius) } else { Corners::all(radius) };
                fill_round(self.t, r, corners, Brush::Solid(p.card), self.smooth);
                stroke_round(self.t, r, corners, line, p.card_line, self.smooth);
                self.feedback(r, radius);
                self.ring(r, radius, p.card);
            }
            Common::ExpanderBody => {
                let (radius, line) = (self.corner(Corner::Card), self.line(1));
                let (corners, (shape, seen)) = (Corners::bottom(radius), Self::slab(r, radius));
                let old = self.t.clip();
                self.t.set_clip(intersect(old, seen));
                fill_round(self.t, shape, corners, Brush::Solid(p.card), self.smooth);
                // the header already draws the line on top
                stroke_round(self.t, [shape[0], shape[1] - line, shape[2], shape[3]], corners, line, p.card_line, self.smooth);
                self.t.set_clip(old);
            }
            Common::TreeToggle => {
                let color = if self.disabled() { self.color(17) } else if emphasized(self.state) { self.color(14) } else { p.text_dim };
                self.chevron(r, self.fade.of(State::OPEN).clamp(0, ONE), color);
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

pub(crate) fn draw(theme: &Macos, t: &mut dyn Target, part: Part, r: Rect, fade: Fade, colors: &[ColorRef]) -> Drawn {
    if r[2] <= r[0] || r[3] <= r[1] {
        return Drawn::Done;
    }
    let state = fade.state();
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
        fade,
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
            pen.upright(b, &[(15, 52), (40, 78), (85, 22)], 28, ink);
        }
        Part::MenuArrow => {
            let ink = pen.menu_ink();
            pen.chevron(r, 0, ink);
        }
        Part::Common(common) => return pen.common(r, common),
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}
