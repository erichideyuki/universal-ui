// SPDX-License-Identifier: MPL-2.0

use uui_controls::{CheckBox, Label};
use uui_core::{Action, Align, Flex, NodeId, Ui, UiEvent};
use uui_grid::{AfterSort, CellValue, Date, FilterBar, FilterRow, Filter, Fixed, Grid, GridColumn, GridSource, Test};
use uui_inputs::SearchField;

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
    let search = ui.add(bar, SearchField::new("Search the orders").width(220));
    let label = ui.add(bar, Label::new(&format!("{ORDERS} rows")));
    let columns = vec![
        GridColumn::number("Order", 0).width(100).fixed(Fixed::Start),
        GridColumn::new("Customer").width(150).fill(1),
        GridColumn::new("City").width(120),
        GridColumn::date("Day").width(120),
        GridColumn::number("Total", 2).width(110),
        GridColumn::check("Paid").width(100),
    ];
    let both = ui.add(at, Flex::column().gap(0));
    let grid = ui.add(both, Grid::new(columns, Orders).named("Orders").visible_rows(7).value_lists(true));
    let filters = FilterRow::new(ui, grid);
    let foot = FilterBar::new(ui, both, grid).with_button(ui, "Paid in Oslo");
    let stays = ui.add(at, CheckBox::new("After a sort, keep the row in view and move the bar to it"));

    move |ui, event| {
        if let (true, Action::Toggle(on)) = (event.source == stays, event.action) {
            let after = if on { AfterSort::Row } else { AfterSort::Place };
            return ui.get_mut::<Grid>(grid).unwrap().set_after_sort(after);
        }
        if event.source == search && event.action == Action::Edit {
            let text = ui.get::<SearchField>(search).unwrap().value().to_string();
            ui.get_mut::<Grid>(grid).unwrap().search(&text);
        } else {
            // what the app has to choose the filters with: here, two at once
            let asked = foot.button() == Some(event.source) && event.action == Action::Click;
            if asked {
                let g = ui.get_mut::<Grid>(grid).unwrap();
                g.set_value_filter(2, Some(Filter::Column(2, Test::OneOf(vec!["Oslo".into()]))));
                g.set_value_filter(5, Some(Filter::Column(5, Test::Is(true.into()))));
            }
            let typed = filters.event(ui, &event);
            if !foot.event(ui, &event, Some(&filters)) && !typed && !asked && !(event.source == grid && matches!(event.action, Action::Value(_))) {
                return;
            }
        }
        // a million rows take a moment: the grid tells when they are in place
        let g = ui.get::<Grid>(grid).unwrap();
        let text = if g.is_arranging() { "Looking...".into() } else { format!("{} rows", g.rows()) };
        ui.get_mut::<Label>(label).unwrap().set_text(&text);
    }
}
