// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Icon};
use uui_core::{ButtonKind, ButtonSize, Flow, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, Button::new("Standard"));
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

    // Toggles: the button keeps its own state.
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, Button::new("Favourite").kind(ButtonKind::Filled).icon(Icon::Star).toggle(true));
    ui.add(row, Button::new("Alerts").kind(ButtonKind::Tonal).icon(Icon::Bell).toggle(false));
    ui.add(row, Button::new("Mute").icon(Icon::Mute).square().toggle(false));

    // Sizes, round and square.
    let row = ui.add(at, Flow { gap: 8 });
    for (size, name) in ButtonSize::ALL.into_iter().zip(["Extra small", "Small", "Medium", "Large", "Extra large"]) {
        let button = Button::new(name).kind(ButtonKind::Tonal).icon(Icon::Edit).size(size);
        ui.add(row, if size as usize % 2 == 1 { button.square() } else { button });
    }

    |_, _| {}
}
