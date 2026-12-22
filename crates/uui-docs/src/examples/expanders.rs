// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{Action, NodeId, Ui, UiEvent};
use uui_surfaces::{Expander, close_others};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let group = ["General", "Network", "Privacy"].map(|title| {
        let id = ui.add(at, Expander::new(title).open(title == "General"));
        ui.add(id, Label::new("Settings of this group."));
        id
    });

    move |ui, event| {
        if event.action == Action::Open(true) {
            close_others(ui, &group, event.source);
        }
    }
}
