# Origin — uui-theme-era, the 7-like theme

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`). Code: `src/seven_like.rs`, tests:
> `tests/seven_like.rs`. 2026-12-21.

## Sources

| what | source |
|---|---|
| palette (`SEVEN_LIKE_PALETTE`) | `docs/tema-7-like.md` §3; the test reads the table from the document |
| default colour table, which system colour each part uses | §3 ("Cores do sistema") |
| glass levels, their alphas (0.66 / 0.58 / 0.80) | §2. The inactive alpha of level 1 is read as 0.80 (0.70 being the blurred one), as in `docs/mockups/7-like.html` |
| no-effect mode (`Glass::Plain`): flat frame and title buttons, one gradient instead of the gloss, 4 px bands, one-bit corners | §2 |
| measures (constants at the top of the module, `metric`, `caption`, `preferred`) | §4 |
| controls, tabs, scroll bar, progress, fields, menus | §5, §5.2 |
| frame, title, caption buttons as a loose group | §5.1, §4. The strip attached to the top is not implemented |
| navigation buttons, address field, bars, panes, view items, section | §5.3 |
| glyphs | our own pixel tables of `docs/mockups/7-like.html`; restore is the XP-like one (§5.1), the same table in `src/pixel.rs` |
| `COLOR_*` indices and `COLORREF` | public Windows SDK conventions |

No code, table or value of another project or product was consulted. Drawing only through `uui_scene::shape`.

## Parts the document does not describe: rows reused (no new colour)

| part | rows reused |
|---|---|
| switch | track: check box (off and marked); thumb: push button, round |
| slider | groove: progress trough; filled: marked check box; thumb: push button |
| circular progress | ring `nevoa-200` (separators), arc `verde-medio` |
| icon button standard, text button | command bar buttons; toggled: selected item |
| icon button filled / tonal / outlined | back button / selected item / push button |
| chip; segment | push button, chosen: selected item; push button joined like the title group, chosen: pushed |
| fab | default push button with the window radius |
| badge | close button red, full radius |
| card | dialog face or white with `nevoa-200`/`nevoa-300` borders, group box radius; hover and selection of view items; raised: a second border line at the foot, since the theme has no shadows |
| tooltip; dialog | menu popup with field radius; dialog face, `vidro-borda`, window radius |
| snackbar; status and navigation bar; tool bar | details bar; details bar; command bar |
| list row, calendar day | list box selection, view item hover; today: `ceu-600` outline |
| column header | push button gradient without box, separator lines |
| expander and task pane header and body | navigation pane: white, group title `ceu-700`, item hover, separator |
| tree toggle | chevrons of the navigation pane groups |
| `Part::Edge` | `nevoa-200`/`nevoa-500` outside, `branco`/`nevoa-300` inside; corners and sides as measured (`ORIGEM-xp-like.md`) |
| focus on a box, a row, a tab | the focus outline; on a check box and radio also the second line of a focused field, in `ceu-300` |
| field with `State::ERROR` | `vermelho-alto` border, `vermelho-brilho` second line |

## Our choices, to be reviewed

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
- Font sizes and weights the document does not give (strong 600, small 11, title 14, headline 18), line = size + 4.
- Sizes the document does not give: button padding 10 and minimum width 84, field padding 5, card padding 10 (from
  the mockup), fab 32, switch 28 x 14, slider thumb 11 x 20, tab padding 12, chip 22, column header 22, status bar
  22, rail 64 x 48, navigation bar 54, spacing 12, calendar day 24.
- `Size::Tab` is 25 (the selected tab); the others are drawn 3 px lower inside it.
- The tab strip draws the top line of the panel and the panel only its other three sides.
- Scrim: `nevoa-900` at alpha 64; without effect, a checker of `nevoa-500`.
- Text is smoothed in every level.

## Prior knowledge, to be replaced

Nothing beyond the public `COLOR_*` numbering and the common shape of these controls.
