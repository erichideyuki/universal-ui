// SPDX-License-Identifier: MPL-2.0 AND MIT
//
// The names and the values of the table are ported from
// src/controls/dev/CommonStyles/Common_themeresources_any.xaml of WinUI 3
// (github.com/microsoft/microsoft-ui-xaml, tag winui3/release/2.7.2, commit
// 1b5b1a0ccc05ce5c8b5931dc303666975b57f498), under this licence:
//
// MIT License
//
// Copyright (c) Microsoft Corporation. All rights reserved.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE

//! The colours of WinUI 3, light and dark, under the names of its resources.
//!
//! Most are translucent, as in the original, and are painted so: a button is
//! right over the window, a pane, a card or a dialog.

use uui_theme::Glass;

/// A colour with its opacity, `0xAARRGGBB`.
pub type Argb = u32;

macro_rules! resources {
    ($($(#[$doc:meta])* $field:ident $name:ident $light:literal $dark:literal,)*) => {
        /// The colours of one scheme.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Resources {
            $($(#[$doc])* pub $field: Argb,)*
        }

        /// The light scheme.
        pub const LIGHT: Resources = Resources { $($field: $light,)* };
        /// The dark scheme.
        pub const DARK: Resources = Resources { $($field: $dark,)* };
        /// Every colour: its name in WinUI, light and dark.
        pub const NAMES: &[(&str, Argb, Argb)] = &[$((stringify!($name), $light, $dark),)*];
    };
}

resources! {
    /// Text of controls and contents.
    text TextFillColorPrimary 0xE400_0000 0xFFFF_FFFF,
    /// Secondary text, hints, chevrons.
    text_secondary TextFillColorSecondary 0x9E00_0000 0xC5FF_FFFF,
    /// Pressed text without a container.
    text_tertiary TextFillColorTertiary 0x7200_0000 0x87FF_FFFF,
    /// Disabled text.
    text_disabled TextFillColorDisabled 0x5C00_0000 0x5DFF_FFFF,
    /// Text and marks on the accent.
    on_accent TextOnAccentFillColorPrimary 0xFFFF_FFFF 0xFF00_0000,
    /// The same, pressed.
    on_accent_secondary TextOnAccentFillColorSecondary 0xB3FF_FFFF 0x8000_0000,
    /// The same, disabled.
    on_accent_disabled TextOnAccentFillColorDisabled 0xFFFF_FFFF 0x87FF_FFFF,
    /// Selected text.
    on_selected_text TextOnAccentFillColorSelectedText 0xFFFF_FFFF 0xFFFF_FFFF,
    /// Face of a control.
    control ControlFillColorDefault 0xB3FF_FFFF 0x0FFF_FFFF,
    /// Face under the pointer.
    control_hot ControlFillColorSecondary 0x80F9_F9F9 0x15FF_FFFF,
    /// Face when pressed.
    control_pushed ControlFillColorTertiary 0x4DF9_F9F9 0x08FF_FFFF,
    /// Face when disabled.
    control_disabled ControlFillColorDisabled 0x4DF9_F9F9 0x0BFF_FFFF,
    /// Face of a field in use.
    control_input ControlFillColorInputActive 0xFFFF_FFFF 0xB31E_1E1E,
    /// Slider track, scroll thumb.
    strong ControlStrongFillColorDefault 0x7200_0000 0x8BFF_FFFF,
    /// The same, disabled.
    strong_disabled ControlStrongFillColorDisabled 0x5100_0000 0x3FFF_FFFF,
    /// The slider thumb.
    solid ControlSolidFillColorDefault 0xFFFF_FFFF 0xFF45_4545,
    /// Layer under the pointer; a selected row.
    subtle_hot SubtleFillColorSecondary 0x0900_0000 0x0FFF_FFFF,
    /// Layer when pressed.
    subtle_pushed SubtleFillColorTertiary 0x0600_0000 0x0AFF_FFFF,
    /// Inside an empty box, circle or switch.
    alt ControlAltFillColorSecondary 0x0600_0000 0x1900_0000,
    /// The same under the pointer.
    alt_hot ControlAltFillColorTertiary 0x0F00_0000 0x0BFF_FFFF,
    /// The same, pressed.
    alt_pushed ControlAltFillColorQuarternary 0x1800_0000 0x12FF_FFFF,
    /// The same, disabled.
    alt_disabled ControlAltFillColorDisabled 0x00FF_FFFF 0x00FF_FFFF,
    /// The accent when disabled.
    accent_disabled AccentFillColorDisabled 0x3700_0000 0x28FF_FFFF,
    /// Line around a control.
    stroke ControlStrokeColorDefault 0x0F00_0000 0x12FF_FFFF,
    /// The far end of the elevation border.
    stroke_strong_end ControlStrokeColorSecondary 0x2900_0000 0x18FF_FFFF,
    /// Line around an accent button.
    accent_stroke ControlStrokeColorOnAccentDefault 0x14FF_FFFF 0x14FF_FFFF,
    /// The dark end of that line.
    accent_stroke_end ControlStrokeColorOnAccentSecondary 0x6600_0000 0x2300_0000,
    /// Line around a card.
    card_stroke CardStrokeColorDefault 0x0F00_0000 0x1900_0000,
    /// Line of a box, a circle, an off switch; under a field.
    strong_stroke ControlStrongStrokeColorDefault 0x7200_0000 0x8BFF_FFFF,
    /// The same, disabled.
    strong_stroke_disabled ControlStrongStrokeColorDisabled 0x3700_0000 0x28FF_FFFF,
    /// Line around a window or a dialog.
    surface_stroke SurfaceStrokeColorDefault 0x6675_7575 0x6675_7575,
    /// Line around a menu or a tooltip.
    flyout_stroke SurfaceStrokeColorFlyout 0x0F00_0000 0x3300_0000,
    /// Separators.
    divider DividerStrokeColorDefault 0x0F00_0000 0x15FF_FFFF,
    /// The outer 2 of the focus rectangle.
    focus_outer FocusStrokeColorOuter 0xE400_0000 0xFFFF_FFFF,
    /// The inner 1, for contrast.
    focus_inner FocusStrokeColorInner 0xB3FF_FFFF 0xB300_0000,
    /// Face of a card.
    card CardBackgroundFillColorDefault 0xB3FF_FFFF 0x0DFF_FFFF,
    /// Body of an expander; a card under the pointer.
    card_secondary CardBackgroundFillColorSecondary 0x80F6_F6F6 0x08FF_FFFF,
    /// Behind a modal dialog.
    smoke SmokeFillColorDefault 0x4D00_0000 0x4D00_0000,
    /// Contents over the window.
    layer LayerFillColorDefault 0x80FF_FFFF 0x4C3A_3A3A,
    /// Top part of a dialog.
    layer_alt LayerFillColorAlt 0xFFFF_FFFF 0x0DFF_FFFF,
    /// A tab under the pointer.
    tab_hot LayerOnMicaBaseAltFillColorSecondary 0x0A00_0000 0x0FFF_FFFF,
    /// A pressed tab.
    tab_pushed LayerOnMicaBaseAltFillColorDefault 0xB3FF_FFFF 0x733A_3A3A,
    /// The window, in place of mica.
    base SolidBackgroundFillColorBase 0xFFF3_F3F3 0xFF20_2020,
    /// The current tab and its panel.
    tertiary SolidBackgroundFillColorTertiary 0xFFF9_F9F9 0xFF28_2828,
    /// Errors.
    critical SystemFillColorCritical 0xFFC4_2B1C 0xFFFF_99A4,
}

/// The face of menus, lists that drop and tooltips: the colour WinUI falls back
/// to without its acrylic, `AcrylicBackgroundFillColorDefaultBrush`
/// (`Materials/Acrylic/AcrylicBrush_themeresources.xaml`), light and dark.
pub const FLYOUT: (Argb, Argb) = (0xFFF9_F9F9, 0xFF2C_2C2C);

/// The acrylic of what opens over the window, light and dark. The lightness is that of `TintColor`, held between 0.125 and 0.965 of white by
/// `GetLuminosityColor` (`Materials/Acrylic/AcrylicBrush.cpp`), at `TintLuminosityOpacity`; the hue is at `TintOpacity`
/// (`AcrylicBrush_themeresources.xaml`); the grain is `sc_noiseOpacity` (`AcrylicBrush.h`).
pub const ACRYLIC: (Glass, Glass) = (
    Glass { light: 0xF6_F6F6, light_share: 217, tint: 0xFC_FCFC, tint_share: 0, grain: 5 },
    Glass { light: 0x2C_2C2C, light_share: 245, tint: 0x2C_2C2C, tint_share: 38, grain: 5 },
);

/// `ControlStrokeColorOnAccentTertiary`, the same in both schemes: the line in an accent split button.
pub const SPLIT_ON_ACCENT: Argb = 0x3700_0000;
