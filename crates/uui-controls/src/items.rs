// SPDX-License-Identifier: MPL-2.0

//! Behaviour shared by the components that paint their own items or rows:
//! what the pointer does to them, moving among them, finding one by typing,
//! and where rows of one height are.

use alloc::string::String;
use core::ops::Range;

use uui_core::shape::{contains, inset, intersect, is_empty};
use uui_core::{Animation, Button, Common, Env, Event, EventCx, Key, ONE, Paint, Part, Rect, ScrollBar, State, part_of};

/// What a button-like component makes of an event: `Some(true)` activate,
/// `Some(false)` the event is used but nothing happens yet, `None` not for it.
/// The tree has it painted for the press, and for what it tells when it is activated.
pub fn press(event: Event) -> Option<bool> {
    Some(match event {
        Event::Down { button: Button::Main, .. } => false,
        Event::Up { inside, .. } => inside,
        // there is no key-up event, so Space acts on the way down like Enter
        Event::Key(Key::Enter | Key::Space, m) if !(m.ctrl || m.alt || m.meta) => true,
        Event::Item(_) => true,
        _ => return None,
    })
}

/// Hot and pressed item; `T` tells the items apart.
#[derive(Clone, Copy, Debug)]
pub struct Track<T = usize> {
    /// The item under the pointer.
    pub hot: Option<T>,
    /// The item the main button went down on.
    pub pressed: Option<T>,
}

impl<T> Default for Track<T> {
    fn default() -> Track<T> {
        Track { hot: None, pressed: None }
    }
}

/// What the pointer did to the items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer<T = usize> {
    /// The main button went down on an item.
    Down(T),
    /// Pressed and released on the same item.
    Activate(T),
    /// Used, nothing to do.
    Used,
    /// Not about an item.
    Pass,
}

impl<T: Copy + PartialEq> Track<T> {
    /// Follows the pointer; `at` tells the item under a point. `None` when the
    /// event is not of the pointer, or is of another button. The whole
    /// component is painted again; [`Track::follow`] is cheaper.
    pub fn pointer(&mut self, cx: &mut EventCx<'_>, event: Event, at: impl Fn(i32, i32) -> Option<T>) -> Option<Pointer<T>> {
        self.track(cx, event, at, |cx, _| cx.redraw())
    }

    /// The same, but only the items involved are painted again; `rect` tells
    /// where an item is.
    pub fn follow(&mut self, cx: &mut EventCx<'_>, event: Event, at: impl Fn(i32, i32) -> Option<T>, rect: impl Fn(T) -> Rect) -> Option<Pointer<T>> {
        self.track(cx, event, at, |cx, item| {
            // the focus is around the item, and its shape may change with the press
            let ring = if cx.shows_focus { cx.spill() } else { 0 };
            cx.redraw_in(inset(rect(item), -ring));
        })
    }

    fn track(&mut self, cx: &mut EventCx<'_>, event: Event, at: impl Fn(i32, i32) -> Option<T>, redraw: impl Fn(&mut EventCx<'_>, T)) -> Option<Pointer<T>> {
        let before = *self;
        let what = match event {
            Event::Down { x, y, button: Button::Main, .. } => {
                self.hot = at(x, y);
                self.pressed = self.hot;
                // also when it was the hot one: a new press is shown on it
                self.pressed.map_or(Pointer::Pass, Pointer::Down)
            }
            Event::Move { x, y } => {
                self.hot = at(x, y);
                if self.hot.is_some() || self.pressed.is_some() { Pointer::Used } else { Pointer::Pass }
            }
            Event::Leave => {
                self.hot = None;
                Pointer::Used
            }
            Event::Up { x, y, .. } => {
                let over = at(x, y);
                // during the press it was told of moves that it is told no more: what it was over last may not be under the pointer
                self.hot = self.hot.filter(|_| self.hot == over);
                match self.pressed.take() {
                    Some(i) if over == Some(i) => Pointer::Activate(i),
                    Some(_) => Pointer::Used,
                    None => Pointer::Pass,
                }
            }
            _ => return None,
        };
        if before.hot != self.hot {
            before.hot.into_iter().chain(self.hot).for_each(|i| redraw(cx, i));
        }
        if before.pressed != self.pressed || matches!(what, Pointer::Down(_)) {
            before.pressed.into_iter().chain(self.pressed).for_each(|i| redraw(cx, i));
        }
        Some(what)
    }

    /// The pointer state of an item added to `base`, for a component whose own
    /// state is `whole`: hot, pushed and focused belong to one item.
    pub fn state(&self, whole: State, base: State, item: T) -> State {
        let over = self.hot == Some(item) && !whole.has(State::DISABLED);
        base.when(over && whole.has(State::HOT), State::HOT).when(over && self.pressed == Some(item), State::PUSHED)
    }
}

/// The item under a point, from one rectangle per item.
pub fn among(rects: &[Rect]) -> impl Fn(i32, i32) -> Option<usize> + '_ {
    |x, y| rects.iter().position(|r| contains(*r, x, y))
}

/// The next of `n` items that can be reached from `from`, going round. `None`
/// as start gives the first (forward) or the last one.
pub fn step(n: usize, from: Option<usize>, forward: bool, can: impl Fn(usize) -> bool) -> Option<usize> {
    (1..=n)
        .map(|k| match (from, forward) {
            (Some(i), true) => (i + k) % n,
            (Some(i), false) => (i + n * 2 - k) % n,
            (None, true) => k - 1,
            (None, false) => n - k,
        })
        .find(|i| can(*i))
}

/// Where a key takes the current item: the two arrows along the component, Home
/// and End. `None` when the key is another one or nothing can be reached.
pub fn key_step(key: Key, back: Key, forward: Key, n: usize, from: Option<usize>, can: impl Fn(usize) -> bool) -> Option<usize> {
    match key {
        k if k == back => step(n, from, false, can),
        k if k == forward => step(n, from, true, can),
        Key::Home => step(n, None, true, can),
        Key::End => step(n, None, false, can),
        _ => None,
    }
}

/// True when the label starts with the typed text, ignoring case.
pub fn starts_with(label: &str, typed: &str) -> bool {
    let mut l = label.chars().flat_map(char::to_lowercase);
    typed.chars().flat_map(char::to_lowercase).all(|c| l.next() == Some(c))
}

/// Pause that ends a typed prefix, in milliseconds.
const TYPE_PAUSE: u32 = 1000;

/// Typed prefix, forgotten after a pause.
#[derive(Clone, Debug, Default)]
pub struct Typed {
    text: String,
    at: u32,
}

impl Typed {
    /// The item, of `n`, whose label starts with what was typed, searching from
    /// `from` and going round. An item without a label is skipped. A space
    /// does not begin a prefix: it is the key that activates.
    pub fn find<'a>(&mut self, clock: u32, c: char, from: Option<usize>, n: usize, label: impl Fn(usize) -> Option<&'a str>) -> Option<usize> {
        if clock.wrapping_sub(self.at) > TYPE_PAUSE {
            self.text.clear();
        }
        if c == ' ' && self.text.is_empty() {
            return None;
        }
        self.at = clock;
        self.text.push(c);
        // a single letter moves on; a longer prefix may stay where it is
        let start = from.map_or(0, |f| f + usize::from(self.text.chars().count() == 1));
        (0..n).map(|k| (start + k) % n).find(|i| label(*i).is_some_and(|l| starts_with(l, &self.text)))
    }
}

/// Rows that are being uncovered below another one, or covered again.
#[derive(Clone, Copy, Debug)]
pub struct Fold {
    /// The first of them.
    pub first: usize,
    /// How many.
    pub count: usize,
    /// They come.
    pub open: bool,
}

impl Fold {
    const KEY: u8 = 220;
    const PART: Part = Part::Common(Common::TreeToggle);

    /// Starts it, in `area`: what is from the first of them down, or all when the rows above are in other places too.
    /// `row` is that of the arrow, or all that is painted meanwhile when more than these changes, as a scroll bar
    /// does. One that was on its way, with the same rows, goes back from where it is.
    pub fn begin(self, cx: &mut EventCx<'_>, before: Option<Fold>, row: Rect, area: Rect) {
        let from = before.filter(|b| (b.first, b.count, b.open) == (self.first, self.count, !self.open)).map(|b| b.share(cx.env));
        cx.begin(Fold::KEY + 1, Animation::Expand, Fold::PART, self.open, from, row);
        cx.begin(Fold::KEY, Animation::Expand, Fold::PART, self.open, from, area);
        cx.shifted(area);
    }

    /// Keeps it going: in the paint of the component, before its rows.
    pub fn step(self, cx: &mut Paint<'_>, row: Rect, area: Rect) {
        // the arrow turns, and the rest of its row stays
        cx.share(Fold::KEY + 1, Animation::Expand, Fold::PART, self.open, row);
        cx.shift(Fold::KEY, Animation::Expand, Fold::PART, if self.open { ONE } else { 0 }, area);
    }

    /// How much of it there is, 0 to [`ONE`].
    pub fn share(self, env: &Env) -> i32 {
        env.moved(Fold::KEY).unwrap_or(if self.open { ONE } else { 0 }).clamp(0, ONE)
    }

    /// It is not where it will stay.
    pub fn moves(self, env: &Env) -> bool {
        self.share(env) != if self.open { ONE } else { 0 }
    }

    /// The height that is seen of rows `whole` high, in a view of `room`: of what is
    /// higher than the view only as much as fits in it counts.
    pub fn shown(self, env: &Env, whole: i32, room: i32) -> i32 {
        match self.share(env) {
            ONE => whole,
            share => part_of(whole.min(room.max(0)), share),
        }
    }
}

/// Rows of one height in a view that scrolls. Only the rows in view are ever
/// visited.
#[derive(Clone, Copy, Debug)]
pub struct Rows {
    /// The view, scroll bar included.
    pub view: Rect,
    /// Height of a row.
    pub height: i32,
    /// Number of rows.
    pub count: usize,
    /// Space before the first row and after the last one.
    pub pad: i32,
    offset: i32,
    /// Where it goes, when it glides.
    goal: i32,
    /// The rows from this one on are this much lower: a branch opens or closes above
    /// them.
    gap: (usize, i32),
    glides: bool,
    bar: i32,
    /// How far around a row its theme or its letters may paint.
    reach: i32,
}

impl Rows {
    /// The rows as they are seen now, while `bar` glides to where it was scrolled.
    pub fn new(env: &Env, bar: &ScrollBar, view: Rect, height: i32, count: usize, pad: i32) -> Rows {
        Rows::with_gap(env, bar, view, height, count, pad, (0, 0))
    }

    /// The same with room above a row, `gap.1` high, or, when that is negative, with the row and
    /// those after it over the ones before: a branch on its way.
    pub fn with_gap(env: &Env, bar: &ScrollBar, view: Rect, height: i32, count: usize, pad: i32, gap: (usize, i32)) -> Rows {
        let mut rows = Rows { view, height: height.max(1), count, pad, offset: 0, goal: 0, gap, glides: false, bar: 0, reach: env.px(2) };
        rows.offset = bar.now(env).offset(view, rows.content_now());
        rows.goal = bar.offset(view, rows.content());
        rows.glides = bar.now(env).offset(view, rows.content()) != rows.goal;
        rows.bar = bar.thickness(env, view, rows.content());
        rows
    }

    /// The rows where they come to rest.
    pub fn at_rest(self) -> Rows {
        Rows { offset: self.goal, gap: (0, 0), glides: false, ..self }
    }

    /// They are on their way: what is under the pointer is not to be marked.
    pub fn moves(&self) -> bool {
        self.offset != self.goal || self.gap.1 != 0
    }

    /// They glide to where they were scrolled: none is lit until they are there, and then the tree tells
    /// where the pointer is.
    pub fn glides(&self) -> bool {
        self.glides
    }

    /// Length of the content, for the scroll bar.
    pub fn content(&self) -> i32 {
        self.count as i32 * self.height + 2 * self.pad
    }

    /// The same with the gap.
    pub fn content_now(&self) -> i32 {
        self.content() + self.gap.1
    }

    /// Rectangle of row `i`, from side to side of the view and clear of the
    /// scroll bar. It may be out of view.
    pub fn rect(&self, i: usize) -> Rect {
        let y = self.view[1] + self.pad + i as i32 * self.height - self.offset + if i >= self.gap.0 { self.gap.1 } else { 0 };
        [self.view[0], y, self.view[2] - self.bar, y + self.height]
    }

    /// Where the rows are seen: the view, clear of the scroll bar.
    pub fn area(&self) -> Rect {
        [self.view[0], self.view[1], self.view[2] - self.bar, self.view[3]]
    }

    /// The rows that touch the view.
    pub fn shown(&self) -> Range<usize> {
        self.between(self.view[1], self.view[3])
    }

    /// The rows to paint when only `clip` is painted (see `Target::clip`).
    pub fn painted(&self, clip: Rect) -> Range<usize> {
        let clip = intersect(clip, self.view);
        if is_empty(clip) {
            return 0..0;
        }
        // also those out of the view that reach into it: what a row shows does not depend on
        // where the view ends, or its pixels could not be moved
        self.between(clip[1] - self.reach, clip[3] + self.reach)
    }

    fn between(&self, top: i32, bottom: i32) -> Range<usize> {
        let span = |start: i32| {
            let first = (top - start).max(0) / self.height;
            let end = ((bottom - start).max(0) + self.height - 1) / self.height;
            (first as usize).min(self.count)..(end as usize).min(self.count)
        };
        let start = self.view[1] + self.pad - self.offset;
        let all = span(start);
        if self.gap.1 == 0 {
            return all;
        }
        // those before the gap, and those after it
        let (low, high) = (span(start + self.gap.1), self.gap.0.min(self.count));
        let (first, end) = (all.start.min(low.start.max(high)), all.end.min(high).max(low.end));
        first..end.max(first)
    }

    /// True when these are the same rows at the same places, or on the way to them.
    pub fn same_place(&self, other: &Rows) -> bool {
        self.at_rest().rect(0) == other.at_rest().rect(0) && self.height == other.height
    }

    /// The row under a point.
    pub fn at(&self, x: i32, y: i32) -> Option<usize> {
        if !contains(self.view, x, y) {
            return None;
        }
        // those after a gap are over the ones before
        self.between(y, y + 1).rev().find(|i| contains(self.rect(*i), x, y))
    }

    /// Scrolls `bar` the least needed to show row `i`; these rows stay as they
    /// were.
    pub fn reveal(&self, bar: &mut ScrollBar, i: usize) {
        let top = i as i32 * self.height;
        bar.show(self.view, self.content(), top, top + self.height + 2 * self.pad);
    }

    /// Rows a page key moves by.
    pub fn page(&self) -> usize {
        ((self.view[3] - self.view[1] - 2 * self.pad) / self.height - 1).max(1) as usize
    }
}
