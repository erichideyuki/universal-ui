// SPDX-License-Identifier: MPL-2.0 AND Apache-2.0
//
// The waves of the progress indicators, the times of the busy ring and those of the loading indicator are ported from androidx/androidx
// (commit 3dba9d2e, compose/material3: internal/LinearWavyProgressModifiers.kt, internal/CircularWavyProgressModifiers.kt, WavyProgressIndicator.kt, ProgressIndicator.kt
// and LoadingIndicator.kt), written again in whole numbers. The licence is in ../ORIGEM.md.
// Copyright 2022-2026 The Android Open Source Project.

//! What the update of Material of 2025 (Expressive) brought and takes more than a token: progress in waves, the loading indicator, the segments of a
//! connected button group, and the corners that answer to a press. The page of Material has it all as the present Material (read on 2026-12-26); of these,
//! only the waves are a choice, and a flat indicator is the default.

use uui_scene::shape::{Corners, disc16, intersect, is_empty, line16, polygon16, ring16, sweep16, towards, SIDES, mix};
use uui_theme::{Animation, RowForm, Rgb, ButtonForm, ButtonKind, ButtonSize, Change, Joint, Common, Move, Moving, ONE, Part, Place, Rect, State, Target, busy_lines, turn};

use crate::Material;
use crate::common::{button_look, chosen, levels, readable, there};
use crate::ripple::Layer;
use crate::tokens::{ButtonSet, DENSE, Is, Is::*, JoinSet, T};

mod morphs;
use morphs::Morph;

/// The sizes of a progress indicator that goes in waves.
pub(crate) fn wavy(t: T) -> Option<Is> {
    match t {
        T::UProgress => Some(As(T::WaveHeight)),
        T::UProgressRing => Some(Pick(T::RingWaveSize, T::RingSize)),
        _ => None,
    }
}

/// The done part is a wave between these two values, in thousandths.
pub(crate) const WAVES: (u16, u16) = (100, 950);

/// How long each shape of the loading indicator lasts, and a turn of all of it, in milliseconds.
const MORPH: u32 = 650;
const TURN: u32 = 4666;
/// The spring from one shape to the next.
const CHANGE: Move = Move::spring(600, 200);
/// `md.sys.motion.easing.standard` and `emphasized.accelerate`: a wave that rises, and one that lies down.
const RISE: Move = Move::bezier(500, [200, 0, 0, 1000]);
const LIE_DOWN: Move = Move::bezier(500, [300, 0, 800, 150]);

/// A point or a direction, in sixteenths of a pixel.
type Point = (i32, i32);

/// The arc of the busy ring: where it starts, clockwise from the top, and its length, in 1/65536 of a turn. It goes around in 6 seconds: three turns,
/// and a quarter more in 300 ms every 1500, while the arc grows from 10 to 87 % and goes back.
fn busy_arc(clock: u32) -> (u16, i32) {
    let now = clock % 6000;
    let quarters = now / 1500 * (ONE as u32 / 4) + (now % 1500).min(300) * (ONE as u32 / 4) / 300;
    let from = u32::from(turn(now, 2000)) + quarters + ONE as u32 / 4;
    let grown = if now < 3000 { Move::linear(3000).at(now) } else { ONE - Move::bezier(3000, [200, 0, 0, 1000]).at(now - 3000) };
    (from as u16, ONE / 10 + (i64::from(grown) * 77 / 100) as i32)
}

/// The outline of a line of some thickness with round ends, along points that are asked with their direction.
fn ribbon(t: &mut dyn Target, steps: i32, width: i32, ends: [bool; 2], m: &Material, color: T, at: impl Fn(i32) -> (Point, Point)) {
    // the sine and the cosine of the points of a round end, every 22.5 degrees, in 1/256
    const ROUND: [(i32, i32); 7] = [(98, 237), (181, 181), (237, 98), (256, 0), (237, -98), (181, -181), (98, -237)];
    let mut points = [(0, 0); SIDES];
    let mut n = 0;
    let mut add = |p: Point| {
        points[n] = p;
        n += 1;
    };
    // the half of the thickness across the direction, and along it
    let half = |(x, y): Point| {
        let length = ((i64::from(x) * i64::from(x) + i64::from(y) * i64::from(y)) as u64).isqrt().max(1) as i64;
        let part = |v: i32| (i64::from(v) * i64::from(width) * 128 / length) as i32;
        ((part(-y), part(x)), (part(x), part(y)))
    };
    // in 1/256 of a sixteenth, rounded once
    let sum = |p: Point, d: Point| (p.0 + ((d.0 + 128) >> 8), p.1 + ((d.1 + 128) >> 8));
    let end = |add: &mut dyn FnMut(Point), i: i32, way: i32| {
        let (p, d) = at(i);
        let (across, along) = half(d);
        for (sin, cos) in ROUND {
            let v = |c: i32, a: i32| (((i64::from(c) * i64::from(cos) + i64::from(a) * i64::from(sin)) * i64::from(way)) >> 8) as i32;
            add(sum(p, (v(across.0, along.0), v(across.1, along.1))));
        }
    };
    for i in 0..=steps {
        let (p, d) = at(i);
        add(sum(p, half(d).0));
    }
    if ends[1] {
        end(&mut add, steps, 1);
    }
    for i in (0..=steps).rev() {
        let (p, d) = at(i);
        let (x, y) = half(d).0;
        add(sum(p, (-x, -y)));
    }
    if ends[0] {
        end(&mut add, 0, -1);
    }
    polygon16(t, &points[..n], m.rgb(color), m.smoothing());
}

/// Most steps along a line, so that its outline is one polygon.
const STEPS: i32 = (SIDES as i32 - 16) / 2;

/// A wave: how far it goes to each side, how long each is, and where it starts.
#[derive(Clone, Copy)]
struct Wave {
    swing: i32,
    length: i32,
    phase: u16,
}

impl Material {
    /// Draws these parts; false when it is another one.
    pub(crate) fn express(&self, t: &mut dyn Target, part: Common, r: Rect) -> bool {
        match part {
            Common::Progress { .. } | Common::ProgressWave { .. } | Common::ProgressBusy { .. } | Common::ProgressRing { .. } | Common::ProgressRingWave { .. } | Common::ProgressRingBusy { .. }
                if !self.waves =>
            {
                return false;
            }
            Common::Progress { value } => self.wave_bar(t, r, value, 0, 0),
            Common::ProgressWave { value, swing, clock } => self.wave_bar(t, r, value, swing, clock),
            Common::ProgressBusy { clock } => self.wave_busy(t, r, clock),
            Common::ProgressRing { value } => self.wave_ring(t, r, value, 0, 0),
            Common::ProgressRingWave { value, swing, clock } => self.wave_ring(t, r, value, swing, clock),
            Common::ProgressRingBusy { clock } => {
                let (from, sweep) = busy_arc(clock);
                self.wavy_ring(t, r, from, sweep, 1000, clock);
            }
            Common::LoadingBusy { contained, clock } => {
                let (i, now) = (clock / MORPH, clock % MORPH);
                let share = CHANGE.at(now);
                // a quarter of a turn with each shape, over a slow turn of all
                let angle = (i & 3) as i32 * (ONE / 4) + ONE / 4 + share / 4 + i32::from(turn(clock, TURN));
                self.loading(t, r, contained, (morphs::BUSY[i as usize % morphs::BUSY.len()], morphs::BUSY_FIT), share, angle as u16);
            }
            Common::Loading { contained, value } => {
                let share = i32::from(value.min(1000)) * ONE / 1000;
                self.loading(t, r, contained, (morphs::KNOWN, morphs::KNOWN_FIT), share, (-share / 2) as u16);
            }
            _ => return false,
        }
        true
    }

    /// Items that change their shape.
    pub(crate) fn item_shape(&self, c: Change) -> Option<Move> {
        debug_assert!(c.animation == Animation::Shape);
        let Part::Common(part) = c.part else { return None };
        match (part, c.state) {
            (Common::Segment(_) | Common::ListRow | Common::FormedRow(_), State::PUSHED | State::SELECTED | State::CHECKED) => Some(self.fast_spatial()),
            (Common::ListRow | Common::FormedRow(_), State::HOT) => Some(self.fast_spatial()),
            _ => None,
        }
    }

    /// The wave of a progress indicator comes and goes.
    pub(crate) fn wave_move(on: bool) -> Move {
        if on { RISE } else { LIE_DOWN }
    }

    /// The token of what is pressed, or the other one.
    pub(crate) fn pressed_or(&self, s: State, pressed: T, other: T) -> T {
        if s.has(State::PUSHED) && !s.has(State::DISABLED) { pressed } else { other }
    }

    /// The corner of a row of a list.
    pub(crate) fn row_shape(&self, s: State) -> T {
        if s.has(State::DISABLED) && !chosen(s) {
            T::RowRestShape
        } else if s.has(State::PUSHED) || s.has(State::FOCUSED) || chosen(s) {
            T::RowOnShape
        } else if s.has(State::HOT) {
            T::RowHotShape
        } else {
            T::RowRestShape
        }
    }

    /// What a disabled row has behind its text, over the surface, and the text on it.
    pub(crate) fn row_off(&self, on: bool) -> (Rgb, Rgb) {
        let ink = self.rgb(T::SysOnSurface);
        let under = if on { mix(self.rgb(T::SysSurface), ink, self.alpha(T::RowOff)) } else { self.rgb(T::SysSurface) };
        let under = mix(under, ink, self.alpha(T::RowOffLayer));
        (under, mix(under, ink, self.alpha(T::Disabled)))
    }

    /// A row of a list: the corners of its state and, at the ends, those of the list.
    pub(crate) fn row_of(&self, t: &mut dyn Target, r: Rect, form: RowForm, m: &Moving<'_>) {
        let own = self.radius(r, m, |s| self.row_shape(s));
        let end = own.max(self.px(T::RowsShape)).min((r[2] - r[0]).min(r[3] - r[1]) / 2);
        let top = if matches!(form.place, Place::First | Place::Only) { end } else { own };
        let foot = if form.place.is_last() { end } else { own };
        let shape = Corners { tl: top, tr: top, bl: foot, br: foot };
        self.row_in(t, r, shape, form.segmented.then_some(T::RowSegment), m);
    }

    /// A row in a shape, with what is behind it at rest.
    pub(crate) fn row_in(&self, t: &mut dyn Target, r: Rect, shape: Corners, rest: Option<T>, m: &Moving<'_>) {
        let s = m.state();
        if s.has(State::DISABLED) {
            if let Some(face) = rest {
                self.fill(t, r, shape, self.rgb(face));
            }
            if chosen(s) {
                self.veil(t, r, shape, T::RowOff);
            }
            self.veil(t, r, shape, T::RowOffLayer);
        } else {
            let face = self.cover(&m.fade, |s| if chosen(s) { Some(T::RowOnFace) } else { rest });
            self.layer(t, Layer { r, shape, face, ink: self.rgb(T::RowLayer), sees: Layer::ALL }, m);
        }
        self.focus(t, r, shape, m, true);
    }

    // ----- progress -----

    /// A line between the middles of its two round ends, straight or in a wave. It goes in pieces cut between two pixels, each one polygon.
    #[allow(clippy::too_many_arguments)]
    fn wave_line(&self, t: &mut dyn Target, r: Rect, y: i32, (a, b): (i32, i32), width: i32, wave: Wave, color: T) {
        if wave.swing <= 0 || b <= a {
            return line16(t, (a, y), (b.max(a), y), width, self.rgb(color), self.smoothing());
        }
        // sixteen lines a wave: at most 1/10 of a pixel from it
        let step = (wave.length / 16).max(1);
        let beyond = width + 2 * step;
        let piece = ((STEPS - 2) * step - 2 * beyond).max(16) & !15;
        let old = t.clip();
        let mut from = a - width;
        while from < b + width {
            let (x0, to) = (from >> 4, (from >> 4) * 16 + piece);
            let clip = intersect(old, [if from == a - width { r[0] } else { x0 }, r[1], if to >= b + width { r[2] } else { to >> 4 }, r[3]]);
            if clip[0] < clip[2] && clip[1] < clip[3] {
                t.set_clip(clip);
                let (p, q) = (a.max(x0 * 16 - beyond), b.min(to + beyond));
                let steps = ((q - p) / step + 1).clamp(1, STEPS - 1);
                ribbon(t, steps, width, [p == a, q == b], self, color, |i| {
                    let x = p + ((i64::from(q - p) * i64::from(i)) / i64::from(steps)) as i32;
                    let turned = ((x - r[0] * 16).rem_euclid(wave.length) * ONE / wave.length) as u16;
                    let (sin, cos) = towards(turned.wrapping_add(wave.phase), wave.swing * 16);
                    // the slope is 2 pi times the swing over the length
                    ((x, y + ((sin + 8) >> 4)), (wave.length * 16, -((cos * 402) >> 6)))
                });
                t.set_clip(old);
            }
            from = to;
        }
    }

    /// The thickness of the bar, and how far a whole wave goes in the room above and below it.
    fn bar_of(&self, r: Rect) -> (i32, i32) {
        let room = (r[3] - r[1]) * 16;
        let width = self.px16(T::ProgressThick).min(room).max(16);
        (width, self.px16(T::WaveSwing).min((room - width) / 2))
    }

    fn wave_bar(&self, t: &mut dyn Target, r: Rect, value: u16, swing: u16, clock: u32) {
        let ((width, most), y) = (self.bar_of(r), Material::middle(r).1);
        let (left, right, cap) = (r[0] * 16, r[2] * 16, width / 2);
        let done = ((i64::from(right - left) * i64::from(value.min(1000)) + 500) / 1000) as i32;
        let (first, last) = (left + cap, (right - cap).max(left + cap));
        let head = (left + done).clamp(first, last);
        // the gap opens as the line comes into the bar
        let gap = if done >= cap { (done - cap).min(self.px16(T::ProgressGap)) + width } else { 0 };
        if head + gap <= last {
            line16(t, (head + gap, y), (last, y), width, self.rgb(T::ProgressRest), self.smoothing());
        }
        if value > 0 {
            let wave = Wave { swing: most * i32::from(swing.min(1000)) / 1000, length: self.px16(T::WaveLength).max(32), phase: turn(clock, 1000) };
            self.wave_line(t, r, y, (first, head), width, wave, T::ProgressDone);
        }
        // the dot of the end goes away as the line comes
        let size = self.px16(T::ProgressStopSize).min(width);
        let (space, dot) = (if size < width { width / 4 } else { 0 }, size.min(right - head - cap));
        if value < 1000 && dot > 0 {
            disc16(t, right - space - dot / 2, y, dot / 2, self.rgb(T::ProgressStop), self.smoothing());
        }
    }

    fn wave_busy(&self, t: &mut dyn Target, r: Rect, clock: u32) {
        let ((width, swing), y) = (self.bar_of(r), Material::middle(r).1);
        let (start, whole, gap) = (r[0] * 16, (r[2] - r[0]) * 16, self.px16(T::ProgressGap));
        let wave = Wave { swing, length: self.px16(T::BusyWaveLength).max(32), phase: turn(clock, 1000) };
        self.busy_pieces(clock, whole, gap, &mut |a, b, done| {
            // the round ends are inside of the piece
            let w = width.min(b - a);
            let (from, to) = (start + a + w / 2, start + b - w / 2);
            if done {
                // a short line has not the room for a wave
                self.wave_line(t, r, y, (from, to), w, Wave { swing: swing * w / width, ..wave }, T::ProgressDone);
            } else {
                line16(t, (from, y), (to, y), w, self.rgb(T::ProgressRest), self.smoothing());
            }
        });
    }

    /// The pieces of a busy bar, from the right: the two lines that run along it, and the bar in what they leave.
    pub(crate) fn busy_pieces(&self, clock: u32, whole: i32, gap: i32, piece: &mut dyn FnMut(i32, i32, bool)) {
        let place = |share: i32| ((i64::from(whole) * i64::from(share)) >> 16) as i32;
        // the gap opens and closes with the first hundredth at each end of the bar
        let space = |v: i32| gap * v.clamp(0, whole / 100 + 1) / (whole / 100 + 1);
        let mut some = |a: i32, b: i32, done| {
            if b > a {
                piece(a, b, done);
            }
        };
        let mut end = whole;
        for (tail, head) in busy_lines(clock).map(|(a, b)| (place(a), place(b))) {
            some(head + space(head), end, false);
            some(tail, head, true);
            end = tail - space(whole - tail);
        }
        some(0, end, false);
    }

    pub(crate) fn wave_ring(&self, t: &mut dyn Target, r: Rect, value: u16, swing: u16, clock: u32) {
        self.wavy_ring(t, r, 0, i32::from(value.min(1000)) * ONE / 1000, swing, clock);
    }

    /// An arc of a ring in waves, and the rest of the ring, which is round. The waves touch the ring from inside.
    #[allow(clippy::too_many_arguments)]
    fn wavy_ring(&self, t: &mut dyn Target, r: Rect, from: u16, sweep: i32, swing: u16, clock: u32) {
        let (centre, radius, width) = self.ring_of(r);
        // the token is in thousandths, because Material gives it a decimal
        let most = (i64::from(self.number(T::RingWaveSwing)) * i64::from(self.tune.scale.px16(1)) / 1000) as i32;
        let swing = (most.min(radius / 4) * i32::from(swing.min(1000)) / 1000).max(0);
        // a value gets to its end before the wave has lain down: that ring is a wave all around
        if sweep <= 0 || sweep >= ONE && swing == 0 {
            return ring16(t, centre.0, centre.1, radius, width, self.rgb(if sweep <= 0 { T::ProgressRest } else { T::ProgressDone }), self.smoothing());
        }
        // a length along the ring in 1/65536 of a turn, and back: a turn is 2 pi r
        let share = |v: i32| (i64::from(v) * 10430 / i64::from(radius.max(1))) as i32;
        let long = (i64::from(sweep) * i64::from(radius) / 10430) as i32;
        let gap = share(2 * long.min(width / 2) + long.min(self.px16(T::RingGap)));
        if sweep + 2 * gap < ONE {
            self.arc(t, centre, (radius, width), ((i32::from(from) + sweep + gap) as u16, ONE - sweep - 2 * gap), 0, 0, T::ProgressRest);
        }
        // two round ends that meet would leave a hole
        let sweep = if swing > 0 && sweep < ONE { sweep.min(ONE - share(width)) } else { sweep };
        self.arc(t, centre, (radius, width), (from, sweep), swing, clock, T::ProgressDone);
    }

    /// An arc with round ends, or a whole ring, in waves or not. As one polygon it costs a small part of [`uui_scene::shape::sweep16`].
    #[allow(clippy::too_many_arguments)]
    fn arc(&self, t: &mut dyn Target, centre: Point, (radius, width): (i32, i32), (from, sweep): (u16, i32), swing: i32, clock: u32, color: T) {
        // ends that meet are one line, and in one polygon they would leave a hole
        if swing <= 0 && i64::from(ONE - sweep) * i64::from(radius) < i64::from(width) * 10430 {
            return sweep16(t, centre, radius, width, from, sweep, self.rgb(color), self.smoothing());
        }
        // whole waves around the ring, at least 5; in a large ring they are longer, to stay in one polygon
        let length = i64::from(self.px16(T::RingWaveLength).max(1));
        let waves = (((i64::from(radius) * 6434 / 1024 + length / 2) / length) as i32).clamp(5, STEPS / 6);
        let each = (STEPS / waves).min(12);
        let steps = if swing > 0 { waves * each } else { STEPS - 1 };
        let phase = turn(clock, 1000);
        // a whole ring is two halves, each over the ends of the other: one polygon would have a hole in it
        let (pieces, sweep) = if sweep >= ONE { (2, ONE / 2) } else { (1, sweep) };
        let steps = (((i64::from(sweep) * i64::from(steps)) >> 16) as i32 + 1).min(STEPS - 1);
        for piece in 0..pieces {
            ribbon(t, steps, width, [true; 2], self, color, |i| {
                let along = piece * sweep + ((i64::from(sweep) * i64::from(i)) / i64::from(steps)) as i32;
                let (sin, cos) = towards(((along * waves) as u16).wrapping_add(phase), swing * 16);
                // minus the cosine, from the top: out at the start of a wave
                let far = radius - swing + ((-cos + 8) >> 4);
                let angle = from.wrapping_add(along as u16);
                let (p, (x, y)) = (towards(angle, far), towards(angle, 256));
                // the direction is that of the circle, with the slope of the wave
                let out = -((sin * waves) >> 4);
                ((centre.0 + p.0, centre.1 + p.1), ((-y * far + x * out) >> 4, (x * far + y * out) >> 4))
            });
        }
    }

    // ----- the loading indicator -----

    /// A shape on its way to another, turned, on a container or not.
    fn loading(&self, t: &mut dyn Target, r: Rect, contained: bool, (morph, fit): (&Morph, i32), share: i32, angle: u16) {
        let side = (r[2] - r[0]).min(r[3] - r[1]);
        if contained {
            self.fill(t, r, Corners::all(self.px(T::LoadingShape)), self.rgb(T::LoadingFace));
        }
        // the published ratio of the shape and its container stays at every size
        let size = i64::from(side) * 16 * i64::from(self.number(T::LoadingSize)) * i64::from(fit) / (1000 * i64::from(self.number(T::LoadingBox).max(1)));
        let (sin, cos) = towards(angle, (size * 16) as i32);
        let (sin, cos, (x, y)) = (i64::from(sin), -i64::from(cos), Material::middle(r));
        let mut points = [(0, 0); SIDES];
        for (to, p) in points.iter_mut().zip(morph) {
            let [ax, ay, bx, by] = p.map(i64::from);
            // the spring goes past the end, and so does the shape
            let way = |a: i64, b: i64| a * 16 + (((b - a) * i64::from(share)) >> 12);
            let (px, py) = (way(ax, bx), way(ay, by));
            // the shapes are in 1/16384 of their side, and here everything is 16 times larger, twice
            let whole = |v: i64| ((v + (1 << 21)) >> 22) as i32;
            *to = (x + whole(px * cos - py * sin), y + whole(px * sin + py * cos));
        }
        let ink = if contained { T::LoadingOnInk } else { T::LoadingInk };
        polygon16(t, &points[..morph.len().min(SIDES)], self.rgb(ink), self.smoothing());
    }

    // ----- shapes that answer -----

    /// The size of the button in use, when none is given.
    pub(crate) fn size_of(&self, size: Option<ButtonSize>) -> ButtonSize {
        size.unwrap_or(if self.number(T::Density) >= DENSE { ButtonSize::XSmall } else { ButtonSize::Small })
    }

    /// One of the buttons that touch: round outside, or square, and with a corner of its own on the side of the others.
    pub(crate) fn joined(&self, t: &mut dyn Target, (kind, form): (ButtonKind, ButtonForm), (place, joint): (Place, Joint), r: Rect, m: &Moving<'_>) {
        let set = JoinSet::of(self.size_of(form.size));
        let off = m.state().has(State::DISABLED);
        let (before, after) = (!matches!(place, Place::Only | Place::First), !place.is_last());
        // the segments of a group come one after the other, and the space is inside them
        let gap = if joint == Joint::Group { self.px(T::GroupSpace) } else { 0 };
        let r = [r[0] + if before { gap / 2 } else { 0 }, r[1], r[2] - if after { gap - gap / 2 } else { 0 }, r[3]];
        let most = (r[3] - r[1]).min(r[2] - r[0]) / 2;
        let inner = self.radius(r, m, |s| match joint {
            _ if s.has(State::DISABLED) => if joint == Joint::Group { set.group[0] } else { set.split[0] },
            Joint::Group if s.has(State::PUSHED) => set.group[1],
            Joint::Group => if chosen(s) { T::CornerFull } else { set.group[0] },
            Joint::Split if s.has(State::OPEN) => T::CornerFull,
            Joint::Split if s.has(State::PUSHED) => set.split[2],
            Joint::Split => if s.has(State::HOT) || s.has(State::FOCUSED) { set.split[1] } else { set.split[0] },
        }).min(most);
        // the page gives a square group the corners of its inside, outside too: its chosen button is round on both sides, also at an end
        let outer = match joint {
            _ if !form.square => most,
            Joint::Group => inner,
            Joint::Split => self.px(ButtonSet::of(form.size).shape(true, false)).min(most),
        };
        let (start, end) = (if before { inner } else { outer }, if after { inner } else { outer });
        let shape = Corners { tl: start, bl: start, tr: end, br: end };
        let level = levels(kind).filter(|_| !off).map(|(rest, hot)| self.lifted(rest, hot, m));
        if let Some(level) = level {
            // each half with the corner of its side, and nothing over the neighbour
            let (old, half, far) = (t.clip(), (r[0] + r[2]) / 2, self.dp(self.outside(Part::Common(Common::Button(kind)), false)));
            for (corner, x0, x1) in [(start, if before { r[0] - 1 } else { r[0] - far }, half), (end, half, if after { r[2] + 1 } else { r[2] + far })] {
                let side = intersect(old, [x0, r[1] - far, x1, r[3] + far]);
                // only the other half may be painted
                if !is_empty(side) {
                    t.set_clip(side);
                    self.elevate(t, r, corner, level);
                }
            }
            t.set_clip(old);
        }
        // an open menu does not choose its button: it only has the layer of the pointer
        let look = |s: State| button_look(kind, joint == Joint::Group, joint == Joint::Group && chosen(s));
        self.container_as(t, r, shape, look, m, |s| s.when(s.has(State::OPEN), State::HOT));
        if matches!(kind, ButtonKind::Outlined | ButtonKind::Standard) {
            let there = there(&m.fade, |s| joint == Joint::Split || !chosen(s));
            self.fading_line(t, r, shape, self.px(ButtonSet::of(form.size).line), self.rgb(T::OutlinedLine), there);
        }
        self.focus(t, r, shape, m, false);
    }

    /// A button of a connected group: round outside, a little inside, and all round when it is chosen.
    pub(crate) fn connected(&self, t: &mut dyn Target, place: Place, r: Rect, m: &Moving<'_>) {
        let gap = self.px(T::GroupSpace);
        let (before, after) = (!matches!(place, Place::Only | Place::First), !place.is_last());
        let r = [r[0] + if before { gap / 2 } else { 0 }, r[1], r[2] - if after { gap - gap / 2 } else { 0 }, r[3]];
        let most = (r[3] - r[1]).min(r[2] - r[0]) / 2;
        let outer = self.px(T::SegmentShape).min(most);
        let inner = self.radius(r, m, |s| {
            if s.has(State::PUSHED) && !s.has(State::DISABLED) { T::GroupPressed } else if chosen(s) { T::CornerFull } else { T::GroupInner }
        }).min(most);
        let (start, end) = (if before { inner } else { outer }, if after { inner } else { outer });
        let shape = Corners { tl: start, bl: start, tr: end, br: end };
        if m.state().has(State::DISABLED) {
            self.veil(t, r, shape, T::FilledOff);
        } else {
            let look = |s: State| if chosen(s) { (T::FilledOnFace, T::FilledOnInk) } else { (T::FilledRestFace, T::FilledRestInk) };
            let (face, ink) = (m.fade.mix(|s| self.rgb(look(s).0)), readable(&m.fade, |s| self.rgb(look(s).1), |s| self.rgb(look(s).0)));
            self.layer(t, Layer { r, shape, face: Some((face, 255)), ink, sees: Layer::ALL }, m);
        }
        self.focus(t, r, shape, m, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    


    #[test]
    fn the_busy_ring_never_jumps() {
        let far = |a: u16, b: u16| i32::from(a.wrapping_sub(b).cast_signed()).abs();
        let mut last = busy_arc(0);
        for now in 1..13_000 {
            let arc = busy_arc(now);
            assert!((ONE / 10 - 1..=ONE * 87 / 100 + 1).contains(&arc.1), "{arc:?}");
            assert!(far(arc.0, last.0) < 120 && (arc.1 - last.1).abs() < 150, "at {now}: {last:?} {arc:?}");
            last = arc;
        }
    }

    #[test]
    fn a_shape_ends_where_the_next_one_starts() {
        for (i, m) in morphs::BUSY.iter().enumerate() {
            assert!(m.len() <= SIDES);
            // every point of the end is on the start of the next: the lines are cut in other places
            let next = morphs::BUSY[(i + 1) % morphs::BUSY.len()];
            for p in *m {
                let near = (0..next.len()).map(|k| {
                    let (a, b) = (next[k], next[(k + 1) % next.len()]);
                    let (ax, ay, dx, dy) = (f64::from(a[0]), f64::from(a[1]), f64::from(b[0]) - f64::from(a[0]), f64::from(b[1]) - f64::from(a[1]));
                    let (x, y) = (f64::from(p[2]) - ax, f64::from(p[3]) - ay);
                    let at = ((x * dx + y * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
                    (x - at * dx).hypot(y - at * dy)
                });
                let near = near.fold(f64::MAX, f64::min);
                // 1/250 of the side: a sixth of a pixel
                assert!(near < 66.0, "shape {i}: {near}");
            }
        }
    }
}
