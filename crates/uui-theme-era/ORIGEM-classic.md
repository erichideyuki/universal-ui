# Origin — `uui-theme-era`, the classic looks (`Classic::w311`, `w9x`, `w10`)

> Licence: MPL-2.0. No code, table, bitmap, icon or font of another project.

Code: `src/classic.rs` and `src/classic/`. Tests: `tests/classic.rs`; the images `tests/reference/classic-*.png` lock our
own drawing and are not captures of any system.

"w11/01" is `docs/plataformas/w11/01-moldura-de-janela.md` of the `universal-box`, commit `7914b14a`, on the branch
`origin/personalidade-linux`; it is not on that repository's `main` yet.

## Where each table and drawing came from

| what | source |
|---|---|
| colour tables, indices 0 to 20 | `ubox_ui_era::Palette::{W311, W9X, W10}` (their own origin in `../ubox-ui-era/ORIGEM.md`: w311 T-07 for 3.11, prior knowledge for 9x; 10/11 confirmed on the host) |
| push button, check box, radio, group, field frame, drop button | `ubox-ui-era` `src/visual.rs`, written again over `Target`; compared pixel for pixel in `control_families_match_ubox_ui_era`, in 3.11 and 9x; 10/11 has a section of its own, below |
| 3.11 ring, notches, title band, system-menu box, minimize and maximize | `ubox-ui-era` `src/frame311.rs`, compared in `w311_frame_matches_ubox_ui_era` |
| 10/11 border, corner radius, title bar, glyphs, state colours | `ubox-ui-era` `src/frame10.rs` (bridge w11/01, 96 DPI); colours taken from `Frame10Colors`, geometry written again; compared in `w10_frame_matches_bridge_w11_01` |
| 3.11 scroll bar (17 px, shared black line, arrows with stem, pressed arrow, thumb, `COLOR_SCROLLBAR` track, inverted while pressed, white with embossed grey glyph when disabled) | bridge `w311/29-barras-de-rolagem.md`, T-16, T-20, T-21 |
| 9x `Part::Edge` | our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21; colours told apart by `GetSysColor`); table in `ORIGEM-xp-like.md` |
| 10/11 caption buttons 45 wide, as tall as the row, up to 48 | width: bridge w11/01; height: `docs/scaffold.md` A9 |
| 10/11 caption glyph 10, 12, 15, 15, 20 at 100, 125, 150, 175, 200 %, stroke 1 up to 175 % and 2 at 200 %, whatever the size of the button | bridge w11/01 §1.3 and §2; above 200 %, the same steps for each whole scale (ours) |
| spin buttons | the face of the drop button, and its arrow 3 rows deep (ours); the shared black lines of 3.11 are ours; in 10/11, two flat buttons |
| error colour of 10/11 | the close red of w11/01 §4.0 (`ubox_ui_era::CLOSE_HOVER`) |
| measures | `src/classic/measures.rs`: every value beside its tag, checked in `measures_have_a_source`. The tags are below; what no source gives is listed under "Measures without a source" |
| fonts of 9x | "MS Sans Serif" 11 px, 13 high: L-7f (`vis-fonts`) and bridge `w95/70-diff-user32.md` (dialog font); bold for the caption and strong text is **prior knowledge, to be replaced** |
| fonts of 10/11 | H6: `SystemParametersInfo(SPI_GETNONCLIENTMETRICS)`, Segoe UI 9 pt, 12 px, 15 high, for controls, menus and status bar; `GetThemeFont` for the main instruction (12 pt, 16 px, 21 high) and body title (bold); caption 12 px regular from w11/01 §1.1. The headline, 20 px, is ours |
| fonts of 3.11 | ours: sans serif bold, 12 px, 15 high. The bridge gives only the height of the System font, 16, measured on XP |
| 9x progress blocks: two thirds of the inside, 2 between, a block reached is drawn whole | bridge `xp/61-ctl-small.md`, measured with the version 5 control |
| 9x drop button 17 wide | H5 |
| 9x frame: 4 px raised border, 18 px band, navy to `#1084d0`, 16 × 14 buttons, 2 px before close | **prior knowledge via the mockup, to be replaced** (`CLASSIC.frameBegin`, `titleBar`, `capSize`, `capBtn`, `pal`). The button size waits for bridge request 021 |
| 3.11 tool bar, tabs, menu shadow, dialog double line, black-framed cards | the mockup (`THEMES.w311`), `docs/temas.md` §3.3 |
| tabs, tool buttons, progress blocks, slider, status bar, tool bar, divider, group of 9x | the mockup (`CLASSIC`) |
| check mark of menus, etched separator, highlight of menu items | `poc/janela/src/theme_classic.rs` (declared there as prior knowledge) |

## Tags of the measures

| tag | source |
|---|---|
| B-w311 | bridge `w311/27-testes-caixa-preta.md` T-07 and `w311/29-barras-de-rolagem.md` T-20 |
| L-99 | learn.microsoft.com/previous-versions/ms997619(v=msdn.10), "Layout", of the 1999 *Windows User Experience*; dialog units on the 6 x 13 base |
| H6 | our measurement of the version 6 controls on the host, below: `BCM_GETIDEALSIZE`, `GetComboBoxInfo`, `EM_GETRECT`, item rectangles of list, tree, tab, tool bar, header, month calendar and popup menu, `TBM_GETTHUMBRECT`, `GetSystemMetrics`, `GetThemePartSize` |
| L-7 | learn.microsoft.com/windows/win32/uxguide/vis-layout |
| H5 | our measurement of the version 5 controls on the host (Windows 11 26300, no manifest, 96 DPI, hidden windows, 2026-12-22). It agrees with the bridge's XP measurements in seven of seven items; 95 and 98 themselves were not measured |
| L-7f | learn.microsoft.com/windows/win32/uxguide/vis-fonts |
| B-pb | bridge `xp/61-ctl-small.md`, the progress bar |
| B-w95d | bridge `w95/70-diff-user32.md`, the dialog font |
| C-w97 | two captures of Word 97 sent by Eric (2026-12-28), on NT 3.51 and on Windows 95 (`docs/ribbon.md` §3); no icon came from them |
| WPF | github.com/dotnet/wpf, commit `6bdc37ec`, MIT: `PresentationFramework.Classic`. A redrawing by the vendor, not the original. Numbers only |

Derived values:

- **10/11 menu:** items 22, separator 9, from the border to the first item 2. **Column before the label 28:** the cell of the check
  (16 and margins of 3), the gutter (3) and the margin of the text (3).
- **10/11 tab 22:** the tab control gives 20 to a tab and grows the current one by 2 at the top.
- **10/11 text of a field 6 from its edge:** the border of 2 and what `EM_GETRECT` gives.
- **10/11 drop button 16 by 21:** 17 wide with the line of the field on its right.
- **10/11 check boxes at other scales:** uxtheme gave the same size at every DPI asked here; the theme scales its own.
- **9x slider area 23:** H5 measured the thumb and 2 more, 24 with a thumb of 22. The thumb of 9x is 21. With 24 the
  thumb could not have the centre of its groove.
- **9x radio 13:** H5 measured 12, but a circle of 12 cannot have the centre of the check box of 13 above it. WPF has 13.

## Measures without a source

Ours, until bridge requests 021 and 023 are answered:

- 3.11: `button`, `button-gap`, `button-pad`, `button-min`, `icon-button`, `icon`, `fab`, `field`, `field-pad`, `check`, `check-row`,
  `label-gap`, `switch-width`, `switch-height`, `slider-thumb`, `slider-thumb-height`, `slider-track`, `progress`, `tab`,
  `tab-pad`, `segment`, `chip`, `row`, `column-header`, `menu-item`, `menu-separator`, `menu-pad`, `menu-lead`, `tool-bar`,
  `status-bar`, `side-item`, `rail-item`, `rail`, `side-bar`, `navigation-bar`, `card-pad`, `dialog-pad`, `gap`, `spacing`,
  `calendar-day`, `ribbon-title`, `tool-icon-large`.
- 9x: `button-gap`, `button-pad`, `fab`, `switch-width`, `switch-height`, `progress`, `segment`, `chip`, `menu-lead`, `menu-bar`,
  `side-item`, `rail-item`, `rail`, `side-bar`, `navigation-bar`, `scroll-bar`, `ribbon-title`, `tool-icon-large`.
- 10/11: `button-gap`, `button-pad`, `chip`, `fab`, `navigation-bar`, `rail`, `rail-item`, `segment`, `side-bar`, `side-item`,
  `switch-height`, `switch-width`, `tool`, `tool-width`, `tool-icon`, `tool-icon-large`, `ribbon-title`, `loose-title`.

## Glyphs moved from `ubox-ui-era`

At 100 % the bevels, the check box, the group, the field and a radio button of 12 are those of `ubox-ui-era`, pixel for
pixel in 3.11 and 9x. These glyphs are not: there they are half a pixel off the middle.
The bridge was searched before moving them. It gives the 3.11 scroll arrows (w311/29 T-20, kept as measured) and says
nothing about the others:

- the arrow of the drop button in 3.11 and 9x, and the scroll arrows of 9x: the arrow takes the parity of
  its button, so it may be 8 wide, or 5 deep, where it was 7 by 4;
- the minimize and maximize arrows of 3.11: 8 by 4 in their box of 18, on its middle; minimize was one pixel lower;
- the 9x caption glyphs, which are ours: maximize 10 by 8, close 8 by 8, minimize centred across.

**Kept off the middle:** the 10/11 caption glyph, 10 in a box of 45 by 29, because w11/01 §1.3 measured it so.

## 10/11: the common controls version 6

The theme is Win32, not WinUI (Eric, 2026-12-22). The probe ran on the Windows 11 host (26300, comctl32 6.16, 96 DPI),
with a version 6 manifest in an activation context, hidden windows and memory DCs; the popup menu was opened on a desktop
of its own that was never shown. Only the public interface was used, and only numbers were written down: no image was
saved, no theme file or resource was read. Shapes and glyphs are ours.

### Colours read on the host (host, public API; for Eric to confirm)

Flat fills and lines of `DrawThemeBackground` or of a control printed with `WM_PRINT`, and `GetSysColor`. The order is
rest, hot, held, off, when there is more than one.

| control | face | line |
|---|---|---|
| push button | `fdfdfd` `e0eef9` `cce4f7` `f9f9f9` | `d0d0d0` `0078d4` `005499` `e9e9e9`; default `0078d4`; at the foot `bababa`, `006bbe` |
| check box, radio, not set | `f3f3f3` `eaeaea` `e2e2e2` `f9f9f9` | `626262` `626262` `c3c3c3` `c3c3c3` |
| check box, radio, set | `005fb8` `196ebf` `327ec5` `c3c3c3`, mark white | the same |
| drop-down list that cannot be edited (`CP_READONLY`) | `fdfdfd`, hot `e5f1fb`, held `cce4f7`, off `fafafa` | `d2d2d2` and `bcbcbc` at the foot, hot `0078d4` and `006cbe`, held `005fb7`, off `eaeaea` |
| text box (`EDIT` part 6) | `ffffff`, off `f0f0f0` | sides `ececec`; at the foot `838383`, focus `0067c0` 2 thick, off `ededed` |
| combo box that can be edited | `ffffff`, off `f0f0f0` | `8d8d8d`, focus `0078d4`, off `c8c8c8` |
| drop button | none, `e5f1fb` `cce4f7` | none, `0078d4` `005fb7` |
| up-down | `fafafa`, off `f3f3f3` | `d2d2d2`, off `e5e5e5` |
| tool button | none, `e5f3ff` `cce8ff`; on `cce8ff` | none, `cce8ff` `99d1ff`; on `99d1ff` |
| row of an Explorer list or tree, day of a calendar | hot `e5f3ff`, chosen `cce8ff`, chosen without the focus `d9d9d9` | chosen `0078d4`, without the focus `949494`; today `0066cc` |
| column header | `ffffff` `d9ebf9` `bcdcf4` | on the right, `e5e5e5` |
| tab | `f3f3f3` `ededed`, current and panel `f9f9f9` | `e5e5e5` |
| popup menu | `f9f9f9`, item `95cdfb` (blended by the host) | `e5e5e5`, separator `d7d7d7` |
| tooltip | `f9f9f9`, text `575757` | `e5e5e5` |
| status bar | `f0f0f0` | on top and between parts, `d7d7d7` |
| group box | none | `dcdcdc` |
| progress bar | `e6e6e6`, done `0f7b0f` | `bcbcbc` |
| track bar | groove `e7eaea`; thumb `007ad9` `171717` `cccccc` `cccccc` | groove `d6d6d6` |
| scroll bar | `f0f0f0`, first line `ffffff`; thumb and arrows `858585`, arrow hot `666666`, off `a4a4a4` | none |
| off text | `6d6d6d`; menu `9f9f9f`, button `838383` | |
| link | `0066cc` (COLOR_HOTLIGHT) | |

`COLOR_*` 0 to 20 of the host are those of `ubox_ui_era::Palette::W10`; 21 is `696969` and 22 `e3e3e3`. When the app or the
caller changes the accent, the face, the window colour or the line, each of these is made again from it
(`src/classic/win32.rs`): towards the ink of its ground (black, or white on a dark one) or, for a wash of the accent,
towards the colour of the contents.

**Dark colours (ours).** `GetSysColor` has no dark table, so the theme has no dark version of its own. An app, or a caller,
that gives dark colours gets dark controls: the tones above are made again, the link and the error are lightened, and the
frame takes the dark colours of w11/01 §4.0 (`Frame10Style::dark`). `w10_follows_dark_colours` checks both ways.

A second probe (2026-12-22, written again, hidden windows and memory DCs) gave the same values for push button, check box,
radio, combo box, tool button, header, tab, row, track bar, scroll thumb, progress and status bar, and the same sizes at
96, 120, 144, 168 and 192 DPI. The table of `vis-layout` was read again: each L-7 measure is in it.

### Corners

From how much of the corner pixels the host paints at 96 DPI: push button 4, tool button 3, combo box, field and row 2,
menu item, header, group box, tab and progress bar square. Check box 3: the host is between 3 and 4. Menu, tooltip,
dialog, card and snackbar 4 (ours): uxtheme draws the menu square and the system rounds its window.

### Where this is not what the host draws

- **Text box:** drawn as the version 6 text box of a Windows 11 host, on 10 too (Eric, 2026-12-22): light sides and the
  line at the foot. The combo box that can be edited is `Common::Combo` and keeps its whole line, as on the host. What
  is ours:
  - the contents are plain `ffffff`: the part has `fefefe`, `fafafa` hot and `fbfbfb` off, but a printed text box fills
    its text area with `ffffff`, and `f0f0f0` when off;
  - the date field and the frame of a list take the line of the combo box (not measured);
  - the lines grow with the scale, as every line of this theme; on the host they keep the same pixels up to 192 DPI;
  - an error is a whole red line;
  - the buttons of a number and the scroll bar of a text area stop above the line at the foot.
- **Column header in use:** the host leaves out the line on its right; here it stays, as in every theme.
- **Row chosen and hot:** the host printed a black line; here the chosen row does not change under the pointer.
- **Scroll bar:** as on this host, a thumb 2 wide and no arrows at rest, and with the pointer over the bar (`State::NEAR`) 6
  wide and arrows. That 10 has the arrows at rest too is **prior knowledge**; the look is the one of 11. A hot arrow or a held thumb is `666666` (ours).
- **Track bar:** the thumb without a point (`TBS_BOTH`), so that it has the middle of its groove.
- **Drop-down list:** one that cannot be edited is a push button, as the host draws it, with its own two lines. It stays held
  while its list is open, and the dots of the focus are those of our buttons (ours).
- **Up-down held:** the host has the same look for held and off; held is that of the drop button.
- **Menu bar:** the ground of the window (COLOR_MENUBAR), not the white of uxtheme, because the bar may share a strip with
  the title. Its items are darker by 4 % (host) when hot and by 8 % when open (ours).
- **Mark of a tree:** a closed one is `696969`, darker than the `8b8b8b` of the host, which has less than 3:1 on a chosen row.
- **Tabs:** one line between two of them, as on the host. There it is the right one of the first; here it is the left one of the
  second, one pixel further, because a tab is told when the one before it is chosen, and not the one after it.

### What Win32 does not have (ours)

Switch: a box with a block that slides in it, with square corners in 3.11 and 9x (`docs/looks.md`). Chip and segment: a push button that stays held, neighbours with one line
between them. Floating button: a default push button. Text button: a tool button with the colour of a link. Card: the line
of a group box around the window colour, with the look of a row when hot or chosen. Side bar, rail and navigation bar: the
rows of a tree. Progress ring: the colours of the bar. Expander: a push button. Dialog and snackbar: the window colour, the
line of a group box and the shadow of a menu.

## Other scales

- A measure is converted once and rounded; each layer of a bevel is the whole part of the scale thick.
- Ticks, arrows, crosses and circles are made from parameters with the parity of their room (`uui_scene::fit`); in the
  smooth look the tick and the circles are drawn in 1/16 of a pixel around the exact middle.
- The box of a tree node takes the parity of the lines of its sign, not that of the row: the sign is always in the middle
  of the box, and the box within half a pixel of the middle of the row.
- The dots of the focus and of the scroll track grow to 2 and 4 pixels, what an 8 by 8 pattern can hold.

## Tokens

- The system table takes View, Text, TextDisabled, Selection, OnSelection and, in 9x and 10/11, Window (as the face). The
  accent, the line, the side bar and the error go straight to the parts that use them.
- The corner tokens and `uui.effect.smooth` act on 10/11 only: a bevel is square.
- 10/11 marks a selected row with a light blue and a line of the accent unless the app sets the selection colour.

## Our choices, to be reviewed

- **`Part` drawings are a port, not a call.** `ubox_ui_era::Theme` keeps the built-in palette for 3.11 and 9x, so it
  cannot honour the caller's table; its frame painters need a buffer of the whole window. Both are written again, with
  equality tests.
- **Colour table past 20:** 3DDKSHADOW black, 3DLIGHT `#dfdfdf` (9x, mockup `lt`) or the face, INFOTEXT = window text,
  INFOBK = window. No yellow tooltip.
- **The 10/11 frame** takes no colour from the system table, only whether the window is dark.
- **States `ubox-ui-era` does not have:** disabled check box, radio, button and drop button (face well, grey ink);
  9x embossed disabled text (mockup: highlight copy one pixel off).
- **Focus:** dots inside buttons, tabs, rows and headers, in the three looks. Check boxes and radios have none: the component
  puts `Part::FocusRect` around the label. `Part::PushButton` has none either: whoever draws the label draws the dots.
- **3.11 has no hover**, and 9x only on tool buttons. A text button on 3.11 is flat until hovered or pushed.
- **Combined drawings:** tooltip = window fill and a frame line; dialog and snackbar = the menu surface (3.11 dialog:
  the double line); card = window fill, in 9x with the etched line of a group box when filled (a raised
  edge is white on two sides and is lost on a white pane); expander header = push button without a mark; expander and
  task-pane bodies = a line; badge = accent fill, in 3.11 and 9x with a
  line in the colour on it, to show on a selected item; tree toggle = a 9 × 9 box with `+`/`−`; calendar
  today = highlight outline; busy progress = a quarter running; ring = a shadow circle with a highlight arc.
- **9x and 10/11 scroll bars:** with arrows; 9x bevel buttons over a checkered track (**prior knowledge,
  to be replaced**; the pattern is the one `uui-scene` names for the era themes).
- **Caption buttons:** the 3.11 box is 19 wide (the reference's 18 and the black line; only the first of the group
  draws it, as the reference shows none between two buttons). Close, help and the 9x system box do not exist in the
  sources: ours. 9x restore, help, and the 10/11 restore shape are ours (w11/01 does not give the shape).
- **Error colour:** the close-button red of the 10/11 frame and, in 3.11 and 9x, the dark red `#800000`: the other has
  about 3:1 on their grey, too little for the text of a button that destroys.
- **The lists of a drop-down** have no column for a check mark.
- The title of a column header has the weight of the body: no source gives it another.
- The headline and title sizes, the `Metric` answers for borders, and the 3.11 bold labels.
- **9x tool bar:** one line at the foot, because its 23 px hold a button of 22.

## Prior knowledge, to be replaced

- 9x palette (inherited from `ubox-ui-era`): host `GetSysColor` test and bridge request.
- The measures without a source that came through the mockup: in 3.11 `button` 24, `button-pad` 12, `button-min` 75,
  `icon-button` 24, `field` 22, `check` 13, `row` 18, `column-header` 18, `menu-pad` 3, `menu-lead` 20, `tool-bar` 30,
  `status-bar` 20 and `side-item` 20; in 9x `button-pad` 12, `menu-lead` 20, `menu-bar` 19 and `side-item` 20.
- Every other number taken from the mockup (first table), the 9x scroll bar and menu bar, the 9x title gradient, the checkered scroll track, the 3.11 "X" tick
  and the dotted focus rectangle.

## Right to left (2026-12-24)

Ticks and the `?` of the Help button are not turned over; all else is, bevels too (`docs/rtl.md` §5). Sources: a measure of `DrawFrameControl` and
`DrawEdge` on Windows 11, in a memory DC with `LAYOUT_RTL`, and Apple's Human Interface Guidelines, "Right to left". For 9x and 3.11 this stands
in for a measure not made.

## Decided on a mockup (2026-12-28)

The kinds of button but the standard one, the switch, the surface of the navigation and its chosen item are our own
design, decided with Eric for every theme together. No source of the original was looked at: these components do not exist
there. What each one is: `docs/looks.md`. The same goes, in 3.11 and 9x, for the chips, the segments, the cards, the boxes that open, and
the header and the rows of the data grid. The lists, with their headers and their selection, keep the look of the system.

## Ribbon and movable toolbars (2026-12-28)

The plan is `docs/ribbon.md` and the look `docs/mockups/ribbon.html`, both ours and approved by Eric. The relief of 3.11 and 9x
(bar, handle, tool held and on, separator, box, loose frames and their marks) was measured on the two captures tagged C-w97; the
mockup was compared with them pixel by pixel, and it gives the order of light and shade where the words of the plan leave it open
(the 9x frame: face and black outside, light and shade inside). Ours: the tool under the pointer, a bar at a side, the ribbon, the
gallery, the white line around a disabled box, everything of 10/11, and that the ribbon of 3.11 has a black first line, to go on with that of its tabs.

## Dark colours, and the look of 10 apart from 11 (2027-01-02)

- **`with_dark`:** none of these systems has such a table. `W311_DARK`, `W9X_DARK` and `W10_DARK` are ours, set by eye and checked by the contrast test in `tests/dark.rs`.
- **`square`:** the corners, the white title, and the grey buttons and text boxes with one line on the four sides are prior knowledge of how Windows 10 looks, not measured.
