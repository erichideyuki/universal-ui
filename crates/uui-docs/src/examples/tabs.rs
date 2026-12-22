// SPDX-License-Identifier: MPL-2.0

use uui_controls::{CheckBox, Label};
use uui_core::{Flex, NodeId, Ui, UiEvent};
use uui_navigation::Tabs;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let tabs = ui.add(at, Tabs::new(&["General", "Network", "Privacy"]).named("Settings"));
    for text in ["Start with the system", "Use a proxy", "Keep the history"] {
        let panel = Tabs::add_panel(ui, tabs, Flex::column().pad(16).gap(8));
        ui.add(panel, CheckBox::new(text));
        ui.add(panel, Label::new("Left and Right change the tab."));
    }

    |_, _| {}
}
