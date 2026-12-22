// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{Action, Flow, NodeId, Ui, UiEvent};
use uui_inputs::{Chip, ChipField, SegmentedButton};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, Chip::new("Unread").filter(true));
    ui.add(row, Chip::new("With files").filter(false));
    ui.add(row, Chip::new("Add event").icon(Icon::Calendar));
    let removable = ui.add(row, Chip::new("ana@example.com").removable());
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, SegmentedButton::new("Period", &["Day", "Week", "Month"]).selected(1));
    ui.add(at, ChipField::new("To").chips(["Ana", "Bruno"]).helper("Enter adds, Backspace removes").width(360));

    move |ui, event| {
        // A chip only asks to be removed; the app decides.
        if event.source == removable && event.action == Action::Dismiss {
            ui.remove(removable);
        }
    }
}
