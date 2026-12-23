// SPDX-License-Identifier: MPL-2.0

//! What the bars, the tabs and the window tell assistive technology, and what
//! they do when it asks.

use uui_controls::{Button, Icon};
use uui_core::*;
use uui_navigation::*;
use uui_overlays::MenuEntry;
use uui_testkit::{Plain, assert_accessible, ui};

fn window(root: impl Widget, size: (i32, i32)) -> Ui {
    ui(Box::new(Plain::default()), Box::new(Plain::default()), size, root)
}

fn one(widget: impl Widget, size: (i32, i32)) -> (Ui, NodeId) {
    let mut ui = window(Flex::column(), size);
    let id = ui.add(ui.root(), widget);
    ui.layout();
    ui.focus_on(Some(id));
    assert_accessible(&mut ui);
    (ui, id)
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    core::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn named(ui: &mut Ui, role: Role, name: &str) -> AccessNode {
    ui.access().into_iter().find(|n| n.access.role == role && n.access.name == name).unwrap_or_else(|| panic!("no {role:?} {name}"))
}

fn focused(ui: &mut Ui) -> Option<String> {
    ui.access().into_iter().find(|n| n.focused && n.item.is_some()).map(|n| n.access.name)
}

#[test]
fn tabs_and_the_panel_of_the_chosen_one() {
    let (mut ui, id) = one(Tabs::new(&["General", "View"]).named("Settings"), (300, 200));
    let first = Tabs::add_panel(&mut ui, id, Button::new("in general"));
    Tabs::add_panel(&mut ui, id, Button::new("in view"));
    assert_accessible(&mut ui);
    let list = named(&mut ui, Role::TabList, "Settings");
    let panel = named(&mut ui, Role::TabPanel, "General");
    assert_eq!((panel.depth, named(&mut ui, Role::Button, "in general").depth), (list.depth + 1, list.depth + 2));
    assert!(ui.get::<Button>(first).is_some(), "the app gets its own widget");
    // the arrows choose, and so does the focus
    assert!(ui.access_do(id, Some(1), AccessAction::Focus));
    assert_eq!((actions(&mut ui), focused(&mut ui).as_deref()), (vec![Action::Select(1)], Some("View")));
    named(&mut ui, Role::TabPanel, "View");
    assert_accessible(&mut ui);
}

fn tools() -> ToolBar {
    let button = |n, name| ToolItem::new(n, Icon::File, name);
    ToolBar::new("Edit", vec![button(1, "Cut"), button(2, "Copy").enabled(false), ToolItem::separator(), button(3, "Bold").checked(true), button(4, "Send")])
}

#[test]
fn a_tool_bar_and_what_does_not_fit() {
    let (mut ui, id) = one(tools(), (300, 100));
    assert_eq!(named(&mut ui, Role::Button, "Bold").access.checked, Some(Checked::On));
    assert!(ui.access_do(id, Some(3), AccessAction::Focus));
    assert_eq!(focused(&mut ui).as_deref(), Some("Bold"));
    assert!(actions(&mut ui).is_empty());
    assert!(!ui.access_do(id, Some(1), AccessAction::Focus), "disabled");
    assert!(ui.access_do(id, Some(3), AccessAction::Activate));
    assert_eq!((actions(&mut ui), named(&mut ui, Role::Button, "Bold").access.checked), (vec![Action::Command(3)], Some(Checked::Off)));

    ui.env.words.more = "Mais".into();
    ui.resize(80, 100);
    assert_accessible(&mut ui);
    let more = named(&mut ui, Role::Button, "Mais");
    assert_eq!((more.access.popup, more.access.expanded), (Some(Popup::Menu), Some(false)));
    assert!(ui.access_do(id, more.item, AccessAction::Expand));
    assert_eq!((ui.layer_count(), named(&mut ui, Role::Button, "Mais").access.expanded), (1, Some(true)));
    assert_accessible(&mut ui);
    assert!(ui.access_do(id, more.item, AccessAction::Collapse));
    assert_eq!((ui.layer_count(), named(&mut ui, Role::Button, "Mais").access.expanded), (0, Some(false)));
}

#[test]
fn a_menu_bar_has_a_name_and_opens_when_asked() {
    let menus = || MenuBar::new(vec![Menu::new("File", vec![MenuEntry::new(1, "Open")]), Menu::new("Edit", vec![MenuEntry::new(2, "Cut")])]);
    let (mut ui, id) = one(menus(), (300, 200));
    let bar = named(&mut ui, Role::MenuBar, "Application").access;
    assert_eq!(bar.vertical, Some(false));
    let edit = named(&mut ui, Role::MenuItem, "Edit");
    assert_eq!((edit.access.popup, edit.access.expanded, edit.access.position), (Some(Popup::Menu), Some(false), Some((2, 2))));
    assert!(ui.access_do(id, edit.item, AccessAction::Focus));
    assert_eq!((focused(&mut ui).as_deref(), ui.layer_count()), (Some("Edit"), 0));
    assert!(ui.access_do(id, edit.item, AccessAction::Expand));
    assert_eq!((named(&mut ui, Role::MenuItem, "Edit").access.expanded, focused(&mut ui).as_deref()), (Some(true), Some("Cut")));
    assert_accessible(&mut ui);
    assert!(ui.access_do(id, edit.item, AccessAction::Collapse));
    assert_eq!((ui.layer_count(), named(&mut ui, Role::MenuItem, "Edit").access.expanded), (0, Some(false)));
    let (mut ui, _) = one(menus().named("Editor"), (300, 200));
    named(&mut ui, Role::MenuBar, "Editor");
}

#[test]
fn a_path_marks_the_current_level() {
    let (mut ui, id) = one(Breadcrumb::new("Path", &["Home", "Projects", "universal"]), (400, 80));
    let current: Vec<(String, bool)> = ui.access().into_iter().filter(|n| n.access.role == Role::Link).map(|n| (n.access.name, n.access.current)).collect();
    assert_eq!(current, [("Home".into(), false), ("Projects".into(), false), ("universal".into(), true)]);
    assert!(ui.access_do(id, Some(1), AccessAction::Focus));
    assert_eq!((focused(&mut ui).as_deref(), actions(&mut ui).len()), (Some("Home"), 0));
    ui.resize(150, 200);
    assert_accessible(&mut ui);
    let more = named(&mut ui, Role::Button, "More");
    assert_eq!((more.access.popup, more.access.expanded), (Some(Popup::Menu), Some(false)));
    assert!(ui.access_do(id, more.item, AccessAction::Expand));
    named(&mut ui, Role::MenuItem, "Home");
    assert!(ui.access_do(id, more.item, AccessAction::Collapse));
    assert_eq!(ui.layer_count(), 0);
}

fn folders() -> Vec<NavItem> {
    vec![
        NavItem::section("Folders"),
        NavItem::new(Icon::Inbox, "Inbox").level(1).badge("3"),
        NavItem::new(Icon::Folder, "Work").level(1).count("9").expanded(false),
        NavItem::new(Icon::Folder, "Reports").level(2),
        NavItem::new(Icon::Folder, "Trash").level(1).enabled(false),
    ]
}

#[test]
fn a_side_bar_with_levels_is_a_tree() {
    let (mut ui, id) = one(SideBar::new("Places", folders()).expanded().selected(1), (300, 300));
    let inbox = named(&mut ui, Role::TreeItem, "Inbox").access;
    assert_eq!((inbox.current, inbox.selected, inbox.level, inbox.position, &*inbox.description), (true, Some(true), Some(2), Some((1, 3)), "3"));
    let title = named(&mut ui, Role::TreeItem, "Folders").access;
    assert_eq!((title.level, title.position, title.disabled), (Some(1), None, true));
    assert!(ui.access_do(id, Some(2), AccessAction::Focus));
    assert_eq!((focused(&mut ui).as_deref(), ui.get::<SideBar>(id).unwrap().current()), (Some("Work"), Some(1)));
    assert!(ui.access_do(id, Some(2), AccessAction::Expand));
    assert_eq!(actions(&mut ui), [Action::Open(true)]);
    assert_eq!(named(&mut ui, Role::TreeItem, "Reports").access.level, Some(3));
    assert!(ui.access_do(id, Some(2), AccessAction::Collapse));
    assert!(!ui.access_do(id, Some(1), AccessAction::Expand), "nothing to open");
    assert!(!ui.access_do(id, Some(4), AccessAction::Focus), "disabled");
    assert_accessible(&mut ui);
}

#[test]
fn flat_destinations_are_links() {
    let places = || vec![NavItem::section("Mail"), NavItem::new(Icon::Inbox, "Inbox"), NavItem::new(Icon::Star, "Starred"), NavItem::new(Icon::File, "Drafts")];
    let (mut ui, id) = one(SideBar::new("Places", places()).expanded().selected(2), (300, 60));
    // the focus went to the chosen one, and the title is out of view
    assert!(ui.access_do(id, Some(0), AccessAction::Reveal));
    named(&mut ui, Role::Heading, "Mail");
    assert_eq!(named(&mut ui, Role::Navigation, "Places").access.active_item, Some(2));
    assert!(!ui.access().iter().any(|n| n.access.name == "Drafts"), "out of view");
    assert!(ui.access_do(id, Some(3), AccessAction::Reveal));
    assert_eq!(named(&mut ui, Role::Link, "Drafts").access.position, Some((3, 3)));
    assert!(named(&mut ui, Role::Link, "Starred").access.current);
    assert_accessible(&mut ui);

    let (mut ui, id) = one(NavigationBar::new("Main", places()).selected(1), (300, 80));
    assert!(named(&mut ui, Role::Link, "Inbox").access.current);
    assert!(ui.access_do(id, Some(3), AccessAction::Focus));
    assert_eq!((focused(&mut ui).as_deref(), actions(&mut ui).len()), (Some("Drafts"), 0));
}

#[test]
fn a_task_pane_folds_when_asked() {
    let groups = vec![TaskGroup::new("File tasks", (0..6).map(|i| TaskItem::new(i, &format!("Task {i}"))).collect()), TaskGroup::new("Details", vec![TaskItem::new(9, "Properties")]).open(false)];
    let (mut ui, id) = one(TaskPane::new("Tasks", groups), (260, 100));
    assert_eq!(named(&mut ui, Role::ToolBar, "Tasks").access.vertical, Some(true));
    assert_eq!(named(&mut ui, Role::Button, "File tasks").access.expanded, Some(true));
    // "Details" is out of view, and is reached by its index
    assert!(ui.access_do(id, Some(7), AccessAction::Focus));
    assert_eq!(focused(&mut ui).as_deref(), Some("Details"));
    assert!(ui.access_do(id, Some(7), AccessAction::Expand));
    assert_eq!(actions(&mut ui), [Action::Open(true)]);
    assert!(!ui.access_do(id, Some(8), AccessAction::Expand), "a command");
    assert_accessible(&mut ui);
}

#[test]
fn a_status_bar_tells_its_changes() {
    let mut ui = window(StatusBar::new("Ready"), (300, 40));
    let root = ui.root();
    ui.get_mut::<StatusBar>(root).unwrap().set_text(0, "Saved");
    assert_eq!(named(&mut ui, Role::Status, "Saved").access.live, Some(Live::Polite));
}

#[test]
fn the_window_its_buttons_and_the_named_panes() {
    let mut ui = window(WindowFrame::new("Mail"), (700, 400));
    ui.env.words.close = "Fechar".into();
    ui.env.words.toggle_navigation = "Navegação".into();
    let frame = ui.root();
    let screen = ui.add(frame, Scaffold::new().rail(RailMode::Expanded).pane(PaneDecl::new()).appbar(BarDecl::new()));
    Scaffold::set_rail(&mut ui, screen, SideBar::new("Places", folders()));
    let content = Scaffold::set_named_pane(&mut ui, screen, 0, "Messages", Button::new("Reply"));
    assert_accessible(&mut ui);
    named(&mut ui, Role::Window, "Mail");
    let pane = named(&mut ui, Role::Group, "Messages");
    assert_eq!(named(&mut ui, Role::Button, "Reply").depth, pane.depth + 1);
    assert_eq!(ui.rect(content), pane.rect);
    let toggle = named(&mut ui, Role::Button, "Navegação");
    assert_eq!(toggle.access.expanded, Some(true));
    assert!(ui.access_do(toggle.id, None, AccessAction::Expand) && actions(&mut ui).is_empty(), "it is open already");
    assert!(ui.access_do(toggle.id, None, AccessAction::Collapse));
    assert_eq!(actions(&mut ui), [Action::Command(Scaffold::TOGGLE)]);
    Scaffold::toggle_rail(&mut ui, screen);
    assert_eq!(named(&mut ui, Role::Button, "Navegação").access.expanded, Some(false));
    let close = named(&mut ui, Role::Button, "Fechar");
    assert!(ui.access_do(close.id, close.item, AccessAction::Activate));
    assert_eq!(actions(&mut ui), [Action::Command(WindowFrame::CLOSE)]);
    assert_accessible(&mut ui);
}
