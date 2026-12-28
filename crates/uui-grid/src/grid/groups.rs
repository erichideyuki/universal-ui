// SPDX-License-Identifier: MPL-2.0

//! The rows in groups: by which columns, which groups are open, and their lines.

use alloc::collections::BTreeSet;
use core::cmp::Ordering;

use super::*;

impl Grid {
    /// Grouped from the start, inside of the groups there are already.
    pub fn grouped(mut self, column: usize, ascending: bool) -> Grid {
        let mut groups = self.groups.clone();
        groups.push(Sort { column, ascending });
        self.set_groups(&groups);
        self
    }

    /// Whether the groups start open; they start closed, if nothing is said.
    pub fn expanded(mut self, on: bool) -> Grid {
        self.open_all(on);
        self
    }

    /// The columns the rows are grouped by, the outermost first, each with the order of its groups.
    pub fn groups(&self) -> &[Sort] {
        &self.groups
    }

    /// Groups by these columns, whatever the user may; none is a plain list again. The columns are not shown while they group, but for the
    /// last one when there would be no other. The groups that are open stay so, where the columns outside of them are the same.
    ///
    /// Values that are alike to a sort are in the same group: `Ana` and `ana` are.
    pub fn set_groups(&mut self, groups: &[Sort]) {
        let mut new: Vec<Sort> = Vec::new();
        for g in groups {
            if g.column < self.columns.len() && new.iter().all(|o| o.column != g.column) {
                new.push(*g);
            }
        }
        let same = self.groups.iter().zip(&new).take_while(|(a, b)| a.column == b.column).count();
        self.turned.retain(|path| path.len() <= same);
        self.sorts.retain(|s| new.iter().all(|g| g.column != s.column));
        self.chip = self.chip.filter(|c| *c < new.len());
        self.groups = new;
        self.arrange_rows(true);
    }

    /// Opens all the groups.
    pub fn expand_all(&mut self) {
        self.open_all(true);
    }

    /// Closes all the groups.
    pub fn collapse_all(&mut self) {
        self.open_all(false);
    }

    fn open_all(&mut self, on: bool) {
        self.open = if on { usize::MAX } else { 0 };
        self.turned.clear();
        self.lay_again();
    }

    /// Whether the group with these values, from the outermost column on, is open; also of one that is not there now.
    pub fn is_expanded(&self, group: &[CellValue<'_>]) -> bool {
        group.len().checked_sub(1).is_some_and(|level| (level < self.open) != self.turned_at(group).is_some())
    }

    /// Opens or closes the group with these values, from the outermost column on; not those around it. For one that is not there yet it is
    /// remembered.
    pub fn set_expanded(&mut self, group: &[CellValue<'_>], on: bool) {
        if !group.is_empty() && group.len() <= self.groups.len() && self.is_expanded(group) != on {
            self.turn_over(group.iter().map(|v| v.clone().into_owned()).collect());
            self.lay_again();
        }
    }

    /// How many lines there are: the rows that are shown and are not in a closed group, and one for each group that is seen.
    pub fn lines_count(&self) -> usize {
        self.tree.as_ref().map_or_else(|| self.rows(), Groups::lines)
    }

    fn turned_at(&self, group: &[CellValue<'_>]) -> Option<usize> {
        let same = |level: usize, a: &CellValue<'_>, b: &CellValue<'_>| {
            let own = self.groups.get(level).and_then(|g| self.columns.get(g.column)).and_then(|c| c.compares());
            in_column(own, a, b) == Ordering::Equal
        };
        self.turned.iter().position(|t| t.len() == group.len() && t.iter().zip(group).enumerate().all(|(level, (a, b))| same(level, a, b)))
    }

    fn turn_over(&mut self, group: Vec<CellValue<'static>>) {
        match self.turned_at(&group) {
            Some(at) => _ = self.turned.swap_remove(at),
            None => self.turned.push(group),
        }
    }

    /// A column that groups is seen in the lines of its groups, and not as a column.
    pub(super) fn is_hidden(&self, column: usize) -> bool {
        let Some(tree) = &self.tree else { return false };
        // all of them group: the last one stays, or there would be no cell
        let left = || self.columns.len() > tree.by.len();
        tree.by.iter().any(|g| g.column == column) && (left() || tree.by.last().is_some_and(|g| g.column != column))
    }

    /// The first column that is seen.
    pub(super) fn first_column(&self) -> Option<usize> {
        let turn = |i: &usize| match self.columns[*i].fixed {
            Some(Fixed::Start) => 0,
            None => 1,
            Some(Fixed::End) => 2,
        };
        self.column_order().into_iter().filter(|i| !self.is_hidden(*i)).min_by_key(turn)
    }

    /// How far inside the rows are.
    pub(super) fn lead(&self, env: &Env) -> i32 {
        self.tree.as_ref().map_or(0, |t| t.by.len() as i32 * env.size(Size::SideIndent)) + self.box_room(env)
    }

    pub(super) fn group_at(&self, line: usize) -> Option<(usize, usize)> {
        match self.tree.as_ref()?.line(line)? {
            Line::Group(level, at) => Some((level, at)),
            Line::Row(_) => None,
        }
    }

    /// The value of a group at its level, or at one outside of it.
    fn value_of(&self, tree: &Groups, (level, at): (usize, usize), of: usize) -> CellValue<'_> {
        self.ask(self.data(tree.span(level, at).start), tree.by[of].column)
    }

    fn path_of(&self, tree: &Groups, group: (usize, usize)) -> Vec<CellValue<'static>> {
        (0..=group.0).map(|level| self.value_of(tree, group, level).into_owned()).collect()
    }

    pub(super) fn path_at(&self, line: usize) -> Option<Vec<CellValue<'static>>> {
        let tree = self.tree.as_ref()?;
        Some(self.path_of(tree, self.group_at(line)?))
    }

    pub(super) fn find_group(&self, tree: &Groups, path: &[CellValue<'_>]) -> Option<(usize, usize)> {
        tree.find(path.len(), self.by_app, |level, at| {
            let column = tree.by[level].column;
            in_column(self.columns.get(column).and_then(|c| c.compares()), &self.ask(self.data(at), column), &path[level])
        })
    }

    /// Where the line of a group is, or that of the one around it that is closed.
    pub(super) fn place_of_group(&self, path: &[CellValue<'_>]) -> Option<usize> {
        let tree = self.tree.as_ref()?;
        let (level, at) = self.find_group(tree, path)?;
        tree.nearest(Line::Group(level, at)).map(|n| n.0)
    }

    /// Where a row is, or the line of the closed group it is in.
    pub(super) fn nearest_to(&self, row: usize) -> Option<usize> {
        match &self.tree {
            Some(tree) => tree.nearest(Line::Row(self.position_of(row)?)).map(|n| n.0),
            None => self.place_of(row),
        }
    }

    /// Opens and closes the groups as they were asked to be.
    pub(super) fn unfolded(&self, mut tree: Groups) -> Groups {
        let turned: BTreeSet<(usize, usize)> = self.turned.iter().filter_map(|path| self.find_group(&tree, path)).collect();
        tree.unfold(self.open, turned);
        tree
    }

    /// Other groups are open: the rows are the same, on other lines.
    fn lay_again(&mut self) {
        let Some(tree) = self.tree.take() else { return };
        let line = |place: Option<usize>| place.and_then(|p| tree.line(p));
        let (current, active) = (line(self.current), line(self.active.and_then(|a| a.row)));
        let tree = self.unfolded(tree);
        self.hot = None;
        self.areas.clear();
        self.copies = None;
        if let Some(Line::Row(at)) = current {
            // it is the current one again when its group opens
            self.held.0 = Some(self.data(at));
        }
        let held = self.held.0.and_then(|row| self.position_of(row));
        self.current = held.and_then(|at| tree.place(Line::Row(at)));
        if self.current.is_some() {
            self.held.0 = None;
        }
        if let (Some(line), Some(cell)) = (active, &mut self.active) {
            cell.row = tree.nearest(line).map(|n| n.0);
        }
        self.tree = Some(tree);
        self.stay_inside();
    }

    /// The user opens or closes a group.
    pub(super) fn toggle(&mut self, cx: &mut EventCx<'_>, level: usize, at: usize) {
        let Some(tree) = &self.tree else { return };
        let (on, path) = (!tree.is_open(level, at), self.path_of(tree, (level, at)));
        self.turn_over(path);
        self.lay_again();
        self.rest_inside(cx.env, cx.rect);
        cx.emit(Action::Open(on));
        cx.relayout();
    }

    /// The keys of the line of a group, and the one that groups; `None` when it is not one of these.
    pub(super) fn group_key(&mut self, cx: &mut EventCx<'_>, cell: Cell, key: Key, mods: Mods) -> Option<bool> {
        let group = cell.row.and_then(|line| self.group_at(line));
        let ctrl = mods.ctrl || mods.meta;
        if key == Key::Letter('g') && ctrl && !mods.alt && self.panel {
            match group {
                Some((level, _)) => self.ungroup(cx, level),
                None if cell.row.is_none() && self.columns[cell.column].groupable => {
                    self.go(cx, cell, false);
                    self.put_in_groups(cx, cell.column, None, self.groups.len());
                }
                None => return Some(false),
            }
            return Some(true);
        }
        if key == Key::Up && cell.row.is_none() && self.panel && !self.groups.is_empty() {
            self.go_to_chip(cx, Some(0));
            return Some(true);
        }
        let ((level, at), line) = (group?, cell.row?);
        let open = self.tree.as_ref().is_some_and(|t| t.is_open(level, at));
        match key {
            Key::Enter | Key::Space => {
                self.go(cx, cell, true);
                self.toggle(cx, level, at);
            }
            Key::Right if !open => self.toggle(cx, level, at),
            Key::Right => self.go(cx, Cell { row: Some(line + 1), ..cell }, true),
            Key::Left if open => self.toggle(cx, level, at),
            Key::Left => {
                // to the group around it
                let tree = self.tree.as_ref()?;
                let outer = level.checked_sub(1).and_then(|up| tree.place(Line::Group(up, tree.of_row(up, tree.span(level, at).start))));
                if let Some(line) = outer {
                    self.go(cx, Cell { row: Some(line), ..cell }, true);
                }
            }
            _ => return None,
        }
        Some(true)
    }

    /// The column, what is written of its value, and how many rows are in it.
    fn words_of(&self, env: &Env, p: &Places, group: (usize, usize)) -> [String; 3] {
        let Some(tree) = &self.tree else { return Default::default() };
        let Some(column) = self.columns.get(tree.by[group.0].column) else { return Default::default() };
        let value = match self.value_of(tree, group, group.0) {
            CellValue::Pending => env.words.loading.clone(),
            value => Some(column.text(&self.formats, &value)).filter(|t| !t.trim().is_empty()).unwrap_or_else(|| env.words.blank.clone()),
        };
        let count = self.formats.number(tree.span(group.0, group.1).len() as i64, 0, None, true);
        // what is told of the group and has no column to be under
        let more: String = self.beside(env, p, group).iter().map(|t| alloc::format!(", {t}")).collect();
        [alloc::format!("{}:", column.title), value, alloc::format!("({count}{more})")]
    }

    /// The words in the line of a group, which go up to `most` when there is something after them; tells where they end.
    pub(super) fn paint_group(&self, cx: &mut Paint<'_>, p: &Places, group: (usize, usize), row: Rect, most: Option<i32>, st: State) -> i32 {
        let open = self.tree.as_ref().is_some_and(|t| t.is_open(group.0, group.1));
        let room = toggle_room(cx.env, row, group.0 as i32);
        draw_toggle(cx, room, st, open, if open { ONE } else { 0 });
        let (ink, dimmed, between) = (cx.label(Common::GridRow, st), dim(cx, Common::GridRow, st), cx.px(5));
        let right = highlight(cx.env, row)[2] - cx.size(Size::RowPad);
        let right = most.map_or(right, |m| right.min(m));
        let [title, value, count] = self.words_of(cx.env, p, group);
        let mut x = room[2] + cx.size(Size::Gap) / 2;
        // of what is told beside the count, the count comes first
        let short = count.split_once(", ").map_or(&*count, |c| c.0);
        let after = cx.env.width(TextRole::Body, short) + between;
        for (i, (role, text, ink)) in [(TextRole::Body, title, dimmed), (TextRole::Strong, value, ink), (TextRole::Body, count, dimmed)].into_iter().enumerate() {
            let wide = cx.env.width(role, &*text);
            // a long value leaves the count in view
            let to = (x + wide).min(if i == 1 { (right - after).max(x) } else { right });
            if to > x {
                // on one line, whatever the height of the capitals of each font
                let down = cx.env.baseline(TextRole::Body, row) - cx.env.baseline(role, row);
                let q = [x, row[1] + down, to, row[3] + down];
                cx.text(role, &*text, q, Align::Start, ink);
                let column = self.tree.as_ref().map(|t| t.by[group.0].column).and_then(|c| self.columns.get(c));
                if i == 1 && column.is_some_and(|c| c.filterable) && !self.needle.is_empty() {
                    self.paint_found(cx, role, &text, q, Align::Start, ink);
                }
            }
            x = to + between;
        }
        x - between
    }

    /// The line of a group for assistive technology: a row that opens, with a cell for its words and one for each column with a total.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn group_items(&self, env: &Env, p: &Places, line: usize, group: (usize, usize), q: Rect, cells: &[(usize, Span)], out: &mut Vec<AccessItem>) {
        if is_empty(q) {
            return;
        }
        let name = self.words_of(env, p, group).join(" ");
        let under = cells.iter().filter(|(_, s)| self.has_cell(p, s.column)).map(|(at, s)| (*at, *s, self.in_group(env, group, s.column, true, true)));
        let under: Vec<(usize, Span, String)> = under.filter(|c| !c.2.is_empty()).collect();
        let whole: String = core::iter::once(&*name).chain(under.iter().map(|c| &*c.2)).collect::<Vec<_>>().join(", ");
        let mut access = Access::new(Role::Row, &whole);
        access.expanded = self.tree.as_ref().map(|t| t.is_open(group.0, group.1));
        access.level = Some(group.0 as u32 + 1);
        access.position = Some((line as u32 + 1, self.lines_count() as u32));
        out.push(AccessItem { index: self.index_of(Some(line), None), rect: q, depth: 0, access });
        let cell = Access { cell: Some((line as u32 + 1, 1)), ..Access::new(Role::Cell, &name) };
        let first = self.first_column().unwrap_or(0);
        // up to the first of the others
        let end = under.iter().map(|c| c.1.from).min().map_or(q[2], |x| x.clamp(q[0] + 1, q[2]));
        out.push(AccessItem { index: self.index_of(Some(line), Some(first)), rect: [q[0], q[1], end, q[3]], depth: 1, access: cell });
        for (at, s, text) in under {
            let access = Access { cell: Some((line as u32 + 1, at as u32 + 1)), ..Access::new(Role::Cell, &text) };
            out.push(AccessItem { index: self.index_of(Some(line), Some(s.column)), rect: [s.from, q[1], s.to, q[3]], depth: 1, access });
        }
    }
}
