# Origin of `uui-pickers`

No code, value or drawing of another product.

| what | source |
|---|---|
| component list | round plan (slice C3) |
| day numbers from a civil date and back (`Date::days`, `from_days`) | the well-known public era/day-of-era arithmetic for the proleptic Gregorian calendar (Howard Hinnant, "chrono-compatible low-level date algorithms", public domain), written from the arithmetic |
| leap years and month lengths | the Gregorian calendar |
| Calendar keys: arrows by day and week, Home/End of the week, PageUp/Down by month, with Shift by year | WAI-ARIA Authoring Practices, "Date Picker Dialog" pattern, grid |
| Calendar: a grid with a row of column headers and rows of days; the title told when the month changes | WAI-ARIA APG, "Date Picker Dialog" example (https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/examples/datepicker-dialog/) |
| DateField: what it opens is a dialog, as its popup says, with the calendar in it | WAI-ARIA 1.2, `combobox` (https://www.w3.org/TR/wai-aria-1.2/#combobox): the kind of popup told is the role of what opens |
| Palette: a grid with one Tab stop; the arrows by cell and by row, across the ends of the rows; Home and End of the row, with Ctrl of the whole | WAI-ARIA APG, "Grid" pattern, layout grids (https://www.w3.org/WAI/ARIA/apg/patterns/grid/), read 2026-12-30 |
| ColorPicker: keys of a slider for the saturation, the brightness and the hue; a value as text beside the number | WAI-ARIA APG, "Slider" pattern (https://www.w3.org/WAI/ARIA/apg/patterns/slider/), read 2026-12-30 |
| hue, saturation and brightness of a colour and back; black or white over a colour by its luminance | common arithmetic; the weights and the contrast are those of WCAG 2.1, "relative luminance", from prior knowledge, with a gamma of 2 in the place of its curve |
| DateField: Alt+Down opens, Escape closes | WAI-ARIA APG, "Combobox" date picker example |

## Our choices, to be reviewed

| choice | value |
|---|---|
| default format ISO `YYYY-MM-DD`; the year needs four digits | |
| Monday is the default first weekday; names in English unless the app gives others | |
| days of the neighbouring months are left blank; six weeks of room always | |
| the wheel changes month only in the popup | |
| the calendar paints a raised card (`Common::Card`) behind itself as a popup | |
| cells are `CalendarDayWidth` by `CalendarDay`; the row of weekday names is 4 higher than its line | |
| error texts and the names of the two buttons of the calendar are in `uui_core::Words` | |
| the name of a day is its number, month and year, in this order; "Today" is its description | |
| the two buttons and the title are in the grid, before its rows: the calendar is one component | |
| the dialog of a DateField has the name of the field and is not modal: a press outside or Escape closes it | |
| Palette: the ten standard colours, the steps of the shades, the tick on the chosen one, cells of 24 with squares of 20; it is told as commands | |
| Palette: Up and Down keep the column across the sections; what asks for more is a button and is never chosen | |
| ColorPicker: arrows move 1 % or a degree, Shift or a page key ten times that; Home and End are of the saturation; the area is a group with two sliders, since ARIA has none of two directions | |
| ColorPicker: the area is painted in pieces 2 wide with one gradient each, and no picture is kept | |
| ColorPicker: the field takes six digits, and text that is no colour goes when the focus leaves | |
| a date is taken on pick, Enter or focus leaving; bad text stays with an error | |
- Movement (2026-12-23): the months are side by side, in every theme, and only the days go; the title changes at once. Ours.

## Prior knowledge, to be replaced

The day-number arithmetic was written from memory of the public algorithm; a test checks it over four centuries for
continuity and against known days.
