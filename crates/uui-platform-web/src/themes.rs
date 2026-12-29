// SPDX-License-Identifier: MPL-2.0

//! The themes by name, as the pickers of a page offer them.

use uui_core::{ColorRole, Rgb, Scale, Style};
use uui_theme_era::{Classic, Glass, SevenLike, XpLike};
use uui_theme_ios::Ios;
use uui_theme_macos::Macos;
use uui_theme_material::{Material, PRESETS, Seed};
use uui_theme_winui::WinUi;

/// A theme in the page's list.
pub struct ThemeInfo {
    /// Stable name, used in links.
    pub id: &'static str,
    /// Name shown.
    pub name: &'static str,
    /// It has a dark version.
    pub dark: bool,
    /// Its colour schemes; empty when it has only one.
    pub schemes: &'static [&'static str],
    /// Its font is that of the system it looks like. Without one, an app gives that of its interface.
    pub own_font: bool,
}

const fn info(id: &'static str, name: &'static str, dark: bool, schemes: &'static [&'static str]) -> ThemeInfo {
    ThemeInfo { id, name, dark, schemes, own_font: true }
}

/// One theme with two options, by the names it gives to their combinations.
const fn preset(i: usize) -> ThemeInfo {
    ThemeInfo { own_font: false, ..info(PRESETS[i].id, PRESETS[i].name, true, SEEDS) }
}

const ACCENTS: &[(&str, u32)] =
    &[("Blue", Macos::ACCENT), ("Purple", 0x008E_44AD), ("Green", 0x002E_8B57), ("Orange", 0x00C8_641E), ("Graphite", 0x0069_7077)];
const ACCENT_NAMES: &[&str] = &{
    let mut names = [""; ACCENTS.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = ACCENTS[i].0;
        i += 1;
    }
    names
};

const IOS_NAMES: &[&str] = &{
    let mut names = [""; uui_theme_ios::ACCENTS.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = uui_theme_ios::ACCENTS[i].0;
        i += 1;
    }
    names
};

const SEEDS: &[&str] = &{
    let mut names = [""; Seed::ALL.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = Seed::ALL[i].name();
        i += 1;
    }
    names
};

/// Every theme, in the order of the list; [`make`] matches the names.
pub const THEMES: &[ThemeInfo] = &[
    info("xp-like", "XP-like", false, &[]),
    info("xp-like-era", "XP-like, era mode", false, &[]),
    info("7-like", "7-like", false, &[]),
    info("7-like-opaque", "7-like, opaque frame", false, &[]),
    info("7-like-plain", "7-like, no effects", false, &[]),
    info("macos", "macOS-like", true, ACCENT_NAMES),
    info("ios", "iOS-like", true, IOS_NAMES),
    preset(0),
    preset(1),
    preset(2),
    preset(3),
    info("winui", "WinUI 3", true, ACCENT_NAMES),
    info("w10", "Windows 10/11", false, &[]),
    info("w9x", "Windows 9x", false, &[]),
    info("w311", "Windows 3.11", false, &[]),
];

/// What the page's pickers say.
#[derive(Clone, Copy, Debug, Default)]
pub struct Choice {
    /// Theme of the controls, an index of [`THEMES`].
    pub style: usize,
    /// Theme of the window frame.
    pub frame: usize,
    /// Dark version, where there is one.
    pub dark: bool,
    /// Index in the colour schemes of the theme.
    pub scheme: usize,
    /// Low-resolution corners, in Material.
    pub low: bool,
    /// From right to left: what the host of the page says.
    pub rtl: bool,
    /// Display pixels per logical pixel.
    pub scale: Scale,
}

/// The themes of the controls and of the frame.
pub fn make(choice: &Choice) -> (Box<dyn Style>, Box<dyn Style>) {
    (one(choice.style, choice), one(choice.frame, choice))
}

fn one(index: usize, choice: &Choice) -> Box<dyn Style> {
    let accents: fn(usize) -> Option<Rgb> = match at(index) {
        "macos" => |i| Some(ACCENTS[i.min(ACCENTS.len() - 1)].1),
        "ios" => |i| Some(uui_theme_ios::ACCENTS[i.min(uui_theme_ios::ACCENTS.len() - 1)].1.light.rgb()),
        // the first one is the theme's own blue
        "winui" => |i| (i > 0).then(|| ACCENTS[i.min(ACCENTS.len() - 1)].1),
        _ => |_| None,
    };
    build(at(index), choice.dark, Seed::ALL[choice.scheme.min(Seed::ALL.len() - 1)], accents(choice.scheme), choice.low)
}

/// A theme with a colour of the app as its accent; `None` is the theme's own. Material, whose
/// palettes are computed beforehand, takes the nearest one; the themes of the old systems have
/// no accent.
pub fn with_accent(index: usize, dark: bool, accent: Option<Rgb>) -> Box<dyn Style> {
    build(at(index), dark, seed(accent), accent, false)
}

fn at(index: usize) -> &'static str {
    THEMES[index.min(THEMES.len() - 1)].id
}

/// The palette of Material nearest to a colour.
fn seed(accent: Option<Rgb>) -> Seed {
    let Some(want) = accent else { return Seed::ALL[0] };
    let away = |c: Rgb| [16, 8, 0].iter().map(|s| (c >> s & 0xFF).abs_diff(want >> s & 0xFF).pow(2)).sum::<u32>();
    Seed::ALL.into_iter().min_by_key(|s| away(Material::new(*s, false).color(ColorRole::Accent))).unwrap_or(Seed::ALL[0])
}

fn build(id: &str, dark: bool, seed: Seed, accent: Option<Rgb>, low: bool) -> Box<dyn Style> {
    if let Some(material) = Material::preset(id, seed, dark) {
        return Box::new(material.low_resolution_corners(low));
    }
    match id {
        "xp-like" => Box::new(XpLike::modern()),
        "xp-like-era" => Box::new(XpLike::era()),
        "7-like" => Box::new(SevenLike::new(Glass::Translucent)),
        "7-like-opaque" => Box::new(SevenLike::new(Glass::Opaque)),
        "7-like-plain" => Box::new(SevenLike::new(Glass::Plain)),
        "macos" => Box::new(Macos::new(dark, accent.unwrap_or(Macos::ACCENT))),
        "ios" => Box::new(Ios::new(dark, accent.unwrap_or(uui_theme_ios::ACCENTS[0].1.light.rgb()))),
        "winui" => Box::new(WinUi::new(dark, accent.unwrap_or(uui_theme_winui::ACCENT))),
        "w10" => Box::new(Classic::w10()),
        "w9x" => Box::new(Classic::w9x()),
        _ => Box::new(Classic::w311()),
    }
}
