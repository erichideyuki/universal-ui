# Origin of `uui-controls`

No code, value or drawing of another product. Every pixel comes from the theme, except the icons and the drawings of an app.

| what | source |
|---|---|
| component list, "one widget, behaviour only" | round plan (slice C1) |
| parts, states, sizes, colour roles | `uui-theme` contract |
| `icon.rs` | our own drawings, from `poc/janela/src/lite_icons.rs`, except the six of the next row |
| `icon.rs`: Plus, Left, UpDown, SideBar, Calendar, Warning | drawn in this round, not in that file: Plus is the two strokes of Close upright; Left is Right mirrored; UpDown is an up and a down arrow, one over the other; SideBar is a rectangle with a line; Calendar is a framed page with two rings; Warning is a triangle with a bar and a dot |
| `drawing.rs`: a drawing of an app as strokes, areas and letters over 16 by 16, in inks that the theme gives (`Style::drawing`) | ours (2026-12-28) |
| `items.rs`: type-ahead, one letter moves on, a prefix ends after a pause | WAI-ARIA APG, "Listbox" and "Menu" patterns; the pause of 1000 ms is our choice (behaviour of `universal-material` `select`, read, not copied) |
| marks and labels: size converted before anything is added, mark in the middle of its row, capitals of the label on the middle of the mark | our own design, after comparing Flutter 3.50.4, Compose (AndroidX `c6ccc207`), egui 0.38.1 and Avalonia 12.2.2; nothing copied |
| a radio button in the middle of the column of the check boxes | measured on the host: Windows draws its 12 px radio inside the 13 px cell of the check box |
| Button, IconButton, Fab: Enter and Space, role button, toggle button state | WAI-ARIA Authoring Practices, "Button" pattern |
| CheckBox: Space, mixed state | WAI-ARIA APG, "Checkbox" (tri-state) pattern |
| RadioGroup: one tab stop, arrows move and choose with wrap, Space | WAI-ARIA APG, "Radio Group" pattern |
| Switch: Space and Enter | WAI-ARIA APG, "Switch" pattern |
| Slider: arrows, Home, End, PageUp, PageDown | WAI-ARIA APG, "Slider" pattern |
| a button that opens something: what, and whether it is open | WAI-ARIA 1.2, `aria-haspopup` and `aria-expanded` (https://www.w3.org/TR/wai-aria-1.2/#aria-haspopup); APG "Menu Button" pattern (https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/) |
| levels of a heading, 1 to 6 | WAI-ARIA 1.2, `heading` (https://www.w3.org/TR/wai-aria-1.2/#heading) |
| Badge told by itself when it changes, when the user is idle | WAI-ARIA 1.2, `status` (https://www.w3.org/TR/wai-aria-1.2/#status) |
| switch drawn as a check box when the theme has none | `docs/temas.md` section 3.1 |

## Our choices, to be reviewed

| choice | value |
|---|---|
| Space acts on key down (the tree has no key-up event) | |
| disabled label beside a box or switch takes `label` of `Part::CheckBox` / `RadioButton` (emboss); enabled, `ColorRole::Text` | |
| keyboard focus: `Part::FocusRect` around the label (`docs/tema-xp-like.md` and `docs/tema-7-like.md`, check box row), 3 px beside and 1 px above and below the letters (ascent and descent); 2 px around the box when there is no label; the box gets the state too | |
| indicator before the label; gap between them | `Size::LabelGap` |
| height of a row with a mark | the largest of the mark, the line and `Size::CheckRow` |
| thickness of the strokes of an icon, from the scale and the step of its side, so that the icons a theme puts side by side have one weight | sides under 18: 1, scaled to the nearest pixel; from 18 on: a tenth of the side (2 up to 24), scaled down |
| Trash with one line inside, Grid, Rows and Keyboard with more room between their strokes than in `lite_icons.rs` | so that they do not fill up at 12 to 16 pixels |
| an icon with a stroke through its middle moves half a pixel when that makes the stroke sharp | |
| the track of a slider takes the parity of the thumb | at most 1 px |
| gap between icon and label | 3/4 of `Size::Gap` |
| space between radio items | `Size::Gap / 2` in a column, `2 * Size::Gap` in a row |
| ToolGroup padding; gap between its buttons by default | `Size::ToolGroupPad`; 0 |
| RadioGroup: to give the focus to a button is to choose it, as with the arrows, except the current one, which only gets the focus | |
| `Label::heading` without a level is of level 2 | |
| a label that names the control beside it (`Label::names_control`) is not told: the control has the name | |
| `{}` in the name of a badge is its text | |
| a tool group without a name is not told | |
| natural length of slider and progress bar | 160 |
| default PageUp/PageDown of a slider | a tenth of the range |
| a press on the slider track jumps to that value | |
| moment at which busy progress stands still, with less motion (`STILL`) | 600 ms |
| progress ring side; ring without theme drawing | `Size::ProgressRing`; a bar |
| loading indicator without theme drawing | the busy ring |
| Badge: dot side, side padding, height; the dot takes the room of a small line and is in its middle | `Size::Gap`, `Size::Gap / 2` each side, small line |
| a control is never lower than its line of text | |
| Divider thickness of the rectangle; length of a vertical one | `Size::MenuSeparator`; `Size::Button` |
| vertical divider told to the theme by the shape of the rectangle | |
| Avatar painted as a tonal icon button; initials of first and last word; side | `Size::IconButton` |
| side of the icon in a button; in an icon button and a floating button | `Size::ButtonIcon`; `Size::Icon` |
- Movement (2026-12-23): the slider asks for its value with `Animation::Selection` after a click or a key, and is with the pointer in a drag. The arrow of
  something that folds goes from one drawing to the other point by point (`draw_turning`): a quarter of a turn from right to down, and over from down to up. Of a
  branch higher than the view only as much as fits in it counts for the time (`Fold::shown`). All ours; how long it takes is of the theme.
- Right to left (2026-12-24, `docs/rtl.md` §5). Which icons turn over (`Icon::mirrors`): Back, Left, Right, Reply, ReplyAll, Forward,
  Undo, Redo and Rows from `matchTextDirection` in Flutter's `icons.dart` (BSD-3, read, nothing copied); Mute and Article from Apple's Human
  Interface Guidelines, "Right to left"; Exit and SideBar are ours. Rings are upright and bars are not: Flutter's `progress_indicator.dart`.
- A ZWNJ parts the initials of an avatar when the first is an Arabic letter: what U+200C is for in the Unicode Standard. Ours to put it there.


## Prior knowledge, to be replaced

None known.
- An item that was under the pointer in a press is not after it goes up somewhere else (`Track`, 2026-12-24, ours).
- `RadioGroup` moves the places it noted when the tree moves the group without arranging it again (2026-12-23, ours).
- Check boxes, switches and radio buttons are painted again only at the mark when the pointer or a press changes them, and a bar only where it was filled (2026-12-25, ours).
- The two constants of the random numbers of `tests/walk/mod.rs` are those of a common linear congruential generator (prior knowledge).
