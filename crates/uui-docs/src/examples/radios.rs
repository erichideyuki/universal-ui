// SPDX-License-Identifier: MPL-2.0

use uui_controls::RadioGroup;
use uui_core::{NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    ui.add(at, RadioGroup::new("Reading pane", &["On the right", "Below", "Hidden"]).selected(0));
    ui.add(at, RadioGroup::new("Density", &["Compact", "Normal", "Wide"]).selected(1).horizontal());

    |_, _| {}
}
