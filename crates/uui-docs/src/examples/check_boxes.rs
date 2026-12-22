// SPDX-License-Identifier: MPL-2.0

use uui_controls::CheckBox;
use uui_core::{Action, Checked, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let all = ui.add(at, CheckBox::new("All folders").mixed());
    let each = [("Inbox", true), ("Sent", false), ("Drafts", false)].map(|(name, on)| ui.add(at, CheckBox::new(name).checked(on)));

    move |ui, event| {
        let Action::Toggle(on) = event.action else { return };
        if event.source == all {
            for id in each {
                ui.get_mut::<CheckBox>(id).unwrap().set_state(on.into());
            }
        } else {
            let on = each.iter().filter(|id| ui.get::<CheckBox>(**id).unwrap().state() == Checked::On).count();
            let state = match on {
                0 => Checked::Off,
                n if n == each.len() => Checked::On,
                _ => Checked::Mixed,
            };
            ui.get_mut::<CheckBox>(all).unwrap().set_state(state);
        }
    }
}
