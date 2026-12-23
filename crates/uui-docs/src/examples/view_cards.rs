// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Icon, IconButton};
use uui_core::{Action, ColorRole, Corner, NodeId, Size, Ui, UiEvent};
use uui_view::prelude::*;
use uui_view::{Div, Ids, Text};

/// A project of the list: pressed as a whole, with a star of its own.
fn project(i: usize, icon: Icon, name: &str, about: &str, files: u32) -> Div {
    h_flex()
        .id(("project", i))
        .group()
        .command(i as u32)
        .gap_3()
        .p(Size::CardPad)
        .bg(ColorRole::View)
        .border_1()
        .rounded(Corner::Card)
        .hover(|s| s.border_color(ColorRole::Accent).shadow_sm())
        .active(|s| s.tint(ColorRole::Text.alpha(6)))
        .child(
            div()
                .flex()
                .flex_none()
                .size_10()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(ColorRole::Accent.alpha(15))
                .text_color(ColorRole::Accent)
                .group_hover(|s| s.bg(ColorRole::Accent).text_color(ColorRole::OnAccent))
                .child(icon),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().truncate().font_semibold().child(name))
                .child(div().truncate().text_xs().text_color(ColorRole::TextDim).child(about)),
        )
        .child(
            div()
                .flex_none()
                .text_xs()
                .text_color(ColorRole::TextDim)
                .child(format!("{files} files")),
        )
        .child(IconButton::new(Icon::More, &format!("More about {name}")))
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let projects = [
        (Icon::Palette, "Brand refresh", "Logo, colours and the new icons", 24),
        (Icon::Code, "Website", "Landing page and the documentation", 131),
        (Icon::Calendar, "Spring event", "Speakers, rooms and the programme", 9),
    ];
    let ids: Ids = v_flex()
        .gap_2()
        .children(projects.iter().enumerate().map(|(i, p)| project(i, p.0, p.1, p.2, p.3)))
        .child(div().text_xs().text_color(ColorRole::TextDim).child(text("Choose a project.").id("status")))
        .build_ids(ui, at);

    move |ui, event| {
        if let Action::Command(i) = event.action
            && let Some(status) = ui.get_mut::<Text>(ids.get("status"))
        {
            status.set_text(&format!("{} was opened.", projects[i as usize].1));
        }
    }
}
