// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, Label};
use uui_core::{Action, ColorRole, Flex, NodeId, TextRole, Ui, UiEvent};
use uui_lists::{List, ListItem};
use uui_navigation::{BarDecl, BarPart, NavItem, PaneDecl, RailMode, Scaffold, SideBar, StatusBar, ToolBar, ToolItem, WindowFrame};
use uui_overlays::Drawer;

const NOTES: [(&str, &str, &str); 5] = [
    ("Release plan", "10:42", "Three things are left before Friday: the notes, the pictures and the last review."),
    ("Budget", "09:15", "Travel is over by a little; the rest is as planned."),
    ("Interview questions", "Monday", "What did you build last year? What would you do again?"),
    ("Office move", "Sunday", "Boxes arrive on the third. Label the screens."),
    ("Reading list", "12 May", "The report about old hardware, and the one about type."),
];

fn folders() -> SideBar {
    SideBar::new("Folders", vec![
        NavItem::section("Cloud").expanded(true),
        NavItem::new(Icon::Folder, "All notes").level(1).count("24"),
        NavItem::new(Icon::Folder, "Work").level(1).count("5").expanded(true),
        NavItem::new(Icon::Folder, "Meetings").level(2).count("4"),
        NavItem::new(Icon::Trash, "Deleted").level(1).count("2"),
        NavItem::section("Tags").expanded(true),
        NavItem::new(Icon::Star, "Ideas").level(1),
    ]).expanded().selected(2)
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let window = ui.add(at, WindowFrame::new("Notes"));
    ui.set_grow(window, 1);
    // Flat panes, edge to edge, with a line between them.
    let screen = ui.add(window, Scaffold::new()
        .rail(RailMode::Expanded)
        .pane(PaneDecl::view().flush().width(280).limits(220, 400))
        .pane(PaneDecl::view().flush().divider().limits(320, 0))
        .appbar(BarDecl::new().height(40)) // two lines of text
        .appbar(BarDecl::new()));

    Scaffold::set_rail(ui, screen, folders());
    Scaffold::set_rail_bar(ui, screen, ToolBar::new("Folders", vec![ToolItem::new(1, Icon::Plus, "New folder")]).bare());

    // A narrow window has one pane at a time: the note, and from it back to the list.
    Scaffold::set_back(ui, screen);
    ui.get_mut::<Scaffold>(screen).unwrap().set_active(1);

    let title = Scaffold::set_bar(ui, screen, 0, BarPart::Start, Flex::column());
    ui.add(title, Label::new("Work").role(TextRole::Strong).heading());
    ui.add(title, Label::new("5 notes").role(TextRole::Small).color(ColorRole::TextDim));
    Scaffold::set_bar(ui, screen, 1, BarPart::Start, ToolBar::new("Note", vec![ToolItem::new(2, Icon::Edit, "New note")]).bare());
    Scaffold::set_bar(ui, screen, 1, BarPart::End, ToolBar::new("Actions", vec![
        ToolItem::new(3, Icon::Trash, "Delete"),
        ToolItem::separator(), // a new group
        ToolItem::new(4, Icon::Search, "Search"),
    ]).bare());

    let rows = NOTES.map(|(title, date, text)| ListItem::new(title).strong().trailing(date).secondary(text).tertiary(Some(Icon::Folder), "Work"));
    let list = Scaffold::set_pane(ui, screen, 0, List::new(rows).named("Notes").separators().selected(0).frameless());

    // The user drags the line between the two.
    Scaffold::set_resizable(ui, screen, 0, "Width of the list");

    // The status bar belongs to this pane only.
    let page = Scaffold::set_pane(ui, screen, 1, Flex::column());
    let note = ui.add(page, Flex::column().gap(8).pad_sides([24, 8, 24, 16]));
    ui.set_grow(note, 1);
    let heading = ui.add(note, Label::new(NOTES[0].0).role(TextRole::Headline).heading());
    let text = ui.add(note, Label::new(NOTES[0].2).wrap());
    ui.add(page, StatusBar::new("Saved"));

    move |ui, event| match event.action {
        Action::Select(i) if event.source == list => {
            ui.get_mut::<Label>(heading).unwrap().set_text(NOTES[i].0);
            ui.get_mut::<Label>(text).unwrap().set_text(NOTES[i].2);
            ui.get_mut::<Scaffold>(screen).unwrap().set_active(1);
        }
        Action::Command(Scaffold::BACK) => {
            ui.get_mut::<Scaffold>(screen).unwrap().set_active(0);
            ui.get_mut::<List>(list).unwrap().select(&[]);
        }
        // In a narrow window the side bar has no room, and opens over the screen.
        Action::Command(Scaffold::TOGGLE) if Scaffold::toggle_rail(ui, screen) => {
            let drawer = Drawer::new("Folders").show(ui);
            ui.add(drawer, folders());
        }
        _ => {}
    }
}
