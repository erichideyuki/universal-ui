# uui-grid: origin of the choices

| what | source |
|---|---|
| one cell with the focus, arrows, Home, End, Ctrl+Home, Ctrl+End, page keys; what is told of rows, cells and headers | W3C WAI-ARIA Authoring Practices, "Grid" pattern (read on 2026-12-22 for `uui-lists`) |
| columns with a kind, a format, a share of the room, limits and a side; 150 for a column that says no width; the handle of a column at the end is at its start; a double click on an edge fits the column to what is in view | our own `data-grid` (`API.md`, `.specs\06`, `13` and `30`); the API was designed again |
| what a press on a header does (ascending, descending and back; Shift for one more, that keeps its turn; Ctrl to take it out), the number of the turn with two or more, no value before all the others, numbers inside a text as numbers, filters that go together, case and accents that do not count, work in pieces | our own `data-grid` (`.specs\03` and `04`, with what they measured of the products they name) |
| `=`, `<>`, `<`, `<=`, `>`, `>=` and `..` typed in a field | our choice, in the place of the menu of operations of `data-grid` |
| the merge sort from the bottom up, the radix sort by digits of 11 bits (the idea of ranks and digits is also in our `data-grid`, `.specs\03`) and the letters under the accents | common knowledge; the table of letters was written here, for the Latin letters of Unicode |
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
- Up to 10,000 rows are put in order at once; more, a piece at each tick, and a piece grows or shrinks with the time between two ticks. What was shown stays until all is done.
- An order takes 4 bytes for each row, and 8 to 18 more while it is made. When there is not that much memory the rows and the marks of the headers stay as they were, and the app can ask why. Texts are compared by a key of 8 bytes: with up to 1,024 different ones each has a number, and with more, what all start with is left out.
- After a sort the current row is the same one, wherever it went, and the view follows it only when the app asks. A row that is filtered away is not the current one any more.
- After a sort the bar stays where it is, or, if the app asks (`Grid::after_sort`), the row does (Eric, 2026-12-27: the second is how the grid of Windows Forms that he uses behaves, and the first how those of the web do).
- Of more than 10,000 rows, those that will be in view are found before the others are in order, when the bar is at the top or a row stays, and there is no filter. The other rows are told as still to come, and cannot be chosen until then.
- Work that takes more than 300 ms, and seems to need 500 more, is told by a panel over the rows with how much is done (Eric asked for a delay; the numbers are ours). The grid is not blocked: it scrolls, and another header may be pressed.
- `Value(rows)` tells the app that the rows are in place.
- A field with something that cannot be asked yet, such as `>`, does not filter, and shows no error.
- Fields of columns that are scrolled away wait beside the grid, so that Tab goes to them and brings the column into view. With such fields the columns do not glide.
- What is searched is marked with the colours of a selected text; in a text with letters from right to left nothing is marked.
- No mark is drawn for a no: it is told in words.
