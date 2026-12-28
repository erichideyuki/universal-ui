// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Label};
use uui_core::{Action, Align, Flex, NodeId, Ui, UiEvent};
use uui_grid::{CellValue, Date, Grid, GridColumn, GridSource, Summary, SummaryKind};

/// How many orders there are.
const ORDERS: usize = 1_000_000;

/// Orders that are made up when they are asked for.
struct Orders;

impl GridSource for Orders {
    fn rows(&self) -> usize {
        ORDERS
    }

    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        let n = (row as u32).wrapping_mul(2_654_435_761) >> 8;
        match column {
            0 => CellValue::from(row as i64 + 1),
            1 => ["Ana Lima", "Bruno Reis", "Clara Dias", "Davi Melo", "Elisa Prado", "João Araújo"][n as usize % 6].into(),
            2 => ["São Paulo", "Lisbon", "Oslo", "Kyoto", "Recife"][n as usize / 6 % 5].into(),
            3 => Date::from_days(20_000 + n as i32 % 700).into(),
            4 => CellValue::Number(i64::from(n % 90_000 + 500), 2),
            _ => (!n.is_multiple_of(3)).into(),
        }
    }
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let bar = ui.add(at, Flex::row().gap(12).align(Align::Centre));
    let open = ui.add(bar, Button::new("Expand all"));
    let close = ui.add(bar, Button::new("Collapse all"));
    let label = ui.add(bar, Label::new("By City"));
    let columns = vec![
        // each order has a number of its own: a group for each would be of no use
        GridColumn::number("Order", 0).width(110).groupable(false),
        GridColumn::new("Customer").width(150).fill(1),
        GridColumn::new("City").width(120),
        GridColumn::date("Day").width(130),
        GridColumn::number("Total", 2).width(170),
        GridColumn::check("Paid").width(80),
    ];
    let last = Summary::new(3, SummaryKind::Max).label("Last");
    let each = vec![Summary::new(4, SummaryKind::Sum)];
    let all = vec![Summary::new(0, SummaryKind::Count).label(""), Summary::new(4, SummaryKind::Sum), last];
    let grid = ui.add(at, Grid::new(columns, Orders).named("Orders").visible_rows(10).group_panel(true).group_summaries(each).totals(all).grouped(2, true));

    move |ui, event| {
        if event.source == open && event.action == Action::Click {
            ui.get_mut::<Grid>(grid).unwrap().expand_all();
        } else if event.source == close && event.action == Action::Click {
            ui.get_mut::<Grid>(grid).unwrap().collapse_all();
        } else if event.source == grid && matches!(event.action, Action::Value(_)) {
            let g = ui.get::<Grid>(grid).unwrap();
            let names: Vec<&str> = g.groups().iter().map(|s| &*g.columns()[s.column].title).collect();
            let text = if names.is_empty() { "In no groups".into() } else { format!("By {}", names.join(", ")) };
            ui.get_mut::<Label>(label).unwrap().set_text(&text);
        }
    }
}
