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
| name, description, invalid, required, read only, placeholder told apart | WAI-ARIA 1.2, `aria-describedby`, `aria-invalid`, `aria-required`, `aria-readonly`, `aria-placeholder` (https://www.w3.org/TR/wai-aria-1.2/#state_prop_def) |
| ComboBox: the focus stays in the field, the active option is in its list | WAI-ARIA APG, "Combobox" pattern (https://www.w3.org/WAI/ARIA/apg/patterns/combobox/) |
| ChipField: Enter adds | behaviour of `universal-material` `chip-field` (read, not copied) |
| ChipField: Backspace goes to the last chip, and only there it removes; held, it goes on; the arrows go from chip to chip and back to the text; the ring only after a key | Eric, 2026-12-28 |
| The mark of a chip is a target of its own, with its focus, its states and its name | page of Material, `components/chips/{specs,accessibility}` ("Multi-action component", "Input chip remove action"), read on 2026-12-28; Tab and Shift+Tab between a chip and its mark: Eric, 2026-12-28; the arrows between the two in a chip alone are our choice |
| type-ahead with a 1000 ms pause, one letter moves on | behaviour of `universal-material` `select` (read, not copied) |
| editing keys (word jumps with Ctrl, Shift extends, Ctrl+A/C/X/V), double and triple click | common desktop editing; no source document |
| the direction of a text, its order, what an arrow crosses and what a word is | `uui-bidi` and `docs/rtl.md` §3 and §4 |
| Chip: filter, removable, Delete and Backspace | `docs/temas.md` section 3.2 (filter chip as toggle); removal keys are our choice |
| TextArea: its lines are its own height, and it takes the room when asked (`Ui::set_grow`, `TextArea::fill`) | Eric, 2026-12-30, after how others do it: published pages of WinUI (alignment, text box), Slint (positioning and layouts, `TextEdit`) and Flutter (`TextField.expands`, `maxLines`); GPUI `crates/gpui/examples/input.rs` and GPUI Kit 1f2938c2 `crates/base/src/input/base/{element,mode}.rs` and `crates/component/src/input/textarea.rs`, both Apache-2.0, read and not ported |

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
| Meta with arrows goes to the ends; the caret moves by `char`, but in Hebrew and Arabic by a letter with its marks (`uui_core::unit`) | |
| SearchField: Enter emits `Click`; clear button only with text | |
| NumberField: hold repeat delay and interval; page | 400 ms, 60 ms; 10 |
| NumberField: spin buttons 3/4 of `Size::IconButtonWidth` wide, glyph 3/4 of `Size::Icon`; no wheel, so that a page scroll is not caught | |
| TextArea: the caret sent to the end of a wrapped line stays one character before it, because that position is also the start of the next line | |
| TextArea: 3 rows; wrap at spaces; the scroll bar's room is always kept | |
| Select: typing while closed chooses directly (the pattern opens the list) | |
| ComboBox: Up and Down go through the open list, which stays open, and come round at its ends | |
| NumberField: the buttons are `Common::SpinButton`, which the theme draws with its arrow, as it does the drop button; without a drawing of its own, an icon button and our arrow, which moves as the theme moves its content | |
| NumberField with decimals or a unit (2026-12-30): a step goes to the next multiple of it, asked for as in office suites; the decimals are always all shown; `.` and `,` are both read as the separator; a new number is selected whole, to be typed over; it is told by its words only, without a range, which has no unit; without a number it steps from 0 or the nearest limit | |
| NumberField: the spin buttons are as far from the border as the drop button of a list | |
| NumberField: the two spin buttons are equal halves, and the middle of the box parts them for the pointer | |
| TextArea: a change paints only the lines that look different | |
| ComboBox: prefix match ignoring case, no inline completion; `restricted` puts the last exact match back or clears | |
| without a label the placeholder is the name, and is not told as a placeholder | |
| NumberField: the value told is the text typed, for the caret to be followed; the number taken is in the range | |
| NumberField: an empty text put in place of the selection deletes it, as a browser does; other text that is not a number is refused | |
| a button at the end of a TextField answers Alt+Down too, the key that opens the calendar of a DateField | |
| ChipField: a chip activated by assistive technology becomes the current one; the button after it removes it | |
| Chip that can be removed: two buttons, as one with a menu; the description of the first tells the key | |
| a required field is told, not drawn: the mark in the label is the app's | |
| activating a Select or a ComboBox opens it; a DateField only takes the focus | |
| Chip: a chosen filter shows a check mark in the place of its icon; padding `Size::Gap`, inner gap half of it | |
| in a text drawn against the window the arrows go where they point: `docs/rtl.md` §4. An arrow that is held keeps its sense through paragraphs of both directions; an empty line goes as the window | |
| the bullets of a password go as the window | |
| at rest a field shows the start of its text, also when that is at the far side; a caret before a line that fills the area is drawn inside it | |
| ChipField: the arrow to the start, at that side of the text, walks into the chips; smallest typing room | 60 |
| SegmentedButton: equal widths; with `multiple`, arrows move and Space toggles; in a single choice, to give the focus to a segment is to choose it | |
- Movement (2026-12-23): the label goes from the middle of the field to its place with its size in whole pixels, since text is not scaled; the gap in the border
  opens a quarter faster than the label comes; the placeholder comes, with an opacity, in the last quarter of the way. The line of an error is uncovered from the top; one that goes is
  not seen going, only its room. The room of the check mark of a filter grows from the start. All ours.

## Prior knowledge, to be replaced

None known.
- A text area that scrolls moves its lines with their pixels (2026-12-24, ours). For that a line looks the same wherever it is: the letters of the lines just
  out of view that are higher or lower than their line show in it.
- The text of a field is measured for a caret or a selection only when there is one, and is not copied to be painted (2026-12-23, ours).
- An edit in a paragraph with letters from right to left paints all of its lines again: one letter may turn over or join the others (2026-12-24, ours).
- 2026-12-24, ours: a press or a drag beside the letters of a line goes to the end of the line on that side; the keys cross a secret text by one character; the caret told to the host is the one drawn (`AccessText::x`).
- A key in a field of one line paints from the first place where the line is not what was painted last, and all of the line when it scrolled or has text from right to left (2026-12-25, ours). That a letter may leave its
  place by a few pixels is prior knowledge of fonts; 4 of them are painted at each side, and the height of the line when the text is not ASCII: a combining accent goes over the letter before it, and may be as wide as both (prior knowledge, tried with the fonts of Windows).
- The two constants of the random numbers of `tests/rtl.rs` are those of a common linear congruential generator (prior knowledge).
- Where the box and the text of a one-line field are is worked out once in a paint and once in an edit (2026-12-25, ours).

- To undo one step, where what comes back is selected and what is typed in a row goes at once (2026-12-26): the behaviour of the edit of Windows, asked by its messages (`crates/uui-capi/tests/classic.rs`). On the web the
  browser undoes, in its own field.
