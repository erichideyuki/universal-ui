// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{Action, Flow, NodeId, Ui, UiEvent};
use uui_inputs::{Chip, ChipField, ChipSet, SegmentedButton};
use uui_overlays::MenuEntry;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // Filters. The last one has more choices in a menu, which Down opens too.
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, Chip::new("Unread").filter(true));
    ui.add(row, Chip::new("With files").filter(false));
    ui.add(row, Chip::new("Raised").filter(false).elevated());
    ui.add(row, Chip::new("From").filter(false).menu("Kinds of people", vec![MenuEntry::new(1, "Anyone"), MenuEntry::new(2, "People I know")]));

    // A set of them: one choice, and the arrows go from one to another.
    ui.add(at, ChipSet::new("Kind of place", &["Any", "Restaurant", "Bar", "Museum"]).required().selected(0));

    // Entered values, and people.
    let row = ui.add(at, Flow { gap: 8 });
    let removable = ui.add(row, Chip::new("budget.xlsx").icon(Icon::File).removable());
    let person = ui.add(row, Chip::new("Ana Lima").person().removable());
    ui.add(row, Chip::new("Add event").icon(Icon::Calendar));
    let row = ui.add(at, Flow { gap: 8 });
    ui.add(row, SegmentedButton::new("Period", &["Day", "Week", "Month"]).selected(1));
    ui.add(at, ChipField::new("To").chips(["Ana", "Bruno"]).helper("Enter adds, Backspace removes").width(360));

    move |ui, event| {
        // A chip only asks to be removed; the app decides.
        if [removable, person].contains(&event.source) && event.action == Action::Dismiss {
            ui.remove(event.source);
        }
    }
}
