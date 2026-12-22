// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Fab, Icon};
use uui_core::{Flow, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, Fab::new(Icon::Plus, "New"));
    ui.add(row, Fab::new(Icon::Edit, "Write").extended());

    |_, _| {}
}
