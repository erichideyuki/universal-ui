// SPDX-License-Identifier: MPL-2.0

//! The grid: its places, what it paints and what it answers.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::Rows;
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{Brush, Corners, Smoothing, contains, fill_round, inset, intersect, is_empty};
use uui_core::*;
use uui_lists::rows::{border, frame_clips, highlight, hover, paint_frame, redraw_row, row_pad, row_state, scrolled};

use crate::column::{Fixed, GridColumn};
use crate::value::{Formats, GridSource, CellValue};

/// Reach of the resize handle on each side of a column edge, in logical pixels (our choice).
const HANDLE: i32 = 4;
/// What a key changes a width by (our choice).
const STEP: i32 = 8;
/// What has to be left for the columns that scroll: with less, none stays at a side (our choice).
const LEAST_MIDDLE: i32 = 64;

/// A cell: its row in the source, or the header, and its column in the list of columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    row: Option<usize>,
    column: usize,
}

/// Where a column is on screen.
#[derive(Clone, Copy, Debug)]
struct Span {
    column: usize,
    from: i32,
    to: i32,
}

/// The columns at the start, those that scroll, and those at the end.
type Zones = [(Rect, Vec<Span>); 3];

/// Where the parts are, in display pixels.
struct Places {
    /// Header row, clear of the vertical bar.
    head: Rect,
    /// Rows, vertical bar included.
    body: Rect,
    /// Area of the horizontal bar.
    across: Rect,
    /// Each with its columns; the height is that of the header and the rows.
    zones: Zones,
    /// Width of all the columns.
    total: i32,
}

impl Places {
    fn spans(&self) -> impl Iterator<Item = (Rect, Span)> + '_ {
        self.zones.iter().flat_map(|(zone, spans)| spans.iter().map(|s| (*zone, *s)))
    }

    /// The columns in the order they are seen.
    fn order(&self) -> Vec<usize> {
        self.spans().map(|(_, s)| s.column).collect()
    }

    /// The column at a point, the part of it that is seen.
    fn column_at(&self, x: i32) -> Option<usize> {
        self.spans().find(|(zone, s)| x >= s.from.max(zone[0]) && x < s.to.min(zone[2])).map(|(_, s)| s.column)
    }

    fn sideways(&self) -> bool {
        self.across[3] > self.body[3]
    }

    /// Whether columns stay at the start and at the end.
    fn sides(&self) -> [bool; 2] {
        [0, 2].map(|i| !self.zones[i].1.is_empty())
    }

    /// From side to side of what a row fills. Beside columns that stay, it ends with them: what goes along
    /// from side to side is then the same all the way, and its pixels can be moved.
    fn fill(&self) -> (i32, i32) {
        let [start, end] = self.sides();
        let first = self.zones[1].1.first().map_or(self.head[0], |s| s.from);
        let last = self.zones[1].1.last().map_or(self.head[2], |s| s.to);
        (if start { self.head[0] } else { first }, if end { self.head[2] } else { last.max(first) })
    }
}

/// The data grid.
///
/// Emits `Select(row)` when another row becomes the current one, `Click` when a cell is activated (Enter or a double
/// click; see [`Grid::current`]) and `Edit` when the user changed the width of a column.
pub struct Grid {
    columns: Vec<GridColumn>,
    source: Box<dyn GridSource>,
    formats: Formats,
    /// The cell the keyboard is on.
    active: Option<Cell>,
    /// The row shown as chosen.
    current: Option<usize>,
    hot: Option<usize>,
    /// Column, pointer position and width when a drag started.
    drag: Option<(usize, i32, i32)>,
    over_edge: bool,
    down: ScrollBar,
    across: ScrollBar,
    resizable: bool,
    lines: bool,
    framed: bool,
    visible: usize,
    name: String,
}

impl Grid {
    /// A grid of these columns over a source.
    pub fn new(columns: Vec<GridColumn>, source: impl GridSource + 'static) -> Grid {
        let mut across = ScrollBar::default();
        across.horizontal = true;
        Grid {
            columns,
            source: Box::new(source),
            formats: Formats::default(),
            active: None,
            current: None,
            hot: None,
            drag: None,
            over_edge: false,
            down: ScrollBar::default(),
            across,
            resizable: true,
            lines: true,
            framed: true,
            visible: 10,
            name: String::new(),
        }
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> Grid {
        self.name = name.into();
        self
    }

    /// How numbers, days, yes and no are written.
    pub fn formats(mut self, formats: Formats) -> Grid {
        self.formats = formats;
        self
    }

    /// Whether the user can change the width of the columns.
    pub fn resizable(mut self, on: bool) -> Grid {
        self.resizable = on;
        self
    }

    /// Whether there are lines between the rows.
    pub fn lines(mut self, on: bool) -> Grid {
        self.lines = on;
        self
    }

    /// Rows in the height it asks for (10 by default).
    pub fn visible_rows(mut self, rows: usize) -> Grid {
        self.visible = rows.max(1);
        self
    }

    /// Without the border and without a background: what is behind shows.
    pub fn frameless(mut self) -> Grid {
        self.framed = false;
        self
    }

    /// The columns, with their present widths.
    pub fn columns(&self) -> &[GridColumn] {
        &self.columns
    }

    /// The columns, to change them. They may be changed, moved, added and taken out.
    pub fn columns_mut(&mut self) -> &mut Vec<GridColumn> {
        &mut self.columns
    }

    /// The source.
    pub fn source(&self) -> &dyn GridSource {
        &*self.source
    }

    /// Other data: from the first row again, with no current one.
    pub fn set_source(&mut self, source: impl GridSource + 'static) {
        self.source = Box::new(source);
        (self.active, self.current, self.hot) = (None, None, None);
        self.down.scroll_to(0);
    }

    /// The source has other values, or more or fewer rows. To be called through [`Ui::get_mut`], which paints it again.
    pub fn refresh(&mut self) {
        let rows = self.source.rows();
        self.current = self.current.filter(|r| *r < rows);
        self.hot = None;
        if let Some(cell) = &mut self.active {
            cell.row = cell.row.filter(|_| rows > 0).map(|r| r.min(rows - 1));
        }
    }

    /// The current row and column; the keyboard may be on the header, and then there is none.
    pub fn current(&self) -> Option<(usize, usize)> {
        let cell = self.active()?;
        Some((cell.row?, cell.column))
    }

    /// Makes a cell the current one, where it is.
    pub fn set_current(&mut self, row: usize, column: usize) {
        if row < self.source.rows() && column < self.columns.len() {
            (self.active, self.current) = (Some(Cell { row: Some(row), column }), Some(row));
        }
    }

    /// The number of a cell for [`Ui::access_do`], which brings it into view with [`AccessAction::Reveal`].
    pub fn item(&self, row: usize, column: usize) -> usize {
        self.index_of(Some(row), Some(column))
    }

    /// The columns or the rows may be fewer since.
    fn active(&self) -> Option<Cell> {
        self.active.filter(|c| c.column < self.columns.len() && c.row.is_none_or(|r| r < self.source.rows()))
    }

    fn header_height(env: &Env) -> i32 {
        env.row(Size::ColumnHeader, env.style.header_text())
    }

    fn rows_in(&self, env: &Env, body: Rect) -> Rows {
        let height = env.row(Size::TableRow, TextRole::Body).max(1);
        // the rows are placed with whole numbers of 32 bits
        let most = (i32::MAX / 2 / height) as usize;
        Rows::new(env, &self.down, body, height, self.source.rows().min(most), row_pad(env, self.framed))
    }

    /// Widths on screen, by column, with the room that is left shared out.
    fn widths(&self, env: &Env, room: i32) -> Vec<i32> {
        let mut widths: Vec<i32> = self.columns.iter().map(|c| env.px(c.wide())).collect();
        let left = room - widths.iter().sum::<i32>();
        if left <= 0 {
            return widths;
        }
        let mut shares: Vec<(usize, i64)> = self.columns.iter().enumerate().filter(|(_, c)| c.fill > 0).map(|(i, c)| (i, c.fill.into())).collect();
        if shares.is_empty() {
            // the last of those that scroll goes on to the end
            let last = self.columns.iter().rposition(|c| c.fixed.is_none()).or(self.columns.len().checked_sub(1));
            shares.extend(last.map(|i| (i, 1)));
        }
        let all: i64 = shares.iter().map(|s| s.1).sum();
        let (mut before, mut given) = (0, 0);
        for (i, share) in shares {
            before += share;
            let upto = (i64::from(left) * before / all) as i32;
            widths[i] += upto - given;
            given = upto;
        }
        widths
    }

    fn places(&self, env: &Env, r: Rect) -> Places {
        let inner = inset(r, border(env, self.framed));
        // squeezed, the rows go first and then the header
        let inner = [inner[0], inner[1], inner[2].max(inner[0]), inner[3].max(inner[1])];
        let least: i32 = self.columns.iter().map(|c| env.px(c.wide())).sum();
        let mut body = [inner[0], (inner[1] + Grid::header_height(env)).min(inner[3]), inner[2], inner[3]];
        let content = self.rows_in(env, body).content();
        let mut vertical = self.down.thickness(env, body, content);
        if least > inner[2] - inner[0] - vertical {
            body[3] = (body[3] - env.size(Size::ScrollBar)).max(body[1]);
            vertical = self.down.thickness(env, body, content);
        }
        let end = (inner[2] - vertical).max(inner[0]);
        let room = end - inner[0];
        let widths = self.widths(env, room);
        let total: i32 = widths.iter().sum();
        let across = [inner[0], body[1], end, inner[3]];
        let x = if total > room { self.across.now(env).offset(across, total) } else { 0 };
        let of = |side| -> Vec<usize> { (0..self.columns.len()).filter(|i| self.columns[*i].fixed == side).collect() };
        let mut order = [of(Some(Fixed::Start)), of(None), of(Some(Fixed::End))];
        let wide = |columns: &[usize]| columns.iter().map(|i| widths[*i]).sum::<i32>();
        if total > room && wide(&order[0]) + wide(&order[2]) + env.px(LEAST_MIDDLE) > room {
            // they would leave no room to see the others
            order = [Vec::new(), order.concat(), Vec::new()];
        }
        let (first, last) = (inner[0] + wide(&order[0]), end - wide(&order[2]));
        let edges = [(inner[0], first, inner[0]), (first, last, first - x), (last, end, last)];
        let mut order = order.into_iter();
        let zones = edges.map(|(from, to, mut at)| {
            let spans = order.next().unwrap_or_default().into_iter().map(|column| {
                let start = at;
                at += widths[column];
                Span { column, from: start, to: at }
            });
            ([from, inner[1], to, body[3]], spans.collect())
        });
        Places { head: [inner[0], inner[1], end, body[1]], body, across, zones, total }
    }

    /// The rows, clear of the vertical bar.
    fn view(p: &Places) -> Rect {
        [p.head[0], p.body[1], p.head[2], p.body[3]]
    }

    /// Where a cell is seen; empty when it is not.
    fn seen(&self, env: &Env, p: &Places, cell: Cell) -> Rect {
        let Some((zone, span)) = p.spans().find(|(_, s)| s.column == cell.column) else { return [0; 4] };
        let line = match cell.row {
            None => p.head,
            Some(row) => intersect(self.rows_in(env, p.body).rect(row), Grid::view(p)),
        };
        intersect([span.from, line[1], span.to, line[3]], [zone[0], line[1], zone[2], line[3]])
    }

    /// The column whose edge can be dragged here: the end of those that scroll and of those at the start, and the
    /// start of those at the end.
    fn edge_at(&self, env: &Env, p: &Places, x: i32, y: i32) -> Option<usize> {
        if !self.resizable || !contains(p.head, x, y) {
            return None;
        }
        let reach = env.px(HANDLE);
        // the ones that stay are over the others
        [0, 2, 1].into_iter().find_map(|z| {
            let (zone, spans) = &p.zones[z];
            let edge = |s: &Span| if z == 2 { s.from } else { s.to };
            let hit = |s: &&Span| (x - edge(s)).abs() <= reach && (zone[0]..=zone[2]).contains(&edge(s)) && self.columns[s.column].resizable;
            spans.iter().find(hit).map(|s| s.column)
        })
    }

    /// Sets a width, in logical pixels; true when it changed. The column no longer takes a share.
    fn resize(&mut self, column: usize, width: i32) -> bool {
        let c = &mut self.columns[column];
        let width = c.within(width);
        let changed = c.width != width || c.fill > 0;
        (c.width, c.fill) = (width, 0);
        changed
    }

    /// As wide as the header and the rows in view need.
    fn fit(&mut self, cx: &mut EventCx<'_>, column: usize) {
        let p = self.places(cx.env, cx.rect);
        let rows = self.rows_in(cx.env, p.body).shown();
        let role = cx.env.style.header_text();
        let mut most = cx.env.width(role, &*self.columns[column].title);
        for row in rows {
            let value = self.source.value(row, column);
            let c = &self.columns[column];
            most = most.max(if c.marks(&value).is_some() { cx.env.size(Size::Icon) } else { cx.env.width(TextRole::Body, &*c.text(&self.formats, &value)) });
        }
        let ends = [p.order().first() == Some(&column), p.order().last() == Some(&column)];
        let (gap, end) = pads(cx.env);
        let pads: i32 = ends.map(|e| if e { end } else { gap }).iter().sum();
        let scale = cx.env.scale();
        // rounded down it would cut the text
        let mut width = scale.logical(most + pads);
        while scale.px(width) < most + pads {
            width += 1;
        }
        if self.resize(column, width) {
            cx.emit(Action::Edit);
            cx.redraw();
        }
    }

    /// Scrolls the least that shows a cell.
    fn bring(&mut self, env: &Env, r: Rect, cell: Cell) {
        let p = self.places(env, r);
        if let Some(row) = cell.row {
            self.rows_in(env, p.body).reveal(&mut self.down, row);
        }
        let (zone, spans) = &p.zones[1];
        if let (Some(first), Some(s)) = (spans.first(), spans.iter().find(|s| s.column == cell.column))
            && p.sideways()
        {
            // the bar counts all the columns; those at the sides cover their part of the view
            let (before, after) = (zone[0] - p.head[0], p.head[2] - zone[2]);
            let start = first.from;
            let to = (s.to - start).min(s.from - start + zone[2] - zone[0]);
            self.across.show(p.across, p.total, s.from - start, before + to + after);
        }
    }

    /// The bars are not where they were: what stays on screen goes along, and the rest is painted.
    fn went(&mut self, cx: &mut EventCx<'_>, p: &Places, (down, across): (ScrollBar, ScrollBar)) {
        let rows = |g: &Grid, env: &Env, bar| {
            let now = g.rows_in(env, p.body);
            Rows::new(env, &bar, p.body, now.height, now.count, now.pad)
        };
        let before = rows(self, cx.env, down);
        if !before.same_place(&self.rows_in(cx.env, p.body)) {
            scrolled(cx, &self.down, &down, &before, &mut self.hot, true);
        }
        if across.offset(p.across, p.total) != self.across.offset(p.across, p.total) {
            self.went_sideways(cx, p, &across);
        }
    }

    fn went_sideways(&self, cx: &mut EventCx<'_>, p: &Places, before: &ScrollBar) {
        let all = [p.head[0], p.head[1], p.head[2], p.across[3]];
        self.across.scrolled_clear(cx, before, p.across, p.total, all, p.zones[1].0);
    }

    /// Asks for the paint of the row of a cell, or of its header.
    fn touch(&self, cx: &mut EventCx<'_>, cell: Cell) {
        let p = self.places(cx.env, cx.rect);
        match cell.row {
            None => cx.redraw_in(p.head),
            Some(row) => {
                let rows = self.rows_in(cx.env, p.body);
                if rows.shown().contains(&row) {
                    redraw_row(cx, &rows, row, true);
                }
            }
        }
    }

    fn go(&mut self, cx: &mut EventCx<'_>, cell: Cell, choose: bool) {
        let p = self.places(cx.env, cx.rect);
        let (old, bars) = ([self.active(), self.current.map(|r| Cell { row: Some(r), column: 0 })], (self.down, self.across));
        self.active = Some(cell);
        if choose && cell.row.is_some() && self.current != cell.row {
            self.current = cell.row;
            cx.emit(Action::Select(cell.row.unwrap_or(0)));
        }
        self.bring(cx.env, cx.rect, cell);
        self.went(cx, &p, bars);
        for c in old.into_iter().flatten().chain([cell]) {
            self.touch(cx, c);
        }
        let now = self.places(cx.env, cx.rect);
        cx.reveal(self.seen(cx.env, &now, cell));
    }

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods) -> bool {
        let p = self.places(cx.env, cx.rect);
        let (order, rows) = (p.order(), self.source.rows());
        let Some(first) = order.first() else { return false };
        let at = self.active().unwrap_or(Cell { row: (rows > 0).then_some(0), column: *first });
        let place = order.iter().position(|c| *c == at.column).unwrap_or(0);
        let (ctrl, last, page) = (mods.ctrl || mods.meta, rows.saturating_sub(1), self.rows_in(cx.env, p.body).page());
        // down from the header is the first row
        let below = |by: usize| if rows == 0 { None } else { Some(at.row.map_or(0, |r| r.saturating_add(by).min(last))) };
        let to = match key {
            Key::Left | Key::Right if at.row.is_none() && mods.shift => {
                let c = &self.columns[at.column];
                if self.resizable && c.resizable {
                    // from the width it is seen with
                    let seen = p.spans().find(|(_, s)| s.column == at.column).map_or(0, |(_, s)| s.to - s.from);
                    let step = if key == Key::Right { STEP } else { -STEP };
                    if self.resize(at.column, cx.env.scale().logical(seen) + step) {
                        cx.emit(Action::Edit);
                        cx.redraw();
                    }
                }
                return true;
            }
            Key::Left => Cell { column: order[place.saturating_sub(1)], ..at },
            Key::Right => Cell { column: order[(place + 1).min(order.len() - 1)], ..at },
            Key::Home if ctrl => Cell { row: (rows > 0).then_some(0), column: order[0] },
            Key::End if ctrl => Cell { row: rows.checked_sub(1), column: order[order.len() - 1] },
            Key::Home => Cell { column: order[0], ..at },
            Key::End => Cell { column: order[order.len() - 1], ..at },
            Key::Up => Cell { row: at.row.and_then(|r| r.checked_sub(1)), ..at },
            Key::Down => Cell { row: below(1), ..at },
            Key::PageUp => Cell { row: at.row.map(|r| r.saturating_sub(page)), ..at },
            Key::PageDown => Cell { row: below(page), ..at },
            Key::Enter if at.row.is_some() => {
                self.go(cx, at, true);
                cx.emit(Action::Click);
                return true;
            }
            Key::Space => {
                self.go(cx, at, true);
                return true;
            }
            _ => return false,
        };
        self.go(cx, to, true);
        true
    }

    fn down(&mut self, cx: &mut EventCx<'_>, x: i32, y: i32, count: u8) {
        let p = self.places(cx.env, cx.rect);
        if let Some(column) = self.edge_at(cx.env, &p, x, y) {
            cx.no_ink();
            if count == 2 {
                self.drag = None;
                return self.fit(cx, column);
            }
            let seen = p.spans().find(|(_, s)| s.column == column).map_or(0, |(_, s)| s.to - s.from);
            self.drag = Some((column, x, seen));
            return;
        }
        let row = self.rows_in(cx.env, p.body).at(x, y);
        let head = contains(p.head, x, y);
        match p.column_at(x) {
            Some(column) if head || row.is_some() => {
                if head {
                    cx.no_ink();
                }
                self.go(cx, Cell { row, column }, true);
                if count == 2 && row.is_some() {
                    cx.emit(Action::Click);
                }
            }
            _ => cx.no_ink(),
        }
    }

    fn drag(&mut self, cx: &mut EventCx<'_>, (column, from, width): (usize, i32, i32), x: i32) {
        // the edge of one at the end is its start
        let p = self.places(cx.env, cx.rect);
        let by = if p.zones[2].1.iter().any(|s| s.column == column) { from - x } else { x - from };
        if by != 0 && self.resize(column, cx.env.scale().logical(width + by)) {
            cx.emit(Action::Edit);
            cx.redraw();
        }
    }

    /// Paints what the frame holds, inside `inner`.
    fn paint_inside(&self, cx: &mut Paint<'_>, inner: Rect) {
        let p = self.places(cx.env, cx.rect);
        let content = self.rows_in(cx.env, p.body).content();
        self.down.glide_rows(cx, p.body, content, p.body, Grid::view(&p));
        self.across.glide_rows(cx, p.across, p.total, [p.head[0], p.head[1], p.head[2], p.across[3]], p.zones[1].0);
        let p = self.places(cx.env, cx.rect);
        let whole = cx.target.clip();
        let old = intersect(whole, inner);
        cx.in_scroll(|cx| {
            cx.target.set_clip(intersect(old, Grid::view(&p)));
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
        if p.sideways() {
            self.across.paint(cx, p.across, p.total);
        }
        cx.target.set_clip(whole);
    }

    /// Paints each group of columns in its place; `f` gets those in view, with whether each is the first and the last of
    /// all. A line parts the ones that stay from the others.
    fn in_zones(&self, cx: &mut Paint<'_>, p: &Places, bottom: i32, mut f: impl FnMut(&mut Paint<'_>, Span, [bool; 2])) {
        // what has the focus may be painted a little over its neighbours
        let (clip, reach) = (cx.target.clip(), cx.px(2));
        let (first, last) = (p.spans().next().map(|s| s.1.column), p.spans().last().map(|s| s.1.column));
        for (zone, spans) in &p.zones {
            let view = intersect(clip, [zone[0], clip[1], zone[2], clip[3]]);
            if is_empty(view) {
                continue;
            }
            cx.target.set_clip(view);
            for s in spans.iter().filter(|s| s.from < view[2] + reach && s.to > view[0] - reach) {
                f(cx, *s, [first == Some(s.column), last == Some(s.column)]);
            }
        }
        cx.target.set_clip(clip);
        if p.sideways() && bottom > clip[1] {
            let (thick, line, middle) = (cx.env.stroke(1), cx.color(ColorRole::Line), p.zones[1].0);
            let [start, end] = p.sides();
            for (_, x) in [(start, middle[0] - thick), (end, middle[2])].into_iter().filter(|s| s.0) {
                cx.target.fill([x, clip[1], x + thick, clip[3].min(bottom)], line);
            }
        }
    }

    fn paint_rows(&self, cx: &mut Paint<'_>, p: &Places) {
        let clip = cx.target.clip();
        if is_empty(clip) {
            return;
        }
        let (rows, pads, (from, to)) = (self.rows_in(cx.env, p.body), pads(cx.env), p.fill());
        let painted = rows.painted(clip);
        let states: Vec<State> = painted.clone().map(|row| row_state(cx, self.current == Some(row), self.hot == Some(row), false, true)).collect();
        // that of the columns that stay, for the two to be one drawing
        let (thick, line) = (cx.env.stroke(1), cx.color(ColorRole::Line));
        for (row, st) in painted.clone().zip(&states) {
            let q = rows.rect(row);
            cx.common(Common::ListRow, highlight(cx.env, [from, q[1], to, q[3]]), *st);
            if self.lines && row + 1 < rows.count {
                cx.target.fill([from, q[3] - thick, to, q[3]], line);
            }
        }
        let ring = self.active().filter(|_| cx.state.has(State::FOCUSED));
        // the line goes to the last row, whichever are painted now
        let bottom = rows.count.checked_sub(1).map_or(clip[1], |last| rows.rect(last)[3]);
        self.in_zones(cx, p, bottom, |cx, s, ends| {
            for (row, st) in painted.clone().zip(&states) {
                let q = rows.rect(row);
                if ring == Some(Cell { row: Some(row), column: s.column }) {
                    // over a row whose text has a colour of its own, a ring for the others could not be seen; where it
                    // has not, only the ring is wanted, and not the mark of a chosen row again
                    let rest = st.without(State::HOT.with(State::SELECTED).with(State::EMPHASIZED));
                    let own = cx.label(Common::ListRow, *st) != cx.label(Common::ListRow, rest);
                    let ring = if own { st.without(State::HOT) } else { rest }.with(State::FOCUSED);
                    let side = cx.size(Size::ListInset);
                    // off the line below it, and not at the place of the row: parts are told apart by where they start
                    let cell = [s.from + if ends[0] { side } else { 0 }, q[1], s.to - if ends[1] { side } else { 0 }, q[3]];
                    cx.common(Common::ListRow, inset(cell, thick), ring);
                }
                let (a, b) = inside(pads, s, ends);
                self.paint_cell(cx, row, s.column, [a, q[1], b, q[3]], *st);
            }
        });
    }

    fn paint_cell(&self, cx: &mut Paint<'_>, row: usize, column: usize, r: Rect, st: State) {
        if r[2] <= r[0] {
            return;
        }
        let c = &self.columns[column];
        let value = self.source.value(row, column);
        match (&value, c.marks(&value)) {
            (CellValue::Empty, _) | (_, Some(false)) => {}
            (CellValue::Pending, _) => {
                // where the text will be, as high as small letters and not as long as the cell
                let (high, wide) = (cx.px(8), (r[2] - r[0]) * 3 / 5);
                let y = r[1] + (r[3] - r[1] - high) / 2;
                let x = match c.aligned() {
                    Align::End => r[2] - wide,
                    Align::Centre => r[0] + (r[2] - r[0] - wide) / 2,
                    _ => r[0],
                };
                let line = cx.color(ColorRole::Line);
                fill_round(cx.target, [x, y, x + wide, y + high], Corners::all(high / 2), Brush::Solid(line), Smoothing::Smooth);
            }
            (_, Some(true)) => {
                let side = cx.size(Size::Icon).min(r[3] - r[1]);
                let x = match c.aligned() {
                    Align::End => r[2] - side,
                    Align::Centre => r[0] + (r[2] - r[0] - side) / 2,
                    _ => r[0],
                };
                let color = cx.label(Common::ListRow, st);
                draw_icon(cx.target, Icon::Check, [x, r[1], x + side, r[3]], side, color, false);
            }
            _ => cx.label_text(TextRole::Body, Common::ListRow, st, &*c.text(&self.formats, &value), r, c.aligned()),
        }
    }

    fn paint_headers(&self, cx: &mut Paint<'_>, p: &Places) {
        if is_empty(cx.target.clip()) {
            return;
        }
        let base = cx.state.only(State::ACTIVE.with(State::DISABLED).with(State::NESTED));
        let ring = self.active().filter(|_| cx.state.has(State::FOCUSED));
        let (role, pads, above_bar) = (cx.env.style.header_text(), pads(cx.env), p.head[2] < p.body[2]);
        self.in_zones(cx, p, p.head[3], |cx, s, ends| {
            let place = match ends {
                [true, true] if !above_bar => Place::of(0, 1),
                [true, _] => Place::of(0, 3),
                [_, true] if !above_bar => Place::Last,
                _ => Place::of(1, 3),
            };
            let (part, column) = (Common::ColumnHeader(place), &self.columns[s.column]);
            let st = base.when(ring == Some(Cell { row: None, column: s.column }), State::FOCUSED);
            cx.common(part, [s.from, p.head[1], s.to, p.head[3]], st);
            let (a, b) = inside(pads, s, ends);
            cx.label_text(role, part, st, &*column.title, [a, p.head[1], b, p.head[3]], column.aligned());
        });
    }

    /// Lines of a column and one more, for the row itself; the header comes first.
    fn index_of(&self, row: Option<usize>, column: Option<usize>) -> usize {
        row.map_or(0, |r| r + 1).saturating_mul(self.columns.len() + 1).saturating_add(column.map_or(0, |c| c + 1))
    }

    /// The row of an item, `None` for the header, and its column when it is a cell.
    fn named_by(&self, index: usize) -> Option<(Option<usize>, Option<usize>)> {
        let (line, column) = (index / (self.columns.len() + 1), index % (self.columns.len() + 1));
        (line <= self.source.rows()).then(|| (line.checked_sub(1), column.checked_sub(1)))
    }

    fn told(&self, env: &Env, row: usize, column: usize) -> String {
        match self.source.value(row, column) {
            CellValue::Pending => env.words.loading.clone(),
            value => self.columns[column].text(&self.formats, &value),
        }
    }
}

/// The distance from the edge of a column to what it holds, and that of the first and the last from the edge of the
/// grid.
fn pads(env: &Env) -> (i32, i32) {
    (env.size(Size::Gap), env.size(Size::ListInset) + env.size(Size::RowPad))
}

/// Where what a cell holds starts and ends.
fn inside((gap, end): (i32, i32), s: Span, ends: [bool; 2]) -> (i32, i32) {
    (s.from + if ends[0] { end } else { gap }, s.to - if ends[1] { end } else { gap })
}

impl Widget for Grid {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * border(cx.env, self.framed);
        let rows = self.source.rows();
        let wide: i32 = self.columns.iter().map(|c| cx.env.px(c.wide())).sum();
        let high = Grid::header_height(cx.env) + cx.env.row(Size::TableRow, TextRole::Body) * rows.clamp(1, self.visible) as i32 + edge + 2 * row_pad(cx.env, self.framed);
        let bar = cx.size(Size::ScrollBar);
        let wide = wide + edge + if rows > self.visible { bar } else { 0 };
        let high = high + if wide > max.0 { bar } else { 0 };
        // it takes the room there is for the columns that share it
        let fills = max.0 < UNBOUNDED && self.columns.iter().any(|c| c.fill > 0);
        (if fills { max.0 } else { wide.min(max.0) }, high.min(max.1))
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
        if p.sideways() {
            self.across.follow(cx, p.across, p.total, event);
        }
        let bars = (self.down, self.across);
        if !matches!(event, Event::Key(..)) && self.drag.is_none() {
            if let Some(used) = self.down.event(cx.env, p.body, rows.content(), event) {
                // a wheel at the limit moves nothing
                if used {
                    scrolled(cx, &self.down, &bars.0, &rows, &mut self.hot, true);
                }
                return used;
            }
            if p.sideways()
                && !matches!(event, Event::Wheel(_))
                && let Some(used) = self.across.event(cx.env, p.across, p.total, event)
            {
                self.went_sideways(cx, &p, &bars.1);
                return used;
            }
        }
        match event {
            Event::Down { x, y, count, button: Button::Main, .. } => {
                self.down(cx, x, y, count);
                true
            }
            Event::Move { x, y } => {
                if let Some(drag) = self.drag {
                    self.drag(cx, drag, x);
                    return true;
                }
                self.over_edge = self.edge_at(cx.env, &p, x, y).is_some();
                let over = if rows.glides() { None } else { rows.at(x, y) };
                hover(cx, &rows, &mut self.hot, over, false, true);
                true
            }
            Event::Up { .. } => {
                self.drag = None;
                true
            }
            Event::Leave => {
                self.over_edge = false;
                hover(cx, &rows, &mut self.hot, None, false, true);
                true
            }
            Event::Focus(on) => {
                if on && self.active().is_none() {
                    self.active = p.order().first().map(|c| Cell { row: (rows.count > 0).then_some(0), column: *c });
                }
                cx.redraw();
                false
            }
            Event::Key(key, mods) => self.key(cx, key, mods),
            Event::Item(i) => {
                let Some((row, column)) = self.named_by(i) else { return false };
                let Some(column) = column.or(self.active().map(|c| c.column)).or(p.order().first().copied()) else { return false };
                self.go(cx, Cell { row, column }, true);
                true
            }
            Event::Access(Some(i), what @ (AccessAction::Focus | AccessAction::Reveal)) => {
                let Some((row, column)) = self.named_by(i) else { return false };
                let Some(column) = column.or(self.active().map(|c| c.column)).or(p.order().first().copied()) else { return false };
                let cell = Cell { row, column };
                if what == AccessAction::Focus {
                    self.go(cx, cell, false);
                } else {
                    self.bring(cx.env, cx.rect, cell);
                    self.went(cx, &p, bars);
                }
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Grid, &self.name);
        a.active_item = self.active().map(|c| self.index_of(c.row, Some(c.column)));
        a.cell = Some((self.source.rows() as u32, self.columns.len() as u32));
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        // where it comes to rest
        let still = |bar: &ScrollBar, view, content| {
            let mut rest = *bar;
            rest.scroll_to(bar.offset(view, content));
            rest
        };
        let p = self.places(env, r);
        let (view, rows) = (Grid::view(&p), self.rows_in(env, p.body).at_rest());
        let shift = still(&self.across, p.across, p.total).offset(p.across, p.total) - self.across.now(env).offset(p.across, p.total);
        // what is out of view has no place to tell; it takes Focus and Reveal by its index
        let cells: Vec<(usize, Span)> = p.zones.iter().enumerate().flat_map(|(z, (zone, spans))| {
            let by = if z == 1 && p.sideways() { shift } else { 0 };
            spans.iter().map(move |s| Span { from: (s.from - by).max(zone[0]), to: (s.to - by).min(zone[2]), ..*s })
        }).enumerate().filter(|(_, s)| s.from < s.to).collect();
        let mut out = Vec::new();
        let mut line = |row: Option<usize>, q: Rect, name: &dyn Fn(usize) -> String| {
            if is_empty(q) {
                return;
            }
            let texts: Vec<String> = cells.iter().map(|(_, s)| name(s.column)).collect();
            let told: Vec<&str> = texts.iter().map(|t| &**t).filter(|t| !t.trim().is_empty()).collect();
            let mut access = Access::new(Role::Row, &told.join(", "));
            if let Some(row) = row {
                access.selected = Some(self.current == Some(row));
                access.position = Some((row as u32 + 1, self.source.rows() as u32));
            }
            out.push(AccessItem { index: self.index_of(row, None), rect: q, depth: 0, access });
            for ((at, s), text) in cells.iter().zip(&texts) {
                let mut access = Access::new(if row.is_none() { Role::ColumnHeader } else { Role::Cell }, text);
                access.cell = Some((row.map_or(0, |r| r as u32 + 1), *at as u32 + 1));
                out.push(AccessItem { index: self.index_of(row, Some(s.column)), rect: [s.from, q[1], s.to, q[3]], depth: 1, access });
            }
        };
        if !self.columns.is_empty() {
            line(None, p.head, &|c| self.columns[c].title.clone());
        }
        for row in rows.shown() {
            line(Some(row), intersect(rows.rect(row), view), &|c| self.told(env, row, c));
        }
        out
    }
}
