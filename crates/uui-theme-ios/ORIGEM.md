# uui-theme-ios: origin

The colours, measures, opacities and shadows are ported from Flutter's Cupertino library (BSD-3-Clause, full text at the
end). The drawing code is ours: Flutter paints with floats and a canvas, and here the shapes are those of
`uui-scene::shape` and of `src/squircle.rs`. No bitmap, icon or font of any vendor; the face names are names only. The
glyphs (chevrons, ticks, window buttons) are strokes of ours, except the points noted below.

## Sources

Flutter: <https://github.com/flutter/flutter>, commit `6fb584fd1c06fd404b02b659dc5f9917d103db68`, folder
`packages/flutter/lib/src/cupertino`, read 2026-12-22. `src/cupertino.rs` keeps the notice and has the name of the
constant beside each value.

| what | where | source |
|---|---|---|
| system colours, greys, labels, fills, backgrounds, separators, links, `inactiveGray` | `cupertino.rs`, first part | `colors.dart` |
| bars: background, dark value of a tab bar | `BAR`, `TAB_BAR` | `theme.dart` (the second is in its comment) |
| tab bar: line at the top, height 50, icon 30 | `TAB_BAR_LINE`, `TAB_BAR_HEIGHT`, `TAB_ICON` | `bottom_tab_bar.dart` |
| button: 44 high, padding 20, corner 12 (small and medium are capsules), icon 20, tinted 0.12 and 0.26, pressed 0.4 | `BUTTON*`, `TINTED_OPACITY`, `PRESSED_OPACITY` | `constants.dart`, `button.dart` |
| touch height 44 | `TOUCH` | `constants.dart` |
| focus: colour (hue of the accent, 0.69 and 0.835), opacity 0.80, width 3.5 taken as 3 | `focus_color`, `FOCUS_*` | `constants.dart`, `button.dart`, `cupertino_focus_halo.dart` |
| switch: 51 x 31, thumb 28, 7 longer when pressed, off colour, disabled 0.5, green unless the app has a colour (`applyTheme`) | `SWITCH`, `THUMB*`, `SWITCH_*` | `switch.dart`, `thumb_painter.dart` |
| slider: line of 2, thumb 28, height 44, shadows | `SLIDER*` | `slider.dart`, `thumb_painter.dart` |
| check box: corner 4 and stroke 2 for a side of 14, scaled to our side, points of the tick and of the dash, colours, gradient of the dark box, overlay 0.15 | `CHECK*` | `checkbox.dart` |
| radio button: dot 2.975 of 7, colours | `RADIO*` | `radio.dart` |
| segmented control: 32 high, corners 9 and 7, thumb, line, insets, shadow | `SEGMENT*` | `sliding_segmented_control.dart`; padding 16 from `segmented_control.dart` |
| text field: colours, corner 5, padding 7, line, disabled, selection 0.2 | `FIELD*`, `SELECTION_OPACITY` | `text_field.dart` |
| search field: 36 high, corner 9, tertiary fill | `SEARCH*` | `search_field.dart`, `nav_bar.dart` |
| list: row 44, 54 with a subtitle, padding 14, pressed `systemGrey4`, inset group of corner 10, header colour, inset lines | `ROW*`, `GROUP_CORNER`, `LIST_HEADER` | `list_tile.dart`, `list_section.dart` |
| expander: header of 44, chevron in the colour of what can be tapped | `EXPANDER`, `Style::expander_icon` | `expansion_tile.dart` |
| header of a group: 13, in the header colour, above it and level with its contents | `Style::group_title` | `list_section.dart`, the base type; `form_section.dart` |
| a group on another group: `tertiarySystemGroupedBackground` | `Palette::nested` | `colors.dart` |
| navigation bar: 44 high, padding 16 | `NAV_BAR*` | `nav_bar.dart` |
| alert: colour, corner 14, padding 20, action of 45, width 270 | `DIALOG*` | `dialog.dart` |
| scrim | `BARRIER` | `route.dart` |
| menu: colour, corner 13 | `MENU`, `MENU_CORNER` | `context_menu.dart`, `menu_anchor.dart` |
| menu: item of 44, layers 0.1, 0.075 and 0.05, band of 8 between groups, lead | `MENU_*` | `menu_anchor.dart` |
| scroll bar: colour, 3 and 8 wide, margins of 3 | `SCROLL_*` | `scrollbar.dart` |
| activity: eight ticks, their opacities and proportions, a turn in a second; line of 4.5 taken as 5 | `TICK*`, `PROGRESS` | `activity_indicator.dart` |
| sizes and weights of the text: 17/400, 17/600, 13, 34/700; segments 13/500; labels of a tab bar 10/500 | `measures::font` | `text_theme.dart`, `list_section.dart`, `sliding_segmented_control.dart` |

Movement, in `src/motion.rs`, from the same commit, read 2026-12-23 (paths from `packages/flutter/lib/src`; curves of `animation/curves.dart`):

| what | source |
|---|---|
| a button fades in 120 ms (`easeInOutCubicEmphasized`) and comes back in 180 (`easeOutCubic`), both through `decelerate` | `cupertino/button.dart` |
| switch: 200 ms (`ease`) for the thumb and the track, 300 (`fastOutSlowIn`) for the longer thumb | `cupertino/switch.dart`, `widgets/toggleable.dart` |
| thumb of the segments: spring of stiffness 503.551 (504 here) and damping 44.8799, which is critical; the line between two, 412 ms; a held label, 470 ms; the thumb at 0.95 while it is held | `cupertino/sliding_segmented_control.dart` |
| expander and its mark: 250 ms, `easeInOut` | `cupertino/expansion_tile.dart` |
| thumb of a scroll bar: 100 ms to get thicker; a press on the track, 100 ms, `easeInOut` | `cupertino/scrollbar.dart`, `widgets/scrollbar.dart` |
| slider: 500 ms, `fastOutSlowIn`, when it is not dragged | `cupertino/slider.dart` |
| dialogs, sheets and the scrim: critical spring of stiffness 522.35 (522 here) | `cupertino/route.dart` |
| menus: springs of 337 ms with a bounce of 0.2, and of 409 ms with none; opacity through `easeIn` | `cupertino/menu_anchor.dart`, `physics/spring_simulation.dart` |
| space before the title of a loose toolbar and after its button: 8, clear of the round corner | ours |
| groups of another tab of a ribbon, as a page: 500 ms, the one in front from side to side (`fastEaseInToSlowEaseOut`), the one behind a third of the way (`linearToEaseOut`), the same both ways; read 2026-12-29. A tab bar changes at once in the original: that they go as pages is ours. The shadow at the edge is left out | `cupertino/route.dart`, `animation/curves.dart` |
| at once in the original, and here: focus, being disabled, menu items, a row under the finger, tab bar, text field | the files of each |

Apple, Human Interface Guidelines (<https://developer.apple.com/design/human-interface-guidelines/>), text and tables only,
read 2026-12-22:

| what | page |
|---|---|
| line heights 22, 18, 41 and 20 of the default Dynamic Type size | Typography, "iOS, iPadOS Dynamic Type sizes", Large (default) |
| window controls at the leading edge of the tool bar in iPadOS | Windows |
| icons of a side bar in the accent | Sidebars |
| a switch is green by default and may take the accent | Toggles |
| `SF Pro` as the name of the system font of iOS and iPadOS | Typography |
| check marks for the attribute in effect, chevron after the label of a submenu | Menus |

From this repository: frame on the left with neutral buttons, centred title, unified bar (`docs/temas.md` §2.1,
`docs/scaffold.md` T1 and T2); contents in the view colour over the grouped background (`docs/temas.md` §3.3); numbering of
the colour table (the public `COLOR_*` constants); `Part::Edge` (the host test noted in `uui-theme-macos/ORIGEM.md`).

## Checked against the source

`colours_are_those_of_the_original` and `measures_are_those_of_the_original` (`tests/ios.rs`) hold the main values. On
2026-12-22 every constant named in `cupertino.rs` was printed from the Dart files and compared with its value here. The sceptic did it again for the 37 colours of
`colors.dart`, with a script of its own, and read the painters of the check box, the radio button, the slider and the thumb.

## Where the drawing differs from the original

- **Continuous corners**: the curve `x³ + y³ = e³`, with `e` 1.42 times the radius. It meets the arc of the same radius on
  the diagonal and leaves the sides sooner. Flutter has a shape of its own for it; this curve is ours, in integers. Capsules
  and circles are arcs. The corners of a window are arcs, because the host cuts the bottom ones.
- **No blur** behind bars, alerts and menus: their colours are worked out over the background and are opaque.
- **Shadows**: one soft shadow and one hard one per knob, inside the track in a switch and inside the segment in a
  segmented control, so that a tap repaints only the control. The wide shadow of a menu (blur 50) became a smaller one.
- **Fractions**: focus ring 3 (3.5), progress line 5 (4.5). The border of a radio button is 0.3 wide in the original and one pixel
  here; the one of a disabled button, which is black at 0.25, has 0.3 of its opacity, or it would show more than the one in use.
- **Pressed**: the original fades the whole button; here the face and the label are each taken to 0.4, the label over the window
  colour.
- **Segments**: a pressed one fades to 0.4 (0.2 in the original, over an animation); the chosen one keeps the weight of 500 (600 in
  the original), so that the labels do not move.
- **Selected row**: the grey of a pressed row stays for the chosen one.
- **Focus on a grey accent** is grey; the formula of the original gives a red.

- **Curves in one**: a button and a menu go along one curve inside another; here each pair is a few cubics, fitted by us.
  `the_fitted_curves_are_those_of_the_original` holds how far they are: 0.013 at most, and 0.032 for the size of a menu that closes,
  which ends when nothing of it is seen.
- **No scaling of a whole layer**, because text is not scaled: a menu unrolls from its anchor (it does not grow past its size), and a
  dialog only fades (it also comes down from 1.3 in the original). The scrim leaves out the `ease` of the original over the spring.
- **The line between two segments** goes at once and only comes back slowly.
- **A press can be turned back** before its 120 ms are over; the original always ends them.

## Our choices, to be reviewed

- Movement: the mark of a check box and of a radio button fades (200 ms, `easeIn`: the time `toggleable.dart` keeps for them, and that
  the original does not show); the pointer over a control has the times of a press; rows and items fade when they are let go (180 ms); a
  bar of progress gets to its value in 250 ms; a month goes by in 250, as an expander; tooltip, 150 ms; messages and side bars come as an action sheet.

- Everything a pointer needs: hover as a layer of 6 % over a face, or the quaternary fill where there is none.
- The frame: title bar of 36, three neutral discs of 16 with a gap of 8 and their signs always visible, window corner 14,
  contour of one pixel. A phone has no frame, and no measure of the one of a tablet is published.
- `Outlined` and the plain push button are a grey fill with an accent label; `Elevated` is white with a shadow; the floating button
  is a disc of 56 in the accent. Cupertino has only filled, tinted and plain.
- The accent as text keeps the published value. The blue has about 3.6 to 1 over the light grouped background, less than 4.5; the
  original has the same.
- Group boxes, and the frames of lists, trees and tables: an inset group, without the line of the other systems.
- The fold mark of a chosen item of a side bar has the colour of the text: the accent gives 2.9 to 1 on that grey.
- The line height of 12 of the labels of a tab bar.
- Check box and radio button of 22, a line of the body text: Cupertino has 14, the desktop size, and the guidelines give both
  controls to macOS alone. Eric found 14 too small (2026-12-22).
- Side bar and rail: colour (`secondarySystemBackground`), widths 280 and 88, selection as a grey fill of corner 10, insets; the rail,
  the status bar, the column headers, the menu bar, the breadcrumb, the chips, the task pane and the calendar as a whole.
- Tooltip and snackbar on the surface of a menu; a hairline around every floating surface, so that it shows over a dark view.
  `Elevated` cards (a calendar that opens, for one) and buttons have it in the dark scheme and when shadows are off.
- White on every accent, as `primaryContrastingColor` of the original. On mint, cyan, green and orange it has from 2.1 to 2.5
  to 1 in the light scheme; an app that uses them can change `uui.color.on-accent`.
- The size grip: 14, 3 from the corner of the window, which is round.
- The busy line is `uui_theme::busy_lines`, from Flutter (`../uui-theme/ORIGEM.md`); that this theme uses it is our choice.
- The determinate ring, the pushed knob of a slider a little darker.
- Every entry of `measures.rs` marked `[our choice]`.

`-apple-system` as a face name comes from `docs/temas.md` §7.

## Prior knowledge, to be replaced

- The idea of a grey button with an accent label (the "gray" style of UIKit's button configurations).

## Right to left (2026-12-24)

Ticks and the `?` of the Help button are not turned over; all else is, bevels too (`docs/rtl.md` §5). Sources: a measure of `DrawFrameControl` and
`DrawEdge` on Windows 11, in a memory DC with `LAYOUT_RTL`, and Apple's Human Interface Guidelines, "Right to left". On real iOS it was not measured.

## Cost of the soft shadow (2026-12-25)

Ours: straight above and below a surface its shadow does not change along a row, so the row is one `Target::veil` and not masks of one level. The same pixels.

## Licence of the ported values

```text
Copyright 2014 The Flutter Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above
      copyright notice, this list of conditions and the following
      disclaimer in the documentation and/or other materials provided
      with the distribution.
    * Neither the name of Google Inc. nor the names of its
      contributors may be used to endorse or promote products derived
      from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```
