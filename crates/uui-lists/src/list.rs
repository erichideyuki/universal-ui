// SPDX-License-Identifier: MPL-2.0

//! A list of rows with an optional icon and a second line.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Rows, Typed};
use uui_controls::{ListItem, draw_icon};
use uui_core::shape::{inset, intersect};
use uui_core::*;

use crate::rows::{Selection, SelectionMode, border, paint_frame, row_state, target};

/// A virtualized list. Emits `Select(i)` when the selection changes (read all
/// of it with [`List::selection`]) and `Click` when a row is activated by
/// Enter or a double click.
#[derive(Clone, Debug)]
pub struct List {
    items: Vec<ListItem>,
    two_lines: bool,
    selection: Selection,
    active: Option<usize>,
    hot: Option<usize>,
    bar: ScrollBar,
    typed: Typed,
    visible: usize,
    framed: bool,
    name: String,
}

/// Width a list asks for when nothing limits it (our choice).
const WIDTH: i32 = 240;

impl List {
    /// A single-selection list.
    pub fn new<T: Into<ListItem>>(items: impl IntoIterator<Item = T>) -> List {
        let mut list = List {
            items: Vec::new(),
            two_lines: false,
            selection: Selection::default(),
            active: None,
            hot: None,
            bar: ScrollBar::default(),
            typed: Typed::default(),
            visible: 8,
            framed: true,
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

    /// Without the border around the rows.
    pub fn frameless(mut self) -> List {
        self.framed = false;
        self
    }

    /// Replaces the rows; the selection is cleared.
    pub fn set_items<T: Into<ListItem>>(&mut self, items: impl IntoIterator<Item = T>) {
        self.items = items.into_iter().map(Into::into).collect();
        self.two_lines = self.items.iter().any(|i| i.secondary.is_some());
        self.selection.set.clear();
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
        env.style.size(Size::Row) + if self.two_lines { env.line(TextRole::Small) } else { 0 }
    }

    fn rows(&self, env: &Env, r: Rect) -> Rows {
        Rows::new(env, &self.bar, inset(r, border(env, self.framed)), self.row(env), self.items.len(), 0)
    }

    fn reveal(&mut self, cx: &mut EventCx<'_>, i: usize) {
        self.rows(cx.env, cx.rect).reveal(&mut self.bar, i);
        cx.reveal(self.rows(cx.env, cx.rect).rect(i));
    }

    fn go(&mut self, cx: &mut EventCx<'_>, i: usize, mods: Mods) {
        self.active = Some(i);
        // a range may pass over disabled rows; a single selection stays off them
        let range = mods.shift && self.selection.mode == SelectionMode::Multiple;
        if (range || self.items[i].enabled) && self.selection.moved(i, mods, |p| p) {
            self.drop_disabled();
            cx.emit(Action::Select(i));
        }
        self.reveal(cx, i);
        cx.redraw();
    }

    fn drop_disabled(&mut self) {
        let items = &self.items;
        self.selection.set.retain(|i| items[*i].enabled);
    }
}

impl Widget for List {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * border(cx.env, self.framed);
        let w = if max.0 >= UNBOUNDED { WIDTH } else { max.0 };
        let h = self.row(cx.env) * self.items.len().min(self.visible).max(1) as i32 + edge;
        (w, h.min(max.1))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let view = paint_frame(cx, self.framed);
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, view));
        let (gap, icon_side) = (cx.size(Size::Gap), cx.size(Size::Icon));
        let has_icons = self.items.iter().any(|i| i.icon.is_some());
        let rows = self.rows(cx.env, cx.rect);
        for i in rows.shown() {
            let (item, q) = (&self.items[i], rows.rect(i));
            let st = row_state(cx.state, self.selection.set.contains(&i), self.hot == Some(i), self.active == Some(i), item.enabled);
            cx.common(Common::ListRow, q, st);
            let color = cx.label(Common::ListRow, st);
            let mut left = q[0] + gap;
            if has_icons {
                if let Some(icon) = item.icon {
                    draw_icon(cx.target, icon, [left, q[1], left + icon_side, q[3]], icon_side.min(q[3] - q[1] - 2), color, false);
                }
                left += icon_side + gap;
            }
            if self.two_lines {
                let (body, small) = (cx.env.line(TextRole::Body), cx.env.line(TextRole::Small));
                let top = q[1] + (q[3] - q[1] - body - small) / 2;
                cx.label_text(TextRole::Body, Common::ListRow, st, &item.label, [left, top, q[2] - gap, top + body], Align::Start);
                if let Some(s) = &item.secondary {
                    let dim = if st.has(State::SELECTED) || st.has(State::DISABLED) { color } else { cx.color(ColorRole::TextDim) };
                    cx.text(TextRole::Small, s, [left, top + body, q[2] - gap, top + body + small], Align::Start, dim);
                }
            } else {
                cx.label_text(TextRole::Body, Common::ListRow, st, &item.label, [left, q[1], q[2] - gap, q[3]], Align::Start);
            }
        }
        cx.target.set_clip(old);
        self.bar.paint(cx, view, rows.content());
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rows = self.rows(cx.env, cx.rect);
        if !matches!(event, Event::Key(..))
            && let Some(used) = self.bar.event(cx.env, rows.view, rows.content(), event)
        {
            cx.redraw();
            return used;
        }
        match event {
            Event::Down { x, y, count, button: Button::Main, mods } => {
                if let Some(i) = rows.at(x, y).filter(|i| self.items[*i].enabled) {
                    self.active = Some(i);
                    if self.selection.press(i, mods, |p| p) {
                        self.drop_disabled();
                        cx.emit(Action::Select(i));
                    }
                    if count == 2 {
                        cx.emit(Action::Click);
                    }
                    self.reveal(cx, i);
                    cx.redraw();
                }
                true
            }
            Event::Move { x, y } => {
                let hot = rows.at(x, y);
                if hot != self.hot {
                    self.hot = hot;
                    cx.redraw();
                }
                true
            }
            Event::Leave => {
                self.hot = None;
                cx.redraw();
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
                    if let Some(i) = self.active.filter(|i| self.items[*i].enabled)
                        && self.selection.toggle(i, i)
                    {
                        cx.emit(Action::Select(i));
                        cx.redraw();
                    }
                    true
                }
                Key::Enter => match self.active.filter(|i| self.items[*i].enabled) {
                    Some(_) => {
                        cx.emit(Action::Click);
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
                self.active = Some(i);
                if self.selection.only(i, i) {
                    cx.emit(Action::Select(i));
                }
                self.reveal(cx, i);
                cx.redraw();
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::List, &self.name);
        a.active_item = self.active;
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let total = self.items.len() as u32;
        let rows = self.rows(env, r);
        rows.shown()
            .map(|index| {
                let item = &self.items[index];
                let mut access = Access::new(Role::ListItem, &item.label);
                access.value = item.secondary.clone();
                access.selected = Some(self.selection.set.contains(&index));
                access.disabled = !item.enabled;
                access.position = Some((index as u32 + 1, total));
                AccessItem { index, rect: rows.rect(index), access }
            })
            .collect()
    }
}
