# Origin of `uui-pickers`

No code, value or drawing of another product.

| what | source |
|---|---|
| component list | round plan (slice C3) |
| day numbers from a civil date and back (`Date::days`, `from_days`) | the well-known public era/day-of-era arithmetic for the proleptic Gregorian calendar (Howard Hinnant, "chrono-compatible low-level date algorithms", public domain), written from the arithmetic |
| leap years and month lengths | the Gregorian calendar |
| Calendar keys: arrows by day and week, Home/End of the week, PageUp/Down by month, with Shift by year | WAI-ARIA Authoring Practices, "Date Picker Dialog" pattern, grid |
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
| error texts "Not a date" and "Date out of range" (not localisable yet) | |
| a date is taken on pick, Enter or focus leaving; bad text stays with an error | |

## Prior knowledge, to be replaced

The day-number arithmetic was written from memory of the public algorithm; a test checks it over four centuries for
continuity and against known days.
