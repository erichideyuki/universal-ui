// SPDX-License-Identifier: MPL-2.0

//! Breadcrumb (WAI-ARIA "Breadcrumb" pattern), as an address made of
//! segments. When it does not fit, the first levels go to a "..." menu.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, among, key_step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{inset, is_empty};
use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};


/// A path of levels, the current one last. Emits `Select(i)` with the level.
#[derive(Clone, Debug, Default)]
pub struct Breadcrumb {
    levels: Vec<String>,
    name: String,
    active: Option<usize>,
    track: Track,
    focused: bool,
    open: bool,
}

const DOTS: &str = "…";

impl Breadcrumb {
    /// A path.
    pub fn new(name: &str, levels: &[&str]) -> Breadcrumb {
        Breadcrumb { levels: levels.iter().map(|l| String::from(*l)).collect(), name: name.into(), ..Breadcrumb::default() }
    }

    /// The levels.
    pub fn levels(&self) -> &[String] {
        &self.levels
    }

    /// Replaces the path.
    pub fn set_levels(&mut self, levels: &[&str]) {
        self.levels = levels.iter().map(|l| String::from(*l)).collect();
        self.active = None;
    }

    fn widths(&self, env: &mut Env) -> (Vec<i32>, i32, i32) {
        let gap = env.style.size(Size::Gap);
        let widths = self.levels.iter().map(|l| env.width(TextRole::Body, l) + 2 * gap).collect();
        (widths, env.width(TextRole::Body, DOTS) + 2 * gap, env.style.size(Size::Icon))
    }

    /// The first level shown and the rectangles: one of the "..." (empty when
    /// all levels fit) followed by one per level (empty when hidden).
    fn places(&self, env: &mut Env, r: Rect) -> (usize, Vec<Rect>) {
        let (widths, dots, sep) = self.widths(env);
        let n = widths.len();
        let inner = inset(r, 2);
        let room = inner[2] - inner[0];
        let needed = |first: usize| widths[first..].iter().sum::<i32>() + sep * (n - first).saturating_sub(1) as i32 + if first > 0 { dots + sep } else { 0 };
        let first = (0..n).find(|f| needed(*f) <= room).unwrap_or(n.saturating_sub(1));
        let mut x = inner[0];
        let mut next = |w: i32| {
            let q = [x, inner[1], (x + w).min(inner[2]), inner[3]];
            x += w + sep;
            q
        };
        let mut rects = alloc::vec![[0; 4]; n + 1];
        if first > 0 {
            rects[0] = next(dots);
        }
        for i in first..n {
            rects[i + 1] = next(widths[i]);
        }
        (first, rects)
    }

    fn close_menu(&mut self, cx: &mut EventCx<'_>) {
        if self.open {
            cx.close_owned();
            self.open = false;
        }
    }

    fn run(&mut self, cx: &mut EventCx<'_>, place: usize) {
        if place == 0 && self.open {
            self.close_menu(cx);
        } else if place == 0 {
            let (first, rects) = self.places(cx.env, cx.rect);
            let entries = self.levels[..first].iter().enumerate().map(|(i, l)| MenuEntry::new(i as u32, l)).collect();
            cx.open(MenuPopup::new(entries).named(&self.name).active_first(), MenuPopup::layer_below(rects[0]));
            self.open = true;
        } else if place <= self.levels.len() {
            cx.emit(Action::Select(place - 1));
            self.close_menu(cx);
        }
        cx.redraw();
    }

    fn stops(rects: &[Rect]) -> Vec<usize> {
        (0..rects.len()).filter(|i| !is_empty(rects[*i])).collect()
    }

    fn current(&self, stops: &[usize]) -> Option<usize> {
        self.active.filter(|a| stops.contains(a)).or(stops.last().copied())
    }
}

impl Widget for Breadcrumb {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (widths, _, sep) = self.widths(cx.env);
        let w = widths.iter().sum::<i32>() + sep * widths.len().saturating_sub(1) as i32 + 4;
        (w.min(max.0), cx.size(Size::Field).min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        cx.common(Common::Breadcrumb, r, still);
        let (_, rects) = self.places(cx.env, r);
        let stops = Breadcrumb::stops(&rects);
        let focus = self.current(&stops).filter(|_| cx.state.has(State::FOCUSED));
        for (k, &place) in stops.iter().enumerate() {
            let q = rects[place];
            let state = self
                .track
                .state(cx.state, still, place)
                .when(place == self.levels.len(), State::SELECTED)
                .when(place == 0 && self.open, State::OPEN.with(State::PUSHED))
                .when(focus == Some(place), State::FOCUSED);
            // the current level is marked by its text, not by a selection fill
            let painted = state.without(State::SELECTED);
            cx.common(Common::BreadcrumbSegment, q, painted);
            let text = if place == 0 { DOTS } else { &self.levels[place - 1] };
            let role = if place == self.levels.len() { TextRole::Strong } else { TextRole::Body };
            cx.label_text(role, Common::BreadcrumbSegment, painted, text, q, Align::Centre);
            if k + 1 < stops.len() {
                let side = cx.size(Size::Icon);
                let color = cx.color(ColorRole::TextDim);
                draw_icon(cx.target, Icon::Right, [q[2], q[1], q[2] + side, q[3]], side - 4, color, false);
            }
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (_, rects) = self.places(cx.env, cx.rect);
        if let Some(pointer) = self.track.pointer(cx, event, among(&rects)) {
            return match pointer {
                Pointer::Down(i) => {
                    self.active = Some(i);
                    if i > 0 {
                        self.close_menu(cx); // the tree leaves it to its opener
                    }
                    true
                }
                Pointer::Activate(i) => {
                    self.run(cx, i);
                    true
                }
                Pointer::Used => true,
                Pointer::Pass => false,
            };
        }
        let stops = Breadcrumb::stops(&rects);
        match event {
            Event::Focus(on) => self.focused = on,
            Event::Item(i) => self.run(cx, i),
            Event::Layer(action) => {
                self.open = false;
                if let Action::Command(level) = action {
                    cx.emit(Action::Select(level as usize));
                }
            }
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => {
                let at = self.current(&stops).and_then(|a| stops.iter().position(|s| *s == a));
                if let Some(to) = key_step(key, Key::Left, Key::Right, stops.len(), at, |_| true) {
                    self.active = Some(stops[to]);
                    cx.redraw();
                    return true;
                }
                match key {
                    Key::Enter | Key::Space => {
                        if let Some(i) = self.current(&stops) {
                            self.run(cx, i);
                        }
                    }
                    _ => return false,
                }
            }
            _ => return false,
        }
        cx.redraw();
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: self.active.or(Some(self.levels.len())), ..Access::new(Role::Navigation, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (_, rects) = self.places(env, r);
        Breadcrumb::stops(&rects)
            .into_iter()
            .map(|index| {
                let name = if index == 0 { DOTS } else { &self.levels[index - 1] };
                let mut access = Access::new(Role::Button, name);
                access.selected = (index == self.levels.len()).then_some(true);
                access.expanded = (index == 0).then_some(self.open);
                AccessItem { index, rect: rects[index], access }
            })
            .collect()
    }
}
