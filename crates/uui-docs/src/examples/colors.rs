// SPDX-License-Identifier: MPL-2.0

use uui_core::{Action, Align, ColorRole, Flex, NodeId, Rgb, Ui, UiEvent};
use uui_pickers::{ColorPicker, Palette, Picked, STANDARD_COLORS};
use uui_view::prelude::*;
use uui_view::{Ids, Text, restyle, rgb};

/// The colours of the theme of the document.
const THEME: [(&str, Rgb); 10] = [
    ("Paper", 0xFFFFFF),
    ("Ink", 0x1B1F24),
    ("Sand", 0xEDE6D9),
    ("Slate", 0x44546A),
    ("Sea", 0x2F6DB5),
    ("Clay", 0xC7623A),
    ("Moss", 0x5E8C4A),
    ("Honey", 0xD9A02B),
    ("Plum", 0x7A4B8C),
    ("Lagoon", 0x2B8C93),
];

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flex::row().gap(32).align(Align::Start));
    let palette = Palette::new("Colour of the text")
        .automatic("Automatic")
        .shaded("Colours of the theme", THEME)
        .section("Standard colours", STANDARD_COLORS)
        .more("More colours…")
        .chosen(Some(Picked::Automatic));
    let palette = ui.add(row, palette);
    let side = ui.add(row, Flex::column().gap(12).align(Align::Start));
    let ids: Ids = v_flex()
        .gap_2()
        .child(div().id("sample").text_xl().child("The quick brown fox"))
        .child(div().text_color(ColorRole::TextDim).child(text("The colour is automatic.").id("told")))
        .build_ids(ui, side);
    let mut picker = None;
    let mut now = 0x2F6DB5;

    move |ui, event| {
        // a colour of the picker counts as one of the palette
        let any = picker.and_then(|id| ColorPicker::told(ui, id, &event)).map(Picked::Color);
        let picked = match event.action {
            Action::Command(command) => Picked::of(0, command),
            _ => any,
        };
        let Some(picked) = picked else { return };
        if any.is_none()
            && let Some(id) = picker.take()
        {
            ui.remove(id);
        }
        let (color, told) = match picked {
            Picked::More => {
                let id = ColorPicker::new("More colours", now).show(ui, side);
                ui.focus_in(id);
                picker = Some(id);
                return;
            }
            Picked::Color(color) => {
                now = color;
                (rgb(color), format!("The colour is #{color:06X}."))
            }
            Picked::Automatic => (ColorRole::Text.into(), "The colour is automatic.".into()),
        };
        restyle(ui, ids.get("sample"), |s| s.text_color(color));
        ui.get_mut::<Text>(ids.get("told")).unwrap().set_text(&told);
        ui.get_mut::<Palette>(palette).unwrap().set_chosen(Some(picked));
    }
}
