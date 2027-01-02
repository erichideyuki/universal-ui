# Origin — uui-theme-era, the 7-like theme

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`). Code: `src/seven_like.rs`,
> `src/seven_like/paint.rs`, `src/pixel.rs`; tests: `tests/seven_like.rs`, `tests/scaled.rs`. 2026-12-21; dimensions
> 2026-12-22.

Eric's directive of 2026-12-22: the dimensions are those of the original system, the drawing is ours
(`docs/tema-7-like.md` §1).

## Sources

| what | source |
|---|---|
| palette (`SEVEN_LIKE_PALETTE`) | `docs/tema-7-like.md` §3; the test reads the table from the document |
| default colour table, which system colour each part uses | §3 ("Cores do sistema") |
| glass levels, their alphas (0.66 / 0.58 / 0.80) | §2. The inactive alpha of level 1 is read as 0.80 (0.70 being the blurred one), as in `docs/mockups/7-like.html` |
| no-effect mode (`Glass::Plain`): flat frame and title buttons, one gradient instead of the gloss, 4 px bands, one-bit corners | §2 |
| dimensions (`own_size`, `metric`, `caption`, `preferred`) | the table below; §4 for the ones that are ours |
| controls, tabs, scroll bar, progress, fields, menus | §5, §5.2 |
| frame, title, caption buttons as a loose group | §5.1, §4. The strip attached to the top is not implemented |
| navigation buttons, address field, bars, panes, view items, section | §5.3 |
| glyphs | our glyphs of `docs/mockups/7-like.html`, generated from a few parameters in `src/pixel.rs`, with the parity of their box |
| `COLOR_*` indices and `COLORREF` | public Windows SDK conventions |

No code of another project was copied. Drawing only through `uui_scene::shape`.

## Dimensions of the original

The tag of each value is in the test `sizes_and_their_sources`.

| tag | source | what it gives |
|---|---|---|
| L-7 | learn.microsoft.com/windows/win32/uxguide/vis-layout, the guide for this version | button 75 x 23, field 23, progress 15, slider area 24, check box row 17, spacing 7 and 11, group box 9, 5 to a label |
| L-7f | learn.microsoft.com/windows/win32/uxguide/vis-fonts | Segoe UI 9 pt (12 px), the caption too; main instruction 12 pt (16 px) |
| L-icons | learn.microsoft.com/windows/win32/uxguide/vis-icons | small icon 16 |
| H6 | version 6 controls of the host (Windows 11 26300, comctl32 6.16), measured without a window on 2026-12-22 | drop-down list 23, tool button 23 x 22, field padding 6, tab 20 and 2 more, padding 6, rows 19 and 18, status bar 23, scroll bar 17, menu bar 19 + 1, line height 15 |
| WPF | github.com/dotnet/wpf, commit `6bdc37ec`, MIT, `PresentationFramework.Aero` (`Aero.NormalColor.xaml`, `BulletChrome.cs`): sizes only, no colour, brush, shape or code | check box 13, slider thumb 11 x 22, groove 4, tab padding 6, menu item 22 |

H6 is a later system: its layout looks unchanged, but nothing here was measured on the original one. Rows, menu bar and
menu item have low confidence.

No allowed source, so ours: the whole frame, the popup menu beyond the item height, the column header, padding of a
button label. They are in the draft of request 023 to the dirty side.

## Parts the document does not describe: rows reused (no new colour)

| part | rows reused |
|---|---|
| switch | track: check box (off and marked); thumb: push button, round |
| slider | groove: progress trough; filled: marked check box; thumb: push button |
| circular progress | ring `nevoa-200` (separators), arc `verde-medio` |
| icon button standard, text button | command bar buttons; toggled: selected item |
| icon button filled / tonal / outlined | back button / selected item / push button |
| chip; segment | push button, chosen: `ceu-100` with a `ceu-300` border; push button joined like the title group, chosen: pushed |
| fab | default push button with the window radius |
| badge | close button red, full radius |
| card | dialog face or white with `nevoa-200`/`nevoa-300` borders, group box radius; hover and selection of view items; raised: a second border line at the foot, since the theme has no shadows |
| tooltip; dialog | menu popup with field radius; dialog face, `vidro-borda`, window radius |
| snackbar; status and navigation bar; tool bar | details bar; details bar; command bar |
| list row, tree row, calendar day | the selected and hot items of the navigation pane (§5.3), as every item one can choose; today: `ceu-600` outline |
| spin buttons | the drop button, with a line between the two and an arrow one row shorter |
| option of a drop-down list | list row |
| column header | push button gradient without box, separator lines |
| expander and task pane header and body | navigation pane: white, group title `ceu-700`, item hover, separator |
| tree toggle | chevrons of the navigation pane groups; on a selected item, in the colour of its label |
| `Part::Edge` | `nevoa-200`/`nevoa-500` outside, `branco`/`nevoa-300` inside; corners and sides as measured (`ORIGEM-xp-like.md`) |
| focus on a box, a row, a tab | the focus outline; on a check box and radio also the second line of a focused field, in `ceu-300` |
| field with `State::ERROR` | `vermelho-alto` border, `vermelho-brilho` second line |

## Our choices, to be reviewed

- One pale selection for the items of lists, trees, panes, calendars and cards, deeper in the list the keyboard is on, and
  a hover clearly lighter than both. The solid `COLOR_HIGHLIGHT` is for selected text only; an app that sets
  `uui.color.selection` gets that colour, solid, with `uui.color.on-selection` on it.
- System colours in the frame: `ACTIVECAPTION` ends the shine, `GRADIENTACTIVECAPTION` is the foot; inactive, the
  shine is `INACTIVECAPTION` and `GRADIENTINACTIVECAPTION` the foot. The other stops are fixed.
- Colour table entries the document does not list (scroll bar, menu, borders, info, and so on).
- The frame lines stay opaque on the glass levels.
- Caption `margin` of -1: it puts the last button on the client line, 5 px from the outer edge (§4). Centred in the
  title band.
- A default button keeps its `ceu-600` border under the pointer. A pushed marked box takes the pushed face with a
  `ceu-800` mark. The title buttons of an inactive window light up like the active ones under the pointer.
- States §5.3 does not give. Back button (and filled icon button): hot gloss `ceu-300`, `ceu-300` | `ceu-500`,
  `ceu-600`; pushed gloss `ceu-400`, `ceu-500` | `ceu-700`, `ceu-800`; without effect, flat `ceu-600`, hot `ceu-500`,
  pushed `ceu-700`. Address segment pushed or open: `ceu-200` with a `ceu-400` border.
- Menu labels start 6 px after the line of the icon column.
- Font sizes and weights with no source: strong 600, small 11, headline 18; the title
  of a column header as the body.
- Sizes with no source: button padding 10, fab 32, switch 26 x 13 (two check boxes), column header 22, side-bar item 22,
  tool bar 32, rail 64 x 48, navigation bar 54, side bar 200, calendar day 24, menu separator 7 and margin 2; segment and
  chip as a button and a drop-down list. The radio has the 13 of the check box and not the 12 of WPF, which is half a
  pixel off its cell.
- Marks: tick about 7 wide and 3 thick, arrows about 4 long, dot 5, mixed bar about 8 x 3.
- `Size::Tab` is the selected tab; the others are drawn 2 px lower inside it.
- Tokens: with `uui.color.accent` changed, the sky blues are mixes of it with white or black (`SevenLike::palette`; the
  steps are ours), and the system colours made of them change too, before the table of the consumer; the glass does not.
  The other colour tokens win over that table. `uui.effect.shadow`, off on its own, gives a 3 px shadow to menus, dialogs,
  tooltips, snackbars and raised cards.
- The tab strip draws the top line of the panel and the panel only its other three sides.
- Scrim: `nevoa-900` at alpha 64; without effect, a checker of `nevoa-500`.
- Text is smoothed in every level; `uui.effect.smooth` is about corners and round marks.

## Prior knowledge, to be replaced

Nothing beyond the public `COLOR_*` numbering and the common shape of these controls.

## Right to left (2026-12-24)

Ticks and the `?` of the Help button are not turned over; all else is, bevels too (`docs/rtl.md` §5). Sources: a measure of `DrawFrameControl` and
`DrawEdge` on Windows 11, in a memory DC with `LAYOUT_RTL`, and Apple's Human Interface Guidelines, "Right to left". That it holds for this theme is ours.

## Decided on a mockup (2026-12-28)

The kinds of button but the standard one, the switch, the surface of the navigation and its chosen item are our own
design, decided with Eric for every theme together. No source of the original was looked at: these components do not exist
there. What each one is: `docs/looks.md`.

## Dark colours (2027-01-02)

`DARK` is ours: the original has no dark colours.
