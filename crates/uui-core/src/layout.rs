// SPDX-License-Identifier: MPL-2.0

//! Containers: row, column, flow, stack, spacer and scrolling area.

use alloc::vec::Vec;

use crate::shape::{contains, is_empty};
use crate::{Align, Arrange, Button, Env, Event, EventCx, Extent, Key, Measure, Paint, Part, Rect, ScrollPart, Size, State, UNBOUNDED, Widget, mid};

/// Where the children go along the main axis when nothing grows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Justify {
    #[default]
    Start,
    Centre,
    End,
    SpaceBetween,
}

/// A row or a column. Its measures are in logical pixels.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flex {
    vertical: bool,
    gap: i32,
    pad: [i32; 4],
    align: Align,
    justify: Justify,
    width: Option<i32>,
    height: Option<i32>,
}

impl Flex {
    /// Children side by side.
    pub fn row() -> Flex {
        Flex { align: Align::Centre, ..Flex::default() }
    }

    /// Children one below the other.
    pub fn column() -> Flex {
        Flex { vertical: true, align: Align::Stretch, ..Flex::default() }
    }

    /// Space between children.
    pub fn gap(self, gap: i32) -> Flex {
        Flex { gap, ..self }
    }

    /// Space around the children.
    pub fn pad(self, pad: i32) -> Flex {
        Flex { pad: [pad; 4], ..self }
    }

    /// Space on each side: left, top, right, bottom.
    pub fn pad_sides(self, pad: [i32; 4]) -> Flex {
        Flex { pad, ..self }
    }

    /// Alignment across the main axis.
    pub fn align(self, align: Align) -> Flex {
        Flex { align, ..self }
    }

    /// Distribution along the main axis.
    pub fn justify(self, justify: Justify) -> Flex {
        Flex { justify, ..self }
    }

    /// Fixed width.
    pub fn width(self, width: i32) -> Flex {
        Flex { width: Some(width), ..self }
    }

    /// Fixed height.
    pub fn height(self, height: i32) -> Flex {
        Flex { height: Some(height), ..self }
    }

    /// The same, with its measures in display pixels.
    fn scaled(self, env: &Env) -> Flex {
        Flex {
            gap: env.px(self.gap),
            pad: self.pad.map(|p| env.px(p)),
            width: self.width.map(|w| env.px(w)),
            height: self.height.map(|h| env.px(h)),
            ..self
        }
    }

    /// (main, cross) of a size, and back.
    fn turn(self, (a, b): Extent) -> Extent {
        if self.vertical { (b, a) } else { (a, b) }
    }

    fn inner(self, max: Extent) -> Extent {
        let less = |v: i32, d: i32| if v >= UNBOUNDED { UNBOUNDED } else { (v - d).max(0) };
        (less(max.0, self.pad[0] + self.pad[2]), less(max.1, self.pad[1] + self.pad[3]))
    }

    /// Main and cross size of each child in `room`.
    fn sizes(self, cx: &mut Measure<'_>, room: Extent) -> Sizes {
        let (main, cross) = self.turn(room);
        let mut sizes = Sizes::new(cx.kids().count());
        let gaps = self.gap * (sizes.len() as i32 - 1).max(0);
        let (mut used, mut shares) = (gaps, 0);
        for (i, k) in cx.kids().enumerate() {
            let grow = cx.grow(k);
            if grow > 0 && main < UNBOUNDED {
                shares += grow;
                continue;
            }
            let left = if main >= UNBOUNDED { UNBOUNDED } else { (main - used).max(0) };
            sizes[i] = self.turn(cx.child(k, self.turn((left, cross))));
            used += sizes[i].0;
        }
        let mut free = (main - used).max(0);
        for (i, k) in cx.kids().enumerate() {
            let grow = cx.grow(k);
            if grow > 0 && main < UNBOUNDED {
                let share = free * grow / shares;
                free -= share;
                shares -= grow;
                sizes[i] = (share, self.turn(cx.child(k, self.turn((share, cross)))).1);
            }
        }
        sizes
    }
}

/// One size per child. Most rows are short: those ask no memory.
struct Sizes {
    few: [Extent; 8],
    many: Vec<Extent>,
    count: usize,
}

impl Sizes {
    fn new(count: usize) -> Sizes {
        let few = [(0, 0); 8];
        Sizes { few, many: if count > few.len() { alloc::vec![(0, 0); count] } else { Vec::new() }, count }
    }
}

impl core::ops::Deref for Sizes {
    type Target = [Extent];
    fn deref(&self) -> &[Extent] {
        if self.many.is_empty() { &self.few[..self.count] } else { &self.many }
    }
}

impl core::ops::DerefMut for Sizes {
    fn deref_mut(&mut self) -> &mut [Extent] {
        if self.many.is_empty() { &mut self.few[..self.count] } else { &mut self.many }
    }
}

impl Widget for Flex {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let this = self.scaled(cx.env);
        let max = (this.width.unwrap_or(max.0), this.height.unwrap_or(max.1));
        let sizes = this.sizes(cx, this.inner(max));
        let main = sizes.iter().map(|s| s.0).sum::<i32>() + this.gap * (sizes.len() as i32 - 1).max(0);
        let cross = sizes.iter().map(|s| s.1).max().unwrap_or(0);
        let (w, h) = this.turn((main, cross));
        (this.width.unwrap_or(w + this.pad[0] + this.pad[2]), this.height.unwrap_or(h + this.pad[1] + this.pad[3]))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let this = self.scaled(cx.env);
        let r = [r[0] + this.pad[0], r[1] + this.pad[1], r[2] - this.pad[2], r[3] - this.pad[3]];
        let room = (r[2] - r[0], r[3] - r[1]);
        let sizes = this.sizes(cx, room);
        let (main, cross) = this.turn(room);
        let used = sizes.iter().map(|s| s.0).sum::<i32>() + this.gap * (sizes.len() as i32 - 1).max(0);
        let free = (main - used).max(0);
        let (mut at, extra) = match self.justify {
            Justify::Start => (0, 0),
            Justify::Centre => (mid(0, free, 0), 0),
            Justify::End => (free, 0),
            Justify::SpaceBetween => (0, free / (sizes.len() as i32 - 1).max(1)),
        };
        for (k, (m, c)) in cx.kids().zip(sizes.iter().copied()) {
            let c = if self.align == Align::Stretch { cross } else { c.min(cross) };
            let off = match self.align {
                Align::Start | Align::Stretch => 0,
                Align::Centre => mid(0, cross, c),
                Align::End => cross - c,
            };
            let (x, y) = self.turn((at, off));
            let (w, h) = self.turn((m, c));
            cx.place(k, [r[0] + x, r[1] + y, r[0] + x + w, r[1] + y + h]);
            at += m + this.gap + extra;
        }
    }
}

/// Children side by side, going to a new line when the width ends.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flow {
    /// Space between children, on both axes, in logical pixels.
    pub gap: i32,
}

impl Flow {
    fn lines(self, cx: &mut Measure<'_>, width: i32) -> (Vec<Rect>, Extent) {
        let gap = cx.px(self.gap);
        let (mut x, mut y, mut line, mut widest) = (0, 0, 0, 0);
        let mut rects = Vec::new();
        for k in cx.kids() {
            let (w, h) = cx.child(k, (width, UNBOUNDED));
            if x > 0 && x + w > width {
                (x, y, line) = (0, y + line + gap, 0);
            }
            rects.push([x, y, x + w, y + h]);
            widest = widest.max(x + w);
            x += w + gap;
            line = line.max(h);
        }
        (rects, (widest, y + line))
    }
}

impl Widget for Flow {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.lines(cx, max.0).1
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let rects = self.lines(cx, r[2] - r[0]).0;
        for (k, c) in cx.kids().zip(rects) {
            cx.place(k, [r[0] + c[0], r[1] + c[1], r[0] + c[2], r[1] + c[3]]);
        }
    }
}

/// Children on top of each other, all with the whole rectangle.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stack;

impl Widget for Stack {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        cx.kids().fold((0, 0), |(w, h), k| {
            let (cw, ch) = cx.child(k, max);
            (w.max(cw), h.max(ch))
        })
    }
}

/// Empty space; give it a grow share to push its neighbours apart.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spacer(
    /// Smallest size, on both axes, in logical pixels.
    pub i32,
);

impl Widget for Spacer {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        (cx.px(self.0), cx.px(self.0))
    }
}

/// Scroll position of a content larger than its view, and its bar. Every
/// component that scrolls its own content uses this one.
///
/// `view` is always the whole area, bar included; `content` is the length of
/// the content on the axis.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollBar {
    /// Along the horizontal axis.
    pub horizontal: bool,
    offset: i32,
    /// Distance from the start of the thumb to the pointer while it is dragged.
    grab: Option<i32>,
    /// The pointer is over the bar.
    near: bool,
}

/// Geometry along the axis.
struct Bar {
    /// Start and end of the track.
    track: (i32, i32),
    /// Start and length of the thumb.
    thumb: (i32, i32),
    most: i32,
}

impl ScrollBar {
    /// Thickness of the bar, or 0 when the content fits.
    pub fn thickness(&self, env: &Env, view: Rect, content: i32) -> i32 {
        if content > self.length(view) { env.size(Size::ScrollBar) } else { 0 }
    }

    fn length(&self, view: Rect) -> i32 {
        // a squeezed component may give a view with less than nothing
        (if self.horizontal { view[2] - view[0] } else { view[3] - view[1] }).max(0)
    }

    fn most(&self, view: Rect, content: i32) -> i32 {
        (content - self.length(view)).max(0)
    }

    /// Pixels scrolled, inside the limits.
    pub fn offset(&self, view: Rect, content: i32) -> i32 {
        self.offset.clamp(0, self.most(view, content))
    }

    /// Scrolls to a position; it is limited when read.
    pub fn scroll_to(&mut self, offset: i32) {
        self.offset = offset.max(0);
    }

    /// Scrolls the least needed for `from..to`, in content pixels, to show.
    /// True when it moved.
    pub fn show(&mut self, view: Rect, content: i32, from: i32, to: i32) -> bool {
        let now = self.offset(view, content);
        let page = self.length(view);
        self.offset = if from < now || to - from > page { from } else { now.max(to - page) }.clamp(0, self.most(view, content));
        self.offset != now
    }

    fn bar(&self, env: &Env, view: Rect, content: i32) -> Option<Bar> {
        let most = self.most(view, content);
        if most == 0 {
            return None;
        }
        let arrows = self.arrow(env).min(self.length(view) / 2);
        let (start, end) = if self.horizontal { (view[0], view[2]) } else { (view[1], view[3]) };
        let track = (start + arrows, (end - arrows).max(start + arrows));
        let room = i64::from(track.1 - track.0);
        let len = (room * i64::from(end - start) / i64::from(content)).max(i64::from(env.px(24))).min(room);
        let at = (room - len) * i64::from(self.offset(view, content)) / i64::from(most);
        Some(Bar { track, thumb: (track.0 + at as i32, len as i32), most })
    }

    /// Length of an arrow button; themes without arrows have no natural size
    /// for them.
    fn arrow(&self, env: &Env) -> i32 {
        let part = Part::Scroll { part: ScrollPart::ArrowStart, vertical: !self.horizontal };
        env.preferred(part).map_or(0, |s| if self.horizontal { s.0 } else { s.1 })
    }

    /// Where the bar is; empty when the content fits.
    fn strip(&self, env: &Env, view: Rect, content: i32) -> Rect {
        let thick = self.thickness(env, view, content);
        if thick == 0 {
            [0; 4]
        } else if self.horizontal {
            [view[0], view[3] - thick, view[2], view[3]]
        } else {
            [view[2] - thick, view[1], view[2], view[3]]
        }
    }

    /// Notes whether the pointer is over the bar, and asks for the paint of the
    /// bar when that changes. Give it every event, before
    /// [`ScrollBar::event`]; it uses none.
    pub fn follow(&mut self, cx: &mut EventCx<'_>, view: Rect, content: i32, event: Event) {
        let before = self.near || self.grab.is_some();
        let strip = self.strip(cx.env, view, content);
        self.near = match event {
            Event::Move { x, y } | Event::Down { x, y, .. } | Event::Up { x, y, .. } => contains(strip, x, y),
            Event::Leave => false,
            _ => return,
        };
        let held = self.grab.is_some() && !matches!(event, Event::Up { .. });
        if (self.near || held) != before && !is_empty(strip) {
            cx.redraw_in(strip);
        }
    }

    /// Handles the wheel, the page keys and the pointer on the bar; `None`
    /// when the event is not for it. `Some(false)` is a wheel at the limit,
    /// which goes on to the area outside.
    pub fn event(&mut self, env: &Env, view: Rect, content: i32, event: Event) -> Option<bool> {
        let bar = self.bar(env, view, content)?;
        let (now, page) = (self.offset(view, content), self.length(view));
        let thick = env.size(Size::ScrollBar);
        let to = match event {
            Event::Wheel(dy) => now + dy,
            Event::Key(Key::PageDown, _) if !self.horizontal => now + page,
            Event::Key(Key::PageUp, _) if !self.horizontal => now - page,
            Event::Down { x, y, button: Button::Main, .. } => {
                let (along, across, edge) = if self.horizontal { (x, y, view[3]) } else { (y, x, view[2]) };
                if across < edge - thick || across >= edge {
                    return None;
                }
                let thumb_end = bar.thumb.0 + bar.thumb.1;
                match along {
                    p if p < bar.track.0 => now - env.px(40),
                    p if p >= bar.track.1 => now + env.px(40),
                    p if p < bar.thumb.0 => now - page,
                    p if p >= thumb_end => now + page,
                    p => {
                        self.grab = Some(p - bar.thumb.0);
                        now
                    }
                }
            }
            Event::Move { x, y } => {
                let grab = self.grab?;
                let along = if self.horizontal { x } else { y };
                let room = i64::from(bar.track.1 - bar.track.0 - bar.thumb.1).max(1);
                (i64::from(along - grab - bar.track.0) * i64::from(bar.most) / room) as i32
            }
            Event::Up { .. } => {
                self.grab.take()?;
                return Some(true);
            }
            _ => return None,
        };
        let to = to.clamp(0, bar.most);
        self.offset = to;
        Some(to != now || !matches!(event, Event::Wheel(_)))
    }

    /// Paints the bar at the end edge of the view, when it is needed.
    pub fn paint(&self, cx: &mut Paint<'_>, view: Rect, content: i32) {
        let Some(bar) = self.bar(cx.env, view, content) else { return };
        let thick = cx.size(Size::ScrollBar);
        let horizontal = self.horizontal;
        let mut part = |part, from, to| {
            let r = if horizontal { [from, view[3] - thick, to, view[3]] } else { [view[2] - thick, from, view[2], to] };
            let state = cx.state.at_rest().when(self.near || self.grab.is_some(), State::NEAR).when(self.grab.is_some() && part == ScrollPart::Thumb, State::PUSHED);
            cx.part(Part::Scroll { part, vertical: !horizontal }, r, state);
        };
        let (start, end) = if horizontal { (view[0], view[2]) } else { (view[1], view[3]) };
        part(ScrollPart::Track, bar.track.0, bar.track.1);
        part(ScrollPart::Thumb, bar.thumb.0, bar.thumb.0 + bar.thumb.1);
        if bar.track.0 > start {
            part(ScrollPart::ArrowStart, start, bar.track.0);
            part(ScrollPart::ArrowEnd, bar.track.1, end);
        }
    }
}

/// An area that scrolls vertically over its single child.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scroll {
    /// Position and bar.
    pub bar: ScrollBar,
}

impl Scroll {
    /// An area at the top of its content.
    pub fn new() -> Scroll {
        Scroll::default()
    }
}

impl Widget for Scroll {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let thick = cx.size(Size::ScrollBar);
        let (mut w, mut h) = (0, 0);
        for k in cx.kids() {
            let c = cx.child(k, ((max.0 - thick).max(0), UNBOUNDED));
            (w, h) = (w.max(c.0 + thick), h.max(c.1));
        }
        (w, h.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let thick = cx.size(Size::ScrollBar);
        for k in cx.kids() {
            let mut width = r[2] - r[0];
            let mut h = cx.child(k, (width, UNBOUNDED)).1;
            if h > r[3] - r[1] {
                width = (width - thick).max(0);
                h = cx.child(k, (width, UNBOUNDED)).1;
            }
            let h = h.max(r[3] - r[1]);
            let y = r[1] - self.bar.offset(r, h);
            cx.place(k, [r[0], y, r[0] + width, y + h]);
        }
    }

    fn paint_over(&self, cx: &mut Paint<'_>) {
        let content = cx.child_rects.first().map_or(0, |c| c[3] - c[1]);
        self.bar.paint(cx, cx.rect, content);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(child) = cx.child_rects.first() else { return false };
        let content = child[3] - child[1];
        if let Event::Reveal(r) = event {
            if self.bar.show(cx.rect, content, r[1] - child[1], r[3] - child[1]) {
                cx.relayout();
            }
            return true;
        }
        self.bar.follow(cx, cx.rect, content, event);
        let used = self.bar.event(cx.env, cx.rect, content, event);
        if used.is_some() {
            cx.relayout();
        }
        used.unwrap_or(false)
    }

    // to know when the pointer leaves the bar
    fn hoverable(&self) -> bool {
        true
    }

    // of its own it has only the bar
    fn repaints_items(&self) -> bool {
        true
    }

    fn clips(&self) -> bool {
        true
    }
}
