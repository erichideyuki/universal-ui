// SPDX-License-Identifier: MPL-2.0

//! Lists that the app draws, with headings and actions, and menus with colours, entries that stay and components of
//! the app.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::*;
use uui_overlays::*;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};

const SIZE: (i32, i32) = (420, 400);

/// Opens what it is given and notes what comes back.
struct Owner {
    open: Option<Box<dyn Widget>>,
    told: Vec<Action>,
}

impl Widget for Owner {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (100, 24)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Key(Key::Enter, _) => {
                if let Some(widget) = self.open.take() {
                    cx.open_boxed(widget, Vec::new(), Layer { anchor: Anchor::Below { r: cx.rect, match_width: false }, modal: false, light: true, takes_focus: true });
                }
                true
            }
            Event::Layer(action) => {
                self.told.push(action);
                true
            }
            _ => false,
        }
    }
    fn access(&self) -> Access {
        Access::new(Role::Button, "Owner")
    }
}

fn opened(popup: impl Widget, direction: Direction) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().align(Align::Start).pad(10));
    ui.set_direction(direction);
    let owner = ui.add(ui.root(), Owner { open: Some(Box::new(popup)), told: Vec::new() });
    ui.layout();
    ui.focus_on(Some(owner));
    press(&mut ui, Key::Enter);
    ui.layout();
    (ui, owner)
}

fn told(ui: &mut Ui, owner: NodeId) -> Vec<Action> {
    std::mem::take(&mut ui.get_mut::<Owner>(owner).unwrap().told)
}

fn node(ui: &mut Ui, name: &str) -> AccessNode {
    ui.access().into_iter().find(|n| n.access.name == name).unwrap_or_else(|| panic!("no item {name}"))
}

fn centre(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn press_at(ui: &mut Ui, name: &str) {
    let (x, y) = centre(node(ui, name).rect);
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
    ui.layout();
}

/// One item as it was asked to be painted.
type Asked = (usize, String, ItemPlace, i32, bool);

#[derive(Default)]
struct Swatches(RefCell<Vec<Asked>>);

impl ItemPainter for Swatches {
    fn paint(&self, cx: &mut Paint<'_>, item: &PaintedItem<'_>) -> bool {
        self.0.borrow_mut().push((item.index, item.name.into(), item.place, item.rect[3] - item.rect[1], item.strong));
        // more than its room: it is cut
        cx.target.fill(shape::inset(item.rect, -6), 0x00AB_CD00 | item.index as u32);
        item.index != 2
    }
}

fn styles() -> PopupList {
    PopupList::new(["Heading", "Plain", "Named", "Other"]).titles(&[0]).actions(vec![MenuEntry::new(90, "Clear").shortcut("Ctrl+M"), MenuEntry::separator(), MenuEntry::new(91, "More")]).named("Styles")
}

#[test]
fn rows_are_drawn_by_the_app_and_cut_where_they_end() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let painter = Rc::new(Swatches::default());
        let list = styles().selected(Some(1)).painter(painter.clone(), 40, 150);
        let (mut ui, _) = opened(list, direction);
        let image = shot_ui(&mut ui, SIZE);
        let asked = painter.0.borrow().clone();
        // not the heading
        let names: Vec<(usize, &str, ItemPlace, i32)> = asked.iter().map(|a| (a.0, a.1.as_str(), a.2, a.3)).collect();
        assert_eq!(names, [(1, "Plain", ItemPlace::Row, 40), (2, "Named", ItemPlace::Row, 40), (3, "Other", ItemPlace::Row, 40)]);
        let rect = node(&mut ui, "Plain").rect;
        assert_eq!(rect[3] - rect[1], 40);
        // there is room for what the app draws
        assert!(rect[2] - rect[0] >= 150);
        let (x, y) = centre(rect);
        assert_eq!(image.at(x, y), 0x00AB_CD01);
        // beside the room it keeps what the theme painted
        assert_ne!(image.at(x, rect[1] - 3), 0x00AB_CD01);
        assert_ne!(image.at(rect[0] + 1, y), 0x00AB_CD01);
        assert_partial_repaint(&mut ui, SIZE);
        assert_accessible(&mut ui);
    }
}

#[test]
fn headings_are_passed_by_and_actions_follow_the_rows() {
    let (mut ui, owner) = opened(styles().max_rows(2), Direction::Ltr);
    let list = ui.focus().unwrap();
    let heading = node(&mut ui, "Heading");
    assert_eq!((heading.access.role, heading.access.position), (Role::Heading, None));
    assert_eq!(node(&mut ui, "Plain").access.position, Some((1, 3)));
    // the actions are in sight although the rows scroll
    assert_eq!(node(&mut ui, "Clear").access.role, Role::Button);
    assert!(!ui.access().iter().any(|n| n.access.name == "Other"));
    press_at(&mut ui, "Heading");
    assert_eq!(told(&mut ui, owner), []);
    press(&mut ui, Key::Down);
    assert_eq!(ui.get::<PopupList>(list).unwrap().highlighted(), Some(1));
    press(&mut ui, Key::Up);
    assert_eq!(ui.get::<PopupList>(list).unwrap().highlighted(), Some(1));
    for _ in 0..3 {
        press(&mut ui, Key::Down);
    }
    assert!(ui.access().iter().any(|n| n.access.name == "Clear" && n.focused));
    // no option is highlighted on an action
    assert_eq!(ui.get::<PopupList>(list).unwrap().highlighted(), None);
    assert_partial_repaint(&mut ui, SIZE);
    // past the separator
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!(told(&mut ui, owner), [Action::Command(91)]);
    assert_eq!(ui.layer_count(), 0);
}

#[test]
fn a_choice_may_be_told_as_a_command_and_an_action_that_stays_leaves_it_open() {
    let actions = vec![MenuEntry::new(90, "Preview").checked(false).stays()];
    let (mut ui, owner) = opened(PopupList::new(["a", "b"]).commands(100).actions(actions), Direction::Ltr);
    press_at(&mut ui, "Preview");
    assert_eq!(told(&mut ui, owner), [Action::Command(90)]);
    assert_eq!(ui.layer_count(), 1);
    assert_eq!(node(&mut ui, "Preview").access.checked, Some(Checked::On));
    press_at(&mut ui, "b");
    assert_eq!(told(&mut ui, owner), [Action::Command(101)]);
    assert_eq!(ui.layer_count(), 0);
    // through assistive technology
    let (mut ui, owner) = opened(PopupList::new(["a", "b"]).commands(100).actions(vec![MenuEntry::new(90, "Do")]), Direction::Ltr);
    let list = ui.focus().unwrap();
    ui.access_do(list, Some(2), AccessAction::Focus);
    ui.layout();
    ui.access_do(list, Some(2), AccessAction::Activate);
    assert_eq!(told(&mut ui, owner), [Action::Command(90)]);
}

/// A component of the app in a menu.
struct Grid;

impl Widget for Grid {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (80, 60)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn access(&self) -> Access {
        Access::new(Role::Button, "Grid")
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Key(Key::Enter, _) => cx.emit(Action::Command(55)),
            // of itself: it does not go out
            Event::Key(Key::Down, _) => cx.emit(Action::Select(3)),
            Event::Key(Key::Left, _) => {
                cx.emit(Action::Dismiss);
                cx.close();
            }
            _ => return false,
        }
        true
    }
}

fn colours() -> MenuPopup {
    let grid = MenuEntry::new(0, "Table").content(|| (Box::new(Grid), Vec::new()));
    let sub = vec![MenuEntry::new(21, "Ruler").checked(true).stays(), MenuEntry::new(22, "Lines")];
    MenuPopup::new(vec![
        MenuEntry::new(1, "Red").swatch(0xFF0000).checked(false),
        MenuEntry::new(2, "Grid lines").checked(false).stays(),
        MenuEntry::new(3, "View").submenu(sub),
        grid,
    ])
    .active_first()
}

#[test]
fn a_swatch_is_in_the_column_of_the_icon() {
    let (mut ui, _) = opened(colours(), Direction::Ltr);
    let red = node(&mut ui, "Red").rect;
    let image = shot_ui(&mut ui, SIZE);
    let y = (red[1] + red[3]) / 2;
    assert!((red[0]..red[0] + 30).any(|x| image.at(x, y) == 0xFF0000));
    assert_partial_repaint(&mut ui, SIZE);
    assert_accessible(&mut ui);
}

#[test]
fn an_entry_that_stays_turns_its_check_and_leaves_the_menus_open() {
    let (mut ui, owner) = opened(colours(), Direction::Ltr);
    press_at(&mut ui, "Grid lines");
    assert_eq!(told(&mut ui, owner), [Action::Command(2)]);
    assert_eq!(ui.layer_count(), 1);
    assert_eq!(node(&mut ui, "Grid lines").access.checked, Some(Checked::On));
    // in a submenu too, all the way up, and the submenu has it when it opens again
    press_at(&mut ui, "View");
    press_at(&mut ui, "Ruler");
    assert_eq!(told(&mut ui, owner), [Action::Command(21)]);
    assert_eq!(ui.layer_count(), 2);
    assert_eq!(node(&mut ui, "Ruler").access.checked, Some(Checked::Off));
    press(&mut ui, Key::Left);
    ui.layout();
    press(&mut ui, Key::Right);
    ui.layout();
    assert_eq!(node(&mut ui, "Ruler").access.checked, Some(Checked::Off));
    // the other entry of it closes all of them
    press_at(&mut ui, "Lines");
    assert_eq!(told(&mut ui, owner), [Action::Command(22)]);
    assert_eq!(ui.layer_count(), 0);
}

#[test]
fn a_component_opens_beside_its_entry() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let (mut ui, owner) = opened(colours(), direction);
        let table = node(&mut ui, "Table");
        assert_eq!((table.access.popup, table.access.expanded), (Some(Popup::Dialog), Some(false)));
        press(&mut ui, Key::End);
        press(&mut ui, Key::Right);
        ui.layout();
        // from right to left the arrow that opens is the other one
        if direction == Direction::Rtl {
            assert_eq!(ui.layer_count(), 1);
            press(&mut ui, Key::Left);
            ui.layout();
        }
        assert_eq!(ui.layer_count(), 2);
        let grid = node(&mut ui, "Grid");
        assert!(grid.focused);
        let entry = node(&mut ui, "Table").rect;
        assert!(if direction == Direction::Rtl { grid.rect[2] <= entry[0] + 8 } else { grid.rect[0] >= entry[2] - 8 }, "{:?} {entry:?}", grid.rect);
        press(&mut ui, Key::Down);
        assert_eq!(told(&mut ui, owner), []);
        // Escape closes only it
        press(&mut ui, Key::Escape);
        ui.layout();
        assert_eq!(ui.layer_count(), 1);
        assert_eq!(told(&mut ui, owner), []);
        press(&mut ui, Key::Enter);
        ui.layout();
        assert_eq!(ui.layer_count(), 2);
        press(&mut ui, Key::Enter);
        assert_eq!(told(&mut ui, owner), [Action::Command(55)]);
        assert_eq!(ui.layer_count(), 0);
    }
}

#[test]
fn a_menu_button_keeps_its_menu_for_an_entry_that_stays() {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().align(Align::Start).pad(10));
    let button = ui.add(ui.root(), MenuButton::new("View", vec![MenuEntry::new(2, "Grid lines").checked(false).stays()]));
    ui.layout();
    ui.focus_on(Some(button));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!(ui.layer_count(), 1);
    assert!(ui.get::<MenuButton>(button).unwrap().is_open());
    assert_eq!(ui.get_mut::<MenuButton>(button).unwrap().entries_mut()[0].checked, Some(true));
    assert_eq!(ui.poll().map(|e| e.action), Some(Action::Command(2)));
}
