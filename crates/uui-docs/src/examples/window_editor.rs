// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, Label};
use uui_core::{Action, Flex, NodeId, TextRole, Ui, UiEvent};
use uui_inputs::{SearchField, Select, TextArea, TextField};
use uui_navigation::{BarDecl, BarPart, NavItem, PaneDecl, RailMode, Scaffold, SideBar, ToolBar, ToolItem, WindowFrame};
use uui_overlays::Drawer;

const INSPECTOR: u32 = 10;

fn files() -> SideBar {
    SideBar::new("Files", vec![
        NavItem::new(Icon::Folder, "Report").expanded(true),
        NavItem::new(Icon::Article, "Summary").level(1),
        NavItem::new(Icon::Article, "Method").level(1),
        NavItem::new(Icon::Article, "Results").level(1),
    ]).expanded().selected(1)
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let window = ui.add(at, WindowFrame::new("Report"));
    ui.set_grow(window, 1);
    let screen = ui.add(window, Scaffold::new()
        .rail(RailMode::Expanded)
        .spacing(16)
        .pane(PaneDecl::view().flush().limits(320, 0))
        .pane(PaneDecl::new().divider().width(270)) // the inspector
        .appbar(BarDecl::new().line())
        .appbar(BarDecl::new().line()));

    Scaffold::set_rail(ui, screen, files());
    // The bottom of a window is often off the screen: nothing important only here.
    Scaffold::set_rail_footer(ui, screen, SearchField::new("Filter"));

    Scaffold::set_bar(ui, screen, 0, BarPart::Start, Label::new("Summary").role(TextRole::Strong).heading());
    Scaffold::set_bar(ui, screen, 0, BarPart::End, ToolBar::new("Edit", vec![
        ToolItem::new(1, Icon::Undo, "Undo"),
        ToolItem::new(2, Icon::Redo, "Redo"),
        ToolItem::separator(),
        ToolItem::new(INSPECTOR, Icon::Info, "Inspector"),
    ]).bare());

    let page = Scaffold::set_pane(ui, screen, 0, Flex::column().pad(16));
    ui.add(page, TextArea::new("Text").text("The method worked in three of the four cases.\nThe fourth one needs a second look.").rows(12));
    let form = Scaffold::set_pane(ui, screen, 1, Flex::column().gap(12));
    // Not in the bar: the window buttons are there in some frames.
    ui.add(form, Label::new("Document").role(TextRole::Strong).heading());
    ui.add(form, TextField::new("Title").text("Summary"));
    ui.add(form, TextField::new("Author").text("Ana Lima"));
    ui.add(form, Select::new("Status", ["Draft", "In review", "Final"]).selected(1));

    // A narrow window has one pane at a time, with a button to go back to the page.
    Scaffold::set_back(ui, screen);

    move |ui, event| match event.action {
        Action::Command(INSPECTOR) if ui.get::<Scaffold>(screen).unwrap().is_compact() => {
            Scaffold::set_pane_visible(ui, screen, 1, true);
            ui.get_mut::<Scaffold>(screen).unwrap().set_active(1);
        }
        Action::Command(Scaffold::BACK) => ui.get_mut::<Scaffold>(screen).unwrap().set_active(0),
        // Its button is in the pane that stays, to bring it back.
        Action::Command(INSPECTOR) => {
            let on = !ui.get::<Scaffold>(screen).unwrap().is_pane_visible(1);
            Scaffold::set_pane_visible(ui, screen, 1, on);
        }
        Action::Command(Scaffold::TOGGLE) if Scaffold::toggle_rail(ui, screen) => {
            let drawer = Drawer::new("Files").show(ui);
            ui.add(drawer, files());
        }
        _ => {}
    }
}
