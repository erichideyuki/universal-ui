// SPDX-License-Identifier: MPL-2.0

//! Slider (WAI-ARIA "slider" pattern) and progress indicators.

use alloc::format;
use alloc::string::String;

use uui_core::{Access, AccessAction, Action, Button as Pointer, Common, Event, EventCx, Extent, Key, Measure, Paint, Rect, Role, Size, State, Widget, fit, mid, shape};

use crate::common::middle;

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
}

impl Slider {
    /// From `min` to `max`, at `min`, in steps of 1.
    pub fn new(name: &str, min: i32, max: i32) -> Slider {
        let max = max.max(min);
        Slider { name: name.into(), min, max, value: min, step: 1, page: None, width: LENGTH, dragging: false }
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

    /// Left side of the thumb, `thumb` wide.
    fn thumb_at(&self, r: Rect, thumb: i32) -> i32 {
        r[0] + ((i64::from(r[2] - r[0] - thumb) * self.part_of_range() + 500) / 1000) as i32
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
        let value = self.part_of_range() as u16;
        let state = cx.state.when(self.dragging, State::PUSHED);
        cx.common(Common::SliderTrack { value }, [r[0], track.0, r[2], track.0 + track.1], state.without(State::FOCUSED));
        let x = self.thumb_at(r, tw);
        cx.common(Common::SliderThumb, [x, thumb.0, x + tw, thumb.0 + thumb.1], state);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let r = cx.rect;
        let thumb = cx.size(Size::SliderThumb);
        let value = i64::from(self.value);
        let page = i64::from(self.page.unwrap_or(((i64::from(self.max) - i64::from(self.min)) / 10).clamp(1, i64::from(i32::MAX)) as i32));
        let step = i64::from(self.step);
        let before = (self.value, self.dragging);
        let from = self.thumb_at(r, thumb);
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
            cx.emit(Action::Value(to));
        }
        if self.dragging != before.1 {
            cx.redraw();
        } else if self.value != before.0 {
            // the thumb, where it was and where it is, and the track between
            // them; the theme may leave a gap beside the thumb
            let (now, y) = (self.thumb_at(r, thumb), cx.spill());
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

/// Milliseconds per phase step: a cycle of 256 steps takes about two seconds.
const PHASE: u32 = 8;

/// Progress as a bar or a ring, with a value or busy.
#[derive(Clone, Debug)]
pub struct Progress {
    name: String,
    ring: bool,
    value: Option<u16>,
    length: Option<i32>,
}

impl Progress {
    /// A bar at zero.
    pub fn bar(name: &str) -> Progress {
        Progress { name: name.into(), ring: false, value: Some(0), length: None }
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
}

impl Widget for Progress {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        if self.ring && cx.env.style.draws(Common::ProgressRing { value: 0 }) {
            let side = self.length.map_or_else(|| cx.size(Size::IconButton), |l| cx.px(l));
            (side, side)
        } else {
            (cx.px(self.length.unwrap_or(LENGTH)).min(max.0), cx.size(Size::Progress))
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let ring = self.ring && cx.env.style.draws(Common::ProgressRing { value: 0 });
        let phase = if cx.env.motion { (cx.env.clock / PHASE) as u8 } else { 0 };
        let part = match (ring, self.value) {
            (false, Some(value)) => Common::Progress { value },
            (false, None) => Common::ProgressBusy { phase },
            (true, Some(value)) => Common::ProgressRing { value },
            (true, None) => Common::ProgressRingBusy { phase },
        };
        let r = cx.rect;
        let r = if ring {
            shape::square(r, i32::MAX)
        } else {
            middle(r, r[0], r[2] - r[0], cx.size(Size::Progress).min(r[3] - r[1]))
        };
        cx.common(part, r, cx.state);
    }

    fn animates(&self) -> bool {
        self.value.is_none()
    }

    fn access(&self) -> Access {
        let percent = self.value.map(|v| i32::from(v / 10));
        Access { value: percent.map(|p| format!("{p}%")), range: percent.map(|p| (p, 0, 100)), ..Access::new(Role::Progress, &self.name) }
    }
}
