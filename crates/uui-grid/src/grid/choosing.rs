// SPDX-License-Identifier: MPL-2.0

//! Choosing several rows, or rectangles of cells, and copying them.

use core::ops::RangeInclusive;

use super::*;

/// What the user can choose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Selecting {
    /// One row: the one the keyboard is on.
    #[default]
    Row,
    /// Any number of rows. A press chooses one, Ctrl adds or takes out another, and Shift goes from the last one to here. The arrows only
    /// move; Space adds or takes out, Shift with a key that moves goes from one row to another, and Ctrl+A takes all that are shown.
    Rows,
    /// Rectangles of cells, as in a spreadsheet: by dragging, with Shift and a press or a key that moves, and with Ctrl one more. Ctrl with an
    /// arrow goes to the edge, and Ctrl+A takes all. They are gone when the rows go to other places.
    Cells,
}

/// Milliseconds between two steps while the pointer is dragged out of the rows (our choice).
const STEP_MS: u32 = 60;
/// How much of the colour of what is chosen is over a cell, of 255 (our choice): its text keeps its own colour.
const TINT: u8 = 70;

/// A rectangle, by the place of a line and of a column in the order they are seen: where it began, and the corner that moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Area {
    from: (usize, usize),
    to: (usize, usize),
}

impl Area {
    fn lines(&self) -> RangeInclusive<usize> {
        self.from.0.min(self.to.0)..=self.from.0.max(self.to.0)
    }
    fn columns(&self) -> RangeInclusive<usize> {
        self.from.1.min(self.to.1)..=self.from.1.max(self.to.1)
    }
    pub fn has(&self, line: usize, column: usize) -> bool {
        self.lines().contains(&line) && self.columns().contains(&column)
    }
}

/// What is copied: rows by their places without the groups, or the cells of lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    Rows,
    Cells,
}

/// The work of a copy.
pub(super) struct Copying {
    lines: Vec<core::ops::Range<usize>>,
    /// Of rows the columns, and of cells their places.
    columns: Vec<usize>,
    what: What,
    /// The range and how far it is in it.
    at: (usize, usize),
    done: usize,
    out: String,
    failed: bool,
}

impl Copying {
    /// Does so many lines; true when that was the end.
    fn step(&mut self, grid: &Grid, mut lines: usize) -> bool {
        let order = grid.seen_order();
        while let Some(range) = self.lines.get(self.at.0) {
            let line = range.start + self.at.1;
            if line >= range.end {
                self.at = (self.at.0 + 1, 0);
                continue;
            }
            if lines == 0 {
                return false;
            }
            (lines, self.at.1, self.done) = (lines - 1, self.at.1 + 1, self.done + 1);
            let row = match self.what {
                What::Rows => (line < grid.rows()).then(|| grid.data(line)).filter(|r| grid.chosen.has(*r)),
                // the line of a group is not a row
                What::Cells => grid.row_at(line),
            };
            let Some(row) = row else { continue };
            // what one line takes is not known before; it is little beside all of them
            if self.out.try_reserve(4096).is_err() {
                (self.failed, self.out) = (true, String::new());
                return true;
            }
            for (i, c) in self.columns.iter().enumerate() {
                if i > 0 {
                    self.out.push('\t');
                }
                match self.what {
                    What::Rows => grid.push_cell(&mut self.out, row, *c),
                    What::Cells if grid.is_cell_marked(line, *c) => grid.push_cell(&mut self.out, row, order[*c]),
                    What::Cells => {}
                }
            }
            self.out.push_str("\r\n");
        }
        // no line after the last one
        if !self.lines.is_empty() {
            self.out.truncate(self.out.len().saturating_sub(2));
        }
        true
    }

    fn text(self) -> Option<String> {
        (!self.failed).then_some(self.out)
    }

    /// In thousandths.
    fn progress(&self) -> u32 {
        let all: usize = self.lines.iter().map(ExactSizeIterator::len).sum();
        (self.done as u64 * 1000 / all.max(1) as u64) as u32
    }
}

impl Grid {
    /// What the user can choose: one row, if nothing is said.
    ///
    /// In [`Selecting::Rows`] and [`Selecting::Cells`], `Select(row)` tells that what is chosen has changed, and the row it changed by.
    pub fn selecting(mut self, what: Selecting) -> Grid {
        self.selecting = what;
        self
    }

    /// With a box before each row that adds it or takes it out, and one in the header for all; with [`Selecting::Rows`]. One finger is enough for
    /// several rows then.
    pub fn check_boxes(mut self, on: bool) -> Grid {
        self.boxes = on;
        self
    }

    /// Whether a row of the source is chosen, also one that is not shown now.
    pub fn is_chosen(&self, row: usize) -> bool {
        match self.selecting {
            Selecting::Rows => self.chosen.has(row),
            _ => self.current.and_then(|p| self.row_at(p)) == Some(row),
        }
    }

    /// The rows that are chosen, in the order of the source. They stay so when the rows are sorted, filtered or grouped; and with other
    /// data, where the source has keys ([`GridSource::key`]).
    pub fn chosen_rows(&self) -> impl Iterator<Item = usize> + '_ {
        self.chosen.rows()
    }

    /// How many rows are chosen.
    pub fn chosen_count(&self) -> usize {
        self.chosen.len()
    }

    /// Chooses these rows and no others; with [`Selecting::Rows`].
    pub fn choose_rows(&mut self, rows: impl IntoIterator<Item = usize>) {
        if self.selecting == Selecting::Rows {
            self.chosen.clear();
            let count = self.source.rows();
            rows.into_iter().filter(|r| *r < count).for_each(|r| self.chosen.set(r, true));
            self.chosen.note(&*self.source);
            self.count_chosen();
        }
    }

    /// The rectangles of cells that are chosen: the places of their lines, those of groups among them, and their columns.
    pub fn ranges(&self) -> Vec<(RangeInclusive<usize>, Vec<usize>)> {
        let order = self.seen_order();
        self.areas.iter().map(|a| (a.lines(), a.columns().filter_map(|c| order.get(c).copied()).collect())).collect()
    }

    /// Chooses the cells from one to another, each a place and a column, in the place of what was chosen; with [`Selecting::Cells`].
    pub fn choose_range(&mut self, from: (usize, usize), to: (usize, usize)) {
        let order = self.seen_order();
        let spot = |(line, column): (usize, usize)| Some((Some(line).filter(|l| *l < self.lines_count())?, order.iter().position(|c| *c == column)?));
        if self.selecting == Selecting::Cells
            && let (Some(from), Some(to_)) = (spot(from), spot(to))
        {
            self.areas = alloc::vec![Area { from, to: to_ }];
            self.active = Some(Cell { row: Some(to.0), column: to.1 });
        }
    }

    /// The line looks chosen.
    pub(super) fn is_marked(&self, line: usize) -> bool {
        match self.selecting {
            Selecting::Row => self.current == Some(line),
            Selecting::Rows => self.chosen.len() > 0 && self.row_at(line).is_some_and(|row| self.chosen.has(row)),
            Selecting::Cells => false,
        }
    }

    pub(super) fn is_cell_marked(&self, line: usize, column: usize) -> bool {
        self.areas.iter().any(|a| a.has(line, column))
    }

    pub(super) fn has_boxes(&self) -> bool {
        self.boxes && self.selecting == Selecting::Rows
    }

    /// The room of the box before what is in the first column.
    pub(super) fn box_room(&self, env: &Env) -> i32 {
        if self.has_boxes() { env.size(Size::Check) + env.size(Size::Gap) } else { 0 }
    }

    /// Where the box of a line is, in the first column.
    fn box_in(&self, env: &Env, p: &Places, span: Span, line: Rect) -> Rect {
        let side = env.size(Size::Check);
        let x = span.from + pads(env).1 + p.lead - self.box_room(env);
        uui_core::shape::centred([x, line[1], x + side, line[3]], side, side)
    }

    /// Whether a point is on the box of its line, or right beside it.
    pub(super) fn on_box(&self, env: &Env, p: &Places, x: i32, y: i32) -> bool {
        let first = p.spans().next().filter(|_| self.has_boxes());
        first.is_some_and(|(zone, s)| {
            let q = self.box_in(env, p, s, [0, y, 0, y + 1]);
            let near = env.size(Size::Gap) / 2;
            x >= q[0] - near && x < q[2] + near && x >= zone[0] && x < zone[2]
        })
    }

    /// The box of a line, `None` for that of the header.
    pub(super) fn paint_box(&self, cx: &mut Paint<'_>, p: &Places, span: Span, line: Option<usize>, q: Rect, hot: bool) {
        if !self.has_boxes() {
            return;
        }
        let on = line.map_or(self.all_chosen, |l| self.is_marked(l).into());
        let st = cx.state.only(State::ACTIVE.with(State::DISABLED)).when(hot, State::HOT).when(on == Checked::On, State::CHECKED).when(on == Checked::Mixed, State::MIXED);
        let r = self.box_in(cx.env, p, span, q);
        if line.is_none() {
            // the engine follows only so many parts on their way, and those of the rows would take the place of this one
            return cx.part_at_rest(Part::CheckBox, r, st);
        }
        cx.part(Part::CheckBox, r, st);
    }

    /// Whether all the rows that are shown are chosen, for the box of the header.
    pub(super) fn count_chosen(&mut self) {
        let (count, rows) = (self.chosen.len(), self.rows());
        self.all_chosen = match () {
            () if count == 0 || rows == 0 || self.selecting != Selecting::Rows => Checked::Off,
            () if count < rows => Checked::Mixed,
            // more of them may be chosen out of what is shown
            () if count == self.source.rows() || (0..rows).all(|at| self.chosen.has(self.data(at))) => Checked::On,
            () => Checked::Mixed,
        };
    }

    /// Changes what is chosen by a gesture, and paints the lines that look different.
    fn choose(&mut self, cx: &mut EventCx<'_>, row: usize, change: impl FnOnce(&mut Grid)) {
        let p = self.places(cx.env, cx.rect);
        let rows = self.rows_in(cx.env, p.body);
        let look = |g: &Grid| -> Vec<(bool, Vec<Area>)> {
            rows.shown().map(|l| (g.is_marked(l), g.areas.iter().filter(|a| a.lines().contains(&l)).map(|a| Area { from: (0, a.from.1), to: (0, a.to.1) }).collect())).collect()
        };
        let (before, all) = (look(self), self.all_chosen);
        change(self);
        if self.selecting == Selecting::Rows {
            self.chosen.note(&*self.source);
            self.count_chosen();
        }
        for (line, _) in rows.shown().zip(before.iter().zip(look(self))).filter(|(_, (a, b))| **a != *b) {
            redraw_row(cx, &rows, line, true);
        }
        if all != self.all_chosen {
            cx.redraw_in(p.head);
        }
        cx.emit(Action::Select(row));
    }

    /// Chooses or leaves all that are shown.
    pub(super) fn choose_all(&mut self, cx: &mut EventCx<'_>, on: bool) {
        let row = self.current.and_then(|p| self.row_at(p)).unwrap_or(0);
        match self.selecting {
            Selecting::Row => {}
            Selecting::Rows => self.choose(cx, row, |g| match (g.shown.is_none(), on) {
                // without a filter it is all or nothing
                (true, true) => g.chosen.all(g.source.rows()),
                (true, false) => g.chosen.clear(),
                _ => (0..g.rows()).for_each(|at| g.chosen.set(g.data(at), on)),
            }),
            Selecting::Cells => {
                let (lines, columns) = (self.lines_count(), self.seen_order().len());
                if lines > 0 && columns > 0 {
                    self.choose(cx, row, |g| g.areas = alloc::vec![Area { from: (0, 0), to: (lines - 1, columns - 1) }]);
                }
            }
        }
    }

    pub(super) fn press_all(&mut self, cx: &mut EventCx<'_>) {
        self.choose_all(cx, self.all_chosen != Checked::On);
    }

    /// The rows from the one where the last choice began to this line.
    fn choose_upto(&mut self, cx: &mut EventCx<'_>, line: usize, add: bool) {
        let Some(row) = self.row_at(line) else { return };
        let from = self.anchor.and_then(|a| self.place_of(a)).unwrap_or(line);
        self.anchor = self.anchor.or(Some(row));
        self.choose(cx, row, |g| {
            if !add {
                g.chosen.clear();
            }
            for l in from.min(line)..=from.max(line) {
                if let Some(row) = g.row_at(l) {
                    g.chosen.set(row, true);
                }
            }
        });
    }

    fn choose_one(&mut self, cx: &mut EventCx<'_>, line: usize, turn: bool) {
        let Some(row) = self.row_at(line) else { return };
        self.anchor = Some(row);
        if !turn && self.chosen.len() == 1 && self.chosen.has(row) {
            return;
        }
        self.choose(cx, row, |g| {
            let on = !turn || !g.chosen.has(row);
            if !turn {
                g.chosen.clear();
            }
            g.chosen.set(row, on);
        });
    }

    /// Where a cell is among the lines and the columns.
    fn spot(&self, cell: Cell) -> Option<(usize, usize)> {
        Some((cell.row?, self.seen_order().iter().position(|c| *c == cell.column)?))
    }

    /// The cell that is current has changed: the rectangle goes up to it, or one begins in it, alone or with the others.
    fn choose_cell(&mut self, cx: &mut EventCx<'_>, cell: Cell, from: Option<Cell>, add: bool) {
        let Some(to) = self.spot(cell) else {
            if !self.areas.is_empty() {
                let row = self.current.and_then(|p| self.row_at(p)).unwrap_or(0);
                self.choose(cx, row, |g| g.areas.clear());
            }
            return;
        };
        let mut new = self.areas.clone();
        match from {
            Some(from) => {
                let began = new.pop().map(|a| a.from).or_else(|| self.spot(from)).unwrap_or(to);
                new.push(Area { from: began, to });
            }
            None => {
                if !add {
                    new.clear();
                }
                new.push(Area { from: to, to });
            }
        }
        if new != self.areas {
            let row = self.row_at(to.0).or_else(|| self.current.and_then(|p| self.row_at(p))).unwrap_or(0);
            self.choose(cx, row, |g| g.areas = new);
        }
    }

    /// A press on a cell of a row, after the keyboard went there from `before`.
    pub(super) fn press_cell(&mut self, cx: &mut EventCx<'_>, cell: Cell, before: Option<Cell>, (x, y): (i32, i32), mods: Mods) {
        let (Some(line), ctrl) = (cell.row, mods.ctrl || mods.meta) else { return };
        match self.selecting {
            Selecting::Row => {}
            Selecting::Rows => {
                let p = self.places(cx.env, cx.rect);
                if mods.shift {
                    self.choose_upto(cx, line, ctrl);
                } else {
                    self.choose_one(cx, line, ctrl || self.on_box(cx.env, &p, x, y));
                }
            }
            Selecting::Cells => {
                self.choose_cell(cx, cell, before.filter(|b| mods.shift && b.row.is_some()), ctrl);
                self.sweep = Some((x, y));
            }
        }
    }

    /// The keyboard went from one cell to another.
    pub(super) fn moved(&mut self, cx: &mut EventCx<'_>, from: Cell, to: Cell, mods: Mods) {
        match (self.selecting, to.row) {
            (Selecting::Rows, Some(line)) if mods.shift => {
                if self.anchor.is_none() {
                    self.anchor = from.row.and_then(|l| self.row_at(l));
                }
                self.choose_upto(cx, line, false);
            }
            (Selecting::Rows, Some(line)) => self.anchor = self.row_at(line).or(self.anchor),
            (Selecting::Cells, _) => self.choose_cell(cx, to, Some(from).filter(|f| mods.shift && f.row.is_some()), false),
            _ => {}
        }
    }

    /// The keys that choose and copy without moving; `None` when it is not one of these.
    pub(super) fn choosing_key(&mut self, cx: &mut EventCx<'_>, at: Cell, key: Key, mods: Mods) -> Option<bool> {
        let ctrl = (mods.ctrl || mods.meta) && !mods.alt;
        match (key, at.row) {
            (Key::Letter('a'), _) if ctrl && self.selecting != Selecting::Row => self.choose_all(cx, true),
            (Key::Letter('c'), _) if ctrl => self.copy(cx),
            (Key::Space, Some(line)) if self.selecting == Selecting::Rows && self.row_at(line).is_some() => {
                self.go(cx, at, true);
                if mods.shift { self.choose_upto(cx, line, ctrl) } else { self.choose_one(cx, line, true) }
            }
            _ => return None,
        }
        Some(true)
    }

    /// Where a key with Ctrl goes among cells: the edge.
    pub(super) fn edge_of(&self, at: Cell, key: Key) -> Option<Cell> {
        if self.selecting != Selecting::Cells || at.row.is_none() {
            return None;
        }
        let order = self.seen_order();
        Some(match key {
            Key::Left => Cell { column: *order.first()?, ..at },
            Key::Right => Cell { column: *order.last()?, ..at },
            Key::Up => Cell { row: Some(0), ..at },
            Key::Down => Cell { row: self.lines_count().checked_sub(1), ..at },
            _ => return None,
        })
    }

    /// The rectangle goes up to the pointer. Out of the rows it goes on by itself, faster from farther away.
    pub(super) fn sweep(&mut self, cx: &mut EventCx<'_>) {
        let Some((x, y)) = self.sweep else { return };
        let p = self.places(cx.env, cx.rect);
        let (view, rows, order) = (Grid::view(&p), self.rows_in(cx.env, p.body), p.order());
        let shown = rows.at_rest().shown();
        if shown.is_empty() || is_empty(view) {
            return;
        }
        let steps = |away: i32| 1 + (away / rows.height).max(0) as usize;
        let line = match () {
            () if y < view[1] => shown.start.saturating_sub(steps(view[1] - y)),
            () if y >= view[3] => shown.end - 1 + steps(y - view[3]),
            () => rows.at(view[0], y).unwrap_or(shown.end - 1),
        };
        let place = |x: i32| p.column_at(x).and_then(|c| order.iter().position(|o| *o == c));
        let column = match () {
            () if x < view[0] => place(p.zones[1].0[0]).unwrap_or(0).saturating_sub(1),
            () if x >= view[2] => place(p.zones[1].0[2] - 1).map_or(order.len(), |c| c + 1),
            () => place(x).unwrap_or(order.len()),
        }.min(order.len().saturating_sub(1));
        let Some(column) = order.get(column) else { return };
        let cell = Cell { row: Some(line.min(rows.count - 1)), column: *column };
        if self.active != Some(cell) {
            let from = self.active;
            self.go(cx, cell, true);
            self.choose_cell(cx, cell, from, false);
        }
        if !contains(view, x, y) {
            cx.wake_at(cx.env.clock.wrapping_add(STEP_MS));
        }
    }

    /// Other data, or the same with other values: the rows that were chosen are found again.
    pub(super) fn find_chosen(&mut self, same: bool) {
        let row = self.chosen.find_again(&*self.source, self.current_key, same);
        self.anchor = None;
        self.areas.clear();
        if let Some(row) = row {
            // its place is known when the rows are in order
            (self.current, self.held.0) = (None, Some(row));
        } else if !same {
            self.current_key = None;
        }
    }

    /// What Ctrl+C takes: the chosen rows with the columns that are seen, in the order they are seen; the chosen cells, with nothing in those between
    /// two rectangles; or the cell of the keyboard. A tab is between two cells and a line for each row, as a spreadsheet takes them.
    ///
    /// Texts that a spreadsheet would work out, as `=1+1`, have a mark before them. `None` without the memory for all of it.
    pub fn copy_text(&self) -> Option<String> {
        let mut copying = self.copying()?;
        copying.step(self, usize::MAX);
        copying.text()
    }

    /// What there is to copy; `None` when nothing is chosen and the keyboard is nowhere.
    fn copying(&self) -> Option<Copying> {
        let new = |lines, columns, what| Some(Copying { lines, columns, what, at: (0, 0), done: 0, out: String::new(), failed: false });
        if self.selecting == Selecting::Rows && self.chosen.len() > 0 {
            return new(alloc::vec![0..self.rows()], self.seen_order(), What::Rows);
        }
        if !self.areas.is_empty() {
            let order = self.seen_order();
            let mut columns: Vec<usize> = self.areas.iter().flat_map(|a| a.columns()).filter(|c| *c < order.len()).collect();
            columns.sort_unstable();
            columns.dedup();
            let mut areas: Vec<RangeInclusive<usize>> = self.areas.iter().map(Area::lines).collect();
            areas.sort_unstable_by_key(|a| *a.start());
            // each line once
            let (mut lines, mut next) = (Vec::new(), 0);
            for a in areas {
                let end = (*a.end() + 1).min(self.lines_count());
                lines.push(next.max(*a.start())..end.max(next));
                next = next.max(end);
            }
            return new(lines, columns, What::Cells);
        }
        let cell = self.active()?;
        let mut copying = new(Vec::new(), Vec::new(), What::Cells)?;
        match cell.row {
            Some(l) => if let Some(row) = self.row_at(l) { self.push_cell(&mut copying.out, row, cell.column) },
            None => copying.out.push_str(&self.columns[cell.column].title),
        }
        Some(copying)
    }

    /// Few rows are copied at once, as a browser wants it; more, a piece at a time.
    fn copy(&mut self, cx: &mut EventCx<'_>) {
        let Some(mut copying) = self.copying() else { return };
        let count: usize = copying.lines.iter().map(ExactSizeIterator::len).sum();
        if count <= AT_ONCE {
            copying.step(self, usize::MAX);
            return self.copied(cx, copying);
        }
        (self.copies, self.since) = (Some((copying, Pace::default())), None);
        cx.wake_at(cx.env.clock);
    }

    fn copied(&mut self, cx: &mut EventCx<'_>, copying: Copying) {
        self.short = copying.failed;
        copying.text().into_iter().for_each(|text| cx.copy(text));
    }

    /// Some more of what is being copied.
    pub(super) fn copy_on(&mut self, cx: &mut EventCx<'_>) {
        if self.work.is_some() {
            return;
        }
        let Some((mut copying, mut pace)) = self.copies.take() else { return };
        let now = cx.env.clock;
        if copying.step(self, pace.next(now)) {
            (self.since, self.loading) = (None, None);
            self.copied(cx, copying);
            return cx.redraw();
        }
        let done = copying.progress();
        self.copies = Some((copying, pace));
        cx.wake_at(now);
        self.tell_progress(cx, done);
    }

    fn push_cell(&self, out: &mut String, row: usize, column: usize) {
        let (value, c) = (self.ask(row, column), &self.columns[column]);
        if let (CellValue::Number(units, places), false) = (&value, c.writes()) {
            return self.formats.push_number(out, *units, *places, c.decimals, c.grouped);
        }
        let text = match &value {
            CellValue::Text(text) if !c.writes() => alloc::borrow::Cow::Borrowed(&**text),
            _ => c.text(&self.formats, &value).into(),
        };
        // of a number the sign is its own
        let sum = matches!(value, CellValue::Text(_)) && text.starts_with(['=', '+', '-', '@', '\t', '\r']);
        if !sum && !text.contains(['\t', '\n', '\r', '"']) {
            return out.push_str(&text);
        }
        let quoted = text.contains(['\t', '\n', '\r', '"']);
        if quoted {
            out.push('"');
        }
        if sum {
            out.push('\'');
        }
        for c in text.chars() {
            if c == '"' {
                out.push('"');
            }
            out.push(c);
        }
        if quoted {
            out.push('"');
        }
    }

    pub(super) fn paint_tint(&self, cx: &mut Paint<'_>, r: Rect) {
        let color = cx.color(ColorRole::Accent);
        uui_core::shape::blend(cx.target, r, color, TINT);
    }

    /// The number of the box of the header for assistive technology: after all the lines.
    pub(super) fn all_index(&self) -> Option<usize> {
        self.has_boxes().then(|| self.index_of(Some(self.lines_count() + 1), None))
    }

    pub(super) fn all_item(&self, env: &Env, p: &Places) -> Option<AccessItem> {
        let (_, first) = p.spans().next()?;
        let access = Access { checked: Some(self.all_chosen), ..Access::new(Role::CheckBox, &env.words.select_all) };
        Some(AccessItem { index: self.all_index()?, rect: intersect(self.box_in(env, p, first, p.head), p.head), depth: 2, access }).filter(|i| !is_empty(i.rect))
    }
}
