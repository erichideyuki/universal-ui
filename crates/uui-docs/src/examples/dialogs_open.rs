// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Label};
use uui_core::{Action, ColorRole, Flex, NodeId, Ui, UiEvent};
use uui_inputs::{TextArea, TextField};
use uui_overlays::{ButtonRole, Dialog};

const TEXT: &str = "The train leaves at nine. The last train of the day leaves at eleven, and there is no train on Sunday.\n\
    Buy the ticket before you get on: on the train it costs more.";

const FIND: u32 = 1;
const NEXT: u32 = 2;
const CLOSE: u32 = 3;

/// Selects the first match from `from` on, or the first of all, and tells which it is.
fn find(text: &mut TextArea, word: &str, from: usize) -> String {
    let (all, word) = (text.value().to_ascii_lowercase(), word.to_ascii_lowercase());
    if word.is_empty() {
        return "Type what to look for".into();
    }
    let found: Vec<usize> = all.match_indices(&word).map(|m| m.0).collect();
    let i = found.iter().position(|m| *m >= from).unwrap_or(0);
    let Some(at) = found.get(i) else { return "Not found".into() };
    let around: Vec<&str> = text.value()[*at..].split_whitespace().take(4).collect();
    let told = format!("{} of {}: {}", i + 1, found.len(), around.join(" "));
    text.select(*at, at + word.len());
    told
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    ui.add(at, Button::new("Find...").command(FIND));
    let page = ui.add(at, Flex::column().height(300));
    let text = ui.add(page, TextArea::new("").named("Text").text(TEXT).fill());
    // The field of the dialog and the line below it, while it is open.
    let mut open: Option<(NodeId, NodeId)> = None;

    move |ui, event| match (event.action, open) {
        (Action::Command(FIND), Some((word, _))) => _ = ui.focus_in(word),
        (Action::Command(FIND), None) => {
            let dialog = Dialog::new("Find", "").stays_open().button(NEXT, "Next", ButtonRole::Affirmative).button(CLOSE, "Close", ButtonRole::Cancel);
            let nodes = dialog.show(ui);
            let word = ui.add(nodes.body, TextField::new("Word"));
            let told = ui.add(nodes.body, Label::new("Type what to look for").color(ColorRole::TextDim));
            ui.focus_in(word);
            // Out of the way of the text: at the foot of the window.
            let r = ui.rect(nodes.dialog);
            ui.move_layer(nodes.dialog, r[0], i32::MAX);
            open = Some((word, told));
        }
        (Action::Command(CLOSE), _) => open = None,
        // A word being typed stays at its match, and Next goes past it. The text can change below the dialog.
        (Action::Command(NEXT) | Action::Edit, Some((word, told))) if event.source != text => {
            let wanted = ui.get::<TextField>(word).unwrap().value().to_owned();
            let area = ui.get_mut::<TextArea>(text).unwrap();
            let (start, end) = area.selection();
            let found = find(area, &wanted, if event.action == Action::Edit { start } else { end });
            ui.get_mut::<Label>(told).unwrap().set_text(&found);
        }
        _ => {}
    }
}
