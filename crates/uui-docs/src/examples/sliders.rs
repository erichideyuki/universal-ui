// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Label, Slider};
use uui_core::{Action, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let label = ui.add(at, Label::new("Volume: 40"));
    ui.add(at, Slider::new("Volume", 0, 100).value(40).width(280));

    move |ui, event| {
        if let Action::Value(v) = event.action {
            ui.get_mut::<Label>(label).unwrap().set_text(&format!("Volume: {v}"));
        }
    }
}
