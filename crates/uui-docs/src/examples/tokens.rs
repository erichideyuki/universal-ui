// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, CheckBox, Label, Slider};
use uui_core::{Action, Align, ButtonKind, Flex, Flow, NodeId, Ui, UiEvent, Value};
use uui_inputs::TextField;

/// Name, token, first value and largest one.
const SLIDERS: [(&str, &[&str], i32, i32); 3] = [
    ("Height", &["uui.size.button", "uui.size.field"], 30, 56),
    ("Corner", &["uui.corner.button", "uui.corner.field", "uui.corner.check"], 4, 28),
    ("Text", &["uui.text.body.size", "uui.text.body.line"], 13, 24),
];
const ACCENTS: [(&str, u32); 3] = [("Red", 0x00A8_3A3A), ("Green", 0x003A_7A3A), ("Blue", 0x003A_5AA8)];

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 12 });
    ui.add(row, Button::new("Save").kind(ButtonKind::Filled));
    ui.add(row, Button::new("Discard"));
    ui.add(row, TextField::new("Name").text("Ana Lima").width(180));
    ui.add(at, CheckBox::new("Remember me").checked(true));

    // Any theme takes the `uui.*` names; Material also takes its own `md.*` ones.
    let sliders = SLIDERS.map(|(name, tokens, value, most)| {
        let row = ui.add(at, Flex::row().gap(12).align(Align::Centre));
        let slider = ui.add(row, Slider::new(name, 8, most).value(value).width(220));
        let text = ui.add(row, Label::new(&format!("{name}: {}", tokens.join(", "))).wrap());
        ui.set_grow(text, 1);
        slider
    });
    let row = ui.add(at, Flow { gap: 8 });
    let accents = ACCENTS.map(|(name, _)| ui.add(row, Button::new(name)));
    let reset = ui.add(row, Button::new("Reset"));

    move |ui, event| {
        if let (Action::Value(v), Some(i)) = (event.action, sliders.iter().position(|s| *s == event.source)) {
            for name in SLIDERS[i].1 {
                // a line is taller than its letters
                let v = if name.ends_with(".line") { v * 5 / 4 } else { v };
                ui.set_token(name, Some(Value::Px(v)));
            }
        } else if let Some(i) = accents.iter().position(|a| *a == event.source) {
            ui.set_token("uui.color.accent", Some(Value::Color(ACCENTS[i].1)));
        } else if event.source == reset {
            let names = SLIDERS.iter().flat_map(|s| s.1).chain(&["uui.color.accent"]);
            names.for_each(|name| _ = ui.set_token(name, None));
        }
    }
}
