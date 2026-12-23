// SPDX-License-Identifier: MPL-2.0

//! What menus, lists, dialogs and messages tell assistive technology, and what
//! they do when it asks.

use uui_controls::ListItem;
use uui_core::*;
use uui_overlays::*;
use uui_testkit::{Plain, assert_accessible, ui};

fn screen() -> Ui {
    ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 300), Flex::column().align(Align::Start).pad(10))
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    core::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn named(ui: &mut Ui, role: Role, name: &str) -> AccessNode {
    ui.access().into_iter().find(|n| n.access.role == role && n.access.name == name).unwrap_or_else(|| panic!("no {role:?} {name}"))
}

fn entries() -> Vec<MenuEntry> {
    vec![
        MenuEntry::new(1, "Save").shortcut("Ctrl+S"),
        MenuEntry::new(2, "Wrap lines").checked(true),
        MenuEntry::separator(),
        MenuEntry::new(3, "Recent").submenu(vec![MenuEntry::new(31, "a.txt")]),
    ]
}

#[test]
fn a_menu_button_and_its_menu() {
    let mut ui = screen();
    let button = ui.add(ui.root(), MenuButton::new("File", entries()));
    ui.layout();
    let told = |ui: &mut Ui| {
        let a = named(ui, Role::Button, "File").access;
        (a.popup, a.expanded)
    };
    assert_eq!(told(&mut ui), (Some(Popup::Menu), Some(false)));
    assert!(ui.access_do(button, None, AccessAction::Expand));
    assert_eq!(told(&mut ui), (Some(Popup::Menu), Some(true)));
    assert_accessible(&mut ui);
    let menu = named(&mut ui, Role::Menu, "File");
    assert_eq!(menu.access.vertical, Some(true));
    let save = named(&mut ui, Role::MenuItem, "Save").access;
    assert_eq!((&*save.shortcut, save.value, save.popup, save.expanded, save.position), ("Ctrl+S", None, None, None, Some((1, 3))));
    assert_eq!(named(&mut ui, Role::MenuItem, "Wrap lines").access.checked, Some(Checked::On));
    let recent = named(&mut ui, Role::MenuItem, "Recent");
    assert_eq!((recent.access.popup, recent.access.expanded), (Some(Popup::Menu), Some(false)));

    assert!(ui.access_do(menu.id, Some(0), AccessAction::Focus));
    assert!(named(&mut ui, Role::MenuItem, "Save").focused);
    assert!(!ui.access_do(menu.id, Some(0), AccessAction::Expand), "a command does not open");
    assert!(ui.access_do(menu.id, recent.item, AccessAction::Expand));
    assert_eq!((ui.layer_count(), named(&mut ui, Role::MenuItem, "Recent").access.expanded), (2, Some(true)));
    assert!(ui.access_do(menu.id, recent.item, AccessAction::Collapse));
    assert_eq!((ui.layer_count(), named(&mut ui, Role::MenuItem, "Recent").access.expanded), (1, Some(false)));
    assert!(ui.access_do(button, None, AccessAction::Collapse));
    assert_eq!((ui.layer_count(), told(&mut ui).1), (0, Some(false)));
    assert!(actions(&mut ui).is_empty());
}

#[test]
fn a_context_menu_without_a_name_has_one_in_the_language_of_the_app() {
    let mut ui = screen();
    ui.env.words.context_menu = "Contexto".into();
    let id = ui.open_layer(Box::new(MenuPopup::new((0..40).map(|i| MenuEntry::new(i, &format!("Entry {i}"))).collect())), MenuPopup::layer_at(20, 20), None);
    named(&mut ui, Role::Menu, "Contexto");
    assert_accessible(&mut ui);
    assert!(ui.access_do(id, Some(39), AccessAction::Focus));
    assert!(named(&mut ui, Role::MenuItem, "Entry 39").focused, "it scrolled");
    assert_accessible(&mut ui);
}

#[test]
fn a_list_of_options() {
    let options = (0..30).map(|i| ListItem { secondary: Some("detail".into()), enabled: i != 3, ..ListItem::new(&format!("Option {i}")) });
    let mut ui = screen();
    let id = ui.open_layer(Box::new(PopupList::new(options).selected(Some(1)).named("Size")), PopupList::layer([20, 20, 200, 40], false), None);
    assert_accessible(&mut ui);
    let list = named(&mut ui, Role::List, "Size").access;
    assert_eq!((list.active_item, list.vertical), (Some(1), Some(true)));
    let one = named(&mut ui, Role::ListItem, "Option 1").access;
    assert_eq!((one.selected, one.position, &*one.description), (Some(true), Some((2, 30)), "detail"));
    assert!(!ui.access_do(id, Some(3), AccessAction::Focus), "disabled");
    assert!(ui.access_do(id, Some(20), AccessAction::Focus));
    assert!(named(&mut ui, Role::ListItem, "Option 20").focused);
    assert!(actions(&mut ui).is_empty());
    assert!(ui.access_do(id, Some(20), AccessAction::Activate));
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Select(20)], 0));
}

#[test]
fn a_dialog_is_modal_and_tells_its_message() {
    for shape in [DialogShape::WindowsClassic, DialogShape::Windows, DialogShape::Macos, DialogShape::Gnome, DialogShape::Kde, DialogShape::Ios] {
        let mut ui = screen();
        ui.env.words.close = "Fechar".into();
        let dialog = Dialog::new("Delete it?", "It is not coming back.").shape(shape).icon(uui_controls::Icon::File);
        let nodes = dialog.button(1, "Delete", ButtonRole::Destructive).button(2, "Cancel", ButtonRole::Cancel).show(&mut ui);
        assert_accessible(&mut ui);
        let told = named(&mut ui, Role::Dialog, "Delete it?").access;
        assert_eq!((&*told.description, told.value, told.modal), ("It is not coming back.", None, true), "{shape:?}");
        named(&mut ui, Role::Text, "It is not coming back.");
        let close = ui.access().into_iter().find(|n| n.access.name == "Fechar");
        assert_eq!(close.is_some(), shape.framed(), "{shape:?}");
        if let Some(close) = close {
            assert!(ui.access_do(nodes.dialog, close.item, AccessAction::Activate));
            assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(2)], 0));
        } else {
            ui.activate_node(nodes.dialog);
            assert_eq!(ui.layer_count(), 1, "{shape:?}");
        }
    }
}

#[test]
fn a_message_without_a_title_names_the_dialog() {
    let mut ui = screen();
    Dialog::new("", "Saved.").button(1, "OK", ButtonRole::Affirmative).show(&mut ui);
    assert!(named(&mut ui, Role::Dialog, "Saved.").access.description.is_empty());
}

#[test]
fn a_snackbar_is_an_alert_with_its_action() {
    let mut ui = screen();
    let id = Snackbar::new("Message archived").action(7, "Undo").show(&mut ui);
    assert_accessible(&mut ui);
    assert_eq!(named(&mut ui, Role::Alert, "Message archived").access.live, Some(Live::Assertive));
    named(&mut ui, Role::Button, "Close");
    let undo = named(&mut ui, Role::Button, "Undo").item;
    let close = named(&mut ui, Role::Button, "Close").item;
    assert!(ui.access_do(id, close, AccessAction::Focus) && !ui.access_do(id, Some(9), AccessAction::Focus));
    assert!(named(&mut ui, Role::Button, "Close").focused);
    assert!(ui.access_do(id, undo, AccessAction::Activate));
    assert_eq!(actions(&mut ui), [Action::Command(7)]);
}

#[test]
fn surfaces_are_dialogs_and_only_the_drawer_is_modal() {
    let mut ui = screen();
    let pop = ui.open_layer(Box::new(Popover::new("Filter")), Popover::layer([20, 20, 60, 40]), None);
    ui.add(pop, DialogButton::new(0, "Unread", ButtonRole::Other));
    assert_accessible(&mut ui);
    assert!(!named(&mut ui, Role::Dialog, "Filter").access.modal);
    ui.close_layer(pop);
    let drawer = Drawer::new("Places").show(&mut ui);
    ui.add(drawer, DialogButton::new(0, "Inbox", ButtonRole::Other));
    assert_accessible(&mut ui);
    assert!(named(&mut ui, Role::Dialog, "Places").access.modal);
}
