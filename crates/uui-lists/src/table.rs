// SPDX-License-Identifier: MPL-2.0

//! A table: column header with sort mark, selectable rows, optional column
//! resizing. The focus can go up into the header.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;

use uui_controls::items::{Rows, Typed};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{contains, inset, intersect};
use uui_core::*;

use crate::rows::{Selection, SelectionMode, border, paint_frame, row_state, target};

/// A column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Header text.
    pub title: String,
    /// Width in pixels; the last column also takes what is left.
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

/// Narrowest column (our choice).
const MIN_COLUMN: i32 = 24;
/// Reach of the resize handle on each side of a column edge (our choice).
const HANDLE: i32 = 4;
/// Pixels per arrow key, for resizing and sideways scrolling (our choice).
const STEP: i32 = 8;

/// Where the parts of a table are.
struct Places {
    /// Header row, without the vertical bar.
    head: Rect,
    /// Rows, vertical bar included.
    body: Rect,
    /// Area of the horizontal bar.
    across: Rect,
    widths: Vec<i32>,
    total: i32,
    /// Horizontal offset.
    x: i32,
}

/// Numbers compare as numbers, the rest ignoring case (our choice).
fn compare(a: &str, b: &str) -> Ordering {
    match (a.trim().parse::<i64>(), b.trim().parse::<i64>()) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        _ => a.chars().flat_map(char::to_lowercase).cmp(b.chars().flat_map(char::to_lowercase)),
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
        self.order.push(self.rows.len());
        self.rows.push(cells.into_iter().map(Into::into).collect());
        self.apply_sort();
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

    /// Without the border.
    pub fn frameless(mut self) -> Table {
        self.framed = false;
        self
    }

    /// Replaces the rows; the selection is cleared.
    pub fn set_rows(&mut self, rows: Vec<Vec<String>>) {
        self.order = (0..rows.len()).collect();
        self.rows = rows;
        self.selection.set.clear();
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

    fn apply_sort(&mut self) {
        let active = self.active.map(|p| self.order[p.min(self.order.len().saturating_sub(1))]);
        let Some((column, ascending)) = self.sort else { return };
        let rows = &self.rows;
        let cell = |i: usize| rows[i].get(column).map_or("", |s| s);
        self.order.sort_by(|a, b| {
            let o = compare(cell(*a), cell(*b));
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
        Rows::new(env, &self.down, body, env.style.size(Size::Row), self.rows.len(), 0)
    }

    fn places(&self, env: &Env, r: Rect) -> Places {
        let inner = inset(r, border(env, self.framed));
        let header = env.style.size(Size::ColumnHeader);
        let thick = env.style.size(Size::ScrollBar);
        let mut widths: Vec<i32> = self.columns.iter().map(|c| c.width.max(MIN_COLUMN)).collect();
        let total: i32 = widths.iter().sum();
        let mut body = [inner[0], inner[1] + header, inner[2], inner[3]];
        let content = self.rows_in(env, body).content();
        let mut vertical = self.down.thickness(env, body, content);
        let sideways = total > inner[2] - inner[0] - vertical;
        if sideways {
            body[3] -= thick;
            vertical = self.down.thickness(env, body, content);
        }
        let room = inner[2] - inner[0] - vertical;
        if !sideways && let Some(last) = widths.last_mut() {
            *last += room - total;
        }
        let across = [inner[0], body[1], inner[0] + room, inner[3]];
        let x = if sideways { self.across.offset(across, total) } else { 0 };
        Places { head: [inner[0], inner[1], inner[0] + room, body[1]], body, across, widths, total: total.max(room), x }
    }

    /// Start and end of each column on screen.
    fn spans(p: &Places) -> Vec<(i32, i32)> {
        let mut at = p.head[0] - p.x;
        p.widths
            .iter()
            .map(|w| {
                at += w;
                (at - w, at)
            })
            .collect()
    }

    /// The column whose right edge can be dragged here.
    fn edge_at(&self, p: &Places, x: i32, y: i32) -> Option<usize> {
        if !self.resizable || !contains(p.head, x, y) {
            return None;
        }
        Self::spans(p).iter().position(|(_, end)| (x - end).abs() <= HANDLE)
    }

    fn column_at(p: &Places, x: i32, y: i32) -> Option<usize> {
        if !contains(p.head, x, y) {
            return None;
        }
        Self::spans(p).iter().position(|(a, b)| x >= *a && x < *b)
    }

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
        let from: i32 = p.widths[..column].iter().sum();
        self.across.show(p.across, p.total, from, from + p.widths[column]);
    }

    fn go(&mut self, cx: &mut EventCx<'_>, position: usize, mods: Mods) {
        self.active = Some(position);
        let order = &self.order;
        if self.selection.moved(position, mods, |p| order[p]) {
            cx.emit(Action::Select(order[position]));
        }
        self.reveal_row(cx, position);
        cx.redraw();
    }

    fn key_in_header(&mut self, cx: &mut EventCx<'_>, column: usize, key: Key, mods: Mods) -> bool {
        let last = self.columns.len().saturating_sub(1);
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
                let step = if key == Key::Right { 5 * STEP } else { -5 * STEP };
                self.across.scroll_to((p.x + step).min(p.total - (p.head[2] - p.head[0])));
                cx.redraw();
                true
            }
            Key::Space => {
                if let Some(a) = self.active
                    && self.selection.toggle(self.order[a], a)
                {
                    cx.emit(Action::Select(self.order[a]));
                    cx.redraw();
                }
                true
            }
            Key::Enter if self.active.is_some() => {
                cx.emit(Action::Click);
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
        if let Some(column) = self.edge_at(&p, x, y) {
            // the drag starts from the width on screen
            self.drag = Some((column, x, p.widths[column]));
        } else if let Some(column) = Self::column_at(&p, x, y) {
            self.pressed = Some(column);
        } else if let Some(at) = self.rows_in(cx.env, p.body).at(x, y) {
            (self.active, self.head) = (Some(at), None);
            let order = &self.order;
            if self.selection.press(at, mods, |p| order[p]) {
                cx.emit(Action::Select(order[at]));
            }
            if count == 2 {
                cx.emit(Action::Click);
            }
            self.reveal_row(cx, at);
        }
        cx.redraw();
    }
}

impl Widget for Table {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * border(cx.env, self.framed);
        let total: i32 = self.columns.iter().map(|c| c.width.max(MIN_COLUMN)).sum::<i32>() + edge;
        let h = cx.size(Size::ColumnHeader) + cx.size(Size::Row) * self.rows.len().min(self.visible).max(1) as i32 + edge;
        let bar = if self.rows.len() > self.visible { cx.size(Size::ScrollBar) } else { 0 };
        ((total + bar).min(max.0), h.min(max.1))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn cursor(&self, _: Rect, _: i32, _: i32) -> Cursor {
        if self.over_edge || self.drag.is_some() { Cursor::SizeHorizontal } else { Cursor::Arrow }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        paint_frame(cx, self.framed);
        let p = self.places(cx.env, cx.rect);
        let spans = Self::spans(&p);
        let gap = cx.size(Size::Gap);
        let old = cx.target.clip();

        cx.target.set_clip(intersect(old, [p.head[0], p.body[1], p.head[2], p.body[3]]));
        let rows = self.rows_in(cx.env, p.body);
        for at in rows.shown() {
            let data = self.order[at];
            let q = rows.rect(at);
            let focus = self.head.is_none() && self.active == Some(at);
            let st = row_state(cx.state, self.selection.set.contains(&data), self.hot == Some(at), focus, true);
            // the row part spans every column, so that it looks like one row
            cx.common(Common::ListRow, [p.head[0] - p.x, q[1], p.head[0] - p.x + p.total, q[3]], st);
            for (c, (a, b)) in spans.iter().enumerate() {
                let text = self.rows[data].get(c).map_or("", |s| s);
                cx.label_text(TextRole::Body, Common::ListRow, st, text, [a + gap, q[1], b - gap, q[3]], self.columns[c].align);
            }
        }

        cx.target.set_clip(intersect(old, p.head));
        let base = cx.state.only(State::ACTIVE.with(State::DISABLED));
        for (c, (a, b)) in spans.iter().enumerate() {
            let column = &self.columns[c];
            let st = base
                .when(self.pressed == Some(c) && column.sortable, State::PUSHED)
                .when(self.head == Some(c) && cx.state.has(State::FOCUSED), State::FOCUSED);
            let q = [*a, p.head[1], *b, p.head[3]];
            cx.common(Common::ColumnHeader, q, st);
            let mut end = b - gap;
            if let Some((sorted, ascending)) = self.sort
                && sorted == c
            {
                let side = cx.size(Size::Icon).min(q[3] - q[1] - 2);
                let color = cx.label(Common::ColumnHeader, st);
                let mark = if ascending { Icon::Up } else { Icon::Chevron };
                draw_icon(cx.target, mark, [end - side, q[1], end, q[3]], side, color, false);
                end -= side + 2;
            }
            cx.label_text(TextRole::Strong, Common::ColumnHeader, st, &column.title, [a + gap, q[1], end, q[3]], column.align);
        }
        cx.target.set_clip(old);
        // the header goes on above the vertical bar
        if p.head[2] < p.body[2] {
            cx.common(Common::ColumnHeader, [p.head[2], p.head[1], p.body[2], p.head[3]], base);
        }
        self.down.paint(cx, p.body, rows.content());
        if p.across[3] > p.body[3] {
            self.across.paint(cx, p.across, p.total);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let p = self.places(cx.env, cx.rect);
        let rows = self.rows_in(cx.env, p.body);
        if !matches!(event, Event::Key(..)) {
            if let Some(used) = self.down.event(cx.env, p.body, rows.content(), event) {
                cx.redraw();
                return used;
            }
            if p.across[3] > p.body[3]
                && !matches!(event, Event::Wheel(_))
                && let Some(used) = self.across.event(cx.env, p.across, p.total, event)
            {
                cx.redraw();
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
                    if self.resize(column, width + x - from) {
                        cx.emit(Action::Edit);
                        cx.redraw();
                    }
                    return true;
                }
                self.over_edge = self.edge_at(&p, x, y).is_some();
                let hot = rows.at(x, y);
                if hot != self.hot {
                    self.hot = hot;
                    cx.redraw();
                }
                true
            }
            Event::Up { x, y, .. } => {
                self.drag = None;
                let at = Self::column_at(&p, x, y);
                if let Some(c) = self.pressed.take().filter(|c| at == Some(*c)) {
                    self.sort_by(cx, c);
                }
                cx.redraw();
                true
            }
            Event::Leave => {
                (self.hot, self.over_edge) = (None, false);
                cx.redraw();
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
                    self.head = None;
                    self.go(cx, i, Mods::default());
                }
                true
            }
            Event::Item(i) if i < self.rows.len() => {
                if let Some(at) = self.order.iter().position(|d| *d == i) {
                    (self.active, self.head) = (Some(at), None);
                    if self.selection.only(i, at) {
                        cx.emit(Action::Select(i));
                    }
                    self.reveal_row(cx, at);
                    cx.redraw();
                }
                true
            }
            Event::Item(i) if i - self.rows.len() < self.columns.len() => {
                self.sort_by(cx, i - self.rows.len());
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Grid, &self.name);
        a.active_item = match self.head {
            Some(c) => Some(self.rows.len() + c),
            None => self.active.map(|p| self.order[p]),
        };
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let p = self.places(env, r);
        let mut out: Vec<AccessItem> = Self::spans(&p)
            .iter()
            .enumerate()
            .map(|(c, (a, b))| {
                let mut access = Access::new(Role::Button, &self.columns[c].title);
                access.value = self.sort.filter(|s| s.0 == c).map(|s| String::from(if s.1 { "ascending" } else { "descending" }));
                AccessItem { index: self.rows.len() + c, rect: [*a, p.head[1], *b, p.head[3]], access }
            })
            .collect();
        let total = self.rows.len() as u32;
        let rows = self.rows_in(env, p.body);
        for at in rows.shown() {
            let index = self.order[at];
            let mut access = Access::new(Role::ListItem, &self.rows[index].join(", "));
            access.selected = Some(self.selection.set.contains(&index));
            access.position = Some((at as u32 + 1, total));
            out.push(AccessItem { index, rect: rows.rect(at), access });
        }
        out
    }
}
