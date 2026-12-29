// SPDX-License-Identifier: MPL-2.0

//! The palettes and the measures of the theme. Each number is one of
//! [`crate::cupertino`], which names its source, or has a tag:
//!
//! - `[HIG]`: Apple's Human Interface Guidelines, text and tables only
//!   (`ORIGEM.md` has the page and the date);
//! - `[our choice]`: ours, to be reviewed.

use uui_scene::shape::mix;
use uui_theme::{CaptionAlign, CaptionButton, CaptionShape, Corner, Rgb, Side, Size, TextRole};

use crate::cupertino::{self as c, Argb, Dynamic};

/// The default accent, the system blue. In the dark scheme it takes its dark
/// value, as every colour of [`ACCENTS`] does.
pub const ACCENT: Rgb = c::SYSTEM_BLUE.light.rgb();

/// The system colours that serve as an accent.
pub const ACCENTS: [(&str, Dynamic); 11] = [
    ("Blue", c::SYSTEM_BLUE),
    ("Purple", c::SYSTEM_PURPLE),
    ("Pink", c::SYSTEM_PINK),
    ("Red", c::SYSTEM_RED),
    ("Orange", c::SYSTEM_ORANGE),
    ("Brown", c::SYSTEM_BROWN),
    ("Green", c::SYSTEM_GREEN),
    ("Mint", c::SYSTEM_MINT),
    ("Cyan", c::SYSTEM_CYAN),
    ("Indigo", c::SYSTEM_INDIGO),
    ("Graphite", c::SYSTEM_GREY),
];

/// Text on the accent: `primaryContrastingColor` of theme.dart.
pub const ON_ACCENT: Rgb = 0xFFFFFF;
/// The knobs: `CupertinoColors.white` of switch.dart and thumb_painter.dart.
pub const KNOB: Rgb = 0xFFFFFF;

/// The colours of one scheme. Those with opacity stay so when what is behind
/// them is not known; the others are worked out over the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Palette {
    pub window: Rgb,
    pub view: Rgb,
    /// A group on another group.
    pub nested: Rgb,
    pub side_bar: Rgb,
    /// Bars at the bottom, the status bar and the command band.
    pub bar: Rgb,
    pub bar_line: Argb,
    pub text: Rgb,
    pub text_dim: Rgb,
    pub text_disabled: Rgb,
    pub placeholder: Rgb,
    /// Titles of columns.
    pub header: Rgb,
    /// Icon and label of what is not the current place.
    pub inactive: Rgb,
    pub line: Rgb,
    pub error: Rgb,
    /// The four fills, from the strongest.
    pub fills: [Argb; 4],
    /// A pressed or a chosen row.
    pub row: Rgb,
    pub field: Rgb,
    pub field_disabled: Rgb,
    pub field_line: Argb,
    pub segment_on: Rgb,
    pub dialog: Rgb,
    pub menu: Rgb,
    pub menu_line: Argb,
    pub switch_on: Rgb,
    /// Colour of the layer of the pointer: black on light.
    pub ink: Rgb,
    /// Faces of a window button: inactive, at rest, hot and pushed.
    pub buttons: [Rgb; 4],
    pub contour: Rgb,
}

const fn palette(dark: bool) -> Palette {
    let window = c::SYSTEM_GROUPED_BACKGROUND.get(dark).rgb();
    let view = c::SECONDARY_SYSTEM_GROUPED_BACKGROUND.get(dark).rgb();
    let line = c::SEPARATOR.get(dark);
    Palette {
        window,
        view,
        nested: c::TERTIARY_SYSTEM_GROUPED_BACKGROUND.get(dark).rgb(),
        // [our choice]: the background of the sidebar appearance is not published
        side_bar: c::SECONDARY_SYSTEM_BACKGROUND.get(dark).rgb(),
        bar: c::TAB_BAR.get(dark).over(window),
        bar_line: c::TAB_BAR_LINE.get(dark),
        text: c::LABEL.get(dark).rgb(),
        text_dim: c::SECONDARY_LABEL.get(dark).over(view),
        text_disabled: c::TERTIARY_LABEL.get(dark).over(view),
        placeholder: c::PLACEHOLDER_TEXT.get(dark).over(view),
        header: c::LIST_HEADER.get(dark).rgb(),
        inactive: c::INACTIVE_GRAY.get(dark).rgb(),
        line: line.over(view),
        error: c::SYSTEM_RED.get(dark).rgb(),
        fills: [
            c::SYSTEM_FILL.get(dark),
            c::SECONDARY_SYSTEM_FILL.get(dark),
            c::TERTIARY_SYSTEM_FILL.get(dark),
            c::QUATERNARY_SYSTEM_FILL.get(dark),
        ],
        row: c::SYSTEM_GREY_4.get(dark).rgb(),
        field: c::FIELD.get(dark).rgb(),
        field_disabled: c::FIELD_DISABLED.get(dark).rgb(),
        field_line: c::FIELD_LINE.get(dark),
        segment_on: c::SEGMENT_THUMB.get(dark).rgb(),
        // the original has a blur under it; over a plain window it is this
        dialog: c::DIALOG.get(dark).over(if dark { c::SYSTEM_GROUPED_BACKGROUND.dark_elevated.rgb() } else { view }),
        menu: c::MENU.get(dark).rgb(),
        // [our choice]: without the blur and the wide shadow of the original, a
        // menu would not stand out from a dark view
        menu_line: line,
        switch_on: c::SYSTEM_GREEN.get(dark).rgb(),
        ink: if dark { 0xFFFFFF } else { 0 },
        // [our choice], from the system greys
        buttons: if dark {
            [c::SYSTEM_GREY_5.dark.rgb(), c::SYSTEM_GREY_3.dark.rgb(), c::SYSTEM_GREY_2.dark.rgb(), c::SYSTEM_GREY.dark.rgb()]
        } else {
            [c::SYSTEM_GREY_5.light.rgb(), c::SYSTEM_GREY_4.light.rgb(), c::SYSTEM_GREY_3.light.rgb(), c::SYSTEM_GREY_2.light.rgb()]
        },
        // [our choice]
        contour: mix(window, if dark { 0xFFFFFF } else { 0 }, if dark { 56 } else { 46 }),
    }
}

/// Light scheme.
pub const LIGHT: Palette = palette(false);
/// Dark scheme, at the base level (black behind the groups).
pub const DARK: Palette = palette(true);

/// The layer of the pointer over a filled button, which a touch system does not
/// have. `[our choice]`; what has no face at rest takes the quaternary fill.
pub const HOT_ALPHA: u8 = 15;

/// The radius of each corner.
pub const fn corner(corner: Corner) -> i32 {
    match corner {
        Corner::Button => c::BUTTON_CORNER,
        Corner::Field => c::FIELD_CORNER,
        Corner::Segment => c::SEGMENT_CORNER.0,
        Corner::Check => c::CHECK_CORNER * CHECK / c::CHECK,
        Corner::Card => c::GROUP_CORNER,
        Corner::Dialog => c::DIALOG_CORNER,
        Corner::Menu => c::MENU_CORNER,
        // the highlight of a row and of a menu item goes from side to side
        Corner::MenuItem | Corner::Row => 0,
        Corner::IconButton | Corner::Fab | Corner::Chip => i32::MAX, // [our choice]
        Corner::SideItem => 10,                                      // [our choice]
        Corner::Tooltip => 8,                                        // [our choice]
        Corner::Snackbar => 14,                                      // [our choice]
        _ => 0,
    }
}

/// Shadows as blur, vertical offset and alpha.
pub type Shadow = (i32, i32, u8);
/// Menus, tooltips and snackbars. `[our choice]`: menu_anchor.dart has 0.12 of
/// opacity with a blur of 50 grown by 50, too wide to paint on a weak machine.
pub const MENU_SHADOW: Shadow = (28, 8, 40);
/// Elevated cards and buttons, and the floating button. `[our choice]`
pub const CARD_SHADOW: Shadow = (10, 3, 30);
/// The knob of a slider: the first shadow of [`c::SLIDER_SHADOWS`], with the
/// opacity it has at the border, half of its own.
pub const KNOB_SHADOW: Shadow = (c::SLIDER_SHADOWS[0].1, c::SLIDER_SHADOWS[0].0, c::SLIDER_SHADOWS[0].2 / 2);
/// The thumb of a segmented control, the same way.
pub const SEGMENT_SHADOW: Shadow = (c::SEGMENT_SHADOWS[0].1, c::SEGMENT_SHADOWS[0].0, c::SEGMENT_SHADOWS[0].2 / 2);

/// Face names, in order: names only, no font comes with the theme.
pub const FACES: &[&str] = &["-apple-system", "SF Pro", "Helvetica Neue", "Segoe UI", "Roboto"];

/// Character height, weight and line height of a role. The sizes and weights
/// are those of text_theme.dart; the line heights, those of the table of the
/// default Dynamic Type size (`[HIG]`, Typography).
///
/// The letter spacing of the original (-0.41 at 17, 0.38 at 34) has no place in
/// a [`uui_theme::TextStyle`].
pub const fn font(role: TextRole) -> (i32, u16, i32) {
    match role {
        TextRole::Body | TextRole::Chip | TextRole::Row | TextRole::Button | TextRole::ButtonMedium | TextRole::FabMedium | TextRole::ButtonLarge | TextRole::ButtonXLarge | TextRole::Menu => (17, 400, 22), // `textStyle`, `actionTextStyle`; Body
        TextRole::Strong | TextRole::RowStrong | TextRole::Title => (17, 600, 22),                 // `navTitleTextStyle`, dialog title; Headline
        TextRole::Tab | TextRole::Segment => (13, 500, 18),                  // sliding_segmented_control.dart; Footnote
        TextRole::Navigation => (10, 500, 12),                               // `tabLabelTextStyle`; the line is [our choice]
        TextRole::Small | TextRole::RowDetail | TextRole::RowNote => (13, 400, 18),                                    // headers and footers of list_section.dart; Footnote
        TextRole::Headline => (34, 700, 41),                                 // `navLargeTitleTextStyle`; Large Title
        TextRole::Caption => (15, 600, 20),                                  // [our choice]: Subhead, emphasized
    }
}

/// The measures of the components. Those left out are the ones of
/// [`Size::parent`].
pub const fn size(size: Size) -> Option<i32> {
    Some(match size {
        Size::Button => c::BUTTON,
        Size::ButtonPad => c::BUTTON_PAD,
        Size::ButtonMin => c::BUTTON, // a button is at least square
        Size::Tool | Size::ToolWidth => 32,
        Size::ToolIcon => 19,
        Size::ToolIconLarge => 28,
        Size::RibbonTitle => 17,
        Size::LooseTitle => 22,
        Size::IconButton => c::TOUCH,
        Size::Icon => c::BUTTON_ICON,
        Size::NavigationIcon => c::TAB_ICON,
        Size::ExpanderHeader => c::EXPANDER,
        Size::Fab => 56, // [our choice]
        Size::Field => c::SEARCH, // a line of 22 and twice the 7 of the padding
        Size::FieldPad => c::FIELD_PAD,
        Size::Check => CHECK,
        Size::CheckRow => c::TOUCH,
        Size::SwitchWidth => c::SWITCH.0,
        Size::SwitchHeight => c::SWITCH.1,
        Size::SliderThumb | Size::SliderThumbHeight => c::THUMB,
        Size::SliderTrack => c::SLIDER,
        Size::Progress => c::PROGRESS,
        Size::Tab | Size::Segment => c::SEGMENT, // tabs are segments
        Size::TabPad => c::SEGMENT_PAD,
        Size::Chip => 32, // [our choice]: the medium button
        Size::Row => c::ROW,
        Size::Row2 => c::ROW_2,
        Size::Row3 => c::ROW_2 + 18, // [our choice]: another line of 18
        Size::ListInset => 0,
        Size::RowPad => c::ROW_PAD,
        Size::ColumnHeader => 32, // [our choice]
        Size::MenuItem => c::MENU_ITEM,
        Size::MenuSeparator => c::MENU_SEPARATOR,
        Size::MenuPad | Size::MenuPadX => 0,
        Size::MenuLead => c::MENU_LEAD,
        Size::MenuBar => 32, // [our choice]
        Size::ToolBar => c::NAV_BAR,
        Size::ToolGroupPad => 0,
        Size::ToolGroupGap => c::NAV_BAR_PAD,
        Size::StatusBar => 28, // [our choice]
        Size::SideItem => c::ROW,
        Size::SideSection => 36, // [our choice]
        Size::SideInset => 8,    // [our choice]
        Size::SideIndent => 16,  // [our choice]
        Size::RailItem => 56,    // [our choice]
        Size::Rail => 88,        // [our choice]
        Size::SideBar => 280,    // [our choice]
        Size::NavigationBar => c::TAB_BAR_HEIGHT,
        Size::ScrollBar => c::SCROLL_THUMB.1 + 2 * c::SCROLL_MARGIN,
        Size::CardPad => c::NAV_BAR_PAD,
        Size::DialogPad => c::DIALOG_PAD,
        Size::Gap => 8,          // [our choice]
        Size::Spacing => c::NAV_BAR_PAD,
        Size::CalendarDay => c::TOUCH,
        _ => return None,
    })
}

/// Side of a check box and of a radio button: a line of the body text. The
/// original has the 14 of a desktop, too small beside text of 17; the system
/// itself has neither control. The corner, the strokes and the dot keep the
/// proportions of the original. `[our choice]`
pub const CHECK: i32 = 22;
/// Diameter of a window button. `[our choice]`
pub const BUTTON_SIZE: i32 = 16;
/// Corner of a window. `[our choice]`
pub const WINDOW_RADIUS: i32 = 14;

/// The window buttons: at the leading edge of the tool bar (`[HIG]`, Windows,
/// iPadOS), centred in the row (`docs/scaffold.md` T1 and T2). A phone has no
/// window frame, and Apple publishes no measure of the one of a tablet: the
/// numbers are `[our choice]`.
pub const CAPTION: CaptionShape = CaptionShape {
    height: 36,
    side: Side::Left,
    order: &[CaptionButton::Close, CaptionButton::Minimize, CaptionButton::Maximize],
    system_box: false,
    width: BUTTON_SIZE,
    close_width: BUTTON_SIZE,
    button_height: BUTTON_SIZE,
    gap: 8,
    margin: 12,
    unified_margin: 20,
    align: CaptionAlign::Centre,
    centre_title: true,
    icon: false,
    title_margin: 0,
    joins: true,
    radius: WINDOW_RADIUS,
    bottom_radius: WINDOW_RADIUS,
    border: 1,
    group_hover: false,
};

// The ribbon and the movable toolbars: `[our choice]` (mockup, `docs/ribbon.md`).

/// The corner of a tool, of a box and of a tile.
pub const TOOL_RADIUS: i32 = 9;
/// Opacity of the ink behind a tool under the pointer.
pub const TOOL_HOT: u8 = 10;
/// The same, held.
pub const TOOL_PUSHED: u8 = 26;
/// Opacity of the accent behind a tool that is on.
pub const TOOL_ON: u8 = 36;
/// The same, pointed at or held.
pub const TOOL_ON_HOT: u8 = 48;
/// The room of the arrow of a box, from its end.
pub const BOX_ARROW: i32 = 18;
/// The dots of a handle of the dark scheme: this much of the dim text over the window.
pub const GRIP_SOFT: u8 = 150;
/// The corner of a docked bar: a capsule at its usual height.
pub const BAR_RADIUS: i32 = 19;
/// The corner of a loose one.
pub const LOOSE_RADIUS: i32 = 16;
/// The surface of the groups of a ribbon. `[ours]` (mockup)
pub const PANEL_RADIUS: i32 = 14;
/// Under a docked bar.
pub const BAR_SHADOW: Shadow = (4, 1, 26);
/// The page of a tile, light in every scheme.
pub const PAGE: Rgb = 0xFFFFFF;
