// SPDX-License-Identifier: MPL-2.0

//! What a screen reader is told of the controls, and what it can do to them.

use uui_controls::*;
use uui_core::{Access, AccessAction, Action, Align, Checked, Flex, Live, NodeId, Popup, Role, Ui};
use uui_testkit::{Plain, assert_accessible};

fn screen() -> Ui {
    uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 600), Flex::column().pad(8).gap(8).align(Align::Start))
}

fn told(ui: &mut Ui, id: NodeId) -> Access {
    assert_accessible(ui);
    ui.access().into_iter().find(|n| n.id == id && n.item.is_none()).unwrap().access
}

fn events(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

#[test]
fn a_slider_is_moved() {
    let mut ui = screen();
    let id = ui.add(ui.root(), Slider::new("Volume", 0, 100).step(10).value(50));
    for (action, want) in [(AccessAction::Increase, 60), (AccessAction::Decrease, 50), (AccessAction::SetValue(33), 30), (AccessAction::SetValue(999), 100)] {
        assert!(ui.access_do(id, None, action));
        assert_eq!(events(&mut ui), [Action::Value(want)]);
    }
    let a = told(&mut ui, id);
    assert_eq!((a.role, a.range, a.vertical), (Role::Slider, Some((100, 0, 100)), Some(false)));
}

#[test]
fn a_button_that_opens_something_says_so() {
    let mut ui = screen();
    let root = ui.root();
    let (plain, menu) = (ui.add(root, Button::new("Save")), ui.add(root, Button::new("Sort").opens(Popup::Menu)));
    let icon = ui.add(root, IconButton::new(Icon::Menu, "Menu").opens(Popup::Menu));
    assert_eq!((told(&mut ui, plain).popup, told(&mut ui, plain).expanded), (None, None));
    assert!(!ui.access_do(plain, None, AccessAction::Expand));
    for id in [menu, icon] {
        let a = told(&mut ui, id);
        assert_eq!((a.popup, a.expanded, a.description.as_str()), (Some(Popup::Menu), Some(false), ""));
        // closed already
        assert!(ui.access_do(id, None, AccessAction::Collapse) && events(&mut ui).is_empty());
        assert!(ui.access_do(id, None, AccessAction::Expand));
        assert_eq!(events(&mut ui), [Action::Click]);
    }
    ui.get_mut::<Button>(menu).unwrap().set_open(true);
    assert_eq!(told(&mut ui, menu).expanded, Some(true));
    assert!(ui.access_do(menu, None, AccessAction::Expand) && events(&mut ui).is_empty());
    assert!(ui.access_do(menu, None, AccessAction::Collapse));
    assert_eq!(events(&mut ui), [Action::Click]);
}

#[test]
fn texts_have_their_level_and_are_said_once() {
    let mut ui = screen();
    let root = ui.root();
    let (title, part) = (ui.add(root, Label::new("Settings").heading_level(1)), ui.add(root, Label::new("Sound").heading()));
    assert_eq!((told(&mut ui, title).level, told(&mut ui, part).level), (Some(1), Some(2)));
    let label = ui.add(root, Label::new("Volume:").names_control());
    let slider = ui.add(root, Slider::new("Volume", 0, 9));
    assert_accessible(&mut ui);
    assert!(ui.access().iter().all(|n| n.id != label));
    assert_eq!(told(&mut ui, slider).name, "Volume");
}

#[test]
fn a_badge_says_what_it_counts() {
    let mut ui = screen();
    let id = ui.add(ui.root(), Badge::new("3").name("{} unread messages"));
    ui.get_mut::<Badge>(id).unwrap().set_text("4");
    let a = told(&mut ui, id);
    assert_eq!((a.name.as_str(), a.live), ("4 unread messages", Some(Live::Polite)));
    ui.add(ui.root(), Badge::dot("New"));
    assert_accessible(&mut ui);
}

#[test]
fn boxes_and_groups() {
    let mut ui = screen();
    let root = ui.root();
    let bare = ui.add(root, CheckBox::new("").name("Select the row"));
    assert_eq!(told(&mut ui, bare).name, "Select the row");
    let switch = ui.add(root, Switch::new("").name("Wi-Fi"));
    assert_eq!(told(&mut ui, switch).name, "Wi-Fi");
    let group = ui.add(root, RadioGroup::new("Size", &["Small", "Large"]).selected(1));
    let a = told(&mut ui, group);
    assert_eq!((a.role, a.active_item, a.vertical), (Role::Group, Some(1), Some(true)));
    let items: Vec<_> = ui.access().into_iter().filter(|n| n.id == group && n.item.is_some()).map(|n| (n.access.checked, n.access.position)).collect();
    assert_eq!(items, [(Some(Checked::Off), Some((1, 2))), (Some(Checked::On), Some((2, 2)))]);
    // the choice follows the focus, but the current one needs none
    assert!(ui.access_do(group, Some(1), AccessAction::Focus) && events(&mut ui).is_empty());
    assert!(ui.access_do(group, Some(0), AccessAction::Focus));
    assert_eq!((events(&mut ui), ui.focus()), (vec![Action::Select(0)], Some(group)));
    assert!(!ui.access_do(group, Some(2), AccessAction::Focus));
    let open = ui.add(root, RadioGroup::new("Colour", &["Red", "Blue"]));
    assert!(ui.access_do(open, Some(0), AccessAction::Focus) && events(&mut ui).is_empty());
    assert_eq!(ui.get::<RadioGroup>(open).unwrap().chosen(), None);
    let nameless = ui.add(root, ToolGroup::new(""));
    ui.add(nameless, Button::new("Cut"));
    ui.add(root, ToolGroup::new("Edit"));
    ui.add(root, Fab::new(Icon::Plus, "New"));
    ui.add(root, IconButton::new(Icon::Star, "Star").toggle(true));
    ui.add(root, Progress::bar("Copying").value(300));
    ui.add(root, Progress::ring("Loading").busy());
    ui.add(root, Avatar::new("Ana Lima"));
    ui.add(root, Divider::new());
    let nodes = ui.access();
    assert!(nodes.iter().all(|n| n.id != nameless));
}
