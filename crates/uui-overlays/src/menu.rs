// SPDX-License-Identifier: MPL-2.0

//! Menus (WAI-ARIA "Menu and Menubar" and "Menu Button" patterns).
//!
//! A [`MenuPopup`] tells its owner, or the app when it has none:
//! `Command(n)` for a chosen entry, `Dismiss` when the keyboard closed it,
//! `Open(false)` when Tab closed the whole chain of menus, and, when it was
//! built with [`MenuPopup::in_menu_bar`], `Value(-1)` or `Value(1)` to ask for
//! the previous or next menu of the bar.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, Typed, step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{centred, intersect, is_empty};
use uui_core::*;

use crate::corners::{Look, in_border, lit, row_at, row_clips, rows_area, seen};

/// One line of a menu, as data: the app declares commands and the menu
/// presents them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    /// The number told in `Action::Command`.
    pub command: u32,
    /// Text of the entry.
    pub label: String,
    /// Icon in the leading column.
    pub icon: Option<Icon>,
    /// Shortcut text, already in the host's convention.
    pub shortcut: Option<String>,
    /// `Some` for an entry that can be checked.
    pub checked: Option<bool>,
    /// A disabled entry can be focused and not chosen.
    pub enabled: bool,
    /// Entries of a submenu; empty for a command.
    pub submenu: Vec<MenuEntry>,
    /// A line between groups; the other fields are ignored.
    pub separator: bool,
}

impl MenuEntry {
    /// A command.
    pub fn new(command: u32, label: &str) -> MenuEntry {
        MenuEntry { command, label: label.into(), icon: None, shortcut: None, checked: None, enabled: true, submenu: Vec::new(), separator: false }
    }

    /// A separator line.
    pub fn separator() -> MenuEntry {
        MenuEntry { separator: true, enabled: false, ..MenuEntry::new(0, "") }
    }

    /// Sets the icon.
    pub fn icon(mut self, icon: Icon) -> MenuEntry {
        self.icon = Some(icon);
        self
    }

    /// Sets the shortcut text.
    pub fn shortcut(mut self, text: &str) -> MenuEntry {
        self.shortcut = Some(text.into());
        self
    }

    /// Makes it checkable, checked or not.
    pub fn checked(mut self, on: bool) -> MenuEntry {
        self.checked = Some(on);
        self
    }

    /// Enables or disables it.
    pub fn enabled(mut self, on: bool) -> MenuEntry {
        self.enabled = on;
        self
    }

    /// Turns it into a submenu.
    pub fn submenu(mut self, entries: Vec<MenuEntry>) -> MenuEntry {
        self.submenu = entries;
        self
    }
}

/// An open menu.
#[derive(Clone, Debug)]
pub struct MenuPopup {
    entries: Vec<MenuEntry>,
    active: Option<usize>,
    track: Track,
    typed: Typed,
    open_sub: Option<usize>,
    bar: ScrollBar,
    in_bar: bool,
    child: bool,
    baseline: bool,
    name: String,
}

/// Smallest width of a menu, in logical pixels (our choice).
const MIN_WIDTH: i32 = 120;

impl MenuPopup {
    /// A menu with no entry marked.
    pub fn new(entries: Vec<MenuEntry>) -> MenuPopup {
        MenuPopup { entries, active: None, track: Track::default(), typed: Typed::default(), open_sub: None, bar: ScrollBar::default(), in_bar: false, child: false, baseline: false, name: String::new() }
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> MenuPopup {
        self.name = name.into();
        self
    }

    /// In the baseline look, where the theme has one ([`Style::baseline_menu`]); so are its submenus.
    pub fn baseline(mut self, on: bool) -> MenuPopup {
        self.baseline = on;
        self
    }

    fn look(&self, env: &Env) -> Look {
        Look::of(env, self.baseline)
    }

    /// Opened by a menu bar: Left and Right ask for the neighbour menu.
    pub fn in_menu_bar(mut self) -> MenuPopup {
        self.in_bar = true;
        self
    }

    /// Marks an entry as when a key opens the menu: the first one for
    /// `Some(true)`, the last one for `Some(false)`, none for `None`.
    pub fn marked(mut self, end: Option<bool>) -> MenuPopup {
        self.active = end.and_then(|first| self.step(None, first));
        self
    }

    /// Marks the first entry.
    pub fn active_first(self) -> MenuPopup {
        self.marked(Some(true))
    }

    /// Marks the last entry.
    pub fn active_last(self) -> MenuPopup {
        self.marked(Some(false))
    }

    /// The entries.
    pub fn entries(&self) -> &[MenuEntry] {
        &self.entries
    }

    /// The marked entry.
    pub fn active(&self) -> Option<usize> {
        self.active
    }

    /// A layer under `r`, as a menu button or a menu bar opens it.
    pub fn layer_below(r: Rect) -> Layer {
        Layer { anchor: Anchor::Below { r, match_width: false }, modal: false, light: true, takes_focus: true }
    }

    /// A layer at a point: a context menu.
    pub fn layer_at(x: i32, y: i32) -> Layer {
        Layer { anchor: Anchor::At(x, y), modal: false, light: true, takes_focus: true }
    }

    fn step(&self, from: Option<usize>, down: bool) -> Option<usize> {
        step(self.entries.len(), from, down, |i| !self.entries[i].separator)
    }

    fn height_of(&self, env: &Env, e: &MenuEntry) -> i32 {
        if e.separator { env.size(Size::MenuSeparator) } else { self.look(env).item }
    }

    fn content(&self, env: &Env) -> i32 {
        self.entries.iter().map(|e| self.height_of(env, e)).sum::<i32>() + 2 * self.look(env).pad
    }

    /// Rectangle of each entry in a popup at `r`: its highlight, which goes on
    /// under the scroll bar.
    fn rows(&self, env: &Env, r: Rect) -> Vec<Rect> {
        let Look { pad, side, .. } = self.look(env);
        let content = self.content(env);
        let mut y = r[1] + pad - self.bar.offset(r, content);
        self.entries
            .iter()
            .map(|e| {
                let h = self.height_of(env, e);
                y += h;
                [r[0] + side, y - h, r[2] - side, y]
            })
            .collect()
    }

    /// Marks an entry by the keyboard, and scrolls to it.
    fn mark(&mut self, cx: &mut EventCx<'_>, i: Option<usize>) {
        let before = core::mem::replace(&mut self.active, i);
        if let Some(i) = i {
            self.reveal(cx, i);
        }
        self.redraw(cx, [before, i]);
    }

    /// Scrolls to an entry.
    fn reveal(&mut self, cx: &mut EventCx<'_>, i: usize) {
        let pad = self.look(cx.env).pad;
        let top: i32 = self.entries[..i].iter().map(|e| self.height_of(cx.env, e)).sum::<i32>() + pad;
        let content = self.content(cx.env);
        let before = self.bar;
        if self.bar.show(cx.rect, content, top - pad, top + self.height_of(cx.env, &self.entries[i]) + pad) {
            self.scrolled(cx, &before, content);
        }
    }

    /// The bar scrolled the entries from where `before` is.
    fn scrolled(&self, cx: &mut EventCx<'_>, before: &ScrollBar, content: i32) {
        let (r, bar, look) = (cx.rect, self.bar.thickness(cx.env, cx.rect, content), self.look(cx.env));
        let rows = rows_area(&row_clips(cx.env, &look, look.part(MenuPart::Popup), r, bar > 0), r, bar);
        self.bar.jumped(cx, before.offset(r, content), r, content, rows);
    }

    /// Closes the open submenu, unless it is that of `keep`.
    fn close_sub(&mut self, cx: &mut EventCx<'_>, keep: Option<usize>) {
        if self.open_sub.is_some() && self.open_sub != keep {
            cx.close_owned();
            let closed = self.open_sub.take();
            self.redraw(cx, [closed]);
        }
    }

    /// What assistive technology asks of an entry; false when it cannot be done.
    fn asked(&mut self, cx: &mut EventCx<'_>, i: usize, what: AccessAction) -> bool {
        let Some(e) = self.entries.get(i).filter(|e| !e.separator) else { return false };
        let opens = e.enabled && !e.submenu.is_empty();
        match what {
            AccessAction::Focus => {
                self.close_sub(cx, Some(i));
                self.mark(cx, Some(i));
            }
            AccessAction::Expand if opens => {
                self.mark(cx, Some(i));
                self.open(cx, i, true);
            }
            AccessAction::Collapse if opens => self.close_sub(cx, None),
            AccessAction::Reveal => self.reveal(cx, i),
            _ => return false,
        }
        true
    }

    /// Paints these entries again.
    fn redraw(&self, cx: &mut EventCx<'_>, which: impl IntoIterator<Item = Option<usize>>) {
        let look = self.look(cx.env);
        let (rows, inner) = (self.rows(cx.env, cx.rect), in_border(cx.env, &look, look.part(MenuPart::Popup), cx.rect));
        which.into_iter().flatten().for_each(|i| cx.redraw_in(intersect(rows[i], inner)));
    }

    fn open(&mut self, cx: &mut EventCx<'_>, i: usize, keyboard: bool) {
        let e = &self.entries[i];
        if !e.enabled || e.submenu.is_empty() || self.open_sub == Some(i) {
            return;
        }
        let mut sub = MenuPopup::new(e.submenu.clone()).named(&e.label);
        sub.child = true;
        sub.in_bar = self.in_bar;
        sub.baseline = self.baseline;
        if keyboard {
            sub = sub.active_first();
        }
        let r = self.rows(cx.env, cx.rect)[i];
        let pad = self.look(cx.env).pad;
        cx.close_owned();
        cx.open(sub, Layer { anchor: Anchor::Beside([cx.rect[0], r[1] - pad, cx.rect[2], r[3]]), modal: false, light: true, takes_focus: true });
        let before = self.open_sub.replace(i);
        self.redraw(cx, [before, Some(i)]);
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize, keyboard: bool) {
        let e = &self.entries[i];
        if !e.enabled || e.separator {
            return;
        }
        if e.submenu.is_empty() {
            cx.emit(Action::Command(e.command));
            cx.close();
        } else {
            self.open(cx, i, keyboard);
        }
    }

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key) -> bool {
        match key {
            Key::Up | Key::Down => {
                let next = self.step(self.active, key == Key::Down);
                self.mark(cx, next);
            }
            Key::Home | Key::End => {
                let next = self.step(None, key == Key::Home);
                self.mark(cx, next);
            }
            Key::Enter | Key::Space => {
                if let Some(i) = self.active {
                    self.choose(cx, i, true);
                }
            }
            Key::Right => match self.active.filter(|i| !self.entries[*i].submenu.is_empty() && self.entries[*i].enabled) {
                Some(i) => self.open(cx, i, true),
                None if self.in_bar => {
                    cx.emit(Action::Value(1));
                    cx.close();
                }
                None => {}
            },
            Key::Left => {
                if self.child {
                    cx.emit(Action::Dismiss);
                    cx.close();
                } else if self.in_bar {
                    cx.emit(Action::Value(-1));
                    cx.close();
                }
            }
            Key::Escape => {
                cx.emit(Action::Dismiss);
                cx.close();
            }
            Key::Tab => {
                cx.emit(Action::Open(false));
                cx.close();
            }
            _ => return false,
        }
        true
    }

    /// One entry at `q`; what it holds keeps clear of the last `bar` pixels.
    fn paint_entry(&self, cx: &mut Paint<'_>, i: usize, q: Rect, bar: i32, base: State) {
        let (e, look) = (&self.entries[i], self.look(cx.env));
        if e.separator {
            cx.part(look.part(MenuPart::Separator), [q[0], q[1], q[2] - bar, q[3]], base);
            return;
        }
        let st = base
            .when(!e.enabled, State::DISABLED)
            .when(self.active == Some(i) || self.open_sub == Some(i), State::SELECTED.with(State::HOT))
            .when(self.open_sub == Some(i), State::OPEN);
        let part = look.part(MenuPart::Item);
        cx.part(part, lit(&look, q, bar), st);
        let color = cx.env.label(part, st);
        let (gap, edge, height) = (cx.size(Size::Gap), cx.px(2), q[3] - q[1]);
        // what the row holds, wherever its highlight ends
        let inset = look.content_pad() - look.side;
        let (left, right) = (q[0] + inset, q[2] - inset - bar);
        let start = left + cx.size(Size::MenuLead);
        let lead = [left, q[1], start, q[3]];
        if e.checked == Some(true) {
            let mark = centred(lead, (start - left).min(height) - 2 * edge, height - 2 * edge);
            if !cx.try_part(look.part(MenuPart::Check), mark, st.with(State::CHECKED)) {
                draw_icon(cx.target, Icon::Check, mark, mark[2] - mark[0] - edge, color, false);
            }
        } else if let Some(icon) = e.icon {
            let size = cx.size(Size::Icon).min(height - edge);
            draw_icon(cx.target, icon, lead, size, color, false);
        }
        let end = right - if e.submenu.is_empty() { gap } else { height };
        let text = [start, q[1], end, q[3]];
        cx.env.label_text(cx.target, TextRole::Menu, part, st, &e.label, text, Align::Start);
        if let Some(s) = &e.shortcut {
            let dim = if st.has(State::SELECTED) || !e.enabled { color } else { cx.color(ColorRole::TextDim) };
            cx.text(TextRole::Menu, s, text, Align::End, dim);
        }
        if !e.submenu.is_empty() {
            let column = [end, q[1], right, q[3]];
            if !cx.try_part(look.part(MenuPart::Arrow), shape::inset(column, 2 * edge), st) {
                draw_icon(cx.target, Icon::Right, column, height - 2 * edge, color, false);
            }
        }
    }

    fn accessible(&self, i: usize) -> Access {
        let e = &self.entries[i];
        let mut a = Access::new(Role::MenuItem, &e.label);
        a.checked = e.checked.map(Checked::from);
        a.disabled = !e.enabled;
        a.shortcut = e.shortcut.clone().unwrap_or_default();
        if !e.submenu.is_empty() {
            (a.popup, a.expanded) = (Some(Popup::Menu), Some(self.open_sub == Some(i)));
        }
        a
    }
}

impl Widget for MenuPopup {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (mut label, mut short, mut arrow, look) = (0, 0, 0, self.look(cx.env));
        for e in &self.entries {
            label = label.max(cx.env.width(TextRole::Menu, &e.label));
            if let Some(s) = &e.shortcut {
                short = short.max(cx.env.width(TextRole::Menu, s) + 2 * cx.size(Size::Gap));
            }
            if !e.submenu.is_empty() {
                arrow = look.item;
            }
        }
        let w = 2 * look.content_pad() + cx.size(Size::MenuLead) + label + short + arrow + 2 * cx.size(Size::Gap);
        // beside a button with little room it scrolls, and still shows two
        let least = 2 * (look.item + look.pad);
        let content = self.content(cx.env);
        let height = content.min(max.1.max(least));
        let bar = if content > height { cx.size(Size::ScrollBar) } else { 0 };
        (w.max(cx.px(MIN_WIDTH)) + bar, height)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.only(State::ACTIVE);
        let look = self.look(cx.env);
        cx.part(look.part(MenuPart::Popup), r, base);
        let content = self.content(cx.env);
        let rows = self.rows(cx.env, r);
        let bar = self.bar.thickness(cx.env, r, content);
        let clips = row_clips(cx.env, &look, look.part(MenuPart::Popup), r, bar > 0);
        cx.in_clips(&clips, |cx| cx.in_scroll(|cx| {
            for (i, q) in rows.iter().enumerate() {
                if seen(cx, *q) {
                    self.paint_entry(cx, i, *q, bar, base);
                }
            }
        }));
        cx.in_clips(&clips, |cx| self.bar.paint(cx, r, content));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let content = self.content(cx.env);
        self.bar.follow(cx, cx.rect, content, event);
        let before = self.bar;
        // a key would scroll it and leave the highlight behind
        if !matches!(event, Event::Key(..))
            && let Some(used) = self.bar.event(cx.env, cx.rect, content, event)
        {
            // a wheel at the limit moves nothing
            if used {
                self.scrolled(cx, &before, content);
            }
            return used;
        }
        let look = self.look(cx.env);
        let (rows, inner) = (self.rows(cx.env, cx.rect), in_border(cx.env, &look, look.part(MenuPart::Popup), cx.rect));
        let ([x0, y0, x1, y1], entries) = (cx.rect, &self.entries);
        let view = [x0, y0, x1 - self.bar.thickness(cx.env, cx.rect, content), y1];
        let at = |x, y| row_at(view, &rows, x, y).filter(|i| !entries[*i].separator);
        if let Some(pointer) = self.track.follow(cx, event, at, |i| intersect(rows[i], inner)) {
            if matches!(event, Event::Down { .. }) && self.track.pressed.is_none() {
                // on the border, over the end of a row that is cut there
                cx.no_ink();
            }
            let before = [self.active, self.open_sub];
            match (pointer, self.track.hot) {
                (Pointer::Down(i), _) => {
                    self.active = Some(i);
                    self.open(cx, i, false);
                }
                (Pointer::Activate(i), _) => self.choose(cx, i, false),
                (_, Some(i)) if self.active != Some(i) => {
                    if self.open_sub.is_some_and(|s| s != i) {
                        cx.close_owned();
                        self.open_sub = None;
                    }
                    self.active = Some(i);
                    self.open(cx, i, false);
                }
                _ => {}
            }
            if event == Event::Leave && self.open_sub.is_none() {
                self.active = None;
            }
            let now = [self.active, self.open_sub];
            if now != before {
                self.redraw(cx, before.into_iter().chain(now));
            }
            return true;
        }
        match event {
            Event::Item(i) if i < self.entries.len() => {
                self.choose(cx, i, true);
                true
            }
            Event::Access(Some(i), what) => self.asked(cx, i, what),
            Event::Key(key, _) => self.key(cx, key),
            Event::Text(c) => {
                let entries = &self.entries;
                let label = |i: usize| (!entries[i].separator).then_some(entries[i].label.as_str());
                let found = self.typed.find(cx.env.clock, c, self.active, entries.len(), label);
                if found.is_some() {
                    self.mark(cx, found);
                }
                true
            }
            Event::Layer(action) => {
                match action {
                    Action::Dismiss => {
                        let closed = self.open_sub.take();
                        self.redraw(cx, [closed]);
                    }
                    other => {
                        cx.emit(other);
                        cx.close();
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Menu, &self.name);
        (a.active_item, a.vertical) = (self.active, Some(true));
        a
    }

    fn access_in(&self, env: &Env) -> Access {
        let mut a = self.access();
        if a.name.is_empty() {
            a.name = env.words.context_menu.clone();
        }
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let rows = self.rows(env, r);
        let total = self.entries.iter().filter(|e| !e.separator).count() as u32;
        let mut n = 0;
        rows.into_iter()
            .enumerate()
            .filter(|(i, _)| !self.entries[*i].separator)
            .map(|(index, rect)| {
                n += 1;
                let mut access = self.accessible(index);
                access.position = Some((n, total));
                AccessItem { index, rect, depth: 0, access }
            })
            // one out of view takes Focus and Reveal by its index
            .filter(|i| !is_empty(intersect(i.rect, r)))
            .collect()
    }
}

/// A button that opens a menu; as an overflow button it shows the "more" icon
/// only. Emits `Command(n)` for the chosen entry.
#[derive(Clone, Debug)]
pub struct MenuButton {
    label: String,
    icon: Option<Icon>,
    overflow: bool,
    kind: ButtonKind,
    entries: Vec<MenuEntry>,
    open: bool,
    baseline: bool,
}

impl MenuButton {
    /// A button with a label and a drop mark.
    pub fn new(label: &str, entries: Vec<MenuEntry>) -> MenuButton {
        MenuButton { label: label.into(), icon: None, overflow: false, kind: ButtonKind::default(), entries, open: false, baseline: false }
    }

    /// An icon-only "more" button; `name` is told to assistive technology and
    /// shown as a tooltip.
    pub fn overflow(name: &str, entries: Vec<MenuEntry>) -> MenuButton {
        MenuButton { overflow: true, icon: Some(Icon::More), ..MenuButton::new(name, entries) }
    }

    /// Emphasis of a labelled button.
    pub fn kind(mut self, kind: ButtonKind) -> MenuButton {
        self.kind = kind;
        self
    }

    /// Its menu in the baseline look: [`MenuPopup::baseline`].
    pub fn baseline(mut self, on: bool) -> MenuButton {
        self.baseline = on;
        self
    }

    /// Icon before the label, or the icon of an overflow button.
    pub fn icon(mut self, icon: Icon) -> MenuButton {
        self.icon = Some(icon);
        self
    }

    /// The entries, to change checks and enabled states.
    pub fn entries_mut(&mut self) -> &mut Vec<MenuEntry> {
        &mut self.entries
    }

    /// The menu is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn part(&self) -> Common {
        if self.overflow { Common::IconButton(IconButtonKind::Standard) } else { Common::Button(self.kind) }
    }

    fn show(&mut self, cx: &mut EventCx<'_>, mark: Option<bool>) {
        let popup = MenuPopup::new(self.entries.clone()).named(&self.label).baseline(self.baseline).marked(mark);
        cx.open(popup, MenuPopup::layer_below(cx.rect));
        self.open = true;
        cx.redraw();
    }
}

impl Widget for MenuButton {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        if self.overflow {
            return (cx.size(Size::IconButtonWidth), cx.size(Size::IconButton));
        }
        let side = cx.size(Size::ButtonIcon);
        let icon = if self.icon.is_some() { side + cx.size(Size::ButtonGap) } else { 0 };
        let w = icon + cx.env.width(TextRole::Button, &self.label) + 2 * cx.size(Size::ButtonPad) + side;
        (w.max(cx.size(Size::ButtonMin)), cx.size(Size::Button))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let st = cx.state.when(self.open, State::OPEN.with(State::PUSHED));
        let part = self.part();
        cx.common(part, r, st);
        let color = cx.label(part, st);
        if self.overflow {
            let side = cx.size(Size::IconButtonIcon);
            draw_icon(cx.target, self.icon.unwrap_or(Icon::More), cx.env.content(Part::Common(part), r, st), side, color, false);
            return;
        }
        let (pad, side) = (cx.size(Size::ButtonPad), cx.size(Size::ButtonIcon));
        let mut left = r[0] + pad;
        if let Some(icon) = self.icon {
            draw_icon(cx.target, icon, [left, r[1], left + side, r[3]], side, color, false);
            left += side + cx.size(Size::ButtonGap);
        }
        let mark = [r[2] - pad / 2 - side, r[1], r[2] - pad / 2, r[3]];
        cx.label_text(TextRole::Button, part, st, &self.label, [left, r[1], mark[0], r[3]], Align::Centre);
        let size = side - cx.px(4);
        draw_icon(cx.target, Icon::Chevron, mark, size, color, false);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { button: Button::Main, .. } | Event::Item(_) if self.open => {
                cx.close_owned();
                self.open = false;
                cx.redraw();
                true
            }
            Event::Down { button: Button::Main, .. } => {
                self.show(cx, None);
                true
            }
            Event::Key(Key::Enter | Key::Space | Key::Down, _) => {
                self.show(cx, Some(true));
                true
            }
            Event::Key(Key::Up, _) => {
                self.show(cx, Some(false));
                true
            }
            Event::Item(_) => {
                self.show(cx, Some(true));
                true
            }
            Event::Access(None, what @ (AccessAction::Expand | AccessAction::Collapse)) => {
                match (what, self.open) {
                    (AccessAction::Expand, false) => self.show(cx, Some(true)),
                    (AccessAction::Collapse, true) => {
                        cx.close_owned();
                        self.open = false;
                        cx.redraw();
                    }
                    _ => {}
                }
                true
            }
            Event::Layer(action) => {
                self.open = false;
                if let Action::Command(n) = action {
                    cx.emit(Action::Command(n));
                }
                cx.redraw();
                true
            }
            _ => false,
        }
    }

    fn tip(&self) -> Option<&str> {
        self.overflow.then_some(self.label.as_str())
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Button, &self.label);
        (a.popup, a.expanded) = (Some(Popup::Menu), Some(self.open));
        a
    }
}
