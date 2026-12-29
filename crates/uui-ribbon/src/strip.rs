// SPDX-License-Identifier: MPL-2.0

//! The tabs, or the bar of menus over the toolbars. It holds a [`Tabs`] and a [`MenuBar`] and hands them what comes to
//! it; what they tell it takes back.

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use uui_controls::items::step;
use uui_core::shape::{contains, is_empty};
use uui_core::*;
use uui_navigation::{Menu, MenuBar, TabItem, Tabs};
use uui_overlays::MenuPopup;

use crate::ends::paint_back;
use crate::model::{LiveMenu, Opening, OverBars};
use crate::panel::Panel;
use crate::ribbon::{Act, BASE, FORM_KEY, Shared, hearing, moved};
use crate::tools::Opened;

/// The tab is chosen: it shows its groups, opens its screen or its menu. `anchor` is where a menu goes. Gives what was
/// opened, for the owner to know.
pub(crate) fn select_tab(shared: &Rc<Shared>, cx: &mut EventCx<'_>, i: usize, anchor: Rect, keyboard: bool) -> Option<Opened> {
    if shared.screen.get() == Some(i) {
        shared.back(cx);
        return None;
    }
    let t = &shared.tabs[i];
    if shared.is_empty_tab(i) || !shared.shows_tab(i) {
        return None;
    }
    let left = shared.leave_screen(cx);
    if left {
        shared.touch(cx);
        cx.relayout();
    }
    if shared.opens_screen(i) {
        shared.visit(cx, i);
        return None;
    }
    if matches!(t.what, Opening::Groups(_)) {
        if shared.is_ribbon() {
            if left {
                shared.tab.set(i);
                shared.changed(cx);
            } else if shared.tab.get() != i {
                shared.turn_to(cx.env, i);
                shared.changed(cx);
            }
            return None;
        }
        if t.over == OverBars::Open {
            open_over(shared, cx, i, anchor);
            return Some(Opened::Panel);
        }
    }
    if let Some(LiveMenu(command, live)) = &t.live {
        // it may have been asked for already, to know whether to open it
        let answer = shared.answered.take().filter(|a| a.0 == i).map_or_else(|| shared.entries_now(live), |a| a.1);
        return shared.open_entries(cx, answer, (*command, &t.label), (MenuPopup::layer_below(anchor), anchor), keyboard);
    }
    let entries = crate::menus::tab_menu(shared, cx.env, i);
    cx.close_owned();
    cx.open(hearing(MenuPopup::new(entries).named(&t.label)), MenuPopup::layer_below(anchor));
    Some(Opened::Menu(None))
}

/// The groups of a tab over the document, as wide as the ribbon.
fn open_over(shared: &Rc<Shared>, cx: &mut EventCx<'_>, tab: usize, tab_rect: Rect) {
    let origin = shared.origin(cx);
    let (strip, width) = {
        let geo = shared.geo.borrow();
        (geo.strip, geo.size.0)
    };
    let line = cx.env.stroke(1);
    let foot = origin.1 + strip[3] - line;
    // its foot is painted only where the tab is in the strip: from the buttons at the end it may not be
    let mine = Some(cx.id) == shared.nodes.borrow().strip;
    shared.over_tab.set((tab, if mine { moved(tab_rect, (-origin.0, -origin.1)) } else { [0; 4] }));
    let r = [origin.0, foot, origin.0 + width, foot];
    cx.close_owned();
    cx.open(Panel::over(shared.clone(), tab), Layer { anchor: Anchor::Below { r, match_width: true }, modal: false, light: true, takes_focus: true });
}

/// What `event` opens is asked for by a key, or by assistive technology.
fn by_keyboard(event: Event) -> bool {
    matches!(event, Event::Key(..) | Event::Item(_) | Event::Access(..))
}

/// The tabs as they are now.
#[derive(Default)]
struct Row {
    tabs: Tabs,
    /// Which of the tabs of the ribbon each is.
    seen: Vec<usize>,
    waits: bool,
    built: bool,
    /// Made again: it has not heard that the strip has the focus.
    fresh: bool,
}

pub(crate) struct Strip {
    shared: Rc<Shared>,
    row: RefCell<Row>,
    menu: RefCell<MenuBar>,
    /// Which of the tabs each title of the menu bar is.
    titles: RefCell<Vec<usize>>,
    /// The state of the commands that the menus were made with.
    version: Cell<Option<u32>>,
    /// What is open of its own: a tab, and as what.
    open: Option<(usize, Opened)>,
    focused: bool,
}

impl Strip {
    pub fn new(shared: Rc<Shared>) -> Strip {
        let name = shared.name.clone();
        let menu = MenuBar::new(Vec::new()).bare().named(&name).on_key(FORM_KEY.0, FORM_KEY.1, Act::Form.command());
        Strip { shared, row: RefCell::default(), menu: RefCell::new(menu), titles: RefCell::default(), version: Cell::new(None), open: None, focused: false }
    }

    /// Makes the tabs be as the ribbon is.
    fn sync(&self) {
        let s = &*self.shared;
        let seen: Vec<usize> = {
            let geo = s.geo.borrow();
            s.tabs_seen().into_iter().filter(|i| geo.seen_tabs.get(*i).copied().unwrap_or(true)).collect()
        };
        let mut row = self.row.borrow_mut();
        // over the toolbars, and over a screen, nothing is chosen by an arrow
        let waits = !s.is_ribbon() || s.screen.get().is_some();
        if !row.built || row.seen != seen || row.waits != waits {
            let items = seen
                .iter()
                .map(|&i| {
                    let t = &s.tabs[i];
                    TabItem::new(&t.label).waits(waits || t.groups_of().is_empty())
                })
                .collect();
            *row = Row { tabs: Tabs::items(items).named(&s.name).bare(), seen, waits, built: true, fresh: true };
        }
        let Row { tabs, seen, .. } = &mut *row;
        seen.iter().enumerate().for_each(|(k, i)| tabs.set_color(k, s.tabs[*i].color.get()));
        let chosen = s.screen.get().or_else(|| if s.is_ribbon() { Some(s.tab.get()) } else { self.open.filter(|o| o.1 == Opened::Panel).map(|o| o.0) });
        let menu = self.open.filter(|o| o.1 != Opened::Panel).and_then(|o| row.seen.iter().position(|i| *i == o.0));
        row.tabs.set_opened(menu);
        let local = chosen.and_then(|c| row.seen.iter().position(|i| *i == c));
        if row.tabs.chosen() != local {
            match local {
                Some(i) => row.tabs.set_selected(i),
                None => row.tabs.set_none(),
            }
        }
    }

    /// Where the row of tabs, or the menus, goes in a strip at `r`.
    fn inner(&self, env: &mut Env, r: Rect) -> Rect {
        let s = &*self.shared;
        let pad = env.px(6).min((r[2] - r[0]).max(0));
        if s.menu_bar() {
            let h = env.row(Size::MenuBar, TextRole::Menu).min(r[3] - r[1]);
            let y = mid(r[1], r[3], h);
            return [r[0] + pad, y, r[2], y + h];
        }
        let layout = env.style.tabs();
        let seen = self.row.borrow().seen.clone();
        let widths: Vec<i32> = seen.iter().map(|&i| Tabs::bare_width(env, &s.tabs[i].label)).collect();
        let n = widths.len() as i32;
        let whole = if layout == TabLayout::Attached { widths.iter().sum() } else { widths.iter().copied().max().unwrap_or(0) * n };
        let start = r[0] + pad;
        let (mut x0, mut x1) = (start, (start + whole).min(r[2]));
        if layout == TabLayout::Segmented {
            // in the middle of the whole row while they fit
            let row = s.geo.borrow().size.0;
            let middle = r[0] + (row - whole) / 2;
            if middle >= start && middle + whole <= r[2] {
                (x0, x1) = (middle, middle + whole);
            }
        }
        if env.style.tools().tabs == RibbonTabs::Marked {
            // the mark is at the foot of the segment, a little above what it opens
            let d = env.px(3);
            return [x0, r[1] + d, x1, r[3] - d];
        }
        let h = env.size(Size::Tab).max(env.line(TextRole::Tab) + 2 * env.px(2)).min(r[3] - r[1]);
        [x0, r[3] - h, x1, r[3]]
    }

    /// The titles of the menu bar, with the entries of the menus or, when `env` is not given, without.
    fn menus(&self, env: Option<&Env>) -> Vec<Menu> {
        let s = &self.shared;
        s.tabs_seen()
            .into_iter()
            .map(|i| (i, &s.tabs[i]))
            .map(|(i, t)| {
                if s.opens_screen(i) || self.opens_ribbon(i) || s.is_empty_tab(i) {
                    return Menu::command(&t.label, Act::Tab(i).command());
                }
                Menu::new(&t.label, env.map_or_else(Vec::new, |env| crate::menus::tab_menu(s, env, i)))
            })
            .collect()
    }

    /// Makes the menus of the bar as the commands are now; they are not made at each change.
    fn refresh_menus(&self, env: &Env) {
        let version = self.shared.version.get();
        if self.version.replace(Some(version)) != Some(version) {
            let mut menus = self.menus(Some(env));
            let mut menu = self.menu.borrow_mut();
            // a live one that is open keeps what it was given
            if let Some(i) = menu.open_menu().filter(|i| self.titles.borrow().get(*i).is_some_and(|t| self.shared.tabs[*t].live.is_some()))
                && let Some(kept) = menu.menus_mut().get(i)
            {
                menus[i] = kept.clone();
            }
            *menu.menus_mut() = menus;
        }
    }

    /// The titles of the menu bar with their places, and the "…" of those that do not fit; the numbers are those of the bar.
    fn titles_at(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let inner = self.inner(env, r);
        self.menu.borrow().access_items(env, inner)
    }

    /// The title whose menu the menu bar opens for `event`.
    fn will_open(&self, cx: &mut EventCx<'_>, event: Event) -> Option<usize> {
        let items = self.titles_at(cx.env, cx.rect);
        let hit = |x, y| items.iter().find(|a| contains(a.rect, x, y)).map(|a| a.index);
        let (open, active) = {
            let menu = self.menu.borrow();
            (menu.open_menu(), menu.access().active_item.unwrap_or(0))
        };
        match event {
            Event::Down { x, y, button: Button::Main, .. } => hit(x, y),
            Event::Move { x, y } if open.is_some() => hit(x, y),
            Event::Item(i) | Event::Access(Some(i), AccessAction::Expand) => Some(i),
            Event::Key(Key::Enter | Key::Space | Key::Down | Key::Up, m) if !(m.ctrl || m.alt || m.meta) => Some(active),
            Event::Layer(Action::Value(d)) => step(self.titles.borrow().len() + 1, Some(open.unwrap_or(active)), d > 0, |i| items.iter().any(|a| a.index == i)),
            _ => None,
        }
        .filter(|i| Some(*i) != open)
    }

    /// Asks for the menu of a live tab an instant before the menu bar opens it. The bar opens what there is; a title with nothing to show
    /// only tells that it was pressed, and then the app opens what it has.
    fn give_live(&self, cx: &mut EventCx<'_>, event: Event) {
        let Some(title) = self.will_open(cx, event) else { return };
        let s = &*self.shared;
        let titles = self.titles.borrow();
        let told = |i: usize| Menu::command(&s.tabs[i].label, Act::Tab(i).command());
        let Some(&i) = titles.get(title) else {
            // those behind the "…" open from the strip
            let seen: Vec<usize> = self.titles_at(cx.env, cx.rect).iter().map(|a| a.index).collect();
            for (k, &i) in titles.iter().enumerate().filter(|(k, i)| s.tabs[**i].live.is_some() && !seen.contains(k)) {
                self.menu.borrow_mut().menus_mut()[k] = told(i);
            }
            return;
        };
        let Some(LiveMenu(_, live)) = &s.tabs[i].live else { return };
        let menu = match s.entries_now(live) {
            Some(entries) if !entries.is_empty() => Menu::new(&s.tabs[i].label, entries),
            none => {
                s.answered.replace(Some((i, none)));
                told(i)
            }
        };
        self.menu.borrow_mut().menus_mut()[title] = menu;
    }

    /// The tab that a line of the strip is of.
    pub fn tab_of(&self, item: usize) -> Option<usize> {
        if self.shared.menu_bar() { self.titles.borrow().get(item).copied() } else { self.row.borrow().seen.get(item).copied() }
    }

    /// The menu of a tab is one that the app opened.
    pub fn waits_for_app(&self) -> bool {
        self.open.is_some_and(|o| o.1 == Opened::Host)
    }

    /// Tab `i` opens its ribbon over the document.
    fn opens_ribbon(&self, i: usize) -> bool {
        let t = &self.shared.tabs[i];
        !self.shared.is_ribbon() && !t.groups_of().is_empty() && t.over == OverBars::Open
    }

    /// The ribbon of tab `i` is over the document, or the app has its menu open.
    fn is_over(&self, i: usize) -> bool {
        matches!(self.open, Some((t, Opened::Panel | Opened::Host)) if t == i)
    }

    fn close_open(&mut self, cx: &mut EventCx<'_>) {
        cx.close_owned();
        self.open = None;
        cx.redraw();
    }

    /// The tab whose title `event` would use.
    fn title_of(&mut self, cx: &mut EventCx<'_>, event: Event) -> Option<(usize, Rect)> {
        let r = cx.rect;
        let items = self.titles_at(cx.env, r);
        let title = match event {
            Event::Down { x, y, button: Button::Main, .. } => items.iter().find(|a| contains(a.rect, x, y)).map(|a| a.index),
            Event::Key(Key::Enter | Key::Space | Key::Down, m) if self.focused && !(m.ctrl || m.alt || m.meta) => self.menu.get_mut().access().active_item,
            Event::Item(i) | Event::Access(Some(i), AccessAction::Expand | AccessAction::Collapse) => Some(i),
            _ => None,
        }?;
        let tab = self.titles.borrow().get(title).copied()?;
        Some((tab, items.into_iter().find(|a| a.index == title).map_or(r, |a| a.rect)))
    }

    /// An event of the menu bar over the toolbars.
    fn menu_event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        // the menu bar keeps its own place
        self.shared.came_from.set(None);
        if let Some((i, rect)) = self.title_of(cx, event) {
            let collapse = matches!(event, Event::Access(_, AccessAction::Collapse));
            if let Some(screen) = self.shared.screen.get() {
                // under a screen its title leaves it, and another leaves it and opens that one
                if !collapse {
                    if i == screen {
                        self.shared.back(cx);
                    } else {
                        self.open_tab(cx, i, rect, by_keyboard(event));
                    }
                    return true;
                }
            } else if self.is_over(i) {
                if !matches!(event, Event::Access(_, AccessAction::Expand)) {
                    self.close_open(cx);
                }
                return true;
            } else if self.opens_ribbon(i) && matches!(event, Event::Access(_, AccessAction::Expand)) {
                self.open_tab(cx, i, rect, true);
                return true;
            }
            if self.open.is_some() {
                self.close_open(cx);
            }
        }
        self.hand_menu(cx, event)
    }

    /// Hands `event` to the menu bar, and does what it told.
    fn hand_menu(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let opens = !matches!(event, Event::Move { .. } | Event::Leave | Event::Up { .. });
        if opens || self.menu.get_mut().open_menu().is_some() {
            self.refresh_menus(cx.env);
        }
        self.give_live(cx, event);
        // a title that only tells does it for a press, and neither expands nor takes the arrow up
        let event = match event {
            _ if self.shared.answered.borrow().is_none() => event,
            Event::Access(Some(i), AccessAction::Expand) => Event::Item(i),
            Event::Key(Key::Up, m) => Event::Key(Key::Down, m),
            event => event,
        };
        let r = cx.rect;
        // the title whose menu may tell something now
        let from = self.menu.get_mut().open_menu();
        cx.rect = self.inner(cx.env, r);
        let used = self.menu.get_mut().event(cx, event);
        cx.rect = r;
        for action in cx.taken() {
            let Action::Command(c) = action else { continue };
            // below its title, or below the "…" that has it
            let mut place = |title: Option<usize>| {
                let items = self.titles_at(cx.env, r);
                items.iter().find(|a| Some(a.index) == title).or(items.last()).map_or(r, |a| a.rect)
            };
            match Act::read(c) {
                Some(Act::Tab(i)) => {
                    let at = place(self.titles.borrow().iter().position(|t| *t == i));
                    self.open_tab(cx, i, at, by_keyboard(event));
                }
                act => {
                    if let Some(Act::Ask(_)) = act {
                        self.shared.menu_at.set(Some(place(from)));
                    }
                    self.shared.perform(cx, c, None);
                    if let Some(kind) = self.shared.reopened.take() {
                        let tab = from.and_then(|t| self.titles.borrow().get(t).copied());
                        // of one behind the "…" no title looks open
                        self.open = Some((tab.unwrap_or(usize::MAX), kind));
                        cx.redraw();
                    }
                }
            }
        }
        self.shared.answered.take();
        used
    }

    fn open_tab(&mut self, cx: &mut EventCx<'_>, i: usize, anchor: Rect, keyboard: bool) {
        self.open = select_tab(&self.shared, cx, i, anchor, keyboard).map(|o| (i, o));
        cx.redraw();
    }

    /// Keeps the tabs where they go in a strip at `r`. They are given all of it, so that what moves in them is placed
    /// from the corner that the tree knows.
    fn place_tabs(&self, env: &mut Env, r: Rect) {
        let q = self.inner(env, r);
        self.row.borrow_mut().tabs.set_margins([q[0] - r[0], q[1] - r[1], r[2] - q[2], r[3] - q[3]]);
    }

    /// Hands `event` to the tabs; gives the tab of the ribbon that they chose.
    fn hand_tabs(&mut self, cx: &mut EventCx<'_>, event: Event) -> (bool, Option<usize>) {
        self.place_tabs(cx.env, cx.rect);
        let focused = self.focused;
        let row = self.row.get_mut();
        if core::mem::take(&mut row.fresh) && focused && !matches!(event, Event::Focus(_)) {
            row.tabs.event(cx, Event::Focus(true));
        }
        let used = row.tabs.event(cx, event);
        let chosen = cx.taken().into_iter().find_map(|a| match a {
            Action::Select(i) => row.seen.get(i).copied(),
            _ => None,
        });
        (used, chosen)
    }

    /// The rectangle of tab `i` of the ribbon.
    fn tab_rect(&self, env: &mut Env, r: Rect, i: usize) -> Option<Rect> {
        self.place_tabs(env, r);
        let row = self.row.borrow();
        let local = row.seen.iter().position(|s| *s == i)?;
        row.tabs.access_items(env, r).into_iter().find(|a| a.index == local).map(|a| a.rect)
    }

    fn tab_at(&self, env: &mut Env, r: Rect, x: i32, y: i32) -> Option<usize> {
        self.place_tabs(env, r);
        let row = self.row.borrow();
        let hit = row.tabs.access_items(env, r).into_iter().find(|a| contains(a.rect, x, y))?;
        row.seen.get(hit.index).copied()
    }

    /// The tab the keyboard is on.
    fn marked(&self) -> Option<usize> {
        let row = self.row.borrow();
        row.seen.get(row.tabs.marked()).copied()
    }

    fn layer(&mut self, cx: &mut EventCx<'_>, action: Action) {
        let Some((tab, kind)) = self.open else { return };
        match action {
            Action::Dismiss | Action::Open(false) => {
                self.open = None;
                cx.redraw();
            }
            Action::Command(c) if kind == Opened::Panel && c < BASE => {
                cx.emit(Action::Command(c));
                self.shared.redraw_command(cx, c);
            }
            Action::Command(c) if !self.shared.perform(cx, c, None) => {
                self.open = self.shared.reopened.take().map(|kind| (tab, kind));
                cx.redraw();
            }
            _ => {}
        }
    }
}

impl Widget for Strip {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        let r = self.shared.geo.borrow().strip;
        ((r[2] - r[0]).min(max.0), (r[3] - r[1]).min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, _: Rect) {
        self.sync();
        // the letters may be others now, in the same place
        self.row.borrow().tabs.forget();
        if self.shared.menu_bar() {
            // it forgets where its titles were
            let mut menu = self.menu.borrow_mut();
            let seen = self.shared.tabs_seen();
            if menu.menus_mut().is_empty() || *self.titles.borrow() != seen {
                *menu.menus_mut() = self.menus(None);
                *self.titles.borrow_mut() = seen;
                self.version.set(None);
            }
        }
        let _ = cx;
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        self.sync();
        let r = cx.rect;
        paint_back(&self.shared, cx, true);
        let inner = self.inner(cx.env, r);
        if is_empty(inner) {
            return;
        }
        if self.shared.menu_bar() {
            let titles = self.titles.borrow();
            self.menu.borrow_mut().set_opened(self.open.filter(|o| self.is_over(o.0)).and_then(|o| titles.iter().position(|t| *t == o.0)));
            cx.in_clips(&[r], |cx| {
                cx.rect = inner;
                self.menu.borrow().paint(cx);
                cx.rect = r;
            });
        } else {
            self.place_tabs(cx.env, r);
            cx.in_clips(&[r], |cx| self.row.borrow().tabs.paint(cx));
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        self.sync();
        let r = cx.rect;
        if let Event::Focus(on) = event {
            self.focused = on;
            if on {
                self.shared.focused.set(Some(cx.id));
            } else if self.shared.focused.get() == Some(cx.id) {
                self.shared.focused.set(None);
            }
        }
        if let Event::Down { x, y, button: Button::Secondary, .. } = event {
            if self.shared.is_ribbon() {
                return false;
            }
            self.open = None;
            self.shared.open_bars_menu(cx, MenuPopup::layer_at(x, y), None);
            return true;
        }
        if let Event::Layer(action) = event {
            if self.open.is_some() {
                self.layer(cx, action);
                return true;
            }
            // the menu of the toolbars, over the tabs
            if let Action::Command(c) = action
                && !self.shared.menu_bar()
            {
                self.shared.perform(cx, c, None);
                return true;
            }
        }
        if self.shared.menu_bar() {
            return self.menu_event(cx, event);
        }
        // a tab that opens its ribbon, by assistive technology
        let asked = match event {
            Event::Access(Some(local), what @ (AccessAction::Expand | AccessAction::Collapse)) => self.row.borrow().seen.get(local).map(|i| (*i, what)),
            _ => None,
        };
        if let Some((i, what)) = asked
            && self.opens_ribbon(i)
        {
            match what {
                AccessAction::Expand if !self.is_over(i) => {
                    let anchor = self.tab_rect(cx.env, r, i).unwrap_or(r);
                    self.open_tab(cx, i, anchor, true);
                }
                AccessAction::Collapse if self.is_over(i) => self.close_open(cx),
                _ => {}
            }
            return true;
        }
        match event {
            Event::Focus(_) => {
                self.hand_tabs(cx, event);
                let back = if event == Event::Focus(true) { self.shared.came_from.take() } else { None };
                let local = back.and_then(|tab| self.row.borrow().seen.iter().position(|s| *s == tab));
                if let Some(local) = local {
                    self.hand_tabs(cx, Event::Access(Some(local), AccessAction::Focus));
                }
                true
            }
            Event::Down { x, y, count, button: Button::Main, .. } => {
                let hit = self.tab_at(cx.env, r, x, y);
                let Some(i) = hit else {
                    cx.no_ink();
                    return false;
                };
                // two clicks on a tab with groups change the form
                if count == 2 && self.shared.is_ribbon() && matches!(self.shared.tabs[i].what, Opening::Groups(_)) {
                    self.shared.toggle_form(cx);
                    return true;
                }
                let again = self.open.is_some_and(|o| o.0 == i);
                self.hand_tabs(cx, event);
                if again {
                    cx.close_owned();
                    self.open = None;
                } else {
                    let anchor = self.tab_rect(cx.env, r, i).unwrap_or(r);
                    self.open_tab(cx, i, anchor, false);
                }
                cx.redraw();
                true
            }
            Event::Key(Key::Down, mods) if self.focused && !(mods.ctrl || mods.meta) => {
                let Some(i) = self.marked() else { return false };
                let opens = !self.shared.opens_screen(i) && (!matches!(self.shared.tabs[i].what, Opening::Groups(_)) || !self.shared.is_ribbon());
                if !opens {
                    return false;
                }
                let anchor = self.tab_rect(cx.env, r, i).unwrap_or(r);
                self.open_tab(cx, i, anchor, true);
                true
            }
            _ => {
                let marked = self.marked();
                let (used, chosen) = self.hand_tabs(cx, event);
                let activates = match event {
                    Event::Item(_) => true,
                    Event::Key(Key::Enter | Key::Space, m) => !(m.ctrl || m.alt || m.meta),
                    _ => false,
                };
                // the one that is chosen already is not told again
                let chosen = chosen.or_else(|| {
                    let again = match event {
                        Event::Item(local) => self.row.borrow().seen.get(local).copied(),
                        _ => marked,
                    };
                    again.filter(|i| activates && (self.shared.screen.get() == Some(*i) || self.shared.opens_screen(*i) || self.is_over(*i) || !matches!(self.shared.tabs[*i].what, Opening::Groups(_))))
                });
                if let Some(i) = chosen
                    && self.is_over(i)
                {
                    self.close_open(cx);
                    return true;
                }
                match chosen {
                    Some(i) => {
                        let anchor = self.tab_rect(cx.env, r, i).unwrap_or(r);
                        self.open_tab(cx, i, anchor, by_keyboard(event));
                        true
                    }
                    None => used,
                }
            }
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn hoverable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        if self.shared.menu_bar() {
            return self.menu.borrow().access();
        }
        self.row.borrow().tabs.access()
    }

    fn access_in(&self, env: &Env) -> Access {
        if self.shared.menu_bar() {
            return self.menu.borrow().access_in(env);
        }
        self.access()
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.sync();
        let inner = self.inner(env, r);
        if self.shared.menu_bar() {
            let mut items = self.menu.borrow().access_items(env, inner);
            for item in &mut items {
                let Some(&tab) = self.titles.borrow().get(item.index) else { continue };
                if self.opens_ribbon(tab) {
                    (item.access.popup, item.access.expanded) = (Some(Popup::Dialog), Some(self.is_over(tab)));
                } else if self.shared.tabs[tab].live.is_some() || self.is_over(tab) {
                    let open = self.menu.borrow().open_menu() == Some(item.index) || self.is_over(tab);
                    (item.access.popup, item.access.expanded) = (Some(Popup::Menu), Some(open));
                }
            }
            return items;
        }
        self.place_tabs(env, r);
        let row = self.row.borrow();
        let mut items = row.tabs.access_items(env, r);
        for item in &mut items {
            let Some(&i) = row.seen.get(item.index) else { continue };
            let opens_menu = !self.shared.opens_screen(i) && !self.shared.is_empty_tab(i) && (!matches!(self.shared.tabs[i].what, Opening::Groups(_)) || !self.shared.is_ribbon() && self.shared.tabs[i].over == OverBars::Menu);
            if opens_menu || self.opens_ribbon(i) {
                item.access.popup = Some(if opens_menu { Popup::Menu } else { Popup::Dialog });
                item.access.expanded = Some(self.open.is_some_and(|o| o.0 == i));
            }
        }
        items
    }
}
