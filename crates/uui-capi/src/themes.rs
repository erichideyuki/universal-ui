// SPDX-License-Identifier: MPL-2.0

//! The themes by name.

use uui_core::{ColorRole, Rgb, Style};
use uui_theme_era::{Classic, Glass, SevenLike, XpLike};
use uui_theme_ios::Ios;
use uui_theme_macos::Macos;
use uui_theme_material::{Material, Seed};
use uui_theme_winui::WinUi;

/// Name in the interface, name to show, and whether it has a dark version and
/// takes an accent. The same names as in the documentation page.
pub const THEMES: &[(&str, &str, bool, bool)] = &[
    ("xp-like", "XP-like", false, false),
    ("xp-like-era", "XP-like, era mode", false, false),
    ("7-like", "7-like", false, false),
    ("7-like-opaque", "7-like, opaque frame", false, false),
    ("7-like-plain", "7-like, no effects", false, false),
    ("macos", "macOS-like", true, true),
    ("ios", "iOS-like", true, true),
    ("material", "Material 3", true, true),
    ("material-dense", "Material 3, dense", true, true),
    ("material-expressive", "Material 3 Expressive", true, true),
    ("material-expressive-dense", "Material 3 Expressive, dense", true, true),
    ("winui", "WinUI 3", true, true),
    ("w10", "Windows 10/11", false, false),
    ("w9x", "Windows 9x", false, false),
    ("w311", "Windows 3.11", false, false),
];

/// What a control starts with: the look of the system most of them run on.
pub const DEFAULT: usize = 11;

pub fn find(name: &str) -> Option<usize> {
    THEMES.iter().position(|t| t.0 == name)
}

/// The palette of Material nearest to a colour: they are computed beforehand.
fn seed(accent: Option<Rgb>) -> Seed {
    let Some(want) = accent else { return Seed::ALL[0] };
    let away = |c: Rgb| [16, 8, 0].iter().map(|s| (c >> s & 0xFF).abs_diff(want >> s & 0xFF).pow(2)).sum::<u32>();
    Seed::ALL.into_iter().min_by_key(|s| away(Material::new(*s, false).color(ColorRole::Accent))).unwrap_or(Seed::ALL[0])
}

pub fn make(index: usize, dark: bool, accent: Option<Rgb>) -> Box<dyn Style> {
    match THEMES[index.min(THEMES.len() - 1)].0 {
        "xp-like" => Box::new(XpLike::modern()),
        "xp-like-era" => Box::new(XpLike::era()),
        "7-like" => Box::new(SevenLike::new(Glass::Translucent)),
        "7-like-opaque" => Box::new(SevenLike::new(Glass::Opaque)),
        "7-like-plain" => Box::new(SevenLike::new(Glass::Plain)),
        "macos" => Box::new(Macos::new(dark, accent.unwrap_or(Macos::ACCENT))),
        "ios" => Box::new(Ios::new(dark, accent.unwrap_or(uui_theme_ios::ACCENTS[0].1.light.rgb()))),
        id if id.starts_with("material") => Box::new(Material::preset(id, seed(accent), dark).unwrap_or_else(|| Material::new(seed(accent), dark))),
        "winui" => Box::new(WinUi::new(dark, accent.unwrap_or(uui_theme_winui::ACCENT))),
        "w10" => Box::new(Classic::w10()),
        "w9x" => Box::new(Classic::w9x()),
        _ => Box::new(Classic::w311()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_as_the_documentation() {
        let docs: Vec<_> = uui_docs::THEMES.iter().map(|t| (t.id, t.name, t.dark, !t.schemes.is_empty())).collect();
        assert_eq!(docs, THEMES);
        assert_eq!(THEMES[DEFAULT].0, "winui");
    }

    #[test]
    fn material_takes_the_nearest_palette() {
        for s in Seed::ALL {
            let accent = Material::new(s, false).color(ColorRole::Accent);
            assert_eq!(make(find("material").unwrap(), false, Some(accent)).color(ColorRole::Accent), accent);
        }
    }
}
