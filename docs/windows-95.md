# The engine on a real Windows 95

A program of 1.2 MB with the real engine (`uui-core`, the components, the themes, strips of `uui-render-soft`, text of `uui-text-gdi`) in a
window of a real Windows 95, in an emulator with a fixed slow processor. It answers: what may move on a machine of that time, who tells
the frames, and what costs the most.

The program, `poc/w95`, is kept only on the disk of the project, as every proof of concept is: file names and commands below are of it.

## Method, and what the numbers are not

- **Processor:** the emulator does a fixed number of instructions in a millisecond: 25,000 is a Pentium 100, 41,500 a P166, 58,000 a P233 (`docs/aprendizados.md` §3).
  9,000 stands for a 486DX2-66 and is a guess (marked *): the code is for a Pentium, and a 486 differs in more than speed.
- **Every instruction costs the same.** There is no cache and no slow video memory. A division or a miss of the cache costs far more on a
  real one, so real machines are slower than this, above all in what paints much. A strip of 640 x 32 in 32 bits is 80 KB
  to the card: 1.1 ms here, some 3 ms at the 25 MB a second we suppose for such a card (not measured).
- **Shares by function** are of instructions, exact, in windows of 100,000 along a run.
- The window has 760 x 540 pixels, without a frame. Times are from `QueryPerformanceCounter` (a read costs 6 us on a P100), in
  layout, paint and copy. "Wait for an answer" is a message that another thread posts every 50 ms, from the post to its turn.
- **Date and code:** 2026-12-23, evening, the final tree of the day: the `Pacer`, the movements of every theme (`docs/motion.md`), Expressive and the review
  fixes. Built with `opt-level = 2`. 60 Hz, 1024 x 768, 32 bits, where nothing else is said. The sections on colours and on the rate of the monitor are of
  the first pass, over the tree of some hours before; the hosts did not change there.
- **What scrolls** was painted whole then. The program now moves the pixels that stay, so a run of today gives other numbers for a list or a panel that scrolls; `slide:0` is the way of the tables. The numbers of the new way are in "What scrolls is moved".

## Results

In a cell of the first table of each theme: frames a second while it moves, and what one costs. The `Pacer` gives half of the thread to
them, and the frames fall on the pictures of a monitor of 60 Hz: hence 60, 30, 20, 15, 12.

### Theme w9x

What moves by itself: frames a second (cost of one in ms, median).

| scene | 486DX2-66 * | P100 | P166 | P233 |
|---|---|---|---|---|
| 1 busy bar | 59 (6.8) | 60 (2.4) | 61 (1.5) | 61 (1.0) |
| 4 busy bars | 15 (27) | 30 (9.6) | 60 (5.8) | 61 (4.1) |
| 1 busy ring | 15 (29) | 30 (10) | 61 (6.2) | 61 (4.4) |
| 4 busy rings | 4 (118) | 12 (41) | 20 (25) | 20 (18) |
| a press on a control | - (2.9) | 61 (1.0) | 59 (0.6) | 61 (0.4) |

Answer to an input: ms from the input to the pixels, median / 95 of 100.

| input | 486DX2-66 * | P100 | P166 | P233 |
|---|---|---|---|---|
| first paint of 50 controls | 872 | 292 | 162 | 123 |
| hover | 4.9 / 7.0 | 1.7 / 2.5 | 1.0 / 1.5 | 0.8 / 1.1 |
| press | 11 / 12 | 4.0 / 4.1 | 2.4 / 2.5 | 1.7 / 1.8 |
| a letter in a field | 23 / 30 | 8.1 / 11 | 4.8 / 6.4 | 3.5 / 4.6 |
| open a menu | 82 / 141 | 28 / 50 | 17 / 30 | 12 / 21 |
| next item of a menu | 22 / 23 | 7.6 / 8.1 | 4.5 / 4.9 | 3.3 / 3.5 |
| open a list | 121 | 42 | 25 | 18 |
| open a dialog | 491 | 172 | 103 | 74 |
| an expander | 317 / 381 | 111 / 133 | 67 / 80 | 48 / 57 |
| a step of a list | 348 / 352 | 122 / 123 | 73 / 74 | 52 / 53 |

### Theme Material

What moves by itself: frames a second (cost of one in ms, median).

| scene | 486DX2-66 * | P100 | P166 | P233 |
|---|---|---|---|---|
| 1 busy bar | 58 (5.6) | 61 (2.0) | 61 (1.3) | 61 (0.9) |
| 4 busy bars | 20 (22) | 58 (7.9) | 61 (4.7) | 61 (3.4) |
| 1 busy ring | 12 (34) | 30 (12) | 61 (7.1) | 61 (5.0) |
| 4 busy rings | 4 (134) | 10 (47) | 15 (28) | 20 (20) |
| a press on a control | 12 (30) | 30 (10) | 58 (6.1) | 58 (5.4) |
| a press on an expander | nothing moves | 58 (6.7) | 58 (3.9) | 9 (57) |

Answer to an input: ms from the input to the pixels, median / 95 of 100.

| input | 486DX2-66 * | P100 | P166 | P233 |
|---|---|---|---|---|
| first paint of 50 controls | 1383 | 478 | 281 | 203 |
| hover | 26 / 36 | 25 / 28 | 14 / 17 | 10 / 12 |
| press | 58 / 71 | 23 / 25 | 14 / 15 | 9.9 / 11 |
| a letter in a field | 43 / 51 | 15 / 18 | 9.2 / 11 | 6.6 / 7.6 |
| open a menu | 328 / 329 | 115 / 115 | 69 / 69 | 49 / 49 |
| next item of a menu | 122 / 176 | 42 / 127 | 26 / 49 | 19 / 35 |
| open a list | 355 | 125 | 63 | 45 |
| open a dialog | 1363 | 476 | 285 | 204 |
| an expander | 330 / 389 | 114 / 137 | 69 / 82 | 49 / 59 |
| a step of a list | 817 / 822 | 286 / 289 | 172 / 173 | 123 / 123 |

### Theme WinUI 3

What moves by itself: frames a second (cost of one in ms, median).

| scene | 486DX2-66 * | P100 | P166 | P233 |
|---|---|---|---|---|
| 1 busy bar | 60 (3.3) | 61 (1.2) | 61 (0.8) | 61 (0.5) |
| 4 busy bars | 30 (13) | 60 (4.5) | 60 (2.8) | 58 (2.0) |
| 1 busy ring | 30 (13) | 61 (4.6) | 61 (2.6) | 61 (1.9) |
| 4 busy rings | 10 (50) | 20 (17) | 30 (10) | 58 (7.3) |
| a press on a control | 20 (19) | 58 (6.7) | 58 (4.1) | 61 (2.9) |
| a press on an expander | 1 (357) | 4 (125) | 6 (77) | 9 (55) |

Answer to an input: ms from the input to the pixels, median / 95 of 100.

| input | 486DX2-66 * | P100 | P166 | P233 |
|---|---|---|---|---|
| first paint of 50 controls | 1381 | 473 | 279 | 200 |
| hover | 49 / 78 | 20 / 28 | 10 / 15 | 5.5 / 12 |
| press | 63 / 87 | 22 / 34 | 13 / 20 | 9.4 / 14 |
| a letter in a field | 70 / 77 | 24 / 27 | 15 / 16 | 10 / 11 |
| open a menu | 376 / 426 | 132 / 151 | 79 / 91 | 56 / 64 |
| next item of a menu | 98 / 135 | 34 / 48 | 20 / 75 | 15 / 54 |
| open a list | 430 | 151 | 90 | 65 |
| open a dialog | 1620 | 456 | 273 | 242 |
| an expander | 361 / 437 | 126 / 153 | 76 / 92 | 54 / 66 |
| a step of a list | 654 / 660 | 230 / 231 | 138 / 139 | 98 / 99 |

### Material 3 Expressive

What moves by itself: frames a second (cost of one in ms, median).

| scene | 486DX2-66 * | P100 | P166 | P233 |
|---|---|---|---|---|
| 1 busy bar, wavy | 15 (25) | 31 (8.8) | 58 (6.1) | 58 (4.8) |
| 1 busy ring, wavy | 7 (61) | 20 (21) | 30 (13) | 30 (9.1) |
| 4 busy rings, wavy | 2 (245) | 5 (87) | 9 (51) | 12 (37) |
| 1 loading indicator | 20 (21) | 58 (7.4) | 61 (4.4) | 61 (3.2) |
| 4 loading indicators | 5 (83) | 15 (29) | 20 (18) | 30 (13) |

Before the movements and the proposals of the first pass, a ring of Material cost 38 ms on a P100, one of WinUI 3 16, a bar of Material 8.9, a menu of Material 177. They are now
12, 4.6, 2.0 and 115. **A pointer that sweeps the controls went the other way:** 9.5 ms a step before, 25 now in Material, because the control that is left fades while the next one
lights, and each input paints both. With 20 moves a second it takes 87 % of a P100; with `uui.motion.state` off, 21 %.

### The data grid with a million rows

2026-12-26, `uui-grid` with the orders of the documentation page: 8 columns, the first and the last at the sides, 728 x 508 pixels. The w9x theme has rows of 14 px as the native list
(33 in view), Material its own of 52 (8 in view). No movement. From the input to the last pixel, ms, median; `ours95 only:grid`.

| | w9x, 486DX2-66 * | w9x, P100 | Material, P100 |
|---|---|---|---|
| first paint | 848 | 285, now 241 | 349, now 291 |
| all painted again | 500 | 178, now 134 | 96, now 88 |
| a step of the wheel, 3 rows | 58 | 21, now 17 | 50, now 47 |
| next row, by key | 46 | 17, now 15 | 41, now 39 |
| next cell | 32 | 11 | 24, now 23 |
| to the last row (Ctrl+End) | 486 | 173, now 131 | 91, now 79 |
| the bar dragged to row 360,000 | 463 | 165, now 122 | 72, now 61 |
| the columns dragged sideways | 113 | 40, now 29 | 22, now 21 |

"Now" is of 2026-12-27, after "Texts go to the renderer whole" below; the 486 was not measured again.

- **The number of rows costs nothing:** with 1,000 rows each line is the same, but for the jumps, which take up to 6 % more in the million (probably for their longer numbers; not looked into). All the grid, its glyphs and the program
  ask for is 191 KB.
- **What is slow is a view where every row is another one:** the bar, when it is dragged, gives 8 pictures a second on a P100 (6 before) and 2 on the 486. The wheel and the keys move what stays.
- **Where it went:** some three quarters were filling pixels, letters and the copy to the card, as in the simple table; what the grid itself does is about 5 %.
- The native list of the system, with 500 rows of 3 columns in 500 x 420 pixels, takes 8.5 ms a step of the wheel and 20 to paint all again. It is not the same screen: ours has some three times the cells.
  It was not tried with a million.

**Sorting and filtering** there, w9x, P100, 32 MB of memory (`ours95 sorts:ROWS`), in pieces, so that the window answers meanwhile:

| 1,000,000 rows | merge sort | by digits | loops written again (2026-12-27) |
|---|---|---|---|
| filter by a price | 7.7 s | 7.6 s | 6.6 s |
| filter by a part of a name | 21 s | 17 s | 7.4 s |
| sort by price | 104 s | 11.5 s | 8.4 s |
| the same header again, which turns the order over | 104 s | 11.5 s | 1.5 s |
| sort by customer | 135 s | 15 s | 8.8 s |
| longest wait for an answer | 0.83 s | 0.54 s | 0.55 s |
| memory at most | 22 MB | 12 MB | 12 MB |

The first version asked for 32 MB, and the program ended there. A merge sort compares each row some 20 times. A key that fits in 32 bits needs none: the rows go to their place by the digits of the key, two or three times over them. That holds for days, yes and no,
numbers with the same places that are not too far apart, and texts with up to 1,024 different ones. The others (long names that are all different, an order of the app) keep the merge sort, which was not measured there again. On the PC of the project a million numbers went from 103 to 15 ms.
Of some 200 instructions for each row, 35 are the value that the source of this test makes up, and the others ours. Each item of an order also says, in a bit that its number leaves, whether its row is as the one before it: to turn the order over takes one pass
and asks the source for nothing. A text that the source lends is known by its address while it is lent.

**What the user sees meanwhile** (`sorts:ROWS`, a press on a header, a million rows, P100). After 0.37 s a panel tells how much is done; it does not come when less than half a second seems to be left. The rows in view are right
before all the others are in order: once the values are read, one pass tells how many go before a row and keeps the nearest ones. The rest shows as still to come until the end.

| | rows in view | all |
|---|---|---|
| by total | 5.9 s | 9.6 s |
| by customer | 7.8 s | 9.8 s |
| by customer, with the row that stays where it is (`after:row`) | 8.6 s | 10.5 s |
| turned over | with all | 1.8 s |

All of it takes 0.5 to 1 s more than without it. Before the values are read nothing is known of the order, and that is most of the time.

**Groups** (2026-12-27, `sorts:1000000 groups`, w9x, P100): the order by the columns that group, and one look at the rows in that order to find where each group starts.

| 1,000,000 rows | until all is in place |
|---|---|
| by customer (5 groups) | 10.9 s |
| the same, and by city outside of it: only the city is sorted, over the order there was | 19.4 s |
| the rows inside of them by price | 35.7 s |
| by price (90,000 groups) | 11.3 s |
| all opened, or one closed | 0.15 s |
| 90,000 closed | 0.22 s |

**Totals** of the same million: a sum, an average and a last day take 18.3 s for all the rows (29.5 before two days were compared without counting the days of each), and 21.1 s for each customer, with the groups there already.
Another order leaves the totals of all the rows as they are.

**The values of a column** (the list that opens from a header): the 4 cities of the million are there after 10.0 s, with the window answering meanwhile; to show only two of them takes 7.5 s.

**Copying** (`groups:choose`): 100,000 rows of 8 columns, 5.8 MB of text, take 21.8 s in pieces, and 56.5 before the numbers and the days were written without 128 bits and without `format!`, which every paint of a cell gains from too.
A million is 59 MB, more than the machine has: it goes through the disk for 3.7 min, with 4.9 s at most without an answer, and ends.

The longest wait for an answer is 0.55 s, as before, and the memory at most 16 MB. The program did not fit in the floppy any more, by 6 KB: it was linked without the table that moves it in memory (`/FIXED`), and for the totals without three themes.

**A trap of the counter:** with `--trace`, more than half of the instructions of a long piece of work seem to be of Windows. Without it they are not there: a loop of four instructions takes the time of four. Use it for the shares inside the program only.

**Texts go to the renderer whole** (2026-12-27). By instructions, letters were nearly half of a paint: each was an item of its own, kept, compared, put in its strip and cut. In `uui-text-gdi` the letters of an
old system, all or nothing in each pixel, now take a bit for each pixel in place of a byte, and those of a text go as one mask. Letters out of the painted area are not looked at. The checkered part of a scroll bar is written eight pixels at a time.
Tried and left out: painting only the texts after a jump. It would spare at most a tenth: the rows would have to fall on the same places, and each text to be measured twice.

### Memory and start

| | w9x | Material | WinUI 3 |
|---|---|---|---|
| start to the first paint of 50 controls, P100 | 303 ms | 489 ms | 484 ms |
| ours at the end, all scenes | 181 KB | 225 KB | 221 KB |
| less free memory in the system | 790 KB | 960 KB | 850 KB |

The strip, its list and the glyphs are in the second line. The third has the pages of the program in use. The start does not count the loading of the program.

### Colours

P100, 800 x 600 (the cost of a copy at 1024 x 768 is the same), ms:

| screen | strip | copy of 640 x 32 | copy of the whole window | bar, a frame | Material, a step of a list |
|---|---|---|---|---|---|
| 32 bits | 32 | 1.1 | 19 | 2.4 | 286 |
| 16 bits | 565 | **0.5** | **10** | 2.3 | 248 |
| 16 bits | 32, the system converts | 8.7 | 179 | 4.1 | - |
| 256 colours | 32, the system converts | 7.5 | 150 | 3.8 | 407 |
| 256 colours | numbers of the palette | 3.1 | not built | | |

- **The strip has to have the format of the screen.** The conversion of the system costs 12 to 17 times the copy.
- In 256 colours the system takes the nearest of its fixed colours, unless the program has a palette: Material becomes grey. With one, the
  copy looks for the nearest in it, and the themes 3.11 and 9x come out exact (2026-12-28, 800 x 600, this driver): `#ECECEC` covered
  the navigation, which without the palette was white. The palette has to have the twenty of the system too. See `looks.md`.
  With a strip of 8 bits the copy would be
  2.4 times cheaper, and the colours ours. The engine does not have it.

### The rate of the monitor

What a program can know in Windows 95 (this driver, S3 Trio64):

| asked | answer |
|---|---|
| `GetDeviceCaps(VREFRESH)` | 0 |
| `EnumDisplaySettingsA` | 0 in every mode; `ENUM_CURRENT_SETTINGS` answers true and writes garbage: it must not be used here |
| `IDirectDraw::GetMonitorFrequency`, `GetScanLine` | `DDERR_UNSUPPORTED` / `E_NOTIMPL` (`80004001`) |
| `IDirectDraw::WaitForVerticalBlank`, 60 of them timed | the right rate: 16.6 ms at 60 Hz, 14.3 ms at 70 Hz |
| `ChangeDisplaySettingsA` with `dmDisplayFrequency` | accepted, and does nothing |

Which rates were real: **60 Hz and 70 Hz** (640 x 400 by DirectDraw). With a monitor chosen in the control panel the driver offers 56, 60, 72, 75 and 85 Hz and
takes them, but it sets the mode by the BIOS of the card, whose modes in this emulator are always of 60 Hz. So 75, 85 and 120 were tried as
what the host believes, over the clock below: 73, 83 and 117 frames a second of a bar on a P100, 38, 43 and 40 of a ring.

Who tells the frames (w9x, P100):

| | bar, frames | ring, frames | wait for an answer, median / 95 / most, ms |
|---|---|---|---|
| `SetTimer` | 18 | 18 | 0.2 / 7 / 8 |
| `timeSetEvent`, 60 Hz | **59** | 30 | **0.2 / 0.2** / 7 |
| `WaitForVerticalBlank` in a thread | 55 | 30 | 2.7 to 17 / 18 / 30 |

- `SetTimer` never comes sooner than 55 ms, whatever is asked, and sometimes after 110. `Sleep(1)` is 14 ms, and 1 ms after `timeBeginPeriod(1)`; `timeSetEvent`
  holds 1 ms. `GetTickCount` goes in steps of 14 to 55 ms, `timeGetTime` of 1.
- Waiting for the blank is not a sleep: it left 15 to 19 % of the processor to another thread. Loading DirectDraw takes 270 ms and 350 KB.

**What a host for 9x should do:**

1. Tell the pictures of the display to the `Pacer` by a clock of its own: `timeBeginPeriod(1)` while something moves, one `timeSetEvent` for each
   `Pacer::request`, at the next step of a grid of 1/60 s, that posts a message. `Pacer::display(false)` with `SetTimer` gives 18 frames a second.
2. Say 60 Hz to `Pacer::monitor`. Nothing tells the real one, a wrong one only shows a picture twice, and no movement gets faster or slower.
3. Not wait for the vertical blank, and not load DirectDraw.
4. Choose the strip by `GetDeviceCaps(BITSPIXEL)`: 565 on 16 bits. (15 bits was not tried.)
5. Call `CreateThread` with a place for the number of the thread: the published contract asks for it in 9x, and without it no thread starts.

`uui-text-gdi` did not work here: `CreateFontW`, `GetTextMetricsW` and `GetTextFaceW` exist and fail with the error 120. It now goes to the narrow ones, and needs no `std`.
`uui-platform-win32` needs `std` and wide windows: it is not for 9x, and `poc/w95/src/app.rs` is the start of what would be.

## Movements: on, off, and left to the `Pacer`

Each movement four times, 1.5 s apart, each scene with a new `Pacer`. In a cell: **first picture after the input, end of the movement / frames / ms of a frame** (medians);
one number alone is what is there at once. "On" is with `hurry` never told, "off" is `uui.motion` off, "auto" is what a program gets when it sets nothing.

A first picture that comes early in "on" is of the press: the menu itself is seen at the second one, after 320 to 360 ms on a P100, and after 102 ms with movement off.

### Material, P100

| movement | on | off | auto, first time | auto, after it |
|---|---|---|---|---|
| menu: open menu | 57, 789 / 8 / 56 | 102 | 107, 769 / 5 / 80 | 57, 587 / 2 / 95 |
| menu: close | 111, 490 / 2 / 138 | 53 | 114, 309 / 2 / 56 | 53 |
| list of a select: open list | 43, 476 / 2 / 167 | 97 | 61, 502 / 2 / 172 | 97 |
| list of a select: close | 97, 485 / 2 / 132 | 40 | 98, 481 / 2 / 132 | 97, 464 / 2 / 132 |
| dialog: open dialog | 114, 1140 / 2 / 448 | 359 | 142, 1042 / 2 / 401 | 360 |
| dialog: close | 353, 478 / 1 / 111 | 111 | 352, 470 / 1 / 112 | 112 |
| expander: open expander | 22, 765 / 15 / 25 | 129 | 22, 764 / 15 / 25 | 22, 762 / 14 / 26 |
| expander: close expander | 41, 763 / 14 / 26 | 114 | 41, 771 / 15 / 24 | 41, 759 / 14 / 26 |
| side bar: close side bar | 252, 948 / 2 / 223 | 232 | 251, 818 / 2 / 227 | 232 |
| side bar: open side bar | 230, 971 / 2 / 245 | 254 | 230, 972 / 2 / 249 | 254 |
| tree: close branch | 195, 422 / 2 / 162 | 165 | 196, 609 / 2 / 163 | 165 |
| tree: open branch | 168, 741 / 2 / 191 | 193 | 167, 739 / 2 / 196 | 193 |
| tabs: tab | 41, 342 / 14 / 7 | 38 | 43, 340 / 14 / 6 | 41, 331 / 13 / 7 |
| switch: switch on | 13, 262 / 8 / 10 | 9 | 10, 264 / 8 / 10 | 13, 258 / 8 / 10 |
| switch: switch off | 10, 267 / 8 / 11 | 12 | 10, 256 / 8 / 11 | 10, 260 / 8 / 11 |
| hover: hover | 6, 222 / 7 / 9 | 9 | 6, 226 / 7 / 9 | 6, 228 / 7 / 9 |
| hover: leave | 9, 217 / 8 / 8 | 6 | 9, 207 / 7 / 8 | 9, 208 / 7 / 8 |
| list: wheel | 190, 1048 / 2 / 282 | 286 | 190, 860 / 2 / 282 | 285 |

### Material, P233

| movement | on | off | auto, first time | auto, after it |
|---|---|---|---|---|
| menu: open menu | 24, 764 / 25 / 12 | 43 | 45, 770 / 28 / 10 | 24, 423 / 4 / 10 |
| menu: close | 48, 265 / 2 / 60 | 23 | 48, 256 / 2 / 61 | 23 |
| list of a select: open list | 18, 337 / 3 / 60 | 41 | 26, 334 / 3 / 60 | 18, 328 / 3 / 60 |
| list of a select: close | 42, 263 / 2 / 59 | 17 | 42, 270 / 2 / 59 | 42, 255 / 2 / 58 |
| dialog: open dialog | 49, 850 / 3 / 179 | 154 | 61, 899 / 3 / 190 | 154 |
| dialog: close | 151, 210 / 1 / 48 | 48 | 48 | 48 |
| expander: open expander | 9, 756 / 24 / 10 | 55 | 9, 427 / 4 / 51 | 55 |
| expander: close expander | 17, 757 / 24 / 10 | 49 | 49 | 49 |
| side bar: close side bar | 107, 430 / 2 / 99 | 99 | 108, 605 / 3 / 98 | 99 |
| side bar: open side bar | 98, 629 / 3 / 105 | 109 | 109 | 109 |
| tree: close branch | 84, 320 / 2 / 72 | 71 | 84, 328 / 2 / 72 | 71 |
| tree: open branch | 72, 325 / 2 / 79 | 83 | 72, 330 / 2 / 81 | 83 |
| tabs: tab | 18, 330 / 19 / 3 | 16 | 18, 333 / 19 / 3 | 18, 335 / 19 / 3 |
| switch: switch on | 6, 249 / 15 / 4 | 4 | 4, 238 / 14 / 4 | 6, 236 / 14 / 4 |
| switch: switch off | 4, 242 / 14 / 5 | 5 | 4, 238 / 14 / 5 | 4, 238 / 14 / 5 |
| hover: hover | 3, 219 / 13 / 4 | 4 | 3, 207 / 13 / 4 | 3, 204 / 12 / 4 |
| hover: leave | 4, 217 / 13 / 3 | 2 | 4, 203 / 12 / 4 | 4, 219 / 13 / 4 |
| list: wheel | 81, 370 / 2 / 100 | 122 | 81, 373 / 2 / 101 | 122 |

### WinUI 3, P100

| movement | on | off | auto, first time | auto, after it |
|---|---|---|---|---|
| menu: open menu | 92, 407 / 2 / 110 | 113 | 155, 481 / 2 / 113 | 92, 413 / 2 / 110 |
| menu: close | 117, 165 / 1 / 36 | 36 | 117, 168 / 1 / 36 | 117, 170 / 1 / 36 |
| list of a select: open list | 120, 659 / 3 / 96 | 143 | 139, 680 / 3 / 97 | 120, 569 / 2 / 96 |
| list of a select: close | 150, 502 / 2 / 128 | 43 | 150, 498 / 2 / 128 | 44 |
| dialog: open dialog | 114, 574 / 1 / 453 | 455 | 140, 689 / 1 / 540 | 114, 577 / 1 / 452 |
| dialog: close | 450, 565 / 1 / 111 | 112 | 449, 568 / 1 / 111 | 112 |
| expander: open expander | 20, 659 / 3 / 121 | 145 | 25, 718 / 3 / 146 | 20, 436 / 2 / 98 |
| expander: close expander | 45, 447 / 2 / 135 | 126 | 126 | 126 |
| side bar: close side bar | 244, 480 / 1 / 226 | 232 | 245, 487 / 1 / 231 | 232 |
| side bar: open side bar | 230, 968 / 2 / 241 | 247 | 230, 969 / 2 / 244 | 246 |
| tree: close branch | 194, 373 / 1 / 170 | 174 | 194, 370 / 1 / 170 | 173 |
| tree: open branch | 176, 741 / 2 / 189 | 192 | 177, 735 / 2 / 189 | 192 |
| tabs: tab | 46 | 46 | 51 | 46 |
| switch: switch on | 8, 382 / 20 / 7 | 7 | 8, 380 / 20 / 7 | 8, 374 / 20 / 7 |
| switch: switch off | 8, 380 / 20 / 6 | 7 | 8, 372 / 20 / 6 | 8, 375 / 20 / 6 |
| hover: hover | 4, 97 / 6 / 4 | 4 | 4, 87 / 5 / 4 | 4, 90 / 5 / 4 |
| hover: leave | 4, 98 / 6 / 4 | 4 | 4, 90 / 5 / 4 | 4, 91 / 5 / 4 |
| list: wheel | 167, 742 / 2 / 196 | 229 | 169, 649 / 2 / 196 | 229 |

### WinUI 3, P233

| movement | on | off | auto, first time | auto, after it |
|---|---|---|---|---|
| menu: open menu | 40, 298 / 3 / 47 | 48 | 67, 326 / 3 / 47 | 48 |
| menu: close | 50, 250 / 2 / 54 | 15 | 16 | 16 |
| list of a select: open list | 51, 475 / 6 / 31 | 61 | 60, 470 / 4 / 50 | 61 |
| list of a select: close | 64, 206 / 2 / 36 | 19 | 19 | 19 |
| dialog: open dialog | 49, 638 / 2 / 246 | 195 | 60, 689 / 2 / 264 | 195 |
| dialog: close | 192, 242 / 1 / 48 | 48 | 192, 242 / 1 / 48 | 48 |
| expander: open expander | 9, 481 / 4 / 62 | 62 | 11, 485 / 4 / 62 | 62 |
| expander: close expander | 19, 253 / 2 / 50 | 54 | 56 | 54 |
| side bar: close side bar | 104, 301 / 2 / 97 | 99 | 104, 219 / 1 / 99 | 99 |
| side bar: open side bar | 98, 620 / 3 / 101 | 105 | 98, 652 / 3 / 104 | 105 |
| tree: close branch | 83, 307 / 2 / 73 | 74 | 83, 320 / 2 / 73 | 74 |
| tree: open branch | 75, 499 / 3 / 80 | 82 | 75, 335 / 2 / 83 | 82 |
| tabs: tab | 20 | 20 | 21 | 19 |
| switch: switch on | 3, 375 / 23 / 3 | 3 | 3, 381 / 23 / 3 | 3, 371 / 22 / 3 |
| switch: switch off | 4, 374 / 23 / 3 | 3 | 4, 370 / 22 / 3 | 4, 370 / 22 / 3 |
| hover: hover | 2, 90 / 6 / 2 | 2 | 2, 90 / 6 / 2 | 2, 84 / 5 / 2 |
| hover: leave | 2, 91 / 6 / 2 | 2 | 2, 86 / 5 / 2 | 2, 86 / 5 / 2 |
| list: wheel | 71, 505 / 3 / 88 | 98 | 72, 513 / 3 / 88 | 98 |

The theme 9x moves nothing but the switch.

- **Small things move well at both speeds:** a switch, a hover, the mark of a tab.
- **What is large is not seen to move on a P100:** two frames in half a second. It only comes later: a menu ends after 590 to 790 ms and not 100, a wheel step of a list after 860 to 1050 and not 286.
- On a P233 a menu, a dialog or a side bar has two to four frames of its own (the others in the table are of the ripple): still no movement.

### Does the `Pacer` alone leave the machine usable?

Half a minute of somebody who uses everything (`scenes:mixed`: pointer, menu, switch, dialog, expander, wheel, list), wait of a message for its turn, ms:

| | P100: 95 of 100 / most | thread in use | P233: 95 of 100 / most | thread in use |
|---|---|---|---|---|
| Material, on | 234 / 705 | 64 % | 92 / 351 | 47 % |
| Material, **auto** | 198 / 507 | 46 % | 69 / 188 | 29 % |
| Material, off | 208 / 510 | 45 % | 87 / 189 | 26 % |
| WinUI 3, on | 189 / 754 | 53 % | 61 / 350 | 34 % |
| WinUI 3, **auto** | 155 / 754 | 44 % | 51 / 219 | 23 % |
| WinUI 3, off | 150 / 580 | 40 % | 50 / 220 | 22 % |

**Yes, in constant use:** on a P100 it learns in the first menu (Material) or after five seconds, at the first expander (WinUI 3), and is then as good as off. The median wait is 0.2 ms in all. What is left is the cost of one paint: a dialog takes 440 to 560 ms with movement off too.

**Not with a menu now and then** (`scenes:later`), first picture and end, ms:

| | first menu | second, 3 s later | third, 30 s after it | fourth | fifth |
|---|---|---|---|---|---|
| Material, P100 | 103, 790 | 57, 582 | 57, 768 | 57, 589 | **102** |
| WinUI 3, P100 | 145, 458 | 93, 410 | 92, 414 | 92, 415 | 92, 416 |
| Material, P233 | 43, 763 | 24, 758 | 24, 762 | 24, 761 | 24, 413 |
| WinUI 3, P233 | 62, 314 | **48** | 39, 302 | **48** | **48** |

The `Pacer` wants three slow frames **in a row**. A menu has two, and then come quick ones, the ripple of its button or the menu that closes, and the count starts again. In WinUI 3 on a P100 it
never learned. Since change 5 below, which came after this table, quick frames forgive the slow ones only when there are 30 of them.

## opt-level

Is a release build all there is to it? No: every number here is of a release build, with LTO and one codegen unit. Between the levels, ms on a P100:

| | "s" | "s", and 3 in `uui-scene` and `uui-render-soft` | 2 | 3 |
|---|---|---|---|---|
| Material, a frame of the ring | 13.5 | 11.8 | 11.8 | 11.4 |
| Material, hover | 25.5 | 24.7 | 24.4 | 24.0 |
| Material, first picture of a menu | 108 | 105 | 103 | 101 |
| Material, first picture of a dialog | 142 | 140 | 138 | 136 |
| Material, a step of a list | 204 | 203 | 191 | 192 |
| w9x, first picture of a menu | 52 | 54 | 52 | 51 |
| w9x, a step of a list | 125 | 124 | 122 | 121 |
| `w95.exe` | 798 KB | 822 KB | 1,150 KB | 1,237 KB |

- From "s" to 3 there are 3 to 15 %. A better algorithm gave 3 times (the ring), and painting less gives 2 (below).
- `target-cpu=pentium` is not one more step: `i586-win9x.json` already has it, and `cargo` without it would write SSE2, which stops a Pentium. `pentium-mmx` would not run on a Pentium or a 486.
- "s" stays right for the size, with 2 for a program made for such machines. "s" and 3 in the two crates that paint gains in the arcs only.

## Where the time goes, and what was changed for it

Counted by the instructions themselves (`guest.py run --trace`), while each thing moves again and again, on a P100, without the ripple. Shares of the instructions of the program:

| Material | dialog | menu | expander |
|---|---|---|---|
| a frame | 360 to 540 ms, the whole window | 220 ms | 88 ms on average, 122 the usual one, **the whole window** |
| `Pixels::fill` (`uui-render-soft`) | 23 % | 14 % | **50 %** |
| `Pixels::end_group` (what fades) | 16 % | **24 %** | |
| `Material::elevate` (the shadow) | 20 % | 5 % | |
| `Pixels::veil` (the scrim) | 11 % | | |
| `Pixels::mask` and `Scene::mask` (text) | 9 % | 27 % | 6 % |
| `Row::new` and `blend_stroke` (round corners) | 2 % | 16 % | |
| `Font::glyph` (`uui-text-gdi`) | 4 % | | **18 %** |

In WinUI 3: the dialog `fill` 37 % and `veil` 36 %; the menu `shape::shadow` with its square roots 25 %, `fill` 16 %, `mask` 15 %; the expander `fill` 52 %, `veil` 13 %.

These five changes are in the engine since the end of that day; every table above is from before them. The pixels of every example in every theme are the same (`uui-bench hash`, 1,716 lines, with
movement, without, and in 16 bits), and the tests of `uui-core`, `uui-scene`, `uui-render-soft`, `uui-text-gdi` and `uui-docs` pass.

| | where | what |
|---|---|---|
| 1 | `uui-render-soft`, `Pixels::fill`, `veil32`, `unveil32` | the compiler writes a loop of 4 instructions for each pixel of a fill and 7 of a veil, also with 3: eight and four pixels at a time. In a group, two colours that were just mixed are not mixed again |
| 2 | `uui-core`, `Ui::run_layout`, a new `Widget::paints` | when a child moves, its parent is painted again whole, for what it may paint around it. `Flex`, `Flow`, `Stack` and `Spacer` paint nothing, and are often as large as the window |
| 3 | `uui-text-gdi`, `Font::glyph` | two searches in a tree for each letter: a table for ASCII |
| 4 | `uui-scene`, `shape::shadow` | the square root goes on from the pixel before, as in `elevate` |
| 5 | `uui-core`, `Pacer::end` | 30 quick frames, and not one, forgive the slow ones before them. It changes when things move, not how they look |

A frame on a P100, ms, with 1 to 4:

| | Material before | after | WinUI 3 before | after |
|---|---|---|---|---|
| expander opens | 88 | **46** | 100 | **64** |
| expander closes | 85 | **36** | 136 | **57** |
| side bar | 223 to 245 | **105 to 121** | 226 to 241 | **101 to 115** |
| a list glides | 283 | **107** | 166 | **87** |
| menu opens | 164 | 131 | 110 | 99 |
| dialog closes, the first picture | 353 | 274 | 449 | 367 |

**Care with 1:** the emulator counts instructions, and a real Pentium waits for its memory at every store. The gain there is smaller. That of 2 is of pixels that are not painted, and is real
anywhere: the usual frame of the expander goes from 410,400 pixels to 103,626.

With 5 as well, on a P100: the second menu of Material is there at once, in 85 ms and not 582, the fourth and the fifth too; in WinUI 3 the second still moves,
it closes at once, and the fifth opens at once, in 101 ms.

Without a patch:

- **An input paints what is fading elsewhere too** (the sweeping pointer above): the paint of an input could leave to the next frame what only moves.
- The ring of the 9x theme (`arc16`) still tests samples one by one: 10 ms for 484 pixels. `sweep16` with flat ends would do.

## What scrolls is moved (2026-12-24)

The tree tells what moved (`Ui::take_slides`), `poc/w95/src/app.rs` moves it with `ScrollDC` and paints only the rest. The tables above are from before; `slide:0` is their way. The same program both ways, `opt-level = 2`,
32 bits, `scenes:scroll+go-scroll`, `hurry:0`, medians in ms with paint and copy:

| | P100, painted whole | P100, **moved** | 486DX2-66 *, painted whole | 486DX2-66 *, **moved** | pixels copied |
|---|---|---|---|---|---|
| w9x, a step of a list | 69 | **35** | 196 | **101** | 174,296 → 68,644 |
| Material, a step | 118 | **55** | 333 | **165** | 366,976 → 30,920 to 52,808 |
| Material, a frame of its glide | 108 | **55** | 307 | **158** | 364,896 → about 40,000 |
| WinUI 3, a step | 97 | **27** | 271 | **87** | 369,444 → 18,888 to 43,164 |
| WinUI 3, a frame of its glide | 85 | **27** | 235 | **80** | 367,356 → about 36,000 |

- So `ScrollDC` works there. At rest, after a list went down and up again, the screens of the two ways are the same, in w9x and Material.
- Between the move and the paint, the strip that came in still shows what was there. Painted whole, the window shows the strips one after the other too. Neither has a second buffer.
- **The first frame of a glide after a pause** costs far more than those after it, moved or not: 156 ms in Material on a P100, with 54,000 pixels, and 200 painted whole. The cause was not looked for.

## Sources

The published contracts of the functions of Windows (kernel32, user32, gdi32, winmm) and of `IDirectDraw`, and what was measured here through them. The shape of the host comes
from `poc/janela`. The format of the floppy is the published FAT12. The names and
the calling convention of the functions the compiler asks of the C runtime, and the guess of a digit in the division of 64 bits, are prior knowledge. What is said of the emulator comes from its own documentation.
