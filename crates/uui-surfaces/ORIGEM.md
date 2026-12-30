# Origin of `uui-surfaces`

No code, value or drawing of another product. Every pixel comes from the theme, except the expand mark, an icon of
`uui-controls`.

| what | source |
|---|---|
| component list | round plan (slice C1) |
| parts, states, sizes | `uui-theme` contract |
| Expander: header as a button with expanded state, Enter and Space | WAI-ARIA Authoring Practices, "Disclosure" and "Accordion" patterns |
| one panel open at a time (`close_others`) | WAI-ARIA APG, "Accordion" pattern (single-expansion variant) |
| the body of an expander is told after its header | WAI-ARIA APG, "Disclosure" pattern |
| clickable card: role button, Enter and Space | WAI-ARIA APG, "Button" pattern |
| `Canvas` (2026-12-29): the app draws, and says where it changed | ours, over `uui-paint`; role image of WAI-ARIA |

## Our choices, to be reviewed

| choice | value |
|---|---|
| card, group box and expander lay their children in a column | pad `Size::CardPad`, gap `Size::Gap` |
| group box title on the top line, the frame clipped around it, unless `Style::group_title` puts it above; in the colour the theme gives the label of `Part::GroupBox` | 2 px on each side of the title; the line of the frame in the middle of the title |
| title above the frame: half a `Size::Gap` under it, `Size::CardPad` on top of the contents | |
| cards, group boxes and the body of an expander tell their children that they stand on a card | |
| a group box without a title is not told, only what it holds | |
| expander header height | `Size::ExpanderHeader` (`Size::SideItem` without a value of its own), at least the strong line |
| colour of the expand mark | `Style::expander_icon`, or that of the title |
| expand mark at the end of the header: chevron down closed, up open | |
| the width of an expander does not change when it opens | |
| focus that Tab would give to a hidden child opens the panel | |
| no header-to-header arrow keys (optional in the accordion pattern) | |
- Movement (2026-12-23): the body is laid out whole and uncovered from the top. While it closes it takes no pointer and no focus and is not told. Ours.
- What is painted below the title of a group is its frame alone, without the measures of the title (2026-12-25), unless the group has no room for a title. Ours.

## Prior knowledge, to be replaced

None known.
