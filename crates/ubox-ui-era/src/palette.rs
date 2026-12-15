// SPDX-License-Identifier: MPL-2.0

//! The system-colour palettes of the era visuals.
//!
//! Colours are COLORREF values (`0x00BBGGRR`), the encoding used by the reference
//! (`visual.rs`) and by the 3.11 bridge specification. The canvas converts them to
//! `0x00RRGGBB` when it paints.

/// The index of a system colour in a [`Palette`].
///
/// The variants and their numbers are the public `COLOR_*` constants of the
/// Windows SDK, indices 0 to 20. Only some of them are used by the era drawing;
/// the whole set is kept because a palette is the system-colour contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum ColorIndex {
    /// `COLOR_SCROLLBAR` (0).
    Scrollbar = 0,
    /// `COLOR_BACKGROUND` (1).
    Background = 1,
    /// `COLOR_ACTIVECAPTION` (2).
    ActiveCaption = 2,
    /// `COLOR_INACTIVECAPTION` (3).
    InactiveCaption = 3,
    /// `COLOR_MENU` (4).
    Menu = 4,
    /// `COLOR_WINDOW` (5).
    Window = 5,
    /// `COLOR_WINDOWFRAME` (6).
    WindowFrame = 6,
    /// `COLOR_MENUTEXT` (7).
    MenuText = 7,
    /// `COLOR_WINDOWTEXT` (8).
    WindowText = 8,
    /// `COLOR_CAPTIONTEXT` (9).
    CaptionText = 9,
    /// `COLOR_ACTIVEBORDER` (10).
    ActiveBorder = 10,
    /// `COLOR_INACTIVEBORDER` (11).
    InactiveBorder = 11,
    /// `COLOR_APPWORKSPACE` (12).
    AppWorkspace = 12,
    /// `COLOR_HIGHLIGHT` (13).
    Highlight = 13,
    /// `COLOR_HIGHLIGHTTEXT` (14).
    HighlightText = 14,
    /// `COLOR_BTNFACE` (15).
    ButtonFace = 15,
    /// `COLOR_BTNSHADOW` (16).
    ButtonShadow = 16,
    /// `COLOR_GRAYTEXT` (17).
    GrayText = 17,
    /// `COLOR_BTNTEXT` (18).
    ButtonText = 18,
    /// `COLOR_INACTIVECAPTIONTEXT` (19).
    InactiveCaptionText = 19,
    /// `COLOR_BTNHIGHLIGHT` (20).
    ButtonHighlight = 20,
}

/// A complete system-colour palette: 21 colours in `ColorIndex` order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette([u32; 21]);

impl Palette {
    /// Builds a palette from 21 COLORREF values in `ColorIndex` order.
    ///
    /// This is how a host palette, read from the platform, enters the module.
    #[must_use]
    pub const fn from_colorrefs(colors: [u32; 21]) -> Self {
        Self(colors)
    }

    /// The raw 21 COLORREF values, in `ColorIndex` order.
    #[must_use]
    pub const fn colors(&self) -> &[u32; 21] {
        &self.0
    }

    /// The COLORREF value at `index`.
    #[must_use]
    pub const fn get(&self, index: ColorIndex) -> u32 {
        self.0[index as usize]
    }

    /// The default palette of Windows 3.1 (bridge spec w311, T-07).
    pub const W311: Self = Self([
        0xC0C0C0, 0xC0C0C0, 0x800000, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF, 0x000000, 0x000000, 0x000000,
        0xFFFFFF, 0xC0C0C0, 0xC0C0C0, 0xFFFFFF, 0x800000, 0xFFFFFF, 0xC0C0C0, 0x808080, 0x808080,
        0x000000, 0x000000, 0xFFFFFF,
    ]);

    /// The default palette of Windows 95/98/ME, as in the reference.
    pub const W9X: Self = Self([
        0xC0C0C0, 0x808000, 0x800000, 0x808080, 0xC0C0C0, 0xFFFFFF, 0x000000, 0x000000, 0x000000,
        0xFFFFFF, 0xC0C0C0, 0xC0C0C0, 0x808080, 0x800000, 0xFFFFFF, 0xC0C0C0, 0x808080, 0x808080,
        0x000000, 0xC0C0C0, 0xFFFFFF,
    ]);

    /// The default palette of Windows 10/11, as in the reference.
    pub const W10: Self = Self([
        0xC8C8C8, 0x000000, 0xD1B499, 0xDBCDBF, 0xF0F0F0, 0xFFFFFF, 0x646464, 0x000000, 0x000000,
        0x000000, 0xB4B4B4, 0xFCF7F4, 0xABABAB, 0xD77800, 0xFFFFFF, 0xF0F0F0, 0xA0A0A0, 0x6D6D6D,
        0x000000, 0x000000, 0xFFFFFF,
    ]);
}
