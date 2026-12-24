// SPDX-License-Identifier: MPL-2.0

use uui_controls::{Button, Label, Progress, Slider, Switch};
use uui_core::{Action, Align, Flex, Flow, Motion, NodeId, Ui, UiEvent, Value};
use uui_inputs::{SegmentedButton, Select, TextField};
use uui_overlays::Snackbar;
use uui_surfaces::Expander;

/// Each sort of movement has a token of its own: `uui.motion.ripple`.
const SORTS: [&str; 11] = ["state", "toggle", "selection", "ripple", "shape", "open", "expand", "label", "progress", "scroll", "caret"];
const WORDS: [Motion; 3] = [Motion::Auto, Motion::On, Motion::Off];

/// Shows the setting in force in its segments: it may also be changed from outside.
fn show(ui: &mut Ui, segments: NodeId, token: &str) {
    let now = WORDS.iter().position(|m| ui.env.style.token(token) == Some(Value::Motion(*m)));
    if now != ui.get::<SegmentedButton>(segments).unwrap().chosen() {
        ui.get_mut::<SegmentedButton>(segments).unwrap().set_selected(now.as_slice());
    }
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flow { gap: 16 });
    let all = ui.add(row, SegmentedButton::new("Everything", &["As the system", "On", "Off"]).selected(0));
    let row = ui.add(at, Flow { gap: 16 });
    let sort = ui.add(row, Select::new("One sort", SORTS).selected(3).width(160));
    let one = ui.add(row, SegmentedButton::new("This sort", &["As everything", "On", "Off"]).selected(0));

    // Something of each sort.
    let row = ui.add(at, Flow { gap: 16 });
    let more = ui.add(row, Button::new("More"));
    let tell = ui.add(row, Button::new("Tell"));
    ui.add(row, Switch::new("Switch"));
    ui.add(row, TextField::new("Name").width(160));
    let column = ui.add(at, Flex::column().gap(12).align(Align::Start));
    let bar = ui.add(column, Progress::bar("Done").value(200).length(280));
    ui.add(column, Slider::new("Level", 0, 10).value(3).width(280));
    let panel = ui.add(at, Expander::new("Details"));
    ui.add(panel, Label::new("It makes room for what is in it."));

    move |ui, event| {
        let token = format!("uui.motion.{}", SORTS[ui.get::<Select>(sort).unwrap().chosen().unwrap_or(0)]);
        match event.action {
            Action::Select(i) if event.source == all => ui.set_motion(WORDS[i]),
            Action::Select(i) if event.source == one => _ = ui.set_token(&token, Some(Value::Motion(WORDS[i]))),
            Action::Click if event.source == more => {
                let bar = ui.get_mut::<Progress>(bar).unwrap();
                bar.set_value(Some((bar.done().unwrap_or(0) + 200) % 1200));
            }
            Action::Click if event.source == tell => _ = Snackbar::new("Something happened").timeout(Some(3000)).show(ui),
            _ => {}
        }
        show(ui, all, "uui.motion");
        show(ui, one, &token);
    }
}
