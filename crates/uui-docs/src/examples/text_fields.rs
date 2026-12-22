// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{Action, FieldKind, Flow, NodeId, Ui, UiEvent};
use uui_inputs::{SearchField, TextField};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, TextField::new("Name").text("Ana Lima").width(220));
    let mail = ui.add(row, TextField::new("E-mail").placeholder("name@example.com").helper("Used to sign in").width(220));
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, TextField::new("Password").text("secret").password().width(220));
    ui.add(row, TextField::new("Amount").kind(FieldKind::Filled).leading(Icon::Edit).width(220));
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, SearchField::new("Search").width(220));
    let off = ui.add(row, TextField::new("Disabled").text("Not now").width(220));
    ui.set_enabled(off, false);

    move |ui, event| {
        if event.source == mail && event.action == Action::Edit {
            let field = ui.get_mut::<TextField>(mail).unwrap();
            let wrong = !field.value().is_empty() && !field.value().contains('@');
            field.set_error(wrong.then_some("An address has an @"));
        }
    }
}
