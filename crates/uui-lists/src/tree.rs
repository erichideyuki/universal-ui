// SPDX-License-Identifier: MPL-2.0

//! A tree with expandable nodes and single selection.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Rows, Typed};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{contains, inset, intersect};
use uui_core::*;

use crate::rows::{border, paint_frame, row_state, target};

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

/// A visible line of the tree.
struct Line<'a> {
    node: &'a TreeNode,
    depth: i32,
    /// Position of the parent line.
    parent: Option<usize>,
    /// Place among its siblings, from 1, and their number.
    place: (u32, u32),
}

/// A tree. Emits `Select(id)` when another node is chosen, `Open(bool)` when
/// one is expanded or collapsed (see [`Tree::toggled`]) and `Click` when a
/// node is activated by Enter or a double click.
#[derive(Clone, Debug)]
pub struct Tree {
    roots: Vec<TreeNode>,
    selected: Option<u32>,
    hot: Option<usize>,
    toggled: Option<u32>,
    bar: ScrollBar,
    typed: Typed,
    visible: usize,
    framed: bool,
    name: String,
}

/// Width a tree asks for when nothing limits it (our choice).
const WIDTH: i32 = 240;

fn walk<'a>(nodes: &'a [TreeNode], depth: i32, parent: Option<usize>, out: &mut Vec<Line<'a>>) {
    for (i, node) in nodes.iter().enumerate() {
        let at = out.len();
        out.push(Line { node, depth, parent, place: (i as u32 + 1, nodes.len() as u32) });
        if node.expanded {
            walk(&node.children, depth + 1, Some(at), out);
        }
    }
}

/// How many lines [`walk`] finds.
fn count(nodes: &[TreeNode]) -> usize {
    nodes.iter().map(|n| 1 + if n.expanded { count(&n.children) } else { 0 }).sum()
}

impl Tree {
    /// A tree from its top nodes.
    pub fn new(roots: Vec<TreeNode>) -> Tree {
        Tree { roots, selected: None, hot: None, toggled: None, bar: ScrollBar::default(), typed: Typed::default(), visible: 10, framed: true, name: String::new() }
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> Tree {
        self.name = name.into();
        self
    }

    /// Selects a node from the start.
    pub fn selected(mut self, id: u32) -> Tree {
        self.selected = Some(id);
        self
    }

    /// Rows in the height it asks for (10 by default).
    pub fn visible_rows(mut self, rows: usize) -> Tree {
        self.visible = rows.max(1);
        self
    }

    /// Without the border.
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
        self.roots.iter_mut().find_map(|n| n.find(id))
    }

    fn lines(&self) -> Vec<Line<'_>> {
        let mut out = Vec::new();
        walk(&self.roots, 0, None, &mut out);
        out
    }

    fn active(&self, lines: &[Line<'_>]) -> Option<usize> {
        lines.iter().position(|l| Some(l.node.id) == self.selected)
    }

    fn rows(&self, env: &Env, r: Rect) -> Rows {
        Rows::new(env, &self.bar, inset(r, border(env, self.framed)), env.style.size(Size::Row), count(&self.roots), 0)
    }

    /// The square of the expand mark of a line at `q`.
    fn mark(q: Rect, depth: i32) -> Rect {
        let side = q[3] - q[1];
        // one row height per level (our choice)
        let x = q[0] + 2 + depth * side;
        [x, q[1], x + side, q[3]]
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, position: usize) {
        let lines = self.lines();
        let Some(id) = lines.get(position).map(|l| l.node.id) else { return };
        if self.selected != Some(id) {
            self.selected = Some(id);
            cx.emit(Action::Select(id as usize));
        }
        self.rows(cx.env, cx.rect).reveal(&mut self.bar, position);
        cx.reveal(self.rows(cx.env, cx.rect).rect(position));
        cx.redraw();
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
        let lines = self.lines();
        let active = self.active(&lines);
        match key {
            Key::Right | Key::Left => {
                let Some(a) = active else { return true };
                let node = lines[a].node;
                let (id, open, has, parent) = (node.id, node.expanded, !node.children.is_empty(), lines[a].parent);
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
            Key::Enter if active.is_some() => {
                cx.emit(Action::Click);
                true
            }
            _ => {
                match target(key, active, lines.len(), self.rows(cx.env, cx.rect).page()) {
                    Some(i) => {
                        self.choose(cx, i);
                        true
                    }
                    None => false,
                }
            }
        }
    }
}

impl Widget for Tree {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * border(cx.env, self.framed);
        let w = if max.0 >= UNBOUNDED { WIDTH } else { max.0 };
        (w, (cx.size(Size::Row) * self.visible as i32 + edge).min(max.1))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let view = paint_frame(cx, self.framed);
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, view));
        let lines = self.lines();
        let active = self.active(&lines);
        let (gap, icon_side) = (cx.size(Size::Gap), cx.size(Size::Icon));
        let rows = self.rows(cx.env, cx.rect);
        for i in rows.shown() {
            let (line, q) = (&lines[i], rows.rect(i));
            // with nothing selected, the focus shows on the first line
            let focus = active.unwrap_or(0) == i;
            let st = row_state(cx.state, active == Some(i), self.hot == Some(i), focus, true);
            cx.common(Common::ListRow, q, st);
            let color = cx.label(Common::ListRow, st);
            let mark = Tree::mark(q, line.depth);
            let side = mark[2] - mark[0];
            if !line.node.children.is_empty() {
                let open = st.without(State::FOCUSED).when(line.node.expanded, State::OPEN);
                if !cx.try_part(Part::Common(Common::TreeToggle), mark, open) {
                    let icon = if line.node.expanded { Icon::Chevron } else { Icon::Right };
                    draw_icon(cx.target, icon, mark, (side - 6).max(8), color, false);
                }
            }
            let mut left = mark[2] + 2;
            if let Some(icon) = line.node.icon {
                draw_icon(cx.target, icon, [left, q[1], left + icon_side, q[3]], icon_side.min(side - 2), color, false);
                left += icon_side + gap / 2;
            }
            cx.label_text(TextRole::Body, Common::ListRow, st, &line.node.label, [left, q[1], q[2] - gap, q[3]], Align::Start);
        }
        cx.target.set_clip(old);
        self.bar.paint(cx, view, rows.content());
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rows = self.rows(cx.env, cx.rect);
        if !matches!(event, Event::Key(..))
            && let Some(used) = self.bar.event(cx.env, rows.view, rows.content(), event)
        {
            cx.redraw();
            return used;
        }
        match event {
            Event::Down { x, y, count, button: Button::Main, .. } => {
                if let Some(i) = rows.at(x, y) {
                    let lines = self.lines();
                    let node = lines[i].node;
                    let (id, open, has) = (node.id, node.expanded, !node.children.is_empty());
                    let mark = Tree::mark(rows.rect(i), lines[i].depth);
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
                let hot = rows.at(x, y);
                if hot != self.hot {
                    self.hot = hot;
                    cx.redraw();
                }
                true
            }
            Event::Leave => {
                self.hot = None;
                cx.redraw();
                true
            }
            Event::Key(key, _) => self.key(cx, key),
            // opens every sibling of the selected node
            Event::Text('*') => {
                let lines = self.lines();
                let parent = self.active(&lines).map(|a| lines[a].parent);
                if let Some(parent) = parent {
                    let ids: Vec<u32> = lines.iter().filter(|l| l.parent == parent).map(|l| l.node.id).collect();
                    for id in ids {
                        self.expand(cx, id, true);
                    }
                }
                true
            }
            Event::Text(' ') => true,
            Event::Text(c) => {
                let mut typed = core::mem::take(&mut self.typed);
                let lines = self.lines();
                let found = typed.find(cx.env.clock, c, self.active(&lines), lines.len(), |i| Some(&lines[i].node.label));
                self.typed = typed;
                if let Some(i) = found {
                    self.choose(cx, i);
                }
                true
            }
            // assistive technology: choose, or open and close the chosen one
            Event::Item(i) => {
                let lines = self.lines();
                let Some(node) = lines.get(i).map(|l| l.node) else { return false };
                let (id, open) = (node.id, node.expanded);
                if self.selected == Some(id) {
                    self.expand(cx, id, !open);
                } else {
                    self.choose(cx, i);
                }
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Tree, &self.name);
        a.active_item = self.active(&self.lines());
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (rows, lines) = (self.rows(env, r), self.lines());
        rows.shown()
            .map(|index| {
                let line = &lines[index];
                let mut access = Access::new(Role::TreeItem, &line.node.label);
                access.selected = Some(self.selected == Some(line.node.id));
                access.expanded = (!line.node.children.is_empty()).then_some(line.node.expanded);
                access.position = Some(line.place);
                AccessItem { index, rect: rows.rect(index), access }
            })
            .collect()
    }
}
