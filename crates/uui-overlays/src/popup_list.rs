// SPDX-License-Identifier: MPL-2.0

//! The list that drops from a select or a combo box (the popup of the
//! WAI-ARIA "Listbox" and "Combobox" patterns).

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Rows, Track, Typed, step};
use uui_controls::{Icon, ListItem, draw_icon};
use uui_core::shape::{centred, contains, inset, intersect};
use uui_core::*;

use crate::MenuEntry;
use crate::corners::{Look, in_border, lit, row_clips, rows_area};

/// Draws the inside of one item of a list, such as the name of a font in that font.
pub trait ItemPainter {
    /// Paints what goes in [`PaintedItem::rect`], where it is cut; false leaves the name to the theme.
    fn paint(&self, cx: &mut Paint<'_>, item: &PaintedItem<'_>) -> bool;
}

/// What an [`ItemPainter`] is asked to draw.
#[derive(Clone, Copy, Debug)]
pub struct PaintedItem<'a> {
    /// Its number among the items.
    pub index: usize,
    /// Its name.
    pub name: &'a str,
    /// Where it is seen.
    pub place: ItemPlace,
    /// Where its inside goes.
    pub rect: Rect,
    /// The colour of text that the theme has there.
    pub color: Rgb,
    /// The item is marked, and its text has another colour than that of the others: [`PaintedItem::color`] has to be used.
    pub strong: bool,
}

/// Where an item is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemPlace {
    /// A row of a list.
    Row,
    /// A tile of a gallery.
    Tile,
    /// A closed box, which shows the chosen one.
    Box,
}

/// The painter of the app, and the height of a row and the width of its inside, in logical pixels.
#[derive(Clone)]
struct Painting {
    painter: Rc<dyn ItemPainter>,
    row: i32,
    width: i32,
}

impl core::fmt::Debug for Painting {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Painting {{ row: {}, width: {} }}", self.row, self.width)
    }
}

/// An open drop-down list. Tells its owner `Select(i)` for a choice and
/// `Dismiss` when it closes without one. A [`PopupList::passive`] one tells
/// `Value(i)` when another option is highlighted. Indexes are those of the items given.
///
/// It may have headings between the options ([`PopupList::titles`]), actions at its foot that do not scroll
/// ([`PopupList::actions`]), and rows that the app draws ([`PopupList::painter`]).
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
    painting: Option<Painting>,
    /// The items that are headings.
    titles: Vec<usize>,
    /// Commands at the foot. In `active` they come after the items.
    actions: Vec<MenuEntry>,
    /// A choice is told as a command, counted from this.
    commands: Option<u32>,
    /// A key of the owner, and the command it tells.
    key: Option<(Key, Mods, u32)>,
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
            painting: None,
            titles: Vec::new(),
            actions: Vec::new(),
            commands: None,
            key: None,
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

    /// Has `painter` draw the inside of each row. The rows are `row_height` high, never less than those of the theme,
    /// and there is room for `width` inside them; both in logical pixels.
    pub fn painter(mut self, painter: Rc<dyn ItemPainter>, row_height: i32, width: i32) -> PopupList {
        self.painting = Some(Painting { painter, row: row_height, width });
        self
    }

    /// Makes these items headings: they are not chosen nor marked, and are not counted in the positions. They are drawn
    /// small and dim.
    pub fn titles(mut self, titles: &[usize]) -> PopupList {
        self.titles = titles.into();
        self.selected = self.selected.filter(|i| !titles.contains(i));
        self.active = self.active.filter(|i| !titles.contains(i));
        self
    }

    /// Commands at the foot, under a line, always in sight while the rows scroll. The arrows reach them after the last
    /// row, and each is told as `Command(n)` with its own number. Submenus and contents of these entries are not opened.
    pub fn actions(mut self, actions: Vec<MenuEntry>) -> PopupList {
        self.actions = actions;
        self
    }

    /// Tells the choice of item `i` as `Command(first + i)`, not as `Select(i)`.
    pub fn commands(mut self, first: u32) -> PopupList {
        self.commands = Some(first);
        self
    }

    /// A key that the owner hears also while the list is open: the list tells `Command(command)` and closes.
    pub fn on_key(mut self, key: Key, mods: Mods, command: u32) -> PopupList {
        self.key = Some((key, mods, command));
        self
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> PopupList {
        self.name = name.into();
        self
    }

    /// The highlighted option now; `None` also while it is an action of the foot.
    pub fn highlighted(&self) -> Option<usize> {
        self.active.filter(|i| *i < self.items.len())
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
        let row = self.row_height(env);
        let up = env.size(Size::MenuPad) + before as i32 * row - (r[3] - r[1] - row) / 2;
        (self, Layer { anchor: Anchor::Over { r, up }, modal: false, light: true, takes_focus: true })
    }

    /// The option that goes over the box.
    fn middle(&self) -> usize {
        self.selected.unwrap_or(self.items.len() / 2)
    }

    fn row_height(&self, env: &Env) -> i32 {
        env.row(Size::MenuItem, TextRole::Body).max(self.painting.as_ref().map_or(0, |p| env.px(p.row)))
    }

    fn is_title(&self, i: usize) -> bool {
        self.titles.contains(&i)
    }

    /// Whether the keyboard and the pointer stop at an item or, after them, at an action.
    fn can(&self, i: usize) -> bool {
        match self.items.get(i) {
            Some(item) => item.enabled && !self.is_title(i),
            None => self.actions.get(i - self.items.len()).is_some_and(|a| a.enabled && !a.separator),
        }
    }

    /// Items and actions.
    fn total(&self) -> usize {
        self.items.len() + self.actions.len()
    }

    fn action_height(env: &Env, a: &MenuEntry) -> i32 {
        if a.separator { env.size(Size::MenuSeparator) } else { env.row(Size::MenuItem, TextRole::Body) }
    }

    /// Height of what is below the rows: the line, the actions and the space after them.
    fn foot(&self, env: &Env) -> i32 {
        if self.actions.is_empty() {
            return 0;
        }
        env.size(Size::MenuSeparator) + self.actions.iter().map(|a| Self::action_height(env, a)).sum::<i32>() + env.size(Size::MenuPad)
    }

    /// Where the rows scroll, in a list at `r`.
    fn view(&self, env: &Env, r: Rect) -> Rect {
        [r[0], r[1], r[2], (r[3] - self.foot(env)).max(r[1])]
    }

    fn action_rects(&self, env: &Env, r: Rect) -> Vec<Rect> {
        let side = env.size(Size::MenuPadX);
        let mut y = self.view(env, r)[3] + env.size(Size::MenuSeparator);
        self.actions
            .iter()
            .map(|a| {
                let h = Self::action_height(env, a);
                y += h;
                [r[0] + side, y - h, r[2] - side, y]
            })
            .collect()
    }

    /// Its rows, as they are scrolled: before the first event, so that the
    /// active option shows.
    fn rows(&self, env: &Env, r: Rect) -> (Rows, ScrollBar) {
        let view = self.view(env, r);
        let height = self.row_height(env);
        let rows = |bar: &ScrollBar| Rows::new(env, bar, view, height, self.items.len(), env.size(Size::MenuPad));
        let mut bar = self.bar;
        if let (false, Some(over)) = (self.scrolled, self.over) {
            // the option as near the box as it goes, by whole rows
            let top = r[1] + env.size(Size::MenuPad);
            let here = ((over[1] + over[3] - height) / 2 - top + height / 2).max(0) / height;
            bar.scroll_to((self.middle() as i32 - here).max(0) * height);
        }
        if !self.scrolled && let Some(i) = self.highlighted() {
            rows(&bar).reveal(&mut bar, i);
        }
        (rows(&bar), bar)
    }

    /// Tells an owner that keeps the focus which option is highlighted, since
    /// it answers for it to assistive technology and to Enter.
    fn tell(&self, cx: &mut EventCx<'_>) {
        if self.passive && let Some(i) = self.highlighted() {
            cx.emit(Action::Value(i as i32));
        }
    }

    /// Asks for the paint of items and actions.
    fn redraw(&self, cx: &mut EventCx<'_>, which: impl IntoIterator<Item = usize>) {
        let (rows, side) = (self.rows(cx.env, cx.rect).0, cx.size(Size::MenuPadX));
        let inner = in_border(cx.env, &Look::of(cx.env, false), Part::Common(Common::PopupList), cx.rect);
        let (view, actions) = (self.view(cx.env, cx.rect), self.action_rects(cx.env, cx.rect));
        for i in which {
            let q = if i < self.items.len() { intersect(Self::row(&rows, side, i), view) } else { actions[i - self.items.len()] };
            cx.redraw_in(intersect(q, inner));
        }
    }

    fn mark(&mut self, cx: &mut EventCx<'_>, i: Option<usize>) {
        if let Some(i) = i {
            let before = self.active.replace(i);
            if before != Some(i) {
                self.tell(cx);
            }
            self.reveal(cx, i);
            self.redraw(cx, before.into_iter().chain([i]));
        }
    }

    /// Scrolls to an option; the actions are always in sight.
    fn reveal(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if i >= self.items.len() {
            return;
        }
        let (rows, before) = (self.rows(cx.env, cx.rect).0, self.bar);
        rows.reveal(&mut self.bar, i);
        if !rows.same_place(&self.rows(cx.env, cx.rect).0) {
            self.scrolled(cx, &before, rows.content());
        }
    }

    /// The bar scrolled the options from where `before` is.
    fn scrolled(&self, cx: &mut EventCx<'_>, before: &ScrollBar, content: i32) {
        let view = self.view(cx.env, cx.rect);
        let rows = rows_area(&self.clips(cx.env, cx.rect, content), view, self.bar.thickness(cx.env, view, content));
        self.bar.jumped(cx, before.offset(view, content), view, content, rows);
    }

    /// Where the rows of a list at `r` may paint.
    fn clips(&self, env: &Env, r: Rect, content: i32) -> Vec<Rect> {
        let view = self.view(env, r);
        let clips = row_clips(env, &Look::of(env, false), Part::Common(Common::PopupList), r, content > view[3] - view[1]);
        clips.into_iter().map(|c| intersect(c, view)).collect()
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

    /// Whether the labels leave room for a column of icons.
    fn has_icons(&self) -> bool {
        self.items.iter().any(|i| i.icon.is_some()) || self.actions.iter().any(|a| a.icon.is_some() || a.swatch.is_some() || a.checked.is_some())
    }

    /// The state of an item or of an action that is highlighted or not.
    fn state(&self, base: State, i: usize) -> State {
        base.when(!self.can(i), State::DISABLED)
            .when(self.active == Some(i), State::HOT)
            // it is where the keyboard goes
            .when(self.active == Some(i) && base.has(State::ACTIVE), State::EMPHASIZED)
    }

    /// One option, highlighted in `q`; what it holds goes from `from` to `to`.
    /// The labels leave room for icons when one has it. The options are menu
    /// items to the theme: the pointer looks the same over both.
    fn paint_item(&self, cx: &mut Paint<'_>, i: usize, q: Rect, (from, to): (i32, i32), base: State, has_icons: bool) {
        let item = &self.items[i];
        let st = self.state(base, i).when(self.selected == Some(i), State::CHECKED);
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
        let room = [left, q[1], to - gap, q[3]];
        if let Some(p) = &self.painting {
            let style = &*cx.env.style;
            let text = |st| style.label(Part::MenuItem, st, style.default_colors()).color;
            let plain = st.without(State::HOT.with(State::CHECKED).with(State::EMPHASIZED));
            let painted = PaintedItem { index: i, name: &item.label, place: ItemPlace::Row, rect: room, color, strong: text(st) != text(plain) };
            let mut done = false;
            cx.in_clips(&[room], |cx| done = p.painter.paint(cx, &painted));
            if done {
                return;
            }
        }
        cx.env.label_text(cx.target, TextRole::Body, Part::MenuItem, st, &item.label, room, Align::Start);
    }

    /// An action at the foot, in `q`.
    fn paint_action(&self, cx: &mut Paint<'_>, k: usize, q: Rect, base: State, has_icons: bool) {
        let a = &self.actions[k];
        if a.separator {
            cx.part(MenuPart::Separator.usual(), q, base);
            return;
        }
        let st = self.state(base, self.items.len() + k);
        cx.part(Part::MenuItem, q, st);
        let color = cx.env.label(Part::MenuItem, st);
        let pad = Look::of(cx.env, false).content_pad() - cx.size(Size::MenuPadX);
        let (gap, side) = (cx.size(Size::Gap), cx.size(Size::Icon));
        let mut left = q[0] + pad + Self::lead(cx.env);
        if has_icons {
            let column = [left, q[1], left + side, q[3]];
            let size = side.min(q[3] - q[1] - cx.px(2));
            if let Some(fill) = a.swatch {
                let square = centred(column, size - cx.px(2), size - cx.px(2));
                let line = cx.color(ColorRole::TextDim);
                cx.target.fill(inset(square, -cx.env.stroke(1)), line);
                cx.target.fill(square, fill);
            } else if a.checked == Some(true) {
                draw_icon(cx.target, Icon::Check, column, size, color, false);
            } else if let Some(icon) = a.icon {
                draw_icon(cx.target, icon, column, size, color, false);
            }
            left += side + gap;
        }
        let text = [left, q[1], q[2] - pad - gap, q[3]];
        cx.env.label_text(cx.target, TextRole::Body, Part::MenuItem, st, &a.label, text, Align::Start);
        if let Some(s) = &a.shortcut {
            let dim = if st.has(State::HOT) || !a.enabled { color } else { cx.color(ColorRole::TextDim) };
            cx.text(TextRole::Body, s, text, Align::End, dim);
        }
    }

    /// The option `steps` away that takes the keyboard, stopping at the ends. Under an editable
    /// field a single step goes round, as in the "Combobox" pattern.
    fn walk(&self, from: Option<usize>, down: bool, steps: usize) -> Option<usize> {
        if self.passive && steps == 1 {
            return step(self.total(), from, down, |i| self.can(i));
        }
        let mut at = from;
        for _ in 0..steps {
            let next = match (at, down) {
                (None, true) => (0..self.total()).find(|i| self.can(*i)),
                (None, false) => (0..self.total()).rev().find(|i| self.can(*i)),
                (Some(a), true) => (a + 1..self.total()).find(|i| self.can(*i)),
                (Some(a), false) => (0..a).rev().find(|i| self.can(*i)),
            };
            at = next.or(at);
        }
        at
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if !self.can(i) {
            return;
        }
        let Some(k) = i.checked_sub(self.items.len()) else {
            cx.emit(self.commands.map_or(Action::Select(i), |first| Action::Command(first + i as u32)));
            cx.close();
            return;
        };
        let a = &mut self.actions[k];
        cx.emit(Action::Command(a.command));
        if a.stays {
            a.checked = a.checked.map(|on| !on);
            self.redraw(cx, [i]);
        } else {
            cx.close();
        }
    }
}

impl Widget for PopupList {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let mut w = self.painting.as_ref().map_or(0, |p| cx.px(p.width));
        for (i, item) in self.items.iter().enumerate() {
            let role = if self.is_title(i) { TextRole::Small } else { TextRole::Body };
            w = w.max(cx.env.width(role, &item.label));
        }
        for a in &self.actions {
            let shortcut = a.shortcut.as_ref().map_or(0, |s| cx.env.width(TextRole::Body, s) + 2 * cx.size(Size::Gap));
            w = w.max(cx.env.width(TextRole::Body, &a.label) + shortcut);
        }
        let icon = if self.has_icons() { cx.size(Size::Icon) + cx.size(Size::Gap) } else { 0 };
        let (pad, side) = (2 * cx.size(Size::MenuPad), 2 * Look::of(cx.env, false).content_pad());
        let (count, row, foot) = (self.items.len().min(self.max_rows) as i32, self.row_height(cx.env), self.foot(cx.env));
        // beside a field with little room it scrolls, and still shows two
        let shown = count.min(((max.1 - pad - foot) / row).max(2));
        (side + Self::lead(cx.env) + icon + w + 2 * cx.size(Size::Gap) + cx.size(Size::ScrollBar), pad + shown * row + foot)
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
        let has_icons = self.has_icons();
        let clips = self.clips(cx.env, r, rows.content());
        cx.in_clips(&clips, |cx| cx.in_scroll(|cx| {
            for i in rows.painted(cx.target.clip()) {
                let (q, free, pad) = (Self::row(&rows, cx.size(Size::MenuPadX), i), rows.rect(i), Look::of(cx.env, false).content_pad());
                if self.is_title(i) {
                    let color = cx.color(ColorRole::TextDim);
                    cx.text(TextRole::Small, &self.items[i].label, [free[0] + pad, q[1], free[2] - pad, q[3]], Align::Start, color);
                    continue;
                }
                let q = lit(&Look::of(cx.env, false), q, rows.view[2] - free[2]);
                self.paint_item(cx, i, q, (free[0] + pad, free[2] - pad), base, has_icons);
            }
        }));
        let view = self.view(cx.env, r);
        cx.in_clips(&clips, |cx| bar.paint(cx, view, rows.content()));
        if !self.actions.is_empty() {
            let side = cx.size(Size::MenuPadX);
            cx.part(MenuPart::Separator.usual(), [r[0] + side, view[3], r[2] - side, view[3] + cx.size(Size::MenuSeparator)], base);
            for (k, q) in self.action_rects(cx.env, r).into_iter().enumerate() {
                self.paint_action(cx, k, q, base, has_icons);
            }
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (rows, bar) = self.rows(cx.env, cx.rect);
        (self.bar, self.scrolled) = (bar, true);
        let view = self.view(cx.env, cx.rect);
        self.bar.follow(cx, view, rows.content(), event);
        let before = self.bar;
        if !matches!(event, Event::Key(..) | Event::Tick | Event::Focus(_))
            && let Some(used) = self.bar.event(cx.env, view, rows.content(), event)
        {
            // a wheel at the limit moves nothing
            if used {
                self.scrolled(cx, &before, rows.content());
            }
            return used;
        }
        let (side, before, count) = (cx.size(Size::MenuPadX), self.active, self.items.len());
        let row = |i| Self::row(&rows, side, i);
        let actions = self.action_rects(cx.env, cx.rect);
        let at = |x, y| {
            let item = rows.at(x, y).filter(|i| contains(view, x, y) && contains(row(*i), x, y));
            item.or_else(|| actions.iter().position(|q| contains(*q, x, y)).map(|k| count + k)).filter(|i| self.can(*i))
        };
        let inner = in_border(cx.env, &Look::of(cx.env, false), Part::Common(Common::PopupList), cx.rect);
        let seen = |i: usize| intersect(if i < count { intersect(row(i), view) } else { actions[i - count] }, inner);
        // a copy, since what tells which item is under a point reads the list
        let mut track = self.track;
        let pointer = track.follow(cx, event, at, seen);
        self.track = track;
        if let Some(pointer) = pointer {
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
            Event::Access(Some(i), what @ (AccessAction::Focus | AccessAction::Reveal)) if i < self.total() && (self.can(i) || what == AccessAction::Reveal) => {
                if what == AccessAction::Focus {
                    self.mark(cx, Some(i));
                } else {
                    self.reveal(cx, i);
                }
                true
            }
            Event::Key(key, mods) if self.key.is_some_and(|k| (k.0, k.1) == (key, mods)) => {
                cx.emit(Action::Command(self.key.map_or(0, |k| k.2)));
                cx.close();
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
                        // Tab takes the value that is highlighted, and runs no action on its way out
                        match self.active.filter(|i| key != Key::Tab || *i < count) {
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
                let (mut typed, from) = (core::mem::take(&mut self.typed), self.highlighted());
                let found = typed.find(cx.env.clock, c, from, count, |i| self.can(i).then_some(self.items[i].label.as_str()));
                self.typed = typed;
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
        let count = self.items.len();
        let options = (0..count).filter(|i| !self.is_title(*i)).count() as u32;
        let (rows, side) = (self.rows(env, r).0, env.size(Size::MenuPadX));
        // one out of view takes Focus and Reveal by its index
        let mut out: Vec<AccessItem> = rows
            .shown()
            .map(|index| {
                let item = &self.items[index];
                let rect = Self::row(&rows, side, index);
                if self.is_title(index) {
                    return AccessItem { index, rect, depth: 0, access: Access::new(Role::Heading, &item.label) };
                }
                let mut access = Access::new(Role::ListItem, &item.label);
                let texts: Vec<&str> = [item.secondary.as_deref(), item.tertiary.as_ref().map(|t| t.1.as_str()), item.trailing.as_deref()].into_iter().flatten().collect();
                access.description = texts.join(", ");
                access.selected = Some(self.selected == Some(index));
                access.disabled = !item.enabled;
                let before = (0..index).filter(|i| !self.is_title(*i)).count() as u32;
                access.position = Some((before + 1, options));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect();
        for (k, (a, rect)) in self.actions.iter().zip(self.action_rects(env, r)).enumerate() {
            if !a.separator {
                let mut access = Access::new(Role::Button, &a.label);
                (access.disabled, access.checked) = (!a.enabled, a.checked.map(Checked::from));
                access.shortcut = a.shortcut.clone().unwrap_or_default();
                out.push(AccessItem { index: count + k, rect, depth: 0, access });
            }
        }
        out
    }
}
