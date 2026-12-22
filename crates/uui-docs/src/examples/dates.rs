// SPDX-License-Identifier: MPL-2.0

use uui_core::{Flow, NodeId, Ui, UiEvent};
use uui_pickers::{Calendar, Date, DateField};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let today = Date::new(2026, 12, 21).unwrap();
    let row = ui.add(at, Flow { gap: 24 });
    ui.add(row, DateField::new("Due date", today).date(today.add_days(3)).width(200));
    ui.add(row, Calendar::new(today).today(today).selected(Some(today.add_days(3))));

    |_, _| {}
}
