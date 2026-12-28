// SPDX-License-Identifier: MPL-2.0

//! The places of the columns: a header is dragged beside another, or goes there with the keyboard.

use super::*;

/// Milliseconds between two steps while a header is held at the edge of the columns that scroll, how near the edge that is, and how far each
/// step goes, in logical pixels (our choices).
const STEP_MS: u32 = 30;
const NEAR: i32 = 24;
const STEP: i32 = 10;

impl Grid {
    /// Whether the user can put the columns in other places, by dragging a header, or with Alt+Shift and an arrow on it.
    pub fn movable(mut self, on: bool) -> Grid {
        self.movable = on;
        self
    }

    /// All the columns in their places, by their numbers, those that group too: for the app to keep. Columns at a side are seen there wherever
    /// they are in this list. The number of a column stays the same wherever it goes: the source, the sorts and the filters know it by that.
    pub fn column_order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = Vec::with_capacity(self.columns.len());
        // columns may have been added and taken out since
        let known = self.order_of_columns.iter().copied().filter(|c| *c < self.columns.len());
        order.extend(known.chain(self.order_of_columns.len()..self.columns.len()));
        order
    }

    /// Puts the columns in these places; those that are not told come after them, in the order of their numbers.
    pub fn set_column_order(&mut self, order: &[usize]) {
        let mut new: Vec<usize> = Vec::with_capacity(self.columns.len());
        for column in order.iter().copied().chain(0..self.columns.len()) {
            if column < self.columns.len() && !new.contains(&column) {
                new.push(column);
            }
        }
        if new != self.column_order() {
            self.order_of_columns = new;
            // a rectangle of cells is of neighbours
            self.areas.clear();
            self.copies = None;
        }
    }

    /// Puts a column right before another one, or after all with `None`; whatever the user may.
    pub fn move_column(&mut self, column: usize, before: Option<usize>) {
        if column < self.columns.len() && before != Some(column) {
            let mut order = self.column_order();
            order.retain(|c| *c != column);
            let at = before.and_then(|b| order.iter().position(|c| *c == b)).unwrap_or(order.len());
            order.insert(at, column);
            self.set_column_order(&order);
        }
    }

    /// The columns as they are seen.
    pub(super) fn seen_order(&self) -> Vec<usize> {
        let order = self.column_order();
        let of = |side| order.iter().copied().filter(move |i| self.columns[*i].fixed == side && !self.is_hidden(*i));
        of(Some(Fixed::Start)).chain(of(None)).chain(of(Some(Fixed::End))).collect()
    }

    pub(super) fn can_move(&self, column: usize) -> bool {
        self.movable && self.columns.get(column).is_some_and(|c| c.movable)
    }

    /// The column that is held can be let go at the pointer: beside which one, whether after it, and where the mark of that is. It stays among those of
    /// its side, and beside itself it would not move.
    pub(super) fn landing(&self, p: &Places) -> Option<(usize, bool, i32)> {
        let grip = self.grip.filter(|g| g.lifted && (g.from.is_some() || self.can_move(g.column)))?;
        let (x, y) = grip.at(p);
        if !contains(p.head, x, y) {
            return None;
        }
        let (zone, s) = p.spans().find(|(zone, s)| x >= s.from.max(zone[0]) && x < s.to.min(zone[2]))?;
        let same = self.columns[s.column].fixed == self.columns[grip.column].fixed;
        // the half of the header that is under the pointer says on which side
        let after = x > (s.from + s.to) / 2;
        let moved = self.order_beside(grip.column, s.column, after);
        (same && s.column != grip.column && (grip.from.is_some() || moved != self.column_order())).then(|| (s.column, after, if after { s.to } else { s.from }.clamp(zone[0], zone[2])))
    }

    fn order_beside(&self, column: usize, other: usize, after: bool) -> Vec<usize> {
        let mut order = self.column_order();
        order.retain(|c| *c != column);
        let at = order.iter().position(|c| *c == other).map_or(order.len(), |at| at + usize::from(after));
        order.insert(at, column);
        order
    }

    /// The user puts a column beside another.
    pub(super) fn put_beside(&mut self, cx: &mut EventCx<'_>, column: usize, other: usize, after: bool) {
        let order = self.order_beside(column, other, after);
        if order != self.column_order() {
            self.set_column_order(&order);
            cx.emit(Action::Edit);
            cx.relayout();
        }
    }

    /// To the place of its neighbour, for the keyboard; at the end of its side it stays.
    pub(super) fn step_column(&mut self, cx: &mut EventCx<'_>, column: usize, forward: bool) {
        if !self.can_move(column) {
            return;
        }
        let order = self.seen_order();
        let other = order.iter().position(|c| *c == column).and_then(|at| if forward { order.get(at + 1) } else { order.get(at.checked_sub(1)?) });
        if let Some(other) = other.copied().filter(|o| self.columns[*o].fixed == self.columns[column].fixed) {
            self.put_beside(cx, column, other, forward);
            // the keyboard goes along with it
            self.bring(cx.env, cx.rect, Cell { row: None, column });
        }
    }

    /// Held at the edge of the columns that scroll, a header makes them go on.
    pub(super) fn scroll_columns(&mut self, cx: &mut EventCx<'_>) {
        let Some(grip) = self.grip.filter(|g| g.lifted && self.columns[g.column].fixed.is_none()) else { return };
        let p = self.places(cx.env, cx.rect);
        let (middle, near) = (p.zones[1].0, cx.px(NEAR));
        let (x, y) = grip.at(&p);
        if !p.sideways() || y < p.head[1] || y >= p.head[3] {
            return;
        }
        let away = if x < middle[0] + near { x - middle[0] - near } else { (x - middle[2] + near).max(0) };
        if away == 0 {
            return;
        }
        let now = self.across.offset(p.across, p.total);
        // farther out it goes faster
        self.across.scroll_to((now + away.signum() * cx.px(STEP) + away / 4).max(0));
        if self.across.offset(p.across, p.total) != now {
            self.jump(cx, &p);
            cx.wake_at(cx.env.clock.wrapping_add(STEP_MS));
        }
    }

    /// The line that shows where a column goes: from the headers down to the end of the grid.
    pub(super) fn mark_beside(&self, env: &Env, p: &Places) -> Option<Rect> {
        let (.., x) = self.landing(p)?;
        let thick = env.px(2);
        // whole at the ends too
        let x = (x - thick / 2).clamp(p.head[0], (p.head[2] - thick).max(p.head[0]));
        Some([x, p.head[1], x + thick, p.foot[3].max(p.head[3])])
    }

    pub(super) fn paint_beside(&self, cx: &mut Paint<'_>, p: &Places) {
        if let Some(r) = self.mark_beside(cx.env, p) {
            paint_mark_line(cx, r);
        }
    }
}

/// The line of a place where something goes, as the theme has it.
pub(super) fn paint_mark_line(cx: &mut Paint<'_>, r: Rect) {
    if cx.env.style.dotted_marks() {
        let color = cx.color(ColorRole::Text);
        cx.target.pattern(r, &checker(cx.env.scale().whole()), (r[0], r[1]), color, None);
    } else {
        let color = cx.color(ColorRole::Accent);
        cx.target.fill(r, color);
    }
}
