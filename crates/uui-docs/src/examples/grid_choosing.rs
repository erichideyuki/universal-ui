// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{Action, Flex, NodeId, Ui, UiEvent};
use uui_grid::{CellValue, Date, Grid, GridColumn, GridSource, Selecting};

/// Orders that are made up when they are asked for.
struct Orders;

impl GridSource for Orders {
    fn rows(&self) -> usize {
        1_000
    }

    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        let n = (row as u32).wrapping_mul(2_654_435_761) >> 8;
        match column {
            0 => CellValue::from(row as i64 + 1),
            1 => ["Ana Lima", "Bruno Reis", "Clara Dias", "Davi Melo", "Elisa Prado", "João Araújo"][n as usize % 6].into(),
            2 => ["São Paulo", "Lisbon", "Oslo", "Kyoto", "Recife"][n as usize / 6 % 5].into(),
            3 => Date::from_days(20_000 + n as i32 % 700).into(),
            _ => CellValue::Number(i64::from(n % 90_000 + 500), 2),
        }
    }

    // the number of the order: what is chosen is found again when there are other orders
    fn key(&self, row: usize) -> Option<u64> {
        Some(row as u64 + 1)
    }
}

fn columns() -> Vec<GridColumn> {
    vec![
        GridColumn::number("Order", 0).width(120),
        GridColumn::new("Customer").width(150).fill(1),
        GridColumn::new("City").width(120),
        GridColumn::date("Day").width(120),
        GridColumn::number("Total", 2).width(110),
    ]
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let column = ui.add(at, Flex::column().gap(8));
    let rows = ui.add(column, Grid::new(columns(), Orders).named("Orders, by rows").visible_rows(5).selecting(Selecting::Rows).check_boxes(true));
    let of_rows = ui.add(column, Label::new("No row"));
    let cells = ui.add(column, Grid::new(columns(), Orders).named("Orders, by cells").visible_rows(5).selecting(Selecting::Cells));
    let of_cells = ui.add(column, Label::new("No cell"));

    move |ui, event| {
        if !matches!(event.action, Action::Select(_)) {
            return;
        }
        let g = ui.get::<Grid>(event.source).unwrap();
        if event.source == rows {
            let text = if g.chosen_count() == 1 { "1 row".into() } else { format!("{} rows", g.chosen_count()) };
            ui.get_mut::<Label>(of_rows).unwrap().set_text(&text);
        } else if event.source == cells {
            let count: usize = g.ranges().iter().map(|(lines, columns)| lines.clone().count() * columns.len()).sum();
            ui.get_mut::<Label>(of_cells).unwrap().set_text(&if count == 1 { "1 cell".into() } else { format!("{count} cells") });
        }
    }
}
