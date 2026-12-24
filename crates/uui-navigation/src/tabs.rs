// SPDX-License-Identifier: MPL-2.0

//! Tabs (WAI-ARIA "Tabs" pattern, automatic activation).
//!
//! The children of a [`Tabs`] are its panels, one per tab, added with
//! [`Tabs::add_panel`]; only the selected one is placed, which
//! hides the others. Each is told as the panel of its tab.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, Typed, key_step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::contains;
use uui_core::*;

use crate::kept::{Kept, lined, painted};

/// One tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabItem {
    /// Text.
    pub label: String,
    /// Icon before the text.
    pub icon: Option<Icon>,
    /// A disabled tab is skipped.
    pub enabled: bool,
}

impl TabItem {
    /// A tab with a label.
    pub fn new(label: &str) -> TabItem {
        TabItem { label: label.into(), icon: None, enabled: true }
    }

    /// Sets the icon.
    pub fn icon(mut self, icon: Icon) -> TabItem {
        self.icon = Some(icon);
        self
    }

    /// Enables or disables it.
    pub fn enabled(mut self, on: bool) -> TabItem {
        self.enabled = on;
        self
    }
}

impl From<&str> for TabItem {
    fn from(label: &str) -> TabItem {
        TabItem::new(label)
    }
}

/// A row of tabs and the panel of the selected one. Emits `Select(i)`.
#[derive(Clone, Debug, Default)]
pub struct Tabs {
    items: Vec<TabItem>,
    selected: usize,
    panels: Vec<NodeId>,
    /// One area for all the tabs, whose content the app changes.
    area: bool,
    name: String,
    track: Track,
    typed: Typed,
    focused: bool,
    places: Kept<Vec<Spot>>,
}

/// What a panel is in for assistive technology: it has the name of its tab.
struct Panel(String);

impl Widget for Panel {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        cx.children().into_iter().map(|c| cx.child(c, max)).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    }

    fn access(&self) -> Access {
        Access::new(Role::TabPanel, &self.0)
    }
}

/// Where a tab goes, and the width of its label.
#[derive(Clone, Copy, Debug)]
struct Spot {
    rect: Rect,
    label: i32,
}

impl Tabs {
    /// Tabs with the first one selected.
    pub fn new(labels: &[&str]) -> Tabs {
        Tabs::items(labels.iter().map(|l| TabItem::new(l)).collect())
    }

    /// Tabs from items.
    pub fn items(items: Vec<TabItem>) -> Tabs {
        Tabs { items, ..Tabs::default() }
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> Tabs {
        self.name = name.into();
        self
    }

    /// Starts with tab `i` selected.
    pub fn selected(mut self, i: usize) -> Tabs {
        self.set_selected(i);
        self
    }

    /// Draws the panel although there is none: any child added to the tabs is in
    /// it whatever the tab, and the app changes what it shows.
    pub fn with_area(mut self) -> Tabs {
        self.area = true;
        self
    }

    /// The selected tab.
    pub fn current(&self) -> usize {
        self.selected
    }

    /// Selects a tab, without emitting.
    pub fn set_selected(&mut self, i: usize) {
        self.selected = i.min(self.items.len().saturating_sub(1));
    }

    /// The tabs.
    pub fn tabs(&self) -> &[TabItem] {
        &self.items
    }

    /// Adds the panel of the next tab under `tabs`.
    pub fn add_panel(ui: &mut Ui, tabs: NodeId, panel: impl Widget) -> NodeId {
        let name = ui.get::<Tabs>(tabs).and_then(|t| t.items.get(t.panels.len())).map_or_else(String::new, |t| t.label.clone());
        let holder = ui.add(tabs, Panel(name));
        if let Some(t) = ui.get_mut::<Tabs>(tabs) {
            t.panels.push(holder);
        }
        ui.add(holder, panel)
    }

    /// Text of the labels.
    fn text(env: &Env) -> TextRole {
        if env.style.tabs() == TabLayout::Segmented { TextRole::Segment } else { TextRole::Tab }
    }

    /// Height of the row of tabs.
    fn height(env: &Env) -> i32 {
        lined(env, Size::Tab, Tabs::text(env))
    }

    fn strip(env: &Env, r: Rect) -> Rect {
        [r[0], r[1], r[2], (r[1] + Tabs::height(env)).min(r[3])]
    }

    /// Space between the row and the panel: segments are not joined to it.
    fn apart(env: &Env) -> i32 {
        if env.style.tabs() == TabLayout::Segmented { env.size(Size::Gap) } else { 0 }
    }

    /// Widths of a tab and of its label.
    fn natural(env: &mut Env, t: &TabItem) -> (i32, i32) {
        let label = env.width(Tabs::text(env), &t.label);
        let icon = t.icon.map_or(0, |_| env.size(Size::Icon) + env.size(Size::Gap));
        (2 * env.size(Size::TabPad) + label + icon, label)
    }

    fn spots(&self, env: &mut Env, r: Rect) -> Rc<Vec<Spot>> {
        self.places.get(r, || {
            let strip = Tabs::strip(env, r);
            let n = self.items.len() as i32;
            if n == 0 {
                return Vec::new();
            }
            let room = strip[2] - strip[0];
            let (mut widths, labels): (Vec<i32>, Vec<i32>) = self.items.iter().map(|t| Tabs::natural(env, t)).unzip();
            let (mut x, mut y0, mut y1) = (strip[0], strip[1], strip[3]);
            match env.style.tabs() {
                TabLayout::Attached => {
                    let sum: i32 = widths.iter().sum();
                    if sum > room && sum > 0 {
                        widths.iter_mut().for_each(|w| *w = *w * room / sum);
                    }
                }
                TabLayout::Spread => {
                    let mut left = room;
                    for (i, w) in widths.iter_mut().enumerate() {
                        *w = left / (n - i as i32);
                        left -= *w;
                    }
                }
                TabLayout::Segmented => {
                    let w = widths.iter().copied().max().unwrap_or(0).min(room / n);
                    widths.fill(w);
                    x = mid(strip[0], strip[2], w * n);
                    let h = env.row(Size::Segment, TextRole::Segment).min(y1 - y0);
                    y0 = mid(y0, y1, h);
                    y1 = y0 + h;
                }
            }
            let mut place = |(w, label)| {
                x += w;
                Spot { rect: [x - w, y0, x, y1], label }
            };
            widths.into_iter().zip(labels).map(&mut place).collect()
        })
    }

    /// The part of the area inside the frame that the theme paints around it.
    fn inside(&self, env: &Env, r: Rect) -> Rect {
        if self.area { env.content(Part::Common(Common::TabPanel), r, State::NONE) } else { r }
    }

    /// The mark of the selected one, in a theme that has it apart.
    fn paint_mark(&self, cx: &mut Paint<'_>, mark: Mark, spots: &[Spot]) -> Option<Rect> {
        let still = cx.state.at_rest();
        let state = self.track.state(cx.state, still, self.selected).when(cx.state.has(State::FOCUSED), State::FOCUSED);
        cx.mark(mark, spots.get(self.selected).map(|s| (self.selected, s.rect)), state)
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if i != self.selected && self.items.get(i).is_some_and(|t| t.enabled) {
            self.selected = i;
            cx.emit(Action::Select(i));
            // the panel changes too
            cx.redraw();
            cx.relayout();
        }
    }
}

impl Widget for Tabs {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let head = Tabs::height(cx.env) + if self.panels.is_empty() && !self.area { 0 } else { Tabs::apart(cx.env) };
        let strip: i32 = self.items.iter().map(|t| Tabs::natural(cx.env, t).0).sum();
        let (mut w, mut h) = (strip, 0);
        let frame = self.inside(cx.env, [0; 4]);
        let around = (frame[0] - frame[2], frame[1] - frame[3]);
        for k in cx.children() {
            let c = cx.child(k, ((max.0 - around.0).max(0), (max.1 - head - around.1).max(0)));
            (w, h) = (w.max(c.0 + around.0), h.max(c.1 + around.1));
        }
        (w.min(max.0), head + h)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.places.clear();
        self.spots(cx.env, r);
        let top = (Tabs::strip(cx.env, r)[3] + Tabs::apart(cx.env)).min(r[3]);
        for child in cx.children() {
            let shown = self.panels.iter().position(|p| *p == child).is_none_or(|i| i == self.selected);
            cx.place(child, if shown { self.inside(cx.env, [r[0], top, r[2], r[3]]) } else { [0; 4] });
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        let strip = Tabs::strip(cx.env, r);
        let layout = cx.env.style.tabs();
        if !self.panels.is_empty() || self.area {
            // an attached tab covers the top line of the panel
            let over = if layout == TabLayout::Attached { cx.env.stroke(1) } else { 0 };
            let top = (strip[3] - over + Tabs::apart(cx.env)).min(r[3]);
            cx.common(Common::TabPanel, [r[0], top, r[2], r[3]], still);
        }
        let spots = self.spots(cx.env, r);
        let mut on_way = None;
        if layout == TabLayout::Segmented {
            if let (Some(a), Some(b)) = (spots.first().map(|s| s.rect), spots.last().map(|s| s.rect)) {
                cx.common(Common::SegmentTrack, [a[0], a[1], b[2], b[3]], still);
            }
            on_way = self.paint_mark(cx, Mark::Segment, &spots);
        } else {
            // the strip stops above the line the selected tab covers
            cx.common(Common::TabStrip, strip, still);
        }
        let n = spots.len();
        for (i, (t, &Spot { rect: q, label })) in self.items.iter().zip(&*spots).enumerate() {
            if !painted(cx, q) {
                continue;
            }
            let place = Place::of(i, n);
            let part = if layout == TabLayout::Segmented { Common::Segment(place) } else { Common::Tab(place) };
            let state = self
                .track
                .state(cx.state, still, i)
                .when(!t.enabled, State::DISABLED)
                .when(i == self.selected, State::SELECTED)
                .when(i == self.selected + 1, State::AFTER_SELECTED)
                .when(i == self.selected && cx.state.has(State::FOCUSED), State::FOCUSED);
            // the line between two segments does not show over the mark that goes by
            let over = on_way.is_some_and(|m| m[0] < q[0] && q[0] < m[2]);
            cx.common(part, q, state.when(over, State::AFTER_SELECTED));
            let inner = cx.env.content(Part::Common(part), q, state);
            let icon = t.icon.map_or(0, |_| cx.size(Size::Icon));
            let gap = t.icon.map_or(0, |_| cx.size(Size::Gap));
            let mut x = mid(inner[0], inner[2], icon + gap + label).max(inner[0]);
            if let Some(mark) = t.icon {
                let color = cx.label(part, state);
                draw_icon(cx.target, mark, [x, inner[1], x + icon, inner[3]], icon, color, false);
                x += icon + gap;
            }
            // `inner` is already shifted by a pushed theme, so the text is not
            let color = cx.label(part, state);
            cx.text(Tabs::text(cx.env), &t.label, [x, inner[1], inner[2].min(x + label), inner[3]], Align::Start, color);
        }
        if layout != TabLayout::Segmented {
            self.paint_mark(cx, Mark::Tab, &spots);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        // keys, moves and presses that the panel did not use also arrive here
        let spots = self.spots(cx.env, cx.rect);
        let at = |x, y| spots.iter().position(|s| contains(s.rect, x, y));
        if let Some(pointer) = self.track.follow(cx, event, at, |i| spots.get(i).map_or([0; 4], |s| s.rect)) {
            return match pointer {
                Pointer::Down(i) => {
                    self.choose(cx, i);
                    true
                }
                Pointer::Pass => false,
                _ => true,
            };
        }
        let n = self.items.len();
        let can = |i: usize| self.items[i].enabled;
        let from = Some(self.selected);
        let to = match event {
            Event::Focus(on) => {
                self.focused = on;
                return true;
            }
            Event::Item(i) => Some(i),
            // the tab with the focus is the selected one
            Event::Access(Some(i), AccessAction::Focus) if i < n && can(i) => Some(i),
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => match key_step(key, Key::Left, Key::Right, n, from, can) {
                None => return false,
                to => to,
            },
            Event::Text(c) if self.focused => self.typed.find(cx.env.clock, c, from, n, |i| can(i).then(|| self.items[i].label.as_str())),
            _ => return false,
        };
        if let Some(to) = to {
            self.choose(cx, to);
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn clips(&self) -> bool {
        true
    }

    /// Some themes draw the panel as a card.
    fn card_under(&self, _: &Env, _: Rect, _: NodeId) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: (!self.items.is_empty()).then_some(self.selected), vertical: Some(false), ..Access::new(Role::TabList, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let total = self.items.len() as u32;
        self.spots(env, r)
            .iter()
            .zip(&self.items)
            .enumerate()
            .map(|(index, (&Spot { rect, .. }, t))| {
                let mut access = Access::new(Role::Tab, &t.label);
                access.selected = Some(index == self.selected);
                access.disabled = !t.enabled;
                access.position = Some((index as u32 + 1, total));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}
