// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, Label};
use uui_core::{Action, Flow, NodeId, Ui, UiEvent};
use uui_overlays::{MenuButton, MenuEntry};

fn entries() -> Vec<MenuEntry> {
    vec![
        MenuEntry::new(1, "New").icon(Icon::Plus).shortcut("Ctrl+N"),
        MenuEntry::new(2, "Open…").icon(Icon::Folder).shortcut("Ctrl+O"),
        MenuEntry::new(0, "Send to").submenu(vec![MenuEntry::new(3, "Printer"), MenuEntry::new(4, "Phone")]),
        MenuEntry::separator(),
        MenuEntry::new(5, "Word wrap").checked(true),
        MenuEntry::new(6, "Undo").enabled(false),
    ]
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, MenuButton::new("File", entries()));
    ui.add(row, MenuButton::overflow("More", entries()));
    // the older look, where the theme has two
    ui.add(row, MenuButton::new("Baseline", entries()).baseline(true));
    let label = ui.add(at, Label::new("Nothing chosen"));

    move |ui, event| {
        if let Action::Command(n) = event.action {
            ui.get_mut::<Label>(label).unwrap().set_text(&format!("Command {n}"));
        }
    }
}
