// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, Label};
use uui_core::{Action, CardKind, ColorRole, Flex, Flow, NodeId, Scroll, TextRole, Ui, UiEvent};
use uui_inputs::{Chip, SearchField};
use uui_lists::{List, ListItem};
use uui_navigation::{BarDecl, BarPart, Bg, Breadcrumb, NavItem, PaneDecl, RailMode, Scaffold, SideBar, ToolBar, ToolItem, WindowFrame};
use uui_overlays::Drawer;
use uui_surfaces::Card;

fn places() -> SideBar {
    SideBar::new("Places", vec![
        NavItem::new(Icon::Folder, "Home"),
        NavItem::new(Icon::Clock, "Recent"),
        NavItem::new(Icon::Star, "Starred"),
        NavItem::section("Pinned"),
        NavItem::new(Icon::Article, "Documents"),
        NavItem::new(Icon::Video, "Videos"),
        NavItem::new(Icon::Trash, "Trash"),
    ]).expanded().selected(4)
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let window = ui.add(at, WindowFrame::new("Files"));
    ui.set_grow(window, 1);
    let screen = ui.add(window, Scaffold::new()
        .rail(RailMode::Expanded)
        .rail_background(Bg::Transparent) // side bar and window are one surface
        .spacing(8)
        .pane(PaneDecl::card())
        .appbar(BarDecl::new().above())); // over the card, beside the window buttons

    Scaffold::set_rail(ui, screen, places());
    Scaffold::set_bar(ui, screen, 0, BarPart::Start, ToolBar::new("History", vec![
        ToolItem::new(1, Icon::Back, "Back"),
        ToolItem::new(2, Icon::Forward, "Forward").enabled(false),
    ]).bare());
    Scaffold::set_bar(ui, screen, 0, BarPart::Start, Breadcrumb::new("Path", &["Home", "Documents", "Garden"]));
    Scaffold::set_bar(ui, screen, 0, BarPart::Center, SearchField::new("Search in Garden"));

    let scroll = Scaffold::set_pane(ui, screen, 0, Scroll::new());
    let page = ui.add(scroll, Flex::column().gap(12).pad(8));
    let title = ui.add(page, Flex::column());
    ui.add(title, Label::new("Garden").role(TextRole::Headline).heading());
    ui.add(title, Label::new("9 items, 210 MB").role(TextRole::Small).color(ColorRole::TextDim));
    let chips = ui.add(page, Flow { gap: 8 });
    for (i, name) in ["All", "Folders", "Pictures", "Documents"].into_iter().enumerate() {
        ui.add(chips, Chip::new(name).filter(i == 0));
    }

    ui.add(page, Label::new("Folders").role(TextRole::Strong).heading());
    let folders = ui.add(page, Flow { gap: 12 });
    for (name, size) in [("Seeds", "12 items"), ("Plans", "4 items"), ("Photos", "88 items"), ("Receipts", "31 items")] {
        let card = ui.add(folders, Card::new(CardKind::Filled).clickable(name));
        let text = ui.add(card, Flex::column().width(116));
        ui.add(text, Label::new(name).role(TextRole::Strong));
        ui.add(text, Label::new(size).role(TextRole::Small).color(ColorRole::TextDim));
    }

    ui.add(page, Label::new("Recent files").role(TextRole::Strong).heading());
    let files = [("Watering.txt", "Today", Icon::Article), ("Fence.png", "Yesterday", Icon::Palette), ("Costs.csv", "Monday", Icon::Grid)];
    ui.add(page, List::new(files.map(|(name, date, icon)| ListItem::new(name).icon(icon).trailing(date))).named("Recent files").frameless());

    move |ui, event| {
        // In a narrow window the side bar has no room, and opens over the screen.
        if event.action == Action::Command(Scaffold::TOGGLE) && Scaffold::toggle_rail(ui, screen) {
            let drawer = Drawer::new("Places").show(ui);
            ui.add(drawer, places());
        }
    }
}
