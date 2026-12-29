// SPDX-License-Identifier: MPL-2.0

//! Menu bar (WAI-ARIA "Menu and Menubar" pattern). The menus themselves are
//! `uui_overlays::MenuPopup`. Those that do not fit go to a "…" menu at the end.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Track, Typed, key_step, step};
use uui_core::shape::{contains, is_empty};
use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};

use crate::kept::{Kept, painted, place, repaint};

/// A title of the bar and its entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    /// Title.
    pub title: String,
    /// What it offers.
    pub entries: Vec<MenuEntry>,
    /// For a title that opens nothing: what it tells when it is pressed.
    pub command: Option<u32>,
}

impl Menu {
    /// A menu of the bar.
    pub fn new(title: &str, entries: Vec<MenuEntry>) -> Menu {
        Menu { title: title.into(), entries, command: None }
    }

    /// A title that opens nothing: a press, Enter, Space or Down on it tells `Command(n)`. When the pointer or an arrow
    /// comes to it from an open menu, that menu closes and the title only gets the keyboard.
    pub fn command(title: &str, command: u32) -> Menu {
        Menu { title: title.into(), entries: Vec::new(), command: Some(command) }
    }
}

/// A row of menu titles. Emits `Command(n)` for the chosen entry.
#[derive(Clone, Debug, Default)]
pub struct MenuBar {
    menus: Vec<Menu>,
    name: String,
    active: usize,
    open: Option<usize>,
    track: Track,
    typed: Typed,
    focused: bool,
    baseline: bool,
    bare: bool,
    /// A title without a menu that the owner has something open for.
    opened: Option<usize>,
    /// A key of the owner, told by the menus of the bar.
    key: Option<(Key, Mods, u32)>,
    places: Kept<Vec<Rect>>,
}

const DOTS: &str = "…";

impl MenuBar {
    /// A bar with these menus.
    pub fn new(menus: Vec<Menu>) -> MenuBar {
        MenuBar { menus, ..MenuBar::default() }
    }

    /// Its menus in the baseline look: [`MenuPopup::baseline`].
    pub fn baseline(mut self, on: bool) -> MenuBar {
        self.baseline = on;
        self
    }

    /// Paints no background of its own, for a bar on something else.
    pub fn bare(mut self) -> MenuBar {
        self.bare = true;
        self
    }

    /// Draws the title `i` as open: for a [`Menu::command`] whose owner has something open for it.
    pub fn set_opened(&mut self, i: Option<usize>) {
        self.opened = i;
    }

    /// A key that the owner hears also while a menu of the bar is open: [`MenuPopup::on_key`].
    pub fn on_key(mut self, key: Key, mods: Mods, command: u32) -> MenuBar {
        self.key = Some((key, mods, command));
        self
    }

    /// Accessible name, in place of [`Words::menu_bar`].
    pub fn named(mut self, name: &str) -> MenuBar {
        self.name = name.into();
        self
    }

    /// The menus, to change checks and enabled states.
    pub fn menus_mut(&mut self) -> &mut Vec<Menu> {
        self.places.clear();
        &mut self.menus
    }

    /// The menu that is open.
    pub fn open_menu(&self) -> Option<usize> {
        self.open
    }

    /// Height of the bar.
    pub(crate) fn height(env: &Env) -> i32 {
        env.row(Size::MenuBar, TextRole::Menu)
    }

    fn width(env: &mut Env, title: &str) -> i32 {
        env.width(TextRole::Menu, title) + 2 * env.size(Size::Gap)
    }

    /// The titles, empty for those that do not fit, and the "…" one last, empty
    /// when all of them do.
    fn rects(&self, env: &mut Env, r: Rect) -> Rc<Vec<Rect>> {
        self.places.get(r, || {
            let mut widths: Vec<i32> = self.menus.iter().map(|m| MenuBar::width(env, &m.title)).collect();
            let over = r[0] + widths.iter().sum::<i32>() - r[2];
            if self.bare && over > 0 {
                // the space around the titles goes before one of them does
                let less = (over + widths.len() as i32 - 1) / widths.len() as i32;
                if less <= env.size(Size::Gap) {
                    widths.iter_mut().for_each(|w| *w -= less);
                }
            }
            let more = if r[0] + widths.iter().sum::<i32>() > r[2] { MenuBar::width(env, DOTS) } else { 0 };
            let (mut x, mut full) = (r[0], false);
            let mut rects: Vec<Rect> = Vec::with_capacity(widths.len() + 1);
            for w in widths {
                full |= x + w > r[2] - more;
                rects.push(if full { [0; 4] } else { [x, r[1], x + w, r[3]] });
                x += if full { 0 } else { w };
            }
            rects.push(if full { [x, r[1], (x + more).min(r[2]), r[3]] } else { [0; 4] });
            rects
        })
    }

    /// The title the keyboard is on: "…" when it is in there.
    fn current(&self, rects: &[Rect]) -> usize {
        (self.active..rects.len()).find(|i| !is_empty(rects[*i])).unwrap_or(0)
    }

    fn title(&self, i: usize) -> &str {
        self.menus.get(i).map_or(DOTS, |m| &m.title)
    }

    /// The title under the pointer.
    fn light(&mut self, cx: &mut EventCx<'_>, rects: &[Rect], now: Option<usize>) {
        if now != self.track.hot {
            for i in self.track.hot.into_iter().chain(now) {
                cx.redraw_in(place(rects, i));
            }
            self.track.hot = now;
        }
    }

    /// Moves the keyboard to a title, and tells which menu is open.
    fn set(&mut self, cx: &mut EventCx<'_>, active: usize, open: Option<usize>) {
        let rects = self.rects(cx.env, cx.rect);
        for i in [Some(self.current(&rects)), self.open, Some(active), open].into_iter().flatten() {
            if let Some(q) = rects.get(i) {
                repaint(cx, *q);
            }
        }
        (self.active, self.open) = (active, open);
    }

    /// What title `i` tells, if it is one that opens nothing.
    fn told(&self, i: usize) -> Option<u32> {
        self.menus.get(i).and_then(|m| m.command)
    }

    /// The keyboard or the pointer came to title `i` while a menu is open: its menu opens, and one that opens nothing
    /// only gets the keyboard.
    fn go(&mut self, cx: &mut EventCx<'_>, i: usize, mark: Option<bool>) {
        if self.told(i).is_some() {
            cx.close_owned();
            self.set(cx, i, None);
        } else {
            self.show(cx, i, mark);
        }
    }

    /// Title `i` is pressed.
    fn act(&mut self, cx: &mut EventCx<'_>, i: usize, mark: Option<bool>) {
        self.go(cx, i, mark);
        if let Some(command) = self.told(i) {
            cx.emit(Action::Command(command));
        }
    }

    fn show(&mut self, cx: &mut EventCx<'_>, i: usize, mark: Option<bool>) {
        let rects = self.rects(cx.env, cx.rect);
        let r = place(&rects, i);
        if is_empty(r) {
            return;
        }
        let (entries, name) = match self.menus.get(i) {
            Some(m) => (m.entries.clone(), &*m.title),
            None => {
                let hidden = self.menus.iter().zip(&*rects).filter(|(_, r)| is_empty(**r)).map(|(m, _)| m);
                let entry = |m: &Menu| match m.command {
                    Some(command) => MenuEntry::new(command, &m.title),
                    None => MenuEntry::new(0, &m.title).enabled(!m.entries.is_empty()).submenu(m.entries.clone()),
                };
                (hidden.map(entry).collect(), &*cx.env.words.more)
            }
        };
        let mut popup = MenuPopup::new(entries).named(name).in_menu_bar().baseline(self.baseline).marked(mark);
        if let Some((key, mods, command)) = self.key {
            popup = popup.on_key(key, mods, command);
        }
        cx.close_owned();
        cx.open(popup, MenuPopup::layer_below(r));
        self.set(cx, i, Some(i));
    }
}

impl Widget for MenuBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let w: i32 = self.menus.iter().map(|m| MenuBar::width(cx.env, &m.title)).sum();
        (w.min(max.0), MenuBar::height(cx.env))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.places.clear();
        self.rects(cx.env, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        if !self.bare {
            cx.part(Part::MenuBar, r, still);
        }
        let rects = self.rects(cx.env, r);
        let active = self.current(&rects);
        for (i, &q) in rects.iter().enumerate() {
            if !painted(cx, q) {
                continue;
            }
            let focus = cx.state.has(State::FOCUSED) && i == active;
            let state = self.track.state(cx.state, still, i).when(self.open == Some(i) || self.opened == Some(i), State::OPEN).when(focus, State::FOCUSED.with(State::HOT));
            cx.common(Common::MenuTitle, q, state);
            cx.env.label_text(cx.target, TextRole::Menu, Part::Common(Common::MenuTitle), state, self.title(i), q, Align::Centre);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rects = self.rects(cx.env, cx.rect);
        let at = |x, y| rects.iter().position(|r| contains(*r, x, y));
        let (n, active) = (rects.len(), self.current(&rects));
        let can = |i: usize| !is_empty(rects[i]);
        match event {
            Event::Down { x, y, button: Button::Main, .. } => {
                let Some(i) = at(x, y) else { return false };
                if self.open == Some(i) {
                    cx.close_owned();
                    self.set(cx, i, None);
                } else {
                    self.act(cx, i, None);
                }
            }
            Event::Move { x, y } => {
                let now = at(x, y);
                self.light(cx, &rects, now);
                if let (Some(i), Some(open)) = (now, self.open)
                    && i != open
                {
                    self.go(cx, i, None);
                }
            }
            Event::Leave => self.light(cx, &rects, None),
            Event::Up { .. } => {}
            Event::Focus(on) => self.focused = on,
            Event::Item(i) if self.open == Some(i) => {
                cx.close_owned();
                self.set(cx, i, None);
            }
            Event::Access(Some(i), what) if i < n && can(i) => match what {
                AccessAction::Expand | AccessAction::Collapse if self.told(i).is_some() => return false,
                AccessAction::Focus => {
                    cx.close_owned();
                    self.set(cx, i, None);
                }
                AccessAction::Expand => {
                    if self.open != Some(i) {
                        self.show(cx, i, Some(true));
                    }
                }
                AccessAction::Collapse => {
                    if self.open == Some(i) {
                        cx.close_owned();
                        self.set(cx, i, None);
                    }
                }
                _ => return false,
            },
            Event::Item(i) if i < n => self.act(cx, i, Some(true)),
            Event::Key(key, m) if !(m.ctrl || m.alt || m.meta) => {
                match key {
                    Key::Enter | Key::Space | Key::Down => self.act(cx, active, Some(true)),
                    Key::Up if self.told(active).is_some() => {}
                    Key::Up => self.show(cx, active, Some(false)),
                    _ => match key_step(key, Key::Left, Key::Right, n, Some(active), can) {
                        Some(i) => self.set(cx, i, self.open),
                        None => return false,
                    },
                }
            }
            Event::Text(c) => {
                let found = self.typed.find(cx.env.clock, c, Some(active), n, |i| self.menus.get(i).filter(|_| can(i)).map(|m| m.title.as_str()));
                let Some(i) = found else { return false };
                self.set(cx, i, self.open);
            }
            Event::Layer(action) => match action {
                // the popup closed itself to ask for the neighbour menu
                Action::Value(d) => {
                    let from = Some(self.open.unwrap_or(active));
                    if let Some(i) = step(n, from, d > 0, can) {
                        self.go(cx, i, Some(true));
                    }
                }
                Action::Command(c) => {
                    // an entry that stays leaves its menu open; those in "…" are of any menu
                    let open = self.open.filter(|i| {
                        let of = self.menus.get_mut(*i);
                        match of {
                            Some(m) => MenuEntry::stayed(&mut m.entries, c),
                            None => self.menus.iter_mut().any(|m| MenuEntry::stayed(&mut m.entries, c)),
                        }
                    });
                    self.set(cx, active, open);
                    cx.emit(Action::Command(c));
                }
                _ => self.set(cx, active, None),
            },
            _ => return false,
        }
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        let active_item = Some(self.places.last().map_or(self.active, |p| self.current(&p)));
        Access { active_item, vertical: Some(false), ..Access::new(Role::MenuBar, &self.name) }
    }

    fn access_in(&self, env: &Env) -> Access {
        let mut a = self.access();
        if a.name.is_empty() {
            a.name = env.words.menu_bar.clone();
        }
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let rects = self.rects(env, r);
        let shown: Vec<(usize, Rect)> = rects.iter().copied().enumerate().filter(|(_, q)| !is_empty(*q)).collect();
        shown
            .iter()
            .enumerate()
            .map(|(k, &(index, rect))| {
                let mut access = Access::new(Role::MenuItem, self.menus.get(index).map_or(&*env.words.more, |m| &m.title));
                if self.told(index).is_none() {
                    (access.popup, access.expanded) = (Some(Popup::Menu), Some(self.open == Some(index)));
                }
                access.position = Some((k as u32 + 1, shown.len() as u32));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}
