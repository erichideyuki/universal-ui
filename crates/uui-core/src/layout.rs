// SPDX-License-Identifier: MPL-2.0

//! Containers: row, column, flow, stack, spacer and scrolling area.

use alloc::vec::Vec;

use crate::shape::{contains, intersect, is_empty};
use crate::motion::{Glide, Wish};
use crate::{Align, Animation, Arrange, Button, Env, Event, EventCx, Extent, Key, Measure, Paint, Part, Rect, ScrollPart, Size, State, UNBOUNDED, Widget, mid};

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
    fn paints(&self) -> bool {
        false
    }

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
    fn paints(&self) -> bool {
        false
    }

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
    fn paints(&self) -> bool {
        false
    }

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
    fn paints(&self) -> bool {
        false
    }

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
    /// What else of it is held.
    held: Option<Held>,
    /// An [`Event::Repeat`] was asked for.
    repeats: bool,
    /// The pointer is over the bar.
    near: bool,
    /// The last change is one that a theme may show little by little.
    glides: bool,
    /// While it glides, how far what is seen is from `offset`; only in a copy made by
    /// [`ScrollBar::now`].
    behind: i32,
}

/// A part of the bar that a press does not move, and only shows that it is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    /// The button at the start, or that at the end.
    Arrow(ScrollPart),
    /// The track before the thumb, or after it.
    Track(bool),
}

/// How long a button or the track is held before the scroll repeats, and then between two steps, in milliseconds.
const REPEAT: (u32, u32) = (400, 60);

/// The thumb, which says how a scroll glides.
const fn thumb(horizontal: bool) -> Part {
    Part::Scroll { part: ScrollPart::Thumb, vertical: !horizontal }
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

    /// Pixels scrolled, inside the limits; where it goes, while it glides.
    pub fn offset(&self, view: Rect, content: i32) -> i32 {
        (self.offset + self.behind).clamp(0, self.most(view, content))
    }

    fn goal(&self, view: Rect, content: i32) -> i32 {
        self.offset.clamp(0, self.most(view, content))
    }

    /// Scrolls to a position; it is limited when read.
    pub fn scroll_to(&mut self, offset: i32) {
        (self.offset, self.glides) = (offset.max(0), false);
    }

    const fn key(&self) -> u8 {
        if self.horizontal { 211 } else { 210 }
    }

    /// The same as it is seen now, while it glides: for where things are, in an event
    /// and in a paint. What it is to scroll stays with the one it is a copy of.
    pub fn now(&self, env: &Env) -> ScrollBar {
        let seen = if self.glides { env.moved(self.key()) } else { None };
        ScrollBar { behind: seen.map_or(0, |v| v - self.offset), ..*self }
    }

    /// Lets it glide to where it was scrolled, in the paint of a component that places
    /// its own rows: before anything else in it. A jump of the wheel, of the track and of a
    /// page key glides, where the theme says how ([`Animation::Scroll`]); the rest is there at once.
    /// `area` is what goes with it, bar included.
    pub fn glide(&self, cx: &mut Paint<'_>, view: Rect, content: i32, area: Rect) {
        let (key, part, to) = (self.key(), thumb(self.horizontal), self.goal(view, content));
        if self.glides { cx.shift(key, Animation::Scroll, part, to, area) } else { cx.put(key, Animation::Scroll, part, to, area) };
    }

    /// As [`ScrollBar::glide`], for a component that tells when its rows scroll
    /// ([`ScrollBar::scrolled`]): on the way their pixels are moved too. `rows` is where they are, clear
    /// of the bar and of headers.
    pub fn glide_rows(&self, cx: &mut Paint<'_>, view: Rect, content: i32, area: Rect, rows: Rect) {
        cx.asks(self.wish(view, content, area, rows));
    }

    fn wish(&self, view: Rect, content: i32, area: Rect, rows: Rect) -> Wish {
        let to = self.goal(view, content);
        Wish { area, rows: Some(Glide { r: rows, across: self.horizontal, most: self.most(view, content) }), shifts: true, from: (!self.glides).then_some(to), ..Wish::new(self.key(), Animation::Scroll, thumb(self.horizontal), to) }
    }

    /// In an event that scrolled: only what comes into view is painted, and the pixels of
    /// the rest are moved. `before` is a copy of the bar from before the event; the others
    /// are as in [`ScrollBar::glide_rows`]. The bar is painted again, and a press that
    /// was showing ends. What the component asks to paint after this call is where it is now.
    ///
    /// The paint says what goes along and what stands still:
    ///
    /// ```
    /// # use uui_core::*;
    /// # struct Lines { bar: ScrollBar, hot: Option<i32> }
    /// # impl Lines {
    /// # fn line(&self, env: &Env, view: Rect, i: i32) -> Rect { let y = view[1] + i * 20 - self.bar.now(env).offset(view, 2000); [view[0], y, view[2] - 16, y + 20] }
    /// # }
    /// impl Widget for Lines {
    /// #   fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent { max }
    ///     fn paint(&self, cx: &mut Paint<'_>) {
    ///         let (view, rows) = (cx.rect, self.line(cx.env, cx.rect, 0));
    ///         let rows = [rows[0], view[1], rows[2], view[3]];
    ///         cx.target.fill(view, 0xFFFFFF);
    ///         self.bar.glide_rows(cx, view, 2000, view, rows);
    ///         cx.in_scroll(|cx| for i in 0..100 {
    ///             cx.common(Common::ListRow, self.line(cx.env, view, i), State::NONE.when(self.hot == Some(i), State::HOT));
    ///         });
    ///         self.bar.paint(cx, view, 2000);
    ///     }
    ///     fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
    ///         let (view, before) = (cx.rect, self.bar);
    ///         let used = self.bar.event(cx.env, view, 2000, event);
    ///         if used == Some(true) {
    ///             // it is not lit where it goes: asked before, it goes along
    ///             if let Some(i) = self.hot.take() {
    ///                 cx.redraw_in([view[0], view[1] + i * 20 - before.now(cx.env).offset(view, 2000), view[2], view[1] + (i + 1) * 20 - before.now(cx.env).offset(view, 2000)]);
    ///             }
    ///             let rows = [view[0], view[1], view[2] - self.bar.thickness(cx.env, view, 2000), view[3]];
    ///             self.bar.scrolled(cx, &before, view, 2000, view, rows);
    ///         }
    ///         used.unwrap_or(false)
    ///     }
    /// }
    /// ```
    pub fn scrolled(&self, cx: &mut EventCx<'_>, before: &ScrollBar, view: Rect, content: i32, area: Rect, rows: Rect) {
        let was = before.now(cx.env).offset(view, content);
        let now = cx.asks(&self.wish(view, content, area, rows)).clamp(0, self.most(view, content));
        cx.scrolled(area, rows, self.along(was - now));
        self.redraw(cx, [None; 2], view, content);
    }

    /// The same for rows that never paint below the bar, as an icon does in a row narrower than it: only the thumb is
    /// painted, where it was and where it is.
    pub fn scrolled_clear(&self, cx: &mut EventCx<'_>, before: &ScrollBar, view: Rect, content: i32, area: Rect, rows: Rect) {
        let was = before.now(cx.env).offset(view, content);
        let now = cx.asks(&self.wish(view, content, area, rows)).clamp(0, self.most(view, content));
        cx.scrolled(area, rows, self.along(was - now));
        // while it glides it was painted last in some other place, and when it did not move all of it may light up; what is held shows
        // that beside the thumb
        let thumbs = if was == now || self.held.is_some() || cx.env.moved(self.key()).is_some() { [None; 2] } else { [Some(was), Some(now)] };
        self.redraw(cx, thumbs, view, content);
    }

    /// The same for a component whose rows do not glide: `was` is how far they were scrolled
    /// before, as [`ScrollBar::offset`] told it then. Its paint only needs [`Paint::in_scroll`]. All
    /// of the bar is painted, for the highlight of a row may go on below it.
    pub fn jumped(&self, cx: &mut EventCx<'_>, was: i32, view: Rect, content: i32, rows: Rect) {
        cx.scrolled(view, rows, self.along(was - self.offset(view, content)));
        self.redraw(cx, [None; 2], view, content);
    }

    const fn along(&self, by: i32) -> (i32, i32) {
        if self.horizontal { (by, 0) } else { (0, by) }
    }

    /// Asks for the paint of the thumb as it is at each of two offsets; `None` is all of the bar.
    fn redraw(&self, cx: &mut EventCx<'_>, at: [Option<i32>; 2], view: Rect, content: i32) {
        let axis = usize::from(!self.horizontal);
        for offset in at {
            let mut r = self.strip(cx.env, view, content);
            if let Some(bar) = offset.and_then(|offset| ScrollBar { offset, behind: 0, ..*self }.bar(cx.env, view, content)) {
                (r[axis], r[axis + 2]) = (bar.thumb.0, bar.thumb.0 + bar.thumb.1);
            }
            if !is_empty(r) {
                cx.redraw_in(r);
            }
        }
    }

    /// The same for a component that places its children where they are now: how far.
    pub fn glide_to(&self, cx: &mut Measure<'_>, view: Rect, content: i32) -> i32 {
        let (key, part, to) = (self.key(), thumb(self.horizontal), self.goal(view, content));
        let now = if self.glides { cx.value(key, Animation::Scroll, part, to) } else { cx.put(key, Animation::Scroll, part, to) };
        now.clamp(0, self.most(view, content))
    }

    /// Scrolls the least needed for `from..to`, in content pixels, to show.
    /// True when it moved.
    pub fn show(&mut self, view: Rect, content: i32, from: i32, to: i32) -> bool {
        let now = self.goal(view, content);
        let page = self.length(view);
        self.offset = if from < now || to - from > page { from } else { now.max(to - page) }.clamp(0, self.most(view, content));
        // what is there, or on its way there, goes on
        self.glides &= self.offset == now;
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
    pub fn strip(&self, env: &Env, view: Rect, content: i32) -> Rect {
        let thick = self.thickness(env, view, content);
        if thick == 0 {
            [0; 4]
        } else if self.horizontal {
            [view[0], view[3] - thick, view[2], view[3]]
        } else {
            [view[2] - thick, view[1], view[2], view[3]]
        }
    }

    /// What of the bar is at a point, other than the thumb.
    fn part_at(&self, env: &Env, view: Rect, content: i32, x: i32, y: i32) -> Option<Held> {
        let bar = self.bar(env, view, content)?;
        let p = if self.horizontal { x } else { y };
        match p {
            _ if !contains(self.strip(env, view, content), x, y) => None,
            _ if p < bar.track.0 => Some(Held::Arrow(ScrollPart::ArrowStart)),
            _ if p >= bar.track.1 => Some(Held::Arrow(ScrollPart::ArrowEnd)),
            _ if p < bar.thumb.0 => Some(Held::Track(true)),
            _ if p >= bar.thumb.0 + bar.thumb.1 => Some(Held::Track(false)),
            _ => None,
        }
    }

    /// How far a step on a part goes.
    fn step(&self, env: &Env, view: Rect, part: Held) -> i32 {
        match part {
            Held::Arrow(ScrollPart::ArrowStart) => -env.px(40),
            Held::Arrow(_) => env.px(40),
            Held::Track(true) => -self.length(view),
            Held::Track(false) => self.length(view),
        }
    }

    /// Where what is held scrolls to next. Nowhere when the pointer left the button, when the thumb came to the pointer
    /// (where it goes counts, for it may still glide there) and at the limit.
    fn next(&self, env: &Env, view: Rect, content: i32, x: i32, y: i32) -> Option<i32> {
        let held = self.held.filter(|h| self.part_at(env, view, content, x, y) == Some(*h))?;
        let now = self.goal(view, content);
        let to = (now + self.step(env, view, held)).clamp(0, self.most(view, content));
        (to != now).then_some(to)
    }

    /// Notes whether the pointer is over the bar, and asks for the paint of the
    /// bar when that changes; while a button or the track is held, it also asks for the
    /// [`Event::Repeat`] that scrolls on. Give it every event, before
    /// [`ScrollBar::event`]; it uses none.
    pub fn follow(&mut self, cx: &mut EventCx<'_>, view: Rect, content: i32, event: Event) {
        let wait = match event {
            Event::Down { x, y, button: Button::Main, .. } if self.now(cx.env).part_at(cx.env, view, content, x, y).is_some() => Some(REPEAT.0),
            Event::Repeat { x, y } => self.next(cx.env, view, content, x, y).map(|_| REPEAT.1),
            // it stopped, and there is something to do again
            Event::Move { x, y } if !self.repeats => self.next(cx.env, view, content, x, y).map(|_| REPEAT.1),
            _ => None,
        };
        self.repeats = wait.is_some() || self.repeats && !matches!(event, Event::Repeat { .. } | Event::Up { .. });
        if let Some(wait) = wait {
            cx.repeat_at(cx.env.clock.wrapping_add(wait));
        }
        let before = self.near || self.grab.is_some();
        let strip = self.strip(cx.env, view, content);
        self.near = match event {
            Event::Move { x, y } | Event::Down { x, y, .. } | Event::Up { x, y, .. } => contains(strip, x, y),
            Event::Leave => false,
            _ => return,
        };
        let held = self.grab.is_some() && !matches!(event, Event::Up { .. });
        // a press on it shows, and its end
        let pressed = matches!(event, Event::Down { .. }) && self.near || matches!(event, Event::Up { .. }) && self.held.is_some();
        if ((self.near || held) != before || pressed) && !is_empty(strip) {
            cx.redraw_in(strip);
        }
    }

    /// Handles the wheel, the page keys and the pointer on the bar; `None`
    /// when the event is not for it. `Some(false)` is a wheel at the limit,
    /// which goes on to the area outside.
    pub fn event(&mut self, env: &Env, view: Rect, content: i32, event: Event) -> Option<bool> {
        // the thumb is where it is seen, and what it moves by counts from where it goes
        let bar = self.now(env).bar(env, view, content)?;
        let (now, page) = (self.goal(view, content), self.length(view));
        let to = match event {
            Event::Wheel(dy) => now + dy,
            Event::Key(Key::PageDown, _) if !self.horizontal => now + page,
            Event::Key(Key::PageUp, _) if !self.horizontal => now - page,
            Event::Down { x, y, button: Button::Main, .. } => {
                if !contains(self.strip(env, view, content), x, y) {
                    return None;
                }
                self.held = self.now(env).part_at(env, view, content, x, y);
                match self.held {
                    Some(part) => now + self.step(env, view, part),
                    None => {
                        self.grab = Some(if self.horizontal { x } else { y } - bar.thumb.0);
                        self.now(env).offset(view, content)
                    }
                }
            }
            Event::Repeat { x, y } => self.next(env, view, content, x, y)?,
            Event::Move { x, y } => {
                let grab = self.grab?;
                let along = if self.horizontal { x } else { y };
                let room = i64::from(bar.track.1 - bar.track.0 - bar.thumb.1).max(1);
                (i64::from(along - grab - bar.track.0) * i64::from(bar.most) / room) as i32
            }
            Event::Up { .. } => {
                let held = self.held.take().is_some();
                return (self.grab.take().is_some() || held).then_some(true);
            }
            _ => return None,
        };
        let to = to.clamp(0, bar.most);
        self.glides = if to == now { self.glides && self.grab.is_none() } else { self.grab.is_none() };
        self.offset = to;
        Some(to != now || !matches!(event, Event::Wheel(_)))
    }

    /// Paints the bar at the end edge of the view, when it is needed, and nothing out of its strip.
    pub fn paint(&self, cx: &mut Paint<'_>, view: Rect, content: i32) {
        let Some(bar) = self.now(cx.env).bar(cx.env, view, content) else { return };
        let thick = cx.size(Size::ScrollBar);
        let horizontal = self.horizontal;
        // most of what a step of the wheel paints is beside it, and then nothing is drawn
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, if horizontal { [view[0], view[3] - thick, view[2], view[3]] } else { [view[2] - thick, view[1], view[2], view[3]] }));
        let place = |from, to| if horizontal { [from, view[3] - thick, to, view[3]] } else { [view[2] - thick, from, view[2], to] };
        let near = cx.state.at_rest().when(self.near || self.grab.is_some() || self.held.is_some(), State::NEAR);
        let mut part = |part, from, to| {
            let pushed = self.grab.is_some() && part == ScrollPart::Thumb;
            cx.part(Part::Scroll { part, vertical: !horizontal }, place(from, to), near.when(pushed, State::PUSHED));
        };
        let (start, end) = if horizontal { (view[0], view[2]) } else { (view[1], view[3]) };
        if let Some(Held::Track(before)) = self.held {
            // the stretch between the button and the thumb is held, and not the other: the same track, each through its own clip
            let (clip, middle, track) = (cx.target.clip(), bar.thumb.0 + bar.thumb.1 / 2, Part::Scroll { part: ScrollPart::Track, vertical: !horizontal });
            for (from, to, pushed) in [(bar.track.0, middle, before), (middle, bar.track.1, !before)] {
                let whole = place(bar.track.0, bar.track.1);
                cx.target.set_clip(intersect(clip, place(from, to)));
                if pushed {
                    // it is there only while it is held: nothing leads to it or away from it
                    cx.part_at_rest(track, whole, near.with(State::PUSHED));
                } else {
                    cx.part(track, whole, near);
                }
            }
            cx.target.set_clip(clip);
            let r = place(bar.thumb.0, bar.thumb.0 + bar.thumb.1);
            cx.part(thumb(horizontal), r, near);
        } else {
            part(ScrollPart::Track, bar.track.0, bar.track.1);
            part(ScrollPart::Thumb, bar.thumb.0, bar.thumb.0 + bar.thumb.1);
        }
        let mut part = |part, from, to| {
            let pushed = self.held == Some(Held::Arrow(part));
            cx.part(Part::Scroll { part, vertical: !horizontal }, place(from, to), near.when(pushed, State::PUSHED));
        };
        if bar.track.0 > start {
            part(ScrollPart::ArrowStart, start, bar.track.0);
            part(ScrollPart::ArrowEnd, bar.track.1, end);
        }
        cx.target.set_clip(old);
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
            let y = r[1] - self.bar.glide_to(cx, r, h);
            cx.place(k, [r[0], y, r[0] + width, y + h]);
        }
    }

    fn paint_over(&self, cx: &mut Paint<'_>) {
        let content = cx.child_rects.first().map_or(0, |c| c[3] - c[1]);
        // the thumb goes along
        self.bar.glide(cx, cx.rect, content, self.bar.strip(cx.env, cx.rect, content));
        self.bar.paint(cx, cx.rect, content);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(child) = cx.child_rect(0) else { return false };
        let content = child[3] - child[1];
        if let Event::Reveal(r) = event {
            // from the start of the content as it will be
            if self.bar.show(cx.rect, content, r[1] - child[1], r[3] - child[1]) {
                cx.rearrange();
            }
            return true;
        }
        self.bar.follow(cx, cx.rect, content, event);
        let used = self.bar.event(cx.env, cx.rect, content, event);
        if used.is_some() {
            cx.rearrange();
            // the thumb may be held now, or not any more
            cx.redraw_in(self.bar.strip(cx.env, cx.rect, content));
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

    fn scrolls(&self) -> bool {
        true
    }
}
