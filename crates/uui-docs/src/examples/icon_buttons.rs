// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, IconButton, ToolGroup};
use uui_core::{ButtonSize, Flow, IconButtonKind, IconButtonWidth, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, IconButton::new(Icon::Search, "Search"));
    ui.add(row, IconButton::new(Icon::Edit, "Edit").kind(IconButtonKind::Filled));
    ui.add(row, IconButton::new(Icon::Folder, "Open").kind(IconButtonKind::Tonal));
    ui.add(row, IconButton::new(Icon::Trash, "Delete").kind(IconButtonKind::Outlined));

    // Toggles: the button keeps its own state.
    let row = ui.add(at, Flow { gap: 8 });
    let group = ui.add(row, ToolGroup::new("Message"));
    ui.add(group, IconButton::new(Icon::Star, "Star").toggle(true));
    ui.add(group, IconButton::new(Icon::Mute, "Mute").toggle(false));
    ui.add(row, IconButton::new(Icon::Star, "Favourite").kind(IconButtonKind::Filled).toggle(true));
    ui.add(row, IconButton::new(Icon::Bell, "Alerts").kind(IconButtonKind::Filled).toggle(false));

    // Widths, and sizes.
    let row = ui.add(at, Flow { gap: 8 });
    for (width, name) in [(IconButtonWidth::Narrow, "Narrow"), (IconButtonWidth::Default, "Usual"), (IconButtonWidth::Wide, "Wide")] {
        ui.add(row, IconButton::new(Icon::Gear, name).kind(IconButtonKind::Tonal).width(width));
    }
    for (size, name) in [(ButtonSize::XSmall, "Extra small"), (ButtonSize::Medium, "Medium"), (ButtonSize::Large, "Large")] {
        ui.add(row, IconButton::new(Icon::Gear, name).kind(IconButtonKind::Tonal).size(size).square());
    }

    |_, _| {}
}
