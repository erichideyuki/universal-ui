// SPDX-License-Identifier: MPL-2.0

//! The boxes of `uui-view` in every theme of the page.

use uui_core::{ButtonKind, CardKind, ColorRole, Env, Flex, Key, Ui};
use uui_docs::{Choice, THEMES, make};
use uui_testkit::{BlockText, press, shot_ui};
use uui_view::Div;
use uui_view::prelude::*;

const SIZE: (i32, i32) = (200, 80);

#[test]
fn the_focus_is_seen_on_every_box_that_can_be_pressed() {
    let cover = || div().h(30).bg(rgb(0x0022_4466));
    let mut unseen = Vec::new();
    for (index, theme) in THEMES.iter().enumerate() {
        for dark in [false, true].into_iter().take(1 + usize::from(theme.dark)) {
            let mut mark = |what: &str, view: Div| {
                let (style, frame) = make(&Choice { style: index, frame: index, dark, ..Choice::default() });
                let mut ui = Ui::new(Env::new(style, frame, Box::<BlockText>::default()), Flex::column().pad(10));
                let root = ui.root();
                view.command(1).build(&mut ui, root);
                let before = shot_ui(&mut ui, SIZE);
                press(&mut ui, Key::Tab);
                let after = shot_ui(&mut ui, SIZE);
                // a dotted line around 180 by 18 is some 190
                let n = before.pixels.iter().zip(&after.pixels).filter(|(a, b)| a != b).count();
                if n < 150 {
                    unseen.push(format!("{} dark {dark}, {what}: {n} pixels", theme.name));
                }
            };
            mark("a text", div().child("abc"));
            mark("covered", div().child(cover()));
            mark("cut", div().overflow_hidden().rounded_lg().child(cover()));
            for surface in [
                Surface::Card(CardKind::Filled), Surface::Card(CardKind::Elevated), Surface::Card(CardKind::Outlined), Surface::Card(CardKind::Pane),
                Surface::Button(ButtonKind::Filled), Surface::Button(ButtonKind::Tonal), Surface::Button(ButtonKind::Outlined), Surface::Button(ButtonKind::Text),
                Surface::Button(ButtonKind::Elevated), Surface::Row, Surface::Chip, Surface::ToolBar,
            ] {
                mark(&format!("{surface:?}"), div().surface(surface).p_2().child("abc"));
                mark(&format!("{surface:?} covered"), div().surface(surface).child(cover()));
                mark(&format!("{surface:?} with a colour"), div().surface(surface).bg(ColorRole::View).child("abc"));
            }
        }
    }
    assert!(unseen.is_empty(), "{unseen:#?}");
}
