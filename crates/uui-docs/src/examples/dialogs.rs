// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Label};
use uui_core::{Action, Flow, NodeId, Ui, UiEvent};
use uui_overlays::{ButtonRole, Dialog, DialogShape};

const SHAPES: [(&str, DialogShape); 6] = [
    ("Windows, classic", DialogShape::WindowsClassic),
    ("Windows", DialogShape::Windows),
    ("macOS", DialogShape::Macos),
    ("iOS", DialogShape::Ios),
    ("GNOME", DialogShape::Gnome),
    ("KDE", DialogShape::Kde),
];

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 8 });
    for (i, (name, _)) in SHAPES.iter().enumerate() {
        ui.add(row, Button::new(name).command(100 + i as u32));
    }
    let label = ui.add(at, Label::new("No answer yet"));

    move |ui, event| {
        let Action::Command(n) = event.action else { return };
        if n >= 100 {
            Dialog::new("Save the changes?", "The document was changed since it was last saved.")
                .shape(SHAPES[n as usize - 100].1)
                .button(1, "Save", ButtonRole::Affirmative)
                .button(2, "Discard", ButtonRole::Destructive)
                .button(3, "Cancel", ButtonRole::Cancel)
                .show(ui);
        } else {
            let answer = ["Saved", "Discarded", "Cancelled"][n as usize - 1];
            ui.get_mut::<Label>(label).unwrap().set_text(answer);
        }
    }
}
