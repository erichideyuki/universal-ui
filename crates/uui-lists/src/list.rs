// SPDX-License-Identifier: MPL-2.0

//! A list of rows with an optional icon and up to three lines.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Rows, Typed};
use uui_controls::{ListItem, draw_icon};
use uui_core::shape::{inset, intersect};
use uui_core::*;

use crate::rows::{frame_clips, Mark, Selection, SelectionMode, border, changed, dim, highlight, hover, is_clear, marks, paint_frame, redraw_row, row_pad, row_state, scrolled, target};

/// A virtualized list. Emits `Select(i)` when the selection changes (read all
/// of it with [`List::selection`]) and `Click` when a row is activated by
/// Enter or a double click.
#[derive(Clone, Debug)]
pub struct List {
    items: Vec<ListItem>,
    /// Lines of the tallest row, 1 to 3: every row has its height.
    lines: i32,
    /// Some row has an icon, so every label leaves room for one.
    icons: bool,
    selection: Selection,
    active: Option<usize>,
    hot: Option<usize>,
    bar: ScrollBar,
    typed: Typed,
    visible: usize,
    framed: bool,
    separators: bool,
    name: String,
}

/// Width a list asks for when nothing limits it, in logical pixels (our choice).
const WIDTH: i32 = 240;

impl List {
    /// A single-selection list.
    pub fn new<T: Into<ListItem>>(items: impl IntoIterator<Item = T>) -> List {
        let mut list = List {
            items: Vec::new(),
            lines: 1,
            icons: false,
            selection: Selection::default(),
            active: None,
            hot: None,
            bar: ScrollBar::default(),
            typed: Typed::default(),
            visible: 8,
            framed: true,
            separators: false,
            name: String::new(),
        };
        list.set_items(items);
        list
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> List {
        self.name = name.into();
        self
    }

    /// Single or multiple selection.
    pub fn mode(mut self, mode: SelectionMode) -> List {
        self.selection.mode = mode;
        self
    }

    /// Selects a row from the start.
    pub fn selected(mut self, i: usize) -> List {
        self.select(&[i]);
        self
    }

    /// Rows in the height it asks for (8 by default).
    pub fn visible_rows(mut self, rows: usize) -> List {
        self.visible = rows.max(1);
        self
    }

    /// Without the border around the rows and without a background: what is
    /// behind shows.
    pub fn frameless(mut self) -> List {
        self.framed = false;
        self
    }

    /// A line between the rows, from the start of the text. It is left out
    /// beside a selected row and beside the one under the pointer.
    pub fn separators(mut self) -> List {
        self.separators = true;
        self
    }

    /// Replaces the rows; the selection is cleared.
    pub fn set_items<T: Into<ListItem>>(&mut self, items: impl IntoIterator<Item = T>) {
        self.items = items.into_iter().map(Into::into).collect();
        self.lines = self.items.iter().map(|i| if i.tertiary.is_some() { 3 } else { 1 + i32::from(i.secondary.is_some()) }).max().unwrap_or(1);
        self.icons = self.items.iter().any(|i| i.icon.is_some());
        self.selection.clear();
        (self.active, self.hot) = (None, None);
        self.bar.scroll_to(0);
    }

    /// The rows.
    pub fn items(&self) -> &[ListItem] {
        &self.items
    }

    /// Selected rows.
    pub fn selection(&self) -> &BTreeSet<usize> {
        &self.selection.set
    }

    /// Replaces the selection; indexes out of range are ignored.
    pub fn select(&mut self, rows: &[usize]) {
        self.selection.set = rows.iter().copied().filter(|i| *i < self.items.len()).collect();
        if self.selection.mode == SelectionMode::Single {
            self.selection.set = self.selection.set.iter().copied().take(1).collect();
        }
        self.active = self.selection.set.iter().next().copied();
        self.selection.anchor = self.active.unwrap_or(0);
    }

    /// The row with the focus.
    pub fn active(&self) -> Option<usize> {
        self.active
    }

    fn row(&self, env: &Env) -> i32 {
        let own = match self.lines {
            2 => env.size(Size::Row2),
            3 => env.size(Size::Row3),
            _ => 0,
        };
        let more = (self.lines - 1) * env.line(TextRole::Small);
        // letters larger than the row was made for make it higher
        if own > 0 { own.max(env.line(TextRole::Body) + more) } else { env.row(Size::Row, TextRole::Body) + more }
    }

    fn rows(&self, env: &Env, r: Rect) -> Rows {
        Rows::new(env, &self.bar, inset(r, border(env, self.framed)), self.row(env), self.items.len(), row_pad(env, self.framed))
    }

    fn reveal(&mut self, cx: &mut EventCx<'_>, i: usize) {
        self.rows(cx.env, cx.rect).reveal(&mut self.bar, i);
        cx.reveal(self.rows(cx.env, cx.rect).rect(i));
    }

    fn mark(&self, i: usize) -> Mark {
        (self.selection.set.contains(&i), self.active == Some(i))
    }

    /// Makes a change of the selection or of the current row, and asks for the
    /// paint of the rows that look different after it.
    fn change(&mut self, cx: &mut EventCx<'_>, f: impl FnOnce(&mut List, &mut EventCx<'_>)) {
        let (before, bar) = (self.rows(cx.env, cx.rect), self.bar);
        let (old, clear) = (marks(&before, |i| self.mark(i)), is_clear(cx.env, before.area(), 0));
        f(self, cx);
        if !before.same_place(&self.rows(cx.env, cx.rect)) {
            scrolled(cx, &self.bar, &bar, &before, &mut self.hot, clear);
        }
        changed(cx, &before, &old, &self.rows(cx.env, cx.rect), |i| self.mark(i), clear);
    }

    /// The row to be shown pressed or activated is painted again even when
    /// nothing changes in it: the theme may draw the press moving.
    fn touch(&self, cx: &mut EventCx<'_>, i: usize) {
        let rows = self.rows(cx.env, cx.rect);
        redraw_row(cx, &rows, i, is_clear(cx.env, rows.area(), 0));
    }

    /// Paints what is in a row filled in `q`; returns where its text starts.
    fn paint_item(&self, cx: &mut Paint<'_>, item: &ListItem, q: Rect, st: State) -> i32 {
        let (gap, side) = (cx.size(Size::Gap), cx.size(Size::Icon));
        let pad = cx.size(Size::RowPad);
        let (mut left, right) = (q[0] + pad, q[2] - pad);
        if self.icons {
            if let Some(icon) = item.icon {
                let color = cx.label(Common::ListRow, st);
                let most = q[3] - q[1] - cx.px(2);
                draw_icon(cx.target, icon, [left, q[1], left + side, q[3]], side.min(most), color, false);
            }
            left += side + gap;
        }
        let (body, small) = if self.lines > 1 { (cx.env.line(TextRole::Body), cx.env.line(TextRole::Small)) } else { (q[3] - q[1], 0) };
        let top = mid(q[1], q[3], body + (self.lines - 1) * small);
        let first = [left, top, right, top + body];
        let mut end = right;
        if let Some(text) = &item.trailing {
            // the label keeps at least half of the line
            let w = cx.env.width(TextRole::Small, text).min((right - left) / 2);
            let faint = dim(cx, st);
            cx.text(TextRole::Small, text, [right - w, first[1], right, first[3]], Align::End, faint);
            end -= w + gap;
        }
        let role = if item.strong { TextRole::Strong } else { TextRole::Body };
        cx.label_text(role, Common::ListRow, st, &item.label, [left, first[1], end, first[3]], Align::Start);
        let second = first[3];
        if let Some(text) = &item.secondary {
            let faint = dim(cx, st);
            cx.text(TextRole::Small, text, [left, second, right, second + small], Align::Start, faint);
        }
        if let Some((icon, text)) = &item.tertiary {
            let third = second + small;
            let faint = dim(cx, st);
            let mut at = left;
            if let Some(icon) = icon {
                draw_icon(cx.target, *icon, [at, third, at + small, third + small], small, faint, false);
                at += small + gap / 2;
            }
            cx.text(TextRole::Small, text, [at, third, right, third + small], Align::Start, faint);
        }
        left
    }

    fn go(&mut self, cx: &mut EventCx<'_>, i: usize, mods: Mods) {
        self.change(cx, |list, cx| {
            list.active = Some(i);
            // a range may pass over disabled rows; a single selection stays off them
            let range = mods.shift && list.selection.mode == SelectionMode::Multiple;
            if (range || list.items[i].enabled) && list.selection.moved(i, mods, |p| p) {
                list.drop_disabled();
                cx.emit(Action::Select(i));
            }
            list.reveal(cx, i);
        });
    }

    fn drop_disabled(&mut self) {
        let items = &self.items;
        self.selection.set.retain(|i| items[*i].enabled);
    }

    /// Paints what the frame holds, inside `view`.
    fn paint_inside(&self, cx: &mut Paint<'_>, view: Rect) {
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, view));
        let rows = self.rows(cx.env, cx.rect);
        let content = rows.content();
        self.bar.glide_rows(cx, view, content, view, rows.area());
        cx.in_scroll(|cx| self.paint_rows(cx));
        cx.target.set_clip(old);
        self.bar.paint(cx, view, content);
    }

    fn paint_rows(&self, cx: &mut Paint<'_>) {
        let rows = self.rows(cx.env, cx.rect);
        let hot = self.hot;
        let lit = |i: usize| hot == Some(i) || self.selection.set.contains(&i);
        let mut lines = Vec::new();
        for i in rows.painted(cx.target.clip()) {
            let (item, q) = (&self.items[i], rows.rect(i));
            let st = row_state(cx, self.selection.set.contains(&i), hot == Some(i), self.active == Some(i), item.enabled);
            let fill = highlight(cx.env, q);
            cx.common(Common::ListRow, fill, st);
            let start = self.paint_item(cx, item, fill, st);
            // the fill of a lit row stays clean
            if self.separators && i + 1 < self.items.len() && !lit(i) && !lit(i + 1) {
                lines.push((i, [start, q[3] - cx.env.stroke(1), fill[2], q[3]]));
            }
        }
        // and so does one that still goes away, which is known once the rows are painted
        let fill = State::HOT.with(State::SELECTED).with(State::EMPHASIZED);
        for (i, line) in lines {
            if ![i, i + 1].iter().any(|i| cx.is_fading(Common::ListRow, highlight(cx.env, rows.rect(*i)), fill)) {
                cx.common(Common::Divider, line, State::NONE);
            }
        }
    }
}

impl Widget for List {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * (border(cx.env, self.framed) + row_pad(cx.env, self.framed));
        let w = if max.0 >= UNBOUNDED { cx.px(WIDTH) } else { max.0 };
        let h = self.row(cx.env) * self.items.len().min(self.visible).max(1) as i32 + edge;
        (w, h.min(max.1))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let view = paint_frame(cx, self.framed);
        let clips = frame_clips(cx, self.framed, view);
        cx.in_clips(&clips, |cx| self.paint_inside(cx, view));
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rows = self.rows(cx.env, cx.rect);
        self.bar.follow(cx, rows.view, rows.content(), event);
        let before = self.bar;
        if !matches!(event, Event::Key(..))
            && let Some(used) = self.bar.event(cx.env, rows.view, rows.content(), event)
        {
            // a wheel at the limit moves nothing
            if used {
                scrolled(cx, &self.bar, &before, &rows, &mut self.hot, is_clear(cx.env, rows.area(), 0));
            }
            return used;
        }
        match event {
            Event::Down { x, y, count, button: Button::Main, mods } => {
                if let Some(i) = rows.at(x, y).filter(|i| self.items[*i].enabled) {
                    self.change(cx, |list, cx| {
                        list.active = Some(i);
                        if list.selection.press(i, mods, |p| p) {
                            list.drop_disabled();
                            cx.emit(Action::Select(i));
                        }
                        if count == 2 {
                            cx.emit(Action::Click);
                        }
                        list.reveal(cx, i);
                    });
                    self.touch(cx, i);
                }
                true
            }
            Event::Move { x, y } => {
                // while they glide none is lit; at the end the tree tells where the pointer is
                let over = if rows.glides() { None } else { rows.at(x, y) };
                hover(cx, &rows, &mut self.hot, over, self.separators, is_clear(cx.env, rows.area(), 0));
                true
            }
            Event::Leave => {
                hover(cx, &rows, &mut self.hot, None, false, is_clear(cx.env, rows.area(), 0));
                true
            }
            Event::Focus(true) => {
                if self.active.is_none() && !self.items.is_empty() {
                    self.active = Some(self.selection.set.iter().next().copied().unwrap_or(0));
                }
                cx.redraw();
                false
            }
            Event::Key(key, mods) => match key {
                Key::Space => {
                    if let Some(i) = self.active.filter(|i| self.items[*i].enabled) {
                        self.change(cx, |list, cx| {
                            if list.selection.toggle(i, i) {
                                cx.emit(Action::Select(i));
                            }
                        });
                        self.touch(cx, i);
                    }
                    true
                }
                Key::Enter => match self.active.filter(|i| self.items[*i].enabled) {
                    Some(i) => {
                        cx.emit(Action::Click);
                        self.touch(cx, i);
                        true
                    }
                    // nothing to activate: a dialog may want the key
                    None => false,
                },
                Key::Letter('a') if (mods.ctrl || mods.meta) && self.selection.mode == SelectionMode::Multiple => {
                    self.selection.set = (0..self.items.len()).filter(|i| self.items[*i].enabled).collect();
                    cx.emit(Action::Select(self.active.unwrap_or(0)));
                    cx.redraw();
                    true
                }
                _ => match target(key, self.active, self.items.len(), rows.page()) {
                    Some(i) => {
                        self.go(cx, i, mods);
                        true
                    }
                    None => false,
                },
            },
            Event::Text(' ') => true,
            Event::Text(c) => {
                let items = &self.items;
                if let Some(i) = self.typed.find(cx.env.clock, c, self.active, items.len(), |i| items[i].enabled.then_some(items[i].label.as_str())) {
                    self.go(cx, i, Mods::default());
                }
                true
            }
            Event::Item(i) if i < self.items.len() && self.items[i].enabled => {
                self.change(cx, |list, cx| {
                    list.active = Some(i);
                    if list.selection.only(i, i) {
                        cx.emit(Action::Select(i));
                    }
                    list.reveal(cx, i);
                });
                true
            }
            Event::Access(Some(i), what @ (AccessAction::Focus | AccessAction::Reveal)) if i < self.items.len() => {
                self.change(cx, |list, cx| {
                    if what == AccessAction::Focus {
                        (list.active, list.selection.anchor) = (Some(i), i);
                    }
                    list.reveal(cx, i);
                });
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::List, &self.name);
        a.active_item = self.active;
        a.multiselect = self.selection.mode == SelectionMode::Multiple;
        a.vertical = Some(true);
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let total = self.items.len() as u32;
        let rows = self.rows(env, r).at_rest();
        // one out of view has no place to tell; it takes Focus and Reveal by its index
        rows.shown()
            .map(|index| {
                let item = &self.items[index];
                let mut access = Access::new(Role::ListItem, &item.label);
                let texts: Vec<&str> = [item.secondary.as_deref(), item.tertiary.as_ref().map(|t| t.1.as_str()), item.trailing.as_deref()].into_iter().flatten().collect();
                access.description = texts.join(", ");
                access.selected = Some(self.selection.set.contains(&index));
                access.disabled = !item.enabled;
                access.position = Some((index as u32 + 1, total));
                AccessItem { index, rect: rows.rect(index), depth: 0, access }
            })
            .collect()
    }
}
