// SPDX-License-Identifier: MPL-2.0

//! Choosing among the values of a column: the mark in its header, the list that opens from it, and the filter that comes of it.

use alloc::boxed::Box;

use uui_inputs::SearchField;
use uui_overlays::{ButtonRole, DialogButton};

use super::*;
use crate::filter::Test;
use crate::value_list::{Choices, Entry, LEAVE, LINES, Looked, Shared, TAKE, Ticks, ValueDialog, Values};

/// The list that is open.
pub(super) struct Listing {
    column: usize,
    shared: Shared,
    work: Option<Arranger>,
    piece: Pace,
    found: Option<Found>,
}

/// The values: each is a group of the rows that pass the other filters.
struct Found {
    order: Option<Rc<Vec<u32>>>,
    shown: Option<Vec<u32>>,
    groups: Groups,
    /// The values of the groups that go with another one, which is of nothing too: an empty text.
    twin: Option<(usize, usize)>,
}

impl Found {
    fn row(&self, value: usize) -> usize {
        let at = self.groups.span(0, value).start;
        match (&self.shown, &self.order) {
            (Some(all), _) => all[at] as usize,
            (None, Some(all)) => (all[at] & ROW) as usize,
            (None, None) => at,
        }
    }
    /// Each value once.
    fn values(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.groups.count(0)).filter(|v| self.twin.is_none_or(|t| t.1 != *v))
    }
    fn rows(&self, value: usize) -> usize {
        let more = self.twin.filter(|t| t.0 == value).map_or(0, |t| self.groups.span(0, t.1).len());
        self.groups.span(0, value).len() + more
    }
}

fn is_blank(value: &CellValue<'_>) -> bool {
    matches!(value, CellValue::Empty | CellValue::Pending) || matches!(value, CellValue::Text(t) if t.is_empty())
}

impl Grid {
    /// With a mark in the header of each column that can be filtered, which opens the values the column has for the user to choose some.
    /// Alt+Down on the header does the same.
    pub fn value_lists(mut self, on: bool) -> Grid {
        self.lists = on;
        self
    }

    /// What was chosen in the list of values of a column; it goes together with the other filters.
    pub fn value_filter(&self, column: usize) -> Option<&Filter> {
        self.by_list.iter().find(|f| f.0 == column).map(|f| &f.1)
    }

    /// The same, from the app. When the list opens, the values that pass are the ones ticked.
    pub fn set_value_filter(&mut self, column: usize, filter: Option<Filter>) {
        if self.value_filter(column) != filter.as_ref() {
            self.by_list.retain(|f| f.0 != column);
            self.by_list.extend(filter.map(|f| (column, f)));
            self.summed = false;
            self.arrange_rows(true);
        }
    }

    /// The column whose values are open.
    pub fn open_list(&self) -> Option<usize> {
        self.listing.as_ref().map(|l| l.column)
    }

    pub(super) fn lists(&self, column: usize) -> bool {
        self.lists && self.columns.get(column).is_some_and(|c| c.filterable)
    }

    /// The room of the mark at the end of a header.
    pub(super) fn mark_width(&self, env: &Env, column: usize) -> i32 {
        if self.lists(column) { env.size(Size::Icon) + env.px(2) } else { 0 }
    }

    /// The column whose mark is at a point; a press a little beside it is on it too.
    pub(super) fn mark_at(&self, env: &Env, p: &Places, x: i32, y: i32) -> Option<usize> {
        if !contains(p.head, x, y) {
            return None;
        }
        let order = p.order();
        let (zone, s) = p.spans().find(|(zone, s)| x >= s.from.max(zone[0]) && x < s.to.min(zone[2]))?;
        let ends = [order.first() == Some(&s.column), order.last() == Some(&s.column)];
        let end = inside(pads(env), p.lead, s, ends).1.min(zone[2]);
        (self.lists(s.column) && x >= end - self.mark_width(env, s.column) - env.px(3)).then_some(s.column)
    }

    /// The number of the mark for assistive technology: that of a column in the strip of those that group, where it is not then.
    pub(super) fn mark_index(&self, column: usize) -> Option<usize> {
        (self.lists(column) && self.groups.iter().all(|g| g.column != column)).then_some(column + 1)
    }

    pub(super) fn mark_by(&self, index: usize) -> Option<usize> {
        index.checked_sub(1).filter(|c| self.mark_index(*c).is_some() && !self.is_hidden(*c))
    }

    pub(super) fn mark_item(&self, env: &Env, p: &Places, column: usize) -> Option<AccessItem> {
        let index = self.mark_index(column)?;
        let seen = self.seen(env, p, Cell { row: None, column });
        let name = alloc::format!("{} {}", env.words.values_of, self.columns[column].title);
        let access = Access { popup: Some(Popup::Dialog), expanded: Some(self.open_list() == Some(column)), ..Access::new(Role::Button, &name) };
        let wide = self.mark_width(env, column) + pads(env).0;
        Some(AccessItem { index, rect: [(seen[2] - wide).max(seen[0]), seen[1], seen[2], seen[3]], depth: 2, access })
    }

    /// Opens the values of a column under its header.
    pub(super) fn show_list(&mut self, cx: &mut EventCx<'_>, column: usize) {
        if !self.lists(column) {
            return;
        }
        self.bring(cx.env, cx.rect, Cell { row: None, column });
        let p = self.places(cx.env, cx.rect);
        let head = self.seen(cx.env, &p, Cell { row: None, column });
        let shared: Shared = Rc::new(core::cell::RefCell::new(Choices { loading: true, ..Choices::default() }));
        self.listing = Some(Listing { column, shared: shared.clone(), work: None, piece: Pace::default(), found: None });
        self.blank.clone_from(&cx.env.words.blank);
        self.gather();
        let title = self.columns[column].title.clone();
        let words = &cx.env.words;
        let name = alloc::format!("{} {title}", words.values_of);
        let inside: Vec<Box<dyn Widget>> = alloc::vec![
            Box::new(Looked(SearchField::new(&words.search), shared.clone())),
            Box::new(Values::new(&title, shared)),
            Box::new(DialogButton::new(TAKE, &words.accept, ButtonRole::Affirmative)),
            Box::new(DialogButton::new(LEAVE, &words.cancel, ButtonRole::Cancel)),
        ];
        cx.open_all(ValueDialog(name), inside, ValueDialog::layer(head));
        if self.listing.as_ref().is_some_and(|l| l.work.is_some()) {
            cx.wake_at(cx.env.clock);
        }
        cx.redraw();
    }

    pub(super) fn close_list(&mut self, cx: &mut EventCx<'_>) {
        if self.listing.take().is_some() {
            cx.close_owned();
            cx.redraw();
        }
    }

    /// Starts to look for the values, among the rows that pass all but what was chosen in this list.
    pub(super) fn gather(&mut self) {
        let Some(column) = self.open_list() else { return };
        if column >= self.columns.len() {
            return self.listing = None;
        }
        let filter = if self.by_app { Ready::Pass } else { self.ready(Some(column)) };
        let by = [Sort { column, ascending: true }];
        let kept = self.order.clone().filter(|_| !self.stale && self.order_of == by);
        let rows = self.source.rows().min(MOST);
        let sorts = if kept.is_some() { &[][..] } else { &by };
        let work = Arranger::new(rows, sorts, kept.map(|o| (o, self.alike)), filter).grouping(&by);
        let Some(listing) = &mut self.listing else { return };
        (listing.work, listing.found, listing.piece) = (Some(work), None, Pace::default());
        listing.shared.borrow_mut().loading = true;
        if rows <= AT_ONCE {
            self.go_on_gathering(usize::MAX);
        }
    }

    /// Some of the work; true when that was the end of it.
    fn go_on_gathering(&mut self, rows: usize) -> bool {
        let Some(mut listing) = self.listing.take() else { return false };
        let Some(mut work) = listing.work.take() else {
            self.listing = Some(listing);
            return false;
        };
        let done = work.step(&Data { source: &*self.source, columns: &self.columns, formats: &self.formats }, rows);
        if !done {
            listing.work = Some(work);
        } else if !work.failed {
            let made = work.done();
            listing.found = made.groups.map(|groups| Found { order: made.order, shown: made.shown, groups, twin: None });
            self.tick_values(&mut listing);
        }
        if done {
            self.fill(&mut listing);
        }
        self.listing = Some(listing);
        done
    }

    pub(super) fn gathers(&self) -> bool {
        self.listing.as_ref().is_some_and(|l| l.work.is_some())
    }

    pub(super) fn work_on_list(&mut self, cx: &mut EventCx<'_>) {
        if !self.gathers() || self.work.is_some() {
            return;
        }
        let now = cx.env.clock;
        let rows = self.listing.as_mut().map_or(0, |l| l.piece.next(now));
        if self.go_on_gathering(rows) {
            cx.tell_owned(Event::Tick);
        } else {
            cx.wake_at(now);
        }
    }

    /// Which values are ticked at first: those that pass what was chosen before.
    fn tick_values(&self, listing: &mut Listing) {
        let Some(found) = &mut listing.found else { return };
        let column = listing.column;
        let value = |f: &Found, v: usize| self.ask(f.row(v), column);
        let empty = CellValue::from("");
        let own = self.columns[column].compares();
        let text = found.groups.find(1, false, |_, at| {
            let row = match (&found.shown, &found.order) {
                (Some(all), _) => all[at] as usize,
                (None, Some(all)) => (all[at] & ROW) as usize,
                (None, None) => at,
            };
            in_column(own, &self.ask(row, column), &empty)
        });
        // nothing comes before all the others
        found.twin = text.map(|t| (0, t.1)).filter(|t| t.1 > 0 && is_blank(&value(found, 0)) && is_blank(&value(found, t.1)));
        let ticks = match self.value_filter(column).map(Ready::new) {
            None => Ticks::all(),
            Some(ready) => {
                let data = Data { source: &*self.source, columns: &self.columns, formats: &self.formats };
                let takes = |v: usize| ready.takes(&data, found.row(v));
                // those that are fewer are kept
                let on = found.values().filter(|v| takes(*v)).count() * 2 > found.groups.count(0);
                Ticks { on, turned: found.values().filter(|v| takes(*v) != on).map(|v| v as u32).collect() }
            }
        };
        listing.shared.borrow_mut().ticks = ticks;
    }

    fn label_of(&self, blank: &str, column: usize, value: &CellValue<'_>) -> String {
        let text = self.columns[column].text(&self.formats, value);
        if text.trim().is_empty() { blank.into() } else { text }
    }

    /// The lines of the list: the values with what is typed in them, and the first of them with their words.
    fn fill(&self, listing: &mut Listing) {
        let mut shared = listing.shared.borrow_mut();
        let shared = &mut *shared;
        shared.loading = false;
        shared.entries.clear();
        shared.count = 0;
        let Some(found) = &listing.found else { return };
        let needle = Needle::new(&shared.text);
        shared.found = (!needle.is_empty()).then(Ticks::all);
        for v in found.values() {
            // without a search only those with a line are read
            if needle.is_empty() && shared.entries.len() == LINES {
                shared.count = found.values().count();
                break;
            }
            let label = self.label_of(&self.blank, listing.column, &self.ask(found.row(v), listing.column));
            if needle.is_empty() || needle.find(&label, 0).is_some() {
                shared.count += 1;
                if shared.entries.len() < LINES {
                    shared.entries.push(Entry { value: v as u32, label, count: self.formats.number(found.rows(v) as i64, 0, None, true) });
                }
            }
        }
    }

    /// What a layer that this grid opened tells.
    pub(super) fn list_event(&mut self, cx: &mut EventCx<'_>, action: Action) {
        let Some(mut listing) = self.listing.take() else { return };
        match action {
            // something was typed
            Action::Edit => {
                if listing.found.is_some() {
                    self.fill(&mut listing);
                    cx.tell_owned(Event::Tick);
                }
                self.listing = Some(listing);
                return;
            }
            Action::Command(TAKE) => {
                if let Some(found) = &listing.found {
                    let filter = self.chosen(&listing, found);
                    if self.value_filter(listing.column) != filter.as_ref() {
                        self.set_value_filter(listing.column, filter);
                        self.arranged(cx);
                    }
                }
            }
            Action::Command(_) | Action::Dismiss => {}
            _ => {
                self.listing = Some(listing);
                return;
            }
        }
        cx.redraw();
    }

    /// The filter of what is ticked: these values, or all but those, whichever are fewer. Values that come later pass the second one.
    fn chosen(&self, listing: &Listing, found: &Found) -> Option<Filter> {
        let shared = listing.shared.borrow();
        let column = listing.column;
        let needle = Needle::new(&shared.text);
        let ticks = shared.now();
        if needle.is_empty() && ticks.on && ticks.turned.is_empty() {
            return None;
        }
        let takes = |v: usize| ticks.has(v as u32) && (needle.is_empty() || needle.find(&self.label_of(&self.blank, column, &self.ask(found.row(v), column)), 0).is_some());
        let (yes, no): (Vec<usize>, Vec<usize>) = found.values().partition(|v| takes(*v));
        if no.is_empty() {
            return None;
        }
        let but = no.len() < yes.len();
        let (mut values, mut blank) = (Vec::new(), false);
        for v in if but { no } else { yes } {
            let value = self.ask(found.row(v), column);
            if is_blank(&value) { blank = true } else { values.push(value.into_owned()) }
        }
        let some = Filter::Column(column, Test::OneOf(values));
        let filter = if blank { Filter::Any(alloc::vec![some, Filter::Column(column, Test::Blank)]) } else { some };
        Some(if but { filter.not() } else { filter })
    }

    /// All the filters, but for what was chosen in the list of a column.
    pub(super) fn ready(&self, but: Option<usize>) -> Ready {
        let lists = self.by_list.iter().filter(|f| Some(f.0) != but);
        let of_user = self.by_column.iter().chain(lists).filter(|_| self.filtering).map(|f| &f.1);
        let all = self.filter.iter().chain(of_user).map(Ready::new);
        all.fold(Ready::search(&self.columns, &self.search), Ready::and)
    }

    /// The mark of a column in its header, before `b`; tells where the rest ends.
    pub(super) fn paint_mark(&self, cx: &mut Paint<'_>, column: usize, q: Rect, b: i32, part: Common, st: State) -> i32 {
        if !self.lists(column) {
            return b;
        }
        let side = cx.size(Size::Icon).min(q[3] - q[1] - cx.px(2));
        let (dx, dy) = cx.env.label_shift(Part::Common(part), q, st);
        let on = self.value_filter(column).is_some();
        let ink = if on { cx.color(ColorRole::Accent) } else { cx.color(ColorRole::TextDim) };
        let ink = if self.open_list() == Some(column) && !on { cx.label(part, st) } else { ink };
        draw_icon(cx.target, Icon::Filter, [b - side + dx, q[1] + dy, b + dx, q[3] + dy], side, ink, on);
        b - self.mark_width(cx.env, column)
    }
}

/// How many rows each piece of work has: it should take one or two pictures of the display, for the rest of the window to answer.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pace(usize, Option<u32>);

impl Default for Pace {
    fn default() -> Pace {
        Pace(PIECE, None)
    }
}

impl Pace {
    pub fn next(&mut self, now: u32) -> usize {
        let rows = match self.1.map(|last| now.wrapping_sub(last)) {
            Some(took) if took <= 20 => self.0.saturating_mul(2).min(1 << 22),
            Some(took) if took > 50 => (self.0 / 2).max(PIECE / 4),
            _ => self.0,
        };
        *self = Pace(rows, Some(now));
        rows
    }
}
