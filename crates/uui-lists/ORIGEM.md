# uui-lists: origin of the choices

| what | source |
|---|---|
| list: keys, single selection following focus, multiple selection (Space, Shift+arrows, Ctrl+A), type-ahead, position in set | W3C WAI-ARIA Authoring Practices, "Listbox" pattern |
| table: rows and header reachable by keyboard, sort told by the header | WAI-ARIA APG, "Grid" and "Table" (sortable) patterns |
| tree: arrows, Home, End, `*`, type-ahead, expanded state | WAI-ARIA APG, "Tree View" pattern |
| list: Alt+Up and Alt+Down carry rows, the focus stays on them, and a live region says it | W3C, https://www.w3.org/WAI/ARIA/apg/patterns/listbox/examples/listbox-rearrangeable/ (read on 2026-12-30) |
| heights, insets, indents, fonts and colours | the theme (`Size::Row`, `Row2`, `Row3`, `TreeRow`, `TableRow`, `ListInset`, `RowPad`, `SideIndent`, `Icon`, `Gap`...); their sources are in the `ORIGEM.md` of each theme crate |

## What assistive technology is told

W3C pages read on 2026-12-22.

| what | source |
|---|---|
| list: several can be chosen, position and total of rows that are not all there | https://www.w3.org/WAI/ARIA/apg/patterns/listbox/ (`aria-multiselectable`, `aria-setsize`, `aria-posinset`) |
| table: a grid of rows and cells, sort on the header of the sorted column only, number of rows and columns, place of a cell | https://www.w3.org/WAI/ARIA/apg/patterns/grid/ (`aria-sort`, `aria-rowcount`, `aria-colcount`, `aria-rowindex`, `aria-colindex`) |
| tree: level, position among siblings, expanded only on nodes with children | https://www.w3.org/WAI/ARIA/apg/patterns/treeview/ (`aria-level`, `aria-posinset`, `aria-setsize`, `aria-expanded`) |

## Our choices, to be reviewed

- Only the rows, headers and cells in view are told, with their position. The others take `AccessAction::Focus` and
  `Reveal` by their index: rows by data index, then headers, cells row by row, and last the row of the headers.
- The name of a row is its cells, without the empty ones. The header is row 0, and is not in the count of rows.
- `Focus` on a row of a list or a table makes it the current one and chooses nothing. In a tree the current node is the
  chosen one, so it chooses.
- `Activate` of a node of a tree only chooses it, as a click does; `Expand` and `Collapse` open and close it.
- With nothing selected the first line of a tree is the current one: Left, Right, Enter and `*` act on it (Enter chooses
  it first), and the first Down or Up chooses a line.
- The second, third and trailing texts of a row of a list are its description.

- Mouse in multiple selection: a click keeps only that row, Ctrl or Cmd toggles, Shift extends.
- A range leaves disabled rows out.
- Table: Up from the first row goes to the header; Shift+Left/Right resizes by 8; Left/Right in the rows scroll
  sideways by 40; handle of 4 pixels on each side of a column edge; narrowest column 24; the last column takes the
  space left; the table sorts its own rows, numbers as numbers and before the rest, the rest ignoring case, ties by data order.
- Measures given here are in logical pixels; column widths too, also after a drag at another scale.
- Rows of a list have one height, that of the row with most lines; without `Row2` or `Row3` in the theme it is `Row` plus
  a small line for each further line. The lines are centred as a block; the trailing text takes at most half of the first.
- Secondary, third and trailing text are dim, except where the state gives the label another colour: then they take it.
- Separators go from the start of the text to the end of the fill, and are left out beside a selected or hot row.
- `State::EMPHASIZED` goes to the selected rows when the component has the focus in an active window and is enabled.
- Tree: one `SideIndent` per level; the expand mark has a column as wide as an icon, or as a level when that is more, and
  the whole height of the row takes the click; a collapsed node takes
  the selection from inside it; a double click opens or closes and activates.
- Frame: `Common::ListFrame`, with the background of the rows in it, and the corners of `Style::list_corner`. A theme
  without one gets `Common::Field` (outlined) under a `ColorRole::View` background, `Metric::FieldInset` (or 1) wide; the corners of
  the background are concentric with `Corner::Field`. Without a frame there is no background either.
- A framed component leaves half of `ListInset` before its first row and after its last one.
- The fold mark of the first level starts where the text of other rows does, `RowPad` from the highlight, taking the mark
  as half an icon wide in the middle of its column.
- The last column header is told to the theme (`Place::Last`), or the piece above the vertical bar when there is one.
- After scrolling, the row under the pointer is hot, without a move of the pointer.
- A row is never lower than its line of text, whatever the theme or the app gives for its height.
- Type-ahead (`uui_controls::items`) skips disabled rows; a list asks for 8 rows (tree 10) and 240 pixels when unbounded.
- Movement (2026-12-23): a branch is uncovered in its place, from its first row, and the rows below go with its end; a second branch opened meanwhile leaves the first one
  at its end. A list scrolled by the wheel or by its bar glides where the theme says so; a row that the keyboard brings into view is there at once, for the
  answer to a key not to wait. While rows glide none is lit under the pointer. All ours.
- Scrolling (2026-12-24): the rows of a table or of a tree go along with their pixels as those of a list; from side to side the headers go with the rows. While a
  branch opens or closes all is painted. From one header to another by the keyboard only the two are painted. All ours.
- What is painted (2026-12-25): the frame only around the view, a step of the wheel only the rows that came in and the thumb (all of the bar where a row may paint below it; the bar beside a row that changes, too), and nothing for the pointer in a theme whose
  rows do not light up (`Style::lights_rows`). All ours.
- Cost of a paint (2026-12-25): rows go around the round corners of the frame only when a corner is in what is painted; the dim colour of a row is asked for only by one that has a second text. All ours.
- Carrying (2026-12-30): 4 pixels before a press carries, Alt+Home and Alt+End, the scroll near an edge, before/into/after by quarters of a row of a tree, 700 ms over a
  closed branch, Alt with the arrows in a tree (its W3C pattern has no keys for it), the line and the ring in the accent colour. Pictures of rows: 4 pixels over and under. All ours.

## Prior knowledge, to be replaced

- The desktop click conventions of multiple selection (above) are common knowledge, not from a cited source.
