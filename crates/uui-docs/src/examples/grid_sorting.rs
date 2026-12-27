// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{Action, Flex, NodeId, Ui, UiEvent};
use uui_grid::{CellValue, Date, Grid, GridColumn, Sorting};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let levels = ["Low", "Medium", "High"];
    let place = move |v: &CellValue<'_>| levels.iter().position(|l| CellValue::from(*l) == *v);
    let columns = vec![
        GridColumn::new("Task").fill(2).width(140),
        GridColumn::new("Person").width(140),
        // not by the alphabet: the app knows the order
        GridColumn::new("Priority").width(140).ordered(move |a, b| place(a).cmp(&place(b))),
        GridColumn::date("Due").width(120),
        GridColumn::number("Hours", 1).width(90),
        GridColumn::new("Notes").width(110).sortable(false),
    ];
    let tasks = ["Task 2", "Task 10", "task 1", "Águas", "Budget", "Audit", "Zoning", "Calls", "Task 3", "Érica's list"];
    let people = ["Ana Lima", "Bruno Reis", "Clara Dias"];
    let rows: Vec<Vec<CellValue<'static>>> = tasks.iter().enumerate().map(|(i, task)| {
        let due = if i == 4 { CellValue::Empty } else { Date::from_days(20_600 + i as i32 * 37 % 90).into() };
        vec![(*task).into(), people[i * 2 % 3].into(), levels[(i / 3 + i) % 3].into(), due, CellValue::Number(i as i64 * 35 % 120 + 5, 1), if i % 4 == 0 { "Waiting".into() } else { CellValue::Empty }]
    }).collect();
    let column = ui.add(at, Flex::column().gap(8));
    let grid = ui.add(column, Grid::new(columns, rows).named("Tasks").sorting(Sorting::Multiple).sorted(1, true).sorted(2, false).visible_rows(10));
    let label = ui.add(column, Label::new("By Person, Priority"));

    move |ui, event| {
        if event.source == grid && matches!(event.action, Action::Value(_)) {
            let g = ui.get::<Grid>(grid).unwrap();
            let names: Vec<&str> = g.sorts().iter().map(|s| &*g.columns()[s.column].title).collect();
            let text = if names.is_empty() { "In no order".into() } else { format!("By {}", names.join(", ")) };
            ui.get_mut::<Label>(label).unwrap().set_text(&text);
        }
    }
}
