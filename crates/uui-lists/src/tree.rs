// SPDX-License-Identifier: MPL-2.0

//! A tree with expandable nodes and single selection.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Ref, RefCell};

use uui_controls::items::{Rows, Typed};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{centred, contains, inset, intersect};
use uui_core::*;

use crate::rows::{frame_clips, border, highlight, hover, paint_frame, row_pad, row_state, target};

/// A node of a [`Tree`]. The `id` is chosen by the app and must be unique in
/// the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    /// Told in `Action::Select`.
    pub id: u32,
    /// Text.
    pub label: String,
    /// Icon before the text.
    pub icon: Option<Icon>,
    /// Nodes below it.
    pub children: Vec<TreeNode>,
    /// Its children are shown.
    pub expanded: bool,
}

impl TreeNode {
    /// A leaf.
    pub fn new(id: u32, label: &str) -> TreeNode {
        TreeNode { id, label: label.into(), icon: None, children: Vec::new(), expanded: false }
    }

    /// Sets the icon.
    pub fn icon(mut self, icon: Icon) -> TreeNode {
        self.icon = Some(icon);
        self
    }

    /// Adds a child.
    pub fn child(mut self, node: TreeNode) -> TreeNode {
        self.children.push(node);
        self
    }

    /// Starts expanded or not.
    pub fn expanded(mut self, on: bool) -> TreeNode {
        self.expanded = on;
        self
    }

    fn find(&mut self, id: u32) -> Option<&mut TreeNode> {
        if self.id == id {
            return Some(self);
        }
        self.children.iter_mut().find_map(|c| c.find(id))
    }
}

/// A line of the tree that is not inside a collapsed node.
#[derive(Clone, Debug)]
struct Line {
    /// Place among its siblings.
    at: usize,
    depth: i32,
    /// The line of the node above it.
    parent: Option<usize>,
}

/// The lines in order, kept until something opens or closes: painting and the
/// pointer never walk through the whole tree.
#[derive(Clone, Debug)]
struct Lines {
    all: Vec<Line>,
    /// The line of the selected node.
    active: Option<usize>,
}

impl Lines {
    /// The line with the focus: the first one when nothing is selected.
    fn current(&self) -> Option<usize> {
        self.active.or((!self.all.is_empty()).then_some(0))
    }
}

/// A tree. Emits `Select(id)` when another node is chosen, `Open(bool)` when
/// one is expanded or collapsed (see [`Tree::toggled`]) and `Click` when a
/// node is activated by Enter or a double click.
#[derive(Clone, Debug)]
pub struct Tree {
    roots: Vec<TreeNode>,
    /// `None` after a change, until it is asked for.
    lines: RefCell<Option<Lines>>,
    selected: Option<u32>,
    hot: Option<usize>,
    toggled: Option<u32>,
    bar: ScrollBar,
    typed: Typed,
    visible: usize,
    framed: bool,
    name: String,
}

/// Width a tree asks for when nothing limits it, in logical pixels (our choice).
const WIDTH: i32 = 240;

fn walk(nodes: &[TreeNode], depth: i32, parent: Option<usize>, selected: Option<u32>, out: &mut Lines) {
    for (at, node) in nodes.iter().enumerate() {
        let line = out.all.len();
        out.all.push(Line { at, depth, parent });
        if out.active.is_none() && Some(node.id) == selected {
            out.active = Some(line);
        }
        if node.expanded {
            walk(&node.children, depth + 1, Some(line), selected, out);
        }
    }
}

impl Tree {
    /// A tree from its top nodes.
    pub fn new(roots: Vec<TreeNode>) -> Tree {
        Tree { roots, lines: RefCell::new(None), selected: None, hot: None, toggled: None, bar: ScrollBar::default(), typed: Typed::default(), visible: 10, framed: true, name: String::new() }
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> Tree {
        self.name = name.into();
        self
    }

    /// Selects a node from the start.
    pub fn selected(mut self, id: u32) -> Tree {
        self.select(Some(id));
        self
    }

    /// Rows in the height it asks for (10 by default).
    pub fn visible_rows(mut self, rows: usize) -> Tree {
        self.visible = rows.max(1);
        self
    }

    /// Without the border and without a background: what is behind shows.
    pub fn frameless(mut self) -> Tree {
        self.framed = false;
        self
    }

    /// The selected node.
    pub fn selection(&self) -> Option<u32> {
        self.selected
    }

    /// Selects a node; its ancestors are not expanded.
    pub fn select(&mut self, id: Option<u32>) {
        self.selected = id;
        self.lines.take();
    }

    /// The node expanded or collapsed last by the user.
    pub fn toggled(&self) -> Option<u32> {
        self.toggled
    }

    /// The top nodes.
    pub fn roots(&self) -> &[TreeNode] {
        &self.roots
    }

    /// A node, to be changed (to load children on demand, for example).
    pub fn node_mut(&mut self, id: u32) -> Option<&mut TreeNode> {
        self.lines.take();
        self.roots.iter_mut().find_map(|n| n.find(id))
    }

    fn lines(&self) -> Ref<'_, Lines> {
        let known = self.lines.borrow().is_some();
        if !known {
            let mut lines = Lines { all: Vec::new(), active: None };
            walk(&self.roots, 0, None, self.selected, &mut lines);
            self.lines.replace(Some(lines));
        }
        Ref::map(self.lines.borrow(), |l| l.as_ref().expect("just made"))
    }

    /// The node of a line and its siblings.
    fn siblings(&self, lines: &Lines, line: usize) -> (&TreeNode, &[TreeNode]) {
        let Line { at, parent, .. } = lines.all[line];
        let all = parent.map_or(&self.roots, |p| &self.siblings(lines, p).0.children);
        (&all[at], all)
    }

    /// The node of a line, when there is such a line.
    fn node(&self, line: usize) -> Option<&TreeNode> {
        let lines = self.lines();
        (line < lines.all.len()).then(|| self.siblings(&lines, line).0)
    }

    fn rows(&self, env: &Env, r: Rect) -> Rows {
        Rows::new(env, &self.bar, inset(r, border(env, self.framed)), env.row(Size::TreeRow, TextRole::Body), self.lines().all.len(), row_pad(env, self.framed))
    }

    /// The room of the expand mark in a row: a column as wide as an icon, or as
    /// a level when that is more, so that the marks of a level are under the
    /// labels of the level above. The mark itself is about half an icon wide:
    /// at the first level it starts where the text of other rows does.
    fn mark(env: &Env, row: Rect, depth: i32) -> Rect {
        let (level, icon, q) = (env.size(Size::SideIndent), env.size(Size::Icon), highlight(env, row));
        let column = level.max(icon);
        let x = q[0] + (env.size(Size::RowPad) - (column - icon / 2) / 2).max(0) + depth * level;
        [x, q[1], x + column, q[3]]
    }

    /// Scrolls to a line, without choosing it.
    fn show(&mut self, cx: &mut EventCx<'_>, line: usize) {
        let before = self.rows(cx.env, cx.rect);
        before.reveal(&mut self.bar, line);
        let now = self.rows(cx.env, cx.rect);
        cx.reveal(now.rect(line));
        if !before.same_place(&now) {
            self.hot = None;
            cx.no_ink();
            cx.redraw();
        }
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, position: usize) {
        let Some(id) = self.node(position).map(|n| n.id) else { return };
        let before = self.rows(cx.env, cx.rect);
        let old = self.lines().active;
        if self.selected != Some(id) {
            self.selected = Some(id);
            if let Some(lines) = self.lines.get_mut() {
                lines.active = Some(position);
            }
            cx.emit(Action::Select(id as usize));
        }
        before.reveal(&mut self.bar, position);
        let now = self.rows(cx.env, cx.rect);
        cx.reveal(now.rect(position));
        if before.same_place(&now) {
            // with nothing selected, the focus was on the first line
            cx.redraw_in(now.rect(old.unwrap_or(0)));
            cx.redraw_in(now.rect(position));
        } else {
            self.hot = None;
            cx.no_ink();
            cx.redraw();
        }
    }

    fn expand(&mut self, cx: &mut EventCx<'_>, id: u32, on: bool) {
        // a collapsed node takes the selection from inside it
        let selected = self.selected;
        let Some(node) = self.node_mut(id) else { return };
        if node.children.is_empty() || node.expanded == on {
            return;
        }
        node.expanded = on;
        let hides = !on && selected.is_some_and(|s| s != id && node.find(s).is_some());
        self.toggled = Some(id);
        cx.emit(Action::Open(on));
        if hides {
            self.selected = Some(id);
            cx.emit(Action::Select(id as usize));
        }
        self.hot = None;
        cx.redraw();
    }

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key) -> bool {
        let (active, n) = (self.lines().active, self.lines().all.len());
        match key {
            Key::Right | Key::Left => {
                let Some(a) = self.lines().current() else { return true };
                let Some(node) = self.node(a) else { return true };
                let (id, open, has, parent) = (node.id, node.expanded, !node.children.is_empty(), self.lines().all[a].parent);
                match (key, has, open) {
                    (Key::Right, true, false) => self.expand(cx, id, true),
                    (Key::Right, true, true) => self.choose(cx, a + 1),
                    (Key::Left, true, true) => self.expand(cx, id, false),
                    (Key::Left, ..) => {
                        if let Some(p) = parent {
                            self.choose(cx, p);
                        }
                    }
                    _ => {}
                }
                true
            }
            Key::Enter if n > 0 => {
                let a = active.unwrap_or(0);
                if active.is_none() {
                    self.choose(cx, a);
                }
                cx.emit(Action::Click);
                // the theme may draw the press moving
                cx.redraw_in(self.rows(cx.env, cx.rect).rect(a));
                true
            }
            _ => {
                match target(key, active, n, self.rows(cx.env, cx.rect).page()) {
                    Some(i) => {
                        self.choose(cx, i);
                        true
                    }
                    None => false,
                }
            }
        }
    }

    /// Paints what the frame holds, inside `view`.
    fn paint_inside(&self, cx: &mut Paint<'_>, view: Rect) {
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, view));
        let lines = self.lines();
        let active = lines.active;
        let (gap, icon_side) = (cx.size(Size::Gap), cx.size(Size::Icon));
        let rows = self.rows(cx.env, cx.rect);
        for i in rows.painted(cx.target.clip()) {
            let (node, q) = (self.siblings(&lines, i).0, rows.rect(i));
            // with nothing selected, the focus shows on the first line
            let focus = active.unwrap_or(0) == i;
            let st = row_state(cx, active == Some(i), self.hot == Some(i), focus, true);
            let fill = highlight(cx.env, q);
            cx.common(Common::ListRow, fill, st);
            let color = cx.label(Common::ListRow, st);
            let room = Tree::mark(cx.env, q, lines.all[i].depth);
            if !node.children.is_empty() {
                // near a square, with the parity of its room: the theme's glyph
                // is then in the exact middle
                let (w, h) = (room[2] - room[0], room[3] - room[1]);
                let side = w.min(h) * 16;
                let mark = centred(room, fit(w, side), fit(h, side));
                let open = st.without(State::FOCUSED).when(node.expanded, State::OPEN);
                if !cx.try_part(Part::Common(Common::TreeToggle), mark, open) {
                    let icon = if node.expanded { Icon::Chevron } else { Icon::Right };
                    draw_icon(cx.target, icon, mark, icon_side.min(mark[3] - mark[1]), color, false);
                }
            }
            let mut left = room[2] + gap / 2;
            if let Some(icon) = node.icon {
                let most = q[3] - q[1] - cx.px(2);
                draw_icon(cx.target, icon, [left, q[1], left + icon_side, q[3]], icon_side.min(most), color, false);
                left += icon_side + gap / 2;
            }
            cx.label_text(TextRole::Body, Common::ListRow, st, &node.label, [left, q[1], fill[2] - cx.size(Size::RowPad), q[3]], Align::Start);
        }
        cx.target.set_clip(old);
        self.bar.paint(cx, view, rows.content());
    }
}

impl Widget for Tree {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * (border(cx.env, self.framed) + row_pad(cx.env, self.framed));
        let w = if max.0 >= UNBOUNDED { cx.px(WIDTH) } else { max.0 };
        (w, (cx.env.row(Size::TreeRow, TextRole::Body) * self.visible as i32 + edge).min(max.1))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let view = paint_frame(cx, self.framed);
        let clips = frame_clips(cx.env, self.framed, view);
        cx.in_clips(&clips, |cx| self.paint_inside(cx, view));
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rows = self.rows(cx.env, cx.rect);
        self.bar.follow(cx, rows.view, rows.content(), event);
        if !matches!(event, Event::Key(..))
            && let Some(used) = self.bar.event(cx.env, rows.view, rows.content(), event)
        {
            // a wheel at the limit moves nothing
            if used {
                self.hot = None;
                cx.no_ink();
                cx.redraw();
            }
            return used;
        }
        match event {
            Event::Down { x, y, count, button: Button::Main, .. } => {
                if let Some(i) = rows.at(x, y)
                    && let Some(node) = self.node(i)
                {
                    let (id, open, has) = (node.id, node.expanded, !node.children.is_empty());
                    let mark = Tree::mark(cx.env, rows.rect(i), self.lines().all[i].depth);
                    if has && contains(mark, x, y) {
                        self.expand(cx, id, !open);
                    } else {
                        self.choose(cx, i);
                        if count == 2 {
                            self.expand(cx, id, !open);
                            cx.emit(Action::Click);
                        }
                    }
                }
                true
            }
            Event::Move { x, y } => {
                hover(cx, &rows, &mut self.hot, rows.at(x, y));
                true
            }
            Event::Leave => {
                hover(cx, &rows, &mut self.hot, None);
                true
            }
            Event::Key(key, _) => self.key(cx, key),
            // opens every sibling of the current node
            Event::Text('*') => {
                let lines = self.lines();
                let ids: Vec<u32> = lines.current().map_or(Vec::new(), |a| self.siblings(&lines, a).1.iter().map(|n| n.id).collect());
                drop(lines);
                for id in ids {
                    self.expand(cx, id, true);
                }
                true
            }
            Event::Text(' ') => true,
            Event::Text(c) => {
                let mut typed = core::mem::take(&mut self.typed);
                let lines = self.lines();
                let found = typed.find(cx.env.clock, c, lines.active, lines.all.len(), |i| Some(&self.siblings(&lines, i).0.label));
                drop(lines);
                self.typed = typed;
                if let Some(i) = found {
                    self.choose(cx, i);
                }
                true
            }
            Event::Item(i) => {
                self.choose(cx, i);
                self.node(i).is_some()
            }
            Event::Access(Some(i), what) => {
                let Some(node) = self.node(i) else { return false };
                let (id, leaf) = (node.id, node.children.is_empty());
                match what {
                    // the current node is the chosen one
                    AccessAction::Focus => self.choose(cx, i),
                    AccessAction::Expand | AccessAction::Collapse if !leaf => self.expand(cx, id, what == AccessAction::Expand),
                    AccessAction::Reveal => self.show(cx, i),
                    _ => return false,
                }
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Tree, &self.name);
        let lines = self.lines();
        a.active_item = lines.current();
        a.vertical = Some(true);
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (rows, lines) = (self.rows(env, r), self.lines());
        rows.shown()
            .map(|index| {
                let (node, siblings) = self.siblings(&lines, index);
                let mut access = Access::new(Role::TreeItem, &node.label);
                access.selected = Some(self.selected == Some(node.id));
                access.expanded = (!node.children.is_empty()).then_some(node.expanded);
                access.position = Some((lines.all[index].at as u32 + 1, siblings.len() as u32));
                access.level = Some(lines.all[index].depth as u32 + 1);
                AccessItem { index, rect: rows.rect(index), depth: 0, access }
            })
            .collect()
    }
}
