// SPDX-License-Identifier: MPL-2.0

//! What a screen reader is told of the calendar and of the date field.

use uui_core::*;
use uui_pickers::{Calendar, Date, DateField};
use uui_testkit::{Plain, assert_accessible, press};

fn day(y: i32, m: u32, d: u32) -> Date {
    Date::new(y, m, d).unwrap()
}

fn one(widget: impl Widget) -> (Ui, NodeId) {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 400), Flex::column().pad(8).align(Align::Start));
    let id = ui.add(ui.root(), widget);
    ui.layout();
    ui.focus_on(Some(id));
    assert_accessible(&mut ui);
    (ui, id)
}

fn item(ui: &mut Ui, name: &str) -> AccessNode {
    ui.access().into_iter().find(|n| n.access.name == name).unwrap_or_else(|| panic!("no {name}"))
}

#[test]
fn the_calendar_is_a_grid_of_weeks() {
    // the first of December 2026 is a Tuesday, and the weeks start on Sunday
    let (mut ui, id) = one(Calendar::new(day(2026, 12, 22)).today(day(2026, 12, 21)).first_weekday(6).limits(day(2026, 1, 1), day(2027, 12, 25)));
    let nodes = ui.access();
    assert_eq!((nodes[0].access.role, nodes[0].access.cell), (Role::Grid, Some((5, 7))));
    let rows: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.access.role == Role::Row)
        .map(|(i, _)| nodes[i + 1..].iter().take_while(|c| matches!(c.access.role, Role::Cell | Role::ColumnHeader)).count())
        .collect();
    assert_eq!(rows, [7, 5, 7, 7, 7, 5]);
    let first = item(&mut ui, "1 December 2026");
    assert_eq!((first.access.role, first.access.cell, first.access.selected), (Role::Cell, Some((1, 3)), Some(false)));
    assert_eq!(item(&mut ui, "21 December 2026").access.description, "Today");
    assert!(item(&mut ui, "22 December 2026").focused);
    // to go to a day is not to choose it
    assert!(ui.access_do(id, Some(5), AccessAction::Focus));
    assert!(item(&mut ui, "5 December 2026").focused && ui.poll().is_none());
    assert!(ui.access_do(id, Some(6), AccessAction::Activate));
    assert_eq!(ui.poll().map(|e| e.action), Some(Action::Value(day(2026, 12, 6).days())));
    assert_eq!(item(&mut ui, "6 December 2026").access.selected, Some(true));
}

#[test]
fn a_new_month_is_told() {
    let (mut ui, id) = one(Calendar::new(day(2026, 12, 22)).limits(day(2026, 1, 1), day(2027, 1, 25)));
    let title = |ui: &mut Ui| ui.access().into_iter().find(|n| n.access.live.is_some()).unwrap();
    let before = title(&mut ui);
    let next = item(&mut ui, "Next month").item;
    assert!(ui.access_do(id, next, AccessAction::Activate));
    assert_accessible(&mut ui);
    let after = title(&mut ui);
    assert_eq!((before.access.name.as_str(), after.access.name.as_str()), ("December 2026", "January 2027"));
    assert_eq!(before.item, after.item);
    assert!(!ui.access_do(id, Some(31), AccessAction::Activate));
    let previous = item(&mut ui, "Previous month").item;
    assert!(ui.access_do(id, previous, AccessAction::Activate));
    assert_eq!(title(&mut ui).access.name, "December 2026");
}

#[test]
fn the_date_field_opens_its_calendar_and_says_what_is_wrong() {
    let (mut ui, id) = one(DateField::new("Due", day(2026, 12, 22)).helper("When to pay").required());
    let told = |ui: &mut Ui| {
        assert_accessible(ui);
        ui.access().into_iter().find(|n| n.id == id).unwrap().access
    };
    let a = told(&mut ui);
    assert_eq!((a.role, a.popup, a.expanded, a.required), (Role::ComboBox, Some(Popup::Dialog), Some(false), true));
    assert_eq!((a.name.as_str(), a.placeholder.as_str(), a.description.as_str()), ("Due", "YYYY-MM-DD", "When to pay"));
    assert!(ui.access_do(id, None, AccessAction::Expand));
    assert_eq!(told(&mut ui).expanded, Some(true));
    // what it opens is a dialog with its name, and the calendar is in it
    let nodes = ui.access();
    let at = nodes.iter().position(|n| Some(n.id) == ui.owned_layer(id)).unwrap();
    let (dialog, grid) = (&nodes[at], &nodes[at + 1]);
    assert_eq!((dialog.access.role, dialog.access.name.as_str(), dialog.access.modal), (Role::Dialog, "Due", false));
    assert_eq!((grid.access.role, grid.depth), (Role::Grid, dialog.depth + 1));
    assert!(["Previous month", "Next month"].iter().all(|b| nodes[at + 1..].iter().any(|n| n.access.name == *b && n.depth > dialog.depth)));
    let calendar = grid.id;
    assert_eq!(ui.focus(), Some(calendar));
    assert!(ui.access_do(calendar, Some(9), AccessAction::Activate));
    let a = told(&mut ui);
    assert_eq!((a.value.as_deref(), a.expanded, ui.focus()), (Some("2026-12-09"), Some(false), Some(id)));
    assert!(ui.access_do(id, None, AccessAction::Expand) && ui.access_do(id, None, AccessAction::Collapse));
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(id)));
    // to activate it is to write in it
    assert!(ui.access_do(id, None, AccessAction::Activate) && ui.layer_count() == 0);
    ui.env.words.not_a_date = "Isto não é uma data".into();
    assert!(ui.access_write(id, "tomorrow"));
    assert_eq!(ui.access_text(id).unwrap().caret, 8);
    press(&mut ui, Key::Enter);
    let a = told(&mut ui);
    assert_eq!((a.invalid, a.description.as_str()), (true, "Isto não é uma data"));
}
