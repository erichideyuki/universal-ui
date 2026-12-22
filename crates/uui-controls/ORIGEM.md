# Origin of `uui-controls`

No code, value or drawing of another product. Every pixel comes from the theme, except the icons.

| what | source |
|---|---|
| component list, "one widget, behaviour only" | round plan (slice C1) |
| parts, states, sizes, colour roles | `uui-theme` contract |
| `icon.rs` | our own drawings, from `poc/janela/src/lite_icons.rs`, except the six of the next row |
| `icon.rs`: Plus, Left, UpDown, SideBar, Calendar, Warning | drawn in this round, not in that file: Plus is the two strokes of Close upright; Left is Right mirrored; UpDown is an up and a down arrow, one over the other; SideBar is a rectangle with a line; Calendar is a framed page with two rings; Warning is a triangle with a bar and a dot |
| `items.rs`: type-ahead, one letter moves on, a prefix ends after a pause | WAI-ARIA APG, "Listbox" and "Menu" patterns; the pause of 1000 ms is our choice (behaviour of `universal-material` `select`, read, not copied) |
| Button, IconButton, Fab: Enter and Space, role button, toggle button state | WAI-ARIA Authoring Practices, "Button" pattern |
| CheckBox: Space, mixed state | WAI-ARIA APG, "Checkbox" (tri-state) pattern |
| RadioGroup: one tab stop, arrows move and choose with wrap, Space | WAI-ARIA APG, "Radio Group" pattern |
| Switch: Space and Enter | WAI-ARIA APG, "Switch" pattern |
| Slider: arrows, Home, End, PageUp, PageDown | WAI-ARIA APG, "Slider" pattern |
| switch drawn as a check box when the theme has none | `docs/temas.md` section 3.1 |

## Our choices, to be reviewed

| choice | value |
|---|---|
| Space acts on key down (the tree has no key-up event) | |
| disabled label beside a box or switch takes `label` of `Part::CheckBox` / `RadioButton` (emboss); enabled, `ColorRole::Text` | |
| keyboard focus: `Part::FocusRect` around the label (`docs/tema-xp-like.md` and `docs/tema-7-like.md`, check box row), 3 px beside and 1 px above and below the text; around the box when there is no label; the box gets the state too | |
| a box, radio mark or switch is centred on the capitals of the label, taken as 7/10 of the font size | |
| indicator before the label; gap between them | `Size::Gap` |
| gap between icon and label | 3/4 of `Size::Gap` |
| space between radio items | `Size::Gap / 2` in a column, `2 * Size::Gap` in a row |
| ToolGroup padding; gap between its buttons by default | 2; 0 |
| natural length of slider and progress bar | 160 |
| default PageUp/PageDown of a slider | a tenth of the range |
| a press on the slider track jumps to that value | |
| switch slide, frame interval | 120 ms, 16 ms |
| busy phase | one step each 8 ms |
| progress ring side; ring without theme drawing | `Size::IconButton`; a bar |
| Badge: dot side, side padding, height | `Size::Gap`, `Size::Gap / 2` each side, small line |
| Divider thickness of the rectangle; length of a vertical one | `Size::MenuSeparator`; `Size::Button` |
| vertical divider told to the theme by the shape of the rectangle | |
| Avatar painted as a tonal icon button; initials of first and last word; side | `Size::IconButton` |

## Prior knowledge, to be replaced

None known.
