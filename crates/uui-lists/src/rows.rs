// SPDX-License-Identifier: MPL-2.0

//! What the three components share: selection, row movement, typed prefix and
//! the frame around the rows.

use alloc::collections::BTreeSet;

use uui_core::shape::{Brush, Corners, Smoothing, fill_round, inset};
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
    if framed { env.style.metric(Metric::FieldInset).unwrap_or(1).max(1) } else { 0 }
}

/// Corner of the view inside a frame: wide enough for the frames of the themes
/// we have (our choice).
const CORNER: i32 = 5;

/// Paints the frame and the view background; returns the inside.
pub(crate) fn paint_frame(cx: &mut Paint<'_>, framed: bool) -> Rect {
    let r = cx.rect;
    let inner = inset(r, border(cx.env, framed));
    if framed {
        let st = cx.state.without(State::HOT.with(State::PUSHED));
        cx.common(Common::Field { kind: FieldKind::Outlined, notch: None }, r, st);
    }
    // the theme rounds its frame; the view stays off the corners
    let view = cx.color(ColorRole::View);
    let corners = if framed { Corners::all(CORNER) } else { Corners::NONE };
    fill_round(cx.target, inner, corners, Brush::Solid(view), Smoothing::Smooth);
    inner
}

/// State of a row from the state of the component.
pub(crate) fn row_state(widget: State, selected: bool, hot: bool, focus: bool, enabled: bool) -> State {
    widget
        .only(State::ACTIVE.with(State::DISABLED))
        .when(selected, State::SELECTED)
        .when(hot && !widget.has(State::DISABLED), State::HOT)
        .when(focus && widget.has(State::FOCUSED), State::FOCUSED)
        .when(!enabled, State::DISABLED)
}
