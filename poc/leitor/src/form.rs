// SPDX-License-Identifier: MPL-2.0

//! An example only for the tests: a dialog with fields that take the Escape key
//! for themselves.

use uui_controls::Button;
use uui_core::{Action, NodeId, Ui, UiEvent};
use uui_docs::Example;
use uui_inputs::{SearchField, Select, TextField};
use uui_overlays::{ButtonRole, Dialog};

pub static FORM: Example = Example {
    id: "dialog_form",
    area: "test",
    title: "Dialog with fields",
    note: "",
    desktop: false,
    size: (400, 400),
    code: "",
    build: |ui: &mut Ui, at: NodeId| {
        ui.add(at, Button::new("Edit").command(1));
        Box::new(|ui: &mut Ui, event: UiEvent| {
            if event.action == Action::Command(1) {
                let body = Dialog::new("Edit the person", "").button(2, "Save", ButtonRole::Affirmative).show(ui).body;
                ui.add(body, SearchField::new("Search").text("Acme"));
                ui.add(body, TextField::new("Company").placeholder("Name, city; key=value"));
                ui.add(body, Select::new("City", ["Curitiba", "Salvador"]).selected(0));
            }
        })
    },
};
