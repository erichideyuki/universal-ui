# uui-theme-macos: origin

Our own drawing. No code, bitmap, font or icon from another project or vendor. The colours came through our mockup,
which names no source for them: they are listed as prior knowledge at the end. Where `docs/temas.md` itself says "from
memory, to be checked", the value is tagged so in `measures.rs`.

## Sources

| what | source |
|---|---|
| look of the parts (flat grey buttons, capsules, pop-up button with double chevrons, glass tool buttons, side bar to the edge without divider, grey side selection) | `docs/temas.md` §3.2 |
| text styles: sizes, line heights and weights of `measures::font` | Apple, Human Interface Guidelines, Typography, table "macOS built-in text styles" (<https://developer.apple.com/design/human-interface-guidelines/typography>), read 2026-12-22: Body 13/16 and its emphasized semibold, Subheadline 11/14, Title 1 22/26 and Title 2 17/22 emphasized (bold) |
| semibold label of the current side-bar item, side-bar icons in the accent, two selection colours (with and without the focus) | Apple: WWDC26 session 289; Human Interface Guidelines, Sidebars; AppKit, `NSColor.unemphasizedSelectedContentBackgroundColor`; read 2026-12-22. Only the behaviour: the colours are ours |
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
| space before the title of a loose toolbar and after its button: 5, clear of the round corner | ours |
| a group that opens from its button, or beside a menu, is on the surface of a menu | ours |
| the groups of another tab of a ribbon fade one into the other | Apple, AppKit, `NSTabViewController.transitionOptions`, whose default has `crossfade`, and `NSViewController.TransitionOptions.crossfade`, read 2026-12-29. No time is given: that of the pill is ours |
| what moves, in `src/motion.rs`: brief feedback, nothing added to what happens all the time, nobody waits | Apple, Human Interface Guidelines, Motion (<https://developer.apple.com/design/human-interface-guidelines/motion>), read 2026-12-23. It gives no time and no curve; the pages Menus, Sheets, Popovers, Disclosure controls and Sidebars give none either, nor a blink of the chosen menu item |

Every value is in `src/measures.rs` with its tag. Apple publishes no height of a control, a row or a tool bar, no radius and
no inset; the bridge has none either. Those numbers are captures (P13) or our choice, as tagged, and never Apple's word.

**Open item P13** (`docs/workflows.md`): the values tagged `capture (P13)` were measured on captures of the original, or
derived from one (the 4 around a group of tool buttons: its capsule of 36 less the button of 28, by 2).
Whether they may stay is Eric's decision.

## Our choices, to be reviewed

- Movement: every time, curve and distance of `src/motion.rs`. A press, a menu and a row are there at once; what is let go fades (160 ms);
  hover 80; focus ring in 150, gone at once; marks 120, from 0.7 of their size; switch 200; the pill of tabs and segments 220; disclosure 200; a menu fades
  out in 150; a dialog comes down 24 pixels from the side of the title bar in 240 and goes in 160; side bar and message 250 and 200.

- Exact arrangement of the traffic lights (Eric's decision), the grey lights of an inactive window
  or a disabled button, the colours returning under the pointer, and the glyphs (cross, bar, plus, two corners for
  restore, question mark for help).
- Horizontal margin 19 in the unified bar kept from the 52-point band, while the vertical centring follows the row.
- Window: the contour goes round the four corners, and nothing else of the client area is painted; `bottom_radius` 16 tells
  the host to cut the contents at the bottom ones (the "canto da janela" row of `docs/temas.md` §3.2). A one-pixel contour as the whole border; the
  inner hairline of the dark scheme only along the top.
- Focus ring outside the controls, so that it covers nothing of them, and inside what fills a list, a bar or a group from
  side to side: rows, items, tabs, segments, menu items, headers, days (a light ring inside accented faces).
- The accent as text (`uui.color.link`, the current day): moved towards the text colour until it has 4.5 to 1 on the
  window; the accents alone have about 3.7 (light) and 3.9 (dark).
- Menu item: accent for hot and selected; a grey layer for an item that is only open (menu-bar title).
- Tabs: a pill for the selected one and no track (`TabStrip` paints nothing).
- Segmented control separators, chip fill at rest, expander, task pane, breadcrumb, calendar day, tree toggle,
  navigation and rail items, status, tool and command bands, scroll bar (thumb without arrows), size grip, edges and
  the busy progress (the lines and the arc of `uui_theme::busy_lines` and `busy_ring`, from Flutter).
- Shadows of menus, dialogs, tooltips and cards, softer than the mockup's numbers.
- Darker slider and progress track (`TRACK_SHADE`).
- Error colour: the red light reused, its rim in the light scheme (prior knowledge, below) and its face in the dark one.
- Every entry of `measures::size` and `measures::corner` marked `[our choice]`. Among them the side bar and list measures:
  rows of 28 (the 32 of `docs/temas.md` came from a capture), 26, 48 and 62; insets of 8, so that with a gap of 8 the text
  starts at 16, where the contents of the bars start; indent 16; radius 8 for both selections; 8 between
  groups of tool buttons.
- Light window grey `#F5F5F5` and card `#FAFAFB`: apart enough from the side bar and from the view to read as surfaces.
- A selected row without the focus, and one that is disabled, has the grey of the side bar selection.
- The bottom line of the glass, darker, in place of a shadow outside it.
- A tool bar paints nothing: what is behind shows.

## Prior knowledge, to be replaced

- The accents `#007AFF` (light) and `#0A84FF` (dark).
- The neutral colours of both palettes, among them `#3A3A3C` and `#636366` of the dark one.
- The cubic that stands for the sRGB curve in `luminance` (0.013, 0.682, 0.305): a known approximation. The rest is the
  published contrast ratio of WCAG 2.1; `the_accent_reads_as_text` checks the result against the exact curve.
- That the three window buttons light up together under the pointer (`CaptionShape::group_hover`).
- The rims of the traffic lights: `#E0444E`, `#DFB320`, `#24AD4C`.

These are values of `THEMES.mac`, written without a source; the two accents and the two dark greys are recognisable as
the system colours of the original. To be replaced by a measurement through the public interface or by our own.

Besides them, the items the document marks "from memory" (field height, corner and focus ring; pop-up button arrows) are
the ones to check.

## Right to left (2026-12-24)

Ticks and the `?` of the Help button are not turned over; all else is, bevels too (`docs/rtl.md` §5). Sources: a measure of `DrawFrameControl` and
`DrawEdge` on Windows 11, in a memory DC with `LAYOUT_RTL`, and Apple's Human Interface Guidelines, "Right to left". On real macOS it was not measured.

## Cost of the soft shadow (2026-12-25)

Ours: straight above and below a surface its shadow does not change along a row, so the row is one `Target::veil` and not masks of one level. The same pixels.
