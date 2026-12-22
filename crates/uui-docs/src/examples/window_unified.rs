// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, IconButton, Label};
use uui_core::{Action, Flex, NodeId, TextRole, Ui, UiEvent};
use uui_inputs::SearchField;
use uui_lists::{List, ListItem};
use uui_navigation::{BarDecl, BarPart, NavItem, PaneDecl, RailMode, Scaffold, SideBar, TitleBar, WindowFrame};
use uui_overlays::Drawer;

fn folders() -> SideBar {
    let items = vec![NavItem::new(Icon::Inbox, "Inbox").badge("3"), NavItem::new(Icon::Star, "Starred"), NavItem::new(Icon::Trash, "Trash")];
    SideBar::new("Folders", items).expanded()
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // The panes reach the top of the window; the window buttons sit on the first row.
    let window = ui.add(at, WindowFrame::new("Mail").title_bar(TitleBar::Unified));
    ui.set_grow(window, 1);
    let scaffold = Scaffold::new()
        .title_bar(TitleBar::Unified)
        .rail(RailMode::Expanded)
        .pane(PaneDecl::new().fr(2))
        .pane(PaneDecl::card().fr(3))
        .appbar(BarDecl::new())
        .appbar(BarDecl::new());
    let screen = ui.add(window, scaffold);
    Scaffold::set_rail(ui, screen, folders());

    Scaffold::set_bar(ui, screen, 0, BarPart::Center, SearchField::new("Search mail"));
    Scaffold::set_bar(ui, screen, 1, BarPart::Start, IconButton::new(Icon::Reply, "Reply"));
    Scaffold::set_bar(ui, screen, 1, BarPart::Start, IconButton::new(Icon::Trash, "Delete"));

    let mail = [("Ana Lima", "The numbers for March"), ("Bruno Reis", "Lunch on Friday?"), ("Clara Dias", "Photos of the trip")];
    let list = List::new(mail.map(|(from, subject)| ListItem::new(from).secondary(subject))).named("Messages").selected(0).frameless();
    Scaffold::set_pane(ui, screen, 0, list);
    let text = Scaffold::set_pane(ui, screen, 1, Flex::column().gap(8));
    ui.add(text, Label::new("The numbers for March").role(TextRole::Title).heading().wrap());
    ui.add(text, Label::new("Hi! The report is in the shared folder. Could you look at the second table before Friday?").wrap());

    move |ui, event| {
        // In a narrow window the rail has no room, and opens over the screen.
        if event.action == Action::Command(Scaffold::TOGGLE) && Scaffold::toggle_rail(ui, screen) {
            let drawer = Drawer::new("Folders").show(ui);
            ui.add(drawer, folders());
        }
    }
}
