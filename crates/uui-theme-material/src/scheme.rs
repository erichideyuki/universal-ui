// SPDX-License-Identifier: MPL-2.0

//! Colour schemes, as `0x00RRGGBB`. Copied from our own `poc/janela/src/lite_colors.rs` (the "Material colour
//! calculation" row, HCT), which was generated from the mockup's colour code. Not edited by hand.

/// A seed colour: one of the schemes computed beforehand (no floating point at run time).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seed {
    #[default]
    /// `#415f91` (`Azul` in the proof of concept).
    Blue,
    /// `#2e7d32` (`Verde` in the proof of concept).
    Green,
    /// `#b3261e` (`Vermelho` in the proof of concept).
    Red,
    /// `#6750a4` (`Roxo` in the proof of concept).
    Purple,
    /// `#c75b12` (`Laranja` in the proof of concept).
    Orange,
    /// `#00696d` (`Petroleo` in the proof of concept).
    Teal,
}

impl Seed {
    /// Every seed, in the order of the table.
    pub const ALL: [Seed; 6] = [Seed::Blue, Seed::Green, Seed::Red, Seed::Purple, Seed::Orange, Seed::Teal];

    /// The chosen colour, as `0x00RRGGBB`.
    pub const fn color(self) -> u32 {
        [0x415F91, 0x2E7D32, 0xB3261E, 0x6750A4, 0xC75B12, 0x00696D][self as usize]
    }

    /// Name shown to the user.
    pub const fn name(self) -> &'static str {
        ["Blue", "Green", "Red", "Purple", "Orange", "Teal"][self as usize]
    }
}

/// The colour roles of Material 3 that the theme uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scheme {
    /// `primary`.
    pub primary: u32,
    /// `on-primary`.
    pub on_primary: u32,
    /// `primary-container`.
    pub primary_container: u32,
    /// `on-primary-container`.
    pub on_primary_container: u32,
    /// `secondary-container`.
    pub secondary_container: u32,
    /// `on-secondary-container`.
    pub on_secondary_container: u32,
    /// `surface`.
    pub surface: u32,
    /// `surface-low`.
    pub surface_low: u32,
    /// `surface-container`.
    pub surface_container: u32,
    /// `surface-high`.
    pub surface_high: u32,
    /// `surface-highest`.
    pub surface_highest: u32,
    /// `on-surface`.
    pub on_surface: u32,
    /// `on-surface-variant`.
    pub on_surface_variant: u32,
    /// `outline`.
    pub outline: u32,
    /// `outline-variant`.
    pub outline_variant: u32,
    /// `error`.
    pub error: u32,
    /// `on-error`.
    pub on_error: u32,
}

/// `SCHEMES[seed][dark]`.
#[rustfmt::skip]
pub static SCHEMES: [[Scheme; 2]; 6] = [
    // Blue
    [
        Scheme { primary: 0x415F91, on_primary: 0xFFFFFF, primary_container: 0xD6E3FF, on_primary_container: 0x001A46, secondary_container: 0xDAE2F9, on_secondary_container: 0x131C2B, surface: 0xFDFBFF, surface_low: 0xF3F3FA, surface_container: 0xEDEDF4, surface_high: 0xE7E8EE, surface_highest: 0xE2E2E9, on_surface: 0x191C20, on_surface_variant: 0x44474E, outline: 0x74777F, outline_variant: 0xC4C6D0, error: 0xBA1A1A, on_error: 0xFFFFFF },
        Scheme { primary: 0xAAC7FF, on_primary: 0x0A305F, primary_container: 0x274777, on_primary_container: 0xD6E3FF, secondary_container: 0x3E4759, on_secondary_container: 0xDAE2F9, surface: 0x1D2024, surface_low: 0x191C20, surface_container: 0x111318, surface_high: 0x282A2F, surface_highest: 0x33353A, on_surface: 0xE2E2E9, on_surface_variant: 0xC4C6D0, outline: 0x8E9099, outline_variant: 0x44474E, error: 0xFFB3AA, on_error: 0x6C0001 },
    ],
    // Green
    [
        Scheme { primary: 0x3C6939, on_primary: 0xFFFFFF, primary_container: 0xBCF0B4, on_primary_container: 0x002200, secondary_container: 0xD6E8CE, on_secondary_container: 0x111F0F, surface: 0xFAFDF4, surface_low: 0xF1F5EB, surface_container: 0xECEFE6, surface_high: 0xE6E9E0, surface_highest: 0xE0E4DB, on_surface: 0x191D17, on_surface_variant: 0x424940, outline: 0x72796F, outline_variant: 0xC2C9BD, error: 0xBA1A1A, on_error: 0xFFFFFF },
        Scheme { primary: 0xA1D39A, on_primary: 0x0A390F, primary_container: 0x245024, on_primary_container: 0xBCF0B4, secondary_container: 0x3B4B38, on_secondary_container: 0xD6E8CE, surface: 0x1D211B, surface_low: 0x191D17, surface_container: 0x10140F, surface_high: 0x272B25, surface_highest: 0x323630, on_surface: 0xE0E4DB, on_surface_variant: 0xC2C9BD, outline: 0x8C9388, outline_variant: 0x424940, error: 0xFFB3AA, on_error: 0x6C0001 },
    ],
    // Red
    [
        Scheme { primary: 0x904A42, on_primary: 0xFFFFFF, primary_container: 0xFFDAD5, on_primary_container: 0x3B0906, secondary_container: 0xFFDAD5, on_secondary_container: 0x2C1512, surface: 0xFCFCFC, surface_low: 0xFFF0EE, surface_container: 0xFCEAE7, surface_high: 0xF7E4E1, surface_highest: 0xF1DEDC, on_surface: 0x231918, on_surface_variant: 0x534341, outline: 0x857370, outline_variant: 0xD8C2BE, error: 0xBA1A1A, on_error: 0xFFFFFF },
        Scheme { primary: 0xFFB4A9, on_primary: 0x561E18, primary_container: 0x73342C, on_primary_container: 0xFFDAD5, secondary_container: 0x5D3F3B, on_secondary_container: 0xFFDAD5, surface: 0x271D1C, surface_low: 0x231918, surface_container: 0x1A1110, surface_high: 0x322826, surface_highest: 0x3D3231, on_surface: 0xF1DEDC, on_surface_variant: 0xD8C2BE, outline: 0xA08C89, outline_variant: 0x534341, error: 0xFFB3AA, on_error: 0x6C0001 },
    ],
    // Purple
    [
        Scheme { primary: 0x65558F, on_primary: 0xFFFFFF, primary_container: 0xE9DDFF, on_primary_container: 0x201047, secondary_container: 0xE8DEF8, on_secondary_container: 0x1E192B, surface: 0xFCFCFC, surface_low: 0xF8F2FA, surface_container: 0xF2ECF4, surface_high: 0xECE6EE, surface_highest: 0xE6E0E9, on_surface: 0x1D1B20, on_surface_variant: 0x49454E, outline: 0x7A757F, outline_variant: 0xCAC4CF, error: 0xBA1A1A, on_error: 0xFFFFFF },
        Scheme { primary: 0xCFBDFE, on_primary: 0x36275D, primary_container: 0x4D3D75, on_primary_container: 0xE9DDFF, secondary_container: 0x4A4458, on_secondary_container: 0xE8DEF8, surface: 0x211F24, surface_low: 0x1D1B20, surface_container: 0x141218, surface_high: 0x2B292F, surface_highest: 0x36343A, on_surface: 0xE6E0E9, on_surface_variant: 0xCAC4CF, outline: 0x948F99, outline_variant: 0x49454E, error: 0xFFB3AA, on_error: 0x6C0001 },
    ],
    // Orange
    [
        Scheme { primary: 0x8D4E2A, on_primary: 0xFFFFFF, primary_container: 0xFFDBCA, on_primary_container: 0x380D00, secondary_container: 0xFFDBCA, on_secondary_container: 0x2B160B, surface: 0xFCFCFC, surface_low: 0xFFF1EB, surface_container: 0xFCEAE3, surface_high: 0xF6E5DD, surface_highest: 0xF0DFD8, on_surface: 0x221A15, on_surface_variant: 0x52443D, outline: 0x85736C, outline_variant: 0xD7C2B9, error: 0xBA1A1A, on_error: 0xFFFFFF },
        Scheme { primary: 0xFFB690, on_primary: 0x542202, primary_container: 0x703715, on_primary_container: 0xFFDBCA, secondary_container: 0x5C4032, on_secondary_container: 0xFFDBCA, surface: 0x271E19, surface_low: 0x221A15, surface_container: 0x1A120E, surface_high: 0x322823, surface_highest: 0x3D332E, on_surface: 0xF0DFD8, on_surface_variant: 0xD7C2B9, outline: 0xA08D84, outline_variant: 0x52443D, error: 0xFFB3AA, on_error: 0x6C0001 },
    ],
    // Teal
    [
        Scheme { primary: 0x00696E, on_primary: 0xFFFFFF, primary_container: 0x9CF1F5, on_primary_container: 0x002123, secondary_container: 0xCCE8E9, on_secondary_container: 0x041F20, surface: 0xF7FDFD, surface_low: 0xEFF5F5, surface_container: 0xE9EFEF, surface_high: 0xE3E9E9, surface_highest: 0xDDE4E3, on_surface: 0x161D1D, on_surface_variant: 0x3F4949, outline: 0x6F7979, outline_variant: 0xBEC8C9, error: 0xBA1A1A, on_error: 0xFFFFFF },
        Scheme { primary: 0x80D4D8, on_primary: 0x00373A, primary_container: 0x005053, on_primary_container: 0x9CF1F5, secondary_container: 0x324B4C, on_secondary_container: 0xCCE8E9, surface: 0x1A2121, surface_low: 0x161D1D, surface_container: 0x0E1415, surface_high: 0x252B2B, surface_highest: 0x303636, on_surface: 0xDDE4E3, on_surface_variant: 0xBEC8C9, outline: 0x899393, outline_variant: 0x3F4949, error: 0xFFB3AA, on_error: 0x6C0001 },
    ],
];
