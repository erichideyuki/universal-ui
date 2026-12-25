// SPDX-License-Identifier: MPL-2.0

//! What the three components share: selection, row movement, typed prefix and
//! the frame around the rows.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use uui_controls::items::Rows;
use uui_core::shape::{Brush, Corners, Smoothing, fill_round, inset, is_empty};
use uui_core::*;

/// How many rows can be chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    /// One; the selection follows the focus.
    #[default]
    Single,
    /// Any number: Space toggles, Shift extends, Ctrl with a click toggles.
    Multiple,
}

/// Selected rows (data indexes) and the start of a range (a position).
#[derive(Clone, Debug, Default)]
pub(crate) struct Selection {
    pub mode: SelectionMode,
    pub set: BTreeSet<usize>,
    pub anchor: usize,
}

impl Selection {
    /// Nothing chosen: for other rows, where the old positions mean nothing.
    pub fn clear(&mut self) {
        self.set.clear();
        self.anchor = 0;
    }

    /// Only this row. True when something changed.
    pub fn only(&mut self, i: usize, at: usize) -> bool {
        self.anchor = at;
        if self.set.len() == 1 && self.set.contains(&i) {
            return false;
        }
        self.set.clear();
        self.set.insert(i);
        true
    }

    pub fn toggle(&mut self, i: usize, at: usize) -> bool {
        self.anchor = at;
        if self.mode == SelectionMode::Single {
            return self.only(i, at);
        }
        if !self.set.remove(&i) {
            self.set.insert(i);
        }
        true
    }

    /// Everything from the anchor to the position `at`; `data` maps positions
    /// to rows.
    pub fn extend(&mut self, at: usize, data: impl Fn(usize) -> usize) -> bool {
        if self.mode == SelectionMode::Single {
            return self.only(data(at), at);
        }
        let new: BTreeSet<usize> = (self.anchor.min(at)..=self.anchor.max(at)).map(data).collect();
        let changed = new != self.set;
        self.set = new;
        changed
    }

    /// What a press with these modifiers does.
    pub fn press(&mut self, at: usize, mods: Mods, data: impl Fn(usize) -> usize) -> bool {
        match () {
            () if mods.shift => self.extend(at, data),
            () if mods.ctrl || mods.meta => self.toggle(data(at), at),
            () => self.only(data(at), at),
        }
    }

    /// What moving the focus to `at` with the keyboard does.
    pub fn moved(&mut self, at: usize, mods: Mods, data: impl Fn(usize) -> usize) -> bool {
        match self.mode {
            SelectionMode::Single => self.only(data(at), at),
            SelectionMode::Multiple if mods.shift => self.extend(at, data),
            SelectionMode::Multiple => {
                self.anchor = at;
                false
            }
        }
    }
}

/// The position a movement key leads to, among `n` rows.
pub(crate) fn target(key: Key, from: Option<usize>, n: usize, page: usize) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let last = n - 1;
    Some(match (key, from) {
        (Key::Home, _) => 0,
        (Key::End, _) => last,
        (Key::Up | Key::Down | Key::PageUp | Key::PageDown, None) => 0,
        (Key::Up, Some(i)) => i.saturating_sub(1),
        (Key::Down, Some(i)) => (i + 1).min(last),
        (Key::PageUp, Some(i)) => i.saturating_sub(page),
        (Key::PageDown, Some(i)) => (i + page).min(last),
        _ => return None,
    })
}

/// Space the frame takes on each side.
pub(crate) fn border(env: &Env, framed: bool) -> i32 {
    if !framed {
        return 0;
    }
    match env.style.list_line() {
        Some(0) => 0,
        Some(line) => env.stroke(line),
        None => env.stroke(env.style.metric(Metric::FieldInset).unwrap_or(1).max(1)),
    }
}

/// Paints the frame and the view background; returns the inside. Without a
/// frame what is behind shows.
pub(crate) fn paint_frame(cx: &mut Paint<'_>, framed: bool) -> Rect {
    let r = cx.rect;
    if !framed {
        return r;
    }
    let thick = border(cx.env, framed);
    let st = cx.state.without(State::HOT.with(State::PUSHED));
    let inner = inset(r, thick);
    // a theme with a frame of lists has the background of the rows in it
    if !cx.try_part(Part::Common(Common::ListFrame), r, st) {
        // the theme rounds its frame; the view stays off the corners
        let view = cx.color(ColorRole::View);
        let corners = Corners::all(cx.px(cx.env.style.corner(cx.env.style.list_corner()))).inner(thick);
        // the view covers the middle: the frame is painted only around it, or most pixels would be painted twice
        let (clip, middle) = (cx.target.clip(), inset(inner, corners.tl));
        if is_empty(middle) {
            cx.common(Common::ListFrame, r, st);
        } else {
            for side in beside(clip, middle).into_iter().filter(|s| !is_empty(*s)) {
                cx.target.set_clip(side);
                cx.common(Common::ListFrame, r, st);
            }
            cx.target.set_clip(clip);
        }
        fill_round(cx.target, inner, corners, Brush::Solid(view), Smoothing::Smooth);
    }
    inner
}

/// The clips that keep rows, headers and bars off the round corners of the
/// frame, whose inside is `inner`.
pub(crate) fn frame_clips(cx: &Paint<'_>, framed: bool, inner: Rect) -> Vec<Rect> {
    let env = &*cx.env;
    let radius = if framed { env.px(env.style.corner(env.style.list_corner())) } else { 0 };
    let (clip, middle) = (cx.target.clip(), inset(inner, radius));
    // there is no corner, or none is painted now
    if radius <= 0 || clip[1] >= middle[1] && clip[3] <= middle[3] || clip[0] >= middle[0] && clip[2] <= middle[2] {
        return if is_empty(inner) { Vec::new() } else { alloc::vec![inner] };
    }
    corner_clips(inner, Corners::all(radius).inner(border(env, framed)), false)
}

/// The part of a row its theme fills.
pub(crate) fn highlight(env: &Env, row: Rect) -> Rect {
    let side = env.size(Size::ListInset);
    [row[0] + side, row[1], row[2] - side, row[3]]
}

/// Space before the first row and after the last one of a framed component: a
/// highlight that is off the sides of the frame is off its top too (half as
/// much, our choice).
pub(crate) fn row_pad(env: &Env, framed: bool) -> i32 {
    if framed { env.size(Size::ListInset) / 2 } else { 0 }
}

/// Colour of the secondary text of a row: dim, unless the state gives the label
/// a colour of its own, which is then the one that can be read there.
pub(crate) fn dim(cx: &Paint<'_>, st: State) -> Rgb {
    let label = cx.label(Common::ListRow, st);
    if label == cx.label(Common::ListRow, st.only(State::ACTIVE)) {
        let own = if st.has(State::SELECTED) { cx.env.style.selected_dim() } else { None };
        own.unwrap_or_else(|| cx.color(ColorRole::TextDim))
    } else {
        label
    }
}

/// What a row shows of the selection: chosen, and with the focus.
pub(crate) type Mark = (bool, bool);

/// The rows whose marks can be seen: those in view and the next one, which
/// takes away the separator before it.
fn seen(rows: &Rows) -> core::ops::Range<usize> {
    let shown = rows.shown();
    shown.start..(shown.end + 1).min(rows.count)
}

/// The marks of the rows in view, for [`changed`].
pub(crate) fn marks(rows: &Rows, mark: impl Fn(usize) -> Mark) -> Vec<Mark> {
    seen(rows).map(mark).collect()
}

/// `bar` scrolled the rows from where they were, `rows` with the bar `before`: they go along, and none is lit until
/// the pointer is told again. `clear` says that no row paints below the bar.
pub(crate) fn scrolled(cx: &mut EventCx<'_>, bar: &ScrollBar, before: &ScrollBar, rows: &Rows, hot: &mut Option<usize>, clear: bool) {
    hover(cx, rows, hot, None, false, clear);
    let scrolled = if clear { ScrollBar::scrolled_clear } else { ScrollBar::scrolled };
    scrolled(bar, cx, before, rows.view, rows.content(), rows.view, rows.area());
}

/// A row that starts to paint `from` its start has room for two icons and a few letters: nothing of it goes past its end.
pub(crate) fn is_clear(env: &Env, row: Rect, from: i32) -> bool {
    from + env.size(Size::Gap) + 2 * (env.size(Size::Icon) + env.size(Size::RowPad)) + env.px(40) <= highlight(env, row)[2] - row[0]
}

/// Asks for the paint of a row, and of the bar beside it unless no row paints below it.
pub(crate) fn redraw_row(cx: &mut EventCx<'_>, rows: &Rows, i: usize, clear: bool) {
    let r = rows.rect(i);
    cx.redraw_in([r[0], r[1], if clear { r[2] } else { rows.view[2] }, r[3]]);
}

/// Asks for the paint of the rows whose marks changed, where they are `now`.
pub(crate) fn changed(cx: &mut EventCx<'_>, before: &Rows, old: &[Mark], now: &Rows, mark: impl Fn(usize) -> Mark, clear: bool) {
    seen(before).zip(old).filter(|(i, old)| mark(*i) != **old).for_each(|(i, _)| redraw_row(cx, now, i, clear));
}

/// The pointer is over another row, or over none. Nothing is painted for it where the theme shows no
/// difference; `lines` when the lines between the rows change with it.
pub(crate) fn hover(cx: &mut EventCx<'_>, rows: &Rows, hot: &mut Option<usize>, now: Option<usize>, lines: bool, clear: bool) {
    let now = now.filter(|_| lines || cx.env.style.lights_rows());
    let old = core::mem::replace(hot, now);
    if old != now {
        old.into_iter().chain(now).filter(|i| *i < rows.count).for_each(|i| redraw_row(cx, rows, i, clear));
    }
}

/// State of a row from the state of the component.
pub(crate) fn row_state(cx: &Paint<'_>, selected: bool, hot: bool, focus: bool, enabled: bool) -> State {
    let widget = cx.state;
    widget
        .only(State::ACTIVE.with(State::DISABLED).with(State::NESTED))
        .when(selected, State::SELECTED)
        .when(selected && cx.focused && widget.has(State::ACTIVE) && !widget.has(State::DISABLED), State::EMPHASIZED)
        .when(hot && !widget.has(State::DISABLED), State::HOT)
        .when(focus && widget.has(State::FOCUSED), State::FOCUSED)
        .when(!enabled, State::DISABLED)
}
