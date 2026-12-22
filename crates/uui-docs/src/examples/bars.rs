// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, Label};
use uui_core::{Action, NodeId, Ui, UiEvent};
use uui_navigation::{Breadcrumb, Menu, MenuBar, StatusBar, ToolBar, ToolItem};
use uui_overlays::MenuEntry;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    ui.add(at, MenuBar::new(vec![
        Menu::new("File", vec![MenuEntry::new(1, "New").shortcut("Ctrl+N"), MenuEntry::new(2, "Open…").shortcut("Ctrl+O")]),
        Menu::new("Edit", vec![MenuEntry::new(3, "Undo").shortcut("Ctrl+Z"), MenuEntry::separator(), MenuEntry::new(4, "Paste")]),
        Menu::new("View", vec![MenuEntry::new(5, "Status bar").checked(true)]),
    ]));
    // What does not fit goes to a menu at the end.
    ui.add(at, ToolBar::new("Standard", vec![
        ToolItem::new(1, Icon::Plus, "New"),
        ToolItem::new(2, Icon::Folder, "Open"),
        ToolItem::new(6, Icon::Save, "Save"),
        ToolItem::separator(),
        ToolItem::new(3, Icon::Undo, "Undo"),
        ToolItem::new(7, Icon::Redo, "Redo").enabled(false),
        ToolItem::separator(),
        ToolItem::labelled(8, "Share"),
    ]));
    ui.add(at, Breadcrumb::new("Path", &["Computer", "Documents", "Work"]));
    let label = ui.add(at, Label::new("Nothing chosen"));
    ui.add(at, StatusBar::new("Ready").field("Line 1", Some(80)).grip());

    move |ui, event| {
        if let Action::Command(n) = event.action {
            ui.get_mut::<Label>(label).unwrap().set_text(&format!("Command {n}"));
        }
    }
}
