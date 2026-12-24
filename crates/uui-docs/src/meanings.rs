// SPDX-License-Identifier: MPL-2.0

//! What each token is for, for the Tokens page.

use uui_core::Token;

/// Made by `build.rs` from the comments of the lists in `uui-theme`.
const ABOUT: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/meanings.rs"));

/// The roles of Material that no component draws. They are in the theme for the
/// app to paint its own content with; a test finds them again.
pub const UNDRAWN: &[&str] = &[
    "md.sys.color.tertiary",
    "md.sys.color.on-tertiary",
    "md.sys.color.tertiary-container",
    "md.sys.color.on-tertiary-container",
    "md.sys.color.error-container",
    "md.sys.color.on-error-container",
    "md.sys.color.surface-dim",
    "md.sys.color.surface-bright",
    "md.sys.color.background",
    "md.sys.color.on-background",
    "md.sys.color.surface-tint",
    "md.sys.color.primary-fixed",
    "md.sys.color.primary-fixed-dim",
    "md.sys.color.secondary-fixed",
    "md.sys.color.secondary-fixed-dim",
    "md.sys.color.tertiary-fixed",
    "md.sys.color.tertiary-fixed-dim",
    "md.sys.color.on-primary-fixed",
    "md.sys.color.on-primary-fixed-variant",
    "md.sys.color.on-secondary-fixed",
    "md.sys.color.on-secondary-fixed-variant",
    "md.sys.color.on-tertiary-fixed",
    "md.sys.color.on-tertiary-fixed-variant",
];

/// Name and meaning of the tokens every theme has, and of the [`UNDRAWN`] ones.
pub fn meanings() -> Vec<(String, String)> {
    let common = Token::all().map(|token| {
        let name = token.name();
        let item = name.trim_start_matches("uui.");
        let of = |item: &str| ABOUT.iter().find(|a| a.0 == item).map_or("", |a| a.1);
        let text = |what: &str| format!("{}: {what}", of(item.rsplit_once('.').map_or("", |i| i.0)));
        let meaning = match token {
            Token::Size(_) | Token::Color(_) => of(item).to_owned(),
            Token::Corner(_) => format!("Corner radius: {}", of(item).to_lowercase()),
            Token::TextSize(_) => text("height of the characters"),
            Token::TextLine(_) => text("height of a line"),
            Token::TextWeight(_) => text("weight, 1 to 1000"),
            Token::Effect(_) => format!("{}; 0 is off", of(item)),
            Token::Motion => "Whether anything moves: on, off, or auto, as the system says".to_owned(),
            Token::Animation(_) => format!("{}: on, off, or auto, as uui.motion says", of(item)),
        };
        (name, meaning)
    });
    let undrawn = UNDRAWN.iter().map(|name| (String::from(*name), String::from("No component draws it: for the content of the app")));
    common.chain(undrawn).collect()
}
