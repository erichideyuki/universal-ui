// SPDX-License-Identifier: MPL-2.0

//! What a list and a tree share of the items that the user carries: the press that becomes a drag, the scroll near an
//! edge, the line where they go, and what a screen reader hears.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::Rows;
use uui_core::*;

use crate::rows::highlight;

/// How far the pointer goes, in logical pixels, before a press carries.
const SLACK: i32 = 4;
/// Between two steps of the scroll near an edge, in milliseconds.
const STEP: u32 = 60;
/// Thickness of the line, in logical pixels.
const LINE: i32 = 2;
/// The number of what a screen reader hears, among the items: after any row, and the same while rows come and go.
const SAID: usize = 1 << 30;

/// A press on something that can be carried.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Carry {
    from: Option<(i32, i32)>,
    moving: bool,
    /// When the next step of the scroll is.
    next: Option<u32>,
}

impl Carry {
    pub fn press(x: i32, y: i32) -> Carry {
        Carry { from: Some((x, y)), ..Carry::default() }
    }

    /// The pointer went to a point; true once it carries.
    pub fn follow(&mut self, cx: &mut EventCx<'_>, x: i32, y: i32) -> bool {
        if let Some((a, b)) = self.from
            && !self.moving
            && (x - a).abs().max((y - b).abs()) >= cx.px(SLACK)
        {
            self.moving = true;
            cx.drop_ink();
        }
        self.moving
    }

    pub fn is_moving(&self) -> bool {
        self.moving
    }

    /// Asks for the next step of the scroll or, where it does not scroll, for the time of something else.
    pub fn wait(&mut self, cx: &mut EventCx<'_>, scrolls: bool, other: Option<u32>) {
        // a pointer that trembles does not put it off
        self.next = scrolls.then(|| self.next.unwrap_or(cx.env.clock.wrapping_add(STEP)));
        if let Some(at) = self.next.or(other) {
            cx.repeat_at(at);
        }
    }

    /// That time has come.
    pub fn step(&mut self) {
        self.next = None;
    }
}

/// A press that ends far from everything was taken away: nothing goes anywhere.
pub(crate) fn is_away(x: i32, y: i32) -> bool {
    x < -(1 << 19) && y < -(1 << 19)
}

/// The keys that carry have Alt, alone.
pub(crate) fn carries(mods: Mods) -> bool {
    mods == Mods { alt: true, ..Mods::default() }
}

/// Where to scroll for something held at `y`: faster nearer the edge and past it.
pub(crate) fn pull(bar: &ScrollBar, rows: &Rows, y: i32) -> Option<i32> {
    let view = rows.view;
    let edge = rows.height.min((view[3] - view[1]) / 4).max(1);
    let into = (y - view[1] - edge).min(0) + (y - view[3] + edge).max(0);
    let now = bar.offset(view, rows.content());
    let by = into.clamp(-edge, edge) * rows.height / (2 * edge) + into.signum();
    let to = (now + by).clamp(0, (rows.content() - (view[3] - view[1])).max(0));
    (to != now).then_some(to)
}

/// The line before row `at`, or after the last one, from `left` to the end of what a row fills.
pub(crate) fn line(env: &Env, rows: &Rows, at: usize, left: i32) -> Rect {
    let last = at >= rows.count;
    let row = rows.rect(if last { rows.count.saturating_sub(1) } else { at });
    let thick = env.px(LINE);
    // it goes along with the rows, so it does not depend on where the view ends: at the ends it is on a row
    let y = match at {
        0 => row[1],
        _ if last => row[3] - thick,
        _ => row[1] - thick / 2,
    };
    [left, y, highlight(env, row)[2], y + thick]
}

pub(crate) fn paint_line(cx: &mut Paint<'_>, r: Rect) {
    let color = cx.color(ColorRole::Accent);
    cx.target.fill(r, color);
}

/// Around what is carried into a row.
pub(crate) fn paint_ring(cx: &mut Paint<'_>, r: Rect) {
    let (color, thick) = (cx.color(ColorRole::Accent), cx.px(LINE));
    shape::stroke_round(cx.target, r, shape::Corners::NONE, thick, color, shape::Smoothing::Hard);
}

/// What to say of the place it went to: `at` is from 0, `others` how many went with it.
pub(crate) fn place(words: &Words, name: &str, others: usize, into: Option<&str>, at: usize) -> String {
    let others = if others > 0 { format!(", {others} {}", words.others) } else { String::new() };
    let into = into.map_or(String::new(), |p| format!("{p}, "));
    format!("{name}{others}: {into}{} {}", words.place, at + 1)
}

/// The item that says it.
pub(crate) fn said(text: &str, r: Rect) -> Option<AccessItem> {
    let access = Access { live: Some(Live::Polite), ..Access::new(Role::Status, text) };
    (!text.is_empty()).then(|| AccessItem { index: SAID, rect: [r[0], r[1], r[0] + 1, r[1] + 1], depth: 0, access })
}

/// Rows of a list that the user carried to another place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovedRows {
    /// Where they were, in order.
    pub rows: Vec<usize>,
    /// Where the first of them is now; the others come after it.
    pub to: usize,
}

impl MovedRows {
    /// Where the first of `rows` goes when they are carried to before row `at`; `None` when they are there.
    pub(crate) fn to(rows: &[usize], at: usize) -> Option<usize> {
        let (first, last) = (*rows.first()?, *rows.last()?);
        let to = at - rows.partition_point(|r| *r < at);
        (to != first || last - first + 1 != rows.len()).then_some(to)
    }

    /// Does the same to what the app keeps of the rows, in the same order.
    pub fn apply<T>(&self, all: &mut Vec<T>) {
        let mut taken = Vec::with_capacity(self.rows.len());
        for row in self.rows.iter().rev() {
            if *row < all.len() {
                taken.push(all.remove(*row));
            }
        }
        let to = self.to.min(all.len());
        all.splice(to..to, taken.into_iter().rev());
    }

    /// Where a row is now.
    pub(crate) fn now(&self, row: usize) -> usize {
        match self.rows.binary_search(&row) {
            Ok(n) => self.to + n,
            Err(before) => row - before + if row - before < self.to { 0 } else { self.rows.len() },
        }
    }
}
