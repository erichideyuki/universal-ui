// SPDX-License-Identifier: MPL-2.0

//! A tree with expandable nodes and single selection.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Ref, RefCell};

use uui_controls::items::{Fold, Rows, Typed};
use uui_controls::{Icon, draw_icon, draw_turning};
use uui_core::shape::{centred, contains, inset, intersect};
use uui_core::*;

use crate::rows::{border, frame_clips, highlight, hover, is_clear, paint_frame, redraw_row, row_pad, row_state, scrolled, target};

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
    /// The rows that came last below the one opened, or went from it.
    fold: Option<Fold>,
    /// With it all the rows are in other places, and not only those below; and all of it is painted again, for that
    /// or for the scroll bar.
    all: (bool, bool),
    /// The lines with those that go, while they are seen.
    old: Option<Lines>,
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
        Tree { roots, lines: RefCell::new(None), selected: None, hot: None, toggled: None, fold: None, all: (false, false), old: None, bar: ScrollBar::default(), typed: Typed::default(), visible: 10, framed: true, name: String::new() }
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
        (self.fold, self.old) = (None, None);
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
        self.rows_of(env, r, self.lines().all.len(), false)
    }

    /// The rows of `count` lines, which are the old ones when `old`.
    fn rows_of(&self, env: &Env, r: Rect, count: usize, old: bool) -> Rows {
        let (view, height) = (inset(r, border(env, self.framed)), env.row(Size::TreeRow, TextRole::Body));
        // what is after those that come or go is above its place, or below it
        let gap = self.fold.filter(|f| f.moves(env)).map_or((0, 0), |f| {
            let whole = f.count as i32 * height;
            let shown = f.shown(env, whole, view[3] - view[1]);
            if f.open || old { (f.first + f.count, shown - whole) } else { (f.first, shown) }
        });
        Rows::with_gap(env, &self.bar, view, height, count, row_pad(env, self.framed), gap)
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

    /// No row that is or was in view is so deep that it paints below the bar.
    fn is_clear(&self, env: &Env, before: &Rows, now: &Rows) -> bool {
        let (lines, row) = (self.lines(), now.area());
        let deep = before.shown().chain(now.shown()).filter_map(|i| lines.all.get(i)).map(|l| l.depth).max().unwrap_or(0);
        self.fold.is_none_or(|f| !f.moves(env)) && is_clear(env, row, Tree::mark(env, row, deep)[2] - row[0])
    }

    /// Scrolls to a line, without choosing it.
    fn show(&mut self, cx: &mut EventCx<'_>, line: usize) {
        let (before, bar) = (self.rows(cx.env, cx.rect), self.bar);
        before.reveal(&mut self.bar, line);
        let now = self.rows(cx.env, cx.rect);
        cx.reveal(now.rect(line));
        if !before.same_place(&now) {
            let clear = self.is_clear(cx.env, &before, &now);
            scrolled(cx, &self.bar, &bar, &before, &mut self.hot, clear);
        }
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, position: usize) {
        let Some(id) = self.node(position).map(|n| n.id) else { return };
        let old = self.lines().active;
        if self.selected != Some(id) {
            self.selected = Some(id);
            if let Some(lines) = self.lines.get_mut() {
                lines.active = Some(position);
            }
            cx.emit(Action::Select(id as usize));
        }
        self.show(cx, position);
        let now = self.rows(cx.env, cx.rect);
        let clear = self.is_clear(cx.env, &now, &now);
        // with nothing selected, the focus was on the first line
        redraw_row(cx, &now, old.unwrap_or(0), clear);
        redraw_row(cx, &now, position, clear);
    }

    fn expand(&mut self, cx: &mut EventCx<'_>, id: u32, on: bool) {
        // a collapsed node takes the selection from inside it
        let selected = self.selected;
        let moves = cx.env.moves(Animation::Expand);
        let (before, place) = (self.fold, self.rows(cx.env, cx.rect));
        let old = moves.then(|| self.lines().clone());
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
        if let Some(old) = old {
            let now = self.lines().all.len();
            let first = (0..old.all.len()).find(|i| self.siblings(&old, *i).0.id == id).map_or(0, |i| i + 1);
            let fold = Fold { first, count: now.abs_diff(old.all.len()), open: on };
            self.fold = Some(fold);
            self.old = (!on).then_some(old);
            let after = self.rows(cx.env, cx.rect);
            let (from, to) = (place.at_rest().rect(0), after.at_rest().rect(0));
            // with another scroll all of them go; the thumb of a scroll bar changes, and it may come or go
            self.all = (from[1] != to[1], from != to || self.bar.thickness(cx.env, after.view, after.content()) > 0);
            let (row, area) = self.areas(&after, fold);
            fold.begin(cx, before, row, area);
        }
    }

    /// What is painted and what is in other places while a branch opens or closes.
    fn areas(&self, rows: &Rows, fold: Fold) -> (Rect, Rect) {
        let (rows, view) = (rows.at_rest(), rows.view);
        let row = if self.all.1 { view } else { rows.rect(fold.first.saturating_sub(1)) };
        (row, if self.all.0 { view } else { [view[0], rows.rect(fold.first)[1].min(view[3]).max(view[1]), view[2], view[3]] })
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
                let rows = self.rows(cx.env, cx.rect);
                redraw_row(cx, &rows, a, self.is_clear(cx.env, &rows, &rows));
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
        let now = self.lines();
        let rows = self.rows(cx.env, cx.rect);
        if let Some(fold) = self.fold {
            let (row, area) = self.areas(&rows, fold);
            fold.step(cx, row, area);
        }
        self.bar.glide_rows(cx, view, rows.content(), view, rows.area());
        cx.in_scroll(|cx| self.paint_rows(cx, &now));
        cx.target.set_clip(old);
        self.bar.paint(cx, view, self.rows(cx.env, cx.rect).content_now());
    }

    fn paint_rows(&self, cx: &mut Paint<'_>, now: &Lines) {
        let (gap, icon_side) = (cx.size(Size::Gap), cx.size(Size::Icon));
        // the branch that closes is seen until it has
        let fold = self.fold.filter(|f| f.moves(cx.env));
        let closing = self.old.as_ref().filter(|_| fold.is_some());
        let lines = closing.unwrap_or(now);
        let rows = self.rows_of(cx.env, cx.rect, lines.all.len(), closing.is_some());
        // only what is where it stays is marked: what is above the branch
        let hot = self.hot.filter(|i| fold.is_none_or(|f| *i < f.first) && rows.rect(*i)[1] == rows.at_rest().rect(*i)[1]);
        let clip = cx.target.clip();
        for i in rows.painted(clip) {
            let (node, q) = (self.siblings(lines, i).0, rows.rect(i));
            let mut turn = if node.expanded { ONE } else { 0 };
            if let Some(f) = fold {
                if i + 1 == f.first {
                    turn = f.share(cx.env);
                }
                let comes = (f.first..f.first + f.count).contains(&i);
                let end = rows.rect(f.first + f.count)[1];
                cx.target.set_clip(if comes { [clip[0], clip[1], clip[2], clip[3].min(end).max(clip[1])] } else { clip });
            }
            // with nothing selected, the focus shows on the first line
            let selected = self.selected == Some(node.id);
            let focus = selected || (now.active.is_none() && i == 0);
            let st = row_state(cx, selected, hot == Some(i), focus, true);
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
                    draw_turning(cx.target, Icon::Right, Icon::Chevron, turn, mark, icon_side.min(mark[3] - mark[1]), color);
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
        cx.target.set_clip(clip);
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
        if self.old.is_some() && self.fold.is_none_or(|f| !f.moves(cx.env)) {
            self.old = None;
        }
        let rows = self.rows(cx.env, cx.rect);
        self.bar.follow(cx, rows.view, rows.content(), event);
        let before = self.bar;
        if !matches!(event, Event::Key(..))
            && let Some(used) = self.bar.event(cx.env, rows.view, rows.content(), event)
        {
            // a wheel at the limit moves nothing
            if used {
                let clear = self.is_clear(cx.env, &rows, &self.rows(cx.env, cx.rect));
                scrolled(cx, &self.bar, &before, &rows, &mut self.hot, clear);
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
                let over = if rows.glides() { None } else { rows.at_rest().at(x, y) };
                let clear = self.is_clear(cx.env, &rows, &rows);
                hover(cx, &rows, &mut self.hot, over, false, clear);
                true
            }
            Event::Leave => {
                let clear = self.is_clear(cx.env, &rows, &rows);
                hover(cx, &rows, &mut self.hot, None, false, clear);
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
        let (rows, lines) = (self.rows(env, r).at_rest(), self.lines());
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
