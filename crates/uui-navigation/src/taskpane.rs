// SPDX-License-Identifier: MPL-2.0

//! Task pane: groups of commands beside the contents, each group with a header
//! that shows or hides it (WAI-ARIA "Disclosure" pattern).

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, among, step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{intersect, is_empty};
use uui_core::*;

use crate::kept::{Kept, cut, leave, lined, place, repaint};

/// A command of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskItem {
    /// The number told in `Action::Command`.
    pub command: u32,
    /// Text.
    pub label: String,
    /// Icon.
    pub icon: Option<Icon>,
}

impl TaskItem {
    /// A command.
    pub fn new(command: u32, label: &str) -> TaskItem {
        TaskItem { command, label: label.into(), icon: None }
    }

    /// Sets the icon.
    pub fn icon(mut self, icon: Icon) -> TaskItem {
        self.icon = Some(icon);
        self
    }
}

/// A group of commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskGroup {
    /// Text of the header.
    pub title: String,
    /// The commands show.
    pub open: bool,
    /// The commands.
    pub items: Vec<TaskItem>,
}

impl TaskGroup {
    /// An open group.
    pub fn new(title: &str, items: Vec<TaskItem>) -> TaskGroup {
        TaskGroup { title: title.into(), open: true, items }
    }

    /// Starts open or closed.
    pub fn open(mut self, on: bool) -> TaskGroup {
        self.open = on;
        self
    }
}

/// The pane. Emits `Command(n)` for a command and `Open(bool)` when a group
/// opens or closes (see [`TaskPane::toggled`]).
#[derive(Clone, Debug, Default)]
pub struct TaskPane {
    groups: Vec<TaskGroup>,
    name: String,
    active: usize,
    toggled: Option<usize>,
    track: Track,
    focused: bool,
    bar: ScrollBar,
    places: Kept<Places>,
}

/// A visible line: a header, or a command of a group.
#[derive(Clone, Copy, Debug)]
struct Line {
    group: usize,
    item: Option<usize>,
    /// Top and bottom, from the top of the content.
    span: (i32, i32),
}

/// The visible lines, where they are on the window and the height of the
/// content.
#[derive(Clone, Debug)]
struct Places {
    lines: Vec<Line>,
    rects: Vec<Rect>,
    content: i32,
}

impl TaskPane {
    /// A pane with these groups.
    pub fn new(name: &str, groups: Vec<TaskGroup>) -> TaskPane {
        TaskPane { groups, name: name.into(), ..TaskPane::default() }
    }

    /// The groups.
    pub fn groups(&self) -> &[TaskGroup] {
        &self.groups
    }

    /// The groups, to change them.
    pub fn groups_mut(&mut self) -> &mut Vec<TaskGroup> {
        self.places.clear();
        &mut self.groups
    }

    /// The group that was last opened or closed.
    pub fn toggled(&self) -> Option<usize> {
        self.toggled
    }

    /// The lines and the height of the content.
    fn lines(&self, env: &Env) -> (Vec<Line>, i32) {
        let (pad, gap) = (env.size(Size::CardPad), env.size(Size::Gap));
        let head = lined(env, Size::SideItem, TextRole::Strong);
        let row = env.row(Size::Row, TextRole::Body);
        let mut lines = Vec::new();
        let mut y = pad;
        for (group, g) in self.groups.iter().enumerate() {
            lines.push(Line { group, item: None, span: (y, y + head) });
            y += head;
            if g.open && !g.items.is_empty() {
                y += gap / 2;
                for item in 0..g.items.len() {
                    lines.push(Line { group, item: Some(item), span: (y, y + row) });
                    y += row;
                }
                y += gap / 2;
            }
            y += pad;
        }
        (lines, y)
    }

    /// Scrolling and folding forget what was kept.
    fn places(&self, env: &Env, r: Rect) -> Rc<Places> {
        self.places.get(r, || {
            let (lines, content) = self.lines(env);
            let pad = env.size(Size::CardPad);
            let right = r[2] - self.bar.thickness(env, r, content) - pad;
            let top = r[1] - self.bar.offset(r, content);
            let rects = lines.iter().map(|l| [r[0] + pad, top + l.span.0, right, top + l.span.1]).collect();
            Places { lines, rects, content }
        })
    }

    fn run(&mut self, cx: &mut EventCx<'_>, line: Line) {
        match line.item {
            Some(i) => cx.emit(Action::Command(self.groups[line.group].items[i].command)),
            None => {
                let open = !self.groups[line.group].open;
                self.set(cx, line.group, open);
            }
        }
    }

    fn set(&mut self, cx: &mut EventCx<'_>, group: usize, open: bool) {
        if self.groups[group].open != open {
            self.groups[group].open = open;
            self.toggled = Some(group);
            cx.emit(Action::Open(open));
            self.places.clear();
            cx.redraw();
            cx.relayout();
        }
    }

    /// Moves the keyboard to a line.
    fn go(&mut self, cx: &mut EventCx<'_>, rects: &[Rect], k: usize) {
        for k in [self.active.min(rects.len().saturating_sub(1)), k] {
            if let Some(q) = rects.get(k) {
                repaint(cx, *q);
            }
        }
        self.active = k;
    }

    /// Scrolls to a line. The lines after a header only move when it opens or
    /// closes.
    fn show(&mut self, cx: &mut EventCx<'_>, k: usize) {
        let now = self.places(cx.env, cx.rect);
        if let Some(l) = now.lines.get(k) {
            let before = self.bar;
            if self.bar.show(cx.rect, now.content, l.span.0, l.span.1) {
                self.scrolled(cx, &now, &before);
            }
        }
    }

    /// The bar scrolled the lines from where they are in `places`: none is lit until the pointer is told again.
    fn scrolled(&mut self, cx: &mut EventCx<'_>, places: &Places, before: &ScrollBar) {
        let (r, content) = (cx.rect, places.content);
        let area = [r[0], r[1], r[2] - self.bar.thickness(cx.env, r, content), r[3]];
        if let Some(k) = self.track.hot.take() {
            leave(cx, place(&places.rects, k), area);
        }
        self.places.clear();
        self.bar.jumped(cx, before.offset(r, content), r, content, area);
    }

    fn name_of(&self, l: Line) -> &str {
        let g = &self.groups[l.group];
        l.item.map_or(&g.title, |i| &g.items[i].label)
    }

    fn paint_lines(&self, cx: &mut Paint<'_>, Places { lines, rects, .. }: &Places) {
        let still = cx.state.at_rest();
        let old = cx.target.clip();
        let clip = intersect(old, cx.rect);
        cx.target.set_clip(clip);
        let (gap, side) = (cx.size(Size::Gap), cx.size(Size::Icon));
        // the bodies go first, each behind the lines of its group
        for (k, l) in lines.iter().enumerate() {
            if l.item == Some(0) {
                let last = lines.iter().rposition(|x| x.group == l.group).unwrap_or(k);
                cx.common(Common::TaskPaneBody, [rects[k][0], rects[k][1] - gap / 2, rects[k][2], rects[last][3] + gap / 2], still);
            }
        }
        for (k, (l, &q)) in lines.iter().zip(rects).enumerate() {
            if !cut(cx, q, clip) {
                continue;
            }
            let state = self.track.state(cx.state, still, k).when(cx.state.has(State::FOCUSED) && self.active == k, State::FOCUSED);
            match l.item {
                None => {
                    let state = state.when(self.groups[l.group].open, State::OPEN);
                    cx.common(Common::TaskPaneHeader, q, state);
                    let edge = q[2] - cx.px(4);
                    let mark = [edge - side, q[1], edge, q[3]];
                    cx.label_text(TextRole::Strong, Common::TaskPaneHeader, state, self.name_of(*l), [q[0] + gap, q[1], mark[0], q[3]], Align::Start);
                    // themes cannot draw icons; one that marks the header with
                    // shapes puts its mark in this same place
                    let color = cx.label(Common::TaskPaneHeader, state);
                    draw_icon(cx.target, if self.groups[l.group].open { Icon::Up } else { Icon::Chevron }, mark, side * 3 / 4, color, false);
                }
                Some(i) => {
                    let item = &self.groups[l.group].items[i];
                    let link = cx.color(ColorRole::Link);
                    let mut x = q[0] + gap;
                    if let Some(mark) = item.icon {
                        draw_icon(cx.target, mark, [x, q[1], x + side, q[3]], side, link, false);
                        x += side + gap;
                    }
                    cx.text(TextRole::Body, &item.label, [x, q[1], q[2] - gap, q[3]], Align::Start, link);
                    let width = cx.env.width(TextRole::Body, &item.label).min(q[2] - gap - x);
                    let line = cx.env.stroke(1);
                    let under = cx.env.baseline(TextRole::Body, q) + line;
                    if state.has(State::HOT) || state.has(State::FOCUSED) {
                        cx.target.fill([x, under, x + width.max(0), under + line], link);
                    }
                    if state.has(State::FOCUSED) {
                        cx.part(Part::FocusRect, [q[0] + cx.px(2), q[1], q[2] - cx.px(2), q[3]], state);
                    }
                }
            }
        }
        cx.target.set_clip(old);
    }
}

impl Widget for TaskPane {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (cx.size(Size::SideBar).min(max.0), self.lines(cx.env).1.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.places.clear();
        self.places(cx.env, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        cx.common(Common::TaskPane, r, still);
        let places = self.places(cx.env, r);
        cx.in_scroll(|cx| self.paint_lines(cx, &places));
        self.bar.paint(cx, r, places.content);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let places = self.places(cx.env, cx.rect);
        let Places { lines, rects, content } = &*places;
        self.bar.follow(cx, cx.rect, *content, event);
        let before = self.bar;
        if let Some(used) = self.bar.event(cx.env, cx.rect, *content, event) {
            // a wheel at the limit moves nothing
            if used {
                self.scrolled(cx, &places, &before);
            }
            return used;
        }
        let visible: Vec<Rect> = rects.iter().map(|q| intersect(*q, cx.rect)).collect();
        if let Some(pointer) = self.track.follow(cx, event, among(&visible), |k| place(&visible, k)) {
            return match pointer {
                Pointer::Down(k) => {
                    self.go(cx, rects, k);
                    true
                }
                Pointer::Activate(k) => {
                    self.run(cx, lines[k]);
                    true
                }
                Pointer::Used => true,
                Pointer::Pass => false,
            };
        }
        let n = lines.len();
        if n == 0 {
            return false;
        }
        let at = self.active.min(n - 1);
        match event {
            Event::Focus(on) => self.focused = on,
            Event::Item(k) if k < n => self.run(cx, lines[k]),
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => {
                let line = lines[at];
                let to = match key {
                    Key::Up => step(n, Some(at), false, |_| true),
                    Key::Down => step(n, Some(at), true, |_| true),
                    Key::Home => Some(0),
                    Key::End => Some(n - 1),
                    Key::Right if line.item.is_none() => {
                        self.set(cx, line.group, true);
                        Some(at)
                    }
                    Key::Left if line.item.is_none() => {
                        self.set(cx, line.group, false);
                        Some(at)
                    }
                    // from a command back to its header
                    Key::Left => lines.iter().position(|l| l.group == line.group),
                    Key::Enter | Key::Space => {
                        self.run(cx, line);
                        Some(at)
                    }
                    _ => return false,
                };
                self.go(cx, rects, to.unwrap_or(at));
                self.show(cx, self.active);
            }
            Event::Access(Some(k), what) if k < n => match what {
                AccessAction::Focus => {
                    self.go(cx, rects, k);
                    self.show(cx, k);
                }
                AccessAction::Expand | AccessAction::Collapse if lines[k].item.is_none() => {
                    self.go(cx, rects, k);
                    self.set(cx, lines[k].group, what == AccessAction::Expand);
                }
                AccessAction::Reveal => self.show(cx, k),
                _ => return false,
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
        // one Tab stop with arrows inside: that is a tool bar
        let lines: usize = self.groups.iter().map(|g| 1 + if g.open { g.items.len() } else { 0 }).sum();
        Access { active_item: lines.checked_sub(1).map(|last| self.active.min(last)), vertical: Some(true), ..Access::new(Role::ToolBar, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let places = self.places(env, r);
        places
            .lines
            .iter()
            .copied()
            .zip(places.rects.iter().copied())
            .enumerate()
            // one out of view takes Focus and Reveal by its index
            .filter(|(_, (_, q))| !is_empty(intersect(*q, r)))
            .map(|(index, (l, rect))| {
                let mut access = Access::new(Role::Button, self.name_of(l));
                access.expanded = l.item.is_none().then(|| self.groups[l.group].open);
                access.position = Some((index as u32 + 1, places.lines.len() as u32));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}
