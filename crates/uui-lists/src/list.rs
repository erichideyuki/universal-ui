// SPDX-License-Identifier: MPL-2.0

//! A list of rows with an optional icon and up to three lines.

use alloc::collections::BTreeSet;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::items::{Rows, Typed};
use uui_controls::{ListItem, draw_avatar, draw_icon};
use uui_core::shape::{inset, intersect, is_empty};
use uui_core::*;

use crate::carry::{Carry, MovedRows, carries, is_away, line, paint_line, place, pull, said};
use crate::rows::{frame_clips, Mark, Selection, SelectionMode, border, changed, dim, highlight, hover, is_clear, marks, paint_frame, redraw_row, row_pad, row_state, scrolled, target};

/// A virtualized list. Emits `Select(i)` when the selection changes (read all
/// of it with [`List::selection`]) and `Click` when a row is activated by
/// Enter or a double click.
///
/// Rows may have a picture that the app draws ([`List::pictures`]), and the user may carry them to another place
/// ([`List::movable`]).
#[derive(Clone, Debug)]
pub struct List {
    items: Vec<ListItem>,
    /// Lines of the tallest row, 1 to 3: every row has its height.
    lines: i32,
    /// Whether some row has words over its text, and how many of the lines under it some have. Asked at each step of the
    /// wheel: to look at all the items then took a third of its time with 500 of them.
    notes: (i32, i32),
    /// Some row has a button.
    buttons: bool,
    /// Some row has an icon, so every label leaves room for one.
    icons: bool,
    selection: Selection,
    active: Option<usize>,
    hot: Option<usize>,
    bar: ScrollBar,
    typed: Typed,
    visible: usize,
    framed: bool,
    separators: bool,
    segmented: bool,
    /// Some row has the initials of someone.
    people: bool,
    mark: Option<(RowMark, bool)>,
    /// The keyboard is on the button of this row.
    action: Option<usize>,
    /// The button of this row went down.
    pressed: Option<usize>,
    /// The pointer is over the button of this row.
    over: Option<usize>,
    name: String,
    pictures: Option<Pictures>,
    /// How many times the app changed it.
    changes: i32,
    /// The last changes that were only of a picture: the number of each and its row.
    redrawn: Vec<(i32, usize)>,
    /// The rows are on their way: where a picture is seen is known only in a paint and in an event.
    glides: Cell<bool>,
    movable: bool,
    held: Held,
    moved: Option<MovedRows>,
    /// Where they went, for a screen reader.
    said: String,
}

/// Draws the picture of a row of a [`List`]. A closure is one.
pub trait RowPicture {
    /// Paints the picture of row `row` in `r`, where it is cut, over the colour of the row; from right to left it is not turned over. It is
    /// asked only for rows in view, and again whenever the row looks different, as under the pointer: one that takes long to
    /// draw is worth keeping as an image.
    ///
    /// The row is the place it has now. After [`Action::Moved`] the app moves what it keeps too, with [`MovedRows::apply`].
    fn paint(&self, cx: &mut Paint<'_>, row: usize, r: Rect);
}

impl<F: Fn(&mut Paint<'_>, usize, Rect)> RowPicture for F {
    fn paint(&self, cx: &mut Paint<'_>, row: usize, r: Rect) {
        self(cx, row, r);
    }
}

#[derive(Clone)]
struct Pictures {
    painter: Rc<dyn RowPicture>,
    /// In logical pixels.
    size: (i32, i32),
    /// The text is below them.
    over: bool,
}

impl core::fmt::Debug for Pictures {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Pictures {{ size: {:?}, over: {} }}", self.size, self.over)
    }
}

/// Space over and under a picture, in logical pixels.
const PICTURE_PAD: i32 = 4;
/// Pictures told as changed one by one between two paints; with more of them all is painted.
const REDRAWN: usize = 8;

/// A press on a row that may be carried.
#[derive(Clone, Debug, Default)]
struct Held {
    carry: Carry,
    row: usize,
    /// The press was on a chosen row: it chooses when it goes up without having carried.
    later: Option<Mods>,
    /// What is carried.
    rows: Vec<usize>,
    /// The row it goes before, when that is another place.
    to: Option<usize>,
}

/// What shows that a row is chosen, besides its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowMark {
    /// A check box, for any number of rows. A press adds a row or takes it out.
    Check,
    /// A radio button, for one.
    Radio,
    /// A switch, for settings that are on or off.
    Switch,
}

/// Width a list asks for when nothing limits it, in logical pixels (our choice).
const WIDTH: i32 = 240;

/// Whether the theme has soft rows for the lists with more than one line: one that knows the forms of a row has those.
fn own_rows(env: &Env) -> bool {
    let formed = Common::FormedRow(RowForm { place: Place::Middle, segmented: false });
    env.style.draws(Common::GridRow) && !env.style.draws(formed)
}

impl List {
    /// A single-selection list.
    pub fn new<T: Into<ListItem>>(items: impl IntoIterator<Item = T>) -> List {
        let mut list = List {
            items: Vec::new(),
            lines: 1,
            notes: (0, 0),
            buttons: false,
            icons: false,
            selection: Selection::default(),
            active: None,
            hot: None,
            bar: ScrollBar::default(),
            typed: Typed::default(),
            visible: 8,
            framed: true,
            separators: false,
            segmented: false,
            people: false,
            mark: None,
            action: None,
            pressed: None,
            over: None,
            name: String::new(),
            pictures: None,
            changes: 0,
            redrawn: Vec::new(),
            glides: Cell::new(false),
            movable: false,
            held: Held::default(),
            moved: None,
            said: String::new(),
        };
        list.set_items(items);
        list
    }

    /// Accessible name.
    pub fn named(mut self, name: &str) -> List {
        self.name = name.into();
        self
    }

    /// Single or multiple selection.
    pub fn mode(mut self, mode: SelectionMode) -> List {
        self.selection.mode = mode;
        self
    }

    /// Selects a row from the start.
    pub fn selected(mut self, i: usize) -> List {
        self.select(&[i]);
        self
    }

    /// Rows in the height it asks for (8 by default).
    pub fn visible_rows(mut self, rows: usize) -> List {
        self.visible = rows.max(1);
        self
    }

    /// Without the border around the rows and without a background: what is
    /// behind shows.
    pub fn frameless(mut self) -> List {
        self.framed = false;
        self
    }

    /// A line between the rows, from the start of the text. It is left out
    /// beside a selected row and beside the one under the pointer.
    pub fn separators(mut self) -> List {
        self.separators = true;
        self
    }

    /// Each row on a surface of its own, with a space between them, over what is behind the list. A theme without such surfaces
    /// has lines between the rows.
    pub fn segmented(mut self) -> List {
        (self.segmented, self.framed) = (true, false);
        self
    }

    /// A mark before what is in each row, or after it with `at_end`, that shows whether it is chosen. A check box and a switch take
    /// any number of rows.
    pub fn marks(mut self, mark: RowMark, at_end: bool) -> List {
        self.mark = Some((mark, at_end));
        self.selection.mode = if mark == RowMark::Radio { SelectionMode::Single } else { SelectionMode::Multiple };
        self
    }

    /// A picture of this size, in logical pixels, before the text of each row and in the place of its icon.
    ///
    /// ```
    /// use uui_core::{Paint, Rect};
    /// use uui_lists::List;
    ///
    /// let colors = [0x3060C0, 0xC03030];
    /// List::new(["Blue", "Red"]).pictures((64, 36), move |cx: &mut Paint<'_>, row: usize, r: Rect| cx.target.fill(r, colors[row]));
    /// ```
    pub fn pictures(mut self, size: (i32, i32), painter: impl RowPicture + 'static) -> List {
        let painter: Rc<dyn RowPicture> = Rc::new(painter);
        // a list in the place of another is not taken for the same one with a picture changed
        self.changes = Rc::as_ptr(&painter).cast::<()>().addr() as i32;
        self.pictures = Some(Pictures { painter, size, over: false });
        self
    }

    /// With [`List::pictures`], the text goes below the picture, and both are in the middle.
    pub fn text_below(mut self) -> List {
        if let Some(p) = &mut self.pictures {
            p.over = true;
        }
        self
    }

    /// The picture of a row is another one: only that is painted again.
    pub fn picture_changed(&mut self, row: usize) {
        self.changes = self.changes.wrapping_add(1);
        if self.redrawn.len() == REDRAWN {
            self.redrawn.remove(0);
        }
        self.redrawn.push((self.changes, row));
    }

    /// The user may carry rows to another place, with the pointer, or with Alt and Up, Down, Home or End; the chosen ones go together, or only
    /// the one that is held where rows have [`List::marks`]. The list moves its rows and what is chosen with them, and emits
    /// [`Action::Moved`]: see [`List::moved`].
    pub fn movable(mut self) -> List {
        self.movable = true;
        self
    }

    /// The rows that the user carried last, and to where.
    pub fn moved(&self) -> Option<&MovedRows> {
        self.moved.as_ref()
    }

    /// Replaces the rows; the selection is cleared.
    pub fn set_items<T: Into<ListItem>>(&mut self, items: impl IntoIterator<Item = T>) {
        self.items = items.into_iter().map(Into::into).collect();
        self.lines = self.items.iter().map(|i| 1 + [i.overline.is_some(), i.secondary.is_some(), i.tertiary.is_some()].map(i32::from).iter().sum::<i32>()).max().unwrap_or(1);
        let has = |f: fn(&ListItem) -> bool| self.items.iter().any(f);
        self.notes = (has(|i| i.overline.is_some()).into(), i32::from(has(|i| i.secondary.is_some())) + i32::from(has(|i| i.tertiary.is_some())));
        self.buttons = has(|i| i.action.is_some());
        self.people = self.items.iter().any(|i| i.person.is_some());
        self.icons = self.items.iter().any(|i| i.icon.is_some());
        self.selection.clear();
        (self.active, self.hot, self.action, self.pressed, self.over) = (None, None, None, None, None);
        (self.held, self.moved) = (Held::default(), None);
        self.said.clear();
        self.changes = self.changes.wrapping_add(1);
        self.bar.scroll_to(0);
    }

    /// The rows.
    pub fn items(&self) -> &[ListItem] {
        &self.items
    }

    /// Selected rows.
    pub fn selection(&self) -> &BTreeSet<usize> {
        &self.selection.set
    }

    /// Replaces the selection; indexes out of range are ignored.
    pub fn select(&mut self, rows: &[usize]) {
        self.selection.set = rows.iter().copied().filter(|i| *i < self.items.len()).collect();
        if self.selection.mode == SelectionMode::Single {
            self.selection.set = self.selection.set.iter().copied().take(1).collect();
        }
        self.active = self.selection.set.iter().next().copied();
        self.selection.anchor = self.active.unwrap_or(0);
        self.changes = self.changes.wrapping_add(1);
    }

    /// The row with the focus.
    pub fn active(&self) -> Option<usize> {
        self.active
    }

    fn row(&self, env: &Env) -> i32 {
        let own = match self.lines {
            2 => env.size(Size::Row2),
            1 => env.size(Size::Row),
            _ => env.size(Size::Row3),
        };
        let (over, under) = self.notes;
        let more = over * env.line(TextRole::RowNote) + under * env.line(TextRole::RowDetail);
        // letters larger than the row was made for make it higher; a theme may have only the height of one line
        let text = if own > 0 { env.line(TextRole::Row) } else { env.row(Size::Row, TextRole::Row) };
        let text = own.max(text + more);
        let row = self.pictures.as_ref().map_or(text, |p| {
            let (pad, high) = (env.px(PICTURE_PAD), env.px(p.size.1));
            if p.over { pad + high + 2 * pad + env.line(TextRole::Row) + more } else { text.max(high + 2 * pad) }
        });
        row + self.apart(env)
    }

    /// The picture in a row filled in `q`.
    fn picture_at(&self, env: &Env, q: Rect) -> Rect {
        let Some(p) = &self.pictures else { return [0; 4] };
        let (w, h, pad) = (env.px(p.size.0), env.px(p.size.1), env.size(Size::RowPad));
        let mark = self.lead(env, q[3] - q[1]).0;
        let left = q[0] + pad + if mark > 0 { mark + env.row_parts().gap } else { 0 };
        let at = if p.over { [mid(left, q[2] - pad - self.tail(env), w), q[1] + env.px(PICTURE_PAD)] } else { [left, mid(q[1], q[3], h)] };
        [at[0], at[1], at[0] + w, at[1] + h]
    }

    /// Room of a mark at the end of the rows.
    fn tail(&self, env: &Env) -> i32 {
        if self.mark.is_some_and(|m| m.1) { self.mark_size(env).0 + env.row_parts().gap } else { 0 }
    }

    fn paint_picture(&self, cx: &mut Paint<'_>, i: usize, q: Rect, state: State) {
        let (Some(p), r) = (&self.pictures, self.picture_at(cx.env, q)) else { return };
        // most of what is painted in a row is beside it
        if is_empty(intersect(cx.target.clip(), intersect(r, q))) {
            return;
        }
        let (env, focused, inherited, clip) = (&mut *cx.env, cx.focused, cx.inherited, cx.target.clip());
        cx.target.set_clip(intersect(clip, intersect(r, q)));
        upright(cx.target, r, |target| p.painter.paint(&mut Paint { target, env, rect: r, child_rects: &[], state, focused, inherited }, i, r));
        cx.target.set_clip(clip);
    }

    fn rows(&self, env: &Env, r: Rect) -> Rows {
        Rows::new(env, &self.bar, inset(r, border(env, self.framed)), self.row(env), self.items.len(), row_pad(env, self.framed))
    }

    fn reveal(&mut self, cx: &mut EventCx<'_>, i: usize) {
        self.rows(cx.env, cx.rect).reveal(&mut self.bar, i);
        cx.reveal(self.rows(cx.env, cx.rect).rect(i));
    }

    fn mark(&self, i: usize) -> Mark {
        (self.selection.set.contains(&i), self.active == Some(i))
    }

    /// Makes a change of the selection or of the current row, and asks for the
    /// paint of the rows that look different after it.
    fn change(&mut self, cx: &mut EventCx<'_>, f: impl FnOnce(&mut List, &mut EventCx<'_>)) {
        let (before, bar, button) = (self.rows(cx.env, cx.rect), self.bar, self.action);
        let (old, clear) = (marks(&before, |i| self.mark(i)), is_clear(cx.env, before.area(), 0));
        f(self, cx);
        if !before.same_place(&self.rows(cx.env, cx.rect)) {
            self.point(cx, &before, None);
            scrolled(cx, &self.bar, &bar, &before, &mut self.hot, clear);
        }
        changed(cx, &before, &old, &self.rows(cx.env, cx.rect), |i| self.mark(i), clear);
        // the focus went from a button to its own row, or the other way
        if button != self.action {
            button.into_iter().chain(self.action).filter(|i| *i < self.items.len()).for_each(|i| self.touch(cx, i));
        }
    }

    /// The pointer is over the button of another row, or of none; `rows` are where they are seen.
    fn point(&mut self, cx: &mut EventCx<'_>, rows: &Rows, now: Option<usize>) {
        let old = core::mem::replace(&mut self.over, now);
        if old != now {
            let clear = is_clear(cx.env, rows.area(), 0);
            old.into_iter().chain(now).filter(|i| *i < rows.count).for_each(|i| redraw_row(cx, rows, i, clear));
        }
    }

    fn has_buttons(&self) -> bool {
        self.buttons
    }

    /// The row whose button is at a point.
    fn button_at(&self, env: &Env, rows: &Rows, x: i32, y: i32) -> Option<usize> {
        let i = rows.at(x, y).filter(|i| self.items[*i].enabled && self.items[*i].action.is_some())?;
        shape::contains(self.action_at(env, self.fill(env, rows.rect(i))), x, y).then_some(i)
    }

    /// What goes along with a row that is carried.
    fn with(&self, i: usize) -> Vec<usize> {
        let set = &self.selection.set;
        if self.mark.is_none() && set.contains(&i) { set.iter().copied().collect() } else { alloc::vec![i] }
    }

    /// The pointer holds rows at `y`: shows where they go, and scrolls near an edge.
    fn carry_to(&mut self, cx: &mut EventCx<'_>, y: i32) {
        let rows = self.rows(cx.env, cx.rect);
        // where they will be: nothing asks again when they stop gliding
        let rest = rows.at_rest();
        let gap = ((y - rest.rect(0)[1] + rest.height / 2).max(0) / rest.height) as usize;
        let to = Some(gap.min(rows.count)).filter(|to| MovedRows::to(&self.held.rows, *to).is_some());
        let old = core::mem::replace(&mut self.held.to, to);
        if old != to {
            old.into_iter().chain(to).for_each(|at| cx.redraw_in(self.line_at(cx.env, &rows, at)));
        }
        self.held.carry.wait(cx, pull(&self.bar, &rest, y).is_some(), None);
    }

    fn line_at(&self, env: &Env, rows: &Rows, at: usize) -> Rect {
        line(env, rows, at, highlight(env, rows.area())[0])
    }

    /// What is held is let go: where it is shown to go, or where it was.
    fn let_go(&mut self, cx: &mut EventCx<'_>, keep: bool) {
        let Held { rows, to, .. } = core::mem::take(&mut self.held);
        let Some(at) = to else { return };
        let line = self.line_at(cx.env, &self.rows(cx.env, cx.rect), at);
        cx.redraw_in(line);
        if let Some(to) = MovedRows::to(&rows, at).filter(|_| keep) {
            self.put(cx, MovedRows { rows, to }, false);
        }
    }

    /// Carries what goes with the current row, by keyboard.
    fn carry_by(&mut self, cx: &mut EventCx<'_>, key: Key) {
        let Some(i) = self.active.filter(|i| self.items[*i].enabled) else { return };
        // what the pointer holds is known by where it was
        self.let_go(cx, false);
        let rows = self.with(i);
        let to = match key {
            Key::Up => rows[0].saturating_sub(1),
            Key::Down => (rows[rows.len() - 1] + 2).min(self.items.len()),
            Key::Home => 0,
            _ => self.items.len(),
        };
        if let Some(to) = MovedRows::to(&rows, to) {
            self.put(cx, MovedRows { rows, to }, true);
        }
    }

    /// Rows are in another place, and all that is told by the number of a row with them.
    fn put(&mut self, cx: &mut EventCx<'_>, to: MovedRows, reveal: bool) {
        self.change(cx, |list, cx| {
            to.apply(&mut list.items);
            list.selection.set = list.selection.set.iter().map(|i| to.now(*i)).collect();
            list.selection.anchor = to.now(list.selection.anchor);
            (list.active, list.action) = (list.active.map(|i| to.now(i)), list.action.map(|i| to.now(i)));
            if let Some(i) = list.active.filter(|_| reveal) {
                list.reveal(cx, i);
            }
        });
        let rows = self.rows(cx.env, cx.rect);
        let (first, last) = (to.rows[0].min(to.to), to.rows[to.rows.len() - 1].max(to.to + to.rows.len() - 1));
        // the line under the row before them depends on them
        let area = [rows.view[0], rows.rect(first.saturating_sub(1))[1], rows.view[2], rows.rect(last)[3]];
        cx.shifted(area);
        cx.redraw_in(area);
        self.said = place(&cx.env.words, &self.items[to.to].label, to.rows.len() - 1, None, to.to);
        self.moved = Some(to);
        cx.emit(Action::Moved);
    }

    /// The row to be shown pressed or activated is painted again even when
    /// nothing changes in it: the theme may draw the press moving.
    fn touch(&self, cx: &mut EventCx<'_>, i: usize) {
        let rows = self.rows(cx.env, cx.rect);
        redraw_row(cx, &rows, i, is_clear(cx.env, rows.area(), 0));
    }

    /// Width of what is before the text of every row: a mark, then an icon or a picture.
    fn lead(&self, env: &Env, height: i32) -> (i32, i32) {
        let m = env.row_parts();
        let mark = if self.mark.is_some_and(|m| !m.1) { self.mark_size(env).0 } else { 0 };
        let shown = if let Some(p) = &self.pictures { if p.over { 0 } else { env.px(p.size.0) } } else if self.people { m.picture.min(height - env.px(4)) } else if self.icons { m.icon } else { 0 };
        (mark, shown)
    }

    fn mark_size(&self, env: &Env) -> (i32, i32) {
        match self.mark.map(|m| m.0) {
            Some(RowMark::Check) => (env.size(Size::Check), env.size(Size::Check)),
            Some(RowMark::Radio) => (env.size(Size::Radio), env.size(Size::Radio)),
            Some(RowMark::Switch) => (env.size(Size::SwitchWidth), env.size(Size::SwitchHeight)),
            None => (0, 0),
        }
    }

    /// The button at the end of a row filled in `q`.
    fn action_at(&self, env: &Env, q: Rect) -> Rect {
        let (w, h) = (env.size(Size::IconButtonWidth), env.size(Size::IconButton).min(q[3] - q[1]));
        let right = q[2] - env.size(Size::RowPad) / 2;
        let y = mid(q[1], q[3], h);
        [right - w, y, right, y + h]
    }

    fn paint_mark(&self, cx: &mut Paint<'_>, i: usize, x: i32, q: Rect, st: State) {
        let (Some((kind, _)), (w, h)) = (self.mark, self.mark_size(cx.env)) else { return };
        let y = mid(q[1], q[3], h);
        let (at, on) = ([x, y, x + w, y + h], self.selection.set.contains(&i));
        let st = st.only(State::ACTIVE.with(State::DISABLED)).when(on, State::CHECKED);
        match kind {
            RowMark::Check => cx.part(Part::CheckBox, at, st),
            RowMark::Radio => cx.part(Part::RadioButton, at, st),
            RowMark::Switch => cx.common(Common::Switch { position: if on { 1000 } else { 0 } }, at, st),
        }
    }

    /// Paints what is in a row filled in `q`; returns where its text starts.
    fn paint_item(&self, cx: &mut Paint<'_>, i: usize, q: Rect, st: State) -> i32 {
        let (item, part, m) = (&self.items[i], self.part(i, own_rows(cx.env)), cx.env.row_parts());
        let pad = cx.size(Size::RowPad);
        let (mut left, mut right) = (q[0] + pad, q[2] - pad);
        let (mark, shown) = self.lead(cx.env, q[3] - q[1]);
        if mark > 0 {
            self.paint_mark(cx, i, left, q, st);
            left += mark + m.gap;
        }
        let below = self.pictures.as_ref().is_some_and(|p| p.over);
        self.paint_picture(cx, i, q, st);
        if shown > 0 {
            let at = [left, q[1], left + shown, q[3]];
            if let Some(name) = item.person.as_ref().filter(|_| self.pictures.is_none()) {
                draw_avatar(cx, name, at, st);
            } else if let Some(icon) = item.icon.filter(|_| self.pictures.is_none()) {
                let (color, side) = (cx.label(part, st), m.icon.min(q[3] - q[1] - cx.px(2)));
                draw_icon(cx.target, icon, at, side, color, false);
            }
            left += shown + m.gap;
        }
        if let Some(action) = &item.action {
            let at = self.action_at(cx.env, q);
            let own = self.action == Some(i);
            let base = st.only(State::ACTIVE.with(State::DISABLED));
            let ast = base.when(self.over == Some(i), State::HOT).when(self.over == Some(i) && self.pressed == Some(i), State::PUSHED).when(own && cx.state.has(State::FOCUSED) && self.active == Some(i), State::FOCUSED);
            let button = Common::IconButton(IconButtonKind::Standard);
            cx.common(button, at, ast);
            // on a chosen row, the colour that can be read there
            let color = if ast == base { cx.label(part, st) } else { cx.label(button, ast) };
            let side = cx.size(Size::IconButtonIcon);
            draw_icon(cx.target, action.icon, at, side, color, false);
            right = at[0] - m.gap / 2;
        }
        if self.mark.is_some_and(|m| m.1) {
            let w = self.mark_size(cx.env).0;
            self.paint_mark(cx, i, right - w, q, st);
            right -= w + m.gap;
        }
        let [note, first, more] = [TextRole::RowNote, TextRole::Row, TextRole::RowDetail].map(|r| cx.env.line(r));
        let many = self.lines > 1;
        let over = if item.overline.is_some() { note } else { 0 };
        let under = i32::from(item.secondary.is_some()) + i32::from(item.tertiary.is_some());
        // rows of one height, and what each has in the middle of it
        let body = if many || below { first } else { q[3] - q[1] };
        let foot = if below { self.picture_at(cx.env, q)[3] } else { q[1] };
        let mut top = mid(foot, q[3], over + body + under * more);
        let align = if below { Align::Centre } else { Align::Start };
        if let Some(text) = &item.overline {
            let faint = dim(cx, part, st);
            cx.text(TextRole::RowNote, text, [left, top, right, top + over], align, faint);
            top += over;
        }
        let line = [left, top, right, top + body];
        let mut end = right;
        if let Some(text) = &item.trailing {
            // the label keeps at least half of the line
            let w = cx.env.width(TextRole::RowNote, text).min((right - left) / 2);
            let faint = dim(cx, part, st);
            cx.text(TextRole::RowNote, text, [right - w, line[1], right, line[3]], Align::End, faint);
            end -= w + m.gap;
        }
        let role = if item.strong { TextRole::RowStrong } else { TextRole::Row };
        cx.label_text(role, part, st, &item.label, [left, line[1], end, line[3]], align);
        let mut y = line[3];
        if let Some(text) = &item.secondary {
            let faint = dim(cx, part, st);
            cx.text(TextRole::RowDetail, text, [left, y, right, y + more], align, faint);
            y += more;
        }
        if let Some((icon, text)) = &item.tertiary {
            let faint = dim(cx, part, st);
            let mut at = left;
            if let Some(icon) = icon {
                draw_icon(cx.target, *icon, [at, y, at + more, y + more], more, faint, false);
                at += more + m.gap / 2;
            }
            cx.text(TextRole::RowDetail, text, [at, y, right, y + more], align, faint);
        }
        left
    }

    /// The part of a row: the first and the last one have the corners of the list, and each one its own surface in a segmented list.
    fn part(&self, i: usize, flat: bool) -> Common {
        let place = Place::of(i, self.items.len());
        if self.lines > 1 && !self.segmented {
            // the systems with lists of their own had none of these
            return if flat { Common::GridRow } else if place == Place::Middle { Common::ListRow } else { Common::FormedRow(RowForm { place, segmented: false }) };
        }
        if place == Place::Middle && !self.segmented { Common::ListRow } else { Common::FormedRow(RowForm { place, segmented: self.segmented }) }
    }

    /// Space after each row of a segmented list, in a theme with surfaces for them.
    fn apart(&self, env: &Env) -> i32 {
        if self.segmented { env.row_parts().apart.unwrap_or(0) } else { 0 }
    }

    /// What a row fills of its place.
    fn fill(&self, env: &Env, row: Rect) -> Rect {
        let r = highlight(env, row);
        [r[0], r[1], r[2], r[3] - self.apart(env)]
    }

    /// There are lines between the rows: asked for, or in the place of the surfaces that the theme does not have.
    fn lined(&self, env: &Env) -> bool {
        self.separators || self.segmented && env.row_parts().apart.is_none()
    }

    fn act(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if let Some(action) = self.items[i].action.as_ref().filter(|_| self.items[i].enabled) {
            cx.emit(Action::Command(action.command));
        }
        self.touch(cx, i);
    }

    fn go(&mut self, cx: &mut EventCx<'_>, i: usize, mods: Mods) {
        self.change(cx, |list, cx| {
            (list.active, list.action) = (Some(i), None);
            // a range may pass over disabled rows; a single selection stays off them
            let range = mods.shift && list.selection.mode == SelectionMode::Multiple;
            if (range || list.items[i].enabled) && list.selection.moved(i, mods, |p| p) {
                list.drop_disabled();
                cx.emit(Action::Select(i));
            }
            list.reveal(cx, i);
        });
    }

    fn drop_disabled(&mut self) {
        let items = &self.items;
        self.selection.set.retain(|i| items[*i].enabled);
    }

    /// Paints what the frame holds, inside `view`.
    fn paint_inside(&self, cx: &mut Paint<'_>, view: Rect) {
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, view));
        let rows = self.rows(cx.env, cx.rect);
        self.glides.set(rows.glides());
        let content = rows.content();
        self.bar.glide_rows(cx, view, content, view, rows.area());
        cx.in_scroll(|cx| self.paint_rows(cx));
        cx.target.set_clip(old);
        self.bar.paint(cx, view, content);
    }

    fn paint_rows(&self, cx: &mut Paint<'_>) {
        let rows = self.rows(cx.env, cx.rect);
        let hot = self.hot;
        let lit = |i: usize| hot == Some(i) || self.selection.set.contains(&i);
        let mut lines = Vec::new();
        let (lined, side) = (self.lined(cx.env), cx.env.row_parts().line);
        for i in rows.painted(cx.target.clip()) {
            let q = rows.rect(i);
            let st = row_state(cx, self.selection.set.contains(&i), hot == Some(i), self.active == Some(i) && self.action != Some(i), self.items[i].enabled);
            let fill = self.fill(cx.env, q);
            cx.common(self.part(i, own_rows(cx.env)), fill, st);
            let start = self.paint_item(cx, i, fill, st);
            // the fill of a lit row stays clean
            if lined && i + 1 < self.items.len() && !lit(i) && !lit(i + 1) {
                let [x0, x1] = side.map_or([start, fill[2]], |pad| [fill[0] + pad, fill[2] - pad]);
                lines.push((i, [x0, q[3] - cx.env.stroke(1), x1, q[3]]));
            }
        }
        // and so does one that still goes away, which is known once the rows are painted
        let fill = State::HOT.with(State::SELECTED).with(State::EMPHASIZED);
        for (i, line) in lines {
            if ![i, i + 1].iter().any(|i| cx.is_fading(self.part(*i, own_rows(cx.env)), self.fill(cx.env, rows.rect(*i)), fill)) {
                cx.common(Common::RowDivider, line, State::NONE);
            }
        }
        if let Some(at) = self.held.to {
            paint_line(cx, self.line_at(cx.env, &rows, at));
        }
    }

    /// What a press chooses.
    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize, mods: Mods) {
        // with marks each press is of one row, as on the mark
        let mods = if self.mark.is_some() && !mods.shift { Mods { ctrl: true, ..mods } } else { mods };
        if self.selection.press(i, mods, |p| p) {
            self.drop_disabled();
            cx.emit(Action::Select(i));
        }
    }
}

impl Widget for List {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let edge = 2 * (border(cx.env, self.framed) + row_pad(cx.env, self.framed));
        let w = if max.0 >= UNBOUNDED { cx.px(WIDTH) } else { max.0 };
        let h = self.row(cx.env) * self.items.len().min(self.visible).max(1) as i32 + edge;
        (w, h.min(max.1))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn painted(&self) -> Option<i32> {
        self.pictures.as_ref().map(|_| self.changes)
    }

    fn changed(&self, env: &Env, r: Rect, painted: i32) -> Option<Rect> {
        let news = self.changes.wrapping_sub(painted);
        let new = || self.redrawn.iter().filter(|c| c.0.wrapping_sub(painted) > 0).map(|c| c.1);
        // all that changed was a picture, and it is known where it is
        if self.glides.get() || news <= 0 || new().count() as i32 != news {
            return None;
        }
        let rows = self.rows(env, r);
        let at = new().map(|i| intersect(self.picture_at(env, self.fill(env, rows.rect(i))), rows.view)).filter(|r| !is_empty(*r));
        Some(at.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]).unwrap_or([0; 4]))
    }

    fn cursor(&self, _: Rect, _: i32, _: i32) -> Cursor {
        if self.held.to.is_some() { Cursor::Move } else { Cursor::Arrow }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let view = paint_frame(cx, self.framed);
        let clips = frame_clips(cx, self.framed, view);
        cx.in_clips(&clips, |cx| self.paint_inside(cx, view));
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rows = self.rows(cx.env, cx.rect);
        self.bar.follow(cx, rows.view, rows.content(), event);
        let before = self.bar;
        if !matches!(event, Event::Key(..))
            && let Some(used) = self.bar.event(cx.env, rows.view, rows.content(), event)
        {
            // a wheel at the limit moves nothing
            if used {
                self.point(cx, &rows, None);
                scrolled(cx, &self.bar, &before, &rows, &mut self.hot, is_clear(cx.env, rows.area(), 0));
                self.glides.set(self.rows(cx.env, cx.rect).glides());
            }
            return used;
        }
        match event {
            Event::Down { x, y, button: Button::Main, .. } if self.button_at(cx.env, &rows, x, y).is_some() => {
                let i = self.button_at(cx.env, &rows, x, y);
                self.pressed = i;
                self.point(cx, &rows, i);
                i.into_iter().for_each(|i| self.touch(cx, i));
                true
            }
            Event::Up { x, y, .. } if self.pressed.is_some() => {
                if let Some(i) = self.pressed.take() {
                    if self.button_at(cx.env, &rows, x, y) == Some(i) { self.act(cx, i) } else { self.touch(cx, i) }
                }
                true
            }
            Event::Down { x, y, count, button: Button::Main, mods } => {
                self.held = Held::default();
                if let Some(i) = rows.at(x, y).filter(|i| self.items[*i].enabled) {
                    // chosen rows are carried together, and a mark does not change for being carried
                    let many = self.mark.is_some() || self.selection.mode == SelectionMode::Multiple && self.selection.set.contains(&i);
                    let later = Some(mods).filter(|m| self.movable && many && count == 1 && !m.shift);
                    if self.movable && count == 1 {
                        self.held = Held { carry: Carry::press(x, y), row: i, later, ..Held::default() };
                    }
                    self.change(cx, |list, cx| {
                        (list.active, list.action) = (Some(i), None);
                        if later.is_none() {
                            list.choose(cx, i, mods);
                        }
                        if count == 2 {
                            cx.emit(Action::Click);
                        }
                        list.reveal(cx, i);
                    });
                    self.touch(cx, i);
                }
                true
            }
            Event::Move { x, y } if self.held.carry.follow(cx, x, y) => {
                if self.held.rows.is_empty() {
                    self.held.rows = self.with(self.held.row);
                    self.point(cx, &rows, None);
                    hover(cx, &rows, &mut self.hot, None, true, is_clear(cx.env, rows.area(), 0));
                }
                self.carry_to(cx, y);
                true
            }
            Event::Repeat { y, .. } if self.held.carry.is_moving() => {
                self.held.carry.step();
                if let Some(to) = pull(&self.bar, &rows, y) {
                    self.bar.scroll_to(to);
                    scrolled(cx, &self.bar, &before, &rows, &mut self.hot, is_clear(cx.env, rows.area(), 0));
                }
                self.carry_to(cx, y);
                true
            }
            Event::Up { x, y, .. } if self.movable => {
                if self.held.carry.is_moving() {
                    self.let_go(cx, !is_away(x, y));
                } else {
                    let Held { row, later, .. } = core::mem::take(&mut self.held);
                    if let Some(mods) = later.filter(|_| !is_away(x, y)) {
                        self.change(cx, |list, cx| list.choose(cx, row, mods));
                    }
                }
                true
            }
            Event::Key(key, _) if self.held.carry.is_moving() => {
                if key == Key::Escape {
                    self.let_go(cx, false);
                }
                true
            }
            Event::Text(_) if self.held.carry.is_moving() => true,
            Event::Key(key @ (Key::Up | Key::Down | Key::Home | Key::End), mods) if self.movable && carries(mods) => {
                self.carry_by(cx, key);
                true
            }
            Event::Move { x, y } => {
                // while they glide none is lit; at the end the tree tells where the pointer is
                let over = if rows.glides() { None } else { rows.at(x, y) };
                let button = if rows.glides() { None } else { self.button_at(cx.env, &rows, x, y) };
                self.point(cx, &rows, button);
                let lined = self.lined(cx.env);
                hover(cx, &rows, &mut self.hot, over, lined, is_clear(cx.env, rows.area(), 0));
                true
            }
            Event::Leave => {
                self.point(cx, &rows, None);
                hover(cx, &rows, &mut self.hot, None, false, is_clear(cx.env, rows.area(), 0));
                true
            }
            Event::Focus(true) => {
                if self.active.is_none() && !self.items.is_empty() {
                    self.active = Some(self.selection.set.iter().next().copied().unwrap_or(0));
                }
                cx.redraw();
                false
            }
            // it was said, and is not something to be found among the rows
            Event::Focus(false) => {
                self.said.clear();
                false
            }
            Event::Key(key @ (Key::Left | Key::Right), _) if self.active.is_some_and(|i| self.items[i].action.is_some()) => {
                let i = self.active.unwrap_or(0);
                self.action = (key == Key::Right && self.items[i].enabled).then_some(i);
                self.touch(cx, i);
                true
            }
            Event::Key(Key::Space | Key::Enter, _) if self.action.is_some() && self.action == self.active => {
                self.act(cx, self.active.unwrap_or(0));
                true
            }
            Event::Key(key, mods) => match key {
                Key::Space => {
                    if let Some(i) = self.active.filter(|i| self.items[*i].enabled) {
                        self.change(cx, |list, cx| {
                            if list.selection.toggle(i, i) {
                                cx.emit(Action::Select(i));
                            }
                        });
                        self.touch(cx, i);
                    }
                    true
                }
                Key::Enter => match self.active.filter(|i| self.items[*i].enabled) {
                    Some(i) => {
                        cx.emit(Action::Click);
                        self.touch(cx, i);
                        true
                    }
                    // nothing to activate: a dialog may want the key
                    None => false,
                },
                Key::Letter('a') if (mods.ctrl || mods.meta) && self.selection.mode == SelectionMode::Multiple => {
                    self.selection.set = (0..self.items.len()).filter(|i| self.items[*i].enabled).collect();
                    cx.emit(Action::Select(self.active.unwrap_or(0)));
                    cx.redraw();
                    true
                }
                _ => match target(key, self.active, self.items.len(), rows.page()) {
                    Some(i) => {
                        self.go(cx, i, mods);
                        true
                    }
                    None => false,
                },
            },
            Event::Text(' ') => true,
            Event::Text(c) => {
                let items = &self.items;
                if let Some(i) = self.typed.find(cx.env.clock, c, self.active, items.len(), |i| items[i].enabled.then_some(items[i].label.as_str())) {
                    self.go(cx, i, Mods::default());
                }
                true
            }
            // after the rows come their buttons, and then the cells they are told as
            Event::Item(i) if !self.items.is_empty() && (2 * self.items.len()..4 * self.items.len()).contains(&i) => {
                let n = self.items.len();
                if i >= 3 * n { self.act(cx, i - 3 * n) } else { return self.event(cx, Event::Item(i - 2 * n)) }
                true
            }
            Event::Item(i) if (self.items.len()..2 * self.items.len()).contains(&i) => {
                self.act(cx, i - self.items.len());
                true
            }
            Event::Item(i) if i < self.items.len() && self.items[i].enabled => {
                self.change(cx, |list, cx| {
                    list.active = Some(i);
                    let new = if list.mark.is_some() { list.selection.toggle(i, i) } else { list.selection.only(i, i) };
                    if new {
                        cx.emit(Action::Select(i));
                    }
                    list.reveal(cx, i);
                });
                true
            }
            Event::Access(Some(i), what @ (AccessAction::Focus | AccessAction::Reveal)) if i < self.items.len() => {
                self.change(cx, |list, cx| {
                    if what == AccessAction::Focus {
                        (list.active, list.selection.anchor) = (Some(i), i);
                    }
                    list.reveal(cx, i);
                });
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        // a choice of a list cannot have a button in it: with them each row is one of a grid
        let mut a = Access::new(if self.has_buttons() { Role::Grid } else { Role::List }, &self.name);
        a.cell = self.has_buttons().then_some((self.items.len() as u32, 2));
        a.active_item = self.active;
        a.multiselect = self.selection.mode == SelectionMode::Multiple;
        a.vertical = Some(true);
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let total = self.items.len() as u32;
        let rows = self.rows(env, r).at_rest();
        let grid = self.has_buttons();
        // one out of view has no place to tell; it takes Focus and Reveal by its index
        rows.shown()
            .flat_map(|index| {
                let item = &self.items[index];
                let mut access = Access::new(if grid { Role::Row } else { Role::ListItem }, &item.label);
                let texts: Vec<&str> = [item.overline.as_deref(), item.secondary.as_deref(), item.tertiary.as_ref().map(|t| t.1.as_str()), item.trailing.as_deref()].into_iter().flatten().collect();
                access.description = texts.join(", ");
                access.selected = Some(self.selection.set.contains(&index));
                access.disabled = !item.enabled;
                access.position = Some((index as u32 + 1, total));
                let rect = rows.rect(index);
                let mut all = alloc::vec![AccessItem { index, rect, depth: 0, access }];
                if grid {
                    let n = self.items.len();
                    let at = self.action_at(env, self.fill(env, rect));
                    let cell = |c: u32, name: &str| Access { cell: Some((index as u32 + 1, c)), ..Access::new(Role::Cell, name) };
                    all.push(AccessItem { index: index + 2 * n, rect: [rect[0], rect[1], at[0], rect[3]], depth: 1, access: cell(1, &item.label) });
                    if let Some(action) = &item.action {
                        all.push(AccessItem { index: index + 3 * n, rect: at, depth: 1, access: cell(2, &action.name) });
                        let button = Access { disabled: !item.enabled, ..Access::new(Role::Button, &action.name) };
                        all.push(AccessItem { index: index + n, rect: at, depth: 2, access: button });
                    }
                }
                all
            })
            .chain(said(&self.said, r))
            .collect()
    }
}
