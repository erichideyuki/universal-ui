# Origin — `uui-theme-era`, the classic looks (`Classic::w311`, `w9x`, `w10`)

> Licence: MPL-2.0. No code, table, bitmap, icon or font of another project.

Code: `src/classic.rs` and `src/classic/`. Tests: `tests/classic.rs`; the images `tests/reference/classic-*.png` lock our
own drawing and are not captures of any system.

"w11/01" is `docs/plataformas/w11/01-moldura-de-janela.md` of the `universal-box`, commit `7914b14a`, on the branch
`origin/personalidade-linux`; it is not on that repository's `main` yet.

## Where each table and drawing came from

| what | source |
|---|---|
| colour tables, indices 0 to 20 | `ubox_ui_era::Palette::{W311, W9X, W10}` (their own origin in `../ubox-ui-era/ORIGEM.md`: w311 T-07 for 3.11, prior knowledge for 9x and 10/11) |
| push button, check box, radio, group, field frame, drop button | `ubox-ui-era` `src/visual.rs`, written again over `Target`; compared pixel for pixel in `control_families_match_ubox_ui_era` |
| 3.11 ring, notches, title band, system-menu box, minimize and maximize | `ubox-ui-era` `src/frame311.rs`, compared in `w311_frame_matches_ubox_ui_era` |
| 10/11 border, corner radius, title bar, glyphs, state colours | `ubox-ui-era` `src/frame10.rs` (bridge w11/01, 96 DPI); colours taken from `Frame10Colors`, geometry written again; compared in `w10_frame_matches_bridge_w11_01` |
| 3.11 scroll bar (17 px, shared black line, arrows with stem, pressed arrow, thumb, `COLOR_SCROLLBAR` track, inverted while pressed, white with embossed grey glyph when disabled) | bridge `w311/29-barras-de-rolagem.md`, T-16, T-20, T-21 |
| 9x `Part::Edge` | our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21; colours told apart by `GetSysColor`); table in `ORIGEM-xp-like.md` |
| 10/11 caption buttons as tall as the row, up to 48, glyph and stroke in proportion | `docs/scaffold.md` A9; from the 45 x 29 box of w11/01, which gives 74 of width at 48 (A9 says 69) |
| error colour, all eras | the close red of w11/01 §4.0 (`ubox_ui_era::CLOSE_HOVER`) |
| measures (`MEASURES` in `classic.rs`) | **prior knowledge via the mockup, to be replaced**: `poc/temas-desktop/temas.js`, `m` and `btnMin`/`btnPad` of `CLASSIC`, `THEMES.w311` and `THEMES.w11`; 3.11 scroll bar 17 and menu bar from w311; see "our choices" for the columns the mockup does not have |
| fonts (faces and sizes) | **prior knowledge via the mockup, to be replaced** (`font` of the same themes); 10/11 caption 12 px regular from w11/01 §1.1 |
| 9x frame: 4 px raised border, 18 px band, navy to `#1084d0`, 16 × 14 buttons, 2 px before close | **prior knowledge via the mockup, to be replaced** (`CLASSIC.frameBegin`, `titleBar`, `capSize`, `capBtn`, `pal`). The button size waits for bridge request 021 |
| 3.11 tool bar, tabs, menu shadow, dialog double line, black-framed cards | the mockup (`THEMES.w311`), `docs/temas.md` §3.3 |
| tabs, tool buttons, progress blocks, slider, status bar, tool bar, divider, group of 9x | the mockup (`CLASSIC`) |
| 10/11 switch, tab underline, selection mark of rows, slider disc, progress line | the mockup (`THEMES.w11`), in palette colours |
| check mark of menus, etched separator, highlight of menu items | `poc/janela/src/theme_classic.rs` (declared there as prior knowledge) |

## Our choices, to be reviewed

- **`Part` drawings are a port, not a call.** `ubox_ui_era::Theme` keeps the built-in palette for 3.11 and 9x, so it
  cannot honour the caller's table; its frame painters need a buffer of the whole window. Both are written again, with
  equality tests.
- **Colour table past 20:** 3DDKSHADOW black, 3DLIGHT `#dfdfdf` (9x, mockup `lt`) or the face, INFOTEXT = window text,
  INFOBK = window. No yellow tooltip.
- **Derived colours of the flat look:** hover, pressed, selection and scroll track are mixes of face and shadow. The
  10/11 frame ignores the system table (its colours are not system colours).
- **States `ubox-ui-era` does not have:** disabled check box, radio, button and drop button (face well, grey ink);
  10/11 hover; 9x embossed disabled text (mockup: highlight copy one pixel off).
- **Focus:** dots inside buttons, tabs, rows and headers (3.11, 9x); a highlight line on 10/11, also inside a push
  button, whose highlight border already means default. Check boxes and radios
  have none: the component puts `Part::FocusRect` around the label. `Part::PushButton` stays as `ubox-ui-era`.
- **3.11 has no hover**, and 9x only on tool buttons. A text button on 3.11 is flat until hovered or pushed.
- **Combined drawings:** tooltip = window fill and a frame line; dialog and snackbar = the menu surface (3.11 dialog:
  the double line); card = window fill with the thin relief; expander header = push button without a mark; expander and
  task-pane bodies = a line; badge = highlight fill; tree toggle = a 9 × 9 box with `+`/`−` (10/11: a triangle); calendar
  today = highlight outline; busy progress = a quarter running; ring = a shadow circle with a highlight arc.
- **9x and 10/11 scroll bars:** 16 and 17 px with arrows; 9x bevel buttons over a checkered track (**prior knowledge,
  to be replaced**; the pattern is the one `uui-scene` names for the era themes); 10/11 flat.
- **Caption buttons:** the 3.11 box is 19 wide (the reference's 18 and the black line; only the first of the group
  draws it, as the reference shows none between two buttons). Close, help and the 9x system box do not exist in the
  sources: ours. 9x restore, help, and the 10/11 restore shape are ours (w11/01 does not give the shape).
- **Measures with no column in the mockup** (icon, FAB, switch, slider, progress, tab, segment, chip, column header,
  menu item, menu lead, rail, side bar, navigation bar, card padding, gap, spacing, calendar day), the headline and
  title sizes, the `Metric` answers for borders, and the 3.11 bold labels.

## Prior knowledge, to be replaced

- 9x and 10/11 palettes (inherited from `ubox-ui-era`): host `GetSysColor` test and bridge request.
- Every number taken from the mockup (table above), the 9x title gradient, the checkered scroll track, the 3.11 "X" tick
  and the dotted focus rectangle.
