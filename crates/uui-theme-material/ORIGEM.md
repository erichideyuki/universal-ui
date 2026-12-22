# uui-theme-material: origin

All code is new. `D:\Projects\universal-material` (BSD-3-Clause, Google LLC) was read for numbers only; no code was
ported. Nothing here comes from another vendor's theme, bitmap, icon or font.

## Tables and behaviour

| what | where | source |
|---|---|---|
| colour schemes (6 seeds, light and dark, 17 roles) | `scheme.rs` | our `poc/janela/src/lite_colors.rs`, the "Material colour calculation" (HCT) rows; checked by a test |
| dimensions and radii of the three flavours | `measures.rs`, fields of the mockup | `STYLES` of our `poc/material-desktop/index.html` (= `poc/janela/src/tokens.rs`); checked by a test |
| reference menu item of 40, reference menu padding 8, chosen option at 12 % primary | `measures.rs` | `poc/janela/src/theme_material.rs` (which takes them from universal-material) |
| reference popup on surface-container-low, others on surface; outline instead of shadow in Lite and Dense | `lib.rs`, `draw.rs` | mockup `drawPopup`, `shadow` |
| state layers 8 % hover, 16 % pushed, disabled 12 % container and 38 % content, scrim 32 % | `measures::layer` | mockup `button`, `frame`; universal-material dialog (scrim) |
| shadows: black 30 %, blur 3 x level, offset = level | `draw.rs` | mockup `shadow` |
| button variants, switch, check box, radio, chip, tabs, segments, fields, rail item, slider shapes | `common.rs`, `chrome.rs` | mockup `button`, `toggle`, `checkbox`, `radio`, `chip`, `field`, `searchBar`, `rail`, `compView` |
| handle 28 when held, progress height 4, dialog corner 28, navigation bar 64 (reference), pill of 56 x 32 of a rail or navigation item (reference) | `common.rs`, `measures.rs` | universal-material style sheets |
| title bar 30, caption buttons 46 wide, sizes of the scheme roles in the band | `measures.rs`, `lib.rs` | mockup `frame` |
| `COLOR_*` numbers | `lib.rs` `index` | public `GetSysColor` contract |
| bevel layers of `Part::Edge` | `chrome.rs` | our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21; colours told apart by `GetSysColor`): raised 3DLIGHT/3DDKSHADOW outside, BTNHIGHLIGHT/BTNSHADOW inside; sunken BTNSHADOW/BTNHIGHLIGHT outside, 3DDKSHADOW/3DLIGHT inside |
| caption buttons as tall as the row, up to 48 | `lib.rs` | `docs/scaffold.md` A9 and §6 |

## Our choices, to be reviewed

- Which scheme role fills each `COLOR_*` entry, and each `ColorRole`.
- Reference keeps the full corners of the Material tokens; `AGENTS.md` says buttons of the Material theme have a
  smaller radius than the full corner. Lite and Dense follow that (12 and 9).
- Numbers without a source: scroll bar 12/10/8, status bar 28/24/20, button minimum width 64/56/44, Dense title bar
  24 and caption button 36, Dense dialog corner 9, Lite dialog corner 12, Lite and Dense navigation bar 64/48, sizing border 4,
  slider thumb part 12 wide (bar of 4 or 6 inside it), `ToolBar` = button + 16, `Headline` = title + gap / 2, weight
  600 for strong text (from the mockup, which uses it for buttons), Roboto before Segoe UI in the reference.
- Focus ring: 2 px inside the rectangle (on a filled face, inset 2 in the on-colour). Material draws it outside.
- Check box and radio shrink by 3 px on each side when focused, to make room for the ring.
- Default push button that is not filled: 2 px primary outline.
- Field with error: 2 px line. Floating label inside for Reference and Lite, label above for Dense.
- Tooltip and snackbar invert the surface (`on-surface` behind `surface`): the schemes have no inverse roles.
- Elevated card and elevated button on surface-container-low.
- Inactive title bar on surface-container-low with its text mixed towards it; close button hot in the error colour.
- Column header, tree toggle, calendar day, expander, task pane, breadcrumb, navigation button, tool group, command
  bar, status bar, size grip, scroll bar: combinations of the surfaces, lines and layers above; the mockup has none.
- Disabled colours are mixed over `surface` even when the control sits on another surface.
- Progress without a known end: a segment of two fifths that travels; the ring's arc grows and shrinks.

## Prior knowledge, to be replaced

- The check, chevron and caption glyphs are our own polylines, drawn after the common shapes of those marks.
- The use of an inverse surface for tooltips and snackbars in Material 3 is memory, not a document read here.
