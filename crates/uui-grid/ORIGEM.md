# uui-grid: origin of the choices

| what | source |
|---|---|
| one cell with the focus, arrows, Home, End, Ctrl+Home, Ctrl+End, page keys; what is told of rows, cells and headers | W3C WAI-ARIA Authoring Practices, "Grid" pattern (read on 2026-12-22 for `uui-lists`) |
| columns with a kind, a format, a share of the room, limits and a side; 150 for a column that says no width; the handle of a column at the end is at its start; a double click on an edge fits the column to what is in view | our own `data-grid` (`API.md`, `.specs\06`, `13` and `30`); the API was designed again |
| what a press on a header does (ascending, descending and back; Shift for one more, that keeps its turn; Ctrl to take it out), the number of the turn with two or more, no value before all the others, numbers inside a text as numbers, filters that go together, case and accents that do not count, work in pieces | our own `data-grid` (`.specs\03` and `04`, with what they measured of the products they name) |
| groups by one or more columns, dragged to a strip above the headers and there to another place or out; the groups are in the order of the values, no value first, and a press in the strip turns it over; the count beside the value; a column that groups is not shown; Left and Right on the line of a group, and Ctrl+G; what is open is known by the values of the group and stays with other rows, another order or filter; a grid with groups told as a tree grid, with levels | our own `data-grid` (`API.md` "Grouping", `.specs\05`, `07` and `17`); the API was designed again |
| sum, average, smallest, largest and count, of all the rows at a fixed foot and of each group under the columns of its line or beside its count; an average is by the values and not the rows; a count is of rows; the names before the values, with the column for a screen reader; found in the pass that makes the groups | our own `data-grid` (`API.md` "Summaries", `.specs\07`); the API was designed again. Not here: a function of the app, and a line of totals after the rows of a group |
| the arrows in and out of a group: Right on an open one goes to the line below, Left on a closed one to the group around it | W3C WAI-ARIA Authoring Practices, "Treegrid" and "Tree View" patterns, as the tree of `uui-lists` |
| a mark in the header that opens the values of its column, with how many rows each has, one line for nothing, a field that looks for some, a line for all, and buttons to take or leave; only the values that the other filters let through; the mark is full while something is chosen; Alt+Down | our own `data-grid` (`API.md` "Filtering", `.specs\04`) |
| several rows with Ctrl, Shift, Space and Ctrl+A, boxes with one for all that has three states, rows known by a key; rectangles of cells by dragging with the rows going on at the edges, Shift, Ctrl and Ctrl with an arrow, gone when the rows go to other places; what is copied and in which order, with a mark before a text that a spreadsheet would work out | our own `data-grid` (`.specs\05`, `12` and `19`); W3C WAI-ARIA Authoring Practices, "Grid" pattern; the API was designed again |
| a header dragged beside another: the half of the one under the pointer says on which side, a line shows it, columns at the start and at the end stay among themselves, a drag never sorts, a column of the strip that is let go on a header stops to group there; Alt+Shift with an arrow; only the user's moves are told | our own `data-grid` (`API.md` "Programmatic grouping / reordering" and "Fixed columns", `src/features/column-dnd.ts`, `drop-position.ts`, and the moves in `src/grid.ts`; read, not copied) |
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
- The groups are found by one look at the rows in their order, so any two that a sort takes as alike are in one group: `Ana` and `ana` are, with the first one's text. The rows of an app that arranges them itself are grouped as they come.
- They take 4 bytes for each group of each level, and 12 for each one that is seen. The lines of the closed ones are not kept anywhere: which line is which row is found when it is asked.
- A press anywhere on the line of a group opens or closes it, and the second press of a double click does nothing more.
- While all the columns group, the last one of them is shown too, or there would be no cell.
- Sums are exact: numbers with other places are added at the most places there are. Past what 64 bits hold a place is given up, and with none left nothing is told. An average has two places at least, half away from zero.
- One pass reads each column once, whatever is asked of it, and an outer group is made of those inside of it. Another order alone does not read the totals of all the rows again.
- Without room for its name a total is only the number; one whose column starts in the first two fifths of the line, where the words of the group are, goes beside the count in every line. When the columns are scrolled, a total under the words is not drawn, and is still told.
- The words of a group have two fifths of the line at least.
- The keyboard does not go to the foot; a screen reader finds it as the last row.
- A drag begins 5 logical pixels away from where the button went down. Escape gives it up. A column that is let go out of the grid stays where it was.
- The current row that is in a group that closes is the current one again when the group opens; the keyboard goes to the line of the group.
- With groups the columns do not glide sideways: the lines of the groups stay where they are.
- While something is typed in the list of values, only what was found counts, and starts ticked: to type and press Enter shows just that, as in a spreadsheet. What was ticked before comes back when the text goes away.
- What is chosen is kept as these values or as all but those, whichever are fewer: with the second one, values that come later are shown.
- The first 1,000 values have a line, and one more tells how many others there are; those are found by their text. Days are one after the other, without years and months to open, unlike in `data-grid`.
- The list is made as the groups are, by the same work in pieces, and meanwhile it says that it is loading.
- With all the boxes empty no row is shown.
- A grid chooses one row, several rows or cells, one of the three, where `data-grid` can have the last two together: a gesture has one meaning.
- Which rows are chosen takes a bit for each row. A source that has keys is asked for those of the chosen rows at each change, and for all of them once when there is other data.
- In a grid of several rows the arrows only move, as in the lists of `uui-lists`, and Space chooses.
- The chosen cells have the accent colour of the theme over them, 27 % of it, and their text keeps its colour.
- Cells are copied as they are written, numbers with their marks; up to 10,000 lines at once, and more in pieces with the panel of a long work, given up when the rows go to other places. Only text goes to the clipboard, and not HTML.
- The place of a column is kept apart from its number, by which the source, the sorts and the filters know it: moving one changes nothing for them. `data-grid` has objects for that.
- The line that shows where a column goes is as high as the grid, from the headers down, under what is dragged, and of dots in the themes of 3.11 and 9x (Eric, 2026-12-27). Where a drag would leave the column where it is, there is none.
- A header held within 24 of the edge of the columns that scroll makes them go on; `data-grid` does not.
- Rectangles of cells are gone when a column moves: they were of neighbours.
- The fields that filter are read, and gone through with Tab, in the order of their columns (`Widget::children_order`).
- What is searched is marked with the colours of a selected text; in a text with letters from right to left nothing is marked.
- No mark is drawn for a no: it is told in words.
