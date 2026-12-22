// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, IconButton, ToolGroup};
use uui_core::{Flow, IconButtonKind, NodeId, Ui, UiEvent};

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

    |_, _| {}
}
