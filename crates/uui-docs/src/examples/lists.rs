// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{Align, Flex, NodeId, Ui, UiEvent};
use uui_lists::{List, ListItem, SelectionMode};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flex::row().align(Align::Start).gap(16));
    let mail = [("Ana Lima", "09:12", "The numbers for March"), ("Bruno Reis", "Monday", "Lunch on Friday?"), ("Clara Dias", "12 May", "Photos of the trip")];
    let items = mail.map(|(from, date, subject)| ListItem::new(from).strong().trailing(date).secondary(subject).icon(Icon::Inbox));
    let short = ui.add(row, List::new(items).named("Messages").separators().selected(0));
    ui.set_grow(short, 1);

    // Only the rows in view are painted, so a long list costs the same.
    let long: Vec<String> = (1..=10_000).map(|n| format!("Row {n}")).collect();
    let long = ui.add(row, List::new(long.iter().map(|s| s.as_str())).named("Long list").mode(SelectionMode::Multiple).visible_rows(8));
    ui.set_grow(long, 1);

    |_, _| {}
}
