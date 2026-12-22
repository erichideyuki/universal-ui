// SPDX-License-Identifier: MPL-2.0

use uui_core::{Align, NodeId, Ui, UiEvent};
use uui_lists::{Column, Table};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let columns = vec![Column::new("Name", 220).sortable(true), Column::new("Type", 140).sortable(true), Column::new("Size", 90).align(Align::End)];
    let mut table = Table::new(columns).named("Files").resizable(true).visible_rows(6);
    for (name, kind, size) in [
        ("Budget", "Spreadsheet", "48 KB"),
        ("Contract", "Document", "112 KB"),
        ("Holiday", "Picture", "2.1 MB"),
        ("Notes", "Text", "3 KB"),
        ("Report", "Document", "640 KB"),
    ] {
        table = table.row([name, kind, size]);
    }
    ui.add(at, table);

    |_, _| {}
}
