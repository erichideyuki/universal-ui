// SPDX-License-Identifier: MPL-2.0

//! Pictures of the ribbon: written where `UUI_SHOTS` says, to be looked at, and compared with those of `tests/reference`.

mod common;

use common::*;
use uui_core::*;
use uui_ribbon::*;

#[test]
fn every_theme_paints_every_form() {
    for style in THEMES {
        let mut w = Window::new(style, (900, 260));
        w.picture(&format!("{style}-ribbon"));
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        let mut w = Window::bars(style, (900, 260));
        w.picture(&format!("{style}-bars"));
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        Ribbon::set_locked(&mut w.ui, w.nodes.ribbon, true);
        w.picture(&format!("{style}-locked"));
        let mut a = Arrangement::new().top(&["clipboard"]).start(&["font"]).end(&["paragraph"]).bottom(&["styles"]);
        a = a.loose("editing", Loose { x: 100, y: 90, width: 60 });
        Ribbon::set_locked(&mut w.ui, w.nodes.ribbon, false);
        Ribbon::set_arrangement(&mut w.ui, w.nodes.ribbon, a);
        w.size = (900, 420);
        w.picture(&format!("{style}-sides"));
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        for width in [600, 420, 300] {
            let mut w = Window::new(style, (width, 260));
            w.picture(&format!("{style}-ribbon-{width}"));
        }
    }
}

/// The themes with dark colours: w10 by tokens, as an app gives them.
fn dark(name: &str) -> Option<Box<dyn Style>> {
    Some(match name {
        "w10" => {
            let mut theme = uui_theme_era::Classic::w10();
            for (token, color) in [("window", 0x20_2020), ("side-bar", 0x20_2020), ("view", 0x2B_2B2B), ("text", 0xFF_FFFF), ("text-disabled", 0x80_8080), ("line", 0x50_5050)] {
                assert!(theme.set_token(&format!("uui.color.{token}"), Some(Value::Color(color))));
            }
            Box::new(theme)
        }
        "winui" => Box::new(uui_theme_winui::WinUi::new(true, uui_theme_winui::ACCENT)),
        "macos" => Box::new(uui_theme_macos::Macos::new(true, uui_theme_macos::Macos::ACCENT)),
        "ios" => Box::new(uui_theme_ios::Ios::new(true, uui_theme_ios::ACCENTS[0].1.dark.rgb())),
        "material" => Box::new(uui_theme_material::Material::new(uui_theme_material::Seed::ALL[0], true)),
        _ => return None,
    })
}

#[test]
fn the_pictures_are_those_of_reference() {
    let size = (560, 190);
    for name in THEMES {
        for suffix in ["", "-dark"] {
            let style = || if suffix.is_empty() { Some(theme(name)) } else { dark(name) };
            if style().is_none() {
                continue;
            }
            let picture = |what: &str, form, locked, arrangement: Arrangement| {
                let mut ui = uui_testkit::ui(style().unwrap(), style().unwrap(), size, Flex::column());
                let root = ui.root();
                let ribbon = Ribbon::new("Letter", tabs()).tab_at_first(1).form_at_first(form).locked_at_first(locked).arrangement(arrangement);
                let nodes = ribbon.build(&mut ui, root);
                ui.set_grow(nodes.ribbon, 1);
                let shot = uui_testkit::shot_ui(&mut ui, size);
                uui_testkit::check(env!("CARGO_MANIFEST_DIR"), &format!("{name}-{what}{suffix}"), &shot);
            };
            picture("ribbon", Form::Ribbon, false, arrangement());
            picture("toolbars", Form::Toolbars, false, arrangement());
            picture("locked", Form::Toolbars, true, arrangement());
            let loose = Arrangement::new().top(&["clipboard"]).start(&["paragraph"]).loose("font", Loose { x: 150, y: 70, width: 190 });
            picture("loose-and-side", Form::Toolbars, false, loose);
        }
    }
}
