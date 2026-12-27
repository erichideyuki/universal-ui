// SPDX-License-Identifier: MPL-2.0

use std::cell::Cell;
use std::rc::Rc;

use uui_controls::Button;
use uui_core::{Action, Flow, NodeId, Ui, UiEvent};
use uui_grid::{CellValue, Grid, GridColumn, GridSource};

/// Names that are here, and balances that a server would send.
struct Accounts {
    arrived: Rc<Cell<bool>>,
}

impl GridSource for Accounts {
    fn rows(&self) -> usize {
        500
    }

    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        match column {
            0 => format!("Account {}", row + 1).into(),
            _ if !self.arrived.get() => CellValue::Pending,
            1 => CellValue::Number(row as i64 * 7_919 % 500_000, 2),
            _ => (!row.is_multiple_of(4)).into(),
        }
    }
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let arrived = Rc::new(Cell::new(false));
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, Button::new("The values arrive").command(1));
    ui.add(row, Button::new("Ask again").command(2));
    let columns = vec![GridColumn::new("Account").fill(1), GridColumn::number("Balance", 2).width(140), GridColumn::check("Active").width(80)];
    let grid = ui.add(at, Grid::new(columns, Accounts { arrived: arrived.clone() }).named("Accounts").visible_rows(5));

    move |ui, event| {
        if let Action::Command(command @ (1 | 2)) = event.action {
            arrived.set(command == 1);
            ui.get_mut::<Grid>(grid).unwrap().refresh();
        }
    }
}
