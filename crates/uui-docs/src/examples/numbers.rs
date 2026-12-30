// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{Action, ColorRole, Flow, NodeId, Ui, UiEvent};
use uui_inputs::NumberField;

/// Hundredths of a centimetre. An inch is 2.54 cm, and has 72 points.
fn cm(name: &str) -> NumberField {
    NumberField::new(name, 0, 5000).decimals(2).unit("cm").units(&[("mm", 1, 10), ("in", 254, 100), ("\"", 254, 100), ("pt", 254, 7200)]).step(25).width(130)
}

/// Tenths of a point.
fn pt(name: &str) -> NumberField {
    NumberField::new(name, 0, 15840).decimals(1).unit("pt").units(&[("in", 72, 1), ("\"", 72, 1), ("cm", 7200, 254), ("mm", 720, 254)]).step(60).width(130)
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    ui.add(at, Label::new("Indents and spacing").heading());
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, cm("Left").value(125));
    ui.add(row, cm("Right"));
    ui.add(row, pt("Before").value(60));
    ui.add(row, pt("After").value(80));
    ui.add(at, Label::new("Try 12 mm, 0,5 in or 8 pt, and then the arrows.").color(ColorRole::TextDim));

    ui.add(at, Label::new("Three paragraphs chosen").heading());
    let row = ui.add(at, Flow { gap: 16 });
    let first = ui.add(row, cm("First line").separator(',').mixed());
    ui.add(row, NumberField::new("Line spacing", 10, 1000).unit("%").step(5).value(115).width(130));
    let told = ui.add(at, Label::new("Their first lines are not the same: 0, 0.5 and 1.25 cm.").color(ColorRole::TextDim));

    move |ui, event| {
        if let Action::Value(n) = event.action
            && event.source == first
        {
            ui.get_mut::<Label>(told).unwrap().set_text(&format!("The first line of the three is now {},{:02} cm.", n / 100, n % 100));
        }
    }
}
