// SPDX-License-Identifier: MPL-2.0

//! Task pane: groups of commands beside the contents, each group with a header
//! that shows or hides it (WAI-ARIA "Disclosure" pattern).

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, among, step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{intersect, is_empty};
use uui_core::*;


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
}

/// A visible line: a header, or a command of a group.
#[derive(Clone, Copy)]
struct Line {
    group: usize,
    item: Option<usize>,
    /// Top and bottom, from the top of the content.
    span: (i32, i32),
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
        &mut self.groups
    }

    /// The group that was last opened or closed.
    pub fn toggled(&self) -> Option<usize> {
        self.toggled
    }

    /// The lines and the height of the content.
    fn lines(&self, env: &Env) -> (Vec<Line>, i32) {
        let (pad, gap) = (env.style.size(Size::CardPad), env.style.size(Size::Gap));
        let head = env.style.size(Size::SideItem).max(env.line(TextRole::Strong));
        let row = env.style.size(Size::Row);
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

    fn rects(&self, env: &Env, r: Rect) -> (Vec<Line>, Vec<Rect>, i32) {
        let (lines, content) = self.lines(env);
        let pad = env.style.size(Size::CardPad);
        let right = r[2] - self.bar.thickness(env, r, content) - pad;
        let top = r[1] - self.bar.offset(r, content);
        let rects = lines.iter().map(|l| [r[0] + pad, top + l.span.0, right, top + l.span.1]).collect();
        (lines, rects, content)
    }

    fn run(&mut self, cx: &mut EventCx<'_>, line: Line) {
        match line.item {
            Some(i) => cx.emit(Action::Command(self.groups[line.group].items[i].command)),
            None => {
                let open = !self.groups[line.group].open;
                self.set(cx, line.group, open);
            }
        }
        cx.redraw();
    }

    fn set(&mut self, cx: &mut EventCx<'_>, group: usize, open: bool) {
        if self.groups[group].open != open {
            self.groups[group].open = open;
            self.toggled = Some(group);
            cx.emit(Action::Open(open));
            cx.relayout();
        }
    }

    fn name_of(&self, l: Line) -> &str {
        let g = &self.groups[l.group];
        l.item.map_or(&g.title, |i| &g.items[i].label)
    }
}

impl Widget for TaskPane {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (cx.size(Size::SideBar).min(max.0), self.lines(cx.env).1.min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        cx.common(Common::TaskPane, r, still);
        let (lines, rects, content) = self.rects(cx.env, r);
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, r));
        let (gap, side) = (cx.size(Size::Gap), cx.size(Size::Icon));
        // the bodies go first, each behind the lines of its group
        for (k, l) in lines.iter().enumerate() {
            if l.item == Some(0) {
                let last = lines.iter().rposition(|x| x.group == l.group).unwrap_or(k);
                cx.common(Common::TaskPaneBody, [rects[k][0], rects[k][1] - gap / 2, rects[k][2], rects[last][3] + gap / 2], still);
            }
        }
        for (k, (l, &q)) in lines.iter().zip(&rects).enumerate() {
            if is_empty(intersect(q, r)) {
                continue;
            }
            let state = self.track.state(cx.state, still, k).when(cx.state.has(State::FOCUSED) && self.active == k, State::FOCUSED);
            match l.item {
                None => {
                    let state = state.when(self.groups[l.group].open, State::OPEN);
                    cx.common(Common::TaskPaneHeader, q, state);
                    let mark = [q[2] - 4 - side, q[1], q[2] - 4, q[3]];
                    cx.label_text(TextRole::Strong, Common::TaskPaneHeader, state, self.name_of(*l), [q[0] + gap, q[1], mark[0], q[3]], Align::Start);
                    // themes cannot draw icons; one that marks the header with
                    // shapes puts its mark in this same place
                    let color = cx.label(Common::TaskPaneHeader, state);
                    draw_icon(cx.target, if self.groups[l.group].open { Icon::Up } else { Icon::Chevron }, mark, side - 4, color, false);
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
                    let under = (q[1] + q[3] + cx.env.line(TextRole::Body)) / 2 - 2;
                    if state.has(State::HOT) || state.has(State::FOCUSED) {
                        cx.target.fill([x, under, x + width.max(0), under + 1], link);
                    }
                    if state.has(State::FOCUSED) {
                        cx.part(Part::FocusRect, [q[0] + 2, q[1], q[2] - 2, q[3]], state);
                    }
                }
            }
        }
        cx.target.set_clip(old);
        self.bar.paint(cx, r, content);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (lines, rects, content) = self.rects(cx.env, cx.rect);
        if let Some(used) = self.bar.event(cx.env, cx.rect, content, event)
            && !matches!(event, Event::Key(..))
        {
            cx.redraw();
            return used;
        }
        let visible: Vec<Rect> = rects.iter().map(|q| intersect(*q, cx.rect)).collect();
        if let Some(pointer) = self.track.pointer(cx, event, among(&visible)) {
            return match pointer {
                Pointer::Down(k) => {
                    self.active = k;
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
                self.active = to.unwrap_or(at);
                // the lines after a header only move when it opens or closes
                let (now, _) = self.lines(cx.env);
                if let Some(l) = now.get(self.active) {
                    let content = self.lines(cx.env).1;
                    self.bar.show(cx.rect, content, l.span.0, l.span.1);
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
        Access { active_item: Some(self.active), ..Access::new(Role::Navigation, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (lines, rects, _) = self.rects(env, r);
        lines
            .into_iter()
            .zip(rects)
            .enumerate()
            .filter(|(_, (_, q))| !is_empty(intersect(*q, r)))
            .map(|(index, (l, rect))| {
                let mut access = Access::new(Role::Button, self.name_of(l));
                access.expanded = l.item.is_none().then(|| self.groups[l.group].open);
                AccessItem { index, rect, access }
            })
            .collect()
    }
}
