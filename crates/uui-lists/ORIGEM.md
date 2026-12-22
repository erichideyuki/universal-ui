# uui-lists: origin of the choices

| what | source |
|---|---|
| list: keys, single selection following focus, multiple selection (Space, Shift+arrows, Ctrl+A), type-ahead, position in set | W3C WAI-ARIA Authoring Practices, "Listbox" pattern |
| table: rows and header reachable by keyboard, sort told by the header | WAI-ARIA APG, "Grid" and "Table" (sortable) patterns |
| tree: arrows, Home, End, `*`, type-ahead, expanded state | WAI-ARIA APG, "Tree View" pattern |

## Our choices, to be reviewed

- Mouse in multiple selection: a click keeps only that row, Ctrl or Cmd toggles, Shift extends.
- A range leaves disabled rows out.
- Table: Up from the first row goes to the header; Shift+Left/Right resizes by 8; Left/Right in the rows scroll
  sideways by 40; handle of 4 pixels on each side of a column edge; narrowest column 24; the last column takes the
  space left; the table sorts its own rows, numbers as numbers and the rest ignoring case, ties by data order.
- Tree: one row height of indent per level; the expand mark is a square of one row height; a collapsed node takes
  the selection from inside it; a double click opens or closes and activates.
- Frame: `Common::Field` (outlined) under a `ColorRole::View` background, `Metric::FieldInset` (or 1) wide; the
  background has corners of 5, to stay off the rounded frames.
- Type-ahead (`uui_controls::items`) skips disabled rows; a list asks for 8 rows (tree 10) and 240 pixels when unbounded.

## Prior knowledge, to be replaced

- The desktop click conventions of multiple selection (above) are common knowledge, not from a cited source.
