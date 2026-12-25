// SPDX-License-Identifier: MPL-2.0

//! Slider (WAI-ARIA "slider" pattern) and progress indicators.

use alloc::format;
use alloc::string::String;
use core::cell::Cell;

use uui_core::{Access, AccessAction, Action, Animation, Button as Pointer, Common, Env, Event, EventCx, Extent, Key, Measure, ONE, Paint, Part, Rect, Role, Size, State, Widget, filled, fit, mid, shape};

use crate::common::{middle, ring as paint_ring};

/// Width of a slider or a progress bar that was not given one, in logical pixels.
const LENGTH: i32 = 160;

/// A horizontal slider over whole numbers.
#[derive(Clone, Debug)]
pub struct Slider {
    name: String,
    min: i32,
    max: i32,
    value: i32,
    step: i32,
    page: Option<i32>,
    width: i32,
    dragging: bool,
    /// The value came in one step, by a click or a key: the thumb goes there.
    jumped: bool,
}

/// The value on its way, for the tree that moves it.
const VALUE: u8 = 0;

impl Slider {
    /// From `min` to `max`, at `min`, in steps of 1.
    pub fn new(name: &str, min: i32, max: i32) -> Slider {
        let max = max.max(min);
        Slider { name: name.into(), min, max, value: min, step: 1, page: None, width: LENGTH, dragging: false, jumped: true }
    }

    /// Starting value.
    pub fn value(mut self, value: i32) -> Slider {
        self.set_value(value);
        self
    }

    /// Distance between two values.
    pub fn step(mut self, step: i32) -> Slider {
        self.step = step.max(1);
        self.value = self.snap(i64::from(self.value));
        self
    }

    /// What PageUp and PageDown move; a tenth of the range by default.
    pub fn page(mut self, page: i32) -> Slider {
        self.page = Some(page.max(1));
        self
    }

    /// Natural width, in logical pixels.
    pub fn width(mut self, width: i32) -> Slider {
        self.width = width;
        self
    }

    /// The value.
    pub fn current(&self) -> i32 {
        self.value
    }

    /// Changes the value, kept in the range and on a step.
    pub fn set_value(&mut self, value: i32) {
        self.value = self.snap(i64::from(value));
    }

    /// The nearest step, or the maximum.
    fn snap(&self, v: i64) -> i32 {
        let (min, max, step) = (i64::from(self.min), i64::from(self.max), i64::from(self.step));
        let v = v.clamp(min, max);
        if v == max {
            return self.max;
        }
        (min + (v - min + step / 2) / step * step).min(max) as i32
    }

    /// The value under a horizontal position, the thumb centred on it.
    fn at(&self, x: i32, left: i32, right: i32, thumb: i32) -> i32 {
        let room = i64::from((right - left - thumb).max(1));
        let off = i64::from(x - left - thumb / 2).clamp(0, room);
        let range = i64::from(self.max) - i64::from(self.min);
        self.snap(i64::from(self.min) + (off * range + room / 2) / room)
    }

    fn part_of_range(&self) -> i64 {
        let range = i64::from(self.max) - i64::from(self.min);
        if range == 0 { 0 } else { (i64::from(self.value) - i64::from(self.min)) * 1000 / range }
    }

    /// Left side of the thumb, `thumb` wide, at a value in thousandths of the range.
    fn thumb_at(value: i64, r: Rect, thumb: i32) -> i32 {
        r[0] + ((i64::from(r[2] - r[0] - thumb) * value + 500) / 1000) as i32
    }

    /// Top and height of the track and of the thumb in `from..to`. Both have
    /// the same middle: it is the track that takes the parity of the thumb.
    fn bands(track: i32, thumb: i32, from: i32, to: i32) -> [(i32, i32); 2] {
        let track = if track > thumb { track + ((track - thumb) & 1) } else { fit(thumb, track * 16) };
        let top = mid(from, to, track.max(thumb));
        let inner = |h| mid(top, top + track.max(thumb), h);
        [(inner(track), track), (inner(thumb), thumb)]
    }
}

impl Widget for Slider {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let [track, thumb] = Slider::bands(cx.size(Size::SliderTrack), cx.size(Size::SliderThumbHeight), 0, 0);
        (cx.px(self.width).min(max.0), track.1.max(thumb.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let tw = cx.size(Size::SliderThumb);
        let [track, thumb] = Slider::bands(cx.size(Size::SliderTrack), cx.size(Size::SliderThumbHeight), r[1], r[3]);
        // what goes with the thumb is all of the track; the theme may leave a gap beside it
        let (x, y) = (cx.px(8), cx.env.spill());
        let (to, area, part) = (self.part_of_range() as i32, [r[0] - x, r[1] - y, r[2] + x, r[3] + y], Part::Common(Common::SliderThumb));
        let value = if self.jumped { cx.value(VALUE, Animation::Selection, part, to, area) } else { cx.put(VALUE, Animation::Selection, part, to, area) };
        let value = value.clamp(0, 1000) as u16;
        let state = cx.state.when(self.dragging, State::PUSHED);
        cx.common(Common::SliderTrack { value }, [r[0], track.0, r[2], track.0 + track.1], state.without(State::FOCUSED));
        let x = Slider::thumb_at(value.into(), r, tw);
        cx.common(Common::SliderThumb, [x, thumb.0, x + tw, thumb.0 + thumb.1], state);
        // at the ends its shadow leaves the component, which has to be known before it gets there
        let far = cx.env.scale().px(cx.env.style.reach(part));
        cx.reaches([r[0] - far, r[1], r[2] + far, r[3]]);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let r = cx.rect;
        let thumb = cx.size(Size::SliderThumb);
        let value = i64::from(self.value);
        let page = i64::from(self.page.unwrap_or(((i64::from(self.max) - i64::from(self.min)) / 10).clamp(1, i64::from(i32::MAX)) as i32));
        let step = i64::from(self.step);
        let before = (self.value, self.dragging);
        let from = Slider::thumb_at(self.part_of_range(), r, thumb);
        let to = match event {
            Event::Down { x, button: Pointer::Main, .. } => {
                self.dragging = true;
                self.at(x, r[0], r[2], thumb)
            }
            Event::Move { x, .. } if self.dragging => self.at(x, r[0], r[2], thumb),
            Event::Up { .. } => {
                self.dragging = false;
                self.value
            }
            Event::Key(key, m) if !(m.ctrl || m.alt || m.meta) => match key {
                Key::Right | Key::Up => self.snap(value + step),
                Key::Left | Key::Down => self.snap(value - step),
                Key::PageUp => self.snap(value + page.max(step)),
                Key::PageDown => self.snap(value - page.max(step)),
                Key::Home => self.min,
                Key::End => self.max,
                _ => return false,
            },
            Event::Access(None, AccessAction::Increase) => self.snap(value + step),
            Event::Access(None, AccessAction::Decrease) => self.snap(value - step),
            Event::Access(None, AccessAction::SetValue(v)) => self.snap(i64::from(v)),
            _ => return false,
        };
        self.value = to;
        if self.value != before.0 {
            // a pointer that only passes, or trembles in a click, leaves the thumb on its way
            self.jumped = !matches!(event, Event::Move { .. });
            cx.emit(Action::Value(to));
        }
        if self.dragging != before.1 {
            cx.redraw();
        } else if self.value != before.0 {
            // the thumb, where it was and where it is, and the track between
            // them; the theme may leave a gap beside the thumb
            let (now, y) = (Slider::thumb_at(self.part_of_range(), r, thumb), cx.spill());
            let x = y.max(cx.px(8));
            cx.redraw_only([from.min(now) - x, r[1] - y, from.max(now) + thumb + x, r[3] + y]);
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { value: Some(format!("{}", self.value)), range: Some((self.value, self.min, self.max)), vertical: Some(false), ..Access::new(Role::Slider, &self.name) }
    }
}

/// The time at which what is busy stands still, with less motion: something of
/// it shows in every theme.
const STILL: u32 = 600;

/// Progress as a bar or a ring, with a value or busy.
#[derive(Clone, Debug)]
pub struct Progress {
    name: String,
    ring: bool,
    value: Option<u16>,
    length: Option<i32>,
    /// The values between which the theme draws the done part as a wave, which moves all the time; found when it is measured.
    waves: Cell<Option<(u16, u16)>>,
    /// It was last painted busy: the value that comes is of something else.
    was_busy: Cell<bool>,
    /// How far a bar was filled when it was last painted.
    drawn: Cell<Option<u16>>,
}

/// The wave of the done part, coming and going.
const WAVE: u8 = 1;

impl Progress {
    /// A bar at zero.
    pub fn bar(name: &str) -> Progress {
        Progress { name: name.into(), ring: false, value: Some(0), length: None, waves: Cell::new(None), was_busy: Cell::new(false), drawn: Cell::new(None) }
    }

    /// A ring at zero. A theme without rings shows a bar.
    pub fn ring(name: &str) -> Progress {
        Progress { ring: true, ..Progress::bar(name) }
    }

    /// Done part, in thousandths.
    pub fn value(mut self, value: u16) -> Progress {
        self.set_value(Some(value));
        self
    }

    /// No known end.
    pub fn busy(mut self) -> Progress {
        self.value = None;
        self
    }

    /// Width of a bar, side of a ring, in logical pixels.
    pub fn length(mut self, length: i32) -> Progress {
        self.length = Some(length);
        self
    }

    /// Done part in thousandths, `None` when busy.
    pub fn done(&self) -> Option<u16> {
        self.value
    }

    /// Changes the done part; `None` is busy.
    pub fn set_value(&mut self, value: Option<u16>) {
        self.value = value.map(|v| v.min(1000));
    }

    /// The done part on its way to its new length, painted as `part` in `area`; `None` when busy.
    pub(crate) fn shown(&self, cx: &mut Paint<'_>, part: Common, area: Rect) -> Option<u16> {
        let was_busy = self.was_busy.replace(self.value.is_none());
        let bar = matches!(part, Common::Progress { .. }) && self.waves.get().is_none();
        let (to, part) = (self.value?.into(), Part::Common(part));
        let now = match () {
            () if was_busy => cx.put(VALUE, Animation::Progress, part, to, area),
            () if bar => cx.filled(VALUE, Animation::Progress, part, to, area),
            () => cx.value(VALUE, Animation::Progress, part, to, area),
        };
        Some(now.clamp(0, 1000) as u16)
    }

    /// Where a bar is in the rectangle of the component.
    fn place(&self, env: &Env, r: Rect) -> Rect {
        middle(r, r[0], r[2] - r[0], env.size(Size::Progress).min(r[3] - r[1]))
    }

    /// The done part is a wave now, or will be when it gets there.
    fn waves(&self) -> bool {
        self.waves.get().zip(self.value).is_some_and(|((from, to), v)| v > from && v < to)
    }
}

impl Widget for Progress {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.waves.set(cx.env.style.waves());
        if self.ring && cx.env.style.draws(Common::ProgressRing { value: 0 }) {
            let side = self.length.map_or_else(|| cx.size(Size::ProgressRing), |l| cx.px(l));
            (side, side)
        } else {
            (cx.px(self.length.unwrap_or(LENGTH)).min(max.0), cx.size(Size::Progress))
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let ring = self.ring && cx.env.style.draws(Common::ProgressRing { value: 0 });
        let clock = if cx.env.moves(Animation::Progress) { cx.env.clock } else { STILL };
        let r = cx.rect;
        let r = if ring {
            shape::square(r, i32::MAX)
        } else {
            self.place(cx.env, r)
        };
        let value = self.shown(cx, if ring { Common::ProgressRing { value: 0 } } else { Common::Progress { value: 0 } }, r);
        self.drawn.set(value.filter(|_| !ring && self.waves.get().is_none()));
        let swing = value.filter(|_| self.waves.get().is_some()).map(|value| {
            let part = if ring { Common::ProgressRingWave { value, swing: 0, clock: 0 } } else { Common::ProgressWave { value, swing: 0, clock: 0 } };
            (i64::from(cx.share(WAVE, Animation::Progress, Part::Common(part), self.waves(), r).clamp(0, ONE)) * 1000 / i64::from(ONE)) as u16
        });
        let part = match (ring, value) {
            (false, Some(value)) if swing.is_some_and(|s| s > 0) => Common::ProgressWave { value, swing: swing.unwrap_or(0), clock },
            (true, Some(value)) if swing.is_some_and(|s| s > 0) => Common::ProgressRingWave { value, swing: swing.unwrap_or(0), clock },
            (false, Some(value)) => Common::Progress { value },
            (false, None) => Common::ProgressBusy { clock },
            (true, Some(value)) => Common::ProgressRing { value },
            (true, None) => Common::ProgressRingBusy { clock },
        };
        if ring {
            paint_ring(cx, part, r);
        } else {
            cx.common(part, r, cx.state);
        }
    }

    fn painted(&self) -> Option<i32> {
        self.drawn.get().map(i32::from)
    }

    fn changed(&self, env: &Env, r: Rect, painted: i32) -> Option<Rect> {
        let to = self.value.filter(|_| !self.ring)?;
        // with what is asked for now
        self.drawn.set(Some(to));
        Some(filled(env, self.place(env, r), painted, to.into()))
    }

    fn animates(&self) -> bool {
        self.value.is_none() || self.waves()
    }

    fn access(&self) -> Access {
        let percent = self.value.map(|v| i32::from(v / 10));
        Access { value: percent.map(|p| format!("{p}%")), range: percent.map(|p| (p, 0, 100)), ..Access::new(Role::Progress, &self.name) }
    }
}
