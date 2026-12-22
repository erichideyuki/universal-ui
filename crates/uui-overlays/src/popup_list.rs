// SPDX-License-Identifier: MPL-2.0

//! The list that drops from a select or a combo box (the popup of the
//! WAI-ARIA "Listbox" and "Combobox" patterns).

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Rows, Track, Typed};
use uui_controls::{Icon, ListItem, draw_icon};
use uui_core::shape::intersect;
use uui_core::*;

/// An open drop-down list. Tells its owner `Select(i)` for a choice and
/// `Dismiss` when Escape closes it. Indexes are those of the items given.
#[derive(Clone, Debug)]
pub struct PopupList {
    items: Vec<ListItem>,
    selected: Option<usize>,
    active: Option<usize>,
    track: Track,
    bar: ScrollBar,
    max_rows: usize,
    passive: bool,
    typed: Typed,
    name: String,
    /// The first paint scrolls to the active option without an event.
    scrolled: bool,
}

impl PopupList {
    /// A list of options.
    pub fn new<T: Into<ListItem>>(items: impl IntoIterator<Item = T>) -> PopupList {
        PopupList {
            items: items.into_iter().map(Into::into).collect(),
            selected: None,
            active: None,
            track: Track::default(),
            bar: ScrollBar::default(),
            max_rows: 8,
            passive: false,
            typed: Typed::default(),
            name: String::new(),
            scrolled: false,
        }
    }

    /// The current value: marked, and the first one highlighted.
    pub fn selected(mut self, i: Option<usize>) -> PopupList {
        self.selected = i.filter(|i| *i < self.items.len());
        self.active = self.active.or(self.selected);
        self
    }

    /// The highlighted option. An owner that keeps the focus (combo box)
    /// reopens the list with it.
    pub fn active(mut self, i: Option<usize>) -> PopupList {
        self.active = i.filter(|i| *i < self.items.len());
        self
    }

    /// Rows shown before it scrolls (8 by default).
    pub fn max_rows(mut self, rows: usize) -> PopupList {
        self.max_rows = rows.max(1);
        self
    }

    /// Never takes the focus: the owner keeps the keyboard.
    pub fn passive(mut self) -> PopupList {
        self.passive = true;
        self
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> PopupList {
        self.name = name.into();
        self
    }

    /// The highlighted option now.
    pub fn highlighted(&self) -> Option<usize> {
        self.active
    }

    /// The layer to open it under the field at `r`; pass the same `passive`
    /// choice the list was built with.
    pub fn layer(r: Rect, passive: bool) -> Layer {
        Layer { anchor: Anchor::Below { r, match_width: true }, modal: false, light: true, takes_focus: !passive }
    }

    /// Its rows, as they are scrolled: before the first event, so that the
    /// active option shows.
    fn rows(&self, env: &Env, r: Rect) -> (Rows, ScrollBar) {
        let rows = |bar: &ScrollBar| Rows::new(env, bar, r, env.style.size(Size::MenuItem), self.items.len(), env.style.size(Size::MenuPad));
        let mut bar = self.bar;
        if !self.scrolled && let Some(i) = self.active {
            rows(&bar).reveal(&mut bar, i);
        }
        (rows(&bar), bar)
    }

    fn mark(&mut self, cx: &mut EventCx<'_>, i: Option<usize>) {
        if let Some(i) = i {
            self.active = Some(i);
            self.rows(cx.env, cx.rect).0.reveal(&mut self.bar, i);
            cx.redraw();
        }
    }

    /// Width of the column of the check mark, or the space before the label.
    fn lead(env: &Env) -> i32 {
        if !env.style.list_check() {
            return env.style.size(Size::Gap);
        }
        env.style.size(Size::Icon) + env.style.size(Size::Gap)
    }

    /// The enabled option `steps` away, stopping at the ends.
    fn walk(&self, from: Option<usize>, down: bool, steps: usize) -> Option<usize> {
        let mut at = from;
        for _ in 0..steps {
            let next = match (at, down) {
                (None, true) => self.items.iter().position(|i| i.enabled),
                (None, false) => self.items.iter().rposition(|i| i.enabled),
                (Some(a), true) => (a + 1..self.items.len()).find(|i| self.items[*i].enabled),
                (Some(a), false) => (0..a).rev().find(|i| self.items[*i].enabled),
            };
            at = next.or(at);
        }
        at
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if self.items.get(i).is_some_and(|o| o.enabled) {
            cx.emit(Action::Select(i));
            cx.close();
        }
    }
}

impl Widget for PopupList {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let mut w = 0;
        let mut icon = 0;
        for i in &self.items {
            w = w.max(cx.env.width(TextRole::Body, &i.label));
            if i.icon.is_some() {
                icon = cx.size(Size::Icon) + cx.size(Size::Gap);
            }
        }
        let pad = 2 * cx.size(Size::MenuPad);
        let shown = self.items.len().min(self.max_rows) as i32;
        (pad + Self::lead(cx.env) + icon + w + 2 * cx.size(Size::Gap) + cx.size(Size::ScrollBar), pad + shown * cx.size(Size::MenuItem))
    }

    fn focusable(&self) -> bool {
        !self.passive
    }

    fn hoverable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.only(State::ACTIVE);
        cx.common(Common::PopupList, r, base);
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, [r[0], r[1] + 1, r[2], r[3] - 1]));
        let (lead, gap, icon_side) = (Self::lead(cx.env), cx.size(Size::Gap), cx.size(Size::Icon));
        let (rows, bar) = self.rows(cx.env, r);
        let has_icons = self.items.iter().any(|i| i.icon.is_some());
        for i in rows.shown() {
            let (item, q) = (&self.items[i], rows.rect(i));
            let st = base.when(!item.enabled, State::DISABLED).when(self.active == Some(i), State::SELECTED.with(State::HOT));
            cx.common(Common::ListRow, q, st);
            let color = cx.label(Common::ListRow, st);
            let side = q[3] - q[1];
            if self.selected == Some(i) && cx.env.style.list_check() {
                draw_icon(cx.target, Icon::Check, [q[0], q[1], q[0] + lead, q[3]], icon_side * 3 / 4, color, false);
            }
            let mut left = q[0] + lead;
            if has_icons {
                if let Some(icon) = item.icon {
                    draw_icon(cx.target, icon, [left, q[1], left + icon_side, q[3]], icon_side.min(side - 2), color, false);
                }
                left += icon_side + gap;
            }
            cx.label_text(TextRole::Body, Common::ListRow, st, &item.label, [left, q[1], q[2] - gap, q[3]], Align::Start);
        }
        cx.target.set_clip(old);
        bar.paint(cx, r, rows.content());
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (rows, bar) = self.rows(cx.env, cx.rect);
        (self.bar, self.scrolled) = (bar, true);
        if !matches!(event, Event::Key(..) | Event::Tick | Event::Focus(_))
            && let Some(used) = self.bar.event(cx.env, cx.rect, rows.content(), event)
        {
            cx.redraw();
            return used;
        }
        let items = &self.items;
        if let Some(pointer) = self.track.pointer(cx, event, |x, y| rows.at(x, y).filter(|i| items[*i].enabled)) {
            // the last option pointed at stays the active one
            if self.track.hot.is_some() && self.track.hot != self.active {
                self.active = self.track.hot;
                cx.redraw();
            }
            if let Pointer::Activate(i) = pointer {
                self.choose(cx, i);
            }
            return true;
        }
        match event {
            Event::Item(i) => {
                self.choose(cx, i);
                true
            }
            Event::Key(key, _) => {
                let page = self.max_rows.saturating_sub(1).max(1);
                let next = match key {
                    Key::Up => self.walk(self.active, false, 1),
                    Key::Down => self.walk(self.active, true, 1),
                    Key::PageUp => self.walk(self.active, false, page),
                    Key::PageDown => self.walk(self.active, true, page),
                    Key::Home => self.walk(None, true, 1),
                    Key::End => self.walk(None, false, 1),
                    Key::Enter | Key::Space | Key::Tab => {
                        match self.active {
                            Some(i) => self.choose(cx, i),
                            None => cx.close(),
                        }
                        return true;
                    }
                    Key::Escape => {
                        cx.emit(Action::Dismiss);
                        cx.close();
                        return true;
                    }
                    _ => return false,
                };
                self.mark(cx, next);
                true
            }
            Event::Text(c) => {
                let items = &self.items;
                let label = |i: usize| items[i].enabled.then_some(items[i].label.as_str());
                let found = self.typed.find(cx.env.clock, c, self.active, items.len(), label);
                self.mark(cx, found);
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
        let n = self.items.len() as u32;
        let rows = self.rows(env, r).0;
        rows.shown()
            .map(|index| {
                let mut access = Access::new(Role::ListItem, &self.items[index].label);
                access.selected = Some(self.selected == Some(index));
                access.disabled = !self.items[index].enabled;
                access.position = Some((index as u32 + 1, n));
                AccessItem { index, rect: rows.rect(index), access }
            })
            .collect()
    }
}
