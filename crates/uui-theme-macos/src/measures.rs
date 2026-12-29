// SPDX-License-Identifier: MPL-2.0

//! Every number and colour of the theme, each tagged with its origin as
//! `docs/temas.md` marks it:
//!
//! - `[capture (P13)]`: measured on captures of the original sent by Eric
//!   (`docs/temas.md` §3.2). Their provenance is the open item P13 of
//!   `docs/workflows.md`.
//! - `[HIG typography]`: the table of text styles of macOS in Apple's Human
//!   Interface Guidelines (`ORIGEM.md`).
//! - `[published measurement]`: measurements published by developers, cited in
//!   the same section.
//! - `[from memory, to be checked]`: the document says so.
//! - `[prior knowledge via the mockup]`: a colour of our own `THEMES.mac` in
//!   `poc/temas-desktop/temas.js`, which names no source for it. To be replaced
//!   (`ORIGEM.md`).
//! - `[our choice]`: ours, to be reviewed. "mockup" means the measure comes
//!   from the same `THEMES.mac`.

use uui_theme::{CaptionAlign, CaptionButton, CaptionShape, Corner, Rgb, Side, Size, TextRole};

/// The default accent. `[prior knowledge via the mockup]`
pub const ACCENT: Rgb = 0x007AFF;
/// The accent the mockup uses with the dark scheme.
/// `[prior knowledge via the mockup]`
pub const ACCENT_DARK: Rgb = 0x0A84FF;

/// The colours of one scheme. Alphas are 0 to 255.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Palette {
    pub window: Rgb,
    pub view: Rgb,
    pub side_bar: Rgb,
    pub side_selected: Rgb,
    pub text: Rgb,
    pub text_dim: Rgb,
    pub text_disabled: Rgb,
    pub title_text: Rgb,
    pub line: Rgb,
    pub border: Rgb,
    pub button: Rgb,
    pub field: Rgb,
    pub field_line: Rgb,
    pub track: Rgb,
    pub card: Rgb,
    pub card_line: Rgb,
    pub menu: Rgb,
    pub menu_line: Rgb,
    pub tool_icon: Rgb,
    pub glass: Rgb,
    pub segment_on: Rgb,
    /// Colour of the translucent layers (hover, press): black on light.
    pub ink: Rgb,
    pub glass_line_alpha: u8,
    pub search_fill_alpha: u8,
    pub contour: Rgb,
    pub contour_alpha: u8,
    /// Light hairline inside the contour; 0 for none.
    pub inner_line_alpha: u8,
    pub error: Rgb,
}

/// Light scheme. `[prior knowledge via the mockup]`, except where noted.
pub const LIGHT: Palette = Palette {
    window: 0xF5F5F5, // [our choice]: apart enough from the side bar to read as another surface
    view: 0xFFFFFF,
    side_bar: 0xEBEBEB,
    side_selected: 0xE0E0E0, // [capture (P13)] "about 4% darker"
    text: 0x262626,
    text_dim: 0x7F7F82,
    text_disabled: 0xB4B4B6,
    title_text: 0x4C4C4C,
    line: 0xE3E3E3,
    border: 0xB3B3B5,
    button: 0xE3E3E5, // [capture (P13)] "flat grey"; the value is the mockup's
    field: 0xFFFFFF,  // [from memory, to be checked]
    field_line: 0xD6D6D8, // [from memory, to be checked]
    track: 0xE0E0E2,
    card: 0xFAFAFB, // [our choice]: between the window and the view
    card_line: 0xE1E1E3,
    menu: 0xF1F1F1,
    menu_line: 0xC9C9C9,
    tool_icon: 0x6E6E72,
    glass: 0xF8F8F8, // [capture (P13)] "almost white"; the value is the mockup's
    segment_on: 0xFFFFFF,
    ink: 0x000000,
    glass_line_alpha: 23,  // 9%
    search_fill_alpha: 23, // [capture (P13)] "about 9% darker"
    contour: 0x000000,
    contour_alpha: 51,     // [capture (P13)] "about 20% black"
    inner_line_alpha: 0,
    error: 0xE0444E, // the rim of the red light, reused; the mockup's value, not a capture
};

/// Dark scheme. `[prior knowledge via the mockup]`, except where noted.
pub const DARK: Palette = Palette {
    window: 0x2B2B2D,
    view: 0x1E1E1E,
    side_bar: 0x262628,
    side_selected: 0x38383B,
    text: 0xE6E6E6,
    text_dim: 0x9A9A9D,
    text_disabled: 0x5F5F61,
    title_text: 0xD8D8D8,
    line: 0x3A3A3C,
    border: 0x6A6A6D,
    button: 0x3E3E41,
    field: 0x2A2A2C,
    field_line: 0x4C4C4F,
    track: 0x3E3E41,
    card: 0x262628,
    card_line: 0x3A3A3C,
    menu: 0x2F2F31,
    menu_line: 0x505053,
    tool_icon: 0xB4B4B6,
    glass: 0x38383B,
    segment_on: 0x636366,
    ink: 0xFFFFFF,
    glass_line_alpha: 26,
    search_fill_alpha: 26,
    contour: 0x000000,
    contour_alpha: 217,
    inner_line_alpha: 33, // [capture (P13)] "a light hairline inside"
    error: 0xFF5A5F,      // [capture (P13)] the red light, reused
};

/// Text on the accent and on the error colour. `[our choice]` (mockup).
pub const ON_ACCENT: Rgb = 0xFFFFFF;
/// Darkening of the track of sliders and progress, which otherwise hardly
/// shows on the window colour. `[our choice]`
pub const TRACK_SHADE: u8 = 16;
/// The knob of the switch and of the slider. `[our choice]` (mockup).
pub const KNOB: Rgb = 0xFFFFFF;

/// A traffic light: face and rim. Faces and "darker rim" are
/// `[capture (P13)]`; the rim values are `[prior knowledge via the mockup]`.
pub type Light = (Rgb, Rgb);
/// Close.
pub const RED: Light = (0xFF5A5F, 0xE0444E);
/// Minimize.
pub const YELLOW: Light = (0xFCC800, 0xDFB320);
/// Maximize and restore.
pub const GREEN: Light = (0x33C95A, 0x24AD4C);
/// A light of an inactive window or a disabled button, light and dark.
/// `[our choice]`.
pub const GREY_LIGHT: (Light, Light) = ((0xD6D6D8, 0xC3C3C6), (0x55555A, 0x66666B));
/// Glyph shown on a light under the pointer: black at this alpha.
/// `[our choice]` (mockup).
pub const GLYPH_ALPHA: u8 = 140;

/// Diameter of a light. `[capture (P13)]` `[published measurement]`
pub const LIGHT_SIZE: i32 = 14;
/// Distance from one light to the next is 23. Same origin.
pub const LIGHT_GAP: i32 = 23 - LIGHT_SIZE;
/// Separate title bar. `[published measurement]`
pub const TITLE_BAR: i32 = 32;
/// Window corner. `[capture (P13)]`
pub const WINDOW_RADIUS: i32 = 16;

/// From this height a button is a capsule. `[published measurement]`
pub const CAPSULE_FROM: i32 = 28;
/// Width of the focus ring, rounded from 3.5. `[from memory, to be checked]`
pub const FOCUS_RING: i32 = 3;
/// Opacity of the focus ring. `[from memory, to be checked]` "50%".
pub const FOCUS_ALPHA: u8 = 128;

/// The radius of each corner. A button as high as [`CAPSULE_FROM`] is a capsule
/// unless the app gives it a radius.
pub const fn corner(corner: Corner) -> i32 {
    match corner {
        Corner::Button | Corner::Field => 6, // [capture (P13)]
        Corner::IconButton | Corner::Fab | Corner::Segment => i32::MAX, // [our choice] (mockup)
        Corner::Chip => 7,                   // [our choice] (mockup)
        Corner::Check => 4,                  // [our choice] (mockup)
        Corner::Card | Corner::Snackbar => 12, // [our choice] (mockup)
        Corner::Dialog => 22,                // [our choice] (mockup)
        Corner::Menu => 10,                  // [our choice] (mockup)
        Corner::MenuItem | Corner::Tooltip => 6, // [our choice]
        Corner::SideItem => 8,               // [capture (P13)]
        Corner::Row => 8,                    // [our choice]: one radius for both selections
        _ => 0,
    }
}

/// Height of the slider and progress tracks. `[our choice]` (mockup).
pub const SLIDER_LINE: i32 = 4;

/// Shadows as blur, vertical offset and alpha. `[our choice]`: softer than the
/// mockup's, whose numbers come out much darker with this renderer.
pub type Shadow = (i32, i32, u8);
/// Menus and tooltips.
pub const MENU_SHADOW: Shadow = (16, 5, 52);
/// Dialogs.
pub const DIALOG_SHADOW: Shadow = (28, 9, 66);
/// Elevated cards and snackbars.
pub const CARD_SHADOW: Shadow = (8, 2, 40);
/// Under a raised button. `[our choice]` (mockup)
pub const BUTTON_SHADOW: Shadow = (4, 1, 40);

/// A button of each size: height, room at the sides and icon. The label is always the one of 13 points. 24, 28 and 36 are the regular, the
/// large and the extra large of the system (`docs/temas.md` §3.2), and nothing is higher there; the rest is `[our choice]`.
pub const BUTTONS: [(i32, i32, i32); 5] = [(20, 10, 14), (24, 14, 16), (28, 16, 16), (36, 20, 16), (36, 28, 16)];
/// An icon button of each size: the side of the circle and the icon. 28 and 36 as `Size::IconButton` says. `[our choice]`
pub const ICON_BUTTONS: [(i32, i32); 5] = [(24, 14), (28, 16), (32, 16), (36, 16), (36, 16)];
/// A floating button of each size: side, icon, room at the sides. The system has none: from the highest button on. `[our choice]`
pub const FABS: [(i32, i32, i32); 3] = [(36, 16, 14), (44, 16, 18), (52, 20, 20)];
/// The menu half of a split button: the arrow and the room at its sides. `[our choice]`
pub const SPLIT: (i32, i32) = (12, 7);
/// A filled card is the colour under it with this much of the ink. `[our choice]`
pub const CARD_FILL: u8 = 14;
/// The dimming layer behind a modal dialog, black. `[our choice]`
pub const SCRIM_ALPHA: u8 = 51;

/// Face names, in order. `docs/temas.md` §7.
pub const FACES: &[&str] = &["-apple-system", "Helvetica Neue", "Segoe UI"];

/// Character height, weight and line height of a role: the text styles of
/// macOS. `[HIG typography]`; which style a role takes is `[our choice]`.
pub const fn font(role: TextRole) -> (i32, u16, i32) {
    match role {
        TextRole::Body | TextRole::Chip | TextRole::Row | TextRole::Button | TextRole::ButtonMedium | TextRole::FabMedium | TextRole::ButtonLarge | TextRole::ButtonXLarge | TextRole::Menu | TextRole::Tab | TextRole::Segment => (13, 400, 16), // Body
        TextRole::Strong | TextRole::RowStrong | TextRole::Caption => (13, 600, 16),               // Body, emphasized
        TextRole::Small | TextRole::RowDetail | TextRole::RowNote | TextRole::Navigation => (11, 400, 14),                                    // Subheadline
        TextRole::Title => (17, 700, 22),                                    // Title 2, emphasized
        TextRole::Headline => (22, 700, 26),                                 // Title 1, emphasized
    }
}

/// The measures of the components, in points. Apple publishes none of them.
/// Those left out are the ones of [`Size::parent`].
pub const fn size(size: Size) -> Option<i32> {
    Some(match size {
        Size::Button => 24,      // [capture (P13)]
        Size::ButtonPad => 14,   // [our choice] (mockup)
        Size::ButtonMin => 68,   // [our choice]
        Size::Tool | Size::ToolWidth => 24, // [our choice] (mockup of the ribbon)
        Size::ToolIcon => 16,    // [our choice] (mockup)
        Size::ToolIconLarge => 28, // [our choice] (mockup)
        Size::RibbonTitle => 17, // [our choice] (mockup)
        Size::LooseTitle => 20,  // [our choice] (mockup)
        Size::IconButton => 28,  // [our choice] (mockup); 36 with the room of its group
        Size::Icon => 16,        // [our choice]
        Size::Fab => 36,         // [our choice]
        Size::Field => 24,       // [from memory, to be checked]
        Size::FieldPad => 7,     // [our choice] (mockup)
        Size::Check => 14,       // [our choice] (mockup)
        Size::SwitchWidth => 32, // [our choice] (mockup)
        Size::SwitchHeight => 18, // [our choice] (mockup)
        Size::SliderThumb | Size::SliderThumbHeight | Size::SliderTrack => 20, // [our choice] (mockup)
        Size::Progress => 6,     // [our choice] (mockup)
        Size::Tab | Size::Segment => 24, // [our choice]: tabs are segments
        Size::TabPad => 14,      // [our choice]
        Size::Chip => 24,        // [our choice]
        Size::Row => 26,         // [our choice] (mockup)
        Size::Row2 => 48,        // [our choice]: a line of 14 and a gap of 8 more
        Size::Row3 => 62,        // [our choice]: another line of 14
        Size::ListInset => 8,    // [our choice]: with a gap of 8, text starts where the bars' does
        Size::ColumnHeader => 24, // [our choice] (mockup)
        Size::MenuItem => 22,    // [our choice]
        Size::MenuSeparator => 11, // [our choice] (mockup)
        Size::MenuPad => 5,      // [our choice] (mockup)
        Size::MenuLead => 22,    // [our choice]: room for the check mark
        Size::MenuBar => 24,     // [our choice] (mockup)
        Size::ToolBar => 52,     // [capture (P13)]
        Size::ToolGroupPad => 4, // [capture (P13), derived]: the capsule of 36 of the document around 28
        Size::ToolGroupGap => 8, // [our choice]
        Size::StatusBar => 22,   // [our choice] (mockup)
        Size::SideItem => 28,    // [our choice]
        Size::SideInset => 8,    // [our choice]: as ListInset
        Size::SideIndent => 16,  // [our choice]
        Size::RailItem => 52,    // [our choice]
        Size::Rail => 76,        // [our choice]
        Size::SideBar => 220,    // [our choice]
        Size::NavigationBar => 56, // [our choice]
        Size::ScrollBar => 14,   // [our choice]
        Size::CardPad => 12,     // [our choice]
        Size::DialogPad => 16,   // [our choice]
        Size::Gap => 8,          // [our choice]
        Size::ButtonGap => 6,    // [our choice]
        Size::Spacing => 16,     // [our choice]
        Size::CalendarDay => 28, // [our choice]
        _ => return None,
    })
}

/// The window buttons: on the left, centred in the row (`docs/temas.md` §2.1,
/// `docs/scaffold.md` T1 and T2).
pub const CAPTION: CaptionShape = CaptionShape {
    height: TITLE_BAR,
    side: Side::Left,
    order: &[CaptionButton::Close, CaptionButton::Minimize, CaptionButton::Maximize],
    system_box: false,
    width: LIGHT_SIZE,
    close_width: LIGHT_SIZE,
    button_height: LIGHT_SIZE,
    gap: LIGHT_GAP,
    margin: 9,          // [published measurement] same margin above and left
    unified_margin: 19, // [capture (P13)] centre at 26 from the left
    align: CaptionAlign::Centre,
    centre_title: true,
    icon: false,
    title_margin: 0,
    joins: true,
    radius: WINDOW_RADIUS,
    bottom_radius: WINDOW_RADIUS,
    border: 1, // [our choice]: the contour line is the whole border
    group_hover: true,
};

// The ribbon and the movable toolbars: `[our choice]` (mockup, `docs/ribbon.md`).

/// The corner of a tool, of a box and of a tile.
pub const TOOL_RADIUS: i32 = 6;
/// Opacity of the ink behind a tool under the pointer and held, and of the accent behind one that is on.
pub const TOOL_HOT: u8 = 11;
/// The same, held.
pub const TOOL_PUSHED: u8 = 23;
/// The same, on.
pub const TOOL_ON: u8 = 31;
/// The ink behind a box of a toolbar, at rest and under the pointer.
pub const BOX_FILL: u8 = 10;
/// The same, pointed at.
pub const BOX_HOT: u8 = 19;
/// The room of the arrow of a box, from its end.
pub const BOX_ARROW: i32 = 18;
/// The arrow of a box in the light scheme.
pub const ARROW: Rgb = 0xA0A0A5;
/// The dots of a handle in the light scheme.
pub const GRIP: Rgb = 0xC2C2C6;
/// In the dark one, this much of the dim text over the window.
pub const GRIP_SOFT: u8 = 140;
/// The corner of a docked bar.
pub const BAR_RADIUS: i32 = 8;
/// Its line, in ink over its face, and that of a loose one.
pub const BAR_LINE: u8 = 15;
/// The same of a loose one.
pub const LOOSE_LINE: u8 = 20;
/// Under a docked bar.
pub const BAR_SHADOW: Shadow = (2, 1, 10);
/// Under a loose one.
pub const LOOSE_SHADOW: Shadow = (18, 5, 26);
/// The page of a tile, light in every scheme.
pub const PAGE: Rgb = 0xFFFFFF;
