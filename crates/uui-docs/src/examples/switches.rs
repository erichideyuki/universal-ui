// SPDX-License-Identifier: MPL-2.0

use uui_controls::Switch;
use uui_core::{NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    ui.add(at, Switch::new("Notifications").on(true));
    let off = ui.add(at, Switch::new("Sync on battery"));
    ui.set_enabled(off, false);

    |_, _| {}
}
