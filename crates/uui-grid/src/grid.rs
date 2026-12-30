// SPDX-License-Identifier: MPL-2.0

//! The grid: its places, what it paints and what it answers.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use uui_controls::items::Rows;
use uui_controls::{Icon, draw_icon, draw_mark_button};
use uui_core::shape::{Brush, Corners, Smoothing, contains, fill_round, inset, intersect, is_empty};
use uui_core::*;
use uui_lists::rows::{border, dim, draw_toggle, frame_clips, highlight, hover, paint_frame, redraw_row, row_pad, row_state, scrolled, toggle_room};

use crate::arrange::{Arranger, Done, MOST, ROW, Sort, in_column};
use crate::chosen::Chosen;
use crate::column::{Fixed, GridColumn};
use crate::filter::{Data, Filter, Ready};
use crate::fold::Needle;
use crate::groups::{Groups, Line};
use crate::peek::{Look, Page};
use crate::summary::Summary;
use crate::value::{CellValue, Formats, GridSource};

mod choosing;
mod groups;
mod listing;
mod moving;
mod panel;
mod totals;

pub use choosing::Selecting;
use choosing::{Area, Copying};
use listing::{Listing, Pace};
use panel::Grip;

/// So many rows are put in order at once; more, a piece at a time.
const AT_ONCE: usize = 10_000;
/// Rows of the first piece; the next ones are larger or smaller by the time they take.
const PIECE: usize = 2_000;

/// Milliseconds of work before the user is told of it, and how many of them have to be left for that: a panel that only blinks
/// is worse than none.
const PATIENCE: u32 = 300;
const LEFT: u32 = 500;

/// What stays in view when the user sorts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AfterSort {
    /// The place: the bar does not move, and other rows come to where it is.
    #[default]
    Place,
    /// The row: the current one when it is in view, or the first one that is, stays where it is on the screen, and the bar goes to it.
    Row,
}

/// By how many columns the user can sort.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sorting {
    /// None: only the app does.
    None,
    /// One at a time.
    #[default]
    Single,
    /// Shift adds another.
    Multiple,
}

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
    /// Where the columns that group are, above the headers.
    panel: Rect,
    /// Header row, clear of the vertical bar.
    head: Rect,
    /// The fields that filter, under it.
    filters: Rect,
    /// Rows, vertical bar included.
    body: Rect,
    /// The totals, under the rows.
    foot: Rect,
    /// Area of the horizontal bar.
    across: Rect,
    /// Each with its columns; the height is that of the header and the rows.
    zones: Zones,
    /// Width of all the columns.
    total: i32,
    /// The columns that start where the words of a group are: what is told of them goes with the words.
    early: Vec<usize>,
    /// What the first column has before its text, for the rows to be inside of their groups.
    lead: i32,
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
        self.across[3] > self.foot[3]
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
/// The rows can be in groups by one or more columns, which are not shown as columns then: [`Grid::set_groups`], or, with
/// [`Grid::group_panel`], the user drags a header to a strip above the headers. Each group has a line of its own that opens and closes it.
///
/// Emits `Select(row)` when another row becomes the current one, `Click` when a cell is activated (Enter or a double
/// click; see [`Grid::current`]) and `Edit` when the user changed the width of a column or put it in another place. `Value(rows)` tells that the rows are in
/// place after a sort or a filter, and how many are shown; with [`Grid::arranged_by_app`], that the user asked for another sort or other groups. `Open(on)` when the user opened or closed a group.
///
/// Rows are told and asked by their number in the source, wherever they are shown. Many rows are put in order a piece at a time, and
/// the ones that were there stay until all is done. It takes 4 bytes for each row that is sorted, as many for each one that passes a filter, and 8 to 18 more while it sorts.
/// Without that much memory the rows stay as they were: see [`Grid::is_short_of_memory`].
pub struct Grid {
    columns: Vec<GridColumn>,
    source: Box<dyn GridSource>,
    formats: Formats,
    /// The cell the keyboard is on.
    active: Option<Cell>,
    /// The row shown as chosen.
    current: Option<usize>,
    current_key: Option<u64>,
    selecting: Selecting,
    boxes: bool,
    chosen: Chosen,
    all_chosen: Checked,
    /// The row where a choice of several began.
    anchor: Option<usize>,
    areas: Vec<Area>,
    /// What is being copied, a piece at a time.
    copies: Option<(Copying, Pace)>,
    /// Where the pointer is while it is dragged over cells.
    sweep: Option<(i32, i32)>,
    hot: Option<usize>,
    /// Column, pointer position and width when a drag started.
    drag: Option<(usize, i32, i32)>,
    /// That drag has changed the width.
    dragged: bool,
    over_edge: bool,
    down: ScrollBar,
    across: ScrollBar,
    resizable: bool,
    movable: bool,
    /// The columns in their places; empty while nobody has moved one.
    order_of_columns: Vec<usize>,
    lines: bool,
    stripes: bool,
    framed: bool,
    visible: usize,
    name: String,
    sorting: Sorting,
    /// The first one counts most.
    sorts: Vec<Sort>,
    /// What the app asks of the rows, the user of each column, and both of all the columns.
    filter: Option<Filter>,
    by_column: Vec<(usize, Filter)>,
    /// What was chosen among the values of each column, whether they can be, and the list of them that is open.
    by_list: Vec<(usize, Filter)>,
    /// What the user asked of the columns counts.
    filtering: bool,
    lists: bool,
    listing: Option<Listing>,
    /// How nothing is written.
    blank: String,
    search: String,
    needle: Needle,
    /// The rows of the source in the order of `sorts`.
    order: Option<Rc<Vec<u32>>>,
    /// What `order` was made by; nothing when the source has changed since.
    order_of: Vec<Sort>,
    /// It says which rows are alike: a second press on a header only turns it over.
    alike: bool,
    /// Those that pass, in that order.
    shown: Option<Vec<u32>>,
    work: Option<Arranger>,
    /// The columns that are asked to group, the outermost first, and the groups that were made of the rows.
    groups: Vec<Sort>,
    tree: Option<Groups>,
    /// So many levels are open, but for the groups with these values, which are the other way.
    open: usize,
    turned: Vec<Vec<CellValue<'static>>>,
    /// What the rows on screen were made by: groups and sorts. The source has changed since, when `stale`.
    made: (Vec<Sort>, Vec<Sort>),
    stale: bool,
    panel: bool,
    /// What is told of all the rows and of each group; the values of the first ones, which hold while the same rows are shown.
    totals: Vec<Summary>,
    by_group: Vec<Summary>,
    sums: Vec<CellValue<'static>>,
    summed: bool,
    /// The column that the keyboard is on in the panel, by its level, and the one under the pointer.
    chip: Option<usize>,
    /// On its mark, and not on the column.
    chip_mark: bool,
    hot_chip: Option<(usize, bool)>,
    /// A header or a column of the panel that is held, and may be dragged.
    grip: Option<Grip>,
    piece: Pace,
    by_app: bool,
    short: bool,
    after: AfterSort,
    /// The row that stays where it is on the screen, its place, and where the bar was: who scrolls meanwhile is left alone.
    follow: Option<(usize, usize, i32)>,
    /// What to find before the end of the next sort.
    look: Option<Look>,
    /// The rows in view are known, and the others not yet. The current row and that of the keyboard were these.
    page: Option<Page>,
    held: (Option<usize>, Option<usize>),
    /// When the work began, and how much of it is told, in thousandths, once it takes long.
    since: Option<u32>,
    loading: Option<u32>,
    /// The header that is held, and the keys that were.
    pressed: Option<(usize, Mods)>,
    /// Columns of the children, which are fields that filter.
    pub(crate) fields: Vec<usize>,
    /// The fields as the last layout found them.
    field_ids: RefCell<Vec<NodeId>>,
    fields_high: Cell32,
    focused: bool,
}

type Cell32 = core::cell::Cell<i32>;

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
            current_key: None,
            selecting: Selecting::default(),
            boxes: false,
            chosen: Chosen::default(),
            all_chosen: Checked::Off,
            anchor: None,
            areas: Vec::new(),
            copies: None,
            sweep: None,
            hot: None,
            drag: None,
            dragged: false,
            over_edge: false,
            down: ScrollBar::default(),
            across,
            resizable: true,
            movable: true,
            order_of_columns: Vec::new(),
            lines: true,
            stripes: true,
            framed: true,
            visible: 10,
            name: String::new(),
            sorting: Sorting::default(),
            sorts: Vec::new(),
            filter: None,
            by_column: Vec::new(),
            by_list: Vec::new(),
            filtering: true,
            lists: false,
            listing: None,
            blank: String::new(),
            search: String::new(),
            needle: Needle::new(""),
            order: None,
            order_of: Vec::new(),
            alike: false,
            shown: None,
            work: None,
            groups: Vec::new(),
            tree: None,
            open: 0,
            turned: Vec::new(),
            made: (Vec::new(), Vec::new()),
            stale: false,
            panel: false,
            totals: Vec::new(),
            by_group: Vec::new(),
            sums: Vec::new(),
            summed: false,
            chip: None,
            chip_mark: false,
            hot_chip: None,
            grip: None,
            piece: Pace::default(),
            by_app: false,
            short: false,
            after: AfterSort::default(),
            follow: None,
            look: None,
            page: None,
            held: (None, None),
            since: None,
            loading: None,
            pressed: None,
            fields: Vec::new(),
            field_ids: RefCell::default(),
            fields_high: Cell32::new(0),
            focused: false,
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

    /// The formats it writes with.
    pub fn written(&self) -> &Formats {
        &self.formats
    }

    /// Whether the user can change the width of the columns.
    pub fn resizable(mut self, on: bool) -> Grid {
        self.resizable = on;
        self
    }

    /// Whether every other row is of another tone, in the themes that have one; they are unless the app says otherwise.
    pub fn stripes(mut self, on: bool) -> Grid {
        self.stripes = on;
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
        (self.active, self.current, self.hot, self.held) = (None, None, None, (None, None));
        self.down.scroll_to(0);
        self.find_chosen(false);
        self.arrange_rows(false);
    }

    /// The source has other values, or more or fewer rows. To be called through [`Ui::get_mut`], which paints it again.
    pub fn refresh(&mut self) {
        self.hot = None;
        let together = self.current.is_some() && self.active.and_then(|a| a.row) == self.current;
        self.find_chosen(true);
        self.arrange_rows(false);
        self.stay_inside();
        if let (true, Some(line), Some(cell)) = (together, self.current, &mut self.active) {
            cell.row = Some(line);
        }
    }

    /// What was in a row that is not there any more.
    fn stay_inside(&mut self) {
        let rows = self.lines_count();
        self.current = self.current.filter(|r| *r < rows);
        if let Some(cell) = &mut self.active {
            cell.row = cell.row.filter(|_| rows > 0).map(|r| r.min(rows - 1));
        }
    }

    /// By how many columns the user can sort: one, if nothing is said.
    pub fn sorting(mut self, sorting: Sorting) -> Grid {
        self.sorting = sorting;
        self
    }

    /// What stays in view when the user sorts: the place, if nothing is said.
    pub fn after_sort(mut self, after: AfterSort) -> Grid {
        self.after = after;
        self
    }

    /// What stays in view after a sort.
    pub fn stays(&self) -> AfterSort {
        self.after
    }

    /// Changes it in a grid that is there already; it counts from the next sort on.
    pub fn set_after_sort(&mut self, after: AfterSort) {
        self.after = after;
    }

    /// Sorted from the start.
    pub fn sorted(mut self, column: usize, ascending: bool) -> Grid {
        self.add_sort(Sort { column, ascending });
        self.arrange_rows(false);
        self
    }

    /// One more; that of a column that groups is the order of its groups.
    fn add_sort(&mut self, sort: Sort) {
        if let Some(group) = self.groups.iter_mut().find(|g| g.column == sort.column) {
            *group = sort;
        } else if sort.column < self.columns.len() && self.sorts.iter().all(|o| o.column != sort.column) {
            self.sorts.push(sort);
        }
    }

    /// The app, or the server behind it, sorts and filters: the grid only shows how, tells when the user wants another sort, and
    /// leaves the rows as the source has them.
    pub fn arranged_by_app(mut self) -> Grid {
        self.by_app = true;
        self.arrange_rows(false);
        self
    }

    /// The columns it is sorted by, inside of the groups; the first one counts most.
    pub fn sorts(&self) -> &[Sort] {
        &self.sorts
    }

    /// Sorts by these columns, whatever the user may; none leaves the rows as the source has them. One that groups gives its order to the groups.
    pub fn set_sorts(&mut self, sorts: &[Sort]) {
        self.sorts.clear();
        sorts.iter().for_each(|s| self.add_sort(*s));
        self.arrange_rows(true);
    }

    /// The filter of the app.
    pub fn filter(&self) -> Option<&Filter> {
        self.filter.as_ref()
    }

    /// Shows only the rows that pass, and pass also what the user asked of the columns and what is searched.
    pub fn set_filter(&mut self, filter: Option<Filter>) {
        if self.filter != filter {
            self.filter = filter;
            self.summed = false;
            self.arrange_rows(true);
        }
    }

    /// What the user asked of a column, in the row of filters.
    pub fn column_filter(&self, column: usize) -> Option<&Filter> {
        self.by_column.iter().find(|f| f.0 == column).map(|f| &f.1)
    }

    /// The same, from the app; the text of the field does not change.
    pub fn set_column_filter(&mut self, column: usize, filter: Option<Filter>) {
        if self.column_filter(column) != filter.as_ref() {
            self.by_column.retain(|f| f.0 != column);
            self.by_column.extend(filter.map(|f| (column, f)));
            self.summed = false;
            self.arrange_rows(true);
        }
    }

    /// Whether what the user asked of the columns counts. The filter of the app and what is searched always do.
    pub fn is_filtering(&self) -> bool {
        self.filtering
    }

    /// Leaves out what the user asked of the columns, or takes it again: it is kept meanwhile.
    pub fn set_filtering(&mut self, on: bool) {
        if self.filtering != on {
            self.filtering = on;
            if !(self.by_column.is_empty() && self.by_list.is_empty()) {
                self.summed = false;
                self.arrange_rows(true);
            }
        }
    }

    /// Takes away what the user asked of the columns, in the fields and in the lists; the texts of the fields are of [`crate::FilterRow`].
    pub fn clear_filters(&mut self) {
        if !(self.by_column.is_empty() && self.by_list.is_empty()) {
            self.by_column.clear();
            self.by_list.clear();
            self.summed = false;
            self.arrange_rows(true);
        }
    }

    /// What the user asked of the columns, in words, in the order of the columns; empty when nothing.
    pub fn filter_text(&self, words: &Words) -> String {
        let mut all: Vec<&(usize, Filter)> = self.by_column.iter().chain(&self.by_list).collect();
        all.sort_by_key(|f| f.0);
        let each: Vec<String> = all.iter().map(|f| f.1.told(&self.columns, &self.formats, words)).collect();
        let between = alloc::format!(" {} ", words.and);
        each.join(&between)
    }

    /// What is searched.
    pub fn searched(&self) -> &str {
        &self.search
    }

    /// Shows only the rows with this text in one of the columns that can be filtered, without case and accents, and marks it there.
    pub fn search(&mut self, text: &str) {
        let needle = Needle::new(text);
        self.search = text.into();
        if self.needle != needle {
            self.needle = needle;
            self.summed = false;
            self.arrange_rows(true);
        }
    }

    /// How many rows are shown, those in closed groups too.
    pub fn rows(&self) -> usize {
        self.shown.as_ref().map(Vec::len).or(self.order.as_ref().map(|o| o.len())).unwrap_or_else(|| self.source.rows())
    }

    /// It is still copying what the user asked for, of many rows.
    pub fn is_copying(&self) -> bool {
        self.copies.is_some()
    }

    /// It is still sorting or filtering; it tells with `Value` when it ends.
    pub fn is_arranging(&self) -> bool {
        self.work.is_some()
    }

    /// There was not enough memory for the last sort or filter: the rows are shown as before it. An app for such a machine lets who has the
    /// data sort it ([`Grid::arranged_by_app`]).
    pub fn is_short_of_memory(&self) -> bool {
        self.short
    }

    /// How much of a long sort or filter is done, in thousandths, once the user is told of it.
    pub fn progress(&self) -> Option<u32> {
        self.loading
    }

    /// The number in the source of the row that is shown in a place, from 0; `None` for the line of a group, and while a sort has not told it yet.
    /// With groups their lines count too: see [`Grid::lines_count`].
    pub fn row_at(&self, place: usize) -> Option<usize> {
        if let Some(page) = &self.page {
            return page.row(place);
        }
        match &self.tree {
            Some(tree) => match tree.line(place)? {
                Line::Row(at) => Some(self.data(at)),
                Line::Group(..) => None,
            },
            None => (place < self.rows()).then(|| self.data(place)),
        }
    }

    /// The place where a row of the source is shown; `None` also when it is in a group that is closed.
    pub fn place_of(&self, row: usize) -> Option<usize> {
        if let Some(page) = &self.page {
            return page.place(row);
        }
        let at = self.position_of(row)?;
        self.tree.as_ref().map_or(Some(at), |tree| tree.place(Line::Row(at)))
    }

    /// The same without the groups.
    fn position_of(&self, row: usize) -> Option<usize> {
        match (&self.shown, &self.order) {
            (None, None) => (row < self.source.rows()).then_some(row),
            (Some(all), _) => all.iter().position(|r| *r as usize == row),
            (None, Some(all)) => all.iter().position(|r| (*r & ROW) as usize == row),
        }
    }

    /// The row of the source at a place, without the groups.
    fn data(&self, place: usize) -> usize {
        match (&self.shown, &self.order) {
            (None, None) => place,
            (Some(all), _) => all[place] as usize,
            (None, Some(all)) => (all[place] & ROW) as usize,
        }
    }

    fn value(&self, place: usize, column: usize) -> CellValue<'_> {
        self.row_at(place).map_or(CellValue::Pending, |row| self.ask(row, column))
    }

    /// The source may have fewer rows than when they were put in place, and be the only one that knows.
    fn ask(&self, row: usize, column: usize) -> CellValue<'_> {
        if row < self.source.rows() && column < self.columns.len() { self.source.value(row, column) } else { CellValue::Pending }
    }

    /// Starts to put the rows in place; `same_rows` when the source has not changed.
    fn arrange_rows(&mut self, same_rows: bool) {
        if !same_rows {
            self.order_of.clear();
            self.stale = true;
            self.summed = false;
            // an open list of values is of the old ones
            self.gather();
        }
        self.sorts.retain(|s| s.column < self.columns.len());
        self.groups.retain(|s| s.column < self.columns.len());
        let filter = self.ready(None);
        self.work = None;
        self.short = false;
        (self.since, self.loading) = (None, None);
        if self.page.is_some() {
            // it was of a sort that nobody wants any more
            self.keep_rows(|g| g.page = None);
        }
        let look = self.look.take();
        // the rows of an app are in order already, and those of a group together
        let sorts = if self.by_app { Vec::new() } else { self.sorts_wanted() };
        let summed = self.summed || self.totals.is_empty();
        if self.groups.is_empty() && summed && (self.by_app || sorts.is_empty() && filter.always()) {
            self.order_of.clear();
            self.alike = false;
            return self.place_rows(Done::default());
        }
        let rows = self.source.rows().min(MOST);
        let turned = match (&*sorts, &*self.order_of) {
            ([now], [old]) if now.column == old.column && now.ascending != old.ascending && self.alike => self.order.clone(),
            _ => None,
        };
        let new = match turned {
            Some(order) => Arranger::turned(rows, order, filter),
            None => {
                // with only another filter, as at each letter that is typed, the order is there already; with one more group outside of the
                // others, that of the rows inside of it is
                let kept = self.order.clone().filter(|_| !self.order_of.is_empty() && sorts.ends_with(&self.order_of));
                let left = sorts.len() - if kept.is_some() { self.order_of.len() } else { 0 };
                let filter = if self.by_app { Ready::Pass } else { filter };
                // the places of the rows are not known before the groups are
                let look = look.filter(|_| rows > AT_ONCE && self.groups.is_empty() && self.tree.is_none());
                Arranger::new(rows, &sorts[..left], kept.map(|o| (o, self.alike)), filter).looking(look)
            }
        };
        let new = if self.groups.is_empty() { new } else { new.grouping(&self.groups) };
        // another order leaves the totals as they are
        let (each, all) = (if self.groups.is_empty() { &[][..] } else { &self.by_group }, if summed { &[][..] } else { &self.totals });
        self.work = Some(new.summing(each, all, self.columns.len()));
        self.piece = Pace::default();
        if rows <= AT_ONCE {
            self.go_on(usize::MAX);
        }
    }

    /// By what the rows are put in order: a group is of rows that are together.
    fn sorts_wanted(&self) -> Vec<Sort> {
        self.groups.iter().chain(&self.sorts).copied().collect()
    }

    /// Some of the work; true when that was the end of it.
    fn go_on(&mut self, rows: usize) -> bool {
        let Some(mut work) = self.work.take() else { return false };
        let done = work.step(&Data { source: &*self.source, columns: &self.columns, formats: &self.formats }, rows);
        if done && work.failed {
            self.short = true;
            // the headers tell the order that is seen
            (self.groups, self.sorts) = self.made.clone();
            if self.stale {
                // what was seen was of other rows
                (self.groups, self.sorts) = (Vec::new(), Vec::new());
                self.sums.clear();
                self.place_rows(Done::default());
            }
        } else if done {
            self.alike = work.alike();
            let done = work.done();
            self.order_of = if self.by_app { Vec::new() } else { self.sorts_wanted() };
            if !self.summed {
                self.keep_sums(done.totals.clone());
            }
            self.place_rows(done);
        } else {
            self.work = Some(work);
        }
        done
    }

    fn place_rows(&mut self, done: Done) {
        self.made = (self.groups.clone(), self.sorts.clone());
        self.stale = false;
        self.keep_rows(|g| {
            (g.order, g.shown, g.page, g.tree) = (done.order, done.shown, None, None);
            g.tree = done.groups.map(|tree| g.unfolded(tree));
        });
    }

    /// The rows are in other places: the current one is still the same.
    fn keep_rows(&mut self, change: impl FnOnce(&mut Grid)) {
        let held = core::mem::take(&mut self.held);
        let current = self.current.and_then(|p| self.row_at(p)).or(held.0);
        let line = self.active.and_then(|a| a.row);
        // the line of a group is known by the values of the group
        let group = line.and_then(|p| self.path_at(p));
        let active = line.filter(|_| group.is_none()).and_then(|p| self.row_at(p).or(held.1));
        change(self);
        self.hot = None;
        self.areas.clear();
        // its places are of the rows as they were
        self.copies = None;
        self.count_chosen();
        self.current = current.and_then(|r| self.place_of(r));
        if let Some(cell) = self.active {
            // a row that is not shown leaves the keyboard where it was, or on the group that hides it
            let place = match (&group, active) {
                (Some(path), _) => self.place_of_group(path),
                (None, Some(_)) if current == active && self.current.is_some() => self.current,
                (None, Some(row)) => self.nearest_to(row),
                _ => None,
            };
            let column = if self.is_hidden(cell.column) { self.first_column().unwrap_or(0) } else { cell.column };
            self.active = Some(Cell { row: place.or(cell.row), column });
        }
        if self.page.is_some() {
            self.held = (current, active);
        } else if self.tree.is_some() && self.current.is_none() {
            // it is the current one again when its group opens
            self.held.0 = current.filter(|r| self.position_of(*r).is_some());
        }
        self.stay_inside();
    }

    /// Notes what stays in view, and what to find first, before the user's sort.
    fn look_ahead(&mut self, env: &Env, r: Rect) {
        let p = self.places(env, r);
        let (view, rows) = (Grid::view(&p), self.rows_in(env, p.body));
        let shown = rows.at_rest().shown();
        let offset = self.down.offset(p.body, rows.content());
        let around = match self.after {
            AfterSort::Place => None,
            // the first one that is whole
            AfterSort::Row => self.current.filter(|c| shown.contains(c)).or_else(|| shown.clone().find(|i| rows.at_rest().rect(*i)[1] >= view[1] && (self.tree.is_none() || self.row_at(*i).is_some()))),
        };
        let row = around.and_then(|place| self.row_at(place));
        self.follow = around.zip(row).map(|(place, row)| (row, place, offset));
        // where the bar is in the middle, nothing tells which rows come there before all are in order
        self.look = (row.is_some() || self.after == AfterSort::Place && offset == 0).then(|| Look { around: row, rows: shown.len() + 2 });
    }

    /// The row that stays goes to where it was on the screen.
    fn follow(&mut self, env: &Env, r: Rect) {
        let Some((row, was, offset)) = self.follow else { return };
        let p = self.places(env, r);
        let rows = self.rows_in(env, p.body);
        if self.down.offset(p.body, rows.content()) != offset {
            // somebody scrolled meanwhile
            self.follow = None;
        } else if let Some(now) = self.place_of(row) {
            self.follow = None;
            let by = (now as i64 - was as i64) * i64::from(rows.height);
            self.down.scroll_to((i64::from(offset) + by).clamp(0, i32::MAX.into()) as i32);
        }
    }

    /// A press on a header, or a key: with Shift the column is one more, and with Ctrl it is taken out.
    fn sort_by(&mut self, cx: &mut EventCx<'_>, column: usize, mods: Mods) {
        if self.sorting == Sorting::None || !self.columns.get(column).is_some_and(|c| c.sortable) {
            return;
        }
        let found = self.sorts.iter().position(|s| s.column == column);
        match found {
            Some(at) if mods.ctrl || mods.meta => _ = self.sorts.remove(at),
            None if mods.ctrl || mods.meta => return,
            Some(at) if mods.shift && self.sorting == Sorting::Multiple => self.sorts[at].ascending = !self.sorts[at].ascending,
            _ => {
                let ascending = found.is_none_or(|at| !self.sorts[at].ascending);
                if !(mods.shift && self.sorting == Sorting::Multiple) {
                    self.sorts.clear();
                }
                self.sorts.push(Sort { column, ascending });
            }
        }
        if self.loading.is_some() || self.page.is_some() {
            // in the middle of another sort: its panel goes, and the rows that only it knew
            cx.redraw();
        }
        self.look_ahead(cx.env, cx.rect);
        self.arrange_rows(true);
        self.arranged(cx);
    }

    /// With fewer lines the bar is at their end, and does not go back to where it was when there are more again.
    fn rest_inside(&mut self, env: &Env, r: Rect) {
        if self.tree.is_some() {
            let p = self.places(env, r);
            let content = self.rows_in(env, p.body).content();
            self.down.scroll_to(self.down.offset(p.body, content));
        }
    }

    /// Tells that the rows are in place, or goes on with the work.
    fn arranged(&mut self, cx: &mut EventCx<'_>) {
        if self.work.is_some() {
            cx.wake_at(cx.env.clock);
            // the marks of the headers tell already what is coming
            cx.redraw_in(self.places(cx.env, cx.rect).head);
        } else {
            self.follow(cx.env, cx.rect);
            self.rest_inside(cx.env, cx.rect);
            (self.follow, self.since, self.loading) = (None, None, None);
            cx.emit(Action::Value(self.rows().min(i32::MAX as usize) as i32));
            cx.relayout();
        }
    }

    fn work(&mut self, cx: &mut EventCx<'_>) {
        if self.work.is_none() {
            return;
        }
        let now = cx.env.clock;
        let rows = self.piece.next(now);
        if self.go_on(rows) {
            return self.arranged(cx);
        }
        cx.wake_at(now);
        self.since.get_or_insert(now);
        let Some(work) = &mut self.work else { return };
        let done = work.progress();
        if let Some(page) = work.page.take() {
            // what is in view is right from here on, and the rest shows that it is still to come
            self.keep_rows(|g| g.page = Some(page));
            self.follow(cx.env, cx.rect);
            self.loading = None;
            return cx.redraw();
        }
        self.tell_progress(cx, done);
    }

    /// Tells how much of a long work is done, once it takes long.
    fn tell_progress(&mut self, cx: &mut EventCx<'_>, done: u32) {
        let now = cx.env.clock;
        let took = now.wrapping_sub(*self.since.get_or_insert(now));
        let left = u64::from(took) * u64::from(1000 - done.min(1000)) / u64::from(done.max(1));
        let told = self.loading.is_some() || self.page.is_none() && took >= PATIENCE && left >= LEFT.into();
        // not at each piece: the panel is painted again when the bar has gone on
        if told && self.loading.is_none_or(|old| done >= old + 20) {
            let panel = self.panel(cx.env, cx.rect);
            // after the first time only the bar changes
            let area = if self.loading.is_none() { panel } else { inset(Grid::bar(cx.env, panel), -cx.px(1)) };
            self.loading = Some(done.max(self.loading.unwrap_or(0)));
            cx.redraw_in(area);
        }
    }

    /// The current row and column; the keyboard may be on the header, and then there is none.
    pub fn current(&self) -> Option<(usize, usize)> {
        let cell = self.active()?;
        Some((self.row_at(cell.row?)?, cell.column))
    }

    /// Makes a cell the current one, where it is; not one of a row that is not shown, or is in a closed group.
    pub fn set_current(&mut self, row: usize, column: usize) {
        if let Some(place) = self.place_of(row)
            && column < self.columns.len()
        {
            (self.active, self.current) = (Some(Cell { row: Some(place), column }), Some(place));
            self.current_key = self.source.key(row);
        }
    }

    /// The number of a cell that is shown for [`Ui::access_do`], which brings it into view with [`AccessAction::Reveal`].
    pub fn item(&self, row: usize, column: usize) -> Option<usize> {
        self.place_of(row).map(|place| self.index_of(Some(place), Some(column)))
    }

    /// The columns or the rows may be fewer since.
    fn active(&self) -> Option<Cell> {
        self.active.filter(|c| c.column < self.columns.len() && c.row.is_none_or(|r| r < self.lines_count()))
    }

    fn header_height(env: &Env) -> i32 {
        env.row(Size::ColumnHeader, env.style.header_text())
    }

    fn rows_in(&self, env: &Env, body: Rect) -> Rows {
        let height = env.row(Size::TableRow, TextRole::Body).max(1);
        // the rows are placed with whole numbers of 32 bits
        let most = (i32::MAX / 2 / height) as usize;
        Rows::new(env, &self.down, body, height, self.lines_count().min(most), row_pad(env, self.framed))
    }

    /// The width of each column without what is left; that of one that groups is nothing.
    fn least_widths(&self, env: &Env) -> Vec<i32> {
        let (first, lead) = (self.first_column(), self.lead(env));
        self.columns.iter().enumerate().map(|(i, c)| if self.is_hidden(i) { 0 } else { env.px(c.wide()) + if first == Some(i) { lead } else { 0 } }).collect()
    }

    /// What is seen of the width that a column was given.
    fn seen_width(&self, p: &Places, column: usize) -> i32 {
        p.spans().find(|(_, s)| s.column == column).map_or(0, |(_, s)| s.to - s.from - if self.first_column() == Some(column) { p.lead } else { 0 })
    }

    /// Widths on screen, by column, with the room that is left shared out.
    fn widths(&self, env: &Env, room: i32) -> Vec<i32> {
        let mut widths = self.least_widths(env);
        let left = room - widths.iter().sum::<i32>();
        if left <= 0 {
            return widths;
        }
        let mut shares: Vec<(usize, i64)> = self.column_order().into_iter().filter(|i| self.columns[*i].fill > 0 && !self.is_hidden(*i)).map(|i| (i, self.columns[i].fill.into())).collect();
        if shares.is_empty() {
            // the last of those that scroll goes on to the end
            let order = self.seen_order();
            let last = order.iter().rev().find(|i| self.columns[**i].fixed.is_none()).or(order.last()).copied();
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
        let least: i32 = self.least_widths(env).iter().sum();
        let top = (inner[1] + self.panel_height(env)).min(inner[3]);
        let under = (top + Grid::header_height(env)).min(inner[3]);
        let mut body = [inner[0], (under + self.fields_high.get()).min(inner[3]), inner[2], inner[3]];
        let high = self.foot_height(env);
        body[3] = (inner[3] - high).max(body[1]);
        let content = self.rows_in(env, body).content();
        let mut vertical = self.down.thickness(env, body, content);
        if least > inner[2] - inner[0] - vertical {
            body[3] = (inner[3] - high - env.size(Size::ScrollBar)).max(body[1]);
            vertical = self.down.thickness(env, body, content);
        }
        let end = (inner[2] - vertical).max(inner[0]);
        let room = end - inner[0];
        let widths = self.widths(env, room);
        let total: i32 = widths.iter().sum();
        let across = [inner[0], body[1], end, inner[3]];
        let x = if total > room { self.across.now(env).offset(across, total) } else { 0 };
        let seen = self.seen_order();
        let of = |side| -> Vec<usize> { seen.iter().copied().filter(|i| self.columns[*i].fixed == side).collect() };
        let mut order = [of(Some(Fixed::Start)), of(None), of(Some(Fixed::End))];
        let wide = |columns: &[usize]| columns.iter().map(|i| widths[*i]).sum::<i32>();
        if total > room && wide(&order[0]) + wide(&order[2]) + env.px(LEAST_MIDDLE) > room {
            // they would leave no room to see the others
            order = [Vec::new(), order.concat(), Vec::new()];
        }
        let (first, last) = (inner[0] + wide(&order[0]), end - wide(&order[2]));
        let edges = [(inner[0], first, inner[0]), (first, last, first - x), (last, end, last)];
        let foot = [inner[0], body[3], inner[2], (body[3] + high).min(inner[3])];
        let mut order = order.into_iter();
        // where they are when nothing is scrolled, or a scroll would move the words
        let line = inner[0] + room * 2 / 5;
        let zones: Zones = edges.map(|(from, to, mut at)| {
            let spans = order.next().unwrap_or_default().into_iter().map(|column| {
                let start = at;
                at += widths[column];
                Span { column, from: start, to: at }
            });
            ([from, top, to, foot[3]], spans.collect())
        });
        let panel = [inner[0], inner[1], inner[2], top];
        let at_rest = |z: usize, s: &Span| s.from + if z == 1 { x } else { 0 };
        let early = zones.iter().enumerate().flat_map(|(z, (_, spans))| spans.iter().filter(move |s| at_rest(z, s) < line).map(|s| s.column)).collect();
        Places { panel, head: [inner[0], top, end, under], filters: [inner[0], under, end, body[1]], body, foot, across, zones, total, early, lead: self.lead(env) }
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
    /// The grid may want another size then: a bar for the columns takes a part of its height.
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
        let mark = if self.sorts.iter().any(|s| s.column == column) { cx.env.size(Size::Icon) + cx.px(2) } else { 0 } + self.mark_width(cx.env, column);
        let mut most = cx.env.width(role, &*self.columns[column].title) + mark;
        most = most.max(self.widest_told(cx.env, &p, rows.clone(), column));
        for row in rows {
            let value = self.value(row, column);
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
            cx.relayout();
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
        if self.covers() {
            // what is over the rows stays where it is, and they move
            return self.jump(cx, p);
        }
        let before = rows(self, cx.env, down);
        if !before.same_place(&self.rows_in(cx.env, p.body)) {
            scrolled(cx, &self.down, &down, &before, &mut self.hot, true);
        }
        if across.offset(p.across, p.total) != self.across.offset(p.across, p.total) {
            self.went_sideways(cx, p, &across);
        }
    }

    /// The rows go to where they are to be at once, and all is painted.
    fn jump(&mut self, cx: &mut EventCx<'_>, p: &Places) {
        let content = self.rows_in(cx.env, p.body).content();
        self.down.scroll_to(self.down.offset(p.body, content));
        self.across.scroll_to(self.across.offset(p.across, p.total));
        if !self.fields.is_empty() {
            cx.rearrange();
        }
        cx.redraw();
    }

    fn went_sideways(&mut self, cx: &mut EventCx<'_>, p: &Places, before: &ScrollBar) {
        if self.covers() || self.tree.is_some() {
            // the lines of the groups do not go sideways
            return self.jump(cx, p);
        }
        if !self.fields.is_empty() {
            // the fields go along with their columns, at once
            self.across.scroll_to(self.across.offset(p.across, p.total));
            cx.rearrange();
            return cx.redraw();
        }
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
        if self.chip.take().is_some() {
            cx.redraw_in(p.panel);
        }
        // one that is still to come cannot be chosen
        if choose && self.current != cell.row && let Some(row) = cell.row.and_then(|place| self.row_at(place)) {
            self.current = cell.row;
            self.held = (None, None);
            self.current_key = self.source.key(row);
            // of several rows or of cells it is told when they change
            if self.selecting == Selecting::Row {
                cx.emit(Action::Select(row));
            }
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
        if key == Key::Escape && self.grip.as_ref().is_some_and(|g| g.lifted) {
            // what was dragged stays where it was
            self.grip = None;
            cx.redraw();
            return true;
        }
        if !self.focused {
            // from a field that filters: down is to the rows, and the rest is not for them
            if key == Key::Down && !self.fields.is_empty() {
                cx.focus(cx.id);
                return true;
            }
            return false;
        }
        let p = self.places(cx.env, cx.rect);
        if self.chip.is_some() {
            return self.chip_key(cx, key, mods);
        }
        let (order, rows) = (p.order(), self.lines_count());
        let Some(first) = order.first() else { return false };
        let at = self.active().unwrap_or(Cell { row: (rows > 0).then_some(0), column: *first });
        let place = order.iter().position(|c| *c == at.column).unwrap_or(0);
        let (ctrl, last, page) = (mods.ctrl || mods.meta, rows.saturating_sub(1), self.rows_in(cx.env, p.body).page());
        // down from the header is the first row
        let below = |by: usize| if rows == 0 { None } else { Some(at.row.map_or(0, |r| r.saturating_add(by).min(last))) };
        if key == Key::Down && mods.alt && at.row.is_none() && self.lists(at.column) {
            self.go(cx, at, false);
            self.show_list(cx, at.column);
            return true;
        }
        if let Some(used) = self.choosing_key(cx, at, key, mods) {
            return used;
        }
        if let Some(used) = self.group_key(cx, at, key, mods) {
            return used;
        }
        let to = match key {
            Key::Left | Key::Right if at.row.is_none() && mods.shift && mods.alt => {
                self.go(cx, at, false);
                self.step_column(cx, at.column, key == Key::Right);
                return true;
            }
            Key::Left | Key::Right if at.row.is_none() && mods.shift => {
                let c = &self.columns[at.column];
                if self.resizable && c.resizable {
                    // from the width it is seen with
                    let seen = self.seen_width(&p, at.column);
                    let step = if key == Key::Right { STEP } else { -STEP };
                    if self.resize(at.column, cx.env.scale().logical(seen) + step) {
                        cx.emit(Action::Edit);
                        cx.relayout();
                    }
                }
                return true;
            }
            Key::Left | Key::Right | Key::Up | Key::Down if ctrl && self.edge_of(at, key).is_some() => self.edge_of(at, key).unwrap_or(at),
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
            Key::Enter | Key::Space if at.row.is_none() => {
                self.go(cx, at, false);
                self.sort_by(cx, at.column, mods);
                return true;
            }
            Key::Space => {
                self.go(cx, at, true);
                return true;
            }
            _ => return false,
        };
        self.go(cx, to, true);
        self.moved(cx, at, to, mods);
        true
    }

    fn down(&mut self, cx: &mut EventCx<'_>, x: i32, y: i32, count: u8, mods: Mods) {
        let p = self.places(cx.env, cx.rect);
        if let Some(column) = self.edge_at(cx.env, &p, x, y) {
            cx.no_ink();
            if count == 2 {
                self.drag = None;
                return self.fit(cx, column);
            }
            let seen = self.seen_width(&p, column);
            (self.drag, self.dragged) = (Some((column, x, seen)), false);
            return;
        }
        let row = self.rows_in(cx.env, p.body).at(x, y);
        if let Some(line) = row
            && let Some((level, at)) = self.group_at(line)
        {
            let column = p.column_at(x).or(p.order().first().copied()).unwrap_or(0);
            self.go(cx, Cell { row, column }, true);
            // the second press of a double click is not one more
            if count != 2 {
                self.toggle(cx, level, at);
            }
            return;
        }
        let head = contains(p.head, x, y);
        match p.column_at(x) {
            Some(column) if head || row.is_some() => {
                if head && self.mark_at(cx.env, &p, x, y).is_some() {
                    cx.no_ink();
                    self.go(cx, Cell { row: None, column }, false);
                    return self.show_list(cx, column);
                }
                if head && self.on_box(cx.env, &p, x, y) {
                    cx.no_ink();
                    return self.press_all(cx);
                }
                if head {
                    cx.no_ink();
                    self.pressed = Some((column, mods));
                    self.grip = (self.panel && self.columns[column].groupable || self.can_move(column)).then(|| Grip::new(&p, column, None, (x, y)));
                }
                let before = self.active();
                self.go(cx, Cell { row, column }, true);
                self.press_cell(cx, Cell { row, column }, before, (x, y), mods);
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
        // a press that does not move leaves the column as it is; one that comes back gives it the width it had
        self.dragged |= by != 0;
        if self.dragged && self.resize(column, cx.env.scale().logical(width + by)) {
            cx.emit(Action::Edit);
            cx.relayout();
        }
    }

    /// The colours of the rows, one and the other, when it is the rows that paint the background: every pixel once.
    fn grounds(&self, cx: &Paint<'_>) -> Option<(Rgb, Rgb)> {
        let stripe = cx.env.style.stripe().filter(|_| self.stripes && self.framed && !cx.state.has(State::DISABLED))?;
        Some((cx.color(ColorRole::View), stripe))
    }

    /// The frame and its background, but where the rows paint it. The answer is what is inside the frame.
    fn paint_around(&self, cx: &mut Paint<'_>) -> Rect {
        let (clip, edge) = (cx.target.clip(), border(cx.env, self.framed));
        if self.grounds(cx).is_none() {
            return paint_frame(cx, self.framed);
        }
        let p = self.places(cx.env, cx.rect);
        let (view, (from, to)) = (Grid::view(&p), p.fill());
        // off the round corners, where the rows are cut
        let round = cx.px(cx.env.style.corner(cx.env.style.list_corner()));
        let rows = intersect(intersect([from, p.body[1], to, p.body[3]], view), inset(cx.rect, edge.max(round)));
        if is_empty(rows) {
            return paint_frame(cx, self.framed);
        }
        for side in beside(clip, rows).into_iter().filter(|s| !is_empty(*s)) {
            cx.target.set_clip(side);
            paint_frame(cx, self.framed);
        }
        cx.target.set_clip(clip);
        inset(cx.rect, edge)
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
            cx.target.set_clip(intersect(old, p.foot));
            self.paint_foot(cx, &p);
            cx.target.set_clip(intersect(old, p.head));
            self.paint_headers(cx, &p);
            if !is_empty(p.filters) {
                let line = cx.env.stroke(1);
                let clip = intersect(old, [inner[0], p.filters[1], inner[2], p.filters[3]]);
                cx.target.set_clip(clip);
                let color = cx.color(ColorRole::Line);
                cx.target.fill([inner[0], p.filters[3] - line, inner[2], p.filters[3]], color);
            }
        });
        cx.target.set_clip(old);
        if let Some(done) = self.loading {
            self.paint_panel(cx, done);
        }
        self.paint_group_panel(cx, &p);
        // the header goes on above the vertical bar
        if p.head[2] < p.body[2] {
            let base = cx.state.only(State::ACTIVE.with(State::DISABLED).with(State::NESTED));
            cx.common(Common::GridHeader(Place::Last), [p.head[2], p.head[1], p.body[2], p.head[3]], base);
        }
        self.down.paint(cx, p.body, content);
        if p.sideways() {
            self.across.paint(cx, p.across, p.total);
        }
        // under what is dragged, which goes over all the rest
        self.paint_beside(cx, &p);
        self.paint_dragged(cx, &p);
        cx.target.set_clip(whole);
    }

    /// Where a long sort or filter is told of: in the middle of the rows.
    fn panel(&self, env: &Env, r: Rect) -> Rect {
        let p = self.places(env, r);
        let view = Grid::view(&p);
        let (wide, high) = (env.px(200), env.line(TextRole::Body) + env.size(Size::Progress) + env.px(3 * 12));
        let at = |from: i32, to: i32, size: i32| from + ((to - from - size) / 2).max(0);
        let (x, y) = (at(view[0], view[2], wide), at(view[1], view[3], high));
        intersect([x, y, x + wide, y + high], view)
    }

    /// The bar in the panel.
    fn bar(env: &Env, r: Rect) -> Rect {
        let pad = env.px(12);
        [r[0] + pad, r[3] - pad - env.size(Size::Progress), r[2] - pad, r[3] - pad]
    }

    fn paint_panel(&self, cx: &mut Paint<'_>, done: u32) {
        let r = self.panel(cx.env, cx.rect);
        if is_empty(intersect(r, cx.target.clip())) {
            return;
        }
        // with little room for the rows it is cut, and does not go over what is above them
        let clip = cx.target.clip();
        cx.target.set_clip(intersect(clip, r));
        let (line, pad) = (cx.env.stroke(1), cx.px(12));
        let corners = Corners::all(cx.px(cx.env.style.corner(cx.env.style.list_corner())));
        let (edge, face, ink) = (cx.color(ColorRole::TextDim), cx.color(ColorRole::Window), cx.color(ColorRole::Text));
        fill_round(cx.target, r, corners, Brush::Solid(edge), Smoothing::Smooth);
        fill_round(cx.target, inset(r, line), corners.inner(line), Brush::Solid(face), Smoothing::Smooth);
        let words = cx.env.words.loading.clone();
        let bar = Grid::bar(cx.env, r);
        cx.text(TextRole::Body, &*words, [bar[0], r[1] + pad, bar[2], bar[1] - pad], Align::Centre, ink);
        let base = cx.state.only(State::ACTIVE.with(State::DISABLED));
        cx.common(Common::Progress { value: done as u16 }, bar, base);
        cx.target.set_clip(clip);
    }

    /// Paints each group of columns in its place; `f` gets those in view, with whether each is the first and the last of
    /// all. A line parts the ones that stay from the others, from top to bottom of each of `parts`.
    fn in_zones(&self, cx: &mut Paint<'_>, p: &Places, parts: &[(i32, i32)], mut f: impl FnMut(&mut Paint<'_>, Span, [bool; 2])) {
        // what has the focus may be painted a little over its neighbours
        let (clip, reach) = (cx.target.clip(), cx.px(2));
        let (first, last) = (p.spans().next().map(|s| s.1.column), p.spans().last().map(|s| s.1.column));
        for (group, (zone, spans)) in (1..).zip(&p.zones) {
            let view = intersect(clip, [zone[0], clip[1], zone[2], clip[3]]);
            if is_empty(view) {
                continue;
            }
            cx.target.set_clip(view);
            // one that scrolls may start where one that stays does
            cx.apart(group, |cx| {
                for s in spans.iter().filter(|s| s.from < view[2] + reach && s.to > view[0] - reach) {
                    f(cx, *s, [first == Some(s.column), last == Some(s.column)]);
                }
            });
        }
        cx.target.set_clip(clip);
        if p.sideways() {
            let (thick, line, middle) = (cx.env.stroke(1), cx.color(ColorRole::Line), p.zones[1].0);
            let [start, end] = p.sides();
            for (_, x) in [(start, middle[0] - thick), (end, middle[2])].into_iter().filter(|s| s.0) {
                for q in parts.iter().map(|(from, to)| intersect(clip, [x, *from, x + thick, *to])).filter(|q| !is_empty(*q)) {
                    cx.target.fill(q, line);
                }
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
        let groups: Vec<Option<(usize, usize)>> = painted.clone().map(|line| self.group_at(line)).collect();
        let states: Vec<State> = painted.clone().zip(&groups).map(|(row, group)| {
            let ring = group.is_some() && self.chip.is_none() && self.active().is_some_and(|a| a.row == Some(row));
            row_state(cx, self.is_marked(row), self.hot == Some(row), ring, true)
        }).collect();
        // that of the columns that stay, for the two to be one drawing
        let (thick, line) = (cx.env.stroke(1), cx.env.style.row_line());
        let grounds = self.grounds(cx);
        // without a frame it stands on whatever is behind
        let stripe = cx.env.style.stripe().filter(|_| self.stripes);
        if let Some((view, _)) = grounds {
            let end = rows.count.checked_sub(1).map_or(p.body[1], |last| rows.rect(last)[3]);
            cx.target.fill([from, end.max(p.body[1]), to, p.body[3]], view);
        }
        // over a row whose text has a colour of its own, a ring for the others could not be seen; where it has not, only the
        // ring is wanted, and not the mark of a chosen row again. Asked before any row is painted, while no colour is on its way
        let ring = self.active().filter(|_| cx.state.has(State::FOCUSED) && self.chip.is_none()).and_then(|cell| {
            let st = states.get(cell.row?.checked_sub(painted.start)?)?.without(State::HOT);
            let rest = st.without(State::SELECTED.with(State::EMPHASIZED));
            let own = cx.label(Common::GridRow, st) != cx.label(Common::GridRow, rest);
            Some((cell, if own { st } else { rest }.with(State::FOCUSED)))
        });
        // of a row that is changing the colour is known only right after it is painted
        let mut inks = Vec::with_capacity(states.len());
        // where the words of each group end: what would be under them is not shown
        let mut words = Vec::with_capacity(states.len());
        let first = self.first_cell(p);
        for (row, st) in painted.clone().zip(&states) {
            let q = rows.rect(row);
            // the line of a group goes from side to side whatever is seen of the columns
            let group = groups[row - painted.start];
            let (from, to) = if group.is_some() { (p.head[0], p.head[2]) } else { (from, to) };
            let behind = if group.is_some() { Some(cx.color(ColorRole::SideBar)) } else if row % 2 == 1 { stripe } else { grounds.map(|g| g.0) };
            if let Some(behind) = behind {
                cx.target.fill([from, q[1], to, q[3]], behind);
            }
            cx.common(Common::GridRow, highlight(cx.env, [from, q[1], to, q[3]]), *st);
            inks.push(cx.label(Common::GridRow, *st));
            if self.lines && row + 1 < rows.count {
                cx.target.fill([from, q[3] - thick, to, q[3]], line);
            }
            // at least these many parts of the line are theirs
            let most = first.map(|x| x.max(from + (to - from) * 2 / 5));
            words.push(group.map_or(0, |group| self.paint_group(cx, p, group, [from, q[1], to, q[3]], most, *st)));
        }
        let order = p.order();
        // from the first to the last of the rows that follow each other
        let mut parts: Vec<(i32, i32)> = Vec::new();
        for (row, _) in painted.clone().zip(&groups).filter(|(_, g)| g.is_none()) {
            let q = rows.rect(row);
            match parts.last_mut() {
                Some(last) if last.1 == q[1] => last.1 = q[3],
                _ => parts.push((q[1], q[3])),
            }
        }
        self.in_zones(cx, p, &parts, |cx, s, ends| {
            for (row, (st, ink)) in painted.clone().zip(states.iter().zip(&inks)) {
                let q = rows.rect(row);
                if let Some(group) = groups[row - painted.start] {
                    let (a, b) = inside(pads, p.lead, s, ends);
                    if self.has_cell(p, s.column) && a >= words[row - painted.start] {
                        self.paint_group_cell(cx, group, s.column, [a, q[1], b, q[3]], *ink);
                    }
                    continue;
                }
                if let Some((_, ring)) = ring.filter(|(cell, _)| *cell == Cell { row: Some(row), column: s.column }) {
                    let side = cx.size(Size::ListInset);
                    // off the line below it, and not at the place of the row: parts are told apart by where they start
                    let cell = [s.from + if ends[0] { side } else { 0 }, q[1], s.to - if ends[1] { side } else { 0 }, q[3]];
                    cx.common(Common::GridRow, inset(cell, thick), ring);
                }
                if !self.areas.is_empty() && order.iter().position(|c| *c == s.column).is_some_and(|c| self.is_cell_marked(row, c)) {
                    self.paint_tint(cx, [s.from, q[1], s.to, q[3]]);
                }
                if ends[0] {
                    self.paint_box(cx, p, s, Some(row), q, self.hot == Some(row));
                }
                let (a, b) = inside(pads, p.lead, s, ends);
                self.paint_cell(cx, row, s.column, [a, q[1], b, q[3]], *st, *ink);
            }
        });
    }

    fn paint_cell(&self, cx: &mut Paint<'_>, row: usize, column: usize, r: Rect, st: State, ink: Rgb) {
        if r[2] <= r[0] {
            return;
        }
        let c = &self.columns[column];
        let value = self.value(row, column);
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
                draw_icon(cx.target, Icon::Check, [x, r[1], x + side, r[3]], side, ink, false);
            }
            // only this one may be embossed, and it does not change on its way
            _ if st.has(State::DISABLED) => cx.label_text(TextRole::Body, Common::GridRow, st, &*c.text(&self.formats, &value), r, c.aligned()),
            _ => {
                let text = c.text(&self.formats, &value);
                cx.text(TextRole::Body, &*text, r, c.aligned(), ink);
                if c.filterable && !self.needle.is_empty() {
                    self.paint_found(cx, TextRole::Body, &text, r, c.aligned(), ink);
                }
            }
        }
    }

    /// Marks what is searched in a text that was painted. One with letters from right to left stays without marks.
    #[allow(clippy::too_many_arguments)]
    fn paint_found(&self, cx: &mut Paint<'_>, role: TextRole, text: &str, r: Rect, align: Align, ink: Rgb) {
        let (old, mut from) = (cx.target.clip(), 0);
        let whole = Run::from(text);
        if !whole.is_plain() {
            return;
        }
        let wide = cx.env.width(role, text);
        let left = match align {
            Align::End if wide <= r[2] - r[0] => r[2] - wide,
            Align::Centre if wide <= r[2] - r[0] => r[0] + (r[2] - r[0] - wide) / 2,
            _ => r[0],
        };
        // on a row that is already of that colour the two change places
        let (mut back, mut over) = (cx.color(ColorRole::Selection), cx.color(ColorRole::OnSelection));
        if ink == over {
            core::mem::swap(&mut back, &mut over);
        }
        while let Some((a, b)) = self.needle.find(text, from) {
            from = b;
            let (x, y) = (left + cx.env.width(role, &text[..a]), left + cx.env.width(role, &text[..b]));
            let (top, bottom) = cx.env.letters(role, r);
            let mark = intersect(intersect(old, [x, top, y, bottom]), r);
            if !is_empty(mark) {
                cx.target.set_clip(mark);
                cx.target.fill(mark, back);
                cx.text(role, text, r, align, over);
            }
        }
        cx.target.set_clip(old);
    }

    fn paint_headers(&self, cx: &mut Paint<'_>, p: &Places) {
        if is_empty(cx.target.clip()) {
            return;
        }
        let base = cx.state.only(State::ACTIVE.with(State::DISABLED).with(State::NESTED));
        let ring = self.active().filter(|_| cx.state.has(State::FOCUSED) && self.chip.is_none());
        let (role, pads, above_bar) = (cx.env.style.header_text(), pads(cx.env), p.head[2] < p.body[2]);
        self.in_zones(cx, p, &[(p.head[1], p.head[3])], |cx, s, ends| {
            let place = match ends {
                [true, true] if !above_bar => Place::of(0, 1),
                [true, _] => Place::of(0, 3),
                [_, true] if !above_bar => Place::Last,
                _ => Place::of(1, 3),
            };
            let (part, column) = (Common::GridHeader(place), &self.columns[s.column]);
            let held = self.sorting != Sorting::None && column.sortable && self.pressed.is_some_and(|p| p.0 == s.column);
            let st = base.when(held, State::PUSHED).when(ring == Some(Cell { row: None, column: s.column }), State::FOCUSED);
            cx.common(part, [s.from, p.head[1], s.to, p.head[3]], st);
            if ends[0] {
                self.paint_box(cx, p, s, None, p.head, false);
            }
            let (a, b) = inside(pads, p.lead, s, ends);
            let mut b = self.paint_mark(cx, s.column, [s.from, p.head[1], s.to, p.head[3]], b, part, st);
            if let Some(at) = self.sorts.iter().position(|o| o.column == s.column) {
                let q = [s.from, p.head[1], s.to, p.head[3]];
                let side = cx.size(Size::Icon).min(q[3] - q[1] - cx.px(2));
                let mark = if self.sorts[at].ascending { Icon::Up } else { Icon::Chevron };
                let (dx, dy) = cx.env.label_shift(Part::Common(part), q, st);
                let color = cx.label(part, st);
                draw_icon(cx.target, mark, [b - side + dx, q[1] + dy, b + dx, q[3] + dy], side, color, false);
                b -= side + cx.px(2);
                if self.sorts.len() > 1 {
                    // which one it is
                    let number = alloc::format!("{}", at + 1);
                    let wide = cx.env.width(role, &*number);
                    cx.label_text(role, part, st, &*number, [b - wide, q[1], b, q[3]], Align::End);
                    b -= wide + cx.px(2);
                }
            }
            cx.label_text(role, part, st, &*column.title, [a, p.head[1], b, p.head[3]], column.aligned());
        });
    }

    /// Lines of a column and one more, for the row itself. The first line is of the columns that group, and the second of the header.
    fn index_of(&self, row: Option<usize>, column: Option<usize>) -> usize {
        row.map_or(1, |r| r + 2).saturating_mul(self.columns.len() + 1).saturating_add(column.map_or(0, |c| c + 1))
    }

    /// The row of an item, `None` for the header, and its column when it is a cell; not of the columns that group.
    fn named_by(&self, index: usize) -> Option<(Option<usize>, Option<usize>)> {
        let (line, column) = (index / (self.columns.len() + 1), index % (self.columns.len() + 1));
        (1..=self.lines_count() + 1).contains(&line).then(|| (line.checked_sub(2), column.checked_sub(1)))
    }

    fn told(&self, env: &Env, row: usize, column: usize) -> String {
        match self.value(row, column) {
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
fn inside((gap, end): (i32, i32), lead: i32, s: Span, ends: [bool; 2]) -> (i32, i32) {
    (s.from + if ends[0] { end + lead } else { gap }, s.to - if ends[1] { end } else { gap })
}

impl Widget for Grid {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * border(cx.env, self.framed);
        // with groups as high as without: it does not shrink when they close
        let rows = self.lines_count().max(self.rows());
        let wide: i32 = self.least_widths(cx.env).iter().sum();
        let fields: Vec<NodeId> = cx.kids().collect();
        let one = fields.into_iter().map(|f| cx.child(f, (UNBOUNDED, UNBOUNDED)).1).max();
        self.fields_high.set(one.map_or(0, |h| h + 2 * cx.px(4)));
        let high = self.panel_height(cx.env) + self.foot_height(cx.env) + self.fields_high.get() + Grid::header_height(cx.env) + cx.env.row(Size::TableRow, TextRole::Body) * rows.clamp(1, self.visible) as i32 + edge + 2 * row_pad(cx.env, self.framed);
        let bar = cx.size(Size::ScrollBar);
        let wide = wide + edge + if rows > self.visible { bar } else { 0 };
        let high = high + if wide > max.0 { bar } else { 0 };
        // it takes the room there is for the columns that share it
        let fills = max.0 < UNBOUNDED && self.columns.iter().enumerate().any(|(i, c)| c.fill > 0 && !self.is_hidden(i));
        (if fills { max.0 } else { wide.min(max.0) }, high.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        if self.fields.is_empty() {
            return;
        }
        let p = self.places(cx.env, r);
        let (gap, mut away) = (cx.env.px(4), r[2] + cx.env.px(64));
        let kids: Vec<NodeId> = cx.kids().collect();
        self.field_ids.replace(kids.clone());
        for (id, column) in kids.into_iter().zip(&self.fields) {
            let Some((zone, s)) = p.spans().find(|(_, s)| s.column == *column) else { continue };
            let (from, to) = ((s.from + gap).max(zone[0]), (s.to - gap).min(zone[2]));
            // one that is scrolled away is beside the grid, where Tab still finds it
            let (from, to) = if to - from >= cx.env.px(16) { (from, to) } else { (away, away + s.to - s.from) };
            away = away.max(to + 1);
            cx.place(id, [from, p.filters[1] + gap, to, p.filters[3] - gap]);
        }
    }

    fn children_order(&self) -> Option<Vec<NodeId>> {
        // the fields go along with their columns
        if self.order_of_columns.is_empty() || self.fields.is_empty() {
            return None;
        }
        let order = self.seen_order();
        let mut all: Vec<(NodeId, usize)> = self.field_ids.borrow().iter().copied().zip(self.fields.iter().copied()).collect();
        all.sort_by_key(|(_, column)| order.iter().position(|c| c == column).unwrap_or(usize::MAX));
        Some(all.into_iter().map(|(id, _)| id).collect())
    }

    fn clips(&self) -> bool {
        !self.fields.is_empty()
    }

    fn has_work(&self) -> bool {
        self.work.is_some() || self.gathers() || self.copies.is_some()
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
        let inner = self.paint_around(cx);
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
        if let Some(used) = self.panel_event(cx, &p, event) {
            return used;
        }
        if !matches!(event, Event::Key(..)) && self.drag.is_none() {
            if let Some(used) = self.down.event(cx.env, p.body, rows.content(), event) {
                // a wheel at the limit moves nothing
                if used && self.covers() {
                    self.jump(cx, &p);
                } else if used {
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
            Event::Layer(action) => {
                self.list_event(cx, action);
                true
            }
            Event::Down { x, y, .. } if self.listing.is_some() => {
                // a press beside it closes it; one on the mark of another column opens that
                let (open, other) = (self.open_list(), self.mark_at(cx.env, &p, x, y));
                cx.no_ink();
                self.close_list(cx);
                if let Some(column) = other.filter(|c| Some(*c) != open) {
                    self.go(cx, Cell { row: None, column }, false);
                    self.show_list(cx, column);
                }
                true
            }
            Event::Down { x, y, count, button: Button::Main, mods } => {
                self.down(cx, x, y, count, mods);
                true
            }
            Event::Move { x, y } => {
                if self.sweep.is_some() {
                    self.sweep = Some((x, y));
                    self.sweep(cx);
                    return true;
                }
                if let Some(drag) = self.drag {
                    self.drag(cx, drag, x);
                    return true;
                }
                self.over_edge = self.edge_at(cx.env, &p, x, y).is_some();
                let over = if rows.glides() { None } else { rows.at(x, y) };
                hover(cx, &rows, &mut self.hot, over, false, true);
                true
            }
            Event::Up { x, y, .. } => {
                (self.drag, self.grip, self.sweep) = (None, None, None);
                if let Some((column, mods)) = self.pressed.take() {
                    cx.redraw_in(p.head);
                    if contains(p.head, x, y) && p.column_at(x) == Some(column) {
                        self.sort_by(cx, column, mods);
                    }
                }
                true
            }
            Event::Leave => {
                self.over_edge = false;
                hover(cx, &rows, &mut self.hot, None, false, true);
                true
            }
            Event::Focus(on) => {
                self.focused = on;
                if on && self.active().is_none() {
                    self.active = p.order().first().map(|c| Cell { row: (rows.count > 0).then_some(0), column: *c });
                }
                cx.redraw();
                false
            }
            Event::Key(key, mods) => self.key(cx, key, mods),
            Event::Item(i) if self.all_index() == Some(i) => {
                self.press_all(cx);
                true
            }
            Event::Item(i) => {
                if let Some((level, mark)) = self.chip_by(i) {
                    self.go_to_chip(cx, Some(level));
                    if mark { self.take_out(cx, level) } else { self.turn_group(cx, level) }
                    return true;
                }
                if let Some(column) = self.mark_by(i) {
                    let open = self.open_list() == Some(column);
                    self.close_list(cx);
                    self.go(cx, Cell { row: None, column }, false);
                    if !open {
                        self.show_list(cx, column);
                    }
                    return true;
                }
                let Some((row, column)) = self.named_by(i) else { return false };
                let Some(column) = column.or(self.active().map(|c| c.column)).or(p.order().first().copied()) else { return false };
                self.go(cx, Cell { row, column }, true);
                self.press_cell(cx, Cell { row, column }, None, (i32::MIN / 2, 0), Mods::default());
                self.sweep = None;
                if row.is_none() {
                    self.sort_by(cx, column, Mods::default());
                } else if let Some((level, at)) = row.and_then(|line| self.group_at(line)) {
                    self.toggle(cx, level, at);
                }
                true
            }
            Event::Tick => {
                self.work(cx);
                self.work_on_list(cx);
                self.copy_on(cx);
                // the pointer is held out of the rows
                self.sweep(cx);
                self.scroll_columns(cx);
                true
            }
            // a field that got the focus, or its caret
            Event::Reveal(r) => {
                if let Some(column) = (0..self.fields.len()).find(|i| cx.child_rect(*i).is_some_and(|c| r[0] >= c[0] && r[0] <= c[2])).map(|i| self.fields[i]) {
                    self.bring(cx.env, cx.rect, Cell { row: None, column });
                    self.went(cx, &p, bars);
                }
                false
            }
            Event::Access(Some(i), what @ (AccessAction::Expand | AccessAction::Collapse)) => {
                if let Some(column) = self.mark_by(i) {
                    match (what == AccessAction::Expand, self.open_list() == Some(column)) {
                        (true, false) => {
                            self.close_list(cx);
                            self.go(cx, Cell { row: None, column }, false);
                            self.show_list(cx, column);
                        }
                        (false, true) => self.close_list(cx),
                        _ => {}
                    }
                    return true;
                }
                let Some((line, (level, at))) = self.named_by(i).and_then(|n| n.0).and_then(|line| Some((line, self.group_at(line)?))) else { return false };
                if self.tree.as_ref().is_some_and(|t| t.is_open(level, at) != (what == AccessAction::Expand)) {
                    let column = self.active().map(|c| c.column).or(p.order().first().copied()).unwrap_or(0);
                    self.go(cx, Cell { row: Some(line), column }, true);
                    self.toggle(cx, level, at);
                }
                true
            }
            Event::Access(Some(i), what @ (AccessAction::Focus | AccessAction::Reveal)) => {
                if let Some((level, mark)) = self.chip_by(i) {
                    if what == AccessAction::Focus {
                        if mark { self.go_to_mark(cx, level) } else { self.go_to_chip(cx, Some(level)) }
                    }
                    return true;
                }
                // the keyboard has no place on the mark but its header
                if let Some(column) = self.mark_by(i) {
                    self.go(cx, Cell { row: None, column }, false);
                    return true;
                }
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
        a.active_item = match self.chip_item() {
            Some(item) => Some(item),
            // the line of a group is one thing
            None => self.active().map(|c| {
                let group = c.row.is_some_and(|line| self.group_at(line).is_some());
                self.index_of(c.row, (!group).then_some(c.column))
            }),
        };
        a.multiselect = self.selecting != Selecting::Row;
        a.cell = Some((self.lines_count() as u32 + u32::from(!self.totals.is_empty()), (0..self.columns.len()).filter(|i| !self.is_hidden(*i)).count() as u32));
        a
    }

    fn access_in(&self, env: &Env) -> Access {
        let mut a = self.access();
        if self.loading.is_some() {
            a.description.clone_from(&env.words.loading);
        }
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
        let mut out = self.panel_items(env, p.panel);
        let depth = self.tree.as_ref().map(|t| t.by.len() as u32 + 1);
        let filtered = &env.words.filtered.clone();
        let all = self.all_item(env, &p);
        let marks: Vec<AccessItem> = cells.iter().filter_map(|(_, s)| self.mark_item(env, &p, s.column)).collect();
        let line = |out: &mut Vec<AccessItem>, row: Option<usize>, q: Rect, name: &dyn Fn(usize) -> String| {
            if is_empty(q) {
                return;
            }
            let texts: Vec<String> = cells.iter().map(|(_, s)| name(s.column)).collect();
            let told: Vec<&str> = texts.iter().map(|t| &**t).filter(|t| !t.trim().is_empty()).collect();
            let mut access = Access::new(Role::Row, &told.join(", "));
            if let Some(row) = row {
                access.selected = Some(self.is_marked(row));
                access.position = Some((row as u32 + 1, self.lines_count() as u32));
                access.level = depth;
            }
            out.push(AccessItem { index: self.index_of(row, None), rect: q, depth: 0, access });
            for ((at, s), text) in cells.iter().zip(&texts) {
                let mut access = Access::new(if row.is_none() { Role::ColumnHeader } else { Role::Cell }, text);
                access.cell = Some((row.map_or(0, |r| r as u32 + 1), *at as u32 + 1));
                if row.is_none() {
                    access.sorted = self.sorts.iter().find(|o| o.column == s.column).map(|o| o.ascending);
                    if self.value_filter(s.column).is_some() {
                        access.description.clone_from(filtered);
                    }
                }
                out.push(AccessItem { index: self.index_of(row, Some(s.column)), rect: [s.from, q[1], s.to, q[3]], depth: 1, access });
                if row.is_none() && out.last().is_some_and(|l| l.access.cell == Some((0, 1))) {
                    out.extend(all.clone());
                }
                if let Some(line) = row.filter(|_| self.selecting == Selecting::Cells)
                    && let Some(cell) = out.last_mut()
                {
                    cell.access.selected = Some(self.is_cell_marked(line, *at));
                }
                // the mark in the header is a button of its own, for a press on the header sorts
                if row.is_none() && self.mark_index(s.column).is_some() {
                    out.extend(marks.iter().find(|m| Some(m.index) == self.mark_index(s.column)).cloned());
                }
            }
        };
        if !self.columns.is_empty() {
            line(&mut out, None, p.head, &|c| self.columns[c].title.clone());
        }
        for row in rows.shown() {
            let q = intersect(rows.rect(row), view);
            match self.group_at(row) {
                Some(group) => self.group_items(env, &p, row, group, q, &cells, &mut out),
                None => line(&mut out, Some(row), q, &|c| self.told(env, row, c)),
            }
        }
        self.foot_items(env, &p, &cells, &mut out);
        out
    }
}
