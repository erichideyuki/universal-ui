// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{Align, Flex, NodeId, Ui, UiEvent};
use uui_navigation::{NavItem, NavigationBar, SideBar, TaskGroup, TaskItem, TaskPane};

fn items() -> Vec<NavItem> {
    vec![
        NavItem::new(Icon::Inbox, "Inbox").badge("3"),
        NavItem::new(Icon::Star, "Starred"),
        NavItem::new(Icon::Trash, "Trash"),
    ]
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flex::row().align(Align::Stretch).gap(24).height(260));
    ui.add(row, SideBar::new("Folders", items()).expanded());
    ui.add(row, SideBar::new("Folders, narrow", items()).rail());
    ui.add(row, TaskPane::new("Tasks", vec![
        TaskGroup::new("File tasks", vec![TaskItem::new(1, "Rename").icon(Icon::Edit), TaskItem::new(2, "Copy").icon(Icon::Copy)]).open(true),
        TaskGroup::new("Details", vec![TaskItem::new(3, "Properties")]).open(false),
    ]));
    ui.add(at, NavigationBar::new("Sections", items()));

    |_, _| {}
}
