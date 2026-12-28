// SPDX-License-Identifier: MPL-2.0

//! Several chosen segments, each with a mark of its own.

use uui_core::*;
use uui_inputs::SegmentedButton;
use uui_testkit::{Lively, shot, ui};

const SIZE: (i32, i32) = (240, 60);

#[test]
fn a_press_among_several_marks_comes_to_rest() {
    let mut ui = ui(Box::new(Lively::default()), Box::new(Lively::default()), SIZE, Flex::column().pad(8).align(Align::Start));
    ui.set_system_motion(true);
    let id = ui.add(ui.root(), SegmentedButton::new("Style", &["Bold", "Italic", "Wide"]).multiple().selected(0));
    let mut clock = 100;
    let mut go = |ui: &mut Ui, ms: u32| {
        for _ in 0..ms / 20 {
            clock += 20;
            ui.tick(clock);
            // only what is asked for, as a host does: the other marks are not painted then
            for r in ui.take_damage() {
                shot(SIZE.0, SIZE.1, 0, |t| {
                    t.set_clip(r);
                    ui.paint(t);
                });
            }
        }
    };
    go(&mut ui, 200);
    let r = ui.rect(id);
    let (third, y) = ((r[2] - r[0]) / 3, (r[1] + r[3]) / 2);
    // the second one is chosen too; then it is held, and only it looks held
    for held in [false, true] {
        ui.pointer_down(r[0] + third + 6, y, 1, Button::Main, Mods::default());
        if held {
            go(&mut ui, 1_500);
            assert!(!ui.needs_paint(), "it rests while it is held");
        }
        ui.pointer_up(r[0] + third + 6, y);
        go(&mut ui, 1_500);
        assert!(!ui.needs_paint(), "and after it");
    }
}
