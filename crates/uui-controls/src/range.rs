// SPDX-License-Identifier: MPL-2.0

//! Slider (WAI-ARIA "slider" pattern) and progress indicators.

use alloc::format;
use alloc::string::String;

use uui_core::{Access, Action, Button as Pointer, Common, Event, EventCx, Extent, Key, Measure, Paint, Role, Size, State, Widget};

use crate::common::middle;

/// Width of a slider or a progress bar that was not given one.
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

    /// Natural width.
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

    fn change(&mut self, cx: &mut EventCx<'_>, value: i32) {
        if value != self.value {
            self.value = value;
            cx.emit(Action::Value(value));
        }
        cx.redraw();
    }
}

impl Widget for Slider {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (self.width.min(max.0), cx.size(Size::SliderThumbHeight).max(cx.size(Size::SliderTrack)))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let (tw, th) = (cx.size(Size::SliderThumb), cx.size(Size::SliderThumbHeight));
        let value = self.part_of_range() as u16;
        let track = middle(r, r[0], r[2] - r[0], cx.size(Size::SliderTrack));
        let state = cx.state.when(self.dragging, State::PUSHED);
        cx.common(Common::SliderTrack { value }, track, state.without(State::FOCUSED));
        let x = r[0] + ((i64::from(r[2] - r[0] - tw) * i64::from(value) + 500) / 1000) as i32;
        cx.common(Common::SliderThumb, middle(r, x, tw, th), state);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let r = cx.rect;
        let thumb = cx.size(Size::SliderThumb);
        let value = i64::from(self.value);
        let page = i64::from(self.page.unwrap_or(((i64::from(self.max) - i64::from(self.min)) / 10).clamp(1, i64::from(i32::MAX)) as i32));
        let step = i64::from(self.step);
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
            _ => return false,
        };
        self.change(cx, to);
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { value: Some(format!("{}", self.value)), range: Some((self.value, self.min, self.max)), ..Access::new(Role::Slider, &self.name) }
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

    /// Width of a bar, side of a ring.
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
            let side = self.length.unwrap_or_else(|| cx.size(Size::IconButton));
            (side, side)
        } else {
            (self.length.unwrap_or(LENGTH).min(max.0), cx.size(Size::Progress))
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
            let side = (r[2] - r[0]).min(r[3] - r[1]);
            middle(r, r[0] + (r[2] - r[0] - side) / 2, side, side)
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
