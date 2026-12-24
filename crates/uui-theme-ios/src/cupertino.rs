// SPDX-License-Identifier: MPL-2.0 AND BSD-3-Clause

// The values of this file are ported from Flutter's Cupertino library
// (https://github.com/flutter/flutter, packages/flutter/lib/src/cupertino,
// commit 6fb584fd1c06fd404b02b659dc5f9917d103db68):
//
// Copyright 2014 The Flutter Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the ORIGEM.md of this crate (BSD-3-Clause).

//! The tables of Flutter's Cupertino library: colours, measures, corners,
//! opacities and shadows, with the Dart file of each group.
//!
//! Colours are `0xAARRGGBB`. The high-contrast values of the original are not
//! here: a theme does not know of that setting yet.

use uui_scene::shape::mix;
use uui_theme::Rgb;

/// A colour with opacity, `0xAARRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Argb(pub u32);

impl Argb {
    /// The colour alone.
    pub const fn rgb(self) -> Rgb {
        self.0 & 0x00FF_FFFF
    }

    /// The opacity alone.
    pub const fn alpha(self) -> u8 {
        (self.0 >> 24) as u8
    }

    /// What is seen of it over an opaque colour.
    pub const fn over(self, back: Rgb) -> Rgb {
        mix(back, self.rgb(), self.alpha())
    }

    /// With its opacity multiplied by `share` of 255.
    pub const fn times(self, share: u8) -> Argb {
        let a = (self.alpha() as u32 * share as u32 + 127) / 255;
        Argb(a << 24 | self.rgb())
    }
}

/// An opaque colour with an opacity.
pub const fn argb(color: Rgb, alpha: u8) -> Argb {
    Argb((alpha as u32) << 24 | color & 0x00FF_FFFF)
}

/// A colour of the system in the two schemes, at the base and at the elevated
/// level (what is over other contents).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Dynamic {
    pub light: Argb,
    pub dark: Argb,
    pub light_elevated: Argb,
    pub dark_elevated: Argb,
}

impl Dynamic {
    /// The value at the base level.
    pub const fn get(self, dark: bool) -> Argb {
        if dark { self.dark } else { self.light }
    }
}

const fn dynamic(v: [u32; 4]) -> Dynamic {
    Dynamic { light: Argb(v[0]), dark: Argb(v[1]), light_elevated: Argb(v[2]), dark_elevated: Argb(v[3]) }
}

/// A colour with the same value at both levels.
const fn pair(light: u32, dark: u32) -> Dynamic {
    dynamic([light, dark, light, dark])
}

// ----- colors.dart -----

/// `inactiveGray`.
pub const INACTIVE_GRAY: Dynamic = dynamic([0xFF99_9999, 0xFF75_7575, 0xFF99_9999, 0xFF75_7575]);
/// `systemBlue`.
pub const SYSTEM_BLUE: Dynamic = dynamic([0xFF00_7AFF, 0xFF0A_84FF, 0xFF00_7AFF, 0xFF0A_84FF]);
/// `systemGreen`.
pub const SYSTEM_GREEN: Dynamic = dynamic([0xFF34_C759, 0xFF30_D158, 0xFF34_C759, 0xFF30_D158]);
/// `systemMint`.
pub const SYSTEM_MINT: Dynamic = dynamic([0xFF00_C7BE, 0xFF63_E6E2, 0xFF00_C7BE, 0xFF63_E6E2]);
/// `systemIndigo`.
pub const SYSTEM_INDIGO: Dynamic = dynamic([0xFF58_56D6, 0xFF5E_5CE6, 0xFF58_56D6, 0xFF5E_5CE6]);
/// `systemOrange`.
pub const SYSTEM_ORANGE: Dynamic = dynamic([0xFFFF_9500, 0xFFFF_9F0A, 0xFFFF_9500, 0xFFFF_9F0A]);
/// `systemPink`.
pub const SYSTEM_PINK: Dynamic = dynamic([0xFFFF_2D55, 0xFFFF_375F, 0xFFFF_2D55, 0xFFFF_375F]);
/// `systemBrown`.
pub const SYSTEM_BROWN: Dynamic = dynamic([0xFFA2_845E, 0xFFAC_8E68, 0xFFA2_845E, 0xFFAC_8E68]);
/// `systemPurple`.
pub const SYSTEM_PURPLE: Dynamic = dynamic([0xFFAF_52DE, 0xFFBF_5AF2, 0xFFAF_52DE, 0xFFBF_5AF2]);
/// `systemRed`.
pub const SYSTEM_RED: Dynamic = dynamic([0xFFFF_3B30, 0xFFFF_453A, 0xFFFF_3B30, 0xFFFF_453A]);
/// `systemTeal`.
pub const SYSTEM_TEAL: Dynamic = dynamic([0xFF5A_C8FA, 0xFF64_D2FF, 0xFF5A_C8FA, 0xFF64_D2FF]);
/// `systemCyan`.
pub const SYSTEM_CYAN: Dynamic = dynamic([0xFF32_ADE6, 0xFF64_D2FF, 0xFF32_ADE6, 0xFF64_D2FF]);
/// `systemYellow`.
pub const SYSTEM_YELLOW: Dynamic = dynamic([0xFFFF_CC00, 0xFFFF_D60A, 0xFFFF_CC00, 0xFFFF_D60A]);
/// `systemGrey`.
pub const SYSTEM_GREY: Dynamic = dynamic([0xFF8E_8E93, 0xFF8E_8E93, 0xFF8E_8E93, 0xFF8E_8E93]);
/// `systemGrey2`.
pub const SYSTEM_GREY_2: Dynamic = dynamic([0xFFAE_AEB2, 0xFF63_6366, 0xFFAE_AEB2, 0xFF63_6366]);
/// `systemGrey3`.
pub const SYSTEM_GREY_3: Dynamic = dynamic([0xFFC7_C7CC, 0xFF48_484A, 0xFFC7_C7CC, 0xFF48_484A]);
/// `systemGrey4`.
pub const SYSTEM_GREY_4: Dynamic = dynamic([0xFFD1_D1D6, 0xFF3A_3A3C, 0xFFD1_D1D6, 0xFF3A_3A3C]);
/// `systemGrey5`.
pub const SYSTEM_GREY_5: Dynamic = dynamic([0xFFE5_E5EA, 0xFF2C_2C2E, 0xFFE5_E5EA, 0xFF2C_2C2E]);
/// `systemGrey6`.
pub const SYSTEM_GREY_6: Dynamic = dynamic([0xFFF2_F2F7, 0xFF1C_1C1E, 0xFFF2_F2F7, 0xFF1C_1C1E]);
/// `label`.
pub const LABEL: Dynamic = dynamic([0xFF00_0000, 0xFFFF_FFFF, 0xFF00_0000, 0xFFFF_FFFF]);
/// `secondaryLabel`.
pub const SECONDARY_LABEL: Dynamic = dynamic([0x993C_3C43, 0x99EB_EBF5, 0x993C_3C43, 0x99EB_EBF5]);
/// `tertiaryLabel`.
pub const TERTIARY_LABEL: Dynamic = dynamic([0x4C3C_3C43, 0x4CEB_EBF5, 0x4C3C_3C43, 0x4CEB_EBF5]);
/// `quaternaryLabel`.
pub const QUATERNARY_LABEL: Dynamic = dynamic([0x2D3C_3C43, 0x28EB_EBF5, 0x2D3C_3C43, 0x28EB_EBF5]);
/// `systemFill`.
pub const SYSTEM_FILL: Dynamic = dynamic([0x3378_7880, 0x5B78_7880, 0x3378_7880, 0x5B78_7880]);
/// `secondarySystemFill`.
pub const SECONDARY_SYSTEM_FILL: Dynamic = dynamic([0x2878_7880, 0x5178_7880, 0x2878_7880, 0x5178_7880]);
/// `tertiarySystemFill`.
pub const TERTIARY_SYSTEM_FILL: Dynamic = dynamic([0x1E76_7680, 0x3D76_7680, 0x1E76_7680, 0x3D76_7680]);
/// `quaternarySystemFill`.
pub const QUATERNARY_SYSTEM_FILL: Dynamic = dynamic([0x1474_7480, 0x2D76_7680, 0x1474_7480, 0x2D76_7680]);
/// `placeholderText`.
pub const PLACEHOLDER_TEXT: Dynamic = dynamic([0x4C3C_3C43, 0x4CEB_EBF5, 0x4C3C_3C43, 0x4CEB_EBF5]);
/// `systemBackground`.
pub const SYSTEM_BACKGROUND: Dynamic = dynamic([0xFFFF_FFFF, 0xFF00_0000, 0xFFFF_FFFF, 0xFF1C_1C1E]);
/// `secondarySystemBackground`.
pub const SECONDARY_SYSTEM_BACKGROUND: Dynamic = dynamic([0xFFF2_F2F7, 0xFF1C_1C1E, 0xFFF2_F2F7, 0xFF2C_2C2E]);
/// `tertiarySystemBackground`.
pub const TERTIARY_SYSTEM_BACKGROUND: Dynamic = dynamic([0xFFFF_FFFF, 0xFF2C_2C2E, 0xFFFF_FFFF, 0xFF3A_3A3C]);
/// `systemGroupedBackground`.
pub const SYSTEM_GROUPED_BACKGROUND: Dynamic = dynamic([0xFFF2_F2F7, 0xFF00_0000, 0xFFF2_F2F7, 0xFF1C_1C1E]);
/// `secondarySystemGroupedBackground`.
pub const SECONDARY_SYSTEM_GROUPED_BACKGROUND: Dynamic = dynamic([0xFFFF_FFFF, 0xFF1C_1C1E, 0xFFFF_FFFF, 0xFF2C_2C2E]);
/// `tertiarySystemGroupedBackground`.
pub const TERTIARY_SYSTEM_GROUPED_BACKGROUND: Dynamic = dynamic([0xFFF2_F2F7, 0xFF2C_2C2E, 0xFFF2_F2F7, 0xFF3A_3A3C]);
/// `separator`.
pub const SEPARATOR: Dynamic = dynamic([0x493C_3C43, 0x9954_5458, 0x493C_3C43, 0x99D2_D2D2]);
/// `opaqueSeparator`.
pub const OPAQUE_SEPARATOR: Dynamic = dynamic([0xFFC6_C6C8, 0xFF38_383A, 0xFFC6_C6C8, 0xFF38_383A]);
/// `link`.
pub const LINK: Dynamic = dynamic([0xFF00_7AFF, 0xFF09_84FF, 0xFF00_7AFF, 0xFF09_84FF]);

// ----- colours of the components -----

/// theme.dart, `barBackgroundColor`: bars at the top.
pub const BAR: Dynamic = pair(0xF0F9_F9F9, 0xF01D_1D1D);
/// theme.dart, the note beside it: the dark value of a tab bar or a tool bar.
pub const TAB_BAR: Dynamic = pair(0xF0F9_F9F9, 0xF016_1616);
/// bottom_tab_bar.dart, `_kDefaultTabBarBorderColor`.
pub const TAB_BAR_LINE: Dynamic = pair(0x4D00_0000, 0x2900_0000);
/// list_section.dart, `_kHeaderFooterColor`.
pub const LIST_HEADER: Dynamic = pair(0xFF6C_6C6C, 0xFF8E_8E92);
/// text_field.dart, the background.
pub const FIELD: Dynamic = pair(0xFFFF_FFFF, 0xFF00_0000);
/// text_field.dart, `_kDisabledBackground`.
pub const FIELD_DISABLED: Dynamic = pair(0xFFFA_FAFA, 0xFF05_0505);
/// text_field.dart, `_kDefaultRoundedBorderSide`.
pub const FIELD_LINE: Dynamic = pair(0x3300_0000, 0x33FF_FFFF);
/// sliding_segmented_control.dart, `_kThumbColor`.
pub const SEGMENT_THUMB: Dynamic = pair(0xFFFF_FFFF, 0xFF63_6366);
/// sliding_segmented_control.dart, `_kSeparatorColor`.
pub const SEGMENT_LINE: Argb = Argb(0x4D8E_8E93);
/// dialog.dart, `_kDialogColor`; the original has what is behind blurred
/// under it.
pub const DIALOG: Dynamic = pair(0xCCF2_F2F2, 0xCC2D_2D2D);
/// context_menu.dart, `_kBackgroundColor`.
pub const MENU: Dynamic = pair(0xFFF1_F1F1, 0xFF21_2122);
/// menu_anchor.dart, `CupertinoMenuItem.kDefaultDecoration`: pressed 0.1,
/// focused 0.075 and hovered 0.05 of this colour.
pub const MENU_LAYER: Dynamic = pair(0xFF32_3232, 0xFFFF_FFFF);
/// The three opacities of [`MENU_LAYER`]: pressed, focused and hovered.
pub const MENU_LAYER_ALPHA: [u8; 3] = [26, 19, 13];
/// menu_anchor.dart, `CupertinoMenuDivider.kDefaultColor`.
pub const MENU_DIVIDER: Dynamic = pair(0x1400_0000, 0x2900_0000);
/// route.dart, `kCupertinoModalBarrierColor`.
pub const BARRIER: Dynamic = pair(0x3300_0000, 0x7A00_0000);
/// scrollbar.dart, `_kScrollbarColor`.
pub const SCROLL_BAR: Dynamic = pair(0x5900_0000, 0x80FF_FFFF);
/// activity_indicator.dart, `_kActiveTickColor`.
pub const TICK: Dynamic = pair(0xFF3C_3C44, 0xFFEB_EBF5);
/// checkbox.dart and radio.dart, `_kDefaultFillColor` and `_kDefaultOuterColor`:
/// the mark that is on, when the accent is the system blue.
pub const CHECK_FILL: Dynamic = pair(0xFF00_7AFF, 0xFF32_64D7);
/// checkbox.dart and radio.dart, `_kDefaultCheckColor` and `_kDefaultInnerColor`.
pub const CHECK_MARK: Dynamic = pair(0xFFFF_FFFF, 0xFFDE_E8F8);
/// The same two files, `_kDisabledCheckColor` and `_kDisabledInnerColor`.
pub const CHECK_MARK_DISABLED: Dynamic = pair(0x4000_0000, 0x40FF_FFFF);
/// checkbox.dart, `_kDefaultBorderColor`.
pub const CHECK_LINE: Dynamic = pair(0xFFD1_D1D6, 0x3280_8080);
/// radio.dart, `_kDefaultBorderColor`.
pub const RADIO_LINE: Dynamic = pair(0xFFD1_D1D6, 0x4000_0000);
/// checkbox.dart, `_kDisabledBorderColor`.
pub const CHECK_LINE_DISABLED: Argb = Argb(0x0D00_0000);
/// radio.dart, `_kDisabledBorderColor`.
pub const RADIO_LINE_DISABLED: Argb = Argb(0x4000_0000);
/// checkbox.dart and radio.dart: opacities of white, from the top to the
/// bottom, of a box that is off in the dark scheme (`_kDarkGradientOpacities`:
/// 0.14 and 0.29) and disabled (0.08 and 0.14).
pub const CHECK_DARK_FACE: [(u8, u8); 2] = [(36, 74), (20, 36)];
/// checkbox.dart and radio.dart, `_kPressedOverlayOpacity`: 0.15.
pub const CHECK_PRESSED: u8 = 38;

// ----- opacities -----

/// button.dart, `pressedOpacity`: 0.4.
pub const PRESSED_OPACITY: u8 = 102;
/// constants.dart, `kCupertinoButtonTintedOpacityLight` and `...Dark`: 0.12 and
/// 0.26.
pub const TINTED_OPACITY: [u8; 2] = [31, 66];
/// switch.dart, `_kDisabledOpacity`: 0.5.
pub const SWITCH_DISABLED_OPACITY: u8 = 128;
/// text_field.dart: the selection is the accent at 0.2.
pub const SELECTION_OPACITY: u8 = 51;
/// constants.dart, `kCupertinoFocusColorOpacity`: 0.80.
pub const FOCUS_OPACITY: u8 = 204;
/// activity_indicator.dart, `_kAlphaValues`: the ticks from the one that is
/// next.
pub const TICK_ALPHA: [u8; 8] = [47, 47, 47, 47, 72, 97, 122, 147];

/// The colour of the focus (button.dart, cupertino_focus_halo.dart): the hue of
/// `color` with the lightness 0.69 and the saturation 0.835 of constants.dart.
/// A grey, which has no hue, stays grey (the original gives a red).
pub const fn focus_color(color: Rgb) -> Rgb {
    let c = [(color >> 16 & 0xFF) as i32, (color >> 8 & 0xFF) as i32, (color & 0xFF) as i32];
    let (mut low, mut high) = (255, 0);
    let mut i = 0;
    while i < 3 {
        if c[i] < low {
            low = c[i];
        }
        if c[i] > high {
            high = c[i];
        }
        i += 1;
    }
    if high == low {
        return 0xB0_B0B0;
    }
    // chroma (1 - |2 L - 1|) S = 0.5177 is 132 of 255, and the least channel is L - C / 2
    let mut out = 0;
    let mut i = 0;
    while i < 3 {
        out = out << 8 | (110 + (132 * (c[i] - low) + (high - low) / 2) / (high - low)) as u32;
        i += 1;
    }
    out
}

// ----- measures, in logical pixels -----

/// constants.dart, `kMinInteractiveDimensionCupertino`: what can be touched.
pub const TOUCH: i32 = 44;
/// constants.dart, `kCupertinoButtonMinSize`, large.
pub const BUTTON: i32 = 44;
/// constants.dart, `kCupertinoButtonPadding`, large, at the sides.
pub const BUTTON_PAD: i32 = 20;
/// constants.dart, `kCupertinoButtonSizeBorderRadius`, large. The small and the
/// medium sizes, of 28 and 32, have 40: they are capsules.
pub const BUTTON_CORNER: i32 = 12;
/// constants.dart, `kCupertinoButtonDefaultIconSize`.
pub const BUTTON_ICON: i32 = 20;
/// button.dart, cupertino_focus_halo.dart and others: the focus ring is 3.5
/// wide, here rounded down.
pub const FOCUS_RING: i32 = 3;
/// switch.dart, `_kTrackWidth`, `_kTrackHeight`.
pub const SWITCH: (i32, i32) = (51, 31);
/// switch.dart, `_kThumbRadius` twice; thumb_painter.dart has the same radius
/// for the slider.
pub const THUMB: i32 = 28;
/// switch.dart, `_kThumbExtensionFactor`: a pressed thumb is this much longer.
pub const THUMB_EXTENSION: i32 = 7;
/// slider.dart, `_kSliderHeight`: 2 (14 + 8).
pub const SLIDER: i32 = 44;
/// slider.dart, `paint`: the line of the track.
pub const SLIDER_LINE: i32 = 2;
/// checkbox.dart, `CupertinoCheckbox.width`; radio.dart, `_kOuterRadius` twice.
pub const CHECK: i32 = 14;
/// checkbox.dart, the default shape.
pub const CHECK_CORNER: i32 = 4;
/// checkbox.dart, `_createStrokePaint`.
pub const CHECK_STROKE: i32 = 2;
/// checkbox.dart, `_drawCheck`, in hundredths of the box.
pub const CHECK_TICK: [(i32, i32); 3] = [(22, 54), (40, 75), (78, 25)];
/// checkbox.dart, `_drawDash`.
pub const CHECK_DASH: [(i32, i32); 2] = [(25, 50), (75, 50)];
/// radio.dart, `_kInnerRadius` over `_kOuterRadius`: 2.975 over 7, in
/// thousandths.
pub const RADIO_DOT: i32 = 425;
/// sliding_segmented_control.dart: `_kMinSegmentedControlHeight` 28 and the 2 of
/// `_kHorizontalItemPadding` above and below.
pub const SEGMENT: i32 = 32;
/// sliding_segmented_control.dart: from the track to the thumb, 2 above and
/// below; 3 at the sides, less the 1 of `_kThumbInsets`.
pub const SEGMENT_GAP: i32 = 2;
/// sliding_segmented_control.dart, `_kCornerRadius` and `_kThumbRadius`.
pub const SEGMENT_CORNER: (i32, i32) = (9, 7);
/// sliding_segmented_control.dart, `_kMinThumbScale`: a held thumb is 0.95 of
/// its size, that is, this much less in thousandths.
pub const SEGMENT_THUMB_LESS: i32 = 50;
/// sliding_segmented_control.dart, `_kSeparatorInset`, from the thumb: 2 more
/// from the track.
pub const SEGMENT_LINE_INSET: i32 = 5;
/// segmented_control.dart, `_kHorizontalItemPadding`.
pub const SEGMENT_PAD: i32 = 16;
/// text_field.dart, the padding on every side.
pub const FIELD_PAD: i32 = 7;
/// text_field.dart, `_kDefaultRoundedBorderDecoration`.
pub const FIELD_CORNER: i32 = 5;
/// nav_bar.dart, `_kSearchFieldHeight`; it is also what search_field.dart gives
/// with an icon of 20 and 8 above and below.
pub const SEARCH: i32 = 36;
/// search_field.dart, `_kDefaultBorderRadius`.
pub const SEARCH_CORNER: i32 = 9;
/// list_tile.dart, `_kMinHeight`: 28 and twice 8.
pub const ROW: i32 = 44;
/// list_tile.dart, `_kNotchedMinHeight`: 30 and twice 12, with a subtitle.
pub const ROW_2: i32 = 54;
/// list_tile.dart, `_kNotchedPadding`; list_section.dart, `_kInsetDividerMargin`.
pub const ROW_PAD: i32 = 14;
/// list_section.dart, `_kDefaultInsetGroupedBorderRadius`.
pub const GROUP_CORNER: i32 = 10;
/// expansion_tile.dart, `_kHeaderHeight`.
pub const EXPANDER: i32 = 44;
/// nav_bar.dart, `_kNavBarPersistentHeight`.
pub const NAV_BAR: i32 = 44;
/// nav_bar.dart, `_kNavBarEdgePadding`.
pub const NAV_BAR_PAD: i32 = 16;
/// bottom_tab_bar.dart, `_kTabBarHeight`.
pub const TAB_BAR_HEIGHT: i32 = 50;
/// bottom_tab_bar.dart, `iconSize`.
pub const TAB_ICON: i32 = 30;
/// dialog.dart, `_kCornerRadius`.
pub const DIALOG_CORNER: i32 = 14;
/// dialog.dart, `_kDialogEdgePadding`.
pub const DIALOG_PAD: i32 = 20;
/// dialog.dart, `_kDialogMinButtonHeight`: an action of an alert.
pub const DIALOG_ACTION: i32 = 45;
/// dialog.dart, `_kCupertinoDialogWidth`.
pub const DIALOG_WIDTH: i32 = 270;
/// context_menu.dart and menu_anchor.dart, the corner.
pub const MENU_CORNER: i32 = 13;
/// menu_anchor.dart, `minimumHeight`: 22 times 14 / 11 and 0.71 is 43.6.
pub const MENU_ITEM: i32 = 44;
/// menu_anchor.dart, `_kDividerHeight`.
pub const MENU_SEPARATOR: i32 = 8;
/// menu_anchor.dart, `_kLeadingWidthYIntercept` and a line of 22.
pub const MENU_LEAD: i32 = 32;
/// scrollbar.dart, `defaultThickness` and `defaultThicknessWhileDragging`.
pub const SCROLL_THUMB: (i32, i32) = (3, 8);
/// scrollbar.dart, `_kScrollbarCrossAxisMargin` and `_kScrollbarMainAxisMargin`.
pub const SCROLL_MARGIN: i32 = 3;
/// activity_indicator.dart, `CupertinoLinearActivityIndicator.height`: 4.5,
/// here rounded up.
pub const PROGRESS: i32 = 5;

// ----- shadows: vertical offset, blur and opacity -----

/// thumb_painter.dart, `_kSwitchBoxShadows` (switch.dart has the same).
pub const SWITCH_SHADOWS: [(i32, i32, u8); 2] = [(3, 8, 0x26), (3, 1, 0x0F)];
/// thumb_painter.dart, `_kSliderBoxShadows`.
pub const SLIDER_SHADOWS: [(i32, i32, u8); 3] = [(3, 8, 0x26), (1, 1, 0x29), (3, 1, 0x1A)];
/// sliding_segmented_control.dart, `thumbShadow`.
pub const SEGMENT_SHADOWS: [(i32, i32, u8); 2] = [(3, 8, 0x1F), (3, 1, 0x0A)];
/// thumb_painter.dart, `_kThumbBorderColor`: black, half a pixel outside the
/// thumb of a switch, a slider and a segment.
pub const THUMB_BORDER: u8 = 0x0A;
