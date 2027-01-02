// SPDX-License-Identifier: MPL-2.0

//! The mail program of `demo`, without a window: it is built, read and changed in every theme it offers.

extern crate alloc;

#[path = "../demo/src/mail.rs"]
mod mail;

use uui_core::{Action, Flex, Style};
use uui_testkit::{assert_partial_repaint, click, png, shot_ui, ui};
use uui_theme_era::{Classic, SevenLike, XpLike};
use uui_theme_material::{Material, Seed};

fn style(i: usize) -> Box<dyn Style> {
    match i {
        0 => Box::new(Material::new(Seed::ALL[0], false)),
        1 => Box::new(Material::dense(Seed::ALL[0], false)),
        2 => Box::new(Classic::w9x()),
        3 => Box::new(Classic::w311()),
        4 => Box::new(XpLike::default()),
        _ => Box::new(SevenLike::default()),
    }
}

#[test]
fn it_works_in_every_theme() {
    for i in 0..mail::THEMES.len() {
        for size in [(1000, 700), (640, 440), (420, 600)] {
            let mut tree = ui(style(i), style(i), size, Flex::column());
            let mut app = mail::App::build(&mut tree, i);
            let picture = shot_ui(&mut tree, size);
            if let Ok(folder) = std::env::var("UUI_MAIL_OUT") {
                std::fs::write(format!("{folder}/mail-{i}-{}.png", size.0), png(&picture)).unwrap();
            }
            for command in [2, 3] {
                let source = app.list;
                assert_eq!(app.event(&mut tree, uui_core::UiEvent { source, action: Action::Command(command) }), None);
                assert_partial_repaint(&mut tree, size);
            }
            app.read(&mut tree, 0);
            assert_partial_repaint(&mut tree, size);
            click(&mut tree, app.page);
            let frame = app.frame;
            let next = (i + 2) % mail::THEMES.len();
            tree.set_styles(style(next), style(next));
            app.change(&mut tree, next);
            assert_partial_repaint(&mut tree, size);
            assert_eq!(app.frame, frame);
        }
    }
}
