// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Icon};
use uui_core::{Action, ButtonKind, ColorRole, Corner, NodeId, Role, Ui, UiEvent};
use uui_inputs::SearchField;
use uui_view::prelude::*;
use uui_view::{Div, Style, Styled, style};

const FILTERS: [&str; 3] = ["All", "Open", "Closed"];

/// The look of a filter, chosen or not. A style with no box serves several.
fn filter_look(on: bool) -> Style {
    if on {
        style().bg(ColorRole::Accent).border_color(ColorRole::Accent).text_color(ColorRole::OnAccent)
    } else {
        style().bg(ColorRole::View).border_color(ColorRole::Line).text_color(ColorRole::Text)
    }
}

fn filter(i: usize, name: &str) -> Div {
    div()
        .id(("filter", i))
        .command(i as u32)
        // one of several, and not a button that is on or off by itself
        .role(Role::Radio)
        .checked(i == 0)
        .px_3()
        .py_1()
        .border_1()
        .rounded(Corner::Chip)
        .style(filter_look(i == 0))
        .hover(|s| s.tint(ColorRole::Text.alpha(8)))
        .active(|s| s.tint(ColorRole::Text.alpha(16)))
        .child(name)
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // one below the other in a narrow window; from 640 on, in a row
    let ids = v_flex()
        .gap_3()
        .p_3()
        .bg(ColorRole::SideBar)
        .rounded(Corner::Card)
        .sm(|s| s.flex_row().items_center())
        .child(
            h_flex()
                .gap_2()
                .child(Icon::Inbox)
                .child(div().heading(3).text_lg().child("Tickets"))
                .child(div().text_color(ColorRole::TextDim).child("128")),
        )
        .child(h_flex().aria_label("Tickets to show").gap_1().children(FILTERS.iter().enumerate().map(|(i, name)| filter(i, name))))
        // the search takes what is left, and the button stays whole
        .child(
            h_flex()
                .flex_1()
                .gap_2()
                .child(SearchField::new("Search tickets").grow(1))
                .child(Button::new("New").kind(ButtonKind::Filled)),
        )
        .build_ids(ui, at);

    move |ui, event| {
        if let Action::Command(chosen) = event.action
            && ids.find(("filter", chosen as usize)) == Some(event.source)
        {
            for i in 0..FILTERS.len() {
                let (id, on) = (ids.get(("filter", i)), i == chosen as usize);
                restyle(ui, id, |_| filter_look(on));
                if let Some(filter) = ui.get_mut::<Styled>(id) {
                    filter.set_checked(on);
                }
            }
        }
    }
}
