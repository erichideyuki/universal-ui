# uui-grid: origin of the choices

| what | source |
|---|---|
| one cell with the focus, arrows, Home, End, Ctrl+Home, Ctrl+End, page keys; what is told of rows, cells and headers | W3C WAI-ARIA Authoring Practices, "Grid" pattern (read on 2026-12-22 for `uui-lists`) |
| columns with a kind, a format, a share of the room, limits and a side; 150 for a column that says no width; the handle of a column at the end is at its start; a double click on an edge fits the column to what is in view | our own `data-grid` (`API.md`, `.specs\06`, `13` and `30`); the API was designed again |
| heights, insets, fonts and colours | the theme, with the parts of a table (`Common::ColumnHeader`, `ListRow`, `ListFrame`), and `ColorRole::Line` for the lines |

No code was copied from `data-grid`.

## Our choices, to be reviewed

- The grid holds no data. The source is asked at every paint, only for the cells in view, and answers `CellValue::Pending`
  for what it still has to fetch. A bar is drawn in the place of its text, and it is told as "Loading".
- Numbers are whole units and a count of decimal places: they are exact, and the engine has no floating point.
- The room the columns leave goes to those with a share. Without any, the last one that scrolls goes on to the end.
- When the columns at the sides would leave less than 64 for the others, all of them scroll.
- The row of a grid with columns at a side is filled from edge to edge of the grid, and not of its content, so that the
  pixels of the others can be moved when they scroll.
- The current row follows the keyboard, and the cell with the focus is marked over it only while the focus is shown,
  one line inside its edges. It has the look of a chosen row only where the theme gives the text of one another colour.
  Choosing several rows and ranges of cells comes with the slice of the selection.
- Shift with an arrow in the header changes a width by 8. The Enter key on a cell emits `Click`, as a double click does.
- Rows have one height. They are placed with 32 bits: at 48 pixels, some 22 million of them can be reached.
- No mark is drawn for a no: it is told in words.
