// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Icon};
use uui_core::{ButtonKind, Flow, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, Button::new("Save").kind(ButtonKind::Filled).default_button());
    ui.add(row, Button::new("Tonal").kind(ButtonKind::Tonal));
    ui.add(row, Button::new("Outlined").kind(ButtonKind::Outlined));
    ui.add(row, Button::new("Elevated").kind(ButtonKind::Elevated));
    ui.add(row, Button::new("Text").kind(ButtonKind::Text));

    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, Button::new("New folder").icon(Icon::Folder));
    ui.add(row, Button::new("Send").kind(ButtonKind::Filled).icon(Icon::Forward));
    let off = ui.add(row, Button::new("Disabled"));
    ui.set_enabled(off, false);

    |_, _| {}
}
