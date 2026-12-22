# Origin — `uui-theme-era`, XP-like theme

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`).

Files: `src/xp_like.rs`, `src/xp_like/paint.rs`, `src/pixel.rs` (glyph tables shared with the other era themes), `tests/xp_like.rs`, 2026-12-21. No code of another project was read
or copied; no resource, value or bitmap of the original. The only dependencies are our own crates.

## Sources

| what | source |
|---|---|
| palette (`XP_PALETTE`, 28 colours) | `docs/tema-xp-like.md` §3; the test reads the document |
| measures (`XP_MEASURES`) | §4 and §5 of the same document |
| two modes | §2 |
| drawing of each control, frame, title buttons, menus, task pane | §5, §5.1, §5.2, §5.3 |
| title button glyphs, check marks, arrows, chevrons (pixel tables) | our tables in `docs/mockups/xp-like.html` |
| inactive close button border (`blue-700`) | the mockup |
| colour table indices (`COLOR_*`) | public `GetSysColor` contract |
| `Part::Edge`: raised 3DLIGHT/3DDKSHADOW outside, BTNHIGHLIGHT/BTNSHADOW inside; sunken BTNSHADOW/BTNHIGHLIGHT outside, 3DDKSHADOW/3DLIGHT inside; the bottom and right own the corners; only the sides drawn move the next layer and the face in | our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21; colours told apart by `GetSysColor`) |
| switch drawn as a check box | `docs/temas.md` §3.1 and §3.2 (old Windows column) |

## Our choices, to be reviewed

No new colour was added: everything is a palette colour, except the hot close button, which is a mix of the red
gradient with `white` (48/255).

Measures the document does not give (`XpLike::size` and `text`):

- from the mockup: button minimum width 84 and side padding 10, field 22, field padding 4, progress 16, row 18,
  menu item 22, menu lead 24, status bar 22, side bar 210, fonts of 12 (body) and 13 bold (caption);
- ours: icon 16, floating button 40, slider thumb 11 x 20 in a 22 area, tab padding 12, chip 22, column header 20,
  menu separator 7, tool bar 32, rail 68 wide with items of 48, navigation bar 48, card padding 10, gap 6, spacing
  12, calendar day 24, fonts of 11 (small), 14 bold (title), 20 (headline), line = size + 5, drop button 16 x 20.

Frame:

- the light line of the title is at the first row inside the dark outline, and the top border above the band takes
  the title's start colour (as in the mockup); `Part::Caption` paints only the gradient, so painting it again over
  `WindowBack` changes nothing;
- the sides and bottom use `blue-600`/`inactive-top` (§5.1); maximized (border 0) has no outline and square corners;
- title buttons centred in the title bar (`CaptionAlign::Top`: they stay at that height in a taller unified row); disabled title button: `cool-100`/`cool-200`, border
  `cool-400`, glyph `text-gray`; hot minimize: `blue-100`/`blue-200`.

Parts the document does not describe, and the rows they reuse:

| part | rows reused |
|---|---|
| filled, floating, filled icon button | default push button |
| tonal, outlined, elevated button | push button; selected: selected menu item |
| text and standard icon button | flat at rest; hot and pushed: button gradients with `blue-400`; on: selected menu item |
| check box, radio with keyboard focus | border `focus-orange` besides the `FocusRect` of the label |
| field in error | border `red-bottom` |
| slider | groove of the progress bar, filled `blue-600`; thumb of the scroll bar |
| progress ring and busy bar | `cool-200` ring, `green-bottom` arc; green block sliding |
| tabs and panel | the mockup: button gradient, current one white with 2 px `blue-500` on top, taller |
| segments | joined push buttons; selected `blue-200` with `blue-600` |
| chip | push button; checked: selected menu item |
| badge | `blue-600` pill, white text |
| cards | white; border `blue-300` (filled), `blue-400` (elevated, no shadow), `cool-300` (outlined); selected `blue-600` 2 px |
| list row, side, rail and navigation item, calendar day | selection (`COLOR_HIGHLIGHT`); hot `blue-100`, pushed `blue-200`; today: 1 px `blue-500` |
| column header | button gradient; hot: combo button hot |
| side bar, task pane | task pane background |
| expander header, body | task pane header with a 1 px `blue-300` edge; white with the same edge |
| tree toggle | combo arrow (right closed, down open) |
| tool, command, status and navigation bars | dialog face with a `cool-200` line |
| tooltip | `blue-50` (`COLOR_INFOBK`) with `cool-600` |
| dialog, snackbar | face / white with 1 px `blue-700` |
| tool group, segment track, tab strip, caption group, scrim | nothing (the theme uses no transparency) |
| generic bevel (`Part::Edge`) | 1 px layers from the `COLOR_3D*` entries |
| size grip | six 2 x 2 dots |

## Prior knowledge, to be replaced

- The order and meaning of the `COLOR_*` indices 0 to 30: the public contract, written from memory; to be recorded in
  `fontes-publicas.md` terms if a personality starts using this theme.

## Not done

- 8 bpp (solid middle colour) and the ordered dithering of 16 bpp (§2): the theme does not know the depth.
- Taskbar, Start and tray (§5.3): there is no such `Part`, and the UniversalBox has none (`AGENTS.md`).
