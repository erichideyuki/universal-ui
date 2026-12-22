// SPDX-License-Identifier: MPL-2.0

use uui_controls::{CheckBox, RadioGroup};
use uui_core::{Flow, NodeId, Ui, UiEvent};
use uui_surfaces::GroupBox;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 16 });
    let group = ui.add(row, GroupBox::new("Paper"));
    ui.add(group, RadioGroup::new("Paper", &["A4", "Letter"]).selected(0));
    let group = ui.add(row, GroupBox::new("Options"));
    ui.add(group, CheckBox::new("Both sides").checked(true));
    ui.add(group, CheckBox::new("Draft quality"));

    |_, _| {}
}
