# uui-theme-winui: origin

Colours, measures, states and geometry are ported from WinUI 3, `github.com/microsoft/microsoft-ui-xaml` (MIT), tag
`winui3/release/2.7.2`, commit `1b5b1a0ccc05ce5c8b5931dc303666975b57f498` (the latest stable tag on 2026-12-22). Paths
below are relative to its `src/controls/dev`; "RES" stands for `_themeresources.xaml`. The drawing code and every glyph
are ours. No font, icon or image of the project is in this repository.

## Sources

| what | where here | source |
|---|---|---|
| colours, table below | `src/resources.rs` | `CommonStyles/Common_themeresources_any.xaml` |
| which shade is the accent in each scheme and state (Dark1, Light2; 0.9, 0.8; text Dark2, Dark3, Dark1, Light3, Light3, Light2) | `lib.rs`, `measures::ACCENT_*` | the same file, `AccentFillColor*Brush`, `AccentTextFillColor*Brush` |
| face of menus, lists and tooltips, `F9F9F9` and `2C2C2C` | `resources::FLYOUT` | `Materials/Acrylic/AcrylicBrushRES`, `FallbackColor` |
| elevation borders: 3 high, 0.33 held, turned over in the light scheme; the accent's turned over in both; the circle's, from 0.5 to 0.7 of its height | `measures::ELEVATION`, `paint.rs` | `Common_themeresources_any.xaml`, `*ElevationBorderBrush` |
| field: faces, strong line at the foot, accent line of 2 in use | `measures::FIELD_*` | `CommonStyles/TextBoxRES`, `Common_themeresources.xaml` |
| field: least height of 32 | `measures.rs`, `Size::Field` | `src/dxaml/xcp/dxaml/themes/generic.xaml`, `TextControlThemeMinHeight` |
| radii 4 and 8 | `measures::corner` | `CommonStyles/CornerRadiusRES` |
| button, accent, toggle, hyperlink | `paint.rs`, `measures::size` | `CommonStyles/ButtonRES`, `ToggleButtonRES`, `HyperlinkButtonRES` |
| check box 20; radio 20 with a dot of 12, 14, 10; line of the disabled one while pressed | the same | `CommonStyles/CheckBoxRES`, `RadioButtonRES`, `*StrokeUncheckedPressed`, `*OuterEllipseStrokePressed` |
| switch 40 by 20, knob 12, 14, 17 by 14 | `measures::KNOB*` | `CommonStyles/ToggleSwitchRES` |
| slider: track 4, thumb 18 and 2 around (22), dot 12 by 0.86, 1.167, 0.71 | `measures::SLIDER_*` | `CommonStyles/SliderRES` |
| list that drops, not editable: the face, the border and the focus rectangle of a button | `paint.rs`, `Common::Select` | `ComboBox/ComboBoxRES`, `ComboBoxBackground*`, `ComboBoxBorderBrush*` |
| a button with its list or menu open: not pressed | `lib.rs`, `settled` | `ComboBox/ComboBoxRES`, state `Opened`; `CommonStyles/AppBarButtonRES`, `AppBarButton*SubMenuOpened` |
| header of a group: plain text above it | `Style::group_title` | `RadioButtons/RadioButtonsRES`, `RadioButtonsHeaderForeground`; its margin of 8 is 4 here |
| expander: header of 48, chevron in the colour of the text in every state | `measures::size`, `Style::expander_icon` | `Expander/ExpanderRES`, `ExpanderMinHeight`, `ExpanderChevron*Foreground` |
| text of tabs 12, of segments 14 | `measures::font` | `TabView/TabViewRES`, `TabViewItemHeaderFontSize`; `SelectorBar/SelectorBar.xaml` |
| tabs: the line of the strip, of the selected tab and of the panel is one | `Pen::card_line` | `TabView/TabViewRES`, `TabViewBorderBrush` |
| tabs: no separator beside the selected one | `paint::tab` | `TabView/TabViewItem.cpp`, `HideLeftAdjacentTabSeparator` |
| list that drops, drop glyph, pill 3 by 16 and 10 (the shorter only in lists) | `measures::PILL*`, `preferred` | `ComboBox/ComboBoxRES`; `NavigationView/NavigationViewRES` and `SelectorBar/SelectorBar.xaml` keep theirs while pressed |
| list rows | `paint::item` | `CommonStyles/ListViewItemRES`, `../../dxaml/xcp/core/core/elements/ListViewBaseItemChrome.cpp` |
| tree rows; side bar, its items and its pane | the same | `TreeView/TreeViewRES`, `NavigationView/NavigationViewRES` |
| menus, menu bar, tooltip | the same | `CommonStyles/MenuFlyoutRES`, `MenuBar/MenuBarRES`, `CommonStyles/ToolTipRES` |
| dialog and its strip | `paint::dialog` | `CommonStyles/ContentDialogRES` |
| progress bar (3 over 1; times and easing of the busy one), ring (stroke and round ends) | `paint.rs` | `ProgressBar/ProgressBar.xaml` and RES, `ProgressRing/` |
| tabs, segments (selector bar), expander, breadcrumb, badge | `paint.rs` | `TabView/TabViewRES`, `SelectorBar/SelectorBarRES`, `Expander/ExpanderRES`, `Breadcrumb/BreadcrumbBarRES`, `InfoBadge/InfoBadgeRES` |
| tool bar and its buttons | `measures::size` | `CommonStyles/CommandBarRES`, `AppBarButtonRES`, `AppBarToggleButtonRES` |
| calendar days, their text and ring by state | `paint::day`, `lib.rs` | `CommonStyles/CalendarViewRES`, `../../dxaml/xcp/core/core/elements/CalendarViewBaseItemChrome.cpp` |
| scroll bar 12, thumb 2 and 6 | `measures::SCROLL_THUMB` | `CommonStyles/ScrollBarRES` |
| snackbar surface (WinUI has no snackbar) | `paint.rs` | `TeachingTip/TeachingTipRES` |
| shadows: blur, offset, opacity by height | `measures::*_SHADOW` | `../../dxaml/xcp/components/graphics/inc/DropShadowRecipe.h`, `ElevationHelper.cpp` |
| focus rectangle: 2 and 1 | `measures::FOCUS` | `CommonStyles/ListViewItemRES` and `CalendarViewRES`, `FocusVisualPrimaryThickness` and `FocusVisualSecondaryThickness`; margin -3 from `ButtonRES` |
| fonts | `measures::font`, `measures::faces` | sizes and weights: `CommonStyles/TextBlockRES`; line heights and the optical size of each style (small at 12, text at 14, display from 20): the published type ramp (learn.microsoft.com/windows/apps/design/signature-experiences/typography, read on 2026-12-22); names of the three families: listed on this host (2026-12-22) with the public `System.Drawing.Text.InstalledFontCollection` |
| title bar 32, up to 48 in a taller row; icon at 16 | `measures::CAPTION` | `TitleBar/TitleBarRES`; the 48 also in `docs/scaffold.md` A9 |
| window: radius 8, line of 1 (2 from 150 %), buttons 45 and a gap of 1 (here 46, joined), glyphs of 10, 12, 15, 15, 20, close `C42B1C` and that at 0.9 | `measures::CAPTION`, `CLOSE`, `paint::glyph` | bridge **w11/01**, through `ubox-ui-era/src/frame10.rs` and `uui-theme-era/src/classic/frame.rs` |
| the default accent and its six shades | `measures::ACCENT_SHADES` | bridge w11/01 section 4.1, and measured on this host (Windows 11, build 26300, 2026-12-22) with the public `Windows.UI.ViewManagement.UISettings.GetColorValue`, no window |
| numbering of the colour table | `lib.rs` | the public `COLOR_*` constants |

## Colours

`AARRGGBB`, in the order of `resources::NAMES`; a test compares both.

| name | light | dark |
|---|---|---|
| TextFillColorPrimary | E4000000 | FFFFFFFF |
| TextFillColorSecondary | 9E000000 | C5FFFFFF |
| TextFillColorTertiary | 72000000 | 87FFFFFF |
| TextFillColorDisabled | 5C000000 | 5DFFFFFF |
| TextOnAccentFillColorPrimary | FFFFFFFF | FF000000 |
| TextOnAccentFillColorSecondary | B3FFFFFF | 80000000 |
| TextOnAccentFillColorDisabled | FFFFFFFF | 87FFFFFF |
| TextOnAccentFillColorSelectedText | FFFFFFFF | FFFFFFFF |
| ControlFillColorDefault | B3FFFFFF | 0FFFFFFF |
| ControlFillColorSecondary | 80F9F9F9 | 15FFFFFF |
| ControlFillColorTertiary | 4DF9F9F9 | 08FFFFFF |
| ControlFillColorDisabled | 4DF9F9F9 | 0BFFFFFF |
| ControlFillColorInputActive | FFFFFFFF | B31E1E1E |
| ControlStrongFillColorDefault | 72000000 | 8BFFFFFF |
| ControlStrongFillColorDisabled | 51000000 | 3FFFFFFF |
| ControlSolidFillColorDefault | FFFFFFFF | FF454545 |
| SubtleFillColorSecondary | 09000000 | 0FFFFFFF |
| SubtleFillColorTertiary | 06000000 | 0AFFFFFF |
| ControlAltFillColorSecondary | 06000000 | 19000000 |
| ControlAltFillColorTertiary | 0F000000 | 0BFFFFFF |
| ControlAltFillColorQuarternary | 18000000 | 12FFFFFF |
| ControlAltFillColorDisabled | 00FFFFFF | 00FFFFFF |
| AccentFillColorDisabled | 37000000 | 28FFFFFF |
| ControlStrokeColorDefault | 0F000000 | 12FFFFFF |
| ControlStrokeColorSecondary | 29000000 | 18FFFFFF |
| ControlStrokeColorOnAccentDefault | 14FFFFFF | 14FFFFFF |
| ControlStrokeColorOnAccentSecondary | 66000000 | 23000000 |
| CardStrokeColorDefault | 0F000000 | 19000000 |
| ControlStrongStrokeColorDefault | 72000000 | 8BFFFFFF |
| ControlStrongStrokeColorDisabled | 37000000 | 28FFFFFF |
| SurfaceStrokeColorDefault | 66757575 | 66757575 |
| SurfaceStrokeColorFlyout | 0F000000 | 33000000 |
| DividerStrokeColorDefault | 0F000000 | 15FFFFFF |
| FocusStrokeColorOuter | E4000000 | FFFFFFFF |
| FocusStrokeColorInner | B3FFFFFF | B3000000 |
| CardBackgroundFillColorDefault | B3FFFFFF | 0DFFFFFF |
| CardBackgroundFillColorSecondary | 80F6F6F6 | 08FFFFFF |
| SmokeFillColorDefault | 4D000000 | 4D000000 |
| LayerFillColorDefault | 80FFFFFF | 4C3A3A3A |
| LayerFillColorAlt | FFFFFFFF | 0DFFFFFF |
| LayerOnMicaBaseAltFillColorSecondary | 0A000000 | 0FFFFFFF |
| LayerOnMicaBaseAltFillColorDefault | B3FFFFFF | 733A3A3A |
| SolidBackgroundFillColorBase | FFF3F3F3 | FF202020 |
| SolidBackgroundFillColorTertiary | FFF9F9F9 | FF282828 |
| SystemFillColorCritical | FFC42B1C | FFFF99A4 |

## Our choices, to be reviewed

- **Shades of an accent other than the default:** the rule of Windows is not in the WinUI repository. Ours mixes the
  accent with white (12, 44, 74 %) or black (13, 44, 71 %), the shares that give the default accent the luma of its real
  shades. An accent set by token is the fill itself, and the text on the window goes one step further.
- **Mica and acrylic** are the solid colours WinUI falls back to: nothing behind the window shows.
- **Shadows:** 0.65 of the opacity, half of the offset and that much more blur, because our falloff starts at the border.
  The dialog has one layer in place of two, half as far, because the engine repaints that much around. An elevated card
  has the shadow of a tooltip. With `uui.effect.shadow` 0 the elevation borders are flat too.
- **Focus of a check box, a radio button and a switch** goes around the mark; in WinUI, around the mark and the label.
- **Focus of a tab, a segment, a menu title, a path segment and the header of an expander** is inside; WinUI puts most
  of them 2 or 3 outside, where the neighbours are.
- **Pressed text of a tree row and of an item of a list that drops** is the primary one, as in a list and in a menu, whose
  parts they share; WinUI takes the secondary one.
- **Header of a section of a task pane:** a bare button; an open section has no look of its own.
- **Cards:** 8 for the card of a pane, 4 for one in a page; the token changes both.
- **Tabs** keep their feet inside their rectangle (4 on each side). The separator is at the start of a tab, and in WinUI at the
  end: under the pointer only the one before the tab goes away, and not the one after it.
- **Frame of a list, a tree or a table:** the view with the line of a card all round and corners of 4. A list has no frame in WinUI.
- **Scroll bar:** it opens at once when the pointer is over it; WinUI waits and animates.
- **Line of a table header and of a status bar:** the divider colour, opaque over the window.
- **Disabled day of today:** its text is that of a disabled accent button; WinUI keeps `TextOnAccentFillColorPrimary`,
  black on dark grey in the dark scheme.
- **Window glyphs:** the box of 10 to 20 takes the parity of the button, so 15 becomes 14 in an even height. The bar of
  minimize is one line, so in an even height it is half a pixel above the middle.
- **Error look** of a field: WinUI has none in the text box; the line takes `SystemFillColorCritical`.
- **Progress:** lengths of the two runs of the busy bar (40 and 60 %) and the movement of the busy ring.
- **What WinUI does not have:** floating button, chip (a toggle button), column header, status bar, rail (items of the
  navigation view under each other), navigation bar at the bottom (items of the top navigation view), task pane.
- Every measure tagged `[ours]` in `measures.rs`; glyphs, size grip, bevels.
- No smallest width for a button, as in WinUI.

## Prior knowledge, to be replaced

- The falloff that the shadow numbers were matched to assumes that a blur is a Gaussian whose deviation is half of it.

## Third-party notice

For the tables of `src/resources.rs`, the values tagged with a file name in `src/measures.rs`,
and the timings, proportions and states that the tables above credit to a file in `src/paint.rs` and `src/lib.rs`:

```
MIT License

Copyright (c) Microsoft Corporation. All rights reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE
```
