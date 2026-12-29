// SPDX-License-Identifier: MPL-2.0

//! Tabs that wait for the keyboard to choose them, tabs with none chosen, and titles of a menu bar that open nothing.

use uui_core::*;
use uui_navigation::*;
use uui_overlays::MenuEntry;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};

const SIZE: (i32, i32) = (400, 200);

fn plain(root: impl Widget) -> Ui {
    ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, root)
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn node(ui: &mut Ui, name: &str) -> AccessNode {
    ui.access().into_iter().find(|n| n.access.name == name).unwrap_or_else(|| panic!("no item {name}"))
}

fn centre(ui: &mut Ui, name: &str) -> (i32, i32) {
    let r = node(ui, name).rect;
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn press_at(ui: &mut Ui, name: &str) {
    let (x, y) = centre(ui, name);
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
    ui.layout();
}

fn tabs() -> (Ui, NodeId) {
    let items = vec![TabItem::new("File").waits(true), TabItem::new("Home"), TabItem::new("View")];
    let mut ui = plain(Flex::column());
    let id = ui.add(ui.root(), Tabs::items(items).selected(1).named("Ribbon"));
    for _ in 0..3 {
        Tabs::add_panel(&mut ui, id, Flex::column());
    }
    ui.layout();
    ui.focus_on(Some(id));
    (ui, id)
}

fn state(ui: &mut Ui, id: NodeId) -> (Option<usize>, usize) {
    let t = ui.get::<Tabs>(id).unwrap();
    (t.chosen(), t.marked())
}

#[test]
fn a_tab_that_waits_is_chosen_only_by_enter_space_or_a_press() {
    let (mut ui, id) = tabs();
    press(&mut ui, Key::Left);
    assert_eq!(state(&mut ui, id), (Some(1), 0));
    assert_eq!(actions(&mut ui), []);
    assert!(node(&mut ui, "File").focused);
    assert_eq!(node(&mut ui, "Home").access.selected, Some(true));
    assert_partial_repaint(&mut ui, SIZE);
    // on to a tab that does not wait, which is chosen, and back over the other one
    press(&mut ui, Key::Right);
    assert_eq!((state(&mut ui, id), actions(&mut ui)), ((Some(1), 1), vec![]));
    press(&mut ui, Key::Right);
    assert_eq!((state(&mut ui, id), actions(&mut ui)), ((Some(2), 2), vec![Action::Select(2)]));
    ui.type_char('f');
    assert_eq!((state(&mut ui, id), actions(&mut ui)), ((Some(2), 0), vec![]));
    for key in [Key::Enter, Key::Space] {
        ui.get_mut::<Tabs>(id).unwrap().set_selected(1);
        ui.layout();
        press(&mut ui, Key::Home);
        press(&mut ui, key);
        assert_eq!((state(&mut ui, id), actions(&mut ui)), ((Some(0), 0), vec![Action::Select(0)]), "{key:?}");
    }
    // assistive technology: the focus waits, the press chooses
    ui.get_mut::<Tabs>(id).unwrap().set_selected(2);
    ui.layout();
    ui.access_do(id, Some(0), AccessAction::Focus);
    assert_eq!((state(&mut ui, id), actions(&mut ui)), ((Some(2), 0), vec![]));
    ui.access_do(id, Some(0), AccessAction::Activate);
    assert_eq!((state(&mut ui, id), actions(&mut ui)), ((Some(0), 0), vec![Action::Select(0)]));
    // a press
    ui.get_mut::<Tabs>(id).unwrap().set_selected(1);
    ui.layout();
    press_at(&mut ui, "File");
    assert_eq!(actions(&mut ui), [Action::Select(0)]);
    // the keyboard goes back to the chosen one when it leaves
    ui.get_mut::<Tabs>(id).unwrap().set_selected(1);
    ui.layout();
    press(&mut ui, Key::Left);
    ui.focus_on(None);
    assert_eq!(state(&mut ui, id), (Some(1), 1));
}

#[test]
fn there_may_be_no_tab_chosen() {
    let (mut ui, id) = tabs();
    ui.get_mut::<Tabs>(id).unwrap().set_none();
    ui.layout();
    assert_eq!(ui.get::<Tabs>(id).unwrap().chosen(), None);
    assert_eq!(ui.get::<Tabs>(id).unwrap().current(), 1);
    let nodes = ui.access();
    assert!(nodes.iter().filter(|n| n.access.role == Role::Tab).all(|n| n.access.selected == Some(false)));
    assert!(!nodes.iter().any(|n| n.access.role == Role::TabPanel));
    assert_partial_repaint(&mut ui, SIZE);
    assert_accessible(&mut ui);
    // the one that was can be chosen again
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Select(1)]);
    ui.get_mut::<Tabs>(id).unwrap().set_none();
    ui.layout();
    press_at(&mut ui, "Home");
    assert_eq!(actions(&mut ui), [Action::Select(1)]);
    assert_eq!(state(&mut ui, id), (Some(1), 1));
}

fn bar(width: i32, direction: Direction) -> (Ui, NodeId) {
    let entries = |n| vec![MenuEntry::new(n, "Entry")];
    let menus = vec![Menu::command("File", 9), Menu::new("Edit", entries(1)), Menu::new("View", entries(2))];
    let mut ui = plain(Flex::column().align(Align::Start));
    ui.set_direction(direction);
    let holder = ui.add(ui.root(), Flex::column().width(width));
    let id = ui.add(holder, MenuBar::new(menus).bare());
    ui.layout();
    (ui, id)
}

#[test]
fn a_title_that_opens_nothing_tells_its_command() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let (mut ui, id) = bar(300, direction);
        let file = node(&mut ui, "File");
        assert_eq!((file.access.popup, file.access.expanded), (None, None));
        press_at(&mut ui, "File");
        assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(9)], 0), "{direction:?}");
        ui.focus_on(Some(id));
        for key in [Key::Enter, Key::Space, Key::Down] {
            press(&mut ui, key);
            assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(9)], 0), "{key:?}");
        }
        press(&mut ui, Key::Up);
        assert_eq!((actions(&mut ui), ui.layer_count()), (vec![], 0));
        ui.access_do(id, Some(0), AccessAction::Activate);
        assert_eq!(actions(&mut ui), [Action::Command(9)]);
        // from an open menu the pointer closes it, and only gives the keyboard
        press_at(&mut ui, "Edit");
        assert_eq!(ui.layer_count(), 1);
        let (x, y) = centre(&mut ui, "File");
        ui.pointer_move(x, y);
        ui.layout();
        assert_eq!((actions(&mut ui), ui.layer_count()), (vec![], 0));
        assert!(node(&mut ui, "File").focused);
        // and so does the arrow
        let (next, before) = if direction == Direction::Rtl { (Key::Left, Key::Right) } else { (Key::Right, Key::Left) };
        press(&mut ui, next);
        press(&mut ui, Key::Enter);
        ui.layout();
        assert_eq!(ui.layer_count(), 1);
        press(&mut ui, before);
        ui.layout();
        assert_eq!((actions(&mut ui), ui.layer_count()), (vec![], 0));
        assert!(node(&mut ui, "File").focused);
        assert_partial_repaint(&mut ui, SIZE);
    }
}

#[test]
fn in_the_menu_of_the_rest_it_is_a_plain_entry() {
    let (mut ui, id) = bar(30, Direction::Ltr);
    ui.focus_on(Some(id));
    press(&mut ui, Key::Enter);
    ui.layout();
    let file = node(&mut ui, "File");
    assert_eq!((file.access.popup, file.access.disabled), (None, false));
    press_at(&mut ui, "File");
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(9)], 0));
}

#[test]
fn a_bare_bar_paints_no_background() {
    let paint = |bare: bool| {
        let mut ui = plain(Flex::column().align(Align::Start));
        let bar = MenuBar::new(vec![Menu::new("Edit", Vec::new())]);
        let id = ui.add(ui.root(), if bare { bar.bare() } else { bar });
        ui.layout();
        let r = ui.rect(id);
        shot_ui(&mut ui, SIZE).at(r[2] - 1, r[1] + 1)
    };
    assert_ne!(paint(true), paint(false));
}

/// The width of each tab, and what its text leaves free.
fn free(ui: &mut Ui, names: &[&str]) -> Vec<i32> {
    names
        .iter()
        .map(|n| {
            let r = node(ui, n).rect;
            r[2] - r[0] - ui.env.width(TextRole::Tab, *n)
        })
        .collect()
}

#[test]
fn the_tabs_of_a_ribbon_give_the_space_around_their_texts_and_no_text() {
    let names = ["A very long name of a tab", "View", "Go", "Another long one"];
    for bare in [false, true] {
        let tabs = Tabs::new(&names);
        let mut ui = plain(if bare { tabs.bare() } else { tabs });
        let texts: i32 = names.iter().map(|n| ui.env.width(TextRole::Tab, *n)).sum();
        ui.resize(texts + 4 * 6 + 1, 100);
        ui.layout();
        let free = free(&mut ui, &names);
        if bare {
            assert!(free.iter().all(|f| (6..=7).contains(f)), "{free:?}");
        } else {
            assert!(free.iter().any(|f| *f < 6), "a component of its own is as it was: {free:?}");
        }
    }
}

#[test]
fn the_titles_of_a_bare_menu_bar_come_nearer_before_one_goes() {
    let menus = || ["File", "Home", "Insert", "View"].map(|t| Menu::new(t, vec![MenuEntry::new(1, "One")])).to_vec();
    let shown = |bare: bool, less: i32| {
        let bar = MenuBar::new(menus());
        let mut ui = plain(if bare { bar.bare() } else { bar });
        let all: i32 = ["File", "Home", "Insert", "View"].iter().map(|t| ui.env.width(TextRole::Menu, *t) + 2 * ui.env.size(Size::Gap)).sum();
        ui.resize(all - less, 100);
        ui.layout();
        ui.access().into_iter().filter(|n| n.access.role == Role::MenuItem).map(|n| n.access.name).collect::<Vec<_>>()
    };
    let gap = plain(Flex::column()).env.size(Size::Gap);
    assert_eq!(shown(false, 1).last().unwrap(), "More");
    assert_eq!(shown(true, 0), ["File", "Home", "Insert", "View"]);
    assert_eq!(shown(true, 4 * gap), ["File", "Home", "Insert", "View"]);
    assert_eq!(shown(true, 4 * gap + 1).last().unwrap(), "More");
}
