// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Label};
use uui_core::{Action, Flow, NodeId, Ui, UiEvent};
use uui_overlays::Snackbar;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, Button::new("Delete message").command(1));
    let label = ui.add(at, Label::new("1 message"));

    move |ui, event| {
        let text = match event.action {
            Action::Command(1) => {
                Snackbar::new("Message deleted").action(2, "Undo").show(ui);
                "0 messages"
            }
            Action::Command(2) => "1 message",
            _ => return,
        };
        ui.get_mut::<Label>(label).unwrap().set_text(text);
    }
}
