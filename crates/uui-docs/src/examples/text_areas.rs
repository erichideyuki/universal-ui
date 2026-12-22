// SPDX-License-Identifier: MPL-2.0

use uui_core::{NodeId, Ui, UiEvent};
use uui_inputs::TextArea;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let text = "The text breaks at the width of the field.\n\nEnter starts a new line, and the field scrolls when the text is longer than it.";
    ui.add(at, TextArea::new("Notes").text(text).rows(4).width(420));

    |_, _| {}
}
