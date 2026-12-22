# uui-theme-macos: origin

Our own drawing. No code, bitmap, font or icon from another project or vendor. The colours came through our mockup,
which names no source for them: they are listed as prior knowledge at the end. Where `docs/temas.md` itself says "from
memory, to be checked", the value is tagged so in `measures.rs`.

## Sources

| what | source |
|---|---|
| look of the parts (flat grey buttons, capsules, pop-up button with double chevrons, glass tool buttons, side bar to the edge without divider, grey side selection) | `docs/temas.md` §3.2 |
| traffic lights: size 14, step 23, face colours, place in the unified bar; separate bar 32, margin 9; window corner 16; contour | `docs/temas.md` §3.2 table (captures and published measurements) |
| frame: lights on the left, no icon, centred title, no line under the bar, unified by default | `docs/temas.md` §2.1 |
| lights centred in the unified row of at least 56 | `docs/scaffold.md` T1, T2 |
| palettes (`measures::LIGHT`, `DARK`) and accents | **prior knowledge via the mockup, to be replaced**: our `poc/temas-desktop/temas.js`, `THEMES.mac` |
| radii and most measures marked "(mockup)" | the same `THEMES.mac` |
| cards in the view colour | `docs/temas.md` §3.3 |
| `Part::Edge`: which side owns a corner, and that only the sides drawn move the next layer in | our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21; colours told apart by `GetSysColor`) |
| table of font faces | `docs/temas.md` §7 |
| numbering of the colour table | the public `COLOR_*` constants |
| shapes | `uui-scene::shape` |

Every value is in `src/measures.rs` with its tag.

**Open item P13** (`docs/workflows.md`): the values tagged `capture (P13)` were measured on captures of the original.
Whether they may stay is Eric's decision.

## Our choices, to be reviewed

- Exact arrangement of the traffic lights (Eric's decision), the grey lights of an inactive window
  or a disabled button, the colours returning under the pointer, and the glyphs (cross, bar, plus, two corners for
  restore, question mark for help).
- Horizontal margin 19 in the unified bar kept from the 52-point band, while the vertical centring follows the row.
- Window: the theme paints only the two top corners, because the client area is never painted; `bottom_radius` 16 tells
  the host to cut the bottom ones (the "canto da janela" row of `docs/temas.md` §3.2). A one-pixel contour as the whole border; the
  inner hairline of the dark scheme only along the top.
- Focus ring inside the rectangle (a light ring inside accented faces).
- Menu item: accent for hot and selected; a grey layer for an item that is only open (menu-bar title).
- Tabs: a pill for the selected one and no track (`TabStrip` paints nothing).
- Segmented control separators, chip fill at rest, expander, task pane, breadcrumb, calendar day, tree toggle,
  navigation and rail items, status, tool and command bands, scroll bar (thumb without arrows), size grip, edges and
  the busy progress (a moving segment and an arc).
- Shadows of menus, dialogs, tooltips and cards, softer than the mockup's numbers.
- Darker slider and progress track (`TRACK_SHADE`).
- Error colour: the red light reused, its rim in the light scheme (prior knowledge, below) and its face in the dark one.
- Every entry of `measures::size` marked `[our choice]`.

## Prior knowledge, to be replaced

- The accents `#007AFF` (light) and `#0A84FF` (dark).
- The neutral colours of both palettes, among them `#3A3A3C` and `#636366` of the dark one.
- The rims of the traffic lights: `#E0444E`, `#DFB320`, `#24AD4C`.

These are values of `THEMES.mac`, written without a source; the two accents and the two dark greys are recognisable as
the system colours of the original. To be replaced by a measurement through the public interface or by our own.

Besides them, the items the document marks "from memory" (field height, corner and focus ring; pop-up button arrows) are
the ones to check.
