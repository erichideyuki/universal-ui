// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, Label};
use uui_core::{Action, Flex, NodeId, TextRole, Ui, UiEvent};
use uui_inputs::SearchField;
use uui_lists::{List, ListItem};
use uui_navigation::{BarDecl, BarPart, Bg, NavItem, PaneDecl, RailMode, Scaffold, SideBar, ToolBar, ToolItem, WindowFrame};
use uui_overlays::Drawer;

const MAIL: [(&str, &str, &str, &str); 3] = [
    ("Ana Lima", "09:12", "The numbers for March", "Hi! The report is in the shared folder. Could you look at the second table before Friday?"),
    ("Bruno Reis", "Monday", "Lunch on Friday?", "The place by the river has a table for six at noon."),
    ("Clara Dias", "12 May", "Photos of the trip", "I put the good ones first. The last ten are all clouds."),
];

fn folders() -> SideBar {
    let items = vec![NavItem::new(Icon::Inbox, "Inbox").count("3"), NavItem::new(Icon::Star, "Starred"), NavItem::new(Icon::Trash, "Trash")];
    SideBar::new("Folders", items).expanded().selected(0)
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // A card is where most frames have their buttons, so those have a title bar of their own. In the others (macOS),
    // the first row is 48 of the bars and 8 above and below.
    let window = ui.add(at, WindowFrame::new("Mail").row(64));
    ui.set_grow(window, 1);
    let screen = ui.add(window, Scaffold::new()
        .rail(RailMode::Expanded)
        .rail_background(Bg::Transparent) // side bar and window are one surface
        .spacing(8)
        .pane(PaneDecl::card().flush().width(300).limits(240, 380))
        .pane(PaneDecl::card())
        .appbar(BarDecl::new().height(48))
        .appbar(BarDecl::new().height(48)));

    Scaffold::set_rail(ui, screen, folders());
    Scaffold::set_bar(ui, screen, 0, BarPart::Center, SearchField::new("Search mail"));
    Scaffold::set_bar(ui, screen, 1, BarPart::Start, ToolBar::new("Message", vec![
        ToolItem::new(1, Icon::Reply, "Reply"),
        ToolItem::new(2, Icon::Trash, "Delete"),
    ]).bare());

    // A narrow window has one pane at a time: the message, and from it back to the list.
    Scaffold::set_back(ui, screen);
    ui.get_mut::<Scaffold>(screen).unwrap().set_active(1);

    let mail = MAIL.map(|(from, date, subject, _)| ListItem::new(from).strong().trailing(date).secondary(subject));
    let list = Scaffold::set_pane(ui, screen, 0, List::new(mail).named("Messages").selected(0).frameless());
    let page = Scaffold::set_pane(ui, screen, 1, Flex::column().gap(8).pad(8));
    let subject = ui.add(page, Label::new(MAIL[0].2).role(TextRole::Title).heading().wrap());
    let text = ui.add(page, Label::new(MAIL[0].3).wrap());

    move |ui, event| match event.action {
        Action::Select(i) if event.source == list => {
            ui.get_mut::<Label>(subject).unwrap().set_text(MAIL[i].2);
            ui.get_mut::<Label>(text).unwrap().set_text(MAIL[i].3);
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
