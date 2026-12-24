// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Label, LoadingIndicator, Slider};
use uui_core::{Action, Flow, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // A wait of a few seconds, with a container over contents, and larger in a larger window.
    let row = ui.add(at, Flow { gap: 24 });
    ui.add(row, LoadingIndicator::new("Loading"));
    ui.add(row, LoadingIndicator::new("Loading").contained());
    ui.add(row, LoadingIndicator::new("Loading").size(24));
    ui.add(row, LoadingIndicator::new("Loading").contained().size(96));

    // How far a list was pulled, before it loads again.
    ui.add(at, Label::new("Pull to refresh"));
    ui.add(at, Slider::new("Pull", 0, 1000).value(500).width(280));
    let pull = ui.add(at, LoadingIndicator::new("Pull").contained().value(500));

    move |ui, event| {
        if let Action::Value(v) = event.action {
            ui.get_mut::<LoadingIndicator>(pull).unwrap().set_value(Some(v as u16));
        }
    }
}
