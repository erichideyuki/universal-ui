# uui-theme-material: origin

All code is new; no code was copied or ported. Nothing here is a bitmap, icon or font of another vendor.

## Sources (read on 2026-12-22)

| id | what | version | licence and use |
|---|---|---|---|
| DOC | the token tables that m3.material.io loads | 42.1.24, published 2026-12-04 | public documentation: names and values only |
| PAGE | the text of m3.material.io (components, density, states) | same site build | public documentation: rules and measures |
| WEB | `material-components/material-web` | commit `86a9ab8b` | Apache-2.0: how the ripple moves, the shadows |
| CMP | `androidx/androidx`, `compose/material3` | commit `3dba9d2e` | Apache-2.0: how the baseline menu and the list are laid out |
| NG | `angular/components`, `src/material/**/_m3-*.scss` | commit `f83e5703` | MIT: the steps of density of single components |
| MCU | `@material/material-color-utilities` | 0.3.0 | Apache-2.0: run once to compute palettes, not a dependency |
| OURS | `docs/scaffold.md`, `poc/material-desktop` | working tree | the title bar, the shapes of the last rows |
| UM | universal-material, our components | working tree | BSD-3-Clause, Google LLC: numbers only, no code ported |

## Tables and behaviour

| what | where | source |
|---|---|---|
| names and values of `md.sys.*` and `md.comp.*`, light and dark | `tokens.rs` | DOC; measures that are not tokens, PAGE |
| palette of the purple seed | `scheme.rs` | DOC, `md.ref.palette.*` |
| palettes of the other five seeds | `scheme.rs` | MCU, `SchemeTonalSpot` of the seed, contrast 0, at the tones the roles use |
| buttons and icon buttons: `small`, and `xsmall` from the second step of density on | `tokens.rs` | DOC, `md.comp.button.{small,xsmall}.*` and `md.comp.icon-button.{small,xsmall}.*`. Segmented buttons take the same two heights: our choice |
| density of the rest: 4 px of height a step, at most 3 steps, text and icons as they are | `tokens.rs` | PAGE; NG for the steps of single components. Row of a list: 56 is DOC, 40 and 36 are steps -2 and -3 of NG (`_m3-list.scss`) |
| menu: rows from edge to edge, square, 8 above and below, corner 4 | `tokens.rs`, `chrome.rs` | DOC and PAGE, the baseline menu (not the newer one with inset rows); CMP |
| layers of 8/10/10/16 %, disabled 10 % and 38 %, focus ring of 3 at 2 outside or 3 inside | `tokens.rs`, `draw.rs` | DOC |
| ripple: times, curve, sliding centre, least time shown | `ripple.rs` | WEB, `ripple/internal/ripple.ts` (450 ms of growth, 225 ms shown at least) and `_ripple.scss` (fades of 105 and 375 ms): the behaviour, written again with whole numbers |
| the two shadows of each level, 30 % and 15 % | `draw.rs` `LEVELS` | WEB, `elevation/internal`: offsets, blurs, spreads |
| navigation bar of 64 with a pill of 56 x 32 | `tokens.rs`, `chrome.rs`, `common.rs` | UM (style sheets) and DOC |
| scrim of 32 % | `common.rs` `SCRIM` | UM, its dialog |
| indicator of a tab (the label less 2 at each side, at least 24), ring of 2 and dot of half the diameter in a radio button, label 2 below the icon of a rail item | `common.rs` | OURS, the mockup |
| title bar 40 on `secondary-container`, round buttons of 32 in cells of 40, 8 from the edge, window corners of 12, contour of 1 | `lib.rs`, `chrome.rs`, `common.rs` | our choice, after a screenshot of a desktop Material window that Eric gave (2026-12-22): the arrangement was read from it, the numbers are ours |
| card of a pane: `surface-container-lowest`, no outline, over `surface-container` | `common.rs`, `tokens.rs` | our choice of roles; same screenshot |
| text of the title bar | `tokens.rs` | DOC, `title-small` |
| `COLOR_*` numbers | `lib.rs` `index` | public `GetSysColor` contract |
| bevel layers of `Part::Edge` | `chrome.rs` | our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21; colours told apart by `GetSysColor`): raised 3DLIGHT/3DDKSHADOW outside, BTNHIGHLIGHT/BTNSHADOW inside; sunken BTNSHADOW/BTNHIGHLIGHT outside, 3DDKSHADOW/3DLIGHT inside |

## Different from what Material publishes, on purpose

- The handle of a switch keeps its width when pressed (published: 28) and that of a slider at 4 (published: 2), and
  corners do not change under a press: a state never resizes a mark.
- A piece of the slider track shorter than its round end is that end cut straight, and so is the stop dot: a new value
  changes only what is beside the handle.
- Check box, radio button and switch show a press as a flat circle, without a ripple: the circle is larger than the
  part, and only the part is painted again while a press moves.
- A published text token that is a whole style (`md.comp.button.small.label-text`) is three here, one for each part a
  text has: `.size`, `.line-height` and `.weight`. The face is one for the whole theme.
- One focus ring colour and one layer rule for every component.
- Selected rows of lists, trees and tables are square: they share one part.
- Body text is `body-medium` (14), and there is no letter spacing: `TextStyle` has none.
- The shadow curve is our smooth step, not a Gaussian.

## Our choices, to be reviewed

- `md.density` and `md.ripple.*` are names of ours, and so is every `uui.*` entry of `tokens.rs`: Material has no
  token for them. Among their values: row of a tree 48, of a table 52, column header 56, menu bar 40, status bar 32,
  scroll bar 12, space before the text of a menu 36, side inset 12, side indent 24.
- Steps of the rows of a list: 48 at the first one (NG has 44), and 72/64/56/52 and 88/80/72/68 for two and three lines
  (NG has 64/60/56/52 and 88/84/80/76).
- The window is `surface` and what holds content (`uui.color.view`) `surface-container-lowest`, so that a menu, whose
  published face is `surface-container`, stands out from both.
- The colour roles no part of the theme draws (tertiary, error container, surface dim and bright, background,
  surface tint, the fixed ones) and level 0 are in the table for the app to read; to change them changes
  nothing of ours.
- Which scheme role fills each `COLOR_*` entry and each `ColorRole`.
- The label of a field is above it from the second step of density on.
- With shadows off, a raised surface has a line of `outline-variant`.
- Column header, tree toggle, expander, task pane, breadcrumb, navigation button, tool group, command bar, status bar,
  size grip and scroll bar: Material has none for the desktop; they combine the surfaces, lines and layers above.
- The track of a scroll bar is a see-through layer with the opacity of a hover, so that the highlight of a menu row shows
  up to the edge; with a `COLOR_SCROLLBAR` other than ours it is that colour, whole.
- Inactive title bar on `surface-container-high` with its text mixed towards it; every caption button, close too, shows the
  state layer of an icon button.
- Progress without a known end: a segment that travels; the arc of the ring grows and shrinks.
- The check, chevron and caption glyphs are our own polylines, drawn after the common shapes of those marks: **prior
  knowledge, to be replaced**.
