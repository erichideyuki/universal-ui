// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Progress, Slider};
use uui_core::{Action, Flow, NodeId, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // A progress value goes from 0 to 1000.
    ui.add(at, Slider::new("Progress", 0, 1000).value(600).width(280));
    let bar = ui.add(at, Progress::bar("Copying").value(600).length(280));
    ui.add(at, Progress::bar("Connecting").busy().length(280));
    let row = ui.add(at, Flow { gap: 16 });
    let ring = ui.add(row, Progress::ring("Copying").value(600));
    ui.add(row, Progress::ring("Connecting").busy());

    move |ui, event| {
        if let Action::Value(v) = event.action {
            for id in [bar, ring] {
                ui.get_mut::<Progress>(id).unwrap().set_value(Some(v as u16));
            }
        }
    }
}
