// SPDX-License-Identifier: MPL-2.0

//! Status bar: fields of text along the bottom of a window (WAI-ARIA "status"
//! role), and what the app puts after them.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_core::*;

use crate::kept::lined;

/// A field of the bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusField {
    /// Text.
    pub text: String,
    /// Width in logical pixels; the fields without one share what is left, or are as wide as their texts in a bar with
    /// something else in it.
    pub width: Option<i32>,
}

/// What the lines that themes draw around the bar keep, in logical pixels.
const EDGE: i32 = 3;
/// Between several children, in logical pixels.
const APART: i32 = 8;

/// A status bar. It emits nothing.
///
/// It is a container too: what is added to it comes after the fields, and has the room that is left. One child takes all of
/// it, such as a row of the app; several go one after the other. The bar gets higher when they need it. For one with no fields
/// there is [`StatusBar::default`].
///
/// Only the fields are told when they change, unless it is [`StatusBar::quiet`]: a text of the app beside them is read, and is
/// silent.
#[derive(Clone, Debug, Default)]
pub struct StatusBar {
    fields: Vec<StatusField>,
    grip: bool,
    quiet: bool,
    /// It was arranged with something in it.
    holds: Cell<bool>,
}

impl StatusBar {
    /// A bar with one field.
    pub fn new(text: &str) -> StatusBar {
        StatusBar::default().field(text, None)
    }

    /// Adds a field at the end.
    pub fn field(mut self, text: &str, width: Option<i32>) -> StatusBar {
        self.fields.push(StatusField { text: text.into(), width });
        self
    }

    /// Shows the size grip in the corner.
    pub fn grip(mut self) -> StatusBar {
        self.grip = true;
        self
    }

    /// Its fields are read by assistive technology, but not told when they change: for what changes all the time, such as the
    /// page and the words of a text being written.
    pub fn quiet(mut self) -> StatusBar {
        self.quiet = true;
        self
    }

    /// The fields.
    pub fn fields(&self) -> &[StatusField] {
        &self.fields
    }

    /// Changes the text of a field.
    pub fn set_text(&mut self, i: usize, text: &str) {
        if let Some(f) = self.fields.get_mut(i) {
            f.text = text.into();
        }
    }

    /// Height of the bar for its texts.
    fn height(env: &Env) -> i32 {
        lined(env, Size::StatusBar, TextRole::Small)
    }

    fn own_width(env: &mut Env, f: &StatusField) -> i32 {
        match f.width {
            Some(w) => env.px(w),
            None => env.width(TextRole::Small, &f.text) + 2 * env.size(Size::Gap),
        }
    }

    /// Where the grip starts. It is square, and stays in its corner when the bar is higher for what it holds.
    fn end(&self, env: &Env, r: Rect) -> i32 {
        let high = r[3] - r[1];
        let grip = if self.holds.get() { high.min(StatusBar::height(env)) } else { high };
        if self.grip { r[2] - grip } else { r[2] }
    }

    fn rects(&self, env: &mut Env, r: Rect) -> Vec<Rect> {
        let (end, holds) = (self.end(env, r), self.holds.get());
        let fixed: i32 = self.fields.iter().filter_map(|f| f.width).map(|w| env.px(w)).sum();
        let mut free = (end - r[0] - fixed).max(0);
        let mut shares = self.fields.iter().filter(|f| f.width.is_none()).count() as i32;
        let mut x = r[0];
        self.fields
            .iter()
            .map(|f| {
                let w = if holds || f.width.is_some() {
                    StatusBar::own_width(env, f)
                } else {
                    let share = free / shares;
                    free -= share;
                    shares -= 1;
                    share
                };
                x += w;
                [(x - w).min(end), r[1], x.min(end), r[3]]
            })
            .collect()
    }

    /// The texts of the fields, as they are told.
    fn told(&self) -> String {
        let mut text = String::new();
        for f in self.fields.iter().filter(|f| !f.text.is_empty()) {
            if !text.is_empty() {
                text.push_str(", ");
            }
            text.push_str(&f.text);
        }
        text
    }

    fn live(&self) -> Option<Live> {
        (!self.quiet).then_some(Live::Polite)
    }

    fn row() -> Flex {
        Flex::row().gap(APART)
    }
}

impl Widget for StatusBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let mut h = StatusBar::height(cx.env);
        let mut w = self.fields.iter().map(|f| StatusBar::own_width(cx.env, f)).sum::<i32>() + if self.grip { h } else { 0 };
        if cx.kids().next().is_some() {
            let edges = 2 * cx.px(EDGE);
            let room = ((max.0 - w - edges).max(0), if max.1 < UNBOUNDED { (max.1 - edges).max(0) } else { UNBOUNDED });
            let inside = StatusBar::row().measure(cx, room);
            (w, h) = (w + inside.0 + edges, h.max(inside.1 + edges));
        }
        (w.min(max.0), h.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let mut kids = cx.kids();
        let (first, more) = (kids.next(), kids.next().is_some());
        self.holds.set(first.is_some());
        let Some(first) = first else { return };
        let start = self.rects(cx.env, r).last().map_or(r[0], |q| q[2]);
        let edge = cx.px(EDGE);
        let end = (self.end(cx.env, r) - edge).max(start);
        let room = [(start + edge).min(end), r[1] + edge, end, (r[3] - edge).max(r[1] + edge)];
        if more {
            StatusBar::row().arrange(cx, room);
        } else {
            cx.place(first, room);
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, state) = (cx.rect, cx.state.at_rest());
        cx.common(Common::StatusBar, r, state);
        let (gap, line, short) = (cx.size(Size::Gap), cx.env.stroke(1), cx.px(EDGE));
        for (i, (f, q)) in self.fields.iter().zip(self.rects(cx.env, r)).enumerate() {
            if i > 0 {
                cx.common(Common::Divider, [q[0], q[1] + short, q[0] + line, q[3] - short], state);
            }
            cx.label_text(TextRole::Small, Common::StatusBar, state, &f.text, [q[0] + gap, q[1], q[2] - gap / 2, q[3]], Align::Start);
        }
        if self.grip {
            let from = self.end(cx.env, r);
            cx.part(Part::SizeGrip, [from, r[3] - (r[2] - from), r[2], r[3]], state);
        }
    }

    /// The texts of the boxes in it have the colour of its own.
    fn inherit(&self, env: &Env, _: State, from: Inherited) -> Inherited {
        Inherited { text: Some(env.label(Part::Common(Common::StatusBar), State::NONE)), ..from }
    }

    fn access(&self) -> Access {
        if self.holds.get() {
            // what is told at each change is the item with the fields, and not all that is in the bar
            return Access::new(Role::Status, "");
        }
        Access { live: self.live(), ..Access::new(Role::Status, &self.told()) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let text = if self.holds.get() { self.told() } else { String::new() };
        if text.is_empty() {
            return Vec::new();
        }
        let end = self.rects(env, r).last().map_or(r[0], |q| q[2]);
        let access = Access { live: self.live(), ..Access::new(Role::Text, &text) };
        alloc::vec![AccessItem { index: 0, rect: [r[0], r[1], end, r[3]], depth: 0, access }]
    }
}
