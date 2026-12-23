# Origin of `uui-inputs`

No code, value or drawing of another product. Every pixel comes from the theme, except the icons of `uui-controls`.

| what | source |
|---|---|
| component list, "one widget, behaviour only" | round plan (slice C3) |
| parts, states, sizes, colour roles, label place | `uui-theme` contract |
| SegmentedButton: single choice | WAI-ARIA Authoring Practices, "Radio Group" pattern |
| Select | WAI-ARIA APG, "Combobox" pattern, select-only example |
| ComboBox: arrows wrap, Alt+Down, Enter, Escape closes then clears | WAI-ARIA APG, "Combobox" pattern, list autocomplete |
| NumberField: arrows, Page keys, Home, End | WAI-ARIA APG, "Spinbutton" pattern |
| ChipField: Enter adds, Backspace at the start removes the last | behaviour of `universal-material` `chip-field` (read, not copied) |
| type-ahead with a 1000 ms pause, one letter moves on | behaviour of `universal-material` `select` (read, not copied) |
| editing keys (word jumps with Ctrl, Shift extends, Ctrl+A/C/X/V), double and triple click | common desktop editing; no source document |
| Chip: filter, removable, Delete and Backspace | `docs/temas.md` section 3.2 (filter chip as toggle); removal keys are our choice |

## Our choices, to be reviewed

| choice | value |
|---|---|
| natural width of a field | 200 |
| caret blink half period; steady without motion; caret width | 500 ms; 1 (a line) |
| label above: gap to the box | 2 |
| all the measures here | logical pixels, converted once with the scale |
| caret and selection are as high as the ascent and descent of the font; in a text area the selection reaches the next line | |
| `Select` is a `Common::Select`, with the states of a button where the theme draws one, and a field elsewhere; what can be typed in stays a field | |
| `Select`, `ComboBox` and `DateField` are as high as `Size::Select` | |
| drop button: as far from the border as the height the theme gives it leaves in `Size::Select`, from one line to 4 | |
| inside label: above the value, the two in the middle of the box (filled), or on the border with a notch 4 before and 4 after (outlined) | |
| password character; a password is never copied or cut | U+2022 |
| Meta with arrows goes to the ends; the caret moves by `char` | |
| SearchField: Enter emits `Click`; clear button only with text | |
| NumberField: hold repeat delay and interval; page | 400 ms, 60 ms; 10 |
| NumberField: spin buttons 3/4 of `Size::IconButtonWidth` wide, glyph 3/4 of `Size::Icon`; no wheel, so that a page scroll is not caught | |
| TextArea: the caret sent to the end of a wrapped line stays one character before it, because that position is also the start of the next line | |
| TextArea: 3 rows; wrap at spaces; the scroll bar's room is always kept | |
| Select: typing while closed chooses directly (the pattern opens the list) | |
| ComboBox: Up and Down go through the open list, which stays open, and come round at its ends | |
| NumberField: the buttons are `Common::SpinButton`, which the theme draws with its arrow, as it does the drop button; without a drawing of its own, an icon button and our arrow, which moves as the theme moves its content | |
| NumberField: the spin buttons are as far from the border as the drop button of a list | |
| NumberField: the two spin buttons are equal halves, and the middle of the box parts them for the pointer | |
| TextArea: a change paints only the lines that look different | |
| ComboBox: prefix match ignoring case, no inline completion; `restricted` puts the last exact match back or clears | |
| Chip: a chosen filter shows a check mark in the place of its icon; padding `Size::Gap`, inner gap half of it | |
| ChipField: Left at the start walks into the chips; smallest typing room | 60 |
| SegmentedButton: equal widths; with `multiple`, arrows move and Space toggles | |

## Prior knowledge, to be replaced

None known.
