// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Avatar, Badge, Divider};
use uui_core::{Flow, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 12 });
    ui.add(row, Badge::new("3"));
    ui.add(row, Badge::new("99+"));
    ui.add(row, Badge::dot("New messages"));
    ui.add(at, Divider::new());
    let row = ui.add(at, Flow { gap: 12 });
    for name in ["Ana Lima", "Bruno Reis", "Clara"] {
        ui.add(row, Avatar::new(name));
    }

    |_, _| {}
}
