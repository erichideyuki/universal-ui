// SPDX-License-Identifier: MPL-2.0

use uui_controls::{CheckBox, Label};
use uui_core::{Action, ColorRole, Flex, Flow, NodeId, Ui, UiEvent};
use uui_inputs::{SegmentedButton, TextArea};
use uui_lists::List;
use uui_navigation::{Between, SplitView};

const BETWEEN: [(&str, Between); 5] = [
    ("Line", Between::LINE),
    ("Space", Between::space(16)),
    ("Border", Between::border(6)),
    ("Grip", Between::space(12).grip()),
    ("Nothing", Between::NONE),
];

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let bar = ui.add(at, Flow { gap: 16 });
    let kind = ui.add(bar, SegmentedButton::new("Between the sides", &BETWEEN.map(|b| b.0)).selected(0));
    let moves = ui.add(bar, CheckBox::new("Resizable").checked(true));

    let room = ui.add(at, Flex::column().height(340));
    // The list keeps its width when the window changes, and the rest is of the other side.
    let slides = ui.add(room, SplitView::row().first(180).limits(120, 320).other_least(200).resizable("Width of the slides"));
    ui.set_grow(slides, 1);
    ui.add(slides, List::new(["1  Opening", "2  Numbers", "3  Plans", "4  Questions"]).named("Slides").selected(0).frameless());
    // Below it, the notes keep their height.
    let notes = ui.add(slides, SplitView::column().second(96).limits(56, 220).other_least(80).resizable("Height of the notes"));
    let page = ui.add(notes, Flex::column().pad(16).gap(4));
    ui.add(page, Label::new("Opening").heading());
    let length = ui.add(page, Label::new("The notes are 96 pixels high.").color(ColorRole::TextDim));
    ui.add(notes, TextArea::new("").named("Notes").text("Say hello, and what the next half hour is about.").fill());

    move |ui, event| match event.action {
        Action::Select(i) if event.source == kind => {
            for id in [slides, notes] {
                ui.get_mut::<SplitView>(id).unwrap().set_between(BETWEEN[i].1);
            }
        }
        Action::Toggle(on) if event.source == moves => {
            ui.get_mut::<SplitView>(slides).unwrap().set_resizable(on.then_some("Width of the slides"));
            ui.get_mut::<SplitView>(notes).unwrap().set_resizable(on.then_some("Height of the notes"));
        }
        Action::Value(px) if event.source == notes => {
            ui.get_mut::<Label>(length).unwrap().set_text(&format!("The notes are {px} pixels high."));
        }
        _ => {}
    }
}
