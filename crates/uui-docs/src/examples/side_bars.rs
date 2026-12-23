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

/// Folders with levels: the ones with `expanded` fold what is below them.
fn tree() -> Vec<NavItem> {
    vec![
        NavItem::section("Mail").expanded(true),
        NavItem::new(Icon::Inbox, "Inbox").level(1).count("12").expanded(true),
        NavItem::new(Icon::Folder, "Work").level(2).count("9"),
        NavItem::new(Icon::Folder, "Family").level(2).count("3"),
        NavItem::new(Icon::Star, "Starred").level(1),
        NavItem::section("Tags").expanded(false),
        NavItem::new(Icon::Bell, "Later").level(1),
    ]
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flex::row().align(Align::Stretch).gap(24).height(330));
    ui.add(row, SideBar::new("Folders", tree()).expanded().selected(1));
    ui.add(row, SideBar::new("Folders, narrow", items()).rail().selected(0));
    ui.add(row, TaskPane::new("Tasks", vec![
        TaskGroup::new("File tasks", vec![TaskItem::new(1, "Rename").icon(Icon::Edit), TaskItem::new(2, "Copy").icon(Icon::Copy)]).open(true),
        TaskGroup::new("Details", vec![TaskItem::new(3, "Properties")]).open(false),
    ]));
    ui.add(at, NavigationBar::new("Sections", items()).selected(0));

    |_, _| {}
}
