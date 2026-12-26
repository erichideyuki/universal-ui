// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Fab, Icon};
use uui_core::{FabKind, FabSize, Flow, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, Fab::new(Icon::Plus, "New"));
    ui.add(row, Fab::new(Icon::Edit, "Write").extended());
    for (kind, name) in [(FabKind::SecondaryContainer, "Second"), (FabKind::TertiaryContainer, "Third"), (FabKind::Primary, "Main, stronger"), (FabKind::Tertiary, "Third, stronger")] {
        ui.add(row, Fab::new(Icon::Star, name).kind(kind));
    }

    // The larger sizes.
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, Fab::new(Icon::Edit, "Medium").size(FabSize::Medium));
    ui.add(row, Fab::new(Icon::Edit, "Medium").size(FabSize::Medium).extended());
    ui.add(row, Fab::new(Icon::Edit, "Large").size(FabSize::Large));

    |_, _| {}
}
