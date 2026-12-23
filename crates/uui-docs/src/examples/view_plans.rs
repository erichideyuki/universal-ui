// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Icon};
use uui_core::{ButtonKind, CardKind, ColorRole, NodeId, Size, Ui, UiEvent};
use uui_view::prelude::*;
use uui_view::Div;

fn feature(name: &str) -> Div {
    h_flex()
        .gap_2()
        .child(div().flex_none().text_color(ColorRole::Accent).child(icon(Icon::Check).side(14)))
        .child(div().flex_1().child(name))
}

fn plan(name: &str, price: &str, features: [&str; 3], best: bool) -> Div {
    // the card is the theme's own; the rest is said here
    v_flex()
        .surface(Surface::Card(CardKind::Outlined))
        .flex_1()
        .min_w(190)
        .p(Size::CardPad)
        .gap_3()
        .child(
            h_flex()
                .min_h_6()
                .justify_between()
                .child(div().heading(3).text_lg().child(name))
                .when(best, |d| {
                    d.child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded_full()
                            .bg(ColorRole::Accent)
                            .text_color(ColorRole::OnAccent)
                            .text_xs()
                            .child("Most chosen"),
                    )
                }),
        )
        .child(
            h_flex()
                .items_end()
                .gap_1()
                .child(div().text_3xl().child(price))
                .child(div().pb_1().text_xs().text_color(ColorRole::TextDim).child("a month")),
        )
        .child(div().h_px().bg(ColorRole::Line))
        .child(v_flex().flex_1().gap_1p5().children(features.map(feature)))
        .child(Button::new(&format!("Choose {name}")).kind(if best { ButtonKind::Filled } else { ButtonKind::Outlined }))
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    // cards of one height, side by side while they fit
    div()
        .flex()
        .flex_wrap()
        .gap_4()
        .child(plan("Basic", "$0", ["One project", "Up to 3 people", "Help in the forum"], false))
        .child(plan("Team", "$12", ["Projects without limit", "Up to 20 people", "Help by e-mail"], true))
        .child(plan("Company", "$48", ["Your own domain", "People without limit", "Help by telephone"], false))
        .build(ui, at);

    |_, _| {}
}
