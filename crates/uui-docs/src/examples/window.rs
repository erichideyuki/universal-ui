// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{Action, Align, Flex, NodeId, Ui, UiEvent};
use uui_lists::{Column, Table, Tree, TreeNode};
use uui_navigation::{Menu, MenuBar, StatusBar, ToolBar, ToolItem, WindowFrame};
use uui_overlays::MenuEntry;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let window = ui.add(at, WindowFrame::new("Documents"));
    ui.set_grow(window, 1);
    let content = ui.add(window, Flex::column());
    ui.add(content, MenuBar::new(vec![
        Menu::new("File", vec![MenuEntry::new(1, "New folder").icon(Icon::Folder), MenuEntry::separator(), MenuEntry::new(2, "Close")]),
        Menu::new("Edit", vec![MenuEntry::new(3, "Copy").shortcut("Ctrl+C"), MenuEntry::new(4, "Paste").shortcut("Ctrl+V").enabled(false)]),
        Menu::new("View", vec![MenuEntry::new(5, "Details").checked(true)]),
    ]));
    ui.add(content, ToolBar::new("Standard", vec![
        ToolItem::new(6, Icon::Back, "Back"),
        ToolItem::new(7, Icon::Forward, "Forward").enabled(false),
        ToolItem::separator(),
        ToolItem::new(1, Icon::Folder, "New folder"),
        ToolItem::new(3, Icon::Copy, "Copy"),
    ]));

    let body = ui.add(content, Flex::row().align(Align::Stretch).gap(4));
    ui.set_grow(body, 1);
    let folders = TreeNode::new(1, "Documents").icon(Icon::Folder).expanded(true).child(TreeNode::new(2, "Work").icon(Icon::Folder)).child(TreeNode::new(3, "Personal").icon(Icon::Folder));
    let tree = ui.add(body, Tree::new(vec![folders]).named("Folders").selected(1));
    ui.set_grow(tree, 1);
    let files = Table::new(vec![Column::new("Name", 130).sortable(true), Column::new("Size", 80).align(Align::End)]).named("Files");
    let files = ui.add(body, files.row(["Budget", "48 KB"]).row(["Contract", "112 KB"]).row(["Report", "640 KB"]));
    ui.set_grow(files, 2);
    ui.add(content, StatusBar::new("3 items").field("800 KB", Some(80)).grip());

    // The host does what the caption buttons ask; here, only their look changes.
    move |ui, event| {
        let maximized = match event.action {
            Action::Command(WindowFrame::MAXIMIZE) => true,
            Action::Command(WindowFrame::RESTORE) => false,
            _ => return,
        };
        ui.get_mut::<WindowFrame>(window).unwrap().set_maximized(maximized);
    }
}
