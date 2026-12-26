// SPDX-License-Identifier: MPL-2.0

//! A floating action button that opens a few actions like it. In a theme with a drawing for them they come over the button,
//! each one a button of its own, and it becomes the one that closes them; in the others it opens a menu.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, among, press, step};
use uui_controls::{Icon, draw_icon};
use uui_core::*;

use crate::{MenuEntry, MenuPopup};

/// Emits `Command(n)` for the chosen entry. Of an entry it shows the icon and the label: six at most, says the page of Material.
#[derive(Clone, Debug)]
pub struct FabMenu {
    icon: Icon,
    name: String,
    kind: FabKind,
    size: FabSize,
    entries: Vec<MenuEntry>,
    open: bool,
    /// Its actions are over it, and not in a menu.
    over: bool,
}

impl FabMenu {
    /// `name` says what the menu has.
    pub fn new(icon: Icon, name: &str, entries: Vec<MenuEntry>) -> FabMenu {
        FabMenu { icon, name: name.into(), kind: FabKind::default(), size: FabSize::default(), entries, open: false, over: false }
    }

    /// The colours: those of the open menu go with them.
    pub fn kind(mut self, kind: FabKind) -> FabMenu {
        self.kind = kind;
        self
    }

    /// The size of the closed one.
    pub fn size(mut self, size: FabSize) -> FabMenu {
        self.size = size;
        self
    }

    /// The menu is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The button that closes the menu, at the top and at the end of the place of the closed one.
    fn close_at(m: FabMenuMeasures, r: Rect) -> Rect {
        [(r[2] - m.close).max(r[0]), r[1], r[2], (r[1] + m.close).min(r[3])]
    }

    fn show(&mut self, cx: &mut EventCx<'_>, mark: bool) {
        let entries: Vec<_> = self.entries.iter().filter(|e| !e.separator).cloned().collect();
        let own = cx.env.fab_menu().filter(|m| {
            let n = entries.len() as i32;
            // over the button, or nowhere
            cx.rect[1] - cx.room[1] >= n * (m.item + m.gap) + m.space && entries.iter().all(|e| e.submenu.is_empty())
        });
        self.over = own.is_some();
        match own {
            Some(m) => {
                let r = cx.rect;
                let wide = entries.iter().map(|e| FabMenuPopup::width(cx.env, m, e)).max().unwrap_or(0);
                let popup = FabMenuPopup { start: r[2] - wide < cx.room[0], active: if mark { step(entries.len(), None, true, |_| true) } else { None }, entries, name: self.name.clone(), kind: self.kind, track: Track::default() };
                cx.open(popup, Layer { anchor: Anchor::Above([r[0], r[1] - m.space, r[2], r[3]]), modal: false, light: true, takes_focus: true });
            }
            None => cx.open(MenuPopup::new(self.entries.clone()).named(&self.name).marked(mark.then_some(true)), MenuPopup::layer_below(cx.rect)),
        }
        self.open = true;
        cx.redraw();
    }

    fn hide(&mut self, cx: &mut EventCx<'_>) {
        cx.close_owned();
        self.open = false;
        cx.redraw();
    }
}

impl Widget for FabMenu {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let side = cx.env.fab(self.size).side;
        (side, side)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        if let Some(m) = cx.env.fab_menu().filter(|_| self.open && self.over) {
            let (part, r) = (Common::FabMenuClose(self.kind), FabMenu::close_at(m, cx.rect));
            cx.common(part, r, cx.state);
            let color = cx.label(part, cx.state);
            draw_icon(cx.target, Icon::Close, r, m.close_icon, color, false);
            return;
        }
        let part = if (self.kind, self.size) == Default::default() { Common::Fab } else { Common::FormedFab(self.kind, self.size) };
        cx.common(part, cx.rect, cx.state.when(self.open, State::PUSHED));
        let (color, side) = (cx.label(part, cx.state), cx.env.fab(self.size).icon);
        draw_icon(cx.target, self.icon, cx.rect, side, color, false);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Key(Key::Up | Key::Down, _) if !self.open => self.show(cx, true),
            Event::Access(None, what @ (AccessAction::Expand | AccessAction::Collapse)) => match (what, self.open) {
                (AccessAction::Expand, false) => self.show(cx, true),
                (AccessAction::Collapse, true) => self.hide(cx),
                _ => {}
            },
            Event::Layer(action) => {
                self.open = false;
                if let Action::Command(n) = action {
                    cx.emit(Action::Command(n));
                }
                cx.redraw();
            }
            _ => match press(event) {
                Some(true) if self.open => self.hide(cx),
                Some(true) => self.show(cx, matches!(event, Event::Key(..))),
                Some(false) => {}
                None => return false,
            },
        }
        true
    }

    fn tip(&self) -> Option<&str> {
        (!self.open).then_some(self.name.as_str())
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Button, &self.name);
        (a.popup, a.expanded) = (Some(Popup::Menu), Some(self.open));
        a
    }
}

/// The open actions.
struct FabMenuPopup {
    entries: Vec<MenuEntry>,
    name: String,
    kind: FabKind,
    active: Option<usize>,
    track: Track,
    /// Aligned to the start: there is no room before the button.
    start: bool,
}

impl FabMenuPopup {
    fn rects(&self, env: &mut Env, r: Rect) -> Vec<Rect> {
        let Some(m) = env.fab_menu() else { return Vec::new() };
        self.entries
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let y = r[1] + i as i32 * (m.item + m.gap);
                let w = FabMenuPopup::width(env, m, e).min(r[2] - r[0]);
                let x = if self.start { r[0] } else { r[2] - w };
                [x, y, x + w, y + m.item]
            })
            .collect()
    }

    fn width(env: &mut Env, m: FabMenuMeasures, e: &MenuEntry) -> i32 {
        e.icon.map_or(0, |_| m.icon + m.icon_gap) + env.width(m.text, &e.label) + 2 * m.pad
    }

    fn choose(&self, cx: &mut EventCx<'_>, i: usize) {
        if let Some(e) = self.entries.get(i).filter(|e| e.enabled) {
            cx.emit(Action::Command(e.command));
            cx.close();
        }
    }
}

impl Widget for FabMenuPopup {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let Some(m) = cx.env.fab_menu() else { return (0, 0) };
        let w = self.entries.iter().map(|e| FabMenuPopup::width(cx.env, m, e)).max().unwrap_or(0);
        (w.min(max.0), self.entries.len() as i32 * (m.item + m.gap) - m.gap)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let Some(m) = cx.env.fab_menu() else { return };
        let (rects, base, part) = (self.rects(cx.env, cx.rect), cx.state.only(State::ACTIVE), Common::FabMenuItem(self.kind));
        for (i, (e, r)) in self.entries.iter().zip(rects).enumerate() {
            let st = self.track.state(cx.state, base.when(!e.enabled, State::DISABLED).when(self.active == Some(i), State::FOCUSED), i);
            cx.common(part, r, st);
            let color = cx.label(part, st);
            let mut x = r[0] + m.pad;
            if let Some(icon) = e.icon {
                draw_icon(cx.target, icon, [x, r[1], x + m.icon, r[3]], m.icon, color, false);
                x += m.icon + m.icon_gap;
            }
            cx.label_text(m.text, part, st, &e.label, [x, r[1], r[2] - m.pad, r[3]], Align::Start);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rects = self.rects(cx.env, cx.rect);
        if let Some(pointer) = self.track.pointer(cx, event, among(&rects)) {
            match pointer {
                Pointer::Activate(i) => self.choose(cx, i),
                // between two of them is outside
                Pointer::Pass if matches!(event, Event::Down { .. }) => {
                    cx.emit(Action::Dismiss);
                    cx.close();
                }
                _ => {}
            }
            return true;
        }
        let n = self.entries.len();
        match event {
            Event::Key(key, mods) => {
                let to = match key {
                    Key::Escape => {
                        cx.emit(Action::Dismiss);
                        cx.close();
                        return true;
                    }
                    Key::Enter | Key::Space => {
                        if let Some(i) = self.active {
                            self.choose(cx, i);
                        }
                        return true;
                    }
                    Key::Tab => step(n, self.active, !mods.shift, |_| true),
                    Key::Down => step(n, self.active, true, |_| true),
                    Key::Up => step(n, self.active, false, |_| true),
                    Key::Home => step(n, None, true, |_| true),
                    Key::End => step(n, None, false, |_| true),
                    _ => return false,
                };
                self.active = to;
            }
            Event::Item(i) => self.choose(cx, i),
            Event::Access(Some(i), AccessAction::Focus) if i < n => self.active = Some(i),
            _ => return false,
        }
        cx.redraw();
        true
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Menu, &self.name);
        a.active_item = self.active;
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let n = self.entries.len() as u32;
        let rects = self.rects(env, r);
        self.entries
            .iter()
            .zip(rects)
            .enumerate()
            .map(|(index, (e, rect))| {
                let mut access = Access::new(Role::MenuItem, &e.label);
                access.disabled = !e.enabled;
                access.position = Some((index as u32 + 1, n));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}
