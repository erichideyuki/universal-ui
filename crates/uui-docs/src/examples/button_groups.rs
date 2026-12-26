// SPDX-License-Identifier: MPL-2.0

use uui_controls::{ButtonGroup, GroupButton, Icon};
use uui_core::{ButtonKind, ButtonSize, Flow, IconButtonWidth, NodeId, Ui, UiEvent};
use uui_inputs::SegmentedButton;

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // Actions beside each other: press one, and those beside it make room.
    let row = ui.add(at, Flow { gap: 16 });
    let call = vec![
        GroupButton::only_icon(Icon::Mute, "Mute").toggle(false),
        GroupButton::only_icon(Icon::Video, "Camera").toggle(true),
        GroupButton::only_icon(Icon::Chat, "Messages"),
        GroupButton::only_icon(Icon::Exit, "Leave").width(IconButtonWidth::Wide).kind(ButtonKind::Filled),
    ];
    ui.add(row, ButtonGroup::new("Call", call).size(ButtonSize::Medium));
    let sort = vec![GroupButton::new("New").toggle(true), GroupButton::new("Best").toggle(false), GroupButton::new("Nearest").toggle(false)];
    ui.add(row, ButtonGroup::new("Order", sort).kind(ButtonKind::Outlined).single());

    // Joined: one choice, or several.
    let row = ui.add(at, Flow { gap: 16 });
    ui.add(row, SegmentedButton::new("View", &["Day", "Week", "Month"]).kind(ButtonKind::Tonal).selected(1));
    ui.add(row, SegmentedButton::new("Style", &["Bold", "Italic"]).size(ButtonSize::XSmall).multiple().selected(0));
    ui.add(row, SegmentedButton::new("Size", &["S", "M", "L"]).size(ButtonSize::Medium).square().kind(ButtonKind::Outlined).selected(2));

    |_, _| {}
}
