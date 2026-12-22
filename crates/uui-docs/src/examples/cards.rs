// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{CardKind, Flow, NodeId, TextRole, Ui, UiEvent};
use uui_surfaces::Card;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 16 });
    let cards = [
        ("Filled", Card::new(CardKind::Filled)),
        ("Elevated", Card::new(CardKind::Elevated)),
        ("Outlined", Card::new(CardKind::Outlined)),
        ("Clickable", Card::new(CardKind::Outlined).clickable("Open")),
    ];
    for (title, card) in cards {
        let card = ui.add(row, card);
        ui.add(card, Label::new(title).role(TextRole::Title));
        ui.add(card, Label::new("Two lines of\ncontent."));
    }

    |_, _| {}
}
