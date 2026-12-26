// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{FabKind, Flex, Justify, NodeId, Ui, UiEvent};
use uui_overlays::{FabMenu, MenuEntry};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let actions = || {
        vec![
            MenuEntry::new(1, "Message").icon(Icon::Chat),
            MenuEntry::new(2, "Appointment").icon(Icon::Calendar),
            MenuEntry::new(3, "Folder").icon(Icon::Folder),
        ]
    };
    // At the foot, where there is room over them for the actions.
    let row = ui.add(at, Flex::row().pad_sides([0, 200, 0, 0]).justify(Justify::SpaceBetween));
    ui.add(row, FabMenu::new(Icon::Edit, "Write", actions()).kind(FabKind::TertiaryContainer));
    ui.add(row, FabMenu::new(Icon::Plus, "Make something new", actions()));

    |_, _| {}
}
