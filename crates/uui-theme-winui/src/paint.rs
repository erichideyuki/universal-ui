// SPDX-License-Identifier: MPL-2.0 AND MIT
//
// The timings, proportions and states credited to a file in `ORIGEM.md` are ported from WinUI 3
// (github.com/microsoft/microsoft-ui-xaml, tag winui3/release/2.7.2, commit
// 1b5b1a0ccc05ce5c8b5931dc303666975b57f498),
// Copyright (c) Microsoft Corporation. All rights reserved. MIT License: the
// whole text is in `resources.rs` and in `ORIGEM.md`.

//! The drawing of every part. Rectangles come from the components; state is
//! theirs, only the pixels are decided here. The states are those of the
//! control templates of WinUI 3, by the file named in `measures`.

use uui_scene::shape::{
    Brush, Corners, Smoothing, arc16, centred, disc16, fill_round, inset, intersect, is_empty, isqrt, line16, mix, polygon16, ring16, shadow, square,
    stroke_round,
};
use uui_scene::{Axis, Image, Mask, MaskDepth, Pattern8, Scale, fit, mid};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, Edge, Effect, IconButtonKind, Part, Place,
    Rect, Rgb, ScrollPart, Size, State, Style, Target, draw_edge, rgb,
};

use crate::resources::{Argb, Resources};
use crate::{WinUi, at, look, measures as m, over, settled, solid};

/// Pixels sent to the target at a time.
const RUN: usize = 64;

/// A target that paints everything with some opacity: with it the shapes of
/// `uui-scene`, which are opaque, are translucent too. They paint each pixel
/// once, so nothing adds up.
struct Veil<'a> {
    t: &'a mut dyn Target,
    alpha: u8,
}

impl Target for Veil<'_> {
    fn bounds(&self) -> Rect {
        self.t.bounds()
    }

    fn scale(&self) -> Scale {
        self.t.scale()
    }

    fn clip(&self) -> Rect {
        self.t.clip()
    }

    fn set_clip(&mut self, clip: Rect) {
        self.t.set_clip(clip);
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        let r = intersect(r, self.t.clip());
        let row = [self.alpha; RUN];
        let mut x = r[0];
        while x < r[2] {
            let width = (r[2] - x).min(RUN as i32);
            for y in r[1]..r[3] {
                self.t.mask(x, y, &Mask { width, height: 1, stride: RUN, depth: MaskDepth::A8, bits: &row }, color);
            }
            x += width;
        }
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        // the shapes give rows of coverage of at most a run
        if mask.depth != MaskDepth::A8 || mask.height != 1 || mask.width as usize > RUN {
            return self.t.mask(x, y, mask, color);
        }
        let mut row = [0; RUN];
        for (to, from) in row.iter_mut().zip(&mask.bits[..mask.width as usize]) {
            *to = ((u32::from(*from) * u32::from(self.alpha) + 127) / 255) as u8;
        }
        self.t.mask(x, y, &Mask { stride: RUN, bits: &row, ..*mask }, color);
    }

    // no shape uses these
    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.t.pattern(r, pattern, origin, fg, bg);
    }

    fn invert(&mut self, r: Rect) {
        self.t.invert(r);
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.t.image(x, y, image);
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.t.gradient(r, from, to, axis);
    }
}

/// Paints a shape in a colour that may be translucent.
fn through(t: &mut dyn Target, c: Argb, paint: impl FnOnce(&mut dyn Target, Rgb)) {
    match (c >> 24) as u8 {
        0 => {}
        255 => paint(t, c & 0xFF_FFFF),
        alpha => paint(&mut Veil { t, alpha }, c & 0xFF_FFFF),
    }
}

/// Between `a` and `b`, colour and opacity.
fn blend(a: Argb, b: Argb, t: u8) -> Argb {
    let alpha = mix(a >> 24, b >> 24, t) & 0xFF;
    alpha << 24 | mix(a & 0xFF_FFFF, b & 0xFF_FFFF, t)
}

/// What a part needs to paint itself.
struct Pen<'a> {
    theme: &'a WinUi,
    c: &'a Resources,
    scale: Scale,
    smooth: Smoothing,
    shadows: bool,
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
        let mut bits = [0; RUN];
        let n = (r[2] - x).min(RUN as i32);
        for (i, b) in bits[..n as usize].iter_mut().enumerate() {
            *b = level(x + i as i32);
        }
        for y in r[1]..r[3] {
            t.mask(x, y, &Mask { width: n, height: 1, stride: RUN, depth: MaskDepth::A8, bits: &bits }, 0);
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

    fn role(&self, role: ColorRole) -> Argb {
        solid(self.theme.color(role))
    }

    fn has(&self, s: State) -> bool {
        self.state.has(s)
    }

    fn disabled(&self) -> bool {
        self.has(State::DISABLED)
    }

    /// One of the values at rest, under the pointer, pressed and disabled.
    fn pick(&self, values: [Argb; 4]) -> Argb {
        values[if self.disabled() { 3 } else { look(self.state) }]
    }

    fn accent(&self) -> Argb {
        let [rest, hot, pushed] = self.theme.marks.fill;
        self.pick([rest, hot, pushed, self.c.accent_disabled])
    }

    /// The accent of a mark, which has no states but disabled.
    fn mark_accent(&self) -> Argb {
        if self.disabled() { self.c.accent_disabled } else { self.theme.marks.fill[0] }
    }

    fn px(&self, v: i32) -> i32 {
        self.scale.px(v)
    }

    fn line(&self, v: i32) -> i32 {
        self.scale.stroke(v)
    }

    fn corner(&self, corner: Corner) -> i32 {
        self.px(self.theme.corner(corner))
    }

    /// The strip of height `h`, in logical pixels, exactly in the middle of `r`.
    fn band(&self, r: Rect, h: i32) -> Rect {
        let h = fit(r[3] - r[1], self.scale.px16(h));
        let y = mid(r[1], r[3], h);
        [r[0], y, r[2], y + h]
    }

    fn mark(&self, r: Rect, side: i32) -> Mark {
        Mark::new(r, self.scale.px16(side))
    }

    /// Paints with the clip cut to `r`.
    fn within(&mut self, r: Rect, paint: impl FnOnce(&mut Self)) {
        let old = self.t.clip();
        let clip = intersect(old, r);
        if !is_empty(clip) {
            self.t.set_clip(clip);
            paint(self);
            self.t.set_clip(old);
        }
    }

    /// Strokes joining the points, which are hundredths of the square of the
    /// mark; `width` is in sixteenths of a logical pixel.
    fn polyline(&mut self, b: Mark, points: &[(i32, i32)], width: i32, color: Rgb) {
        let width = self.px(width);
        for pair in points.windows(2) {
            line16(self.t, b.at(pair[0]), b.at(pair[1]), width, color, self.smooth);
        }
    }

    fn fill(&mut self, r: Rect, radius: i32, color: Argb) {
        self.fill_corners(r, Corners::all(radius), color);
    }

    fn fill_corners(&mut self, r: Rect, corners: Corners, color: Argb) {
        let s = self.smooth;
        let round = if corners == Corners::all(corners.tl) { circle(r, corners.tl) } else { None };
        through(self.t, color, |t, c| match round {
            Some((x, y, side)) => disc16(t, x, y, side * 8, c, s),
            None => fill_round(t, r, corners, Brush::Solid(c), s),
        });
    }

    /// A line `width` display pixels thick inside the border of `r`.
    fn stroke(&mut self, r: Rect, radius: i32, width: i32, color: Argb) {
        let s = self.smooth;
        through(self.t, color, |t, c| match circle(r, radius) {
            Some((x, y, side)) if side > 2 * width => ring16(t, x, y, side * 8 - width * 8, width * 16, c, s),
            _ => stroke_round(t, r, Corners::all(radius), width, c, s),
        });
    }

    fn stroke_corners(&mut self, r: Rect, corners: Corners, color: Argb) {
        let (s, width) = (self.smooth, self.line(1));
        through(self.t, color, |t, c| stroke_round(t, r, corners, width, c, s));
    }

    /// A face and the line around it, side by side: both are translucent and
    /// must not add up (`BackgroundSizing="InnerBorderEdge"`).
    fn framed(&mut self, r: Rect, radius: i32, face: Argb, line: Argb) {
        let width = self.line(1);
        self.fill(inset(r, width), inner(radius, width), face);
        self.stroke(r, radius, width, line);
    }

    /// The border WinUI gives a raised control: a vertical gradient `near` the
    /// top or the bottom of `r`, `height` high, whose first `hold` percent has
    /// one colour; the rest of the line has the other. Without shadows it is
    /// flat.
    fn graded(&mut self, r: Rect, radius: i32, bottom: bool, (height, hold): (i32, i32), near: Argb, far: Argb) {
        self.graded16(r, radius, bottom, (self.scale.px16(height), hold), near, far);
    }

    /// The same with a height in sixteenths of a display pixel.
    fn graded16(&mut self, r: Rect, radius: i32, bottom: bool, (high, hold): (i32, i32), near: Argb, far: Argb) {
        let (width, high) = (self.line(1), high.max(1));
        let rows = ((high + 15) / 16).min(r[3] - r[1]);
        for i in 0..rows {
            let y = if bottom { r[3] - 1 - i } else { r[1] + i };
            let along = (i * 16 + 8) * 100 / high;
            let share = ((along - hold).max(0) * 255 / (100 - hold)).min(255) as u8;
            self.within([r[0], y, r[2], y + 1], |p| p.stroke(r, radius, width, blend(near, far, share)));
        }
        let rest = if bottom { [r[0], r[1], r[2], r[3] - rows] } else { [r[0], r[1] + rows, r[2], r[3]] };
        self.within(rest, |p| p.stroke(r, radius, width, far));
    }

    /// `ControlElevationBorderBrush`: darker at the bottom in the light scheme,
    /// lighter at the top in the dark one.
    fn elevation(&mut self, r: Rect, radius: i32) {
        let flat = self.disabled() || self.has(State::PUSHED) || !self.shadows;
        let near = if flat { self.c.stroke } else { self.c.stroke_strong_end };
        self.graded(r, radius, !self.theme.dark, m::ELEVATION, near, self.c.stroke);
    }

    /// `CircleElevationBorderBrush`: a small disc is darker from the middle down.
    fn disc_line(&mut self, r: Rect) {
        let c = self.c;
        if self.shadows {
            let (share, hold) = m::DISC_ELEVATION;
            self.graded16(r, i32::MAX, true, ((r[3] - r[1]) * 16 * share / 100, hold), c.stroke_strong_end, c.stroke);
        } else {
            let width = self.line(1);
            self.stroke(r, i32::MAX, width, c.stroke);
        }
    }

    /// The focus rectangle outside a control.
    fn halo(&mut self, r: Rect, radius: i32) {
        if self.has(State::FOCUSED) && !self.disabled() {
            let d = self.px(m::FOCUS_REACH);
            self.focus(inset(r, -d), inner(radius, -d));
        }
    }

    /// The focus rectangle inside what goes from side to side of a list or a
    /// bar.
    fn ring(&mut self, r: Rect, radius: i32) {
        if self.has(State::FOCUSED) && !self.disabled() {
            self.focus(r, radius);
        }
    }

    fn focus(&mut self, r: Rect, radius: i32) {
        // the inner line ends where the control begins, at every scale
        let (whole, outer) = (self.px(m::FOCUS_REACH), self.line(m::FOCUS.0));
        let second = (whole - outer).max(1);
        self.stroke(r, radius, outer, self.c.focus_outer);
        self.stroke(inset(r, outer), inner(radius, outer), second, self.c.focus_inner);
    }

    fn accent_face(&mut self, r: Rect, radius: i32) {
        self.fill(r, radius, self.accent());
        if !self.disabled() && !self.has(State::PUSHED) {
            let near = if self.shadows { self.c.accent_stroke_end } else { self.c.accent_stroke };
            self.graded(r, radius, true, m::ELEVATION, near, self.c.accent_stroke);
        }
    }

    fn control_face(&mut self, r: Rect, radius: i32) {
        let c = self.c;
        let face = self.pick([c.control, c.control_hot, c.control_pushed, c.control_disabled]);
        let width = self.line(1);
        self.fill(inset(r, width), inner(radius, width), face);
        self.elevation(r, radius);
    }

    fn button(&mut self, r: Rect, radius: i32, accent: bool) {
        if accent { self.accent_face(r, radius) } else { self.control_face(r, radius) }
        self.halo(r, radius);
    }

    /// The layer of what has no face at rest.
    fn subtle(&mut self, r: Rect, radius: i32) {
        if self.disabled() {
            return;
        }
        if self.has(State::PUSHED) {
            self.fill(r, radius, self.c.subtle_pushed);
        } else if self.has(State::HOT) || self.has(State::OPEN) {
            self.fill(r, radius, self.c.subtle_hot);
        }
    }

    fn icon_button(&mut self, r: Rect, kind: IconButtonKind, accent: bool) {
        let radius = self.corner(Corner::IconButton);
        if accent || matches!(kind, IconButtonKind::Tonal | IconButtonKind::Outlined) {
            return self.button(r, radius, accent);
        }
        self.subtle(r, radius);
        self.halo(r, radius);
    }

    /// The face of an empty box, circle or switch. `fades` is for the line of the
    /// first two, which is weaker while pressed.
    fn hollow(&mut self, r: Rect, radius: i32, fades: bool) {
        let c = self.c;
        let weak = self.disabled() || (fades && self.has(State::PUSHED));
        let face = self.pick([c.alt, c.alt_hot, c.alt_pushed, c.alt_disabled]);
        self.framed(r, radius, face, if weak { c.strong_stroke_disabled } else { c.strong_stroke });
    }

    /// The colour of a mark on the accent.
    fn on_accent(&self, part: Part) -> Rgb {
        rgb(uui_theme::Theme::label(self.theme, part, self.state, self.colors).color)
    }

    fn check(&mut self, r: Rect) {
        let b = square(r, self.px(self.theme.size(Size::Check)));
        let (corner, mixed) = (self.corner(Corner::Check), self.has(State::MIXED));
        if self.has(State::CHECKED) || mixed {
            self.fill(b, corner, self.accent());
            let ink = self.on_accent(Part::Common(Common::Button(ButtonKind::Filled)));
            let mark = Mark::new(b, i32::MAX);
            if mixed {
                let (w, h) = (fit(b[2] - b[0], mark.side * 2 / 5), fit(b[3] - b[1], self.scale.px16(3) / 2));
                self.t.fill(centred(b, w, h), ink);
            } else {
                self.polyline(mark, &[(26, 51), (42, 67), (74, 33)], 20, ink);
            }
        } else {
            self.hollow(b, corner, true);
        }
        self.halo(b, corner);
    }

    fn radio(&mut self, r: Rect) {
        let b = square(r, self.px(self.theme.size(Size::Radio)));
        let on = self.has(State::CHECKED);
        if on {
            self.fill(b, i32::MAX, self.accent());
        } else {
            self.hollow(b, i32::MAX, true);
        }
        // pressing an empty one already shows a dot
        if on || (self.has(State::PUSHED) && !self.disabled()) {
            let size = if self.disabled() { m::RADIO_DOT[1] } else { m::RADIO_DOT[look(self.state)] };
            // as large in a box of another size
            let size = fit(b[3] - b[1], self.scale.px16(size) * self.theme.size(Size::Radio) / 20);
            let dot = square(b, size);
            // white over the disabled accent too
            let ink = solid(self.theme.color(ColorRole::OnAccent));
            self.fill(dot, i32::MAX, ink);
            if size > self.px(6) {
                self.disc_line(dot);
            }
        }
        self.halo(b, i32::MAX);
    }

    fn switch(&mut self, r: Rect, position: u16) {
        let track = self.band(r, self.theme.size(Size::SwitchHeight));
        let (position, high) = (i32::from(position.min(1000)), track[3] - track[1]);
        let on = position >= 500;
        if on {
            self.fill(track, i32::MAX, self.accent());
        } else {
            self.hollow(track, i32::MAX, false);
        }
        // in proportion to the height, as the original does in its 20
        let sized = |v: i32| self.scale.px16(v) * self.theme.size(Size::SwitchHeight) / 20;
        let (w, h) = if self.disabled() || look(self.state) == 0 {
            (None, m::KNOB[0])
        } else if look(self.state) == 1 {
            (None, m::KNOB[1])
        } else {
            (Some(m::KNOB_PUSHED.0), m::KNOB_PUSHED.1)
        };
        let h = fit(high, sized(h));
        let w = w.map_or(h, |w| (sized(w) + 8) / 16);
        // the same space beside it as above it
        let side = (high - h) / 2;
        let x = track[0] + side + ((track[2] - track[0] - 2 * side - w).max(0) * position + 500) / 1000;
        let knob = [x, track[1] + side, x + w, track[1] + side + h];
        let ink = if on {
            if self.disabled() { self.c.on_accent_disabled } else { self.role(ColorRole::OnAccent) }
        } else if self.disabled() {
            self.c.text_disabled
        } else {
            self.c.text_secondary
        };
        self.fill(knob, i32::MAX, ink);
        if on && !self.disabled() {
            self.disc_line(knob);
        }
        self.halo(track, i32::MAX);
    }

    fn slider_thumb(&mut self, r: Rect) {
        let b = square(r, self.px(self.theme.size(Size::SliderThumb)));
        self.fill(b, i32::MAX, self.c.solid);
        let width = self.line(1);
        // the gradient of 3 at the foot of a circle
        self.within([b[0], b[1], b[2], b[3]], |p| {
            if p.shadows && !p.disabled() {
                p.graded(b, i32::MAX, !p.theme.dark, m::ELEVATION, p.c.stroke_strong_end, p.c.stroke);
            } else {
                p.stroke(b, i32::MAX, width, p.c.stroke);
            }
        });
        let dot = m::SLIDER_DOT[if self.disabled() { 1 } else { look(self.state) }];
        let radius = self.px(dot) * self.theme.size(Size::SliderThumb) / (2 * 22);
        let Mark { x, y, side } = Mark::new(b, i32::MAX);
        // opaque, since what is under it is the thumb
        let color = over(self.c.solid & 0xFF_FFFF, self.accent());
        disc16(self.t, x, y, radius.min(side / 2), color, self.smooth);
        self.halo(b, i32::MAX);
    }

    fn slider_track(&mut self, r: Rect, value: u16) {
        let line = self.band(r, m::SLIDER_LINE);
        self.fill(line, i32::MAX, if self.disabled() { self.c.strong_disabled } else { self.c.strong });
        self.value_bar(line, value, self.accent());
    }

    /// The filled part of a track, from the left.
    fn value_bar(&mut self, r: Rect, value: u16, color: Argb) {
        let w = (r[2] - r[0]) * i32::from(value.min(1000)) / 1000;
        if w > 0 {
            let end = r[0] + w.max(r[3] - r[1]).min(r[2] - r[0]);
            self.fill([r[0], r[1], end, r[3]], i32::MAX, color);
        }
    }

    fn progress(&mut self, r: Rect, value: u16) {
        let bar = self.band(r, self.theme.size(Size::Progress));
        let line = self.band(bar, m::PROGRESS_LINE);
        self.fill(line, i32::MAX, if self.disabled() { self.c.strong_stroke_disabled } else { self.c.strong_stroke });
        // the pointer changes nothing here
        self.value_bar(bar, value, self.mark_accent());
    }

    /// Two runs that cross the bar, the second longer and later. The times and
    /// the easing are those of `ProgressBar.xaml`, over a turn of 2 seconds.
    fn busy(&mut self, r: Rect, phase: u8) {
        let bar = self.band(r, self.theme.size(Size::Progress));
        let (w, now) = (bar[2] - bar[0], i32::from(phase) * 2000 / 255);
        for (from, to, share) in [(0, 1500, 40), (750, 2000, 60)] {
            // a cubic close to the spline 0.4, 0, 0.6, 1
            let t = ((now - from) * 256 / (to - from)).clamp(0, 256);
            let eased = t * t * (768 - 2 * t) / (256 * 256);
            let run = w * share / 100;
            let x = bar[0] - run + (w + run) * eased / 256;
            let part = intersect([x, bar[1], x + run, bar[3]], bar);
            if !is_empty(part) {
                self.fill(part, i32::MAX, self.mark_accent());
            }
        }
    }

    /// The arc of `ProgressRing`, with round ends and no track.
    fn ring_progress(&mut self, r: Rect, from: i32, sweep: i32) {
        let Mark { x, y, side } = Mark::new(r, i32::MAX);
        // 3 of stroke at 14 from the middle, in the 32 of the original
        let (width, radius) = ((side * 3 / 32).max(self.scale.px16(1)), side * 14 / 32);
        let color = if self.disabled() { over(self.c.base & 0xFF_FFFF, self.c.accent_disabled) } else { self.theme.marks.fill[0] & 0xFF_FFFF };
        if sweep >= 256 {
            return ring16(self.t, x, y, radius, width, color, self.smooth);
        }
        if sweep <= 0 {
            return;
        }
        arc16(self.t, (x, y), radius, width, from, sweep, color, self.smooth);
        for turn in [from, from + sweep] {
            // the direction `arc16` cuts at: linear inside a quarter
            let (quarter, d) = (turn.rem_euclid(256) / 64, turn.rem_euclid(64));
            let len = isqrt(((d * d + (64 - d) * (64 - d)) * 256) as u32) as i32;
            let (a, b) = (radius * d * 16 / len, radius * (64 - d) * 16 / len);
            let (dx, dy) = [(a, -b), (b, a), (-a, b), (-b, -a)][quarter as usize];
            disc16(self.t, x + dx, y + dy, width / 2, color, self.smooth);
        }
    }

    fn field(&mut self, r: Rect) {
        let (radius, width, c) = (self.corner(Corner::Field), self.line(1), self.c);
        let focused = self.has(State::FOCUSED) && !self.disabled();
        let face = if focused { c.control_input } else { self.pick([c.control, c.control_hot, c.control_hot, c.control_disabled]) };
        self.fill(inset(r, width), inner(radius, width), face);
        self.field_line(r, radius);
    }

    /// The line around a field: stronger at the foot, and there the accent, 2
    /// thick, while in use.
    fn field_line(&mut self, r: Rect, radius: i32) {
        let c = self.c;
        let (error, focused) = (self.has(State::ERROR), self.has(State::FOCUSED) && !self.disabled());
        let around = if error { c.critical } else { c.stroke };
        if self.disabled() {
            let width = self.line(1);
            self.stroke(r, radius, width, c.stroke);
        } else if focused {
            let (width, foot) = (self.line(1), self.line(m::FIELD_FOCUS));
            self.within([r[0], r[1], r[2], r[3] - foot], |p| p.stroke(r, radius, width, around));
            let accent = if error { c.critical } else { self.theme.marks.fill[0] };
            self.within([r[0], r[3] - foot, r[2], r[3]], |p| p.stroke(r, radius, foot, accent));
        } else {
            self.graded(r, radius, true, m::FIELD_ELEVATION, if error { c.critical } else { c.strong_stroke }, around);
        }
    }

    /// A chevron `side` wide pointing right, or down when `down`.
    fn chevron(&mut self, r: Rect, side: i32, down: bool, color: Rgb) {
        let b = self.mark(r, side);
        let points: &[(i32, i32)] = if down { &[(10, 30), (50, 70), (90, 30)] } else { &[(30, 10), (70, 50), (30, 90)] };
        self.polyline(b, points, 17, color);
    }

    fn text_of(&self, part: Part) -> Rgb {
        rgb(uui_theme::Theme::label(self.theme, part, self.state, self.colors).color)
    }

    /// The colour of a line WinUI draws with `CardStrokeColorDefault`, over
    /// `under`: that, or the token of the lines when the app changes it.
    fn card_line(&self, under: Argb) -> Rgb {
        self.theme.tuned(ColorRole::Line).unwrap_or(over(under & 0xFF_FFFF, self.c.card_stroke))
    }

    /// The accent mark of a selected row or item, at its start. That of a list is
    /// shorter while pressed.
    fn pill(&mut self, r: Rect, shrinks: bool) {
        let long = if shrinks && self.has(State::PUSHED) && !self.disabled() { m::PILL_PUSHED } else { m::PILL.1 };
        // a taller row has a longer mark: what is over 40
        let more = ((r[3] - r[1]) * 16 - self.scale.px16(40 - 2 * m::ROW_MARGIN + m::PILL.1)).max(0);
        let h = fit(r[3] - r[1], self.scale.px16(long) + more);
        let y = mid(r[1], r[3], h);
        self.fill([r[0], y, (r[0] + self.px(m::PILL.0)).min(r[2]), y + h], i32::MAX, self.mark_accent());
    }

    /// The same under an item, at the bottom of `r`.
    fn pill_below(&mut self, r: Rect) {
        let w = fit(r[2] - r[0], self.scale.px16(m::PILL.1));
        let x = mid(r[0], r[2], w);
        self.fill([x, (r[3] - self.px(m::PILL.0)).max(r[1]), x + w, r[3]], i32::MAX, self.mark_accent());
    }

    /// The highlight of a row: selected and pointed at are one layer, and both
    /// together a fainter one.
    fn highlight(&mut self, r: Rect, radius: i32, selected: bool) {
        let c = self.c;
        let layer = match (selected, look(self.state)) {
            _ if self.disabled() => if selected { c.subtle_hot } else { 0 },
            (true, 0 | 2) | (false, 1) => c.subtle_hot,
            (true, _) | (false, 2) => c.subtle_pushed,
            _ => 0,
        };
        self.fill(r, radius, layer);
    }

    /// `r` less the margins of its highlight.
    fn row(&self, r: Rect) -> Rect {
        let d = self.px(m::ROW_MARGIN).min((r[3] - r[1] - 1) / 2);
        [r[0], r[1] + d, r[2], r[3] - d]
    }

    fn item(&mut self, r: Rect, corner: Corner, selected: bool) {
        let (r, radius) = (self.row(r), self.corner(corner));
        self.highlight(r, radius, selected);
        if selected {
            self.pill(r, corner != Corner::SideItem);
        }
        self.ring(r, radius);
    }

    fn elevated(&mut self, r: Rect, corner: Corner, (blur, dy, alpha): m::Shadow, face: Rgb, line: Argb) {
        let radius = self.corner(corner).min((r[3] - r[1]) / 2).min((r[2] - r[0]) / 2);
        if self.shadows {
            let (blur, dy) = (self.px(blur), self.px(dy));
            soft_shadow(self.t, r, radius, blur, dy, alpha[usize::from(self.theme.dark)]);
        }
        self.fill(r, radius, solid(face));
        let width = self.line(1);
        self.stroke(r, radius, width, line);
    }

    /// The surface of a dialog: the strip of the buttons in the colour of the
    /// window, and above it a lighter layer with a line below. The strip is
    /// `foot` display pixels high, with the space around the buttons.
    fn dialog(&mut self, r: Rect, foot: i32) {
        self.elevated(r, Corner::Dialog, m::DIALOG_SHADOW, self.c.base & 0xFF_FFFF, self.c.surface_stroke);
        let width = self.line(1);
        let (inside, radius) = (inset(r, width), inner(self.corner(Corner::Dialog), width));
        if foot <= 0 {
            return self.fill(inside, radius, self.c.layer_alt);
        }
        let top = [inside[0], inside[1], inside[2], r[3] - foot];
        if is_empty(top) {
            return;
        }
        self.fill_corners(top, Corners::top(radius), self.c.layer_alt);
        let line = self.card_line(self.c.base);
        self.t.fill([top[0], top[3], top[2], top[3] + width], line);
    }

    /// A tab: open at the foot, where it spreads over the line of the panel.
    fn tab(&mut self, r: Rect, place: Place) {
        let (foot, line) = (self.px(m::TAB_FOOT).min((r[2] - r[0]) / 4), self.line(1));
        let body = [r[0] + foot, r[1], r[2] - foot, r[3]];
        let radius = self.corner(Corner::Card).min((r[3] - r[1]) / 2);
        if self.has(State::SELECTED) {
            let face = solid(self.c.tertiary & 0xFF_FFFF);
            // the line goes round the top and the sides, not below
            let tall = [body[0], body[1], body[2], body[3] + radius + line];
            let above = [r[0], r[1], r[2], r[3] - foot];
            let edge = self.card_line(self.c.tertiary);
            self.within(above, |p| {
                p.fill(tall, radius, face);
                p.stroke(tall, radius, line, solid(edge));
            });
            self.within([r[0], r[3] - foot, r[2], r[3]], |p| p.fill([body[0], body[1], body[2], body[3]], 0, face));
            if foot > 0 {
                self.foot((r[0], r[3]), foot, 1, face, edge);
                self.foot((r[2], r[3]), foot, -1, face, edge);
            }
        } else {
            let c = self.c;
            let layer = self.pick([0, c.tab_hot, c.tab_pushed, 0]);
            // short of the line the panel has on top
            let body = [body[0], body[1], body[2], body[3] - line];
            self.fill_corners(body, Corners::top(radius), layer);
            // between two tabs, neither of them the selected one
            if layer == 0 && !matches!(place, Place::First | Place::Only) && !self.has(State::AFTER_SELECTED) {
                let d = self.px(8).min((r[3] - r[1]) / 3);
                self.fill([r[0], r[1] + d, r[0] + line, r[3] - d], 0, c.divider);
            }
        }
        let gap = self.px(1);
        self.ring([body[0], r[1], body[2], r[3] - gap], radius);
    }

    /// The curve at one side of the foot of a tab, `way` towards the tab.
    fn foot(&mut self, (x, y): (i32, i32), side: i32, way: i32, face: Argb, edge: Rgb) {
        // a quarter of a circle around the corner away from the tab
        const ARC: [(i32, i32); 7] = [(100, 0), (97, 26), (87, 50), (71, 71), (50, 87), (26, 97), (0, 100)];
        let (cx, cy, size) = (x * 16, (y - side) * 16, side * 16);
        let half = self.line(1) * 8;
        let on = |(a, b): (i32, i32), radius: i32| (cx + way * radius * a / 100, cy + radius * b / 100);
        let mut shape = [(cx + way * size, y * 16); 8];
        for (to, from) in shape.iter_mut().zip(ARC) {
            *to = on(from, size);
        }
        polygon16(self.t, &shape, face & 0xFF_FFFF, self.smooth);
        // the line, in the middle of its thickness and inside the rectangle
        let clip = if way > 0 { [x, y - side, x + side + self.line(1), y] } else { [x - side - self.line(1), y - side, x, y] };
        let smooth = self.smooth;
        self.within(clip, |p| {
            for pair in ARC.windows(2) {
                line16(p.t, on(pair[0], size + half), on(pair[1], size + half), 2 * half, edge, smooth);
            }
        });
    }

    /// The side of a caption glyph along a length: 10, 12, 15, 15 and 20 from
    /// 100 to 200 % [bridge w11/01], or the next that is exactly in the middle.
    fn glyph(&self, room: i32) -> i32 {
        let (most, n) = (self.scale.px16(10) / 16, self.scale.whole());
        fit(room, [15 * n, 12 * n].into_iter().find(|side| *side <= most).unwrap_or(10 * n) * 16)
    }

    fn caption_button(&mut self, r: Rect, button: CaptionButton, corner: bool) {
        let c = self.c;
        let close = button == CaptionButton::Close;
        let live = !self.disabled() && look(self.state) > 0;
        if live {
            let layer = match (close, self.has(State::PUSHED)) {
                (true, false) => solid(m::CLOSE.0),
                (true, true) => at(m::CLOSE.0, m::CLOSE.1),
                (false, false) => c.subtle_hot,
                (false, true) => c.subtle_pushed,
            };
            // the last button follows the corner of the window
            let radius = self.px(m::CAPTION.radius) - self.px(m::CAPTION.border);
            let corners = if corner { Corners { tr: radius, ..Corners::NONE } } else { Corners::NONE };
            self.fill_corners(r, corners, layer);
        }
        let base = c.base & 0xFF_FFFF;
        let ink = if self.disabled() {
            over(base, c.text_disabled)
        } else if close && live {
            0xFF_FFFF
        } else if self.has(State::PUSHED) {
            over(base, c.text_secondary)
        } else if live || self.has(State::ACTIVE) {
            over(base, c.text)
        } else {
            over(base, c.text_tertiary)
        };
        self.caption_glyph(r, button, ink);
    }

    fn caption_glyph(&mut self, r: Rect, button: CaptionButton, ink: Rgb) {
        let (w, h, line) = (self.glyph(r[2] - r[0]), self.glyph(r[3] - r[1]), self.line(1));
        let (x, y) = (mid(r[0], r[2], w), mid(r[1], r[3], h));
        let g = [x, y, x + w, y + h];
        let radius = self.px(1);
        match button {
            CaptionButton::Minimize => {
                // one line in an even height is half a pixel above the middle:
                // two would be heavier than the other glyphs
                let y = mid(r[1], r[3], line);
                self.t.fill([x, y, x + w, y + line], ink);
            }
            CaptionButton::Maximize | CaptionButton::SystemMenu => self.stroke(g, radius, line, solid(ink)),
            CaptionButton::Restore => {
                let d = (w / 5).max(line + 1);
                let front = [g[0], g[1] + d, g[2] - d, g[3]];
                self.stroke(front, radius, line, solid(ink));
                // what the front leaves of the one behind
                let behind = [g[0] + d, g[1], g[2], g[3] - d];
                self.within([g[0], g[1], g[2], front[1]], |p| p.stroke(behind, 2 * radius, line, solid(ink)));
                self.within([front[2], front[1], g[2], g[3]], |p| p.stroke(behind, 2 * radius, line, solid(ink)));
            }
            CaptionButton::Close => {
                let (x0, y0, x1, y1) = (g[0] * 16 + 8, g[1] * 16 + 8, g[2] * 16 - 8, g[3] * 16 - 8);
                line16(self.t, (x0, y0), (x1, y1), line * 17, ink, self.smooth);
                line16(self.t, (x1, y0), (x0, y1), line * 17, ink, self.smooth);
            }
            CaptionButton::Help => {
                let b = Mark { x: (r[0] + r[2]) * 8, y: (r[1] + r[3]) * 8, side: w.min(h) * 16 };
                self.polyline(b, &[(26, 25), (34, 9), (50, 4), (66, 9), (74, 25), (66, 41), (50, 52), (50, 68)], 17, ink);
                self.polyline(b, &[(50, 92), (50, 93)], 24, ink);
            }
        }
    }

    /// The title band and the line around the window. The client area is not
    /// touched. The line is translucent over what is behind the window, as in
    /// Windows; the host cuts the corners.
    fn window_back(&mut self, r: Rect, caption: i32, border: i32) {
        let title = self.color(if self.has(State::ACTIVE) { 2 } else { 3 });
        if border <= 0 {
            // maximized: no line and square corners
            return self.t.fill([r[0], r[1], r[2], (r[1] + caption).min(r[3])], title);
        }
        let radius = self.px(m::CAPTION.radius);
        if caption > 0 {
            let band = [r[0] + border, r[1] + border, r[2] - border, (r[1] + border + caption).min(r[3] - border)];
            if !is_empty(band) {
                self.fill_corners(band, Corners::top((radius - border).max(0)), solid(title));
            }
        }
        self.stroke(r, radius, border, self.c.surface_stroke);
    }

    fn window_border(&mut self, r: Rect, _: BorderKind, width: i32) {
        self.stroke(r, 0, width, solid(self.color(15)));
        let line = width.min(self.line(1));
        self.stroke(r, 0, line, self.c.surface_stroke);
    }

    fn scroll(&mut self, r: Rect, part: ScrollPart, vertical: bool) {
        // the pointer over any part of the bar opens it
        let live = [State::PUSHED, State::HOT, State::NEAR].into_iter().any(|s| self.has(s));
        let color = if self.disabled() { self.c.strong_disabled } else { self.c.strong };
        match part {
            // the bar at rest is only the thin thumb
            ScrollPart::Track => {
                if live {
                    self.fill(r, i32::MAX, self.theme.flyout());
                }
            }
            ScrollPart::Thumb => {
                let (thin, wide) = m::SCROLL_THUMB;
                let (across, end) = (if vertical { r[2] - r[0] } else { r[3] - r[1] }, self.px(3));
                let (from, size) = if live {
                    let size = fit(across, self.scale.px16(wide));
                    (mid(0, across, size), size)
                } else {
                    // against the edge of the view, 2 from it
                    let size = self.px(thin);
                    ((across - self.px(2) - size).max(0), size)
                };
                let thumb = if vertical {
                    let end = end.min((r[3] - r[1] - 1) / 2);
                    [r[0] + from, r[1] + end, (r[0] + from + size).min(r[2]), r[3] - end]
                } else {
                    let end = end.min((r[2] - r[0] - 1) / 2);
                    [r[0] + end, r[1] + from, r[2] - end, (r[1] + from + size).min(r[3])]
                };
                self.fill(thumb, i32::MAX, color);
            }
            // only for who asks: this theme gives them no room
            ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
                let b = self.mark(r, 8);
                let s = if part == ScrollPart::ArrowStart { 1 } else { -1 };
                let (tip, base) = (50 - 28 * s, 50 + 28 * s);
                let points = if vertical { [(5, base), (50, tip), (95, base)] } else { [(base, 5), (tip, 50), (base, 95)] };
                let color = over(self.c.base & 0xFF_FFFF, color);
                // its corners are round
                let width = self.px(12);
                for i in 0..3 {
                    line16(self.t, b.at(points[i]), b.at(points[(i + 1) % 3]), width, color, self.smooth);
                }
                polygon16(self.t, &points.map(|p| b.at(p)), color, self.smooth);
            }
        }
    }

    /// The generic bevel in the colours of this theme.
    fn edge(&mut self, r: Rect, e: Edge) {
        let (face, light, dark) = (self.color(15), self.color(20), self.color(16));
        let layer = [(light, dark), (dark, light)];
        draw_edge(self.t, r, e, layer, layer, face);
    }

    /// A horizontal or a vertical hairline, as the rectangle is shaped.
    fn hairline(&mut self, r: Rect, color: Argb) {
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let line = self.line(1).min(w).min(h);
        let r = if w >= h {
            let y = mid(r[1], r[3], line);
            [r[0], y, r[2], y + line]
        } else {
            let x = mid(r[0], r[2], line);
            [x, r[1], x + line, r[3]]
        };
        self.fill(r, 0, color);
    }

    fn page_radius(&self) -> i32 {
        self.px(self.theme.page_radius())
    }

    /// A card in a page, over whatever is behind.
    fn card(&mut self, r: Rect) {
        let c = self.c;
        let face = self.pick([c.card, c.card_secondary, c.control_pushed, c.control_disabled]);
        self.framed(r, self.page_radius(), face, c.card_stroke);
        self.halo(r, self.page_radius());
    }

    /// The same for what is not pointed at.
    fn panel(&mut self, r: Rect) {
        self.state = self.state.only(State::DISABLED);
        self.card(r);
    }

    fn day(&mut self, r: Rect) {
        let (gap, line) = (self.line(1), self.line(1));
        let b = square(inset(r, gap), i32::MAX);
        if is_empty(b) {
            return;
        }
        let (today, selected) = (self.has(State::DEFAULT), self.has(State::SELECTED));
        let accent = self.accent();
        if today {
            self.fill(b, i32::MAX, accent);
            if selected {
                self.stroke(inset(b, line), i32::MAX, line, solid(self.theme.color(ColorRole::OnAccent)));
            }
        } else {
            self.subtle(b, i32::MAX);
            if selected {
                // pressed, only the layer is left
                self.stroke(b, i32::MAX, line, if self.has(State::PUSHED) && !self.disabled() { self.c.subtle_pushed } else { accent });
            }
        }
        self.ring(b, i32::MAX);
    }

    fn common(&mut self, r: Rect, common: Common) -> Drawn {
        let c = self.c;
        let accent = WinUi::accented(Part::Common(common), self.state);
        match common {
            Common::Button(ButtonKind::Text) => {
                let radius = self.corner(Corner::Button);
                self.subtle(r, radius);
                self.halo(r, radius);
            }
            Common::Button(_) => self.button(r, self.corner(Corner::Button), accent),
            Common::IconButton(kind) => self.icon_button(r, kind, accent),
            Common::Fab => self.button(r, self.corner(Corner::Fab), true),
            Common::Chip => self.button(r, self.corner(Corner::Chip), accent),
            Common::NavButton => self.icon_button(r, IconButtonKind::Standard, false),
            // these stand on whatever is behind them, with nothing of their own
            Common::ToolGroup | Common::ToolBar | Common::CommandBar | Common::CaptionGroup | Common::SegmentTrack | Common::Breadcrumb => {}
            Common::Switch { position } => self.switch(r, position),
            Common::SliderTrack { value } => self.slider_track(r, value),
            Common::SliderThumb => self.slider_thumb(r),
            Common::Progress { value } => self.progress(r, value),
            Common::ProgressBusy { phase } => self.busy(r, phase),
            Common::ProgressRing { value } => self.ring_progress(r, 0, i32::from(value.min(1000)) * 256 / 1000),
            // a turn, while the arc grows to half of it and shrinks
            Common::ProgressRingBusy { phase } => {
                let p = i32::from(phase);
                self.ring_progress(r, 2 * p, 16 + (128 - (p - 128).abs()) * 7 / 8);
            }
            Common::SpinButton { up } => {
                let radius = self.corner(Corner::Button);
                let gap = self.line(1);
                self.subtle(inset(r, gap), inner(radius, gap));
                let color = self.text_of(Part::Common(common));
                let b = self.mark(r, 8);
                let (tip, base) = if up { (28, 72) } else { (72, 28) };
                self.polyline(b, &[(6, base), (50, tip), (94, base)], 17, color);
            }
            Common::Field { .. } | Common::Combo { .. } => self.field(r),
            // a button that opens a list: the focus goes around it
            Common::Select { .. } => {
                let radius = self.corner(Corner::Field);
                self.control_face(r, radius);
                if self.has(State::ERROR) && !self.disabled() {
                    let width = self.line(1);
                    self.stroke(r, radius, width, c.critical);
                }
                self.halo(r, radius);
            }
            // the view of the rows, with a quiet line all round
            Common::ListFrame => {
                let (radius, view) = (self.corner(Corner::Field), self.role(ColorRole::View));
                self.framed(r, radius, view, if self.has(State::ERROR) { c.critical } else { c.card_stroke });
            }
            Common::WindowBack { caption, border } => self.window_back(r, caption, border),
            Common::CaptionButton(button, place) => self.caption_button(r, button, button == CaptionButton::Close && place.is_last()),
            Common::TabStrip => {
                let (line, color) = (self.line(1), self.card_line(c.tertiary));
                self.t.fill([r[0], r[3] - line, r[2], r[3]], color);
            }
            Common::Tab(place) => self.tab(r, place),
            Common::TabPanel => {
                let (radius, line) = (self.corner(Corner::Card), self.line(1));
                self.fill_corners(r, Corners::bottom(radius), solid(c.tertiary & 0xFF_FFFF));
                self.stroke_corners(r, Corners::bottom(radius), c.card_stroke);
                let color = self.card_line(c.tertiary);
                self.t.fill([r[0], r[1], r[2], r[1] + line], color);
            }
            Common::Segment(_) => {
                if self.has(State::SELECTED) || self.has(State::CHECKED) {
                    self.pill_below(r);
                }
                self.ring(r, self.corner(Corner::Segment));
            }
            Common::Badge => self.fill(r, i32::MAX, self.mark_accent()),
            Common::Card(CardKind::Filled | CardKind::Outlined) => self.card(r),
            Common::TaskPaneBody => self.panel(r),
            Common::Card(CardKind::Elevated) => {
                let radius = self.corner(Corner::Card);
                self.elevated(r, Corner::Card, m::TIP_SHADOW, self.theme.flyout() & 0xFF_FFFF, c.flyout_stroke);
                self.subtle(r, radius);
                self.halo(r, radius);
            }
            Common::Card(CardKind::Pane) => {
                let (radius, width) = (self.corner(Corner::Card), self.line(1));
                self.fill(r, radius, self.role(ColorRole::View));
                self.stroke(r, radius, width, c.card_stroke);
                self.halo(r, radius);
            }
            Common::ListRow => self.item(r, Corner::Row, self.has(State::SELECTED)),
            Common::SideItem | Common::RailItem => self.item(r, Corner::SideItem, self.has(State::SELECTED)),
            Common::NavigationItem => {
                let (r, radius) = (self.row(r), self.corner(Corner::SideItem));
                // the selected one has no layer, not even under the pointer
                if self.has(State::SELECTED) { self.pill_below(r) } else { self.subtle(r, radius) }
                self.ring(r, radius);
            }
            Common::ColumnHeader(place) => {
                self.t.fill(r, self.color(5));
                let (line, d) = (self.line(1), self.px(8).min((r[3] - r[1]) / 3));
                let layer = self.pick([0, c.subtle_hot, c.subtle_pushed, 0]);
                self.fill(r, 0, layer);
                let color = self.role(ColorRole::Line);
                if !place.is_last() {
                    self.fill([r[2] - line, r[1] + d, r[2], r[3] - d], 0, color);
                }
                self.fill([r[0], r[3] - line, r[2], r[3]], 0, color);
                self.ring(r, 0);
            }
            Common::Divider => self.hairline(r, self.role(ColorRole::Line)),
            Common::TaskPane => self.t.fill(r, self.color(15)),
            Common::StatusBar | Common::NavigationBar => {
                self.t.fill(r, self.color(15));
                let (line, color) = (self.line(1), self.role(ColorRole::Line));
                self.fill([r[0], r[1], r[2], r[1] + line], 0, color);
            }
            // the colour of the window, with no line: the contents have theirs
            Common::SideBar => self.fill(r, 0, self.role(ColorRole::SideBar)),
            Common::PopupList => self.elevated(r, Corner::Menu, m::MENU_SHADOW, self.color(4), c.flyout_stroke),
            Common::Tooltip => self.elevated(r, Corner::Tooltip, m::TIP_SHADOW, self.theme.flyout() & 0xFF_FFFF, c.flyout_stroke),
            Common::Snackbar => self.elevated(r, Corner::Snackbar, m::MENU_SHADOW, c.tertiary & 0xFF_FFFF, c.surface_stroke),
            Common::Dialog { foot } => self.dialog(r, foot),
            Common::MenuTitle => {
                let d = self.px(m::MENU_TITLE_MARGIN).min((r[3] - r[1] - 1) / 2);
                let (r, radius) = ([r[0], r[1] + d, r[2], r[3] - d], self.corner(Corner::MenuItem));
                if !self.disabled() {
                    let open = self.has(State::OPEN) || self.has(State::PUSHED) || self.has(State::SELECTED);
                    self.fill(r, radius, if open { c.subtle_pushed } else if self.has(State::HOT) { c.subtle_hot } else { 0 });
                }
                self.ring(r, radius);
            }
            Common::Scrim => self.fill(r, 0, c.smoke),
            Common::ExpanderHeader => {
                let (radius, line) = (self.page_radius(), self.line(1));
                let corners = if self.has(State::OPEN) { Corners::top(radius) } else { Corners::all(radius) };
                self.fill_corners(inset(r, line), corners.inner(line), c.card);
                self.stroke_corners(r, corners, c.card_stroke);
                if !self.disabled() && look(self.state) > 0 {
                    // the pointer lights the button of the chevron alone
                    let side = fit(r[3] - r[1], self.scale.px16(32));
                    let middle = r[2] - self.px(self.theme.size(Size::CardPad)) - self.px(self.theme.size(Size::Icon)) / 2;
                    let (x, y) = (middle - side / 2, mid(r[1], r[3], side));
                    let radius = self.corner(Corner::Button);
                    let layer = self.pick([0, c.subtle_hot, c.subtle_pushed, 0]);
                    self.within(r, |p| p.fill([x, y, x + side, y + side], radius, layer));
                }
                self.ring(r, radius);
            }
            Common::ExpanderBody => {
                let (corners, line) = (Corners::bottom(self.page_radius()), self.line(1));
                let inside = [r[0] + line, r[1], r[2] - line, r[3] - line];
                self.fill_corners(inside, corners.inner(line), c.card_secondary);
                // the header already has the line on top
                self.within(r, |p| p.stroke_corners([r[0], r[1] - line, r[2], r[3]], corners, c.card_stroke));
            }
            Common::TreeToggle => {
                let color = self.text_of(Part::Common(common));
                self.chevron(r, 10, self.has(State::OPEN), color);
            }
            Common::CalendarDay => self.day(r),
            Common::TaskPaneHeader => {
                let radius = self.corner(Corner::Row);
                // an open section stays open: it is not a look
                self.state = self.state.without(State::OPEN);
                self.subtle(r, radius);
                self.ring(r, radius);
            }
            // the text alone tells the state
            Common::BreadcrumbSegment => self.ring(r, self.corner(Corner::Field)),
            _ => return Drawn::NotDrawn,
        }
        Drawn::Done
    }
}

pub(crate) fn draw(theme: &WinUi, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
    if is_empty(r) {
        return Drawn::Done;
    }
    let state = settled(part, state);
    let mut pen = Pen {
        theme,
        c: &theme.res,
        scale: theme.tuning().scale,
        smooth: if theme.effect(Effect::Smooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth },
        shadows: theme.effect(Effect::Shadow) != 0,
        t,
        state,
        colors,
    };
    let c = pen.c;
    match part {
        Part::DialogFace => pen.t.fill(r, pen.color(15)),
        Part::PushButton => pen.button(r, pen.corner(Corner::Button), WinUi::accented(part, state)),
        Part::CheckBox => pen.check(r),
        Part::RadioButton => pen.radio(r),
        Part::GroupBox => pen.panel(r),
        Part::FieldFrame => pen.field_line(r, pen.corner(Corner::Field)),
        Part::DropButton => {
            let color = pen.text_of(part);
            pen.chevron(r, 12, true, color);
        }
        Part::Scroll { part, vertical } => pen.scroll(r, part, vertical),
        Part::SizeGrip => {
            let b = Mark::new(r, i32::MAX);
            let ink = over(c.base & 0xFF_FFFF, c.text_tertiary);
            for from in [20, 45, 70] {
                pen.polyline(b, &[(from, 90), (90, from)], 16, ink);
            }
        }
        Part::FocusRect => pen.focus(r, pen.corner(Corner::Check)),
        Part::Edge(e) => pen.edge(r, e),
        Part::WindowBorder { kind, width } => pen.window_border(r, kind, width),
        // nothing is specific to the band: no line, no gradient
        Part::Caption => {}
        Part::CaptionButton(button) => pen.caption_button(r, button, false),
        Part::MenuBar => pen.t.fill(r, pen.color(30)),
        Part::MenuItem => {
            // checked is the current value of a list that drops
            pen.state = state.when(state.has(State::SELECTED) || state.has(State::OPEN), State::HOT);
            pen.item(r, Corner::MenuItem, state.has(State::CHECKED));
        }
        Part::MenuPopup => pen.elevated(r, Corner::Menu, m::MENU_SHADOW, pen.color(4), c.flyout_stroke),
        Part::MenuSeparator => pen.hairline(r, c.divider),
        Part::MenuCheck => {
            let (b, ink) = (pen.mark(r, 12), pen.text_of(part));
            pen.polyline(b, &[(8, 51), (36, 79), (92, 21)], 18, ink);
        }
        Part::MenuArrow => {
            let ink = pen.text_of(part);
            pen.chevron(r, 10, false, ink);
        }
        Part::Common(common) => return pen.common(r, common),
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}
