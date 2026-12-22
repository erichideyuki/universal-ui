// SPDX-License-Identifier: MPL-2.0

//! Tabs (WAI-ARIA "Tabs" pattern, automatic activation).
//!
//! The children of a [`Tabs`] are its panels, one per tab, added with
//! [`Tabs::add_panel`]; only the selected one is placed, which
//! hides the others.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, Typed, among, key_step};
use uui_controls::{Icon, draw_icon};
use uui_core::*;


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
    name: String,
    track: Track,
    typed: Typed,
    focused: bool,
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
        let id = ui.add(tabs, panel);
        if let Some(t) = ui.get_mut::<Tabs>(tabs) {
            t.panels.push(id);
        }
        id
    }

    fn strip(env: &Env, r: Rect) -> Rect {
        [r[0], r[1], r[2], (r[1] + env.style.size(Size::Tab)).min(r[3])]
    }

    fn natural(&self, env: &mut Env) -> Vec<i32> {
        let (pad, icon, gap) = (env.style.size(Size::TabPad), env.style.size(Size::Icon), env.style.size(Size::Gap));
        self.items
            .iter()
            .map(|t| 2 * pad + env.width(TextRole::Button, &t.label) + t.icon.map_or(0, |_| icon + gap))
            .collect()
    }

    fn rects(&self, env: &mut Env, r: Rect) -> Vec<Rect> {
        let strip = Tabs::strip(env, r);
        let n = self.items.len() as i32;
        if n == 0 {
            return Vec::new();
        }
        let room = strip[2] - strip[0];
        let mut widths = self.natural(env);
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
                x += (room - w * n) / 2;
                let h = env.style.size(Size::Segment).min(y1 - y0);
                y0 += (y1 - y0 - h) / 2;
                y1 = y0 + h;
            }
        }
        widths
            .into_iter()
            .map(|w| {
                x += w;
                [x - w, y0, x, y1]
            })
            .collect()
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if i != self.selected && self.items.get(i).is_some_and(|t| t.enabled) {
            self.selected = i;
            cx.emit(Action::Select(i));
            cx.relayout();
        }
    }
}

impl Widget for Tabs {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let head = cx.size(Size::Tab);
        let strip: i32 = self.natural(cx.env).iter().sum();
        let (mut w, mut h) = (strip, 0);
        for k in cx.children() {
            let c = cx.child(k, (max.0, (max.1 - head).max(0)));
            (w, h) = (w.max(c.0), h.max(c.1));
        }
        (w.min(max.0), head + h)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let top = Tabs::strip(cx.env, r)[3];
        for child in cx.children() {
            let shown = self.panels.iter().position(|p| *p == child).is_none_or(|i| i == self.selected);
            cx.place(child, if shown { [r[0], top, r[2], r[3]] } else { [0; 4] });
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        let strip = Tabs::strip(cx.env, r);
        let layout = cx.env.style.tabs();
        if !self.panels.is_empty() {
            // an attached tab covers the top line of the panel
            let over = i32::from(layout == TabLayout::Attached);
            cx.common(Common::TabPanel, [r[0], strip[3] - over, r[2], r[3]], still);
        }
        let rects = self.rects(cx.env, r);
        if layout == TabLayout::Segmented {
            if let (Some(a), Some(b)) = (rects.first(), rects.last()) {
                cx.common(Common::SegmentTrack, [a[0], a[1], b[2], b[3]], still);
            }
        } else {
            // the strip stops above the line the selected tab covers
            cx.common(Common::TabStrip, strip, still);
        }
        let n = rects.len();
        for (i, (t, q)) in self.items.iter().zip(rects).enumerate() {
            let part = if layout == TabLayout::Segmented { Common::Segment(Place::of(i, n)) } else { Common::Tab };
            let state = self
                .track
                .state(cx.state, still, i)
                .when(!t.enabled, State::DISABLED)
                .when(i == self.selected, State::SELECTED)
                .when(i == self.selected && cx.state.has(State::FOCUSED), State::FOCUSED);
            cx.common(part, q, state);
            let inner = cx.env.content(Part::Common(part), q, state);
            let icon = t.icon.map_or(0, |_| cx.size(Size::Icon));
            let gap = t.icon.map_or(0, |_| cx.size(Size::Gap));
            let width = cx.env.width(TextRole::Button, &t.label);
            let mut x = inner[0] + ((inner[2] - inner[0] - icon - gap - width) / 2).max(0);
            if let Some(mark) = t.icon {
                let color = cx.label(part, state);
                draw_icon(cx.target, mark, [x, inner[1], x + icon, inner[3]], icon, color, false);
                x += icon + gap;
            }
            // `inner` is already shifted by a pushed theme, so the text is not
            let color = cx.label(part, state);
            cx.text(TextRole::Button, &t.label, [x, inner[1], inner[2].min(x + width), inner[3]], Align::Start, color);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        // keys, moves and presses that the panel did not use also arrive here
        let rects = self.rects(cx.env, cx.rect);
        if let Some(pointer) = self.track.pointer(cx, event, among(&rects)) {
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
                cx.redraw();
                return true;
            }
            Event::Item(i) => Some(i),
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

    fn clips(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: Some(self.selected), ..Access::new(Role::TabList, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let total = self.items.len() as u32;
        self.rects(env, r)
            .into_iter()
            .zip(&self.items)
            .enumerate()
            .map(|(index, (rect, t))| {
                let mut access = Access::new(Role::Tab, &t.label);
                access.selected = Some(index == self.selected);
                access.disabled = !t.enabled;
                access.position = Some((index as u32 + 1, total));
                AccessItem { index, rect, access }
            })
            .collect()
    }
}
