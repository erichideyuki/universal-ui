// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, CheckBox, Progress, RadioGroup, Slider, Switch};
use uui_core::{Align, ButtonKind, Flex, Flow, Justify, NodeId, Ui, UiEvent};
use uui_inputs::{ComboBox, NumberField, Select, TextField};
use uui_navigation::Tabs;
use uui_surfaces::GroupBox;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let tabs = ui.add(at, Tabs::new(&["General", "Advanced"]).named("Settings"));
    let page = Tabs::add_panel(ui, tabs, Flex::column().pad(16).gap(14));
    let row = ui.add(page, Flow { gap: 16 });
    ui.add(row, TextField::new("Name").text("Ana Lima").width(200));
    ui.add(row, Select::new("Language", ["English", "Español", "Português"]).selected(2).width(160));
    ui.add(row, NumberField::new("Copies", 1, 99).value(2).width(110));

    let row = ui.add(page, Flow { gap: 16 });
    let group = ui.add(row, GroupBox::new("Startup"));
    ui.add(group, CheckBox::new("Open the last file").checked(true));
    ui.add(group, CheckBox::new("Check for updates"));
    let group = ui.add(row, GroupBox::new("Density"));
    ui.add(group, RadioGroup::new("Density", &["Compact", "Normal"]).selected(1));
    let column = ui.add(row, Flex::column().gap(12).align(Align::Start));
    ui.add(column, Switch::new("Notifications").on(true));
    ui.add(column, Slider::new("Volume", 0, 100).value(60).width(180));
    ui.add(column, Progress::bar("Space used").value(350).length(180));

    let page = Tabs::add_panel(ui, tabs, Flex::column().pad(16).gap(14).align(Align::Start));
    ui.add(page, ComboBox::new("Font", ["Sans", "Serif", "Mono"]).text("Sans").width(200));

    let row = ui.add(at, Flex::row().gap(8).justify(Justify::End));
    ui.add(row, Button::new("OK").kind(ButtonKind::Filled).default_button());
    ui.add(row, Button::new("Cancel"));
    let apply = ui.add(row, Button::new("Apply"));
    ui.set_enabled(apply, false);

    |_, _| {}
}
