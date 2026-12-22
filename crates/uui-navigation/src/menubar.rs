// SPDX-License-Identifier: MPL-2.0

//! Menu bar (WAI-ARIA "Menu and Menubar" pattern). The menus themselves are
//! `uui_overlays::MenuPopup`.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Track, Typed, key_step, step};
use uui_core::shape::contains;
use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};


/// A title of the bar and its entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    /// Title.
    pub title: String,
    /// What it offers.
    pub entries: Vec<MenuEntry>,
}

impl Menu {
    /// A menu of the bar.
    pub fn new(title: &str, entries: Vec<MenuEntry>) -> Menu {
        Menu { title: title.into(), entries }
    }
}

/// A row of menu titles. Emits `Command(n)` for the chosen entry.
#[derive(Clone, Debug, Default)]
pub struct MenuBar {
    menus: Vec<Menu>,
    active: usize,
    open: Option<usize>,
    track: Track,
    typed: Typed,
    focused: bool,
}

impl MenuBar {
    /// A bar with these menus.
    pub fn new(menus: Vec<Menu>) -> MenuBar {
        MenuBar { menus, ..MenuBar::default() }
    }

    /// The menus, to change checks and enabled states.
    pub fn menus_mut(&mut self) -> &mut Vec<Menu> {
        &mut self.menus
    }

    /// The menu that is open.
    pub fn open_menu(&self) -> Option<usize> {
        self.open
    }

    fn rects(&self, env: &mut Env, r: Rect) -> Vec<Rect> {
        let pad = env.style.size(Size::Gap);
        let mut x = r[0];
        self.menus
            .iter()
            .map(|m| {
                let w = env.width(TextRole::Menu, &m.title) + 2 * pad;
                x += w;
                [(x - w).min(r[2]), r[1], x.min(r[2]), r[3]]
            })
            .collect()
    }

    fn show(&mut self, cx: &mut EventCx<'_>, i: usize, mark: Option<bool>) {
        let Some(menu) = self.menus.get(i) else { return };
        let popup = MenuPopup::new(menu.entries.clone()).named(&menu.title).in_menu_bar().marked(mark);
        let r = self.rects(cx.env, cx.rect)[i];
        cx.close_owned();
        cx.open(popup, MenuPopup::layer_below(r));
        (self.active, self.open) = (i, Some(i));
        cx.redraw();
    }
}

impl Widget for MenuBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let pad = cx.size(Size::Gap);
        let w: i32 = self.menus.iter().map(|m| cx.env.width(TextRole::Menu, &m.title) + 2 * pad).sum();
        (w.min(max.0), cx.size(Size::MenuBar))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        cx.part(Part::MenuBar, r, still);
        for (i, (m, q)) in self.menus.iter().zip(self.rects(cx.env, r)).enumerate() {
            let focus = cx.state.has(State::FOCUSED) && i == self.active;
            let state = self.track.state(cx.state, still, i).when(self.open == Some(i), State::OPEN).when(focus, State::FOCUSED.with(State::HOT));
            cx.common(Common::MenuTitle, q, state);
            cx.env.label_text(cx.target, TextRole::Menu, Part::Common(Common::MenuTitle), state, &m.title, q, Align::Centre);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rects = self.rects(cx.env, cx.rect);
        let at = |x, y| rects.iter().position(|r| contains(*r, x, y));
        let n = self.menus.len();
        match event {
            Event::Down { x, y, button: Button::Main, .. } => {
                let Some(i) = at(x, y) else { return false };
                if self.open == Some(i) {
                    cx.close_owned();
                    self.open = None;
                } else {
                    self.show(cx, i, None);
                }
            }
            Event::Move { x, y } => {
                let now = at(x, y);
                if now != self.track.hot {
                    self.track.hot = now;
                    cx.redraw();
                }
                if let (Some(i), Some(open)) = (now, self.open)
                    && i != open
                {
                    self.show(cx, i, None);
                }
            }
            Event::Leave => self.track.hot = None,
            Event::Up { .. } => {}
            Event::Focus(on) => self.focused = on,
            Event::Item(i) if self.open == Some(i) => {
                cx.close_owned();
                self.open = None;
            }
            Event::Item(i) if i < n => self.show(cx, i, Some(true)),
            Event::Key(key, m) if !(m.ctrl || m.alt || m.meta) => {
                match key {
                    Key::Enter | Key::Space | Key::Down => self.show(cx, self.active, Some(true)),
                    Key::Up => self.show(cx, self.active, Some(false)),
                    _ => match key_step(key, Key::Left, Key::Right, n, Some(self.active), |_| true) {
                        Some(i) => self.active = i,
                        None => return false,
                    },
                }
            }
            Event::Text(c) => {
                let found = self.typed.find(cx.env.clock, c, Some(self.active), n, |i| Some(self.menus[i].title.as_str()));
                let Some(i) = found else { return false };
                self.active = i;
            }
            Event::Layer(action) => match action {
                // the popup closed itself to ask for the neighbour menu
                Action::Value(d) => {
                    let from = Some(self.open.unwrap_or(self.active));
                    if let Some(i) = step(n, from, d > 0, |_| true) {
                        self.show(cx, i, Some(true));
                    }
                }
                Action::Command(c) => {
                    self.open = None;
                    cx.emit(Action::Command(c));
                }
                _ => self.open = None,
            },
            _ => return false,
        }
        cx.redraw();
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: Some(self.active), ..Access::new(Role::MenuBar, "") }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let total = self.menus.len() as u32;
        self.rects(env, r)
            .into_iter()
            .zip(&self.menus)
            .enumerate()
            .map(|(index, (rect, m))| {
                let mut access = Access::new(Role::MenuItem, &m.title);
                access.expanded = Some(self.open == Some(index));
                access.position = Some((index as u32 + 1, total));
                AccessItem { index, rect, access }
            })
            .collect()
    }
}
