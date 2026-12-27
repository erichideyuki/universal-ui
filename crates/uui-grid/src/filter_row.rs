// SPDX-License-Identifier: MPL-2.0

//! The fields under the headers, one for each column that can be filtered.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use uui_core::{Action, NodeId, Ui, UiEvent};
use uui_inputs::TextField;

use crate::filter::Filter;
use crate::grid::Grid;

/// A row of fields under the headers of a grid, in which the user types what a column has to be ([`Filter::typed`]).
///
/// The fields are components of the tree, inside the grid. The app gives each event to [`FilterRow::event`]:
///
/// ```ignore
/// let filters = FilterRow::new(ui, grid);
/// move |ui, event| if filters.event(ui, &event) { return }
/// ```
pub struct FilterRow {
    grid: NodeId,
    fields: Vec<(usize, NodeId)>,
}

impl FilterRow {
    /// Adds the fields to a grid, for the columns it has now.
    pub fn new(ui: &mut Ui, grid: NodeId) -> FilterRow {
        let columns: Vec<(usize, String)> = ui.get::<Grid>(grid).map_or(Vec::new(), |g| g.columns().iter().enumerate().filter(|(_, c)| c.filterable).map(|(i, c)| (i, c.title.clone())).collect());
        let word = ui.env.words.filter.clone();
        let fields: Vec<(usize, NodeId)> = columns.into_iter().map(|(i, title)| (i, ui.add(grid, TextField::new("").named(&format!("{word} {title}"))))).collect();
        if let Some(g) = ui.get_mut::<Grid>(grid) {
            g.fields = fields.iter().map(|f| f.0).collect();
        }
        FilterRow { grid, fields }
    }

    /// Filters by what was typed; true when the event was of one of the fields.
    pub fn event(&self, ui: &mut Ui, event: &UiEvent) -> bool {
        let Some((column, field)) = self.fields.iter().find(|f| f.1 == event.source) else { return false };
        if event.action == Action::Edit {
            self.take(ui, *column, *field);
        }
        true
    }

    /// Empties the fields, and shows the rows they kept away.
    pub fn clear(&self, ui: &mut Ui) {
        for (column, field) in &self.fields {
            if ui.get::<TextField>(*field).is_some_and(|f| !f.value().is_empty()) {
                ui.get_mut::<TextField>(*field).into_iter().for_each(|f| f.set_text(""));
                self.take(ui, *column, *field);
            }
        }
    }

    /// The field of a column.
    pub fn field(&self, column: usize) -> Option<NodeId> {
        self.fields.iter().find(|f| f.0 == column).map(|f| f.1)
    }

    fn take(&self, ui: &mut Ui, column: usize, field: NodeId) {
        let text = ui.get::<TextField>(field).map_or(String::new(), |f| f.value().into());
        let Some(grid) = ui.get_mut::<Grid>(self.grid) else { return };
        let Some(kind) = grid.columns().get(column).map(|c| c.kind) else { return };
        let filter = Filter::typed(column, kind, grid.written(), &text);
        grid.set_column_filter(column, filter);
    }
}
