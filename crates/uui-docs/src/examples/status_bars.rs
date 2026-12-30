// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Slider};
use uui_core::{Action, ButtonKind, ButtonSize, ColorRole, Corner, NodeId, Ui, UiEvent};
use uui_inputs::TextArea;
use uui_navigation::StatusBar;
use uui_view::prelude::*;
use uui_view::{Div, Text};

const LANGUAGES: [&str; 3] = ["English", "Português", "Deutsch"];

fn words(text: &str) -> String {
    match text.split_whitespace().count() {
        1 => "1 word".into(),
        n => format!("{n} words"),
    }
}

fn zoom_button(id: &'static str, name: &str, sign: &str) -> Div {
    div()
        .id(id)
        .clickable()
        .aria_label(name)
        .tooltip(name)
        .px_2()
        .rounded(Corner::Button)
        .hover(|s| s.tint(ColorRole::Text.alpha(8)))
        .active(|s| s.tint(ColorRole::Text.alpha(16)))
        .child(sign)
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let letter = "Dear Ana,\n\nThe house is ready, and the keys are with the neighbour.";
    let page = ui.add(at, TextArea::new("").named("Letter").text(letter));

    // The bar draws itself and gives all of its room to this row.
    let bar = ui.add(at, StatusBar::default());
    let ids = h_flex()
        .gap_2()
        .px_2()
        .child(div().text_xs().whitespace_nowrap().child("Page 1 of 1"))
        .child(div().text_xs().whitespace_nowrap().child(text(&words(letter)).id("words")))
        .child(Button::new(LANGUAGES[0]).kind(ButtonKind::Text).size(ButtonSize::XSmall).id("language"))
        .child(div().flex_1())
        .child(zoom_button("less", "Zoom out", "−"))
        .child(Slider::new("Zoom", 50, 200).value(100).step(10).width(120).id("zoom"))
        .child(zoom_button("more", "Zoom in", "+"))
        .child(div().w(40).text_xs().text_right().child(text("100 %").id("percent")))
        .build_ids(ui, bar);
    let mut language = 0;

    move |ui, event| {
        let zoom = ids.get("zoom");
        let now = ui.get::<Slider>(zoom).unwrap().current();
        let to = match event.action {
            Action::Edit if event.source == page => {
                let count = words(ui.get::<TextArea>(page).unwrap().value());
                return ui.get_mut::<Text>(ids.get("words")).unwrap().set_text(&count);
            }
            Action::Click if event.source == ids.get("language") => {
                language = (language + 1) % LANGUAGES.len();
                return ui.get_mut::<Button>(event.source).unwrap().set_text(LANGUAGES[language]);
            }
            Action::Click if event.source == ids.get("less") => now - 10,
            Action::Click if event.source == ids.get("more") => now + 10,
            Action::Value(v) if event.source == zoom => v,
            _ => return,
        };
        if to != now {
            ui.get_mut::<Slider>(zoom).unwrap().set_value(to);
        }
        let now = ui.get::<Slider>(zoom).unwrap().current();
        ui.get_mut::<Text>(ids.get("percent")).unwrap().set_text(&format!("{now} %"));
    }
}
