// SPDX-License-Identifier: MPL-2.0

//! The list that drops from a select or a combo box (the popup of the
//! WAI-ARIA "Listbox" and "Combobox" patterns).

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Rows, Track, Typed, step};
use uui_controls::{Icon, ListItem, draw_icon};
use uui_core::shape::{contains, intersect};
use uui_core::*;

use crate::corners::{Look, in_border, lit, row_clips, rows_area};

/// An open drop-down list. Tells its owner `Select(i)` for a choice and
/// `Dismiss` when it closes without one. A [`PopupList::passive`] one tells
/// `Value(i)` when another option is highlighted. Indexes are those of the items given.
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
    /// The box it opens over, with its current value there.
    over: Option<Rect>,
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
            over: None,
        }
    }

    /// The current value: marked, and the first one highlighted.
    pub fn selected(mut self, i: Option<usize>) -> PopupList {
        self.selected = i.filter(|i| *i < self.items.len());
        self.active = self.active.or(self.selected);
        self
    }

    /// The highlighted option.
    pub fn active(mut self, i: Option<usize>) -> PopupList {
        self.active = i.filter(|i| *i < self.items.len());
        self
    }

    /// Rows shown before it scrolls (8 by default).
    pub fn max_rows(mut self, rows: usize) -> PopupList {
        self.max_rows = rows.max(1);
        self
    }

    /// Never takes the focus: the owner keeps the keyboard, and sends the
    /// arrow keys with [`EventCx::tell_owned`].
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

    /// Opens it with its current value over the box at `r`, or its middle one when there is none, and gives the layer for that. It shows at most 9 options,
    /// and before the current one no more than 3 when there are others after it to fill the rest. Ported from WinUI 3
    /// (`ComboBox::GetNonPannablePopupLayout` in `src/dxaml/xcp/dxaml/lib/ComboBox_Partial.cpp`, tag winui3/release/2.7.2), Copyright (c)
    /// Microsoft Corporation, MIT License (the whole text is in `crates/uui-theme-winui/ORIGEM.md`). Call it after the others.
    pub fn over(mut self, env: &Env, r: Rect) -> (PopupList, Layer) {
        const MOST: usize = 9;
        const BEFORE: usize = 3;
        self.max_rows = MOST;
        self.over = Some(r);
        let at = self.middle();
        let after = (self.items.len().saturating_sub(at + 1)).min(MOST - 1 - at.min(BEFORE));
        let before = at.min(MOST - 1 - after);
        let row = env.row(Size::MenuItem, TextRole::Body);
        let up = env.size(Size::MenuPad) + before as i32 * row - (r[3] - r[1] - row) / 2;
        (self, Layer { anchor: Anchor::Over { r, up }, modal: false, light: true, takes_focus: true })
    }

    /// The option that goes over the box.
    fn middle(&self) -> usize {
        self.selected.unwrap_or(self.items.len() / 2)
    }

    /// Its rows, as they are scrolled: before the first event, so that the
    /// active option shows.
    fn rows(&self, env: &Env, r: Rect) -> (Rows, ScrollBar) {
        let rows = |bar: &ScrollBar| Rows::new(env, bar, r, env.row(Size::MenuItem, TextRole::Body), self.items.len(), env.size(Size::MenuPad));
        let mut bar = self.bar;
        if let (false, Some(over)) = (self.scrolled, self.over) {
            // the option as near the box as it goes, by whole rows
            let row = env.row(Size::MenuItem, TextRole::Body);
            let top = r[1] + env.size(Size::MenuPad);
            let here = ((over[1] + over[3] - row) / 2 - top + row / 2).max(0) / row;
            bar.scroll_to((self.middle() as i32 - here).max(0) * row);
        }
        if !self.scrolled && let Some(i) = self.active {
            rows(&bar).reveal(&mut bar, i);
        }
        (rows(&bar), bar)
    }

    /// Tells an owner that keeps the focus which option is highlighted, since
    /// it answers for it to assistive technology and to Enter.
    fn tell(&self, cx: &mut EventCx<'_>) {
        if self.passive && let Some(i) = self.active {
            cx.emit(Action::Value(i as i32));
        }
    }

    fn mark(&mut self, cx: &mut EventCx<'_>, i: Option<usize>) {
        if let Some(i) = i {
            let (before, side) = (self.active.replace(i), cx.size(Size::MenuPadX));
            if before != Some(i) {
                self.tell(cx);
            }
            self.reveal(cx, i);
            let (rows, inner) = (self.rows(cx.env, cx.rect).0, in_border(cx.env, &Look::of(cx.env, false), Part::Common(Common::PopupList), cx.rect));
            before.into_iter().chain([i]).for_each(|i| cx.redraw_in(intersect(Self::row(&rows, side, i), inner)));
        }
    }

    /// Scrolls to an option.
    fn reveal(&mut self, cx: &mut EventCx<'_>, i: usize) {
        let (rows, before) = (self.rows(cx.env, cx.rect).0, self.bar);
        rows.reveal(&mut self.bar, i);
        if !rows.same_place(&self.rows(cx.env, cx.rect).0) {
            self.scrolled(cx, &before, rows.content());
        }
    }

    /// The bar scrolled the options from where `before` is.
    fn scrolled(&self, cx: &mut EventCx<'_>, before: &ScrollBar, content: i32) {
        let r = cx.rect;
        let rows = rows_area(&self.clips(cx.env, r, content), r, self.bar.thickness(cx.env, r, content));
        self.bar.jumped(cx, before.offset(r, content), r, content, rows);
    }

    fn clips(&self, env: &Env, r: Rect, content: i32) -> Vec<Rect> {
        row_clips(env, &Look::of(env, false), Part::Common(Common::PopupList), r, content > r[3] - r[1])
    }

    /// The highlight of row `i`, `side` away from the sides of the popup. It
    /// goes on under the scroll bar; only the text keeps clear of it.
    fn row(rows: &Rows, side: i32, i: usize) -> Rect {
        let q = rows.rect(i);
        [rows.view[0] + side, q[1], rows.view[2] - side, q[3]]
    }

    /// Width of the column of the check mark, or the space before the label.
    fn lead(env: &Env) -> i32 {
        if !env.style.list_check() {
            return env.size(Size::Gap);
        }
        env.size(Size::Icon) + env.size(Size::Gap)
    }

    /// One option, highlighted in `q`; what it holds goes from `from` to `to`.
    /// The labels leave room for icons when one has it. The options are menu
    /// items to the theme: the pointer looks the same over both.
    fn paint_item(&self, cx: &mut Paint<'_>, i: usize, q: Rect, (from, to): (i32, i32), base: State, has_icons: bool) {
        let item = &self.items[i];
        let st = base
            .when(!item.enabled, State::DISABLED)
            .when(self.selected == Some(i), State::CHECKED)
            .when(self.active == Some(i), State::HOT)
            // it is where the keyboard goes
            .when(self.active == Some(i) && base.has(State::ACTIVE), State::EMPHASIZED);
        cx.part(Part::MenuItem, q, st);
        let color = cx.env.label(Part::MenuItem, st);
        let (lead, gap, side) = (Self::lead(cx.env), cx.size(Size::Gap), cx.size(Size::Icon));
        let mut left = from;
        if self.selected == Some(i) && cx.env.style.list_check() {
            let color = cx.env.label(Part::MenuCheck, st);
            draw_icon(cx.target, Icon::Check, [left, q[1], left + lead, q[3]], side * 3 / 4, color, false);
        }
        left += lead;
        if has_icons {
            if let Some(icon) = item.icon {
                let size = side.min(q[3] - q[1] - cx.px(2));
                draw_icon(cx.target, icon, [left, q[1], left + side, q[3]], size, color, false);
            }
            left += side + gap;
        }
        cx.env.label_text(cx.target, TextRole::Body, Part::MenuItem, st, &item.label, [left, q[1], to - gap, q[3]], Align::Start);
    }

    /// The enabled option `steps` away, stopping at the ends. Under an editable
    /// field a single step goes round, as in the "Combobox" pattern.
    fn walk(&self, from: Option<usize>, down: bool, steps: usize) -> Option<usize> {
        if self.passive && steps == 1 {
            return step(self.items.len(), from, down, |i| self.items[i].enabled);
        }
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
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let mut w = 0;
        let mut icon = 0;
        for i in &self.items {
            w = w.max(cx.env.width(TextRole::Body, &i.label));
            if i.icon.is_some() {
                icon = cx.size(Size::Icon) + cx.size(Size::Gap);
            }
        }
        let (pad, side) = (2 * cx.size(Size::MenuPad), 2 * Look::of(cx.env, false).content_pad());
        let (count, row) = (self.items.len().min(self.max_rows) as i32, cx.env.row(Size::MenuItem, TextRole::Body));
        // beside a field with little room it scrolls, and still shows two
        let shown = count.min(((max.1 - pad) / row).max(2));
        (side + Self::lead(cx.env) + icon + w + 2 * cx.size(Size::Gap) + cx.size(Size::ScrollBar), pad + shown * row)
    }

    fn surface(&self) -> Option<Part> {
        Some(Part::Common(Common::PopupList))
    }

    fn focusable(&self) -> bool {
        !self.passive
    }

    fn hoverable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.only(State::ACTIVE);
        cx.common(Common::PopupList, r, base);
        let (rows, bar) = self.rows(cx.env, r);
        let has_icons = self.items.iter().any(|i| i.icon.is_some());
        let clips = self.clips(cx.env, r, rows.content());
        cx.in_clips(&clips, |cx| cx.in_scroll(|cx| {
            for i in rows.painted(cx.target.clip()) {
                let (q, free, pad) = (Self::row(&rows, cx.size(Size::MenuPadX), i), rows.rect(i), Look::of(cx.env, false).content_pad());
                let q = lit(&Look::of(cx.env, false), q, rows.view[2] - free[2]);
                self.paint_item(cx, i, q, (free[0] + pad, free[2] - pad), base, has_icons);
            }
        }));
        cx.in_clips(&clips, |cx| bar.paint(cx, r, rows.content()));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (rows, bar) = self.rows(cx.env, cx.rect);
        (self.bar, self.scrolled) = (bar, true);
        self.bar.follow(cx, cx.rect, rows.content(), event);
        let before = self.bar;
        if !matches!(event, Event::Key(..) | Event::Tick | Event::Focus(_))
            && let Some(used) = self.bar.event(cx.env, cx.rect, rows.content(), event)
        {
            // a wheel at the limit moves nothing
            if used {
                self.scrolled(cx, &before, rows.content());
            }
            return used;
        }
        let (items, side, before) = (&self.items, cx.size(Size::MenuPadX), self.active);
        let row = |i| Self::row(&rows, side, i);
        let at = |x, y| rows.at(x, y).filter(|i| contains(row(*i), x, y) && items[*i].enabled);
        let inner = in_border(cx.env, &Look::of(cx.env, false), Part::Common(Common::PopupList), cx.rect);
        let seen = |i| intersect(row(i), inner);
        if let Some(pointer) = self.track.follow(cx, event, at, seen) {
            if matches!(event, Event::Down { .. }) && self.track.pressed.is_none() {
                // on the border, over the end of a row that is cut there
                cx.no_ink();
            }
            // the last option pointed at stays the active one
            if self.track.hot.is_some() && self.track.hot != before {
                self.active = self.track.hot;
                before.into_iter().chain(self.active).for_each(|i| cx.redraw_in(seen(i)));
                self.tell(cx);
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
            Event::Access(Some(i), what @ (AccessAction::Focus | AccessAction::Reveal)) if i < self.items.len() && (self.items[i].enabled || what == AccessAction::Reveal) => {
                if what == AccessAction::Focus {
                    self.mark(cx, Some(i));
                } else {
                    self.reveal(cx, i);
                }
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
                            None => {
                                cx.emit(Action::Dismiss);
                                cx.close();
                            }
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
        (a.active_item, a.vertical) = (self.active, Some(true));
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let n = self.items.len() as u32;
        let (rows, side) = (self.rows(env, r).0, env.size(Size::MenuPadX));
        // one out of view takes Focus and Reveal by its index
        rows.shown()
            .map(|index| {
                let item = &self.items[index];
                let mut access = Access::new(Role::ListItem, &item.label);
                let texts: Vec<&str> = [item.secondary.as_deref(), item.tertiary.as_ref().map(|t| t.1.as_str()), item.trailing.as_deref()].into_iter().flatten().collect();
                access.description = texts.join(", ");
                access.selected = Some(self.selected == Some(index));
                access.disabled = !item.enabled;
                access.position = Some((index as u32 + 1, n));
                AccessItem { index, rect: Self::row(&rows, side, index), depth: 0, access }
            })
            .collect()
    }
}
