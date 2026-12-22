# Origin of `uui-surfaces`

No code, value or drawing of another product. Every pixel comes from the theme, except the expand mark, an icon of
`uui-controls`.

| what | source |
|---|---|
| component list | round plan (slice C1) |
| parts, states, sizes | `uui-theme` contract |
| Expander: header as a button with expanded state, Enter and Space | WAI-ARIA Authoring Practices, "Disclosure" and "Accordion" patterns |
| one panel open at a time (`close_others`) | WAI-ARIA APG, "Accordion" pattern (single-expansion variant) |
| clickable card: role button, Enter and Space | WAI-ARIA APG, "Button" pattern |

## Our choices, to be reviewed

| choice | value |
|---|---|
| card, group box and expander lay their children in a column | pad `Size::CardPad`, gap `Size::Gap` |
| group box title on the top line, the frame clipped around it, in every theme; in the colour the theme gives the label of `Part::GroupBox` | 2 px on each side of the title |
| expander header height | `Size::SideItem`, at least the strong line |
| expand mark at the end of the header: chevron down closed, up open | |
| the width of an expander does not change when it opens | |
| focus that Tab would give to a hidden child opens the panel | |
| no header-to-header arrow keys (optional in the accordion pattern) | |

## Prior knowledge, to be replaced

None known.
