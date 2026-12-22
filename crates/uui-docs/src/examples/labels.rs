// SPDX-License-Identifier: MPL-2.0

use uui_controls::Label;
use uui_core::{ColorRole, NodeId, TextRole, Ui, UiEvent};

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    ui.add(at, Label::new("Headline").role(TextRole::Headline).heading());
    ui.add(at, Label::new("Title").role(TextRole::Title));
    ui.add(at, Label::new("Body, strong").role(TextRole::Strong));
    ui.add(at, Label::new("Small and dimmed").role(TextRole::Small).color(ColorRole::TextDim));
    ui.add(at, Label::new("A longer text breaks in lines at the width it gets, and the components below it move down. Change the width of the window to see it.").wrap());

    |_, _| {}
}
