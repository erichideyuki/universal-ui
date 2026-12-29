// SPDX-License-Identifier: MPL-2.0

//! The drawing of every part. Rectangles come from the components; state is
//! theirs, only the pixels are decided here.

use uui_scene::shape::{Brush, Corners, Smoothing, arc16, disc16, inset, intersect, is_empty, isqrt, line16, mix, ring16, shadow, square, stroke_round, fill_round};
use uui_scene::{Mask, MaskDepth, Scale, fit, mid, upright};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, Edge, Effect, Fade, FieldKind, IconButtonKind, Mark as PartMark, ONE, Part,
    Place, Rect, Rgb, ScrollPart, Size, State, Style, Target, Theme, Token, draw_edge, rgb, along, busy_lines, part_of, quarter_turn, turn,
};

use crate::cupertino::{self as c, Argb, argb};
use crate::squircle::{self, Veil, wash};
use crate::{Ios, held, measures as m, toggled};

/// True for a button filled with the accent. A toggle button that is tinted already, or that stands on its own, is
/// filled when it is on.
pub(crate) fn is_filled(kind: ButtonKind, state: State) -> bool {
    kind == ButtonKind::Filled || (kind != ButtonKind::Text && state.has(State::DEFAULT)) || matches!(kind, ButtonKind::Tonal | ButtonKind::Elevated) && state.has(State::CHECKED)
}

/// The same for an icon button.
pub(crate) fn is_filled_icon(kind: IconButtonKind, state: State) -> bool {
    kind == IconButtonKind::Filled || kind == IconButtonKind::Tonal && state.has(State::CHECKED)
}

mod tools;

/// What a part needs to paint itself.
struct Pen<'a> {
    theme: &'a Ios,
    p: &'a crate::Palette,
    scale: Scale,
    smooth: Smoothing,
    shadows: bool,
    accent: Rgb,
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

/// A share as an opacity.
fn opacity(share: i32) -> u8 {
    part_of(255, share.clamp(0, ONE)) as u8
}

/// What opened a list or a menu is not held.
fn settled(state: State) -> State {
    if held(state) { state } else { state.without(State::PUSHED) }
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

    // Each of these is, at rest, what `look` says of the state.

    /// A colour on its way from that of one state to that of another.
    fn mixed(&self, look: impl Fn(State) -> Rgb) -> Rgb {
        self.fade.mix(|s| look(settled(s)))
    }

    /// The same for a number.
    fn number(&self, look: impl Fn(State) -> i32) -> i32 {
        self.fade.number(|s| look(settled(s)))
    }

    /// The same for a colour with an opacity: one that is not there gives the
    /// other nothing of its colour.
    fn veil(&self, look: impl Fn(State) -> Argb) -> Argb {
        let look = |s| look(settled(s));
        if self.fade.is_rest() {
            return look(self.state);
        }
        let whole = self.fade.number(|s| i32::from(look(s).alpha()) * 16);
        if whole < 8 {
            return argb(0, 0);
        }
        let part = |shift: u32| {
            let sum = self.fade.number(|s| (look(s).0 >> shift & 255) as i32 * i32::from(look(s).alpha()) * 16);
            (((sum + whole / 2) / whole).clamp(0, 255) as u32) << shift
        };
        argb(part(16) | part(8) | part(0), ((whole + 8) / 16).min(255) as u8)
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
        b.path(self.t, points, width, color, self.smooth);
    }

    /// The same for a mark that is not turned over in a window from right to left: a tick.
    fn upright(&mut self, b: Mark, points: &[(i32, i32)], width: i32, color: Rgb) {
        let (width, smooth) = (self.px(width), self.smooth);
        upright(self.t, b.across(), |t| b.path(t, points, width, color, smooth));
    }

    // ----- surfaces -----

    fn fill(&mut self, r: Rect, radius: i32, color: Rgb) {
        self.tint(r, radius, argb(color, 255));
    }

    /// Fills with a colour that may let what is behind through.
    fn tint(&mut self, r: Rect, radius: i32, color: Argb) {
        if color.alpha() == 0 {
            return;
        }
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
        if self.shadows && alpha > 0 {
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
    fn raised_line(&mut self, r: Rect, radius: i32, alpha: u8) {
        if (self.theme.dark || !self.shadows) && alpha > 0 {
            self.stroke(r, radius, 1, self.p.menu_line.times(alpha));
        }
    }

    // ----- states -----

    /// The pointer over, or a press on, what has no face at rest.
    fn feedback(&mut self, r: Rect, radius: i32) {
        let face = self.veil(|s| self.answer(s));
        self.tint(r, radius, face);
    }

    fn answer(&self, s: State) -> Argb {
        if s.has(State::DISABLED) {
            argb(0, 0)
        } else if s.has(State::PUSHED) {
            self.p.fills[1]
        } else if s.has(State::HOT) {
            self.p.fills[3]
        } else {
            argb(0, 0)
        }
    }

    /// The layer of the pointer alone: a press shows in another way.
    fn over(&mut self, r: Rect, radius: i32) {
        let face = self.veil(|s| if s.has(State::PUSHED) { argb(0, 0) } else { self.answer(s) });
        self.tint(r, radius, face);
    }

    /// A face with the layer of the pointer over it.
    fn hot(&self, face: Argb, s: State) -> Argb {
        let over = s.has(State::HOT) && !s.has(State::PUSHED) && !s.has(State::DISABLED);
        layers(face, argb(self.p.ink, if over { m::HOT_ALPHA } else { 0 }))
    }

    fn focus(&self) -> Argb {
        argb(c::focus_color(self.accent), c::FOCUS_OPACITY)
    }

    /// The focus ring inside `r`, of a row.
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
        let face = self.veil(|s| {
            let face = if s.has(State::DISABLED) {
                self.p.fills[2]
            } else if s.has(State::PUSHED) {
                face.times(c::PRESSED_OPACITY)
            } else {
                face
            };
            self.hot(face, s)
        });
        self.tint(r, radius, face);
        self.halo(r, radius);
    }

    /// How much there is, of 255, of the shadow of a button. A held one has none.
    fn raised(&self) -> u8 {
        self.number(|s| if s.has(State::PUSHED) || s.has(State::DISABLED) { 0 } else { 255 }).clamp(0, 255) as u8
    }

    /// The shadow of a button.
    fn cast_button(&mut self, r: Rect, radius: i32) {
        let (blur, down, alpha) = m::CARD_SHADOW;
        let raised = self.raised();
        let cast = (blur, down, argb(0, alpha).times(raised).alpha());
        if raised == 255 {
            return self.cast(r, radius, cast);
        }
        // on its way the face lets through what is under it: only around it
        let (old, far) = (self.t.clip(), inset(r, -self.px(blur + down)));
        let mut around = |band: Rect| {
            let clip = intersect(old, band);
            if !is_empty(clip) {
                self.t.set_clip(clip);
                self.cast(r, radius, cast);
            }
        };
        let radius = radius.min((r[3] - r[1]) / 2).min((r[2] - r[0]) / 2);
        around([far[0], far[1], far[2], r[1]]);
        around([far[0], r[3], far[2], far[3]]);
        around([far[0], r[1] + radius, r[0], r[3] - radius]);
        around([r[2], r[1] + radius, far[2], r[3] - radius]);
        // and beside the round corners, row by row
        for i in 0..radius {
            let up = radius - i;
            let x = radius - isqrt((radius * radius - up * up) as u32) as i32;
            for y in [r[1] + i, r[3] - 1 - i] {
                around([far[0], y, r[0] + x, y + 1]);
                around([r[2] - x, y, far[2], y + 1]);
            }
        }
        self.t.set_clip(old);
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
                self.over(r, radius);
                self.halo(r, radius);
            }
            ButtonKind::Elevated => {
                self.cast_button(r, radius);
                self.face(r, radius, argb(self.p.view, 255));
                self.raised_line(r, radius, self.raised());
            }
            ButtonKind::Outlined if !toggled(self.state) => {
                self.face(r, radius, argb(self.p.view, 255));
                self.stroke(r, radius, self.line(1), argb(self.p.line, 255));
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
            _ if is_filled_icon(kind, self.state) => self.face(r, radius, argb(self.accent, 255)),
            IconButtonKind::Tonal | IconButtonKind::Filled => self.face(r, radius, self.tinted()),
            _ if on && !self.disabled() => self.face(r, radius, self.tinted()),
            IconButtonKind::Outlined => {
                self.face(r, radius, argb(self.p.view, 255));
                self.stroke(r, radius, self.line(1), argb(self.p.line, 255));
            }
            IconButtonKind::Standard => {
                self.over(r, radius);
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
        // how much of the mark there is; one mark that becomes the other is there all the time
        let part = |bit| self.fade.of(bit).clamp(0, ONE);
        let on = (part(State::CHECKED) + if radio { 0 } else { part(State::MIXED) }).min(ONE);
        let dash = mixed || (!radio && !self.has(State::CHECKED) && part(State::MIXED) > 0);
        if on == ONE && !self.disabled() {
            // the face covers all
        } else if dark {
            let (top, bottom) = c::CHECK_DARK_FACE[usize::from(self.disabled())];
            let brush = Brush::Vertical(mix(self.p.view, m::KNOB, top), mix(self.p.view, m::KNOB, bottom));
            squircle::fill(self.t, b, Corners::all(corner), brush, 255, self.smooth);
        } else {
            // disabled, the white has half of its opacity
            self.tint(b, corner, argb(m::KNOB, if self.disabled() { 128 } else { 255 }));
        }
        if on > 0 && !self.disabled() {
            self.tint(b, corner, argb(self.check_fill(), opacity(on)));
        }
        if on < ONE || self.disabled() {
            let line = match (radio, self.disabled()) {
                (false, false) => c::CHECK_LINE.get(dark),
                (false, true) => c::CHECK_LINE_DISABLED,
                (true, false) => c::RADIO_LINE.get(dark),
                // a line of 0.3 in the original: a whole pixel would show more
                // than the line of a button that can be pressed
                (true, true) => c::RADIO_LINE_DISABLED.times(77),
            };
            let line = self.veil(|s| if s.has(State::HOT) && !s.has(State::DISABLED) { argb(self.p.ink, 90) } else { line });
            self.stroke(b, corner, 1, if self.disabled() { line } else { line.times(opacity(ONE - on)) });
        }
        let overlay = self.veil(|s| argb(self.p.ink, if s.has(State::PUSHED) && !s.has(State::DISABLED) { c::CHECK_PRESSED } else { 0 }));
        // under the dot of a radio button, over the tick of a check box
        if radio {
            self.tint(b, corner, overlay);
        }
        if on > 0 {
            let ink = if self.disabled() {
                c::CHECK_MARK_DISABLED.get(dark).over(mix(self.p.view, m::KNOB, if dark { 28 } else { 128 }))
            } else {
                match self.theme.given(ColorRole::OnAccent) {
                    Some(own) => own,
                    None => c::CHECK_MARK.get(dark).rgb(),
                }
            };
            // the mark comes with its face
            let ink = if on == ONE {
                ink
            } else {
                let off = mix(self.p.view, m::KNOB, if dark { c::CHECK_DARK_FACE[0].1 } else { 255 });
                let under = if self.disabled() { mix(self.p.view, m::KNOB, if dark { 28 } else { 128 }) } else { mix(off, self.check_fill(), opacity(on)) };
                mix(under, ink, opacity(on))
            };
            if radio {
                disc16(self.t, mark.x, mark.y, mark.side * c::RADIO_DOT / 2000, ink, self.smooth);
            } else {
                self.upright(mark, if dash { &c::CHECK_DASH } else { &c::CHECK_TICK }, c::CHECK_STROKE * 16 * self.theme.size(Size::Check) / c::CHECK, ink);
            }
        }
        if !radio {
            self.tint(b, corner, overlay);
        }
        let layer = self.veil(|s| self.hot(argb(0, 0), s));
        self.tint(b, corner, layer);
        self.halo(b, corner);
    }

    fn switch(&mut self, r: Rect, position: u16) {
        let track = self.band(r, self.theme.size(Size::SwitchHeight));
        let share = i32::from(position.min(1000));
        let whole = if self.disabled() { c::SWITCH_DISABLED_OPACITY } else { 255 };
        let part = |share: i32| (share * i32::from(whole) / 1000) as u8;
        let face = layers(self.p.fills[1].times(part(1000 - share)), argb(self.p.switch_on, part(share)));
        let face = self.veil(|s| self.hot(face, s));
        self.tint(track, i32::MAX, face);
        // all in sixteenths: the thumb is 1.5 from the track on every side
        let height = (track[3] - track[1]) * 16;
        let side = height * c::THUMB / c::SWITCH.1;
        let gap = (height - side) / 2;
        let full = self.scale.px16(c::THUMB_EXTENSION);
        let longer = self.fade.measure(|s| if held(s) && !s.has(State::DISABLED) { full } else { 0 });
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
        let ink = self.number(|s| if s.has(State::DISABLED) { 0 } else if s.has(State::PUSHED) { 20 } else if s.has(State::HOT) { 10 } else { 0 });
        self.knob((x, x), y, side, argb(mix(m::KNOB, 0, ink.clamp(0, 255) as u8), 255));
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

    fn busy(&mut self, r: Rect, clock: u32) {
        let line = self.band(r, self.theme.size(Size::Progress));
        self.tint(line, i32::MAX, self.p.fills[0]);
        let color = if self.disabled() { mix(self.accent, self.p.view, 127) } else { self.accent };
        let old = self.t.clip();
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
    fn ticks(&mut self, r: Rect, clock: u32) {
        let Mark { x, y, side } = Mark::new(r, i32::MAX);
        let radius = side / 2;
        let half = radius / 10;
        let (near, far) = (radius / 3 + half, radius - half);
        let ahead = along(8, turn(clock, 1000)) as usize;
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
        let color = if self.disabled() { self.color(17) } else { self.mixed(|s| self.theme.held(self.theme.color(ColorRole::Link), s)) };
        self.polyline(b, &[(27, 36), (50, 13), (73, 36)], 28, color);
        self.polyline(b, &[(27, 64), (50, 87), (73, 64)], 28, color);
    }

    /// A chevron pointing right, or down when it is open; it turns between them.
    fn chevron(&mut self, r: Rect, open: i32, color: Rgb) {
        let b = self.mark(r, 12);
        match open {
            0 => self.polyline(b, &[(30, 10), (70, 50), (30, 90)], 32, color),
            ONE => self.polyline(b, &[(10, 30), (50, 70), (90, 30)], 32, color),
            _ => {
                let width = self.px(32);
                let [from, tip, to] = [(30, 10), (70, 50), (30, 90)].map(|p| {
                    let (x, y) = b.at(p);
                    let (x, y) = quarter_turn((x - b.x, y - b.y), open);
                    (b.x + x, b.y + y)
                });
                line16(self.t, from, tip, width, color, self.smooth);
                line16(self.t, tip, to, width, color, self.smooth);
            }
        }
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
        let look = |s: State| {
            if s.has(State::DISABLED) {
                0
            } else if s.has(State::PUSHED) {
                3
            } else if s.has(State::HOT) {
                2
            } else {
                usize::from(s.has(State::ACTIVE))
            }
        };
        let face = self.mixed(|s| self.p.buttons[look(s)]);
        self.fill(b, i32::MAX, face);
        let b = Mark::new(b, i32::MAX);
        let ink = mix(face, self.p.text, self.number(|s| [90, 170, 230, 230][look(s)]).clamp(0, 255) as u8);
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
                self.upright(b, &[(37, 37), (43, 28), (57, 28), (63, 38), (50, 50), (50, 58)], 20, ink);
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
                let (rest, live) = (self.px(c::SCROLL_THUMB.0), self.px(c::SCROLL_THUMB.1));
                let thick = self.fade.measure(|s| if !s.has(State::DISABLED) && (held(s) || s.has(State::HOT)) { live } else { rest });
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
    fn item(&mut self, r: Rect, face: Argb) {
        let radius = self.corner(Corner::SideItem);
        let face = self.veil(|s| if s.has(State::SELECTED) && !s.has(State::DISABLED) { face } else { self.answer(s) });
        self.tint(r, radius, face);
        self.ring(r, radius);
    }

    /// Where the thumb goes in its segment. Its corner is that of the track less
    /// the gap.
    fn thumb_of(&self, r: Rect) -> (Rect, i32) {
        let gap = self.px(c::SEGMENT_GAP);
        (inset(r, gap), inner(self.corner(Corner::Segment), gap))
    }

    /// The thumb of a sliding control, which is under the chosen segment `r`.
    fn thumb(&mut self, r: Rect) {
        let (pill, radius) = self.thumb_of(r);
        let pill = self.pressed_thumb(pill);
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
    }

    /// The thumb under a press: 0.95 of its size, until it is let go.
    fn pressed_thumb(&self, r: Rect) -> Rect {
        let far = if self.disabled() { 0 } else { self.fade.shape(State::PUSHED).clamp(0, ONE) };
        let less = |v: i32| part_of(v * c::SEGMENT_THUMB_LESS / 2000, far);
        let (x, y) = (less(r[2] - r[0]), less(r[3] - r[1]));
        [r[0] + x, r[1] + y, r[2] - x, r[3] - y]
    }

    /// A segment, or a tab (the same look), without the thumb.
    fn segment(&mut self, r: Rect, place: Place) {
        let (pill, radius) = self.thumb_of(r);
        let chosen = |s: State| s.has(State::SELECTED) || s.has(State::CHECKED);
        // no line beside the chosen one, on either side
        let line = self.veil(|s| if chosen(s) || s.has(State::AFTER_SELECTED) { argb(0, 0) } else { c::SEGMENT_LINE });
        if matches!(place, Place::Middle | Place::Last) && line.alpha() > 0 {
            let (d, width) = (self.px(c::SEGMENT_GAP) + self.px(c::SEGMENT_LINE_INSET), self.line(1));
            wash(self.t, [r[0], r[1] + d, r[0] + width, r[3] - d], line.rgb(), line.alpha());
        }
        // a press only dims the label: what the pointer shows does not take its time to go
        let over = if self.has(State::PUSHED) { argb(0, 0) } else { self.veil(|s| if chosen(s) || s.has(State::PUSHED) { argb(0, 0) } else { self.answer(s) }) };
        self.tint(pill, radius, over);
        // around the pill, as around every button
        self.halo(pill, radius);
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

    /// A band across the window with a hairline on the side of the contents.
    fn band_bar(&mut self, r: Rect, top: bool) {
        self.t.fill(r, self.p.bar);
        let y = if top { r[1] } else { r[3] - 1 };
        self.hairline([r[0], y, r[2], y + 1], self.p.bar_line);
    }

    fn day(&mut self, r: Rect) {
        // a little apart from its neighbours
        let b = inset(square(r, i32::MAX), self.px(3).min((r[2] - r[0]).min(r[3] - r[1]) / 8));
        let face = self.veil(|s| if s.has(State::SELECTED) { self.hot(argb(self.accent, if s.has(State::DISABLED) { 100 } else { 255 }), s) } else { self.answer(s) });
        self.tint(b, i32::MAX, face);
        self.halo(b, i32::MAX);
    }

    fn common(&mut self, r: Rect, common: Common) -> Drawn {
        let (p, group) = (self.p, self.group_face());
        if self.tool_part(r, common) {
            return Drawn::Done;
        }
        match common {
            Common::Button(kind) => self.button(r, kind),
            Common::IconButton(kind) => self.icon_button(r, kind),
            Common::Fab => {
                let radius = self.corner(Corner::Fab);
                self.cast_button(r, radius);
                self.face(r, radius, argb(self.accent, 255));
            }
            // the buttons of a bar stand on the bar
            Common::ToolGroup => {}
            Common::Switch { position } => self.switch(r, position),
            Common::SliderTrack { value } => self.slider_track(r, value),
            Common::SliderThumb => self.slider_thumb(r),
            Common::Progress { value } => self.bar(self.band(r, self.theme.size(Size::Progress)), value),
            Common::ProgressBusy { clock } => self.busy(r, clock),
            Common::ProgressRing { value } => self.progress_ring(r, value),
            Common::ProgressRingBusy { clock } => self.ticks(r, clock),
            Common::Field { kind, notch: _ } => self.field(r, kind),
            Common::WindowBack { caption, border } => self.window_back(r, caption, border),
            Common::CaptionGroup => {}
            Common::CaptionButton(button, _) => self.window_button(r, button),
            Common::TabStrip | Common::SegmentTrack => self.tint(r, self.corner(Corner::Segment), p.fills[2]),
            Common::Tab(place) | Common::Segment(place) => self.segment(r, place),
            Common::Mark(PartMark::Segment) => self.thumb(r),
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
                // the filled one is a step to the ink from the darker, or the lighter, of what it may be on
                let face = if kind == CardKind::Filled {
                    let (window, view) = (self.theme.color(ColorRole::Window), self.theme.color(ColorRole::View));
                    // one on another card goes a step further, to show on a filled one
                    let step = if self.theme.dark() { 34 } else { 16 } * if self.has(State::NESTED) { 2 } else { 1 };
                    mix(if self.theme.dark() { window.max(view) } else { window.min(view) }, self.theme.color(ColorRole::Text), step)
                } else {
                    group
                };
                self.fill(r, radius, face);
                match kind {
                    CardKind::Outlined => self.stroke(r, radius, 1, argb(p.line, 255)),
                    CardKind::Elevated => self.raised_line(r, radius, 255),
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
                let marked = |s: State| s.has(State::SELECTED) || (s.has(State::PUSHED) && !s.has(State::DISABLED));
                let face = self.veil(|s| if marked(s) { argb(p.row, 255) } else { self.answer(s) });
                self.tint(r, radius, face);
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
            Common::SideItem => self.item(r, self.tinted()),
            // as in the bar at the foot, the chosen one is told by its colour alone
            Common::RailItem => self.item(r, argb(0, 0)),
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
                // on its way it is `MIXED` where the corners of the panel are all in its body
                let corners = if self.has(State::MIXED) || self.fade.of(State::OPEN) >= ONE { Corners::top(radius) } else { Corners::all(radius) };
                squircle::fill(self.t, r, corners, Brush::Solid(group), 255, self.smooth);
                if self.has(State::HOT) && !self.disabled() {
                    // a press shows nothing in the original
                    squircle::fill(self.t, r, corners, Brush::Solid(p.fills[3].rgb()), p.fills[3].alpha(), self.smooth);
                }
                self.ring(r, radius);
            }
            Common::ExpanderBody => {
                let radius = self.corner(Corner::Card);
                let (shape, seen) = Self::slab(r, radius);
                let old = self.t.clip();
                self.t.set_clip(intersect(old, seen));
                squircle::fill(self.t, shape, Corners::bottom(radius), Brush::Solid(group), 255, self.smooth);
                self.t.set_clip(old);
                let start = r[0] + self.px(self.theme.size(Size::CardPad)).min((r[2] - r[0]) / 2);
                // not past a corner that is as high as this line
                let end = r[2] - if seen == r { 0 } else { (r[1] - seen[1]) - (r[3] - r[1]) };
                self.hairline([start, r[1], end, r[1] + 1], argb(p.line, 255));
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
                self.chevron(r, self.fade.of(State::OPEN).clamp(0, ONE), color);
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

pub(crate) fn draw(theme: &Ios, t: &mut dyn Target, part: Part, r: Rect, fade: Fade, colors: &[ColorRef]) -> Drawn {
    if is_empty(r) {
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
        t,
        state: settled(state),
        fade,
        colors,
    };
    let p = pen.p;
    match part {
        Part::DialogFace => pen.t.fill(r, pen.color(15)),
        Part::PushButton => pen.button(r, ButtonKind::Standard),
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
            pen.upright(b, &[(15, 53), (39, 78), (85, 22)], 32, ink);
        }
        Part::MenuArrow => {
            let ink = rgb(theme.label(part, state, colors).color);
            pen.chevron(r, 0, ink);
        }
        Part::Common(common) => return pen.common(r, common),
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}
