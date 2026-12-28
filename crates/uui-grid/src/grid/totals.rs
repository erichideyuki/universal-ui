// SPDX-License-Identifier: MPL-2.0

//! The totals: under the columns at the foot of the grid, and in the line of each group.

use super::*;
use crate::summary::{Answer, Summary, SummaryKind};

impl Grid {
    /// A line at the foot of the grid, which does not scroll away, with these under their columns: of all the rows that pass the filters, those in
    /// closed groups too. One of a column that is not seen, because it groups, is not shown.
    pub fn totals(mut self, totals: Vec<Summary>) -> Grid {
        self.set_totals(totals);
        self
    }

    /// These in the line of each group, under their columns. One of a column that is where the words of the group are, or that groups, goes
    /// beside the count.
    pub fn group_summaries(mut self, summaries: Vec<Summary>) -> Grid {
        self.set_group_summaries(summaries);
        self
    }

    /// Other totals for the foot; none takes it away. All the rows are read once for them.
    pub fn set_totals(&mut self, totals: Vec<Summary>) {
        if self.totals != totals {
            self.totals = totals;
            self.sums.clear();
            self.summed = false;
            self.arrange_rows(true);
        }
    }

    /// Others for the groups.
    pub fn set_group_summaries(&mut self, summaries: Vec<Summary>) {
        if self.by_group != summaries {
            self.by_group = summaries;
            if self.tree.is_some() || !self.groups.is_empty() {
                self.arrange_rows(true);
            }
        }
    }

    /// The value of a total, by its place in the list; nothing while it is not known.
    pub fn total(&self, at: usize) -> CellValue<'_> {
        match self.sums.get(at) {
            Some(CellValue::Text(text)) => CellValue::Text(alloc::borrow::Cow::Borrowed(text)),
            Some(value) => value.clone(),
            None => CellValue::Empty,
        }
    }

    /// One of those of a group, by the values of the group from the outermost column on, and its place in the list.
    pub fn group_summary(&self, group: &[CellValue<'_>], at: usize) -> CellValue<'_> {
        self.tree.as_ref().and_then(|tree| Some(self.summary_of(tree, self.find_group(tree, group)?, at))).unwrap_or_default()
    }

    /// What a pass has found of all the rows, with texts of its own.
    pub(super) fn keep_sums(&mut self, all: Vec<Answer>) {
        self.sums = all.iter().zip(&self.totals).map(|(answer, s)| self.value_told(*answer, s.column).into_owned()).collect();
        self.summed = true;
    }

    fn value_told(&self, answer: Answer, column: usize) -> CellValue<'_> {
        match answer {
            Answer::Nothing => CellValue::Empty,
            Answer::Number(units, places) => CellValue::Number(units, places),
            Answer::Row(row) => self.ask(row as usize, column),
        }
    }

    fn summary_of(&self, tree: &Groups, (level, at): (usize, usize), which: usize) -> CellValue<'_> {
        // of a list that has changed since the groups were made there is none yet
        let Some(s) = tree.summaries.get(which) else { return CellValue::Empty };
        let answer = tree.answers.get(which).and_then(|a| a.get(level)?.get(at));
        answer.map_or(CellValue::Empty, |a| self.value_told(*a, s.column))
    }

    /// What is written of one: `Sum: 1,234`; with its column, `Price Sum: 1,234`. Of nothing it is nothing.
    fn written_of(&self, env: &Env, s: &Summary, value: &CellValue<'_>, long: bool, named: bool) -> String {
        let Some(c) = self.columns.get(s.column) else { return String::new() };
        let text = match (s.kind, value) {
            (SummaryKind::Count, CellValue::Number(n, _)) => self.formats.number(*n, 0, None, true),
            (SummaryKind::Average, CellValue::Number(n, p)) if !c.writes() => self.formats.number(*n, *p, Some(c.decimals.unwrap_or(0).max(2)), true),
            (SummaryKind::Sum, CellValue::Number(n, p)) if !c.writes() => self.formats.number(*n, *p, c.decimals, true),
            _ => c.text(&self.formats, value),
        };
        let words = &env.words;
        let kind = s.label.as_deref().unwrap_or(match s.kind {
            SummaryKind::Sum => &words.sum,
            SummaryKind::Average => &words.average,
            SummaryKind::Min => &words.least,
            SummaryKind::Max => &words.most,
            SummaryKind::Count => &words.count,
        });
        match (text.is_empty(), if long { &*c.title } else { "" }, if named { kind } else { "" }) {
            (true, ..) | (_, "", "") => text,
            (_, "", kind) => alloc::format!("{kind}: {text}"),
            (_, title, "") => alloc::format!("{title}: {text}"),
            (_, title, kind) => alloc::format!("{title} {kind}: {text}"),
        }
    }

    /// All that goes under one column, one after the other.
    fn under(&self, env: &Env, all: &[Summary], value: impl Fn(usize) -> CellValue<'static>, column: usize, long: bool, named: bool) -> String {
        let texts = all.iter().enumerate().filter(|(_, s)| s.column == column).map(|(i, s)| self.written_of(env, s, &value(i), long, named));
        texts.filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ")
    }

    fn in_foot(&self, env: &Env, column: usize, long: bool, named: bool) -> String {
        self.under(env, &self.totals, |i| self.total(i).into_owned(), column, long, named)
    }

    pub(super) fn in_group(&self, env: &Env, group: (usize, usize), column: usize, long: bool, named: bool) -> String {
        let Some(tree) = &self.tree else { return String::new() };
        self.under(env, &tree.summaries, |i| self.summary_of(tree, group, i).into_owned(), column, long, named)
    }

    /// Whether one of a group goes under its column, and not beside the count.
    pub(super) fn has_cell(&self, p: &Places, column: usize) -> bool {
        column < self.columns.len() && !self.is_hidden(column) && self.first_column() != Some(column) && !p.early.contains(&column)
    }

    /// Those of a group that have no cell.
    pub(super) fn beside(&self, env: &Env, p: &Places, group: (usize, usize)) -> Vec<String> {
        let Some(tree) = &self.tree else { return Vec::new() };
        let all = tree.summaries.iter().enumerate().filter(|(_, s)| !self.has_cell(p, s.column));
        all.map(|(i, s)| self.written_of(env, s, &self.summary_of(tree, group, i), true, true)).filter(|t| !t.is_empty()).collect()
    }

    /// Where the first column with something in the lines of the groups starts.
    pub(super) fn first_cell(&self, p: &Places) -> Option<i32> {
        let tree = self.tree.as_ref()?;
        p.spans().filter(|(_, s)| self.has_cell(p, s.column) && tree.summaries.iter().any(|t| t.column == s.column)).map(|(zone, s)| s.from.max(zone[0])).min()
    }

    /// The widest of what is told of a column in view.
    pub(super) fn widest_told(&self, env: &mut Env, p: &Places, lines: core::ops::Range<usize>, column: usize) -> i32 {
        let foot = self.in_foot(env, column, false, true);
        let mut most = env.width(TextRole::Strong, &*foot);
        if self.has_cell(p, column) {
            for group in lines.filter_map(|line| self.group_at(line)) {
                let text = self.in_group(env, group, column, false, true);
                most = most.max(env.width(TextRole::Body, &*text));
            }
        }
        most
    }

    pub(super) fn foot_height(&self, env: &Env) -> i32 {
        if self.totals.is_empty() { 0 } else { env.row(Size::TableRow, TextRole::Strong) }
    }

    /// Without the name when there is no room for it: the number counts more.
    fn paint_told(cx: &mut Paint<'_>, role: TextRole, name: String, value: impl Fn(&Env) -> String, r: Rect, align: Align, ink: Rgb) {
        if name.is_empty() || r[2] <= r[0] {
            return;
        }
        let text = if cx.env.width(role, &*name) <= r[2] - r[0] { name } else { value(cx.env) };
        cx.text(role, &*text, r, align, ink);
    }

    pub(super) fn paint_group_cell(&self, cx: &mut Paint<'_>, group: (usize, usize), column: usize, r: Rect, ink: Rgb) {
        let name = self.in_group(cx.env, group, column, false, true);
        Grid::paint_told(cx, TextRole::Body, name, |env| self.in_group(env, group, column, false, false), r, self.columns[column].aligned(), ink);
    }

    pub(super) fn paint_foot(&self, cx: &mut Paint<'_>, p: &Places) {
        if is_empty(cx.target.clip()) {
            return;
        }
        let (pads, thick, line, ink) = (pads(cx.env), cx.env.stroke(1), cx.color(ColorRole::Line), cx.color(ColorRole::Text));
        cx.target.fill([p.foot[0], p.foot[1], p.foot[2], p.foot[1] + thick], line);
        self.in_zones(cx, p, &[(p.foot[1], p.foot[3])], |cx, s, ends| {
            let (a, b) = inside(pads, p.lead, s, ends);
            let name = self.in_foot(cx.env, s.column, false, true);
            let r = [a, p.foot[1] + thick, b, p.foot[3]];
            Grid::paint_told(cx, TextRole::Strong, name, |env| self.in_foot(env, s.column, false, false), r, self.columns[s.column].aligned(), ink);
        });
    }

    /// The foot for assistive technology: the last row, with a cell for each total. `cells` are the columns in view with their numbers.
    pub(super) fn foot_items(&self, env: &Env, p: &Places, cells: &[(usize, Span)], out: &mut Vec<AccessItem>) {
        if is_empty(p.foot) {
            return;
        }
        let line = self.lines_count();
        let told: Vec<(usize, Span, String)> = cells.iter().map(|(at, s)| (*at, *s, self.in_foot(env, s.column, true, true))).filter(|c| !c.2.is_empty()).collect();
        let name = told.iter().map(|c| &*c.2).collect::<Vec<_>>().join(", ");
        if name.is_empty() {
            return;
        }
        out.push(AccessItem { index: self.index_of(Some(line), None), rect: p.foot, depth: 0, access: Access::new(Role::Row, &name) });
        for (at, s, text) in told {
            let access = Access { cell: Some((line as u32 + 1, at as u32 + 1)), ..Access::new(Role::Cell, &text) };
            out.push(AccessItem { index: self.index_of(Some(line), Some(s.column)), rect: [s.from, p.foot[1], s.to, p.foot[3]], depth: 1, access });
        }
    }
}
