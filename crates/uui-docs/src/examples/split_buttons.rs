// SPDX-License-Identifier: MPL-2.0

use uui_controls::Icon;
use uui_core::{ButtonKind, ButtonSize, Flow, NodeId, Ui, UiEvent};
use uui_overlays::{MenuEntry, SplitButton};

fn ways() -> Vec<MenuEntry> {
    vec![MenuEntry::new(1, "Send later").icon(Icon::Clock), MenuEntry::new(2, "Send to myself").icon(Icon::Inbox), MenuEntry::separator(), MenuEntry::new(3, "Save as draft").icon(Icon::Save)]
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, SplitButton::new("Send", "More ways to send", ways()).icon(Icon::Forward));
    ui.add(row, SplitButton::new("Tonal", "More", ways()).kind(ButtonKind::Tonal));
    ui.add(row, SplitButton::new("Outlined", "More", ways()).kind(ButtonKind::Outlined));
    ui.add(row, SplitButton::new("Elevated", "More", ways()).kind(ButtonKind::Elevated));

    let row = ui.add(at, Flow { gap: 16 });
    for (size, name) in [(ButtonSize::XSmall, "Extra small"), (ButtonSize::Medium, "Medium"), (ButtonSize::Large, "Large")] {
        ui.add(row, SplitButton::new(name, "More", ways()).icon(Icon::Edit).size(size));
    }

    |_, _| {}
}
