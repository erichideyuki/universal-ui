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
    self, Brush, Corners, Smoothing, arc16, centred, disc16, fill_round, inset, intersect, is_empty, isqrt, line16, mix, polygon16, ring16, sweep16, shadow,
    square, stroke_round,
};
use uui_scene::{Axis, Image, Mask, MaskDepth, Pattern8, Scale, fit, mid, upright};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, Edge, Effect, Fade, IconButtonKind, Mark as Whose, ONE, Part, Place,
    Rect, Rgb, ScrollPart, Size, State, Style, Target, between, bezier, draw_edge, part_of, quarter_turn, rgb, turn,
};

use crate::resources::{Argb, Resources};
use crate::{WinUi, at, look, measures as m, motion, over, settled, solid};

pub(crate) mod tools;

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

    // `mask_back` stays as it is: it comes back to `mask`, which has the opacity
    fn mirrored(&self) -> bool {
        self.t.mirrored()
    }

    fn clip(&self) -> Rect {
        self.t.clip()
    }

    fn set_clip(&mut self, clip: Rect) {
        self.t.set_clip(clip);
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        self.t.veil(r, color, self.alpha);
    }

    fn shape(&mut self, shape: &shape::Shape) -> bool {
        match *shape {
            shape::Shape::Fill(r, corners, shape::Brush::Solid(color), s) => self.t.shape(&shape::Shape::Blend(r, corners, color, self.alpha, s)),
            _ => false,
        }
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        // the shapes give rows of coverage
        if mask.depth != MaskDepth::A8 || mask.height != 1 {
            return self.t.mask(x, y, mask, color);
        }
        for (i, part) in mask.bits[..mask.width as usize].chunks(RUN).enumerate() {
            let mut row = [0; RUN];
            for (to, from) in row.iter_mut().zip(part) {
                *to = ((u32::from(*from) * u32::from(self.alpha) + 127) / 255) as u8;
            }
            self.t.mask(x + (i * RUN) as i32, y, &Mask { width: part.len() as i32, stride: RUN, bits: &row, ..*mask }, color);
        }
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

/// `c` with a share of its opacity.
fn share_of(c: Argb, share: i32) -> Argb {
    (part_of((c >> 24) as i32, share.clamp(0, ONE)) as u32) << 24 | (c & 0xFF_FFFF)
}

/// Goes from a colour to another, as `number` does it with a number: what is not there has no colour of its own to show.
fn tinted(number: impl Fn(&dyn Fn(State) -> i32) -> i32, color: impl Fn(State) -> Argb) -> Argb {
    let alpha = |s| (color(s) >> 24) as i32;
    let all = number(&alpha).clamp(0, 255);
    if all == 0 {
        return 0;
    }
    let channel = |shift: u32| {
        let v = number(&|s| alpha(s) * (color(s) >> shift & 0xFF) as i32);
        (((v + all / 2) / all).clamp(0, 255) as u32) << shift
    };
    (all as u32) << 24 | channel(16) | channel(8) | channel(0)
}

/// Two shades of the same thing, one going as the other comes.
fn crossed(from: Argb, to: Argb, share: i32) -> Argb {
    match share {
        ..=0 => from,
        ONE.. => to,
        _ => tinted(|of| between(of(State::NONE), of(State::CHECKED), share), |s| if s == State::NONE { from } else { to }),
    }
}

/// What a part needs to paint itself.
struct Pen<'a> {
    theme: &'a WinUi,
    part: Part,
    c: &'a Resources,
    scale: Scale,
    smooth: Smoothing,
    shadows: bool,
    t: &'a mut dyn Target,
    /// The state it goes to, and how far it has come.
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

/// The accent softened, for the tonal button and a chip that is on.
fn soft_in(accent: Rgb, s: State) -> Argb {
    at(accent, [44, 33, 62][look(s)])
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

    /// From here on the state is this one; what was changing goes on.
    fn settle(&mut self, state: State) {
        self.fade = self.fade.to(state);
        self.state = state;
    }

    /// A colour that depends on the state, on its way from one to the other.
    fn tint(&self, color: impl Fn(State) -> Argb) -> Argb {
        if self.fade.is_rest() {
            return color(self.state);
        }
        tinted(|of| self.fade.number(of), |s| color(settled(self.part, s)))
    }

    /// One of the values at rest, under the pointer, pressed and disabled.
    fn pick(&self, values: [Argb; 4]) -> Argb {
        self.tint(|s| values[if s.has(State::DISABLED) { 3 } else { look(s) }])
    }

    fn accent_in(&self, s: State) -> Argb {
        if s.has(State::DISABLED) { self.c.accent_disabled } else { self.theme.marks.fill[look(s)] }
    }

    fn accent(&self) -> Argb {
        self.tint(|s| self.accent_in(s))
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
        b.path(self.t, points, width, color, self.smooth);
    }

    /// The same for a mark that is not turned over in a window from right to left: a tick.
    fn upright(&mut self, b: Mark, points: &[(i32, i32)], width: i32, color: Rgb) {
        let (width, smooth) = (self.px(width), self.smooth);
        upright(self.t, b.across(), |t| b.path(t, points, width, color, smooth));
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

    /// A capsule by its sides in sixteenths, for what is between two places. In whole pixels it is [`Pen::fill`].
    fn capsule16(&mut self, b: Rect, color: Argb) {
        if b.iter().all(|v| v % 16 == 0) {
            return self.fill(b.map(|v| v / 16), i32::MAX, color);
        }
        let (w, h, s) = (b[2] - b[0], b[3] - b[1], self.smooth);
        // rounded to one side also where they are negative, out of the window
        let (thick, x, y) = (w.min(h), (b[0] + b[2]) >> 1, (b[1] + b[3]) >> 1);
        if thick > 0 {
            let (dx, dy) = ((w - thick) / 2, (h - thick) / 2);
            through(self.t, color, |t, c| match (dx, dy) {
                (0, 0) => disc16(t, x, y, thick / 2, c, s),
                _ => line16(t, (x - dx, y - dy), (x + dx, y + dy), thick, c, s),
            });
        }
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

    /// `CircleElevationBorderBrush`: a small disc is darker from the middle down. `there` is how much of the line there is.
    fn disc_line(&mut self, r: Rect, there: i32) {
        let [near, far] = [self.c.stroke_strong_end, self.c.stroke].map(|c| share_of(c, there));
        if self.shadows {
            let (share, hold) = m::DISC_ELEVATION;
            self.graded16(r, i32::MAX, true, ((r[3] - r[1]) * 16 * share / 100, hold), near, far);
        } else {
            let width = self.line(1);
            self.stroke(r, i32::MAX, width, far);
        }
    }

    /// The same of a capsule in sixteenths.
    fn disc_line16(&mut self, b: Rect, there: i32) {
        if b.iter().all(|v| v % 16 == 0) {
            return self.disc_line(b.map(|v| v / 16), there);
        }
        if b[2] - b[0] != b[3] - b[1] {
            return self.disc_line(b.map(|v| (v + 8) >> 4), there);
        }
        // the upper half and the lower one, which is as dark as the gradient holds
        let (x, y, r, width, s) = ((b[0] + b[2]) >> 1, (b[1] + b[3]) >> 1, (b[3] - b[1]) / 2, self.line(1) * 16, self.smooth);
        let middle = (y + r * (100 - 2 * m::DISC_ELEVATION.0 + 20) / 100 + 8) >> 4;
        let all = [(b[0] >> 4) - 1, (b[1] >> 4) - 1, (b[2] >> 4) + 2, (b[3] >> 4) + 2];
        let foot = if self.shadows { self.c.stroke_strong_end } else { self.c.stroke };
        for (part, color) in [([all[0], all[1], all[2], middle], self.c.stroke), ([all[0], middle, all[2], all[3]], foot)] {
            self.within(part, |p| through(p.t, share_of(color, there), |t, c| ring16(t, x, y, r - width / 2, width, c, s)));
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
        self.fill(r, radius, self.face());
        if !self.disabled() && !self.has(State::PUSHED) {
            let near = if self.shadows { self.c.accent_stroke_end } else { self.c.accent_stroke };
            self.graded(r, radius, true, m::ELEVATION, near, self.c.accent_stroke);
        }
    }

    /// The colour of a button, on its way between any two of its looks.
    fn face(&self) -> Argb {
        let c = self.c;
        let bare = matches!(self.part, Part::Common(Common::IconButton(IconButtonKind::Standard) | Common::NavButton));
        let (chip, accent) = (self.part == Part::Common(Common::Chip), self.theme.marks.fill[0] & 0xFF_FFFF);
        self.tint(|s| {
            if WinUi::accented(self.part, s) {
                self.accent_in(s)
            } else if bare {
                self.subtle_in(s)
            } else if chip && !s.has(State::DISABLED) && (s.has(State::CHECKED) || s.has(State::SELECTED)) {
                soft_in(accent, s)
            } else {
                [c.control, c.control_hot, c.control_pushed, c.control_disabled][if s.has(State::DISABLED) { 3 } else { look(s) }]
            }
        })
    }

    fn control_face(&mut self, r: Rect, radius: i32) {
        let (face, width) = (self.face(), self.line(1));
        self.fill(inset(r, width), inner(radius, width), face);
        self.elevation(r, radius);
    }

    fn button(&mut self, r: Rect, radius: i32, accent: bool) {
        if accent { self.accent_face(r, radius) } else { self.control_face(r, radius) }
        self.halo(r, radius);
    }

    /// The layer of what has no face at rest.
    fn subtle(&mut self, r: Rect, radius: i32) {
        self.fill(r, radius, self.tint(|s| self.subtle_in(s)));
    }

    fn subtle_in(&self, s: State) -> Argb {
        if s.has(State::DISABLED) {
            0
        } else if s.has(State::PUSHED) {
            self.c.subtle_pushed
        } else if s.has(State::HOT) || s.has(State::OPEN) {
            self.c.subtle_hot
        } else {
            0
        }
    }

    /// The accent softened: a kind WinUI does not have.
    fn tonal(&mut self, r: Rect, radius: i32) {
        let accent = self.theme.marks.fill[0] & 0xFF_FFFF;
        let off = self.c.control_disabled;
        let face = self.tint(|s| if s.has(State::DISABLED) { off } else { soft_in(accent, s) });
        self.fill(r, radius, face);
        self.halo(r, radius);
    }

    /// A line around, without the darker foot of the button of the system.
    fn outlined(&mut self, r: Rect, radius: i32) {
        let c = self.c;
        let face = self.pick([0, c.subtle_hot, c.subtle_pushed, 0]);
        self.fill(r, radius, face);
        let width = self.line(1);
        self.stroke(r, radius, width, c.stroke_strong_end);
        self.halo(r, radius);
    }

    fn icon_button(&mut self, r: Rect, kind: IconButtonKind, accent: bool) {
        let radius = self.corner(Corner::IconButton);
        if !accent && kind == IconButtonKind::Tonal {
            return self.tonal(r, radius);
        }
        if !accent && kind == IconButtonKind::Outlined {
            return self.outlined(r, radius);
        }
        if accent || matches!(kind, IconButtonKind::Tonal | IconButtonKind::Outlined) {
            return self.button(r, radius, accent);
        }
        // a chosen one that is let go goes back from the accent
        self.fill(r, radius, self.face());
        self.halo(r, radius);
    }

    /// The face of an empty box, circle or switch. `fades` is for the line of the
    /// first two, which is weaker while pressed.
    fn hollow(&mut self, r: Rect, radius: i32, fades: bool, there: i32) {
        let c = self.c;
        let face = self.pick([c.alt, c.alt_hot, c.alt_pushed, c.alt_disabled]);
        let line = self.tint(|s| if s.has(State::DISABLED) || (fades && s.has(State::PUSHED)) { c.strong_stroke_disabled } else { c.strong_stroke });
        self.framed(r, radius, share_of(face, there), share_of(line, there));
    }

    /// The colour of a mark on the accent.
    fn on_accent(&self, part: Part) -> Rgb {
        rgb(uui_theme::Theme::label(self.theme, part, self.state, self.colors).color)
    }

    fn check(&mut self, r: Rect) {
        let b = square(r, self.px(self.theme.size(Size::Check)));
        let (corner, mixed) = (self.corner(Corner::Check), self.has(State::MIXED));
        let ink = self.on_accent(Part::Common(Common::Button(ButtonKind::Filled)));
        let mark = Mark::new(b, i32::MAX);
        let there = self.fade.of(State::CHECKED);
        if self.has(State::CHECKED) || mixed {
            self.fill(b, corner, self.accent());
            if mixed {
                let (w, h) = (fit(b[2] - b[0], mark.side * 2 / 5), fit(b[3] - b[1], self.scale.px16(3) / 2));
                self.t.fill(centred(b, w, h), ink);
            } else {
                self.tick(mark, 0, there, ink);
            }
        } else {
            self.hollow(b, corner, true, ONE);
            // the colour does not change with the box: it is hardly seen
            self.tick(mark, ONE - there, ONE, ink);
        }
        self.halo(b, corner);
    }

    /// The mark of a check box from a share of its length to another.
    fn tick(&mut self, b: Mark, from: i32, to: i32, ink: Rgb) {
        const POINTS: [(i32, i32); 3] = [(26, 51), (42, 67), (74, 33)];
        // of the whole, what the first stroke is: 22.6 and 46.7
        const FIRST: i32 = ONE / 1000 * 326;
        let (from, to) = (from.clamp(0, ONE), to.clamp(0, ONE));
        if from >= to {
            return;
        }
        let width = self.px(20);
        for (pair, start, end) in [(&POINTS[..2], 0, FIRST), (&POINTS[1..], FIRST, ONE)] {
            let (a, z) = (from.max(start), to.min(end));
            if a >= z {
                continue;
            }
            let (p, q) = (b.at(pair[0]), b.at(pair[1]));
            let at = |v: i32| {
                let share = (i64::from(v - start) * i64::from(ONE) / i64::from(end - start)) as i32;
                (between(p.0, q.0, share), between(p.1, q.1, share))
            };
            let smooth = self.smooth;
            upright(self.t, b.across(), |t| line16(t, at(a), at(z), width, ink, smooth));
        }
    }

    fn radio(&mut self, r: Rect) {
        let b = square(r, self.px(self.theme.size(Size::Radio)));
        let on = self.has(State::CHECKED);
        if on {
            self.fill(b, i32::MAX, self.accent());
        } else {
            self.hollow(b, i32::MAX, true, ONE);
        }
        // pressing an empty one already shows a dot
        if on || (self.has(State::PUSHED) && !self.disabled()) {
            let size = self.fade.measure(|s| {
                let size = match look(s) {
                    _ if s.has(State::DISABLED) => m::RADIO_DOT[1],
                    0 | 1 if !on => m::RADIO_DOT_EMPTY,
                    look => m::RADIO_DOT[look],
                };
                // as large in a box of another size
                fit(b[3] - b[1], self.scale.px16(size) * self.theme.size(Size::Radio) / 20) * 16
            });
            let (x, y) = ((b[0] + b[2]) * 8, (b[1] + b[3]) * 8);
            let dot = [x - size / 2, y - size / 2, x + size / 2, y + size / 2];
            // white over the disabled accent too
            let ink = solid(self.theme.color(ColorRole::OnAccent));
            self.capsule16(dot, ink);
            if size > self.px(6) * 16 {
                self.disc_line16(dot, ONE);
            }
        }
        self.halo(b, i32::MAX);
    }

    fn switch(&mut self, r: Rect, position: u16) {
        let track = self.band(r, self.theme.size(Size::SwitchHeight));
        let (position, high) = (i32::from(position.min(1000)), track[3] - track[1]);
        // how much of the look of one that is on there is: at rest, where the knob is tells it
        let on = match self.fade.of(State::CHECKED) {
            share if share == if self.has(State::CHECKED) { ONE } else { 0 } && matches!(position, 0 | 1000) => if position >= 500 { ONE } else { 0 },
            share => share,
        };
        if on < ONE {
            self.hollow(track, i32::MAX, false, ONE - on);
        }
        if on > 0 {
            self.fill(track, i32::MAX, share_of(self.accent(), on));
        }
        // in proportion to the height, as the original does in its 20
        let sized = |v: i32| self.scale.px16(v) * self.theme.size(Size::SwitchHeight) / 20;
        let look_of = |s: State| if s.has(State::DISABLED) { 0 } else { look(s) };
        let tall = |s| fit(high, sized([m::KNOB[0], m::KNOB[1], m::KNOB_PUSHED.1][look_of(s)]));
        let h = self.fade.measure(|s| tall(s) * 16);
        let w = self.fade.measure(|s| if look_of(s) == 2 { (sized(m::KNOB_PUSHED.0) + 8) / 16 } else { tall(s) } * 16);
        // the same space beside it as above it
        let side = (high * 16 - h) / 2;
        let way = ((track[2] - track[0]) * 16 - 2 * side - w).max(0);
        let (x, y) = (track[0] * 16 + side + way * position / 1000, track[1] * 16 + side);
        let knob = [x, y, x + w, y + h];
        let ink = |on| {
            self.tint(|s| match (on, s.has(State::DISABLED)) {
                (true, true) => self.c.on_accent_disabled,
                (true, false) => self.role(ColorRole::OnAccent),
                (false, true) => self.c.text_disabled,
                (false, false) => self.c.text_secondary,
            })
        };
        let ink = crossed(ink(false), ink(true), on);
        self.capsule16(knob, ink);
        if on > 0 && !self.disabled() {
            self.disc_line16(knob, on);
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
        let radius = self.fade.measure(|s| self.px(m::SLIDER_DOT[if s.has(State::DISABLED) { 1 } else { look(s) }]) * self.theme.size(Size::SliderThumb) / (2 * 22));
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

    /// Two runs that cross the bar, of 40 and 60 % of it, the second later: from 0.4 before it to 1.2, and from 0.9 before to
    /// 0.996, over a turn of 2 seconds (`ProgressBar.xaml`, `ProgressBar.cpp`).
    fn busy(&mut self, r: Rect, clock: u32) {
        let bar = self.band(r, self.theme.size(Size::Progress));
        let (w, h) = ((bar[2] - bar[0]) * 16, (bar[3] - bar[1]) * 16);
        let (now, old, color) = (i32::from(turn(clock, 2000).wrapping_add(motion::BUSY_BAR)), self.t.clip(), self.mark_accent());
        self.t.set_clip(intersect(old, bar));
        for (from, to, long, start, way) in [(0, ONE / 4 * 3, 400, -400, 1600), (ONE / 8 * 3, ONE, 600, -900, 1896)] {
            // the key spline of both
            let eased = bezier([400, 0, 600, 1000], (i64::from((now - from).max(0)) * i64::from(ONE) / i64::from(to - from)).min(i64::from(ONE)) as i32);
            let run = (i64::from(w) * i64::from(long) / 1000) as i32;
            let x = bar[0] * 16 + (i64::from(w) * i64::from(start) / 1000 + ((i64::from(w) * way / 1000 * i64::from(eased)) >> 16)) as i32;
            let y = (bar[1] + bar[3]) * 8;
            if eased > 0 && eased < ONE {
                line16(self.t, (x + h / 2, y), (x + (run - h / 2).max(h / 2), y), h, color, self.smooth);
            }
        }
        self.t.set_clip(old);
    }

    /// The arc of a busy `ProgressRing`: in 2 seconds it goes round two and a half times, while it grows to half a turn and
    /// then shrinks from behind (`ProgressRing/AnimatedVisuals/ProgressRingIndeterminate.cpp`).
    fn busy_ring(&mut self, r: Rect, clock: u32) {
        let Mark { x, y, side } = Mark::new(r, i32::MAX);
        let (width, radius) = ((side * 3 / 32).max(self.scale.px16(1)), side * 14 / 32);
        let color = if self.disabled() { over(self.c.base & 0xFF_FFFF, self.c.accent_disabled) } else { self.theme.marks.fill[0] & 0xFF_FFFF };
        let now = i32::from(turn(clock, 2000).wrapping_add(motion::BUSY_RING.0));
        let behind = (now - ONE / 2).max(0);
        let from = now * 5 / 2 + behind + motion::BUSY_RING.1;
        sweep16(self.t, (x, y), radius, width, from as u16, now.min(ONE / 2) - behind, color, self.smooth);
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

    /// A chevron `side` wide pointing right, or down when `down`, or on its way from one to the other.
    fn chevron(&mut self, r: Rect, side: i32, down: i32, color: Rgb) {
        self.chevron_at(self.mark(r, side), down, color);
    }

    fn chevron_at(&mut self, b: Mark, down: i32, color: Rgb) {
        match down {
            ..=0 => self.polyline(b, &[(30, 10), (70, 50), (30, 90)], 17, color),
            ONE.. => self.polyline(b, &[(10, 30), (50, 70), (90, 30)], 17, color),
            _ => {
                let at = |(x, y): (i32, i32)| {
                    let (x, y) = quarter_turn((b.side * x / 100, b.side * y / 100), down);
                    (b.x + x, b.y + y)
                };
                let points = [(-20, -40), (20, 0), (-20, 40)].map(at);
                let width = self.px(17);
                for pair in points.windows(2) {
                    line16(self.t, pair[0], pair[1], width, color, self.smooth);
                }
            }
        }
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
    /// shorter while pressed. `grown` is how much of its height there is, and `there` how much of its colour.
    fn pill(&mut self, r: Rect, shrinks: bool, grown: i32, there: i32) {
        let (h, y) = (part_of(self.pill_height(r, shrinks), grown), (r[1] + r[3]) * 8);
        self.capsule16([r[0] * 16, y - h / 2, (r[0] + self.px(m::PILL.0)).min(r[2]) * 16, y + h / 2], share_of(self.mark_accent(), there));
    }

    /// In sixteenths.
    fn pill_height(&self, r: Rect, shrinks: bool) -> i32 {
        // a taller row has a longer mark: what is over 40
        let more = ((r[3] - r[1]) * 16 - self.scale.px16(40 - 2 * m::ROW_MARGIN + m::PILL.1)).max(0);
        self.fade.measure(|s| {
            let long = if shrinks && s.has(State::PUSHED) && !s.has(State::DISABLED) { m::PILL_PUSHED } else { m::PILL.1 };
            fit(r[3] - r[1], self.scale.px16(long) + more) * 16
        })
    }

    /// The same under a segment, at the bottom of `r`: it comes from a dot to its width.
    fn pill_below(&mut self, r: Rect, there: i32) {
        let (w, thick) = (fit(r[2] - r[0], self.scale.px16(m::PILL.1)) * 16, self.px(m::PILL.0));
        let w = between(w / 4, w, there);
        let x = (r[0] + r[2]) * 8;
        self.capsule16([x - w / 2, (r[3] - thick).max(r[1]) * 16, x + w / 2, r[3] * 16], share_of(self.mark_accent(), there));
    }

    /// The mark of the chosen item of a side bar, a rail or a navigation bar. Between two items of the first two `r` covers
    /// both, and so does the mark: it is as far from each end as in an item alone.
    fn mark_of(&mut self, r: Rect, whose: Whose) {
        let size = match whose {
            Whose::Navigation if self.has(State::FOCUSED) && !self.disabled() => return, // as below
            Whose::Navigation => return self.pill_below(self.row(r), ONE),
            Whose::Rail => Size::RailItem,
            _ => Size::SideItem,
        };
        let high = (r[3] - r[1]).min(self.px(self.theme.size(size)));
        if self.has(State::FOCUSED) && !self.disabled() && r[3] - r[1] <= high {
            // it is under the focus rectangle of the item, which paints it
            return;
        }
        let item = self.row([r[0], r[1], r[2], r[1] + high]);
        let h = self.pill_height(item, false);
        let top = (item[1] + item[3]) * 8 - h / 2;
        let more = (r[3] - self.px(m::ROW_MARGIN) - item[3]).max(0) * 16;
        self.capsule16([r[0] * 16, top, (r[0] + self.px(m::PILL.0)).min(r[2]) * 16, top + h + more], self.mark_accent());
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
        // that of a side bar is a part of its own, but for what is under the focus rectangle
        if corner == Corner::SideItem && selected && self.has(State::FOCUSED) && !self.disabled() {
            self.pill(r, false, ONE, ONE);
        } else if corner == Corner::MenuItem && selected {
            self.pill(r, true, ONE, ONE);
        } else if corner == Corner::Row {
            let there = self.fade.of(State::SELECTED);
            if there > 0 {
                // it comes from its middle, and goes as it is
                self.pill(r, true, if selected { self.fade.shape(State::SELECTED) } else { ONE }, there);
            }
        }
        self.ring(r, radius);
    }

    fn elevated(&mut self, r: Rect, corner: Corner, (blur, dy, alpha): m::Shadow, face: Rgb, line: Argb) {
        let radius = self.corner(corner).min((r[3] - r[1]) / 2).min((r[2] - r[0]) / 2);
        if self.shadows {
            let (blur, dy) = (self.px(blur), self.px(dy));
            soft_shadow(self.t, r, radius, blur, dy, alpha[usize::from(self.theme.dark)]);
        }
        // what is below shows through it where the tree knows it: over the window
        if !self.t.glass(r, radius, self.smooth) {
            self.fill(r, radius, solid(face));
        }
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
                self.upright(b, &[(26, 25), (34, 9), (50, 4), (66, 9), (74, 25), (66, 41), (50, 52), (50, 68)], 17, ink);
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
        let live = |s: State| if [State::PUSHED, State::HOT, State::NEAR].into_iter().any(|bit| s.has(bit)) { ONE } else { 0 };
        let color = if self.disabled() { self.c.strong_disabled } else { self.c.strong };
        match part {
            // the bar at rest is only the thin thumb
            ScrollPart::Track => {
                self.fill(r, i32::MAX, share_of(self.theme.flyout(), self.fade.number(live)));
            }
            ScrollPart::Thumb => {
                let (thin, wide) = m::SCROLL_THUMB;
                let (across, end) = (if vertical { r[2] - r[0] } else { r[3] - r[1] }, self.px(3));
                let share = self.fade.measure(live);
                // open in the middle, and closed against the edge of the view, 2 from it
                let open = fit(across, self.scale.px16(wide));
                let shut = self.px(thin);
                let (from, size) = (between((across - self.px(2) - shut).max(0) * 16, mid(0, across, open) * 16, share), between(shut * 16, open * 16, share));
                let to = (from + size).min(across * 16);
                let thumb = if vertical {
                    let end = end.min((r[3] - r[1] - 1) / 2);
                    [r[0] * 16 + from, (r[1] + end) * 16, r[0] * 16 + to, (r[3] - end) * 16]
                } else {
                    let end = end.min((r[2] - r[0] - 1) / 2);
                    [(r[0] + end) * 16, r[1] * 16 + from, (r[2] - end) * 16, r[1] * 16 + to]
                };
                self.capsule16(thumb, color);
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

    /// A card told by its colour, a step from the window to the ink, and without a line. Ours: the system has none.
    fn filled_card(&mut self, r: Rect) {
        let (window, ink, radius) = (self.role(ColorRole::Window) & 0xFF_FFFF, self.role(ColorRole::Text) & 0xFF_FFFF, self.page_radius());
        let steps = if self.theme.dark() { [36, 46, 28, 20] } else { [18, 26, 34, 10] };
        let face = self.pick(steps.map(|share| mix(window, ink, share) | 0xFF00_0000));
        self.fill(r, radius, face);
        self.halo(r, radius);
    }

    /// The same for what is not pointed at.
    fn panel(&mut self, r: Rect) {
        self.settle(self.state.only(State::DISABLED));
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
        if self.tool_part(r, common) {
            return Drawn::Done;
        }
        match common {
            Common::Button(ButtonKind::Text) => {
                let radius = self.corner(Corner::Button);
                self.subtle(r, radius);
                self.halo(r, radius);
            }
            Common::Button(kind) => {
                let radius = self.corner(Corner::Button);
                if kind == ButtonKind::Elevated && !self.disabled() && !self.has(State::PUSHED) && !accent {
                    // the face lets through what is under it: the shadow is only its foot
                    let foot = self.line(1);
                    self.within([r[0], r[3] - radius.min(r[3] - r[1]), r[2], r[3] + foot], |p| p.fill([r[0], r[1] + foot, r[2], r[3] + foot], radius, at(0, 36)));
                    self.fill(r, radius, solid(self.theme.color(ColorRole::View)));
                }
                match kind {
                    ButtonKind::Tonal if !accent => self.tonal(r, radius),
                    ButtonKind::Outlined if !accent => self.outlined(r, radius),
                    _ => self.button(r, radius, accent),
                }
            }
            Common::IconButton(kind) => self.icon_button(r, kind, accent),
            Common::Fab => self.button(r, self.corner(Corner::Fab), true),
            // one that is on is soft, as in every theme (docs/looks.md)
            Common::Chip => self.button(r, self.corner(Corner::Chip), false),
            Common::NavButton => self.icon_button(r, IconButtonKind::Standard, false),
            // these stand on whatever is behind them, with nothing of their own
            Common::ToolGroup | Common::ToolBar | Common::CommandBar | Common::CaptionGroup | Common::SegmentTrack | Common::Breadcrumb => {}
            Common::Switch { position } => self.switch(r, position),
            Common::SliderTrack { value } => self.slider_track(r, value),
            Common::SliderThumb => self.slider_thumb(r),
            Common::Progress { value } => self.progress(r, value),
            Common::ProgressBusy { clock } => self.busy(r, clock),
            Common::ProgressRing { value } => self.ring_progress(r, 0, i32::from(value.min(1000)) * 256 / 1000),
            Common::ProgressRingBusy { clock } => self.busy_ring(r, clock),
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
                let there = [State::SELECTED, State::CHECKED].into_iter().filter(|s| self.has(*s)).map(|s| self.fade.of(s)).max();
                if let Some(there) = there.filter(|there| *there > 0) {
                    self.pill_below(r, there);
                }
                self.halo(r, self.corner(Corner::Segment));
            }
            Common::Badge => self.fill(r, i32::MAX, self.mark_accent()),
            Common::Card(CardKind::Outlined) => self.card(r),
            Common::Card(CardKind::Filled) => self.filled_card(r),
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
                if !self.has(State::SELECTED) {
                    self.subtle(r, radius);
                } else if self.has(State::FOCUSED) && !self.disabled() {
                    // under the focus rectangle; without it, it is a part of its own
                    self.pill_below(r, ONE);
                }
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
            // `NavigationViewDefaultPaneBackground`, of one over the window [NavigationView]
            Common::SideBar if self.t.glass(r, 0, self.smooth) => {}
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
                let corners = if self.fade.of(State::OPEN) > 0 { Corners::top(radius) } else { Corners::all(radius) };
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
                self.chevron(r, 10, self.fade.of(State::OPEN), color);
            }
            Common::CalendarDay => self.day(r),
            Common::TaskPaneHeader => {
                let radius = self.corner(Corner::Row);
                // an open section stays open: it is not a look
                self.settle(self.state.without(State::OPEN));
                self.subtle(r, radius);
                self.ring(r, radius);
            }
            // the text alone tells the state
            Common::BreadcrumbSegment => self.ring(r, self.corner(Corner::Field)),
            Common::Mark(Whose::RibbonTab) => self.capsule16(r.map(|v| v * 16), self.mark_accent()),
            Common::Mark(whose @ (Whose::Side | Whose::Rail | Whose::Navigation)) => self.mark_of(r, whose),
            _ => return Drawn::NotDrawn,
        }
        Drawn::Done
    }
}

/// Paints a part in a state, or on its way to it.
pub(crate) fn draw(theme: &WinUi, t: &mut dyn Target, part: Part, r: Rect, fade: &Fade, colors: &[ColorRef]) -> Drawn {
    if is_empty(r) {
        return Drawn::Done;
    }
    let state = settled(part, fade.state());
    let mut pen = Pen {
        theme,
        part,
        c: &theme.res,
        scale: theme.tuning().scale,
        smooth: if theme.effect(Effect::Smooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth },
        shadows: theme.effect(Effect::Shadow) != 0,
        t,
        state,
        fade: fade.to(state),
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
            let mut b = pen.mark(r, 12);
            b.y += pen.px(motion::bob(pen.fade.shape(State::PUSHED)));
            pen.chevron_at(b, ONE, color);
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
            pen.settle(state.when(state.has(State::SELECTED) || state.has(State::OPEN), State::HOT));
            pen.item(r, Corner::MenuItem, state.has(State::CHECKED));
        }
        Part::MenuPopup => pen.elevated(r, Corner::Menu, m::MENU_SHADOW, pen.color(4), c.flyout_stroke),
        Part::MenuSeparator => pen.hairline(r, c.divider),
        Part::MenuCheck => {
            let (b, ink) = (pen.mark(r, 12), pen.text_of(part));
            pen.upright(b, &[(8, 51), (36, 79), (92, 21)], 18, ink);
        }
        Part::MenuArrow => {
            let ink = pen.text_of(part);
            pen.chevron(r, 10, 0, ink);
        }
        Part::Common(common) => return pen.common(r, common),
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::{vec, vec::Vec};
    use uui_render_soft::Pixels;
    use uui_scene::{Mirror, Offset, upright};

    const W: i32 = 60;

    fn paint(f: impl FnOnce(&mut dyn Target)) -> Vec<u32> {
        let mut data = vec![0xFF_FFFF; (W * 30) as usize];
        f(&mut Pixels::new(&mut data, W, 30));
        data
    }

    /// In a mirrored window a veil has the same opacity, on fills and on rows of coverage, and what is upright in it is only moved.
    #[test]
    fn a_veil_in_a_mirrored_window_keeps_its_opacity() {
        let place = [5, 3, 31, 27];
        let shapes = |t: &mut dyn Target| {
            fill_round(t, [6, 4, 30, 14], Corners { tl: 5, tr: 0, br: 2, bl: 4 }, Brush::Solid(0xFF), Smoothing::Smooth);
            stroke_round(t, [6, 15, 30, 26], Corners::left(5), 2, 0xAA_0000, Smoothing::Smooth);
        };
        let veiled = |t: &mut dyn Target, up: bool| {
            let t = &mut Veil { t, alpha: 90 };
            if up { upright(t, place, shapes) } else { shapes(t) }
        };
        let plain = paint(|t| veiled(t, false));
        let turned: Vec<u32> = plain.chunks(W as usize).flat_map(|r| r.iter().rev().copied()).collect();
        assert_eq!(paint(|t| veiled(&mut Mirror { target: t, sum: W }, false)), turned);
        let moved = paint(|t| veiled(&mut Offset { target: t, x: place[0] + place[2] - W, y: 0 }, false));
        assert_eq!(paint(|t| veiled(&mut Mirror { target: t, sum: W }, true)), moved);
        assert_ne!(turned, moved);
    }
}
