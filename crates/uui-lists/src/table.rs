// SPDX-License-Identifier: MPL-2.0

//! A table: column header with sort mark, selectable rows, optional column
//! resizing. The focus can go up into the header.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;

use uui_controls::items::{Rows, Typed};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{contains, inset, intersect, is_empty};
use uui_core::*;

use crate::rows::{Mark, Selection, SelectionMode, border, changed, frame_clips, highlight, hover, marks, paint_frame, row_pad, row_state, scrolled, target};

/// A column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Header text.
    pub title: String,
    /// Width in logical pixels; the last column also takes what is left.
    pub width: i32,
    /// Alignment of the cells.
    pub align: Align,
    /// A press on the header sorts by it.
    pub sortable: bool,
}

impl Column {
    /// A sortable column aligned to the start.
    pub fn new(title: &str, width: i32) -> Column {
        Column { title: title.into(), width, align: Align::Start, sortable: true }
    }

    /// Alignment of its cells.
    pub fn align(mut self, align: Align) -> Column {
        self.align = align;
        self
    }

    /// Whether the header sorts.
    pub fn sortable(mut self, on: bool) -> Column {
        self.sortable = on;
        self
    }
}

/// A virtualized table of text cells.
///
/// Emits `Select(row)` when the selection changes, `Click` when a row is
/// activated, `Value(column)` when the sort changes and `Edit` when a column
/// was resized. Rows are named by their index in the data, whatever the order
/// on screen.
#[derive(Clone, Debug)]
pub struct Table {
    columns: Vec<Column>,
    rows: Vec<Vec<String>>,
    /// Position on screen to data index.
    order: Vec<usize>,
    sort: Option<(usize, bool)>,
    resizable: bool,
    selection: Selection,
    /// Position of the row with the focus.
    active: Option<usize>,
    /// Column with the focus when it is in the header.
    head: Option<usize>,
    hot: Option<usize>,
    pressed: Option<usize>,
    /// Column, pointer position and width when a drag started.
    drag: Option<(usize, i32, i32)>,
    over_edge: bool,
    down: ScrollBar,
    across: ScrollBar,
    typed: Typed,
    visible: usize,
    framed: bool,
    name: String,
}

/// Narrowest column, in logical pixels as the others here (our choice).
const MIN_COLUMN: i32 = 24;
/// Reach of the resize handle on each side of a column edge (our choice).
const HANDLE: i32 = 4;
/// What an arrow key moves by, for resizing and sideways scrolling (our choice).
const STEP: i32 = 8;

/// Where the parts of a table are, in display pixels.
struct Places {
    /// Header row, without the vertical bar.
    head: Rect,
    /// Rows, vertical bar included.
    body: Rect,
    /// Area of the horizontal bar.
    across: Rect,
    /// Width of all the columns.
    total: i32,
    /// What the last column takes beyond its own width.
    extra: i32,
    /// Horizontal offset.
    x: i32,
}

impl Places {
    /// What goes along from side to side, headers and rows, and the same with the bar.
    fn sideways(&self) -> [Rect; 2] {
        [self.body[3], self.across[3]].map(|bottom| [self.head[0], self.head[1], self.head[2], bottom])
    }
}

/// What a cell is compared by: the numbers in their order, and after them the
/// rest, ignoring case (our choice).
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum SortKey {
    Number(i64),
    Text(String),
}

/// What an index of [`Widget::access_items`] names; rows by their data index,
/// so that the number stays when the order changes.
#[derive(Clone, Copy)]
enum Named {
    Row(usize),
    Header(usize),
    Cell(usize, usize),
    HeaderRow,
}

/// The texts of a row as its name; empty cells are left out.
fn spoken(cells: &[&str]) -> String {
    let told: Vec<&str> = cells.iter().copied().filter(|c| !c.trim().is_empty()).collect();
    told.join(", ")
}

impl SortKey {
    fn new(cell: &str) -> SortKey {
        cell.trim().parse().map_or_else(|_| SortKey::Text(cell.chars().flat_map(char::to_lowercase).collect()), SortKey::Number)
    }
}

impl Table {
    /// A single-selection table without rows.
    pub fn new(columns: Vec<Column>) -> Table {
        let mut across = ScrollBar::default();
        across.horizontal = true;
        Table {
            columns,
            rows: Vec::new(),
            order: Vec::new(),
            sort: None,
            resizable: false,
            selection: Selection::default(),
            active: None,
            head: None,
            hot: None,
            pressed: None,
            drag: None,
            over_edge: false,
            down: ScrollBar::default(),
            across,
            typed: Typed::default(),
            visible: 8,
            framed: true,
            name: String::new(),
        }
    }

    /// Adds a row of cells.
    pub fn row<S: Into<String>>(mut self, cells: impl IntoIterator<Item = S>) -> Table {
        let new = self.rows.len();
        self.rows.push(cells.into_iter().map(Into::into).collect());
        // the others are in order: it goes after those that are not behind it
        let at = self.sort.map_or(new, |(column, ascending)| {
            let key = self.sort_key(new, column);
            let behind = if ascending { Ordering::Greater } else { Ordering::Less };
            self.order.partition_point(|i| self.sort_key(*i, column).cmp(&key) != behind)
        });
        self.order.insert(at, new);
        for position in self.active.iter_mut().chain([&mut self.selection.anchor]) {
            *position += usize::from(*position >= at && new > 0);
        }
        self
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> Table {
        self.name = name.into();
        self
    }

    /// Single or multiple selection.
    pub fn mode(mut self, mode: SelectionMode) -> Table {
        self.selection.mode = mode;
        self
    }

    /// Columns can be resized by dragging the header edges.
    pub fn resizable(mut self, on: bool) -> Table {
        self.resizable = on;
        self
    }

    /// Sorted from the start; `true` is ascending.
    pub fn sorted(mut self, column: usize, ascending: bool) -> Table {
        self.sort = (column < self.columns.len()).then_some((column, ascending));
        self.apply_sort();
        self
    }

    /// Rows in the height it asks for (8 by default).
    pub fn visible_rows(mut self, rows: usize) -> Table {
        self.visible = rows.max(1);
        self
    }

    /// Without the border and without a background: what is behind shows.
    pub fn frameless(mut self) -> Table {
        self.framed = false;
        self
    }

    /// Replaces the rows; the selection is cleared.
    pub fn set_rows(&mut self, rows: Vec<Vec<String>>) {
        self.order = (0..rows.len()).collect();
        self.rows = rows;
        self.selection.clear();
        (self.active, self.hot) = (None, None);
        self.apply_sort();
    }

    /// The columns, with their current widths.
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// Cells of a row of the data.
    pub fn cells(&self, row: usize) -> &[String] {
        self.rows.get(row).map_or(&[], |r| r)
    }

    /// Data index of the row at each position on screen.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// Sort column and whether it is ascending.
    pub fn sort(&self) -> Option<(usize, bool)> {
        self.sort
    }

    /// Selected rows (data indexes).
    pub fn selection(&self) -> &BTreeSet<usize> {
        &self.selection.set
    }

    /// Replaces the selection.
    pub fn select(&mut self, rows: &[usize]) {
        self.selection.set = rows.iter().copied().filter(|i| *i < self.rows.len()).collect();
        if self.selection.mode == SelectionMode::Single {
            self.selection.set = self.selection.set.iter().copied().take(1).collect();
        }
        self.active = self.order.iter().position(|d| self.selection.set.contains(d));
        self.selection.anchor = self.active.unwrap_or(0);
    }

    fn sort_key(&self, row: usize, column: usize) -> SortKey {
        SortKey::new(self.rows[row].get(column).map_or("", |s| s))
    }

    fn apply_sort(&mut self) {
        let Some((column, ascending)) = self.sort else { return };
        let active = self.active.map(|p| self.order[p]);
        let keys: Vec<SortKey> = (0..self.rows.len()).map(|i| self.sort_key(i, column)).collect();
        self.order.sort_by(|a, b| {
            let o = keys[*a].cmp(&keys[*b]);
            (if ascending { o } else { o.reverse() }).then(a.cmp(b))
        });
        self.active = active.and_then(|d| self.order.iter().position(|o| *o == d));
        self.selection.anchor = self.active.unwrap_or(0);
    }

    fn sort_by(&mut self, cx: &mut EventCx<'_>, column: usize) {
        if !self.columns.get(column).is_some_and(|c| c.sortable) {
            return;
        }
        let ascending = self.sort.is_none_or(|(c, up)| c != column || !up);
        self.sort = Some((column, ascending));
        self.apply_sort();
        cx.emit(Action::Value(column as i32));
        cx.redraw();
    }

    fn rows_in(&self, env: &Env, body: Rect) -> Rows {
        Rows::new(env, &self.down, body, env.row(Size::TableRow, TextRole::Body), self.rows.len(), row_pad(env, self.framed))
    }

    fn places(&self, env: &Env, r: Rect) -> Places {
        let inner = inset(r, border(env, self.framed));
        // squeezed, the rows go first and then the header
        let inner = [inner[0], inner[1], inner[2].max(inner[0]), inner[3].max(inner[1])];
        let thick = env.size(Size::ScrollBar);
        let total = self.width(env);
        let mut body = [inner[0], (inner[1] + Table::header_height(env)).min(inner[3]), inner[2], inner[3]];
        let content = self.rows_in(env, body).content();
        let mut vertical = self.down.thickness(env, body, content);
        let sideways = total > inner[2] - inner[0] - vertical;
        if sideways {
            body[3] = (body[3] - thick).max(body[1]);
            vertical = self.down.thickness(env, body, content);
        }
        let room = (inner[2] - inner[0] - vertical).max(0);
        let extra = if sideways { 0 } else { room - total };
        let across = [inner[0], body[1], inner[0] + room, inner[3]];
        let x = if sideways { self.across.now(env).offset(across, total) } else { 0 };
        Places { head: [inner[0], inner[1], inner[0] + room, body[1]], body, across, total: total + extra, extra, x }
    }

    fn header_height(env: &Env) -> i32 {
        env.row(Size::ColumnHeader, env.style.header_text())
    }

    /// Width of all the columns.
    fn width(&self, env: &Env) -> i32 {
        self.columns.iter().map(|c| env.px(c.width.max(MIN_COLUMN))).sum()
    }

    /// Start and end of each column on screen.
    fn spans<'a>(&'a self, env: &Env, p: &Places) -> impl Iterator<Item = (i32, i32)> + use<'a> {
        let (scale, extra, last) = (env.scale(), p.extra, self.columns.len().wrapping_sub(1));
        self.columns.iter().enumerate().scan(p.head[0] - p.x, move |at, (c, column)| {
            let start = *at;
            *at += scale.px(column.width.max(MIN_COLUMN)) + if c == last { extra } else { 0 };
            Some((start, *at))
        })
    }

    /// Where the header of a column is.
    fn header(&self, env: &Env, p: &Places, column: usize) -> Rect {
        let (a, b) = self.spans(env, p).nth(column).unwrap_or_default();
        intersect([a, p.head[1], b, p.head[3]], p.head)
    }

    /// The column whose end edge can be dragged here.
    fn edge_at(&self, env: &Env, p: &Places, x: i32, y: i32) -> Option<usize> {
        if !self.resizable || !contains(p.head, x, y) {
            return None;
        }
        self.spans(env, p).position(|(_, end)| (x - end).abs() <= env.px(HANDLE))
    }

    fn column_at(&self, env: &Env, p: &Places, x: i32, y: i32) -> Option<usize> {
        if !contains(p.head, x, y) {
            return None;
        }
        self.spans(env, p).position(|(a, b)| x >= a && x < b)
    }

    /// Sets the width of a column, in logical pixels; true when it changed.
    fn resize(&mut self, column: usize, width: i32) -> bool {
        let width = width.max(MIN_COLUMN);
        let changed = self.columns[column].width != width;
        self.columns[column].width = width;
        changed
    }

    fn reveal_row(&mut self, cx: &mut EventCx<'_>, position: usize) {
        let body = self.places(cx.env, cx.rect).body;
        self.rows_in(cx.env, body).reveal(&mut self.down, position);
        cx.reveal(self.rows_in(cx.env, body).rect(position));
    }

    fn reveal_column(&mut self, cx: &mut EventCx<'_>, column: usize) {
        let p = self.places(cx.env, cx.rect);
        let Some((from, to)) = self.spans(cx.env, &p).nth(column) else { return };
        let (start, before) = (p.head[0] - p.x, self.across);
        if self.across.show(p.across, p.total, from - start, to - start) {
            self.went_sideways(cx, &p, &before);
        }
    }

    /// The bar at the bottom scrolled the columns from where `before` is.
    fn went_sideways(&self, cx: &mut EventCx<'_>, p: &Places, before: &ScrollBar) {
        let [rows, all] = p.sideways();
        self.across.scrolled_clear(cx, before, p.across, p.total, all, rows);
    }

    /// Rows first, then headers, cells row by row, and the row of the headers.
    fn index_of(&self, named: Named) -> usize {
        let (rows, columns) = (self.rows.len(), self.columns.len());
        match named {
            Named::Row(row) => row,
            Named::Header(c) => rows + c,
            Named::Cell(row, c) => rows + columns + row * columns + c,
            Named::HeaderRow => rows + columns + rows * columns,
        }
    }

    fn named_by(&self, index: usize) -> Option<Named> {
        let (rows, columns) = (self.rows.len(), self.columns.len());
        if index < rows {
            return Some(Named::Row(index));
        }
        if index < rows + columns {
            return Some(Named::Header(index - rows));
        }
        let cell = index - rows - columns;
        match cell.cmp(&(rows * columns)) {
            Ordering::Less => Some(Named::Cell(cell / columns, cell % columns)),
            Ordering::Equal => Some(Named::HeaderRow),
            Ordering::Greater => None,
        }
    }

    /// Where a row of the data is on screen.
    fn position(&self, row: usize) -> Option<usize> {
        self.order.iter().position(|d| *d == row)
    }

    /// The keyboard goes back to the rows.
    fn leave_header(&mut self, cx: &mut EventCx<'_>, p: &Places) {
        if let Some(column) = self.head.take() {
            cx.redraw_in(self.header(cx.env, p, column));
        }
    }

    fn mark(&self, at: usize) -> Mark {
        (self.selection.set.contains(&self.order[at]), self.head.is_none() && self.active == Some(at))
    }

    /// Makes a change of the selection or of the current row, and asks for the
    /// paint of the rows that look different after it.
    fn change(&mut self, cx: &mut EventCx<'_>, f: impl FnOnce(&mut Table, &mut EventCx<'_>)) {
        let body = self.places(cx.env, cx.rect).body;
        let (before, bar) = (self.rows_in(cx.env, body), self.down);
        let old = marks(&before, |i| self.mark(i));
        f(self, cx);
        if !before.same_place(&self.rows_in(cx.env, body)) {
            scrolled(cx, &self.down, &bar, &before, &mut self.hot, true);
        }
        changed(cx, &before, &old, &self.rows_in(cx.env, body), |i| self.mark(i), true);
    }

    /// The row to be shown pressed or activated is painted again even when
    /// nothing changes in it: the theme may draw the press moving.
    fn touch(&self, cx: &mut EventCx<'_>, at: usize) {
        let body = self.places(cx.env, cx.rect).body;
        cx.redraw_in(self.rows_in(cx.env, body).rect(at));
    }

    fn go(&mut self, cx: &mut EventCx<'_>, position: usize, mods: Mods) {
        self.change(cx, |table, cx| {
            table.active = Some(position);
            let order = &table.order;
            if table.selection.moved(position, mods, |p| order[p]) {
                cx.emit(Action::Select(order[position]));
            }
            table.reveal_row(cx, position);
        });
    }

    fn key_in_header(&mut self, cx: &mut EventCx<'_>, column: usize, key: Key, mods: Mods) -> bool {
        let last = self.columns.len().saturating_sub(1);
        let p = self.places(cx.env, cx.rect);
        // from one header to another only the two change
        let goes = matches!(key, Key::Left | Key::Right | Key::Home | Key::End) && !(mods.shift && self.resizable);
        if goes {
            cx.redraw_in(self.header(cx.env, &p, column));
        }
        match key {
            Key::Left | Key::Right if mods.shift && self.resizable => {
                let step = if key == Key::Right { STEP } else { -STEP };
                if self.resize(column, self.columns[column].width + step) {
                    cx.emit(Action::Edit);
                }
            }
            Key::Left => self.head = Some(column.saturating_sub(1)),
            Key::Right => self.head = Some((column + 1).min(last)),
            Key::Home => self.head = Some(0),
            Key::End => self.head = Some(last),
            Key::Enter | Key::Space => self.sort_by(cx, column),
            Key::Down | Key::Escape => {
                self.head = None;
                if let Some(p) = self.active.or((!self.rows.is_empty()).then_some(0)) {
                    self.go(cx, p, Mods::default());
                }
            }
            Key::Up => {}
            _ => return false,
        }
        if let Some(c) = self.head {
            self.reveal_column(cx, c);
            if goes {
                cx.redraw_in(self.header(cx.env, &self.places(cx.env, cx.rect), c));
                return true;
            }
        }
        cx.redraw();
        true
    }

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods) -> bool {
        if let Some(column) = self.head {
            return self.key_in_header(cx, column, key, mods);
        }
        let p = self.places(cx.env, cx.rect);
        match key {
            Key::Up if self.active.is_none_or(|a| a == 0) && !self.columns.is_empty() => {
                self.head = Some(0);
                self.reveal_column(cx, 0);
                cx.redraw();
                true
            }
            Key::Left | Key::Right => {
                let (step, before) = (cx.px(5 * STEP), self.across);
                self.across.scroll_to((if key == Key::Right { p.x + step } else { p.x - step }).min(p.total - (p.head[2] - p.head[0])));
                self.went_sideways(cx, &p, &before);
                true
            }
            Key::Space => {
                if let Some(a) = self.active {
                    self.change(cx, |table, cx| {
                        if table.selection.toggle(table.order[a], a) {
                            cx.emit(Action::Select(table.order[a]));
                        }
                    });
                    self.touch(cx, a);
                }
                true
            }
            Key::Enter if self.active.is_some() => {
                cx.emit(Action::Click);
                self.active.into_iter().for_each(|a| self.touch(cx, a));
                true
            }
            Key::Letter('a') if (mods.ctrl || mods.meta) && self.selection.mode == SelectionMode::Multiple => {
                self.selection.set = (0..self.rows.len()).collect();
                cx.emit(Action::Select(self.active.map_or(0, |a| self.order[a])));
                cx.redraw();
                true
            }
            _ => {
                match target(key, self.active, self.rows.len(), self.rows_in(cx.env, p.body).page()) {
                    Some(i) => {
                        self.go(cx, i, mods);
                        true
                    }
                    None => false,
                }
            }
        }
    }

    fn down(&mut self, cx: &mut EventCx<'_>, x: i32, y: i32, count: u8, mods: Mods) {
        let p = self.places(cx.env, cx.rect);
        if let Some(column) = self.edge_at(cx.env, &p, x, y) {
            // the drag starts from the width on screen
            let (a, b) = self.spans(cx.env, &p).nth(column).unwrap_or_default();
            self.drag = Some((column, x, b - a));
            cx.no_ink();
        } else if let Some(column) = self.column_at(cx.env, &p, x, y) {
            self.pressed = Some(column);
            cx.redraw_in(self.header(cx.env, &p, column));
            if !self.columns[column].sortable {
                cx.no_ink();
            }
        } else if let Some(at) = self.rows_in(cx.env, p.body).at(x, y) {
            if let Some(column) = self.head.take() {
                cx.redraw_in(self.header(cx.env, &p, column));
            }
            self.change(cx, |table, cx| {
                table.active = Some(at);
                let order = &table.order;
                if table.selection.press(at, mods, |p| order[p]) {
                    cx.emit(Action::Select(order[at]));
                }
                if count == 2 {
                    cx.emit(Action::Click);
                }
                table.reveal_row(cx, at);
            });
            self.touch(cx, at);
        } else {
            // the header above the scroll bar, or below the last row
            cx.no_ink();
        }
    }

    /// Paints what the frame holds, inside `inner`.
    fn paint_inside(&self, cx: &mut Paint<'_>, inner: Rect) {
        let p = self.places(cx.env, cx.rect);
        let content = self.rows_in(cx.env, p.body).content();
        self.down.glide_rows(cx, p.body, content, p.body, [p.head[0], p.body[1], p.head[2], p.body[3]]);
        let [rows, all] = p.sideways();
        self.across.glide_rows(cx, p.across, p.total, all, rows);
        let p = self.places(cx.env, cx.rect);
        let whole = cx.target.clip();
        let old = intersect(whole, inner);
        // the header is out of what goes up and down
        cx.in_scroll(|cx| {
            cx.target.set_clip(old);
            self.paint_rows(cx, &p);
            cx.target.set_clip(intersect(old, p.head));
            self.paint_headers(cx, &p);
        });
        cx.target.set_clip(old);
        // the header goes on above the vertical bar
        if p.head[2] < p.body[2] {
            let base = cx.state.only(State::ACTIVE.with(State::DISABLED).with(State::NESTED));
            cx.common(Common::ColumnHeader(Place::Last), [p.head[2], p.head[1], p.body[2], p.head[3]], base);
        }
        self.down.paint(cx, p.body, content);
        if p.across[3] > p.body[3] {
            self.across.paint(cx, p.across, p.total);
        }
        cx.target.set_clip(whole);
    }

    /// Where what a cell holds starts and ends, in a column from `a` to `b`: the first and the last
    /// keep the distance of a row to the ends of the fill.
    fn inside(&self, (gap, end): (i32, i32), c: usize, a: i32, b: i32) -> (i32, i32) {
        (a + if c == 0 { end } else { gap }, b - if c + 1 == self.columns.len() { end } else { gap })
    }

    /// The distances of [`Table::inside`]: between two columns, and at the ends.
    fn pads(env: &Env) -> (i32, i32) {
        (env.size(Size::Gap), env.size(Size::ListInset) + env.size(Size::RowPad))
    }

    fn paint_rows(&self, cx: &mut Paint<'_>, p: &Places) {
        let clip = intersect(cx.target.clip(), [p.head[0], p.body[1], p.head[2], p.body[3]]);
        cx.target.set_clip(clip);
        let (rows, pads) = (self.rows_in(cx.env, p.body), Table::pads(cx.env));
        for at in rows.painted(clip) {
            let data = self.order[at];
            let q = rows.rect(at);
            let focus = self.head.is_none() && self.active == Some(at);
            let st = row_state(cx, self.selection.set.contains(&data), self.hot == Some(at), focus, true);
            // the row part spans every column, so that it looks like one row
            let start = p.head[0] - p.x;
            let fill = highlight(cx.env, [start, q[1], start + p.total, q[3]]);
            cx.common(Common::ListRow, fill, st);
            for (c, (a, b)) in self.spans(cx.env, p).enumerate().filter(|(_, (a, b))| *a < clip[2] && *b > clip[0]) {
                let text = self.rows[data].get(c).map_or("", |s| s);
                let (from, to) = self.inside(pads, c, a, b);
                cx.label_text(TextRole::Body, Common::ListRow, st, text, [from, q[1], to, q[3]], self.columns[c].align);
            }
        }
    }

    fn paint_headers(&self, cx: &mut Paint<'_>, p: &Places) {
        let clip = cx.target.clip();
        let base = cx.state.only(State::ACTIVE.with(State::DISABLED).with(State::NESTED));
        // one that has the focus may paint a little over its neighbours
        let reach = cx.px(2);
        let (above_bar, role, pads) = (p.head[2] < p.body[2], cx.env.style.header_text(), Table::pads(cx.env));
        for (c, (a, b)) in self.spans(cx.env, p).enumerate().filter(|(_, (a, b))| !is_empty(clip) && *a < clip[2] + reach && *b > clip[0] - reach) {
            let column = &self.columns[c];
            let st = base
                .when(self.pressed == Some(c) && column.sortable, State::PUSHED)
                .when(self.head == Some(c) && cx.state.has(State::FOCUSED), State::FOCUSED);
            let q = [a, p.head[1], b, p.head[3]];
            let part = Common::ColumnHeader(Place::of(c, self.columns.len() + usize::from(above_bar)));
            cx.common(part, q, st);
            let (from, mut to) = self.inside(pads, c, a, b);
            if let Some((sorted, ascending)) = self.sort
                && sorted == c
            {
                let side = cx.size(Size::Icon).min(q[3] - q[1] - cx.px(2));
                let color = cx.label(part, st);
                let mark = if ascending { Icon::Up } else { Icon::Chevron };
                let (dx, dy) = cx.env.label_shift(Part::Common(part), q, st);
                draw_icon(cx.target, mark, [to - side + dx, q[1] + dy, to + dx, q[3] + dy], side, color, false);
                to -= side + cx.px(2);
            }
            cx.label_text(role, part, st, &column.title, [from, q[1], to, q[3]], column.align);
        }
    }
}

impl Widget for Table {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * border(cx.env, self.framed);
        let total = self.width(cx.env) + edge;
        let h = Table::header_height(cx.env) + cx.env.row(Size::TableRow, TextRole::Body) * self.rows.len().min(self.visible).max(1) as i32 + edge + 2 * row_pad(cx.env, self.framed);
        let bar = if self.rows.len() > self.visible { cx.size(Size::ScrollBar) } else { 0 };
        ((total + bar).min(max.0), h.min(max.1))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn cursor(&self, _: Rect, _: i32, _: i32) -> Cursor {
        if self.over_edge || self.drag.is_some() { Cursor::SizeHorizontal } else { Cursor::Arrow }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let inner = paint_frame(cx, self.framed);
        let clips = frame_clips(cx, self.framed, inner);
        cx.in_clips(&clips, |cx| self.paint_inside(cx, inner));
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let p = self.places(cx.env, cx.rect);
        let rows = self.rows_in(cx.env, p.body);
        self.down.follow(cx, p.body, rows.content(), event);
        if p.across[3] > p.body[3] {
            self.across.follow(cx, p.across, p.total, event);
        }
        let (down, across) = (self.down, self.across);
        if !matches!(event, Event::Key(..)) {
            if let Some(used) = self.down.event(cx.env, p.body, rows.content(), event) {
                // a wheel at the limit moves nothing
                if used {
                    scrolled(cx, &self.down, &down, &rows, &mut self.hot, true);
                }
                return used;
            }
            if p.across[3] > p.body[3]
                && !matches!(event, Event::Wheel(_))
                && let Some(used) = self.across.event(cx.env, p.across, p.total, event)
            {
                self.went_sideways(cx, &p, &across);
                return used;
            }
        }
        match event {
            Event::Down { x, y, count, button: Button::Main, mods } => {
                self.down(cx, x, y, count, mods);
                true
            }
            Event::Move { x, y } => {
                if let Some((column, from, width)) = self.drag {
                    if self.resize(column, cx.env.scale().logical(width + x - from)) {
                        cx.emit(Action::Edit);
                        cx.redraw();
                    }
                    return true;
                }
                self.over_edge = self.edge_at(cx.env, &p, x, y).is_some();
                let over = if rows.glides() { None } else { rows.at(x, y) };
                hover(cx, &rows, &mut self.hot, over, false, true);
                true
            }
            Event::Up { x, y, .. } => {
                self.drag = None;
                if let Some(c) = self.pressed.take() {
                    cx.redraw_in(self.header(cx.env, &p, c));
                    if self.column_at(cx.env, &p, x, y) == Some(c) {
                        self.sort_by(cx, c);
                    }
                }
                true
            }
            Event::Leave => {
                self.over_edge = false;
                hover(cx, &rows, &mut self.hot, None, false, true);
                true
            }
            Event::Focus(true) => {
                if self.active.is_none() && !self.rows.is_empty() {
                    self.active = Some(0);
                }
                cx.redraw();
                false
            }
            Event::Key(key, mods) => self.key(cx, key, mods),
            Event::Text(' ') => true,
            Event::Text(c) => {
                let (rows, order) = (&self.rows, &self.order);
                let found = self.typed.find(cx.env.clock, c, self.active, order.len(), |i| rows[order[i]].first().map(String::as_str));
                if let Some(i) = found {
                    if let Some(column) = self.head.take() {
                        cx.redraw_in(self.header(cx.env, &p, column));
                    }
                    self.go(cx, i, Mods::default());
                }
                true
            }
            Event::Item(i) => {
                match self.named_by(i) {
                    Some(Named::Row(row) | Named::Cell(row, _)) => {
                        let Some(at) = self.position(row) else { return false };
                        self.leave_header(cx, &p);
                        self.change(cx, |table, cx| {
                            table.active = Some(at);
                            if table.selection.only(row, at) {
                                cx.emit(Action::Select(row));
                            }
                            table.reveal_row(cx, at);
                        });
                    }
                    Some(Named::Header(column)) => self.sort_by(cx, column),
                    Some(Named::HeaderRow) | None => return false,
                }
                true
            }
            Event::Access(Some(i), what @ (AccessAction::Focus | AccessAction::Reveal)) => {
                let focus = what == AccessAction::Focus;
                let Some(named) = self.named_by(i) else { return false };
                match named {
                    Named::Row(row) | Named::Cell(row, _) => {
                        let Some(at) = self.position(row) else { return false };
                        if focus {
                            self.leave_header(cx, &p);
                        }
                        self.change(cx, |table, cx| {
                            if focus {
                                (table.active, table.selection.anchor) = (Some(at), at);
                            }
                            table.reveal_row(cx, at);
                        });
                    }
                    Named::Header(column) if focus => {
                        self.head = Some(column);
                        cx.redraw();
                    }
                    Named::HeaderRow if focus => return false,
                    Named::Header(_) | Named::HeaderRow => {}
                }
                if let Named::Header(column) | Named::Cell(_, column) = named {
                    self.reveal_column(cx, column);
                }
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Grid, &self.name);
        a.active_item = match self.head {
            Some(c) => Some(self.index_of(Named::Header(c))),
            None => self.active.map(|p| self.order[p]),
        };
        a.multiselect = self.selection.mode == SelectionMode::Multiple;
        a.cell = Some((self.rows.len() as u32, self.columns.len() as u32));
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let mut p = self.places(env, r);
        if p.across[3] > p.body[3] {
            // where it comes to rest
            p.x = self.across.offset(p.across, p.total);
        }
        let mut out = Vec::new();
        // what is out of view has no place to tell; it takes Focus and Reveal by its index
        let mut add = |named, rect, view, depth, access| {
            if !is_empty(intersect(rect, view)) {
                out.push(AccessItem { index: self.index_of(named), rect, depth, access });
            }
        };
        let spans: Vec<(i32, i32)> = self.spans(env, &p).collect();
        if !self.columns.is_empty() {
            let titles: Vec<&str> = self.columns.iter().map(|c| &*c.title).collect();
            add(Named::HeaderRow, p.head, p.head, 0, Access::new(Role::Row, &spoken(&titles)));
        }
        for (c, (column, (a, b))) in self.columns.iter().zip(&spans).enumerate() {
            let mut access = Access::new(Role::ColumnHeader, &column.title);
            access.sorted = self.sort.filter(|s| s.0 == c).map(|s| s.1);
            access.cell = Some((0, c as u32 + 1));
            add(Named::Header(c), [*a, p.head[1], *b, p.head[3]], p.head, 1, access);
        }
        let rows = self.rows_in(env, p.body).at_rest();
        // clear of the vertical bar
        let view = [p.head[0], p.body[1], p.head[2], p.body[3]];
        for at in rows.shown() {
            let (row, q) = (self.order[at], rows.rect(at));
            let cells: Vec<&str> = self.rows[row].iter().map(|c| &**c).collect();
            let mut access = Access::new(Role::Row, &spoken(&cells));
            access.selected = Some(self.selection.set.contains(&row));
            access.position = Some((at as u32 + 1, self.rows.len() as u32));
            add(Named::Row(row), q, view, 0, access);
            for (c, (a, b)) in spans.iter().enumerate() {
                let mut access = Access::new(Role::Cell, cells.get(c).copied().unwrap_or_default());
                access.cell = Some((at as u32 + 1, c as u32 + 1));
                add(Named::Cell(row, c), [*a, q[1], *b, q[3]], view, 1, access);
            }
        }
        out
    }
}
