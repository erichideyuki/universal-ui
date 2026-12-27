// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{Align, CardKind, Flex, NodeId, Ui, UiEvent};
use uui_lists::{List, ListItem, RowMark};
use uui_surfaces::Card;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // Each row on a surface of its own: the card behind them shows between.
    let row = ui.add(at, Flex::row().align(Align::Start).gap(16));
    let people = [("Ana Lima", "Design", "Today"), ("Bruno Reis", "Finance", "Monday"), ("Clara Dias", "Travel", "12 May")];
    let items = people.map(|(name, team, when)| ListItem::new(name).person(name).overline(team).trailing(when).action(Icon::More, &format!("More about {name}"), 1));
    let card = ui.add(row, Card::new(CardKind::Filled));
    ui.add(card, List::new(items).named("People").segmented().visible_rows(3).selected(1));
    ui.set_grow(card, 1);

    // What shows that a row is chosen, besides its colour.
    let kinds = ui.add(row, Flex::column().gap(16));
    ui.set_grow(kinds, 1);
    let days = ["Monday", "Tuesday", "Wednesday"];
    let mut many = List::new(days).named("Days").marks(RowMark::Check, false).visible_rows(3).frameless();
    many.select(&[0, 2]);
    ui.add(kinds, many);
    let settings = [("Notices", Icon::Bell), ("Sounds", Icon::Mute)].map(|(name, icon)| ListItem::new(name).icon(icon));
    ui.add(kinds, List::new(settings).named("Settings").marks(RowMark::Switch, true).visible_rows(2).frameless().selected(0));

    |_, _| {}
}
