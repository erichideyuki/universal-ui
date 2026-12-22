// SPDX-License-Identifier: MPL-2.0

//! Destinations of an app: side bar and rail (one component) and the
//! navigation bar of small screens. One stop of the Tab order; the arrows move
//! and Enter or Space chooses, so that looking around does not change screens.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, Typed, among, key_step, step};
use uui_controls::{Badge, Icon, draw_icon};
use uui_core::shape::{intersect, is_empty};
use uui_core::*;


/// A destination, or a section title of a side bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavItem {
    /// Text.
    pub label: String,
    /// Icon.
    pub icon: Icon,
    /// Short text of a badge.
    pub badge: Option<String>,
    /// A title of a group of destinations: not chosen, not shown in a rail.
    pub section: bool,
    /// A disabled destination is skipped.
    pub enabled: bool,
}

impl NavItem {
    /// A destination.
    pub fn new(icon: Icon, label: &str) -> NavItem {
        NavItem { label: label.into(), icon, badge: None, section: false, enabled: true }
    }

    /// A section title.
    pub fn section(label: &str) -> NavItem {
        NavItem { section: true, ..NavItem::new(Icon::More, label) }
    }

    /// Adds a badge.
    pub fn badge(mut self, text: &str) -> NavItem {
        self.badge = Some(text.into());
        self
    }

    /// Enables or disables it.
    pub fn enabled(mut self, on: bool) -> NavItem {
        self.enabled = on;
        self
    }

    fn can(&self) -> bool {
        self.enabled && !self.section
    }
}

/// What the two components share.
#[derive(Clone, Debug, Default)]
struct Nav {
    items: Vec<NavItem>,
    name: String,
    selected: Option<usize>,
    active: Option<usize>,
    track: Track,
    typed: Typed,
    focused: bool,
}

impl Nav {
    fn current(&self) -> Option<usize> {
        let ok = |i: &usize| self.items.get(*i).is_some_and(NavItem::can);
        self.active.filter(ok).or(self.selected.filter(ok)).or_else(|| step(self.items.len(), None, true, |i| self.items[i].can()))
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if self.items.get(i).is_some_and(NavItem::can) {
            (self.selected, self.active) = (Some(i), Some(i));
            cx.emit(Action::Select(i));
            cx.redraw();
        }
    }

    /// Keys, focus and pointer; `forward` and `back` are the arrows along the
    /// component. Returns the item that became the current one by keyboard.
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event, rects: &[Rect], forward: Key, back: Key) -> (bool, Option<usize>) {
        if let Some(pointer) = self.track.pointer(cx, event, among(rects)) {
            let used = match pointer {
                Pointer::Down(i) => {
                    if self.items[i].can() {
                        self.active = Some(i);
                    }
                    true
                }
                Pointer::Activate(i) => {
                    self.choose(cx, i);
                    true
                }
                Pointer::Used => true,
                Pointer::Pass => false,
            };
            return (used, None);
        }
        let n = self.items.len();
        let from = self.current();
        let to = match event {
            Event::Focus(on) => {
                self.focused = on;
                cx.redraw();
                return (true, on.then_some(from).flatten());
            }
            Event::Item(i) => {
                self.choose(cx, i);
                return (true, None);
            }
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => {
                let can = |i: usize| self.items[i].can();
                match key_step(key, back, forward, n, from, can) {
                    None if matches!(key, Key::Enter | Key::Space) => {
                        if let Some(i) = from {
                            self.choose(cx, i);
                        }
                        return (true, None);
                    }
                    None => return (false, None),
                    to => to,
                }
            }
            Event::Text(c) if self.focused => self.typed.find(cx.env.clock, c, from, n, |i| self.items[i].can().then(|| self.items[i].label.as_str())),
            _ => return (false, None),
        };
        self.active = to.or(self.active);
        cx.redraw();
        (true, to)
    }

    fn state(&self, cx: &Paint<'_>, i: usize) -> State {
        let focus = cx.state.has(State::FOCUSED) && self.current() == Some(i);
        self.track
            .state(cx.state, cx.state.at_rest(), i)
            .when(!self.items[i].enabled, State::DISABLED)
            .when(self.selected == Some(i), State::SELECTED)
            .when(focus, State::FOCUSED)
    }

    /// Icon above label.
    fn paint_stacked(&self, cx: &mut Paint<'_>, part: Common, i: usize, r: Rect) {
        let state = self.state(cx, i);
        cx.common(part, r, state);
        let inner = cx.env.content(Part::Common(part), r, state);
        let item = &self.items[i];
        let (side, line) = (cx.size(Size::Icon), cx.env.line(TextRole::Small));
        let y = inner[1] + ((inner[3] - inner[1] - side - line - 2) / 2).max(0);
        let x = (inner[0] + inner[2] - side) / 2;
        let color = cx.label(part, state);
        draw_icon(cx.target, item.icon, [x, y, x + side, y + side], side, color, false);
        cx.text(TextRole::Small, &item.label, [inner[0] + 2, y + side + 2, inner[2] - 2, y + side + 2 + line], Align::Centre, color);
        if let Some(badge) = &item.badge {
            let (w, h) = Badge::new(badge).extent(cx.env);
            badge_in(cx, badge, [x + side - 4, y - h / 3, x + side - 4 + w, y - h / 3 + h]);
        }
    }

    /// Icon beside label.
    fn paint_row(&self, cx: &mut Paint<'_>, i: usize, r: Rect) {
        let item = &self.items[i];
        let gap = cx.size(Size::Gap);
        if item.section {
            let color = cx.color(ColorRole::TextDim);
            cx.text(TextRole::Small, &item.label, [r[0] + gap, r[1], r[2] - gap, r[3]], Align::Start, color);
            return;
        }
        let state = self.state(cx, i);
        cx.common(Common::SideItem, r, state);
        let inner = cx.env.content(Part::Common(Common::SideItem), r, state);
        let side = cx.size(Size::Icon);
        let color = cx.label(Common::SideItem, state);
        draw_icon(cx.target, item.icon, [inner[0] + gap, inner[1], inner[0] + gap + side, inner[3]], side, color, false);
        let mut end = inner[2] - gap;
        if let Some(badge) = &item.badge {
            let w = Badge::new(badge).extent(cx.env).0;
            badge_in(cx, badge, [end - w, inner[1], end, inner[3]]);
            end -= w + gap;
        }
        cx.text(TextRole::Body, &item.label, [inner[0] + 2 * gap + side, inner[1], end, inner[3]], Align::Start, color);
    }

    fn accessible(&self, rects: Vec<Rect>) -> Vec<AccessItem> {
        let total = self.items.iter().filter(|t| !t.section).count() as u32;
        let mut n = 0;
        rects
            .into_iter()
            .zip(&self.items)
            .enumerate()
            .filter(|(_, (q, t))| !t.section && !is_empty(*q))
            .map(|(index, (rect, t))| {
                n += 1;
                let mut access = Access::new(Role::ListItem, &t.label);
                access.selected = Some(self.selected == Some(index));
                access.disabled = !t.enabled;
                access.value = t.badge.clone();
                access.position = Some((n, total));
                AccessItem { index, rect, access }
            })
            .collect()
    }
}

/// The badge component itself, in the middle of a place.
fn badge_in(cx: &mut Paint<'_>, text: &str, rect: Rect) {
    let state = cx.state.at_rest();
    Badge::new(text).paint(&mut Paint { target: &mut *cx.target, env: &mut *cx.env, rect, child_rects: &[], state, focused: false });
}

/// How the side bar shows its destinations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Shape {
    /// By the width it is given: a rail when it is rail-sized.
    #[default]
    Auto,
    Rail,
    Expanded,
}

/// The side bar of destinations, open (icon beside label) or as a rail (icon
/// above label). Emits `Select(i)`; `i` counts section titles too.
#[derive(Clone, Debug, Default)]
pub struct SideBar {
    nav: Nav,
    shape: Shape,
    bare: bool,
    bar: ScrollBar,
}

impl SideBar {
    /// A side bar with these destinations.
    pub fn new(name: &str, items: Vec<NavItem>) -> SideBar {
        SideBar { nav: Nav { items, name: name.into(), ..Nav::default() }, ..SideBar::default() }
    }

    /// Always a rail.
    pub fn rail(mut self) -> SideBar {
        self.shape = Shape::Rail;
        self
    }

    /// Always open.
    pub fn expanded(mut self) -> SideBar {
        self.shape = Shape::Expanded;
        self
    }

    /// Without its own background, for a container that paints it (the
    /// scaffold, whose rail goes up behind the appbar row).
    pub fn bare(mut self) -> SideBar {
        self.bare = true;
        self
    }

    pub(crate) fn set_bare(&mut self) {
        self.bare = true;
    }

    /// Starts with a destination chosen.
    pub fn selected(mut self, i: usize) -> SideBar {
        self.set_selected(Some(i));
        self
    }

    /// The chosen destination.
    pub fn current(&self) -> Option<usize> {
        self.nav.selected
    }

    /// Chooses a destination, without emitting.
    pub fn set_selected(&mut self, i: Option<usize>) {
        self.nav.selected = i.filter(|i| self.nav.items.get(*i).is_some_and(|t| !t.section));
        self.nav.active = self.nav.selected;
    }

    /// The destinations, to change badges and enabled states.
    pub fn items_mut(&mut self) -> &mut Vec<NavItem> {
        &mut self.nav.items
    }

    fn is_rail(&self, env: &Env, r: Rect) -> bool {
        match self.shape {
            Shape::Auto => r[2] - r[0] <= env.style.size(Size::Rail),
            s => s == Shape::Rail,
        }
    }

    fn height(&self, env: &Env, rail: bool, t: &NavItem) -> i32 {
        match (rail, t.section) {
            (true, true) => 0,
            (true, false) => env.style.size(Size::RailItem),
            (false, _) => env.style.size(Size::SideItem),
        }
    }

    fn content(&self, env: &Env, rail: bool) -> i32 {
        self.nav.items.iter().map(|t| self.height(env, rail, t)).sum::<i32>() + 2 * (env.style.size(Size::Gap) / 2)
    }

    fn rects(&self, env: &Env, r: Rect) -> Vec<Rect> {
        let rail = self.is_rail(env, r);
        let content = self.content(env, rail);
        let pad = env.style.size(Size::Gap) / 2;
        let right = r[2] - self.bar.thickness(env, r, content);
        let side = if rail { 0 } else { env.style.size(Size::Gap) };
        let mut y = r[1] + pad - self.bar.offset(r, content);
        self.nav
            .items
            .iter()
            .map(|t| {
                let h = self.height(env, rail, t);
                y += h;
                if h == 0 { [0; 4] } else { [r[0] + side, y - h, right - side, y] }
            })
            .collect()
    }

    /// The rectangles the pointer and the eye can reach.
    fn visible(&self, env: &Env, r: Rect) -> Vec<Rect> {
        self.rects(env, r).into_iter().map(|q| intersect(q, r)).collect()
    }

    fn show(&mut self, env: &Env, r: Rect, i: usize) {
        let rail = self.is_rail(env, r);
        let pad = env.style.size(Size::Gap) / 2;
        let top = pad + self.nav.items[..i].iter().map(|t| self.height(env, rail, t)).sum::<i32>();
        let h = self.height(env, rail, &self.nav.items[i]);
        self.bar.show(r, self.content(env, rail), top - pad, top + h + pad);
    }
}

impl Widget for SideBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let rail = self.shape == Shape::Rail;
        let w = cx.size(if rail { Size::Rail } else { Size::SideBar });
        (w.min(max.0), self.content(cx.env, rail).min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        if !self.bare {
            let state = cx.state.at_rest();
            cx.common(Common::SideBar, r, state);
        }
        let rail = self.is_rail(cx.env, r);
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, r));
        for (i, q) in self.rects(cx.env, r).into_iter().enumerate() {
            if is_empty(intersect(q, r)) {
                continue;
            }
            if rail {
                self.nav.paint_stacked(cx, Common::RailItem, i, q);
            } else {
                self.nav.paint_row(cx, i, q);
            }
        }
        cx.target.set_clip(old);
        self.bar.paint(cx, r, self.content(cx.env, rail));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rail = self.is_rail(cx.env, cx.rect);
        let content = self.content(cx.env, rail);
        if let Some(used) = self.bar.event(cx.env, cx.rect, content, event)
            && !matches!(event, Event::Key(..))
        {
            cx.redraw();
            return used;
        }
        let rects = self.visible(cx.env, cx.rect);
        let (used, moved) = self.nav.event(cx, event, &rects, Key::Down, Key::Up);
        if let Some(i) = moved {
            self.show(cx.env, cx.rect, i);
        }
        used
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: self.nav.current(), ..Access::new(Role::Navigation, &self.nav.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let rects = self.visible(env, r);
        self.nav.accessible(rects)
    }
}

/// The bar of destinations at the bottom of a small screen. Emits `Select(i)`.
#[derive(Clone, Debug, Default)]
pub struct NavigationBar {
    nav: Nav,
}

impl NavigationBar {
    /// A bar with these destinations.
    pub fn new(name: &str, items: Vec<NavItem>) -> NavigationBar {
        NavigationBar { nav: Nav { items, name: name.into(), ..Nav::default() } }
    }

    /// Starts with a destination chosen.
    pub fn selected(mut self, i: usize) -> NavigationBar {
        self.set_selected(Some(i));
        self
    }

    /// The chosen destination.
    pub fn current(&self) -> Option<usize> {
        self.nav.selected
    }

    /// Chooses a destination, without emitting.
    pub fn set_selected(&mut self, i: Option<usize>) {
        (self.nav.selected, self.nav.active) = (i, i);
    }

    fn rects(&self, r: Rect) -> Vec<Rect> {
        let n = self.nav.items.iter().filter(|t| !t.section).count() as i32;
        let (mut x, mut left, mut shares) = (r[0], r[2] - r[0], n);
        self.nav
            .items
            .iter()
            .map(|t| {
                if t.section {
                    return [0; 4];
                }
                let w = left / shares;
                (x, left, shares) = (x + w, left - w, shares - 1);
                [x - w, r[1], x, r[3]]
            })
            .collect()
    }
}

impl Widget for NavigationBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let w = self.nav.items.len() as i32 * cx.size(Size::Rail);
        (w.min(max.0), cx.size(Size::NavigationBar).min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let state = cx.state.at_rest();
        cx.common(Common::NavigationBar, r, state);
        for (i, q) in self.rects(r).into_iter().enumerate() {
            if !is_empty(q) {
                self.nav.paint_stacked(cx, Common::NavigationItem, i, q);
            }
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rects = self.rects(cx.rect);
        self.nav.event(cx, event, &rects, Key::Right, Key::Left).0
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: self.nav.current(), ..Access::new(Role::Navigation, &self.nav.name) }
    }

    fn access_items(&self, _: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.nav.accessible(self.rects(r))
    }
}
