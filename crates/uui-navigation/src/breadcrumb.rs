// SPDX-License-Identifier: MPL-2.0

//! Breadcrumb (WAI-ARIA "Breadcrumb" pattern), as an address made of
//! segments. When it does not fit, the first levels go to a "..." menu.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, among, key_step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::is_empty;
use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};

use crate::kept::{Kept, painted, place, repaint};

/// A path of levels, the current one last. Emits `Select(i)` with the level.
#[derive(Clone, Debug, Default)]
pub struct Breadcrumb {
    levels: Vec<String>,
    name: String,
    active: Option<usize>,
    track: Track,
    focused: bool,
    open: bool,
    places: Kept<(usize, Vec<Rect>)>,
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
        self.places.clear();
    }

    fn widths(&self, env: &mut Env) -> (Vec<i32>, i32, i32) {
        let gap = env.size(Size::Gap);
        let widths = self.levels.iter().map(|l| env.width(TextRole::Body, l) + 2 * gap).collect();
        (widths, env.width(TextRole::Body, DOTS) + 2 * gap, env.size(Size::Icon))
    }

    /// Space around the segments, above and at the sides: the text at the ends
    /// starts where that of a field does.
    fn pads(env: &Env) -> (i32, i32) {
        let pad = env.px(2);
        (pad, pad.max(env.size(Size::FieldPad) - env.size(Size::Gap)))
    }

    /// The first level shown and the rectangles: one of the "..." (empty when
    /// all levels fit) followed by one per level (empty when hidden).
    fn places(&self, env: &mut Env, r: Rect) -> Rc<(usize, Vec<Rect>)> {
        self.places.get(r, || self.lay_out(env, r))
    }

    fn lay_out(&self, env: &mut Env, r: Rect) -> (usize, Vec<Rect>) {
        let (widths, dots, sep) = self.widths(env);
        let n = widths.len();
        let (pad, side) = Breadcrumb::pads(env);
        let inner = [r[0] + side, r[1] + pad, r[2] - side, r[3] - pad];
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
            self.repaint_place(cx, 0);
        }
    }

    fn run(&mut self, cx: &mut EventCx<'_>, place: usize) {
        self.repaint_place(cx, place); // the ink of a key starts at a paint
        if place == 0 && self.open {
            self.close_menu(cx);
        } else if place == 0 {
            let (first, rects) = &*self.places(cx.env, cx.rect);
            let entries = self.levels[..*first].iter().enumerate().map(|(i, l)| MenuEntry::new(i as u32, l)).collect();
            cx.open(MenuPopup::new(entries).named(&self.name).active_first(), MenuPopup::layer_below(rects[0]));
            self.open = true;
        } else if place <= self.levels.len() {
            cx.emit(Action::Select(place - 1));
            self.close_menu(cx);
        }
    }

    fn repaint_place(&self, cx: &mut EventCx<'_>, place: usize) {
        let places = self.places(cx.env, cx.rect);
        repaint(cx, crate::kept::place(&places.1, place));
    }

    /// Moves the keyboard to a place.
    fn go(&mut self, cx: &mut EventCx<'_>, stops: &[usize], place: usize) {
        for i in self.current(stops).into_iter().chain([place]) {
            self.repaint_place(cx, i);
        }
        self.active = Some(place);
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
        let w = widths.iter().sum::<i32>() + sep * widths.len().saturating_sub(1) as i32 + 2 * Breadcrumb::pads(cx.env).1;
        // its segments are buttons, but it stands beside a search field
        let line = cx.env.line(TextRole::Body).max(cx.env.line(TextRole::Strong));
        (w.min(max.0), cx.size(Size::Button).min(cx.size(Size::Field)).max(line + 2 * Breadcrumb::pads(cx.env).0).min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.places.clear();
        self.places(cx.env, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        cx.common(Common::Breadcrumb, r, still);
        let (_, rects) = &*self.places(cx.env, r);
        let stops = Breadcrumb::stops(rects);
        let focus = self.current(&stops).filter(|_| cx.state.has(State::FOCUSED));
        for (k, &place) in stops.iter().enumerate() {
            let q = rects[place];
            let side = cx.size(Size::Icon);
            if !painted(cx, [q[0], q[1], q[2] + side, q[3]]) {
                continue;
            }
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
                let color = cx.color(ColorRole::TextDim);
                draw_icon(cx.target, Icon::Right, [q[2], q[1], q[2] + side, q[3]], side * 3 / 4, color, false);
            }
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (_, rects) = &*self.places(cx.env, cx.rect);
        let stops = Breadcrumb::stops(rects);
        if let Some(pointer) = self.track.follow(cx, event, among(rects), |i| place(rects, i)) {
            return match pointer {
                Pointer::Down(i) => {
                    self.go(cx, &stops, i);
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
        match event {
            Event::Focus(on) => self.focused = on,
            Event::Item(i) => self.run(cx, i),
            Event::Access(Some(i), what) if stops.contains(&i) => match what {
                AccessAction::Focus => {
                    self.go(cx, &stops, i);
                    if i > 0 {
                        self.close_menu(cx);
                    }
                }
                AccessAction::Expand if i == 0 => {
                    if !self.open {
                        self.run(cx, i);
                    }
                }
                AccessAction::Collapse if i == 0 => self.close_menu(cx),
                _ => return false,
            },
            Event::Layer(action) => {
                self.open = false;
                self.repaint_place(cx, 0);
                if let Action::Command(level) = action {
                    cx.emit(Action::Select(level as usize));
                }
            }
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => {
                let at = self.current(&stops).and_then(|a| stops.iter().position(|s| *s == a));
                if let Some(to) = key_step(key, Key::Left, Key::Right, stops.len(), at, |_| true) {
                    self.go(cx, &stops, stops[to]);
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
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        let active_item = self.places.last().and_then(|p| self.current(&Breadcrumb::stops(&p.1)));
        Access { active_item, vertical: Some(false), ..Access::new(Role::Navigation, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (_, rects) = &*self.places(env, r);
        Breadcrumb::stops(rects)
            .into_iter()
            .map(|index| {
                let access = if index == 0 {
                    Access { popup: Some(Popup::Menu), expanded: Some(self.open), ..Access::new(Role::Button, &env.words.more) }
                } else {
                    Access { current: index == self.levels.len(), ..Access::new(Role::Link, &self.levels[index - 1]) }
                };
                AccessItem { index, rect: rects[index], depth: 0, access }
            })
            .collect()
    }
}
