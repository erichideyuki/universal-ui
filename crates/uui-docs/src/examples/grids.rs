// SPDX-License-Identifier: MPL-2.0

use uui_core::{NodeId, Ui, UiEvent};
use uui_grid::{CellValue, Date, Fixed, Formats, Grid, GridColumn, GridSource};

/// A million orders that are made up when they are seen.
struct Orders;

impl GridSource for Orders {
    fn rows(&self) -> usize {
        1_000_000
    }

    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        // looks random, and is always the same
        let n = (row as u32).wrapping_mul(2_654_435_761) >> 8;
        match column {
            0 => CellValue::from(row as i64 + 1),
            1 => ["Ana Lima", "Bruno Reis", "Clara Dias", "Davi Melo", "Elisa Prado"][n as usize % 5].into(),
            2 => ["Lisbon", "Oslo", "Kyoto", "Recife"][n as usize / 5 % 4].into(),
            3 => Date::from_days(20_000 + n as i32 % 700).into(),
            4 => CellValue::from(n as i32 % 40 + 1),
            5 => CellValue::Number(i64::from(n % 90_000 + 500), 2),
            6 => (!n.is_multiple_of(3)).into(),
            _ => CellValue::Number(i64::from(n % 90_000 + 500) * i64::from(n % 40 + 1), 2),
        }
    }
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let columns = vec![
        GridColumn::number("Order", 0).width(90).fixed(Fixed::Start),
        GridColumn::new("Customer").width(160),
        GridColumn::new("City").width(110),
        GridColumn::date("Day").width(110),
        GridColumn::number("Items", 0).width(80),
        GridColumn::number("Price", 2).width(100),
        GridColumn::check("Paid").width(70),
        GridColumn::number("Total", 2).width(120).fixed(Fixed::End),
    ];
    ui.add(at, Grid::new(columns, Orders).named("Orders").formats(Formats::default()).visible_rows(8));

    |_, _| {}
}
