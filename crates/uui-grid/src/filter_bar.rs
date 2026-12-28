// SPDX-License-Identifier: MPL-2.0

//! What the rows of a grid are filtered by, in words, at its foot.

use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::{Button, CheckBox, Icon, IconButton};
use uui_core::{Action, Arrange, Checked, ColorRole, Extent, Measure, NodeId, Paint, Rect, Size, Ui, UiEvent, UNBOUNDED, Widget};

use crate::filter_row::FilterRow;
use crate::grid::Grid;

/// A bar for the foot of a grid: it says which filters of the user there are, turns them off and on, and takes them away.
///
/// The app puts it right under the grid and gives each event to [`FilterBar::event`], after [`FilterRow::event`]:
///
/// ```ignore
/// let filters = FilterRow::new(ui, grid);
/// let bar = FilterBar::new(ui, at, grid);
/// move |ui, event| {
///     let used = filters.event(ui, &event);
///     if bar.event(ui, &event, Some(&filters)) || used { return }
/// }
/// ```
pub struct FilterBar {
    grid: NodeId,
    bar: NodeId,
    clear: NodeId,
    on: NodeId,
    more: Option<NodeId>,
    /// Whether there is something to clear, as it was last shown.
    any: Cell<Option<bool>>,
}

impl FilterBar {
    /// Adds the bar to `at`, for a grid that is there already.
    pub fn new(ui: &mut Ui, at: NodeId, grid: NodeId) -> FilterBar {
        let bar = ui.add(at, Bar);
        let name = ui.env.words.clear_filters.clone();
        let clear = ui.add(bar, IconButton::new(Icon::Close, &name));
        let on = ui.add(bar, CheckBox::new(""));
        let all = FilterBar { grid, bar, clear, on, more: None, any: Cell::new(None) };
        all.refresh(ui);
        all
    }

    /// With a button at the end, for what the app has to choose the filters with; its events are the app's ([`FilterBar::button`]).
    pub fn with_button(mut self, ui: &mut Ui, text: &str) -> FilterBar {
        if self.more.is_none() {
            self.more = Some(ui.add(self.bar, Button::new(text)));
        }
        self
    }

    /// The button that the app asked for.
    pub fn button(&self) -> Option<NodeId> {
        self.more
    }

    /// Does what was asked in the bar, and writes again what changed in the grid; true when the event was of the bar and is not the app's.
    /// `row` are the fields under the headers, to be emptied with the filters.
    pub fn event(&self, ui: &mut Ui, event: &UiEvent, row: Option<&FilterRow>) -> bool {
        let mine = match event.action {
            Action::Toggle(on) if event.source == self.on => {
                ui.get_mut::<Grid>(self.grid).into_iter().for_each(|g| g.set_filtering(on));
                true
            }
            Action::Click if event.source == self.clear => {
                row.into_iter().for_each(|r| r.clear(ui));
                if let Some(g) = ui.get_mut::<Grid>(self.grid) {
                    g.clear_filters();
                    g.set_filtering(true);
                }
                true
            }
            _ => false,
        };
        self.refresh(ui);
        mine
    }

    /// Writes again what the grid is filtered by. Only for a change of the app; [`FilterBar::event`] sees those of the user.
    pub fn refresh(&self, ui: &mut Ui) {
        let Some(grid) = ui.get::<Grid>(self.grid) else { return };
        let (text, on) = (grid.filter_text(&ui.env.words), grid.is_filtering());
        let any = !text.is_empty();
        let text = if any { text } else { ui.env.words.no_filter.clone() };
        if ui.get::<CheckBox>(self.on).is_some_and(|c| c.text() != text || c.state() != Checked::from(on))
            && let Some(c) = ui.get_mut::<CheckBox>(self.on)
        {
            c.set_text(&text);
            c.set_state(on.into());
        }
        if self.any.replace(Some(any)) != Some(any) {
            [self.clear, self.on].into_iter().for_each(|id| ui.set_enabled(id, any));
        }
    }
}

/// The strip: the button that takes the filters away, the box with their words and, at the end, what the app put.
struct Bar;

impl Bar {
    const PAD: i32 = 4;
}

impl Widget for Bar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let kids: Vec<NodeId> = cx.kids().collect();
        let pad = cx.px(Bar::PAD);
        let (mut wide, mut high) = (pad, cx.size(Size::StatusBar));
        for id in kids {
            let (w, h) = cx.child(id, (UNBOUNDED, UNBOUNDED));
            wide += w + pad;
            high = high.max(h + 2 * pad);
        }
        (if max.0 < UNBOUNDED { max.0 } else { wide }, high.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let kids: Vec<NodeId> = cx.kids().collect();
        let pad = cx.env.px(Bar::PAD);
        let (mut from, mut to) = (r[0] + pad, r[2] - pad);
        // a window too low for the bar cuts what is in it, and never puts it over the grid
        let across = |h: i32| {
            let h = h.min(r[3] - r[1]);
            let top = r[1] + (r[3] - r[1] - h) / 2;
            (top, top + h)
        };
        // the button at the end keeps its place, and the words have what is left
        if let Some(id) = kids.get(2) {
            let (w, h) = cx.child(*id, (UNBOUNDED, UNBOUNDED));
            to = (to - w).max(from);
            let (top, bottom) = across(h);
            cx.place(*id, [to, top, to + w, bottom]);
            to -= pad;
        }
        for (i, id) in kids.into_iter().take(2).enumerate() {
            let (w, h) = cx.child(id, (UNBOUNDED, UNBOUNDED));
            // where a disabled text is etched, its light copy is one line further
            let w = w + cx.env.stroke(1);
            let end = if i == 0 { from + w } else { (from + w).min(to).max(from) };
            let (top, bottom) = across(h);
            cx.place(id, [from, top, end, bottom]);
            from = end + pad;
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, side, line, thick) = (cx.rect, cx.color(ColorRole::SideBar), cx.color(ColorRole::Line), cx.env.stroke(1));
        cx.target.fill(r, side);
        cx.target.fill([r[0], r[3] - thick, r[2], r[3]], line);
        cx.target.fill([r[0], r[1], r[0] + thick, r[3]], line);
        cx.target.fill([r[2] - thick, r[1], r[2], r[3]], line);
    }

    fn clips(&self) -> bool {
        true
    }
}
