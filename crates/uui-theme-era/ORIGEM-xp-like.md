# Origin — `uui-theme-era`, XP-like theme

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`).

Files: `src/xp_like.rs`, `src/xp_like/paint.rs`, `src/pixel.rs` (shapes and glyphs shared with the 7-like),
`tests/xp_like.rs`, `tests/scaled.rs`. 2026-12-21; dimensions 2026-12-22. No code of another project was read or copied;
no colour, shape or bitmap of the original. The only dependencies are our own crates.

Eric's directive of 2026-12-22: the dimensions are those of the original system, the drawing is ours
(`docs/tema-xp-like.md` §1).

## Sources

| what | source |
|---|---|
| palette (`XP_PALETTE`, 28 colours) | `docs/tema-xp-like.md` §3; the test reads the document |
| dimensions (`XpLike::own_size`, `XP_MEASURES`) | the table below; §4 and §5 of the same document for the ones that are ours |
| two modes | §2 |
| drawing of each control, frame, title buttons, menus, task pane | §5, §5.1, §5.2, §5.3 |
| title button glyphs, check marks, arrows | our glyphs of `docs/mockups/xp-like.html`, generated from a few parameters in `src/pixel.rs`, with the parity of their box |
| inactive close button border (`blue-700`) | the mockup |
| colour table indices (`COLOR_*`) | public `GetSysColor` contract |
| `Part::Edge`: raised 3DLIGHT/3DDKSHADOW outside, BTNHIGHLIGHT/BTNSHADOW inside; sunken BTNSHADOW/BTNHIGHLIGHT outside, 3DDKSHADOW/3DLIGHT inside; the bottom and right own the corners; only the sides drawn move the next layer and the face in | our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21; colours told apart by `GetSysColor`) |
| switch, kinds of button, surface of the navigation | our own design, decided with Eric on a mockup (2026-12-28): `docs/looks.md` |

## Dimensions of the original

The tag of each value is in the test `sizes_and_their_sources`. Bridge = `../universal-box/docs/plataformas/`.

| tag | source | what it gives |
|---|---|---|
| B-xp47 | bridge `xp/47-win32-windows-and-painting.md`, `xp/dados/expected/ubtu.txt` (`adjustwindowrect*`) | caption 26, sizing border 4, menu bar with its line |
| B-xp50 | bridge `xp/50-win32-gdi-devices-and-objects.md` | scroll bar 17, menu bar 19 + 1, Tahoma 11 with line 13, Trebuchet MS 13 bold with line 18 |
| B-combo | bridge `xp/60-user32-u32-combobox.md`, S17 | drop-down list 21, fixed border 3 |
| B-wp | bridge `xp/70-programs-wordpad.md` | drop-down list 21 |
| B-edit | bridge `xp/60-user32-u32-edit.md` | field: 2 of edge and 1 to the text |
| B-sb | bridge `xp/60-comctl32v6-comctl32v6-02.md` | status bar 23 |
| B-tb | bridge `xp/60-comctl32v6-comctl32v6-trackbar.md` | slider 11 x 22 in 24, groove 4 |
| B-tab | bridge `xp/60-comctl32v6-comctl32v6-tab.md` | tab 18 and 2 more when selected, padding 6 |
| B-tv | bridge `xp/60-comctl32v6-comctl32v6-treeview.md` | tree row 16, indent 19 |
| B-tool | bridge `xp/60-comctl32v6-comctl32v6-toolbar.md` | tool button 23 x 22, image 16 |
| B-ps | bridge `xp/61-propsheet.md` | button 75 x 23, 6 between two |
| B-date | bridge `xp/61-ctl-date.md` | calendar cell: text + 2, which is 23 x 15 with this font |
| L-99 | learn.microsoft.com/previous-versions/ms997619(v=msdn.10), "Layout" | button 50 x 14 units, spacing, group box, check box row, tool bar; 6 x 13 base |
| L-w32 | learn.microsoft.com/previous-versions/windows/desktop/bb226818(v=vs.85) | field 14 units |
| H5 | version 5 controls of the host (Windows 11, comctl32 5.82), measured without a window on 2026-12-22; in the seven items both have, equal to the XP measurements | check box 13, list row 17, column header 17 |

The collection, with the confidence of each value, was made on 2026-12-22 for all the era themes. Not used: sizes read in
WPF's file for this look (menu item, menu margin, column header minimum), because they describe the Luna look.

No allowed source, so ours: caption buttons as drawn, corner radii, the popup menu, padding of a button label, progress
bar height. They are in the draft of request 023 to the dirty side.

## Our choices, to be reviewed

No new colour was added: everything is a palette colour, except the hot close button, which is a mix of the red
gradient with `white` (48/255).

Dimensions with no source:

- the radio has the 13 of the check box and not the 12 of H5, which is half a pixel off its cell;
- button side padding 10, progress 16, menu item 22, separator 7, menu margin 3, column of marks 24, side bar 210,
  floating button 40, rail 68 wide with items of 48, navigation bar 48;
- segment and side-bar item as a button (23), chip as a drop-down list (21);
- fonts: small and the title of a column header as the body, title 14 bold, headline 20; Segoe UI after the original faces;
- the marks: tick about 7 wide and 3 thick, arrows about 4 long, dot 5, mixed square about 6.

Tokens: with `uui.color.accent` changed, the blues and the inactive title are mixes of it with white or black
(`XpLike::palette`; the steps are ours), and the system colours made of them change too, before the table of the
consumer. The other colour tokens win over that table. `uui.effect.shadow`, off on its own, gives a 3 px shadow to menus,
dialogs, tooltips, snackbars and raised cards.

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
| badge | `blue-600` pill with a white line around it, to show on a selected item, and white text |
| cards | white; border `blue-300` (filled), `blue-400` (elevated, no shadow), `cool-300` (outlined); selected `blue-600` 2 px |
| list row, side, rail and navigation item, calendar day | selection (`COLOR_HIGHLIGHT`); hot `blue-100`, pushed `blue-200`; today: 1 px `blue-500` |
| column header | button gradient; hot: combo button hot |
| side bar, task pane | task pane background |
| task pane header | the arrow in its circle is the icon of the component |
| expander header, body | task pane header with a 1 px `blue-300` edge; white with the same edge |
| tree toggle | combo arrow (right closed, down open) |
| tool, command, status and navigation bars | dialog face with a `cool-200` line |
| drop-down list | white with `blue-400`, square like a menu |
| spin buttons | the drop button, with a line between the two and an arrow one row shorter |
| option of a drop-down list | list row |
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

## Right to left (2026-12-24)

Ticks and the `?` of the Help button are not turned over; all else is, bevels too (`docs/rtl.md` §5). Sources: a measure of `DrawFrameControl` and
`DrawEdge` on Windows 11, in a memory DC with `LAYOUT_RTL`, and Apple's Human Interface Guidelines, "Right to left". That it holds for this theme is ours.

## Dark colours (2027-01-02)

`XP_DARK` is ours: the original has no dark colours.
