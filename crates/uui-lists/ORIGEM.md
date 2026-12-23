# uui-lists: origin of the choices

| what | source |
|---|---|
| list: keys, single selection following focus, multiple selection (Space, Shift+arrows, Ctrl+A), type-ahead, position in set | W3C WAI-ARIA Authoring Practices, "Listbox" pattern |
| table: rows and header reachable by keyboard, sort told by the header | WAI-ARIA APG, "Grid" and "Table" (sortable) patterns |
| tree: arrows, Home, End, `*`, type-ahead, expanded state | WAI-ARIA APG, "Tree View" pattern |
| heights, insets, indents, fonts and colours | the theme (`Size::Row`, `Row2`, `Row3`, `TreeRow`, `TableRow`, `ListInset`, `RowPad`, `SideIndent`, `Icon`, `Gap`...); their sources are in the `ORIGEM.md` of each theme crate |

## Our choices, to be reviewed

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

## Prior knowledge, to be replaced

- The desktop click conventions of multiple selection (above) are common knowledge, not from a cited source.
