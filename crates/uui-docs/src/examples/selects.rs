// SPDX-License-Identifier: MPL-2.0

use uui_core::{Flow, NodeId, Ui, UiEvent};
use uui_inputs::{ComboBox, NumberField, Select};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let cities = ["Belém", "Curitiba", "Fortaleza", "Manaus", "Porto Alegre", "Recife", "Salvador", "São Paulo"];
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, Select::new("City", cities).selected(1).width(200));
    ui.add(row, ComboBox::new("City, with typing", cities).placeholder("Type to filter").width(200));
    ui.add(row, NumberField::new("Copies", 1, 99).value(2).width(120));

    |_, _| {}
}
