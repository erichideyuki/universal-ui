// SPDX-License-Identifier: MPL-2.0

//! Destinations of an app: side bar and rail (one component) and the
//! navigation bar of small screens. One stop of the Tab order; the arrows move
//! and Enter or Space chooses, so that looking around does not change screens.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::items::{Fold, Pointer, Track, Typed, key_step, step};
use uui_controls::{Badge, Icon, draw_icon, draw_turning};
use uui_core::shape::{centred, contains, intersect, is_empty};
use uui_core::*;

use crate::kept::{Kept, cut, leave, painted, repaint};

/// Colour of the icon of a destination.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tint {
    /// What the theme gives the icons of a side bar.
    #[default]
    Theme,
    /// The colour of the label.
    Mono,
    /// A colour of its own.
    Fixed(Rgb),
}

/// A destination, or a section title of a side bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavItem {
    /// Text.
    pub label: String,
    /// Icon.
    pub icon: Icon,
    /// Short text of a badge.
    pub badge: Option<String>,
    /// Plain text at the end of the row; not shown in a rail.
    pub count: Option<String>,
    /// Colour of the icon.
    pub tint: Tint,
    /// A title of a group of destinations: not chosen, not shown in a rail.
    pub section: bool,
    /// Depth, 0 at the top. An item belongs to the last one before it with a
    /// lower level.
    pub level: u8,
    /// `Some` when the items that belong to it can be folded, open or not.
    pub expanded: Option<bool>,
    /// A disabled destination is skipped.
    pub enabled: bool,
}

impl NavItem {
    /// A destination.
    pub fn new(icon: Icon, label: &str) -> NavItem {
        NavItem { label: label.into(), icon, badge: None, count: None, tint: Tint::Theme, section: false, level: 0, expanded: None, enabled: true }
    }

    /// A section title. With [`NavItem::expanded`] it folds its section.
    pub fn section(label: &str) -> NavItem {
        NavItem { section: true, ..NavItem::new(Icon::More, label) }
    }

    /// Adds a badge.
    pub fn badge(mut self, text: &str) -> NavItem {
        self.badge = Some(text.into());
        self
    }

    /// Adds a plain dim text at the end, such as the number of notes in a
    /// folder.
    pub fn count(mut self, text: &str) -> NavItem {
        self.count = Some(text.into());
        self
    }

    /// Sets the colour of the icon.
    pub fn tint(mut self, tint: Tint) -> NavItem {
        self.tint = tint;
        self
    }

    /// Sets the depth. What is right under a section title is not indented.
    pub fn level(mut self, level: u8) -> NavItem {
        self.level = level;
        self
    }

    /// Lets the user fold what belongs to it; it starts open or not.
    pub fn expanded(mut self, on: bool) -> NavItem {
        self.expanded = Some(on);
        self
    }

    /// Enables or disables it.
    pub fn enabled(mut self, on: bool) -> NavItem {
        self.enabled = on;
        self
    }

    /// The keyboard and the pointer reach it.
    fn can(&self) -> bool {
        self.enabled && !self.is_title()
    }

    /// A section title that does nothing.
    fn is_title(&self) -> bool {
        self.section && self.expanded.is_none()
    }
}

/// What an event did to the items.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Did {
    Nothing,
    Used,
    /// The keyboard went to an item.
    Moved(usize),
    /// An item was activated.
    Chose(usize),
}

/// Rectangle of an item; empty when it is not in the component.
type Places<'a> = &'a dyn Fn(usize) -> Rect;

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
    fn can(&self, rect: Places<'_>, i: usize) -> bool {
        self.items.get(i).is_some_and(NavItem::can) && !is_empty(rect(i))
    }

    fn current(&self, rect: Places<'_>) -> Option<usize> {
        let ok = |i: &usize| self.can(rect, *i);
        self.active.filter(ok).or(self.selected.filter(ok)).or_else(|| step(self.items.len(), None, true, |i| ok(&i)))
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, rect: Places<'_>, i: usize) {
        if self.can(rect, i) && !self.items[i].section {
            self.go(cx, rect, i);
            for i in self.selected.replace(i).into_iter().chain([i]) {
                repaint(cx, rect(i));
            }
            cx.emit(Action::Select(i));
        }
    }

    /// Moves the keyboard to an item.
    fn go(&mut self, cx: &mut EventCx<'_>, rect: Places<'_>, i: usize) {
        for i in self.current(rect).into_iter().chain([i]) {
            repaint(cx, rect(i));
        }
        self.active = Some(i);
    }

    /// Keys, focus and pointer; `forward` and `back` are the arrows along the
    /// component.
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event, rect: Places<'_>, forward: Key, back: Key) -> Did {
        let view = cx.rect;
        let n = self.items.len();
        let at = |x, y| (0..n).find(|i| contains(rect(*i), x, y)).filter(|_| contains(view, x, y));
        if let Some(pointer) = self.track.follow(cx, event, at, |i| intersect(rect(i), view)) {
            return match pointer {
                Pointer::Down(i) => {
                    if self.can(rect, i) {
                        self.go(cx, rect, i);
                    }
                    Did::Used
                }
                Pointer::Activate(i) => Did::Chose(i),
                Pointer::Used => Did::Used,
                Pointer::Pass => Did::Nothing,
            };
        }
        let from = self.current(rect);
        let to = match event {
            Event::Focus(on) => {
                self.focused = on;
                return from.filter(|_| on).map_or(Did::Used, Did::Moved);
            }
            Event::Item(i) => return Did::Chose(i),
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => match key_step(key, back, forward, n, from, |i| self.can(rect, i)) {
                None if matches!(key, Key::Enter | Key::Space) => return from.map_or(Did::Used, Did::Chose),
                None => return Did::Nothing,
                to => to,
            },
            Event::Text(c) if self.focused => {
                let (items, typed) = (&self.items, &mut self.typed);
                typed.find(cx.env.clock, c, from, n, |i| (items[i].can() && !is_empty(rect(i))).then(|| items[i].label.as_str()))
            }
            _ => return Did::Nothing,
        };
        to.map_or(Did::Used, |to| {
            self.go(cx, rect, to);
            Did::Moved(to)
        })
    }

    /// The item with the focus mark, if it is to be shown.
    fn marked(&self, cx: &Paint<'_>, rect: Places<'_>) -> Option<usize> {
        if cx.state.has(State::FOCUSED) { self.current(rect) } else { None }
    }

    fn state(&self, cx: &Paint<'_>, i: usize, marked: Option<usize>) -> State {
        self.track
            .state(cx.state, cx.state.at_rest(), i)
            .when(!self.items[i].enabled, State::DISABLED)
            .when(self.selected == Some(i), State::SELECTED)
            .when(marked == Some(i), State::FOCUSED)
    }

    /// The mark of the chosen one, in a theme that has it apart.
    fn paint_mark(&self, cx: &mut Paint<'_>, mark: Mark, chosen: Option<(usize, Rect)>, focus: Option<usize>) {
        let state = chosen.map_or(State::NONE, |(i, _)| self.state(cx, i, focus).without(State::SELECTED));
        cx.mark(mark, chosen, state);
    }

    fn tint(cx: &Paint<'_>, part: Common, item: &NavItem, state: State, label: Rgb) -> Rgb {
        match item.tint {
            _ if state.has(State::DISABLED) => label,
            Tint::Theme => cx.env.style.side_icon(part, state).unwrap_or(label),
            Tint::Mono => label,
            Tint::Fixed(color) => color,
        }
    }

    /// The icon of an item with its label below.
    fn stacked_icon(part: Common) -> Size {
        if part == Common::RailItem { Size::Icon } else { Size::NavigationIcon }
    }

    /// Height of an icon, the space below it and a label.
    fn stack(env: &Env, part: Common) -> i32 {
        env.size(Nav::stacked_icon(part)) + env.px(2) + env.line(TextRole::Navigation)
    }

    /// Icon above label. The two, with 2 px between them, are in the middle of
    /// the item: a theme that draws a mark around the icon finds it there.
    fn paint_stacked(&self, cx: &mut Paint<'_>, part: Common, i: usize, r: Rect, state: State) {
        cx.common(part, r, state);
        let inner = cx.env.content(Part::Common(part), r, state);
        let item = &self.items[i];
        let (side, line, gap) = (cx.size(Nav::stacked_icon(part)), cx.env.line(TextRole::Navigation), cx.px(2));
        let y = mid(inner[1], inner[3], Nav::stack(cx.env, part)).max(inner[1]);
        let x = mid(inner[0], inner[2], side);
        let color = cx.label(part, state);
        let icon = if part == Common::RailItem { Nav::tint(cx, part, item, state, color) } else { color };
        draw_icon(cx.target, item.icon, [x, y, x + side, y + side], side, icon, false);
        let top = y + side + gap;
        cx.text(TextRole::Navigation, &item.label, [inner[0] + gap, top, inner[2] - gap, top + line], Align::Centre, color);
        if let Some(badge) = &item.badge {
            let (w, h) = Badge::new(badge).extent(cx.env);
            let (x, y) = (x + side - cx.px(4), y - h / 3);
            badge_in(cx, badge, [x, y, x + w, y + h]);
        }
    }

    /// Icon beside label. `r` is the highlight; the marks keep `Gap` from its
    /// ends. `fold` is the column of the disclosure marks, and `turn` how far the one of this
    /// item has turned, while it does.
    fn paint_row(&self, cx: &mut Paint<'_>, i: usize, r: Rect, state: State, (depth, fold): (i32, i32), turn: Option<i32>) {
        let item = &self.items[i];
        let gap = cx.size(Size::Gap);
        if item.is_title() {
            let color = cx.color(ColorRole::TextDim);
            cx.text(TextRole::Small, &item.label, [r[0] + gap, r[1], r[2] - gap, r[3]], Align::Start, color);
            return;
        }
        let part = Common::SideItem;
        cx.common(part, r, state);
        let inner = cx.env.content(Part::Common(part), r, state);
        let color = cx.label(part, state);
        let quiet = !state.has(State::SELECTED) && !state.has(State::DISABLED);
        let dim = if quiet { cx.color(ColorRole::TextDim) } else { color };
        let mut end = inner[2] - gap;
        if let (true, Some(open)) = (item.section, item.expanded) {
            // at the end, so that the title starts where the icons do
            let side = cx.size(Size::SideIndent);
            fold_mark(cx, [end - side, inner[1], end, inner[3]], state, open, turn, dim);
            cx.text(TextRole::Small, &item.label, [inner[0] + gap, inner[1], end - side, inner[3]], Align::Start, dim);
            return;
        }
        let mut x = inner[0] + gap + depth * cx.size(Size::SideIndent);
        if let Some(open) = item.expanded {
            // the theme draws the mark for a row of a tree: a chosen item whose
            // face is not that of a chosen row takes the mark of any other
            let state = if cx.label(Common::ListRow, state) == color { state } else { state.without(State::SELECTED) };
            fold_mark(cx, [x, inner[1], x + fold, inner[3]], state, open, turn, dim);
        }
        x += fold;
        let side = cx.size(Size::Icon);
        let tint = Nav::tint(cx, part, item, state, color);
        draw_icon(cx.target, item.icon, [x, inner[1], x + side, inner[3]], side, tint, false);
        x += side + gap;
        if let Some(badge) = &item.badge {
            let w = Badge::new(badge).extent(cx.env).0;
            badge_in(cx, badge, [end - w, inner[1], end, inner[3]]);
            end -= w + gap;
        }
        if let Some(count) = &item.count {
            let w = cx.env.width(TextRole::Body, count).min((end - x).max(0));
            cx.text(TextRole::Body, count, [end - w, inner[1], end, inner[3]], Align::End, dim);
            end -= w + gap;
        }
        let role = cx.env.style.side_text(state);
        cx.text(role, &item.label, [x, inner[1], end, inner[3]], Align::Start, color);
    }

    /// `parent` gives the parent of an item in a bar with levels, whose items
    /// are those of a tree.
    fn accessible(&self, rect: Places<'_>, view: Rect, parent: Option<&dyn Fn(usize) -> Option<usize>>) -> Vec<AccessItem> {
        let shown = |i: &usize| !is_empty(rect(*i));
        // a title is not one of those that are counted
        let told = |i: &usize| !self.items[*i].is_title() && shown(i);
        let mut out = Vec::new();
        for index in (0..self.items.len()).filter(shown) {
            let at = intersect(rect(index), view);
            // one out of view takes Focus and Reveal by its index
            if is_empty(at) {
                continue;
            }
            let t = &self.items[index];
            let level = parent.map(|p| core::iter::successors(Some(index), |i| p(*i)).count() as u32);
            if t.is_title() {
                // a tree only has rows, and nothing can be done with this one
                let access = Access { level, disabled: parent.is_some(), ..Access::new(if parent.is_some() { Role::TreeItem } else { Role::Heading }, &t.label) };
                out.push(AccessItem { index, rect: at, depth: 0, access });
                continue;
            }
            let sibling = |i: &usize| parent.is_none_or(|p| p(*i) == p(index));
            let place = (0..=index).filter(told).filter(sibling).count() as u32;
            let total = place + (index + 1..self.items.len()).filter(told).filter(sibling).count() as u32;
            let mut access = Access::new(if parent.is_some() { Role::TreeItem } else { Role::Link }, &t.label);
            access.current = self.selected == Some(index);
            access.selected = (!t.section).then_some(access.current);
            access.disabled = !t.enabled;
            let more: Vec<&str> = t.badge.iter().chain(&t.count).map(|s| &**s).collect();
            access.description = more.join(", ");
            access.level = level;
            access.position = Some((place, total));
            access.expanded = t.expanded.filter(|_| parent.is_some());
            out.push(AccessItem { index, rect: at, depth: 0, access });
        }
        out
    }
}

/// The badge component itself, in the middle of a place.
fn badge_in(cx: &mut Paint<'_>, text: &str, rect: Rect) {
    let state = cx.state.at_rest();
    Badge::new(text).paint(&mut Paint { target: &mut *cx.target, env: &mut *cx.env, rect, child_rects: &[], state, focused: false, inherited: cx.inherited });
}

/// The mark of an item that folds, in the middle of a place: the expand mark of
/// the theme's trees, or an arrow.
fn fold_mark(cx: &mut Paint<'_>, place: Rect, state: State, open: bool, turn: Option<i32>, color: Rgb) {
    let side = place[2] - place[0];
    let place = centred(place, side, side);
    if !cx.try_part(Part::Common(Common::TreeToggle), place, state.without(State::FOCUSED).when(open, State::OPEN)) {
        draw_turning(cx.target, Icon::Right, Icon::Chevron, turn.unwrap_or(if open { ONE } else { 0 }), place, side, color);
    }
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
/// above label). Emits `Select(i)`, where `i` counts section titles too, and
/// `Open(bool)` when an item or a section is folded or unfolded (see
/// [`SideBar::toggled`]).
///
/// The items may have levels, as folders do. A rail shows only those of the
/// first level.
#[derive(Clone, Debug, Default)]
pub struct SideBar {
    nav: Nav,
    shape: Shape,
    bare: bool,
    toggled: Option<usize>,
    bar: ScrollBar,
    plan: Kept<Plan>,
    folding: Option<Folding>,
    /// Where the rows ended when they were last painted.
    right: Cell<i32>,
}

/// What an item uncovers, or covers again.
#[derive(Clone, Debug)]
struct Folding {
    fold: Fold,
    /// Height of all of it.
    whole: i32,
    /// With it all the items are in other places, and not only those below; and all of it is painted again, for that
    /// or for the scroll bar.
    all: (bool, bool),
    /// Where the items were before it closed.
    old: Option<Rc<Plan>>,
}

impl Folding {
    /// What is painted and what is in other places meanwhile, in a side bar at `r`; `row` is that of the arrow.
    fn areas(&self, r: Rect, row: Rect) -> (Rect, Rect) {
        let below = [r[0], row[3].clamp(r[1], r[3]), r[2], r[3]];
        (if self.all.1 { r } else { row }, if self.all.0 { r } else { below })
    }
}

/// The items as they are seen now, while some of them glide or fold.
struct Seen {
    plan: Rc<Plan>,
    top: i32,
    /// From this item on they are this much lower.
    gap: (usize, i32),
    /// Those that are uncovered up to where the gap begins.
    cut: usize,
    /// Those from this one on are not where they stay: the pointer does not mark them.
    moves: usize,
}

impl Seen {
    fn rect(&self, i: usize) -> Rect {
        let r = self.plan.rect(self.top, i);
        if i < self.gap.0 || is_empty(r) { r } else { [r[0], r[1] + self.gap.1, r[2], r[3] + self.gap.1] }
    }
}

/// Where an item is in the content, before it scrolls.
#[derive(Clone, Copy, Debug)]
struct Line {
    /// Top and bottom; equal when the item is not shown.
    span: (i32, i32),
    /// How many items, titles apart, it is inside of.
    depth: i32,
    parent: Option<usize>,
}

/// The items of a side bar in a rectangle.
#[derive(Clone, Debug)]
struct Plan {
    rail: bool,
    /// Some item folds: the keyboard and the roles are those of a tree.
    tree: bool,
    /// Width of the column of the fold marks; 0 when only sections fold.
    fold: i32,
    lines: Vec<Line>,
    /// Length of the content.
    content: i32,
    left: i32,
    right: i32,
}

impl Plan {
    /// Rectangle of item `i`, for content that starts at `top`.
    fn rect(&self, top: i32, i: usize) -> Rect {
        match self.lines.get(i) {
            Some(l) if l.span.0 < l.span.1 => [self.left, top + l.span.0, self.right, top + l.span.1],
            _ => [0; 4],
        }
    }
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

    /// Chooses a destination, without emitting. What it is inside of is not
    /// unfolded.
    pub fn set_selected(&mut self, i: Option<usize>) {
        self.nav.selected = i.filter(|i| self.nav.items.get(*i).is_some_and(|t| !t.section));
        self.nav.active = self.nav.selected;
    }

    /// The item folded or unfolded last by the user.
    pub fn toggled(&self) -> Option<usize> {
        self.toggled
    }

    /// The destinations.
    pub fn items(&self) -> &[NavItem] {
        &self.nav.items
    }

    /// The destinations, to change badges, counts and enabled states.
    pub fn items_mut(&mut self) -> &mut Vec<NavItem> {
        self.plan.clear();
        self.folding = None;
        &mut self.nav.items
    }

    /// The lines of the items and the length of the content.
    fn lines(&self, env: &Env, rail: bool) -> (Vec<Line>, i32) {
        let items = &self.nav.items;
        let gap = env.size(Size::Gap);
        let row = if rail {
            env.size(Size::RailItem).max(Nav::stack(env, Common::RailItem))
        } else {
            // a theme may give the chosen item another font
            let role = |state| env.row(Size::SideItem, env.style.side_text(state));
            role(State::NONE).max(role(State::SELECTED))
        };
        let (pad, title) = (gap / 2, env.row(Size::SideSection, TextRole::Small));
        let first_level = items.iter().filter(|t| !t.section).map(|t| t.level).min().unwrap_or(0);
        // the items the current one is inside of, and the level of a folded one
        let mut path: Vec<usize> = Vec::new();
        let mut folded: Option<u8> = None;
        let mut y = pad;
        let mut lines = Vec::with_capacity(items.len());
        for (i, t) in items.iter().enumerate() {
            while path.last().is_some_and(|p| items[*p].level >= t.level) {
                path.pop();
            }
            let parent = path.last().copied();
            let depth = path.iter().filter(|p| !items[**p].section).count() as i32;
            path.push(i);
            let hidden = if rail { t.section || t.level != first_level } else { folded.is_some_and(|l| t.level > l) };
            if hidden {
                lines.push(Line { span: (0, 0), depth, parent });
                continue;
            }
            folded = (t.expanded == Some(false)).then_some(t.level);
            if t.section && y > pad {
                y += gap;
            }
            let h = if t.section { title } else { row };
            lines.push(Line { span: (y, y + h), depth, parent });
            y += h;
        }
        (lines, y + pad)
    }

    fn plan(&self, env: &Env, r: Rect) -> Rc<Plan> {
        self.plan.get(r, || {
            let rail = match self.shape {
                Shape::Auto => r[2] - r[0] <= env.size(Size::Rail),
                s => s == Shape::Rail,
            };
            let (lines, content) = self.lines(env, rail);
            // the only owner of the inset: the theme fills all it is given
            let inset = if rail { 0 } else { env.size(Size::SideInset) };
            let items = &self.nav.items;
            Plan {
                rail,
                tree: !rail && items.iter().any(|t| t.expanded.is_some()),
                fold: if items.iter().any(|t| !t.section && t.expanded.is_some()) { env.size(Size::SideIndent) } else { 0 },
                lines,
                content,
                left: r[0] + inset,
                right: r[2] - self.bar.thickness(env, r, content) - inset,
            }
        })
    }

    /// Where the content starts now.
    fn top(&self, r: Rect, plan: &Plan) -> i32 {
        r[1] - self.bar.offset(r, plan.content)
    }

    fn show(&mut self, cx: &mut EventCx<'_>, plan: &Plan, i: usize) {
        let (from, to) = plan.lines[i].span;
        let pad = cx.size(Size::Gap) / 2;
        let before = self.bar;
        if self.bar.show(cx.rect, plan.content, from - pad, to + pad) {
            self.scrolled(cx, plan, &before);
        }
    }

    /// Where the items are seen: clear of the scroll bar.
    fn area(&self, env: &Env, r: Rect, content: i32) -> Rect {
        [r[0], r[1], r[2] - self.bar.thickness(env, r, content), r[3]]
    }

    /// The bar scrolled the items from where `before` is: none is lit until the pointer is told again.
    fn scrolled(&mut self, cx: &mut EventCx<'_>, plan: &Plan, before: &ScrollBar) {
        let r = cx.rect;
        let area = self.area(cx.env, r, plan.content);
        if let Some(i) = self.nav.track.hot.take() {
            leave(cx, plan.rect(r[1] - before.now(cx.env).offset(r, plan.content), i), area);
        }
        self.bar.scrolled(cx, before, r, plan.content, r, area);
    }

    /// Where the items are seen.
    fn seen(&self, env: &Env, r: Rect, plan: Rc<Plan>) -> Seen {
        let folding = self.folding.as_ref().filter(|f| f.fold.moves(env) && !plan.rail);
        let (plan, gap, cut) = match folding {
            Some(f) => {
                let shown = f.fold.shown(env, f.whole, r[3] - r[1]);
                (f.old.clone().unwrap_or(plan), (f.fold.first + f.fold.count, shown - f.whole), f.fold.first)
            }
            None => (plan, (usize::MAX, 0), usize::MAX),
        };
        let bar = self.bar.now(env);
        let top = r[1] - bar.offset(r, plan.content + gap.1);
        // with a branch on its way the others may be too
        let moves = if cut != usize::MAX && top != r[1] - self.bar.offset(r, self.plan(env, r).content) { 0 } else { cut };
        Seen { plan, top, gap, cut, moves }
    }

    /// The item under a point whose fold mark is there.
    fn mark_at(&self, env: &Env, plan: &Plan, top: i32, x: i32, y: i32) -> Option<usize> {
        let i = (0..plan.lines.len()).find(|i| contains(plan.rect(top, *i), x, y))?;
        let t = &self.nav.items[i];
        let from = plan.left + env.size(Size::Gap) + plan.lines[i].depth * env.size(Size::SideIndent);
        (plan.tree && t.can() && !t.section && t.expanded.is_some() && (from..from + plan.fold).contains(&x)).then_some(i)
    }

    /// Folds or unfolds an item.
    fn fold(&mut self, cx: &mut EventCx<'_>, i: usize) {
        let before = self.plan(cx.env, cx.rect);
        let items = &mut self.nav.items;
        let Some(open) = &mut items[i].expanded else { return };
        *open = !*open;
        let open = *open;
        self.toggled = Some(i);
        cx.emit(Action::Open(open));
        // an item takes the choice from inside it, as in a tree; a section
        // cannot be chosen, and keeps it for when it opens
        let level = items[i].level;
        let inside = |s: usize| s > i && items[i + 1..=s].iter().all(|t| t.level > level);
        if !open && !items[i].section && self.nav.selected.is_some_and(inside) {
            self.nav.selected = Some(i);
            cx.emit(Action::Select(i));
            // the item it was on is being covered: on its way the mark would be over others
            cx.drop_mark(Mark::Side);
        }
        self.nav.active = Some(i);
        self.nav.track = Track::default();
        self.plan.clear();
        let now = self.plan(cx.env, cx.rect);
        let count = self.nav.items[i + 1..].iter().take_while(|t| t.level > level).count();
        let fold = Fold { first: i + 1, count, open };
        // what is above goes too when it is scrolled in another way, or a scroll bar comes or is there: its thumb changes
        let (from, to) = (self.top(cx.rect, &before), self.top(cx.rect, &now));
        let all = (from != to, (from, before.right) != (to, now.right) || self.bar.thickness(cx.env, cx.rect, now.content) > 0);
        let folding = Folding { fold, all, whole: (now.content - before.content).abs(), old: (!open).then_some(before) };
        let (row, area) = folding.areas(cx.rect, now.rect(to, i));
        let last = self.folding.replace(folding);
        fold.begin(cx, last.map(|f| f.fold), row, area);
        cx.redraw();
        // it may ask for another height
        cx.relayout();
    }

    /// Right unfolds or goes in, Left folds or goes out.
    fn fold_key(&mut self, cx: &mut EventCx<'_>, plan: &Plan, rect: Places<'_>, inwards: bool) {
        let Some(i) = self.nav.current(rect) else { return };
        let to = match (inwards, self.nav.items[i].expanded) {
            (true, Some(false)) | (false, Some(true)) => return self.fold(cx, i),
            (true, Some(true)) => (i + 1..plan.lines.len()).find(|k| plan.lines[*k].parent == Some(i) && self.nav.can(rect, *k)),
            (true, None) => None,
            (false, _) => plan.lines[i].parent.filter(|p| self.nav.can(rect, *p)),
        };
        if let Some(to) = to {
            self.nav.go(cx, rect, to);
            self.show(cx, plan, to);
        }
    }

    /// The items and the mark of the chosen one.
    fn paint_items(&self, cx: &mut Paint<'_>, seen: &Seen, fold: Option<Fold>, marked: Option<usize>) {
        let plan = &seen.plan;
        if self.right.replace(plan.right) != plan.right {
            // the marks of the sections go with the end of the rows
            cx.renew(cx.rect);
        }
        let old = cx.target.clip();
        let clip = intersect(old, cx.rect);
        // a branch is uncovered up to what comes after it
        let end = (seen.gap.0..plan.lines.len()).map(|i| seen.rect(i)).find(|q| !is_empty(*q)).map_or(seen.top + plan.content + seen.gap.1, |q| q[1]);
        let clip_of = |i: usize| if (seen.cut..seen.gap.0).contains(&i) { [clip[0], clip[1], clip[2], clip[3].min(end).max(clip[1])] } else { clip };
        for (i, line) in plan.lines.iter().enumerate() {
            let q = seen.rect(i);
            if !cut(cx, q, clip_of(i)) {
                continue;
            }
            let state = self.nav.state(cx, i, marked);
            let state = if i >= seen.moves { state.without(State::HOT) } else { state };
            if plan.rail {
                self.nav.paint_stacked(cx, Common::RailItem, i, q, state);
            } else {
                let turn = fold.filter(|f| f.first == i + 1).map(|f| f.share(cx.env));
                self.nav.paint_row(cx, i, q, state, (line.depth, plan.fold), turn);
            }
        }
        let mark = if plan.rail { Mark::Rail } else { Mark::Side };
        let chosen = self.nav.selected.map(|i| (i, seen.rect(i))).filter(|c| !is_empty(c.1));
        cx.target.set_clip(chosen.map_or(clip, |c| clip_of(c.0)));
        self.nav.paint_mark(cx, mark, chosen, marked);
        cx.target.set_clip(old);
    }
}

impl Widget for SideBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let rail = self.shape == Shape::Rail;
        let w = cx.size(if rail { Size::Rail } else { Size::SideBar });
        (w.min(max.0), self.lines(cx.env, rail).1.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.plan.clear();
        self.plan(cx.env, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        if !self.bare {
            let state = cx.state.at_rest();
            cx.common(Common::SideBar, r, state);
        }
        let now = self.plan(cx.env, r);
        let folding = self.folding.as_ref().filter(|_| !now.rail);
        let fold = folding.map(|f| f.fold);
        if let Some(f) = folding {
            let (row, area) = f.areas(r, now.rect(self.top(r, &now), f.fold.first - 1));
            f.fold.step(cx, row, area);
        }
        self.bar.glide_rows(cx, r, now.content, r, self.area(cx.env, r, now.content));
        let marked = self.nav.marked(cx, &|i| now.rect(0, i));
        let seen = self.seen(cx.env, r, now);
        let plan = &seen.plan;
        cx.in_scroll(|cx| self.paint_items(cx, &seen, fold, marked));
        // a bar as high as its items has its new height already: what is cut on the way does not scroll
        if seen.cut == usize::MAX || self.folding.as_ref().is_some_and(|f| f.all.1) {
            self.bar.paint(cx, r, plan.content + seen.gap.1);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let r = cx.rect;
        let plan = self.plan(cx.env, r);
        self.bar.follow(cx, r, plan.content, event);
        let before = self.bar;
        if let Some(used) = self.bar.event(cx.env, r, plan.content, event) {
            // a wheel at the limit moves nothing
            if used {
                self.scrolled(cx, &plan, &before);
            }
            return used;
        }
        let top = r[1] - self.bar.now(cx.env).offset(r, plan.content);
        if matches!(event, Event::Move { .. }) && top != self.top(r, &plan) {
            // while they glide none is lit; at the end the tree tells where the pointer is
            return true;
        }
        let rect = |i: usize| plan.rect(top, i);
        match event {
            Event::Down { x, y, button: Button::Main, .. } => {
                if let Some(i) = self.mark_at(cx.env, &plan, top, x, y) {
                    self.fold(cx, i);
                    return true;
                }
            }
            Event::Key(key @ (Key::Left | Key::Right), m) if plan.tree && self.nav.focused && !(m.ctrl || m.alt || m.meta) => {
                self.fold_key(cx, &plan, &rect, key == Key::Right);
                return true;
            }
            Event::Access(Some(i), what) if !is_empty(rect(i)) => {
                match what {
                    AccessAction::Focus if self.nav.can(&rect, i) => {
                        self.nav.go(cx, &rect, i);
                        self.show(cx, &plan, i);
                    }
                    AccessAction::Expand | AccessAction::Collapse if plan.tree && self.nav.items[i].can() && self.nav.items[i].expanded.is_some() => {
                        if self.nav.items[i].expanded != Some(what == AccessAction::Expand) {
                            self.fold(cx, i);
                        }
                    }
                    AccessAction::Reveal => self.show(cx, &plan, i),
                    _ => return false,
                }
                return true;
            }
            _ => {}
        }
        match self.nav.event(cx, event, &rect, Key::Down, Key::Up) {
            Did::Nothing => return false,
            Did::Used => {}
            Did::Moved(i) => self.show(cx, &plan, i),
            Did::Chose(i) if self.nav.can(&rect, i) => {
                if self.nav.items[i].section {
                    self.fold(cx, i);
                } else {
                    self.nav.choose(cx, &rect, i);
                }
            }
            Did::Chose(_) => {}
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
        let plan = self.plan.last();
        let rect = |i: usize| plan.as_ref().map_or([0, 0, 1, 1], |p| p.rect(0, i));
        let role = if plan.as_ref().is_some_and(|p| p.tree) { Role::Tree } else { Role::Navigation };
        Access { active_item: self.nav.current(&rect), vertical: Some(true), ..Access::new(role, &self.nav.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let plan = self.plan(env, r);
        let top = self.top(r, &plan);
        let parent = |i: usize| plan.lines[i].parent;
        self.nav.accessible(&|i| plan.rect(top, i), r, if plan.tree { Some(&parent) } else { None })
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

    /// Where each item goes: equal shares, without the section titles.
    fn places(&self, r: Rect) -> impl Fn(usize) -> Rect + use<> {
        let shown: Vec<bool> = self.nav.items.iter().map(|t| !t.section).collect();
        let n = shown.iter().filter(|s| **s).count() as i32;
        move |i| {
            if !shown.get(i).is_some_and(|s| *s) {
                return [0; 4];
            }
            let at = shown[..i].iter().filter(|s| **s).count() as i32;
            let x = |k: i32| r[0] + (r[2] - r[0]) * k / n;
            [x(at), r[1], x(at + 1), r[3]]
        }
    }
}

impl Widget for NavigationBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let w = self.nav.items.len() as i32 * cx.size(Size::Rail);
        (w.min(max.0), cx.size(Size::NavigationBar).max(Nav::stack(cx.env, Common::NavigationItem)).min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let state = cx.state.at_rest();
        cx.common(Common::NavigationBar, r, state);
        let rect = self.places(r);
        let marked = self.nav.marked(cx, &rect);
        for i in 0..self.nav.items.len() {
            if painted(cx, rect(i)) {
                let state = self.nav.state(cx, i, marked);
                self.nav.paint_stacked(cx, Common::NavigationItem, i, rect(i), state);
            }
        }
        let chosen = self.nav.selected.map(|i| (i, rect(i))).filter(|c| !is_empty(c.1));
        self.nav.paint_mark(cx, Mark::Navigation, chosen, marked);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rect = self.places(cx.rect);
        if let Event::Access(Some(i), AccessAction::Focus) = event
            && self.nav.can(&rect, i)
        {
            self.nav.go(cx, &rect, i);
            return true;
        }
        match self.nav.event(cx, event, &rect, Key::Right, Key::Left) {
            Did::Nothing => return false,
            Did::Chose(i) => self.nav.choose(cx, &rect, i),
            Did::Used | Did::Moved(_) => {}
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
        Access { active_item: self.nav.current(&self.places([0, 0, 1 << 16, 1])), vertical: Some(false), ..Access::new(Role::Navigation, &self.nav.name) }
    }

    fn access_items(&self, _: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.nav.accessible(&self.places(r), r, None)
    }
}
