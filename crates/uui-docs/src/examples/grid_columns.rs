// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{Action, Align, NodeId, Ui, UiEvent};
use uui_grid::{CellValue, Grid, GridColumn};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let columns = vec![
        GridColumn::new("Product").fill(2).limits(120, 400),
        GridColumn::new("Notes").fill(1).limits(80, 1000),
        GridColumn::number("Weight", 1).width(100).display(|value| match value {
            CellValue::Number(tenths, _) => format!("{}.{} kg", tenths / 10, tenths % 10),
            _ => "not weighed".into(),
        }),
        GridColumn::new("Size").width(70).align(Align::Centre).resizable(false),
    ];
    // Rows in memory are a source too.
    let rows: Vec<Vec<CellValue<'static>>> = vec![
        vec!["Desk".into(), "Two boxes".into(), CellValue::Number(315, 1), "L".into()],
        vec!["Chair".into(), CellValue::Empty, CellValue::Number(82, 1), "M".into()],
        vec!["Lamp".into(), "Fragile".into(), CellValue::Empty, "S".into()],
        vec!["Shelf".into(), CellValue::Empty, CellValue::Number(140, 1), "L".into()],
    ];
    let grid = ui.add(at, Grid::new(columns, rows).named("Products").lines(false).visible_rows(4));
    let label = ui.add(at, Label::new("Nothing yet"));

    move |ui, event| {
        if event.source != grid {
            return;
        }
        let place = ui.get::<Grid>(grid).unwrap().current();
        let text = match (event.action, place) {
            (Action::Select(row), _) => format!("Row {} is the current one", row + 1),
            (Action::Click, Some((row, column))) => format!("Row {}, column {} was activated", row + 1, column + 1),
            (Action::Edit, _) => {
                // the app may keep the places and the widths
                let g = ui.get::<Grid>(grid).unwrap();
                let names: Vec<String> = g.column_order().iter().map(|c| format!("{} {}", g.columns()[*c].title, g.columns()[*c].width)).collect();
                names.join(", ")
            }
            _ => return,
        };
        ui.get_mut::<Label>(label).unwrap().set_text(&text);
    }
}
