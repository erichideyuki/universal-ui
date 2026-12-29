// SPDX-License-Identifier: MPL-2.0 AND MIT
//
// The values tagged with a file name are ported from WinUI 3
// (github.com/microsoft/microsoft-ui-xaml, tag winui3/release/2.7.2, commit
// 1b5b1a0ccc05ce5c8b5931dc303666975b57f498),
// Copyright (c) Microsoft Corporation. All rights reserved. MIT License: the
// whole text is in `resources.rs` and in `ORIGEM.md`.

//! The numbers of the theme, each tagged with its origin:
//!
//! - `[File]`: that file of WinUI 3, under `src/controls/dev` (or `dxaml/xcp`,
//!   when it says so); `_themeresources.xaml` is left out of the names.
//! - `[bridge w11/01]`: the window frame of Windows 11, measured (`ORIGEM.md`).
//! - `[ramp]`: the published type ramp of Windows (`ORIGEM.md`).
//! - `[host]`: measured on this host through a public interface (`ORIGEM.md`).
//! - `[ours]`: our choice, to be reviewed.

use uui_scene::shape::mix;
use uui_theme::{CaptionAlign, CaptionShape, Corner, Rgb, Size, TextRole};

/// The default accent, `UIColorType.Accent`. `[bridge w11/01]` `[host]`
pub const ACCENT: Rgb = 0x0078D4;

/// The shades of an accent that the resources of WinUI use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Shades {
    pub light1: Rgb,
    pub light2: Rgb,
    pub light3: Rgb,
    pub dark1: Rgb,
    pub dark2: Rgb,
    pub dark3: Rgb,
}

/// The shades of [`ACCENT`], as `UISettings.GetColorValue` answers. `[host]`
pub const ACCENT_SHADES: Shades =
    Shades { light1: 0x0091F8, light2: 0x4CC2FF, light3: 0x99EBFF, dark1: 0x0067C0, dark2: 0x003E92, dark3: 0x001A68 };

/// The shades of any accent. The system makes them and WinUI only reads them,
/// so the rule is `[ours]`: towards white or black, by what gives the shades of
/// the default accent their luma.
pub const fn shades(accent: Rgb) -> Shades {
    if accent == ACCENT {
        return ACCENT_SHADES;
    }
    Shades {
        light1: mix(accent, 0xFFFFFF, 30),
        light2: mix(accent, 0xFFFFFF, 112),
        light3: mix(accent, 0xFFFFFF, 189),
        dark1: mix(accent, 0, 33),
        dark2: mix(accent, 0, 112),
        dark3: mix(accent, 0, 181),
    }
}

/// Opacity of the accent under the pointer, 0.9.
/// `[Common_themeresources_any: AccentFillColorSecondaryBrush]`
pub const ACCENT_HOT: u8 = 230;
/// Opacity of the accent when pressed, 0.8.
/// `[Common_themeresources_any: AccentFillColorTertiaryBrush]`
pub const ACCENT_PUSHED: u8 = 204;

/// `ControlCornerRadius`. `[CornerRadius]`
pub const CONTROL_RADIUS: i32 = 4;
/// `OverlayCornerRadius`. `[CornerRadius]`
pub const OVERLAY_RADIUS: i32 = 8;

/// The radius of each corner.
pub const fn corner(corner: Corner) -> i32 {
    match corner {
        // of a pane: `NavigationViewContentGridCornerRadius` [NavigationView];
        // what stands in a page has the radius of a control, `page_radius`
        Corner::Card => OVERLAY_RADIUS,
        Corner::Dialog | Corner::Menu => OVERLAY_RADIUS, // [ContentDialog] [MenuFlyout]
        Corner::Snackbar => OVERLAY_RADIUS,              // [TeachingTip]
        Corner::Fab => OVERLAY_RADIUS,                   // [ours]
        _ => CONTROL_RADIUS,                             // [Button] [TextBox] [CheckBox] [ToolTip] [NavigationView] [ListViewItem]
    }
}

/// The elevation border is a gradient this high, from the far end.
/// `[Common_themeresources_any: ControlElevationBorderBrush]`
pub const ELEVATION: (i32, i32) = (3, 33);
/// The border of a small disc: percent of its height, from the foot, that the
/// gradient takes, and percent of that with the strong colour (0.5 and 0.7 from
/// the top). `[Common_themeresources_any: CircleElevationBorderBrush]`
pub const DISC_ELEVATION: (i32, i32) = (50, 60);
/// The border of a field: height and percent of it that keeps the strong
/// colour. `[TextBox: TextControlElevationBorderBrush]`
pub const FIELD_ELEVATION: (i32, i32) = (2, 50);
/// The accent line of a field in use. `[TextBox: TextControlBorderThemeThicknessFocused]`
pub const FIELD_FOCUS: i32 = 2;

/// Thickness of the two lines of the focus rectangle, outer and inner.
/// `[ListViewItem: FocusVisualPrimaryThickness, FocusVisualSecondaryThickness]`
pub const FOCUS: (i32, i32) = (2, 1);
/// Its distance outside a control. `[Button: FocusVisualMargin]`
pub const FOCUS_REACH: i32 = 3;

/// The selection mark. `[ListViewItem]` `[NavigationView]` `[TreeView]`
pub const PILL: (i32, i32) = (3, 16);
/// Its length while pressed, in a list; items of a side bar and segments keep
/// theirs.
/// `[dxaml/xcp/core/core/elements/ListViewBaseItemChrome.cpp]` `[ComboBox]`
pub const PILL_PUSHED: i32 = 10;
/// Space above and below the highlight of a row or an item.
/// `[ListViewItem]` `[TreeView]` `[NavigationView]` `[MenuFlyout]`
pub const ROW_MARGIN: i32 = 2;
/// Space between the highlight of a menu title and the bar. `[MenuBar]`
pub const MENU_TITLE_MARGIN: i32 = 4;

/// The dot of a radio button: at rest, under the pointer or disabled, pressed.
/// `[RadioButton]`
pub const RADIO_DOT: [i32; 3] = [12, 14, 10];
/// That of one that is not chosen, from where it grows while pressed. `[RadioButton: PressedCheckGlyph]`
pub const RADIO_DOT_EMPTY: i32 = 4;
/// The knob of a switch: at rest, under the pointer. `[ToggleSwitch]`
pub const KNOB: [i32; 2] = [12, 14];
/// The knob while pressed, width and height. `[ToggleSwitch]`
pub const KNOB_PUSHED: (i32, i32) = (17, 14);
/// The slider track. `[Slider]`
pub const SLIDER_LINE: i32 = 4;
/// The inner dot of the slider thumb, in 1/16: 12 by 0.86, 1.167 and 0.71.
/// `[Slider]`
pub const SLIDER_DOT: [i32; 3] = [165, 224, 136];
/// The line of the empty part of a progress bar. `[ProgressBar]`
pub const PROGRESS_LINE: i32 = 1;
/// The scroll thumb at rest and expanded. `[ScrollBar]`
pub const SCROLL_THUMB: (i32, i32) = (2, 6);
/// How far a pane tab spreads at its foot. `[TabView]`
pub const TAB_FOOT: i32 = 4;

/// Red of the close button under the pointer, and its opacity when pressed.
/// `[bridge w11/01]` (the pressed colours measured there are this one at 0.9)
pub const CLOSE: (Rgb, u8) = (0xC42B1C, 230);

/// Blur, vertical offset and opacity at the border, light and dark.
///
/// WinUI blurs the shadow of a height `h` by `h` and lowers it by half of that
/// (`dxaml/xcp/components/graphics/inc/DropShadowRecipe.h`, with the heights of
/// `ElevationHelper.cpp`): menus 16, tooltips 8. Its blur starts inside the
/// border and ours at the border, so the same look takes other numbers, which
/// are `[ours]`: half of the offset, that much more blur (the reach is the
/// same) and 0.65 of the opacity.
pub type Shadow = (i32, i32, [u8; 2]);
/// Menus and lists: 16, 8 and 0.14 or 0.26.
pub const MENU_SHADOW: Shadow = (20, 4, [23, 43]);
/// Tooltips: 8, 4 and 0.14 or 0.26. Elevated cards too, `[ours]`.
pub const TIP_SHADOW: Shadow = (10, 2, [23, 43]);
/// Dialogs: two layers, of 21 and 64, in one and half as far, `[ours]`, since
/// the engine repaints that much around.
pub const DIALOG_SHADOW: Shadow = (40, 8, [38, 76]);

/// Face names for a character height, in order: the optical size that the ramp
/// gives it, small at 12, display from 20 on. `[ramp]`
pub const fn faces(size: i32) -> &'static [&'static str] {
    match size {
        ..=12 => &["Segoe UI Variable Small", "Segoe UI Variable", "Segoe UI"],
        20.. => &["Segoe UI Variable Display", "Segoe UI Variable", "Segoe UI"],
        _ => &["Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI"],
    }
}

/// Character height, weight and line height of a role. `[TextBlock]` `[ramp]`;
/// which style a role takes is `[ours]`.
pub const fn font(role: TextRole) -> (i32, u16, i32) {
    match role {
        TextRole::Body | TextRole::Chip | TextRole::Row | TextRole::Button | TextRole::ButtonMedium | TextRole::FabMedium | TextRole::ButtonLarge | TextRole::ButtonXLarge | TextRole::Menu => (14, 400, 20), // Body
        TextRole::Segment => (14, 400, 20),                                  // [SelectorBar: ControlContentThemeFontSize]
        TextRole::Tab => (12, 400, 16),                                      // [TabView: TabViewItemHeaderFontSize]
        TextRole::Strong | TextRole::RowStrong => (14, 600, 20),                                   // Body Strong
        TextRole::Small | TextRole::RowDetail | TextRole::RowNote | TextRole::Caption | TextRole::Navigation => (12, 400, 16), // Caption
        TextRole::Title => (20, 600, 28),                                    // Subtitle
        TextRole::Headline => (28, 600, 36),                                 // Title
    }
}

/// The measures of the components. Those left out are the ones of
/// [`Size::parent`].
pub const fn size(size: Size) -> Option<i32> {
    Some(match size {
        Size::Button => 32,          // [Button]: 1 + 5 + 20 + 6 and the border, less its rounding
        Size::ButtonPad => 12,       // [Button]: 11 and the border
        Size::Tool | Size::ToolWidth => 26, // [ours] (mockup of the ribbon)
        Size::ToolIcon => 16,        // [ours] (mockup)
        Size::ToolIconLarge => 28,   // [ours] (mockup)
        Size::RibbonTitle => 17,     // [ours] (mockup)
        Size::LooseTitle => 20,      // [ours] (mockup)
        Size::IconButton => 36,      // [AppBarButton]: 48 less 6 above and below
        Size::IconButtonWidth => 40, // [AppBarButton] [NavigationView]
        Size::Icon => 16,            // [NavigationView] [AppBarButton]
        Size::Fab => 48,             // [ours]
        Size::FabPad => 16,          // [ours]
        Size::Field => 32,           // [generic.xaml: TextControlThemeMinHeight] [ComboBox]
        Size::FieldPad => 11,        // [TextBox]: 10 and the border
        Size::Check => 20,           // [CheckBox] [RadioButton]
        Size::CheckRow => 32,        // [CheckBox]
        Size::LabelGap => 8,         // [CheckBox] [RadioButton]
        Size::SwitchWidth => 40,     // [ToggleSwitch]
        Size::SwitchHeight => 20,    // [ToggleSwitch]
        Size::SliderThumb | Size::SliderThumbHeight => 22, // [Slider]: 18 and the 2 around it
        Size::SliderTrack => 32,     // [Slider]
        Size::Progress => 3,         // [ProgressBar]
        Size::Tab => 32,             // [TabView]
        Size::TabPad => 12,          // [TabView]: 8 and the foot
        Size::Segment => 40,         // [SelectorBar]: 10 + 20 + 7 + 3
        Size::Chip => 32,            // [ours]: a toggle button
        Size::Row => 40,             // [ListViewItem]
        Size::Row2 => 60,            // [ours]: a line of 16 more, and 4
        Size::Row3 => 76,            // [ours]
        Size::TreeRow => 32,         // [TreeView]: 28 and its margins
        Size::TableRow => 40,        // [ours]: as a list
        Size::ListInset => 4,        // [ListViewItem]
        Size::RowPad => 12,          // [ListViewItem]: 16 less the inset
        Size::ColumnHeader => 32,    // [ours]
        Size::MenuItem => 33,        // [MenuFlyout]: 4 + 20 + 5 and the margins
        Size::MenuSeparator => 3,    // [MenuFlyout]
        Size::MenuPad => 2,          // [MenuFlyout]
        Size::MenuPadX => 4,         // [MenuFlyout]
        Size::MenuLead => 28,        // [MenuFlyout]
        Size::MenuBar => 40,         // [MenuBar]
        Size::ToolBar => 48,         // [CommandBar]
        Size::StatusBar => 24,       // [ours]
        Size::SideItem => 40,        // [NavigationView]: 36 and its margins
        Size::SideInset => 4,        // [NavigationView]
        Size::SideIndent => 16,      // [TreeView]
        Size::RailItem => 58,        // [ours]
        Size::Rail => 72,            // [ours]
        Size::SideBar => 220,        // [ours]
        Size::NavigationBar => 56,   // [ours]
        Size::ScrollBar => 12,       // [ScrollBar]
        Size::CardPad => 16,         // [Expander]
        Size::ExpanderHeader => 48,  // [Expander: ExpanderMinHeight]
        Size::DialogPad => 24,       // [ContentDialog]
        Size::Gap => 8,              // [ContentDialog]: between its buttons
        Size::Spacing => 12,         // [ours]
        Size::CalendarDay => 40,     // [CalendarView]
        _ => return None,
    })
}

/// The window buttons: the geometry of the Windows 11 frame `[bridge w11/01]`.
/// The buttons are the 45 and the gap of 1 measured there, joined, and the bar
/// has the height of `[TitleBar]`.
pub const CAPTION: CaptionShape = CaptionShape {
    height: 32,
    width: 46,
    close_width: 46,
    button_height: 32,
    align: CaptionAlign::Stretch { most: 48 },
    icon: true,
    title_margin: 8, // [TitleBar]: the icon starts at 16
    radius: OVERLAY_RADIUS,
    bottom_radius: OVERLAY_RADIUS,
    border: 1,
    ..CaptionShape::BASE
};
