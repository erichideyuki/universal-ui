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

use uui_controls::items::{Pointer, Track, Typed, among, step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{contains, intersect};
use uui_core::*;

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
    name: String,
}

/// Smallest width of a menu (our choice).
const MIN_WIDTH: i32 = 120;

impl MenuPopup {
    /// A menu with no entry marked.
    pub fn new(entries: Vec<MenuEntry>) -> MenuPopup {
        MenuPopup { entries, active: None, track: Track::default(), typed: Typed::default(), open_sub: None, bar: ScrollBar::default(), in_bar: false, child: false, name: String::new() }
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> MenuPopup {
        self.name = name.into();
        self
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

    fn height_of(env: &Env, e: &MenuEntry) -> i32 {
        env.style.size(if e.separator { Size::MenuSeparator } else { Size::MenuItem })
    }

    fn content(&self, env: &Env) -> i32 {
        self.entries.iter().map(|e| Self::height_of(env, e)).sum::<i32>() + 2 * env.style.size(Size::MenuPad)
    }

    /// Rectangle of each entry in a popup at `r`.
    fn rows(&self, env: &Env, r: Rect) -> Vec<Rect> {
        let pad = env.style.size(Size::MenuPad);
        let content = self.content(env);
        let right = r[2] - pad - self.bar.thickness(env, r, content);
        let mut y = r[1] + pad - self.bar.offset(r, content);
        self.entries
            .iter()
            .map(|e| {
                let h = Self::height_of(env, e);
                y += h;
                [r[0] + pad, y - h, right, y]
            })
            .collect()
    }

    fn mark(&mut self, cx: &mut EventCx<'_>, i: Option<usize>) {
        self.active = i;
        if let Some(i) = i {
            let pad = cx.size(Size::MenuPad);
            let top: i32 = self.entries[..i].iter().map(|e| Self::height_of(cx.env, e)).sum::<i32>() + pad;
            let content = self.content(cx.env);
            self.bar.show(cx.rect, content, top - pad, top + Self::height_of(cx.env, &self.entries[i]) + pad);
        }
        cx.redraw();
    }

    fn open(&mut self, cx: &mut EventCx<'_>, i: usize, keyboard: bool) {
        let e = &self.entries[i];
        if !e.enabled || e.submenu.is_empty() || self.open_sub == Some(i) {
            return;
        }
        let mut sub = MenuPopup::new(e.submenu.clone()).named(&e.label);
        sub.child = true;
        sub.in_bar = self.in_bar;
        if keyboard {
            sub = sub.active_first();
        }
        let r = self.rows(cx.env, cx.rect)[i];
        let pad = cx.size(Size::MenuPad);
        cx.close_owned();
        cx.open(sub, Layer { anchor: Anchor::Beside([cx.rect[0], r[1] - pad, cx.rect[2], r[3]]), modal: false, light: true, takes_focus: true });
        self.open_sub = Some(i);
        cx.redraw();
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

    fn accessible(&self, i: usize) -> Access {
        let e = &self.entries[i];
        let mut a = Access::new(Role::MenuItem, &e.label);
        a.checked = e.checked.map(Checked::from);
        a.disabled = !e.enabled;
        a.value = e.shortcut.clone();
        a.expanded = (!e.submenu.is_empty()).then_some(self.open_sub == Some(i));
        a
    }
}

impl Widget for MenuPopup {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let (mut label, mut short, mut arrow) = (0, 0, 0);
        for e in &self.entries {
            label = label.max(cx.env.width(TextRole::Menu, &e.label));
            if let Some(s) = &e.shortcut {
                short = short.max(cx.env.width(TextRole::Menu, s) + 2 * cx.size(Size::Gap));
            }
            if !e.submenu.is_empty() {
                arrow = cx.size(Size::MenuItem);
            }
        }
        let w = 2 * cx.size(Size::MenuPad) + cx.size(Size::MenuLead) + label + short + arrow + 2 * cx.size(Size::Gap);
        (w.max(MIN_WIDTH), self.content(cx.env))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.only(State::ACTIVE);
        cx.part(Part::MenuPopup, r, base);
        let content = self.content(cx.env);
        let (lead, gap, pad) = (cx.size(Size::MenuLead), cx.size(Size::Gap), cx.size(Size::MenuPad));
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, [r[0], r[1] + pad.min(1), r[2], r[3] - pad.min(1)]));
        for (i, (e, q)) in self.entries.iter().zip(self.rows(cx.env, r)).enumerate() {
            if e.separator {
                cx.part(Part::MenuSeparator, q, base);
                continue;
            }
            let st = base
                .when(!e.enabled, State::DISABLED)
                .when(self.active == Some(i) || self.open_sub == Some(i), State::SELECTED.with(State::HOT))
                .when(e.checked == Some(true), State::CHECKED)
                .when(self.open_sub == Some(i), State::OPEN);
            cx.part(Part::MenuItem, q, st.without(State::CHECKED));
            let color = cx.env.label(Part::MenuItem, st.without(State::CHECKED));
            let side = q[3] - q[1];
            let mark = [q[0], q[1], q[0] + lead.min(q[2] - q[0]), q[3]];
            if e.checked == Some(true) {
                let inset = [mark[0] + (lead - side).max(0) / 2 + 2, q[1] + 2, mark[0] + (lead + side).min(2 * lead) / 2 - 2, q[3] - 2];
                if !cx.try_part(Part::MenuCheck, inset, st) {
                    draw_icon(cx.target, Icon::Check, inset, side - 6, color, false);
                }
            } else if let Some(icon) = e.icon {
                let size = cx.size(Size::Icon).min(side - 2);
                draw_icon(cx.target, icon, mark, size, color, false);
            }
            let arrow = if e.submenu.is_empty() { gap } else { side };
            let end = q[2] - arrow;
            let text = [q[0] + lead, q[1], end, q[3]];
            cx.env.label_text(cx.target, TextRole::Menu, Part::MenuItem, st.without(State::CHECKED), &e.label, text, Align::Start);
            if let Some(s) = &e.shortcut {
                let dim = if st.has(State::SELECTED) || !e.enabled { color } else { cx.color(ColorRole::TextDim) };
                cx.text(TextRole::Menu, s, text, Align::End, dim);
            }
            if !e.submenu.is_empty() {
                let box_ = [end, q[1], q[2], q[3]];
                let inner = [box_[0] + 4, box_[1] + 4, box_[2] - 4, box_[3] - 4];
                if !cx.try_part(Part::MenuArrow, inner, st) {
                    draw_icon(cx.target, Icon::Right, box_, side - 4, color, false);
                }
            }
        }
        cx.target.set_clip(old);
        self.bar.paint(cx, r, content);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let content = self.content(cx.env);
        if let Some(used) = self.bar.event(cx.env, cx.rect, content, event)
            && !matches!(event, Event::Key(..))
        {
            cx.redraw();
            return used;
        }
        let rows = self.rows(cx.env, cx.rect);
        let (view, entries) = (cx.rect, &self.entries);
        let at = |x, y| if contains(view, x, y) { among(&rows)(x, y).filter(|i| !entries[*i].separator) } else { None };
        if let Some(pointer) = self.track.pointer(cx, event, at) {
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
                    cx.redraw();
                }
                _ => {}
            }
            if event == Event::Leave && self.open_sub.is_none() {
                self.active = None;
            }
            return true;
        }
        match event {
            Event::Item(i) if i < self.entries.len() => {
                self.choose(cx, i, true);
                true
            }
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
                    Action::Dismiss => self.open_sub = None,
                    other => {
                        cx.emit(other);
                        cx.close();
                    }
                }
                cx.redraw();
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Menu, &self.name);
        a.active_item = self.active;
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
                AccessItem { index, rect, access }
            })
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
}

impl MenuButton {
    /// A button with a label and a drop mark.
    pub fn new(label: &str, entries: Vec<MenuEntry>) -> MenuButton {
        MenuButton { label: label.into(), icon: None, overflow: false, kind: ButtonKind::Outlined, entries, open: false }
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
        let popup = MenuPopup::new(self.entries.clone()).named(&self.label).marked(mark);
        cx.open(popup, MenuPopup::layer_below(cx.rect));
        self.open = true;
        cx.redraw();
    }
}

impl Widget for MenuButton {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        if self.overflow {
            let side = cx.size(Size::IconButton);
            return (side, side);
        }
        let icon = if self.icon.is_some() { cx.size(Size::Icon) + cx.size(Size::Gap) } else { 0 };
        let w = icon + cx.env.width(TextRole::Button, &self.label) + 2 * cx.size(Size::ButtonPad) + cx.size(Size::Icon);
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
        let side = cx.size(Size::Icon);
        if self.overflow {
            draw_icon(cx.target, self.icon.unwrap_or(Icon::More), cx.env.content(Part::Common(part), r, st), side, color, false);
            return;
        }
        let pad = cx.size(Size::ButtonPad);
        let mut left = r[0] + pad;
        if let Some(icon) = self.icon {
            draw_icon(cx.target, icon, [left, r[1], left + side, r[3]], side, color, false);
            left += side + cx.size(Size::Gap);
        }
        let mark = [r[2] - pad / 2 - side, r[1], r[2] - pad / 2, r[3]];
        cx.label_text(TextRole::Button, part, st, &self.label, [left, r[1], mark[0], r[3]], Align::Centre);
        draw_icon(cx.target, Icon::Chevron, mark, side - 4, color, false);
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
        a.expanded = Some(self.open);
        a
    }
}
