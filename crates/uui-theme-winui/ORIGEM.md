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
| acrylic: tint, lightness and their shares, blur of 30, grain of 0.02 | `resources::ACRYLIC`, `uui-core/src/cloud.rs` | `Materials/Acrylic/AcrylicBrushRES`, `AcrylicBrush.h`, `AcrylicBrush.cpp` (`GetLuminosityColor`) |
| the same without acrylic, `F9F9F9` and `2C2C2C` | `resources::FLYOUT` | `Materials/Acrylic/AcrylicBrushRES`, `FallbackColor` |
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
| title of a menu bar: the face of the third subtle fill while pressed and while its menu is open, and one text colour, the first, in every state | `paint.rs`, `Common::MenuTitle`; `lib.rs`, `label` | `MenuBar/MenuBarRES`, `MenuBarItemBackgroundPressed`, `MenuBarItemBackgroundSelected`, `MenuBarItemForeground`; `MenuBar/MenuBarItem.xaml`, whose states only change the face and the border (read again on 2026-12-29, at the same tag) |
| tab of a ribbon: paler under the pointer and pressed; with its menu open it is the title of a menu bar | the same; `uui-navigation`, `Tabs::set_opened` | `SelectorBar/SelectorBarRES`, `SelectorBarItemForegroundPointerOver` and `Pressed` (second and third text); it has no state for an open menu, so that of `MenuBarItem` is used (ours) |
| space before the title of a loose toolbar: 4 | `Style::tools` | ours |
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
| progress bar (3 over 1), ring (stroke and round ends) | `paint.rs` | `ProgressBar/ProgressBar.xaml` and RES, `ProgressRing/` |
| split button: one face and one edge, the line of 1, the second part of 35 with a mark of 12, both pressed with the menu open | `Style::split_line`, `Style::split`, `uui-overlays/src/split.rs` | `SplitButton/SplitButton.xaml` and RES |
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

## Movement

`src/motion.rs`. "KS" is a key spline or a `cubic-bezier`. All from the same commit; `xcp` stands for `src/dxaml/xcp/dxaml/lib`.

| what | numbers | source |
|---|---|---|
| the three times and the spline of the controls | 250, 167, 83; KS 0,0,0,1 | `CommonStyles/Common_themeresources_any.xaml`, `ControlNormalAnimationDuration` and the next |
| faces of buttons | 83, line | `CommonStyles/ButtonRES`, `ToggleButtonRES`, `HyperlinkButtonRES`, `AppBarButtonRES`, `BackgroundTransition` |
| switch: knob size and colours 83, both looks crossing 83, the knob 367 | KS 0,0,0,1; line; theme | `CommonStyles/ToggleSwitchRES` |
| check mark: drawn 317, gone 67 | KS .55,0,0,1; line | `AnimatedIcon/AnimatedVisuals/AnimatedAcceptVisualSource.cpp`, frames 15 to 34 and 0 to 4 |
| dot of a radio button 250, from 4 when it is not chosen | KS 0,0,0,1 | `CommonStyles/RadioButtonRES` |
| dot of a slider: 250, back 167 | KS 0,0,0,1 | `CommonStyles/SliderRES` |
| arrow of a list that drops: 150, 83, 233 | in `BOB` | `AnimatedIcon/AnimatedVisuals/AnimatedChevronDownSmallVisualSource.cpp` |
| arrow of a branch: 150 | KS .167,.167,0,1 | `AnimatedIcon/AnimatedVisuals/AnimatedChevronRightDownSmallVisualSource.cpp` |
| mark of a list: opacity 83, height 167, pressed 167 | KS .167,.167,0,1; 0,0,0,1 | `xcp/ListViewBaseItemPresenter_Partial.cpp` |
| mark in a list that drops, pressed: 167; of a selector bar: from 4 to 16 wide in 167 | KS 0,0,0,1 | `ComboBox/ComboBoxRES`, `ComboBoxItemScaleAnimationDuration`; `SelectorBar/SelectorBar.xaml` |
| mark of a side bar, and of the tabs of a ribbon: 200 and 400 | KS .9,.1,1,.2; .1,.9,.2,1 | `NavigationView/NavigationView.cpp`, `PlayIndicatorAnimations` |
| groups of another tab of a ribbon, as the page of an item on top: what goes, 150 away in 150; what comes, from 200 in 300 | KS .7,0,1,.5; .1,.9,.2,1 | `NavigationView/NavigationView.cpp`, `CreateNavigationTransitionInfo`; `src/dxaml/phone/lib/ThemeTransitions.cpp`, `SlideNavigationTransitionInfo::CreateStoryboards` (read on 2026-12-29) |
| scroll bar: waits 400 and 500, size 167, track 83 | KS 0,0,0,1; line | `CommonStyles/ScrollBarRES` |
| expander: 333 and 167 | KS 0,0,0,1; 1,1,0,1 | `Expander/Expander.xaml` |
| pane over the contents: 350 and 120 | KS .1,.9,.2,1 | `SplitView/SplitViewRES` |
| progress bar 367; two runs of 40 and 60 %, where they start and end | theme; KS .4,0,.6,1 | `ProgressBar/ProgressBar.xaml`, `ProgressBar.cpp` |
| busy ring: 900 degrees in 2 s, up to half a turn | line | `ProgressRing/AnimatedVisuals/ProgressRingIndeterminate.cpp` |
| menu: from half of its height (a menu of a menu, from a third) 250, the items along with the edge, gone 83 | KS 0,0,0,1; line | `xcp/MenuPopupThemeTransition_Partial.h`, `LayoutTransition_partial.cpp`, `MenuFlyout_Partial.cpp`, `MenuFlyoutSubItem_Partial.cpp` |
| list that drops: 250; 167 with the last 83 fading; both ways from the box | the same | `xcp/SplitOpenThemeAnimation_Partial.h`, `SplitCloseThemeAnimation_Partial.h`, `ThemeAnimations.cpp`; ported to `uui-core/src/motion.rs`, `opened` |
| list that drops: its value over the box, 9 options at most, 3 before the value while there are others after it | | `xcp/ComboBox_Partial.cpp` and `.h`, `GetNonPannablePopupLayout`; ported to `uui-overlays/src/popup_list.rs`, `over` |
| dialog and what dims the rest: 83 | line | `xcp/ContentDialogOpenCloseThemeTransition_Partial.h` |
| flyout: 50 from its place, 367, seen from 83 to 166 | theme | `xcp/FlyoutBase_partial.cpp`, `g_entranceThemeOffset` |
| snackbar: 300 and 200 | KS .1,.9,.2,1; .7,0,1,.5 | `TeachingTip/TeachingTip.h` and `.cpp` |
| tooltip: 167 | theme | `CommonStyles/ToolTipRES` |

**Theme:** WinUI has no numbers for `RepositionThemeAnimation`, `FadeInThemeAnimation`, `FadeOutThemeAnimation` and `PopupThemeTransition`: `xcp/ThemeGenerator.cpp` asks
them of Windows. They were read on this host (Windows 11, build 26300, 2026-12-23, no window) with the same public functions, `OpenThemeData(NULL, "Animations")`,
`GetThemeAnimationProperty`, `GetThemeAnimationTransform` and `GetThemeTimingFunction` (learn.microsoft.com/windows/win32/api/uxtheme, storyboards of
`vsanimation.h` in the Windows SDK): `TAS_REPOSITION` 367 with KS .1,.9,.2,1; `TAS_FADEIN` and `TAS_FADEOUT` 167, line; `TAS_SHOWPOPUP` opacity 83 after 83, line, and
place 367 with KS .1,.9,.2,1; `TAS_HIDEPOPUP` 83, line.

The busy bar and the busy ring start at another moment of their turn than in WinUI (`BUSY_BAR`, `BUSY_RING`), so that the picture without movement is the
one there was.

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
- **Mica** is the solid colour WinUI falls back to: nothing behind the window shows. **Acrylic** (menus, lists that drop, tooltips, flyouts, snackbar, a pane
  over the contents) shows what is below it in the window. The blur is worked out over a grid of squares of 8 pixels, not pixel by pixel, the grain is ours and not
  the texture of WinUI, and beyond the edges of the window the colours at the edge go on: a menu that leaves the window does not show the desktop.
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
- **Scroll bar:** without movement it opens at once when the pointer is over it; with it, it waits as in WinUI. One that is dragged does not
  wait.
- **Line of a table header and of a status bar:** the divider colour, opaque over the window.
- **Disabled day of today:** its text is that of a disabled accent button; WinUI keeps `TextOnAccentFillColorPrimary`,
  black on dark grey in the dark scheme.
- **Window glyphs:** the box of 10 to 20 takes the parity of the button, so 15 becomes 14 in an even height. The bar of
  minimize is one line, so in an even height it is half a pixel above the middle.
- **Error look** of a field: WinUI has none in the text box; the line takes `SystemFillColorCritical`.
- **What WinUI does not have:** floating button, chip (a toggle button), column header, status bar, rail (items of the
  navigation view under each other), navigation bar at the bottom (items of the top navigation view), task pane.
- Every measure tagged `[ours]` in `measures.rs`; glyphs, size grip, bevels.
- No smallest width for a button, as in WinUI.

### Of movement

- **The border and the shadow of a list that drops** come along as it opens; in WinUI only a clip does.

- **What the original has and is not here:** a dialog also goes from 1.05 of its size (the engine does not scale a layer); the text of a box fades as its
  list opens (the list is over it); the mark of a side bar shrinks and grows in its place between items of two depths, here it goes from one to the other, and is there at
  once when a branch closes over it; the mark of a navigation bar slides without stretching, because its items have no width that the
  theme knows; what a component draws with an icon of ours (menu button, search, back) does not move with a press.
- **The arrow of a list that drops** does the whole of its way as the list opens. In the original it stays down while the button is held; here what is held
  has to look as it does without movement.
- **The arrow of a branch** turns with the numbers that WinUI has for that glyph; its own `TreeView` swaps two glyphs.
- **The text of a button** goes along with its face; WinUI changes it at once.
- **The mark of the chosen item under the focus rectangle** is painted by the item, below it, so with the keyboard it is seen only on its way.
- **Taken from what is near, for what the source has nothing for:** the way back of the dot of a radio button (that of the slider); a press of a radio button that is not
  chosen, 250 in place of 167; a snackbar, that is scaled only in height and also fades; the rows of a branch and the groups of a task pane (the
  expander); chips that come and go (`REPOSITION`); a month (350, the second part of the year view); a ring that grows, 200; a scroll that glides, 250.
- **At once, as in the source:** colours of check boxes, radio buttons, fields, lists, menus, side bars, calendar days, segments and tabs; the line of a field in use;
  the mixed mark; the dot of a radio button chosen with the keyboard; the caption buttons (nothing measured in the bridge).

## Prior knowledge, to be replaced

- The falloff that the shadow numbers were matched to assumes that a blur is a Gaussian whose deviation is half of it.

## Third-party notice

For the tables of `src/resources.rs`, the values tagged with a file name in `src/measures.rs`,
and the timings, curves, proportions and states that the tables above credit to a file in `src/motion.rs`, `src/paint.rs` and `src/lib.rs`:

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

## Right to left (2026-12-24)

Ticks and the `?` of the Help button are not turned over; all else is, bevels too (`docs/rtl.md` §5). Sources: a measure of `DrawFrameControl` and
`DrawEdge` on Windows 11, in a memory DC with `LAYOUT_RTL`, and Apple's Human Interface Guidelines, "Right to left". That it holds for WinUI is ours: its source was not read for this.

## Cost of the soft shadow (2026-12-25)

Ours: straight above and below a surface its shadow does not change along a row, so the row is one `Target::veil` and not masks of one level. The same pixels.
