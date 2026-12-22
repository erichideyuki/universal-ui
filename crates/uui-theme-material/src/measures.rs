// SPDX-License-Identifier: MPL-2.0

//! The one table of dimensions. `btn` to `r` are the `STYLES` of our mockup
//! `poc/material-desktop/index.html` (the same as `poc/janela/src/tokens.rs`),
//! under the same names (without `item`, `margin`, `av` and the search and
//! avatar entries, which no part of this theme uses); the fields after "beyond the mockup" say where each
//! one comes from. `ORIGEM.md` lists the choices to be reviewed.

/// A radius that always gives a pill or a circle.
pub(crate) const FULL: i32 = i32::MAX;

/// Corner radii of one flavour.
#[derive(Debug)]
pub(crate) struct Radii {
    pub card: i32,
    pub btn: i32,
    pub ibtn: i32,
    pub search: i32,
    pub rail_open: i32,
    pub rail_item: i32,
    pub menu: i32,
    pub menu_item: i32,
    pub fab: i32,
    pub field: i32,
    pub chip: i32,
    pub bar: i32,
    pub sw: i32,
    pub list: i32,
}

/// Dimensions of one flavour, in pixels.
#[derive(Debug)]
pub(crate) struct Measures {
    // --- the mockup's table ---
    pub btn: i32,
    pub bpad: i32,
    pub field: i32,
    pub list: i32,
    pub chip: i32,
    pub icon: i32,
    pub sicon: i32,
    pub cb: i32,
    pub row: i32,
    pub bar: i32,
    pub tab: i32,
    pub pad: i32,
    pub gap: i32,
    pub lgap: i32,
    pub ui: i32,
    pub body: i32,
    pub small: i32,
    pub title: i32,
    pub rail: i32,
    pub rail_open: i32,
    pub nav_open: i32,
    pub sw: [i32; 2],
    pub shadow: bool,
    pub r: Radii,
    // --- beyond the mockup ---
    /// Menu item of a popup: `poc/janela/src/theme_material.rs` (40 for the
    /// reference), the mockup's `item` for the other two.
    pub menu_item: i32,
    /// Space above and below the items of a popup (mockup `drawPopup`).
    pub menu_pad: i32,
    /// Side of the floating action button (mockup `rail`: 56, `btn + 8`).
    pub fab: i32,
    /// Item of a rail (mockup `rail`: 60 in the reference, 0.68 of `rail`).
    pub rail_cell: i32,
    /// Navigation bar: 64 in universal-material for the reference; ours else.
    pub nav_bar: i32,
    /// Height of the thumb of a slider (mockup `compView`: 44, `cb + 6`).
    pub thumb_h: i32,
    /// Thickness of the slider track (mockup: 16 reference, 4 else).
    pub track: i32,
    /// Height of a progress bar (universal-material: 4).
    pub progress: i32,
    /// Scroll bar thickness (our choice).
    pub scroll: i32,
    /// Status bar height (our choice).
    pub status: i32,
    /// Smallest button width (our choice).
    pub button_min: i32,
    /// Title bar height (mockup `frame`: 30).
    pub caption: i32,
    /// Caption button width (mockup `frame`: 46).
    pub caption_button: i32,
    /// Dialog corner (universal-material: extra large, 28; ours else).
    pub dialog_radius: i32,
}

pub(crate) static REFERENCE: Measures = Measures {
    btn: 40, bpad: 24, field: 56, list: 56, chip: 32, icon: 24, sicon: 18, cb: 18, row: 36, bar: 36, tab: 48,
    pad: 16, gap: 16, lgap: 8, ui: 14, body: 14, small: 12, title: 22, rail: 80, rail_open: 240, nav_open: 56, sw: [52, 32], shadow: true,
    r: Radii { card: 12, btn: FULL, ibtn: FULL, search: FULL, rail_open: FULL, rail_item: FULL, menu: 4, menu_item: 0, fab: 16, field: 4, chip: 8, bar: 4, sw: FULL, list: 0 },
    menu_item: 40, menu_pad: 8, fab: 56, rail_cell: 60, nav_bar: 64, thumb_h: 44, track: 16, progress: 4, scroll: 12, status: 28,
    button_min: 64, caption: 30, caption_button: 46, dialog_radius: 28,
};

pub(crate) static LITE: Measures = Measures {
    btn: 32, bpad: 16, field: 40, list: 36, chip: 28, icon: 20, sicon: 16, cb: 16, row: 28, bar: 32, tab: 40,
    pad: 16, gap: 12, lgap: 8, ui: 13, body: 14, small: 12, title: 20, rail: 76, rail_open: 216, nav_open: 40, sw: [40, 22], shadow: false,
    r: Radii { card: 12, btn: 12, ibtn: 8, search: 12, rail_open: 12, rail_item: 8, menu: 8, menu_item: 8, fab: 8, field: 4, chip: 8, bar: 4, sw: 8, list: 8 },
    menu_item: 32, menu_pad: 4, fab: 40, rail_cell: 52, nav_bar: 64, thumb_h: 22, track: 4, progress: 4, scroll: 10, status: 24,
    button_min: 56, caption: 30, caption_button: 46, dialog_radius: 12,
};

pub(crate) static DENSE: Measures = Measures {
    btn: 24, bpad: 12, field: 30, list: 26, chip: 22, icon: 16, sicon: 13, cb: 13, row: 22, bar: 24, tab: 30,
    pad: 12, gap: 8, lgap: 6, ui: 12, body: 13, small: 11, title: 17, rail: 64, rail_open: 176, nav_open: 30, sw: [30, 16], shadow: false,
    r: Radii { card: 9, btn: 9, ibtn: 6, search: 9, rail_open: 9, rail_item: 6, menu: 6, menu_item: 6, fab: 6, field: 3, chip: 6, bar: 3, sw: 6, list: 6 },
    menu_item: 24, menu_pad: 4, fab: 32, rail_cell: 44, nav_bar: 48, thumb_h: 19, track: 4, progress: 3, scroll: 8, status: 20,
    button_min: 44, caption: 24, caption_button: 36, dialog_radius: 9,
};

/// Opacities of the state layers, in 1/255.
pub(crate) mod layer {
    /// Mouse over: 8 % (mockup).
    pub const HOVER: u8 = 20;
    /// Held down: 16 % (mockup).
    pub const PUSHED: u8 = 41;
    /// Disabled container: 12 % (mockup).
    pub const DISABLED_BOX: u8 = 31;
    /// Disabled content: 38 % (mockup and janela).
    pub const DISABLED_INK: u8 = 97;
    /// Scrim: 32 % (mockup; universal-material dialog).
    pub const SCRIM: u8 = 82;
    /// Chosen option of a reference menu: primary at 12 % (janela).
    pub const CHOSEN: u8 = 31;
    /// Shadow of the reference elevation: black at 30 % (mockup).
    pub const SHADOW: u8 = 77;
}
