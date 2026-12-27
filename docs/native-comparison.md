# Our themes against the native controls

Rule (Eric, 2026-12-24, changed on 2026-12-25): **the native controls are the yardstick, and a slowness that the user sees is a fault.** A difference that is only measured is accepted: Eric prefers it to complex adapters. On Windows 11 we are
not slower and stay so; on Windows 95 we are slower, and nothing more is built for it. Material may be a little slower than
our other themes, because it draws more (shadows). Measured on 2026-12-24 ("before", the engine of commit `68d5eba`) and again on 2026-12-25, after the fixes told in the end. In the evening of 2026-12-25 the
walk of the engine was made cheaper (cause 10) and Windows 95 and the w9x and Windows 10/11 themes on Windows 11 were measured again, with commit `d562d08` in the same rounds. A ratio is **ours / native**: below 1 we are faster.

## Where we stand

- **Windows 11: the rule is met** where both sides draw the same thing: w9x against the classic controls, and the Windows 10/11 theme against visual styles. Every scene is below 1, in a window and in memory. The
  nearest ones: a whole list of w9x in memory (0.88 to 0.96) and a list that opens in a window of its own (0.9 to 0.95, was 2.3 to 2.7). A step of the wheel in w9x is 0.4 (list), 0.2 (table) and 0.5 to 0.6 (tree); it was up to 1.7.
- **Windows 11, the other themes** draw something else than the classic controls (smooth text, round corners, a lit row), so the rule does not say much there. Against them they are above 1 in a wheel step of a tree (1.2 to 1.4),
  in the open list of iOS (1.5), and in memory in a whole list (1.2 to 1.4), a whole tree (1.0 to 1.2) and an open list (up to 3.1, that of iOS, with more than twice the pixels).
- **Windows 95: we are slower, and that is accepted.** With w9x small inputs are 1.2 to 2.5 times native (they were 1.9 to 3.6), what opens and closes 1.1 to 2.7, a wheel step of a list box 5.3 and of a list view 1.3, a whole form 2.4. A whole
  list or tree is 5.8 to 22 times what the card does, and 1.5 to 1.9 times what the processor would need for the native control. Faster only in filling and showing 500 rows of a list view or a tree (0.4 to 0.6), and in the wheel of the tree, which is
  not a fair comparison.
- **The walk of the engine alone** (all but the drawing) was above the whole native control in Windows 95 in most small inputs. Now it is below it in a bar, a menu, a combo box list and all whole paints but two, and still above in a press (1.3), a
  letter (1.3), a check box (1.7), and a list box, painted again (1.4) or scrolled (2.0).
- **Does anybody see it in Windows 95?** From the times of this page, w9x, a Pentium 233 / 100: a click or a letter 1 / 2 ms, a wheel step 3 to 5 / 7 to 11, a menu or a list that opens 5 / 11, a whole window painted again 36 to 48 / 83 to 112, and one that opens, made and painted, 68 to 91 / 157 to 211. Only the last
  two may be seen: when a window opens, is uncovered or changes its size. These are the instructions of the emulator turned into time; a real machine is slower, above all in the copy to the card.
- **GDI is not the answer:** it was tried three times, helps mostly whole windows, and was dropped with the adapter it asks for (`tecnica-de-desenho.md` §3.2).

## What is compared and how

The same screens on both sides: a form (buttons, check boxes, radio buttons, fields, combo boxes, progress bars, group boxes), and a list, a
table and a tree of 500 rows, with the same rectangles, font, texts and heights of rows. The native controls are created and
timed only through their published interface; nothing of what they draw is kept.

| | Windows 11 | Windows 95 |
|---|---|---|
| program | `crates/uui-bench/examples/native.rs` and its sides | `poc/w95/versus.sh` (on disk only) |
| native side | `classic`: user32 and comctl32 without visual styles; `themed`: comctl32 version 6 | user32 and comctl32 4.72 |
| time | from the input to the end of `GdiFlush` (window); only the paint, `WM_PRINT` or ours, in an image in memory (memory) | the same, in instructions: 400,000 a millisecond, about 7 times a Pentium 233 |
| our build | release (`opt-level = "s"`), and `dll` (2) where told | `opt-level = 2`, and `"s"` where told |
| machine | i5-14600KF, only its fast cores | Rust-DOS, 32 bits, card S3 Trio64 |

Movements are off in our themes: each input is one paint.

**Conditions that change the result, Windows 11.** Both sides have them:

- **No throttling.** Windows slows down a process that is not in front, on and off. The first measures were a mix of two speeds, and gave us 2.6 in
  a list and 2.2 in a tree. The programs now ask not to be slowed (`SetProcessInformation`), as a program in front is not.
- **A desktop of their own,** never shown, where no other program lives. On the desktop of the user each message of a native control cost 2 to 6 times
  more, which is not drawing: a letter was 0.1 there and is 0.3 to 0.4 here.
- **The windows are layered, with no opacity, off every screen.** The system draws nothing of a plain window that is off the screens.
- **The other programs of the machine.** Between 43 and 100 % of the processors were busy during the measures, and nearly every side ran at two speeds about 1.7 times apart.
  The driver refuses a ratio of medians then. The tables have the ratio of the lowest 10th percentiles of 7 rounds, which both sides reach
  when nobody disturbs them. It repeated well. The ranges are of separate runs. Those of "before" are of 9 (window) and 8 (memory) for w9x, 3 and 2 for
  the Windows 10/11 theme, 2 for `opt-level = 2` and for the popup in its own window; how many there are now is told at each table.

**What is still not the same work:**

- Part of a native input is messages and focus, not drawing. The memory table is the one of drawing alone.
- The native list box is scrolled by `LB_SETTOPINDEX`, because it answers the wheel with a timer and a slide.
- The native tree has no dotted lines, because ours draws none.
- With visual styles, a button and a progress bar change later, by themselves: 0 pixels had changed when the call was back.
- The time is of a combo box list, not of a menu, on Windows 11.

## Windows 11: w9x against the classic controls

Times in us, the lowest 10th percentiles of a run on a loaded machine; the ranges are of all the runs (6 in a window, 6 in memory).

| window | native | ours | **ratio** | before |
|---|---|---|---|---|
| form, made and painted | 11,626 | 1,923 | **0.14 to 0.16** | 0.13 to 0.17 |
| form, painted again | 3,456 | 495 | **0.13 to 0.14** | 0.13 |
| button pressed | 93 | 25 | **0.20 to 0.21** | 0.20 to 0.21 |
| button released | 95 | 25 | **0.20 to 0.23** | 0.21 to 0.23 |
| check box toggled | 90 | 35 | **0.36 to 0.38** | 0.39 to 0.42 |
| a letter in a field | 72 | 19 | **0.24 to 0.37** | 0.33 to 0.41 |
| progress | 25 | 23 | **0.65 to 0.69** | 1.0 to 1.2 |
| list of a combo box | 253 | 66 | **0.28 to 0.32** | 0.28 to 0.35 |
| the same, in a window of its own | 205 | 176 | **0.91 to 0.95** | 2.3 to 2.7 |
| wheel, list | 150 | 55 | **0.37 to 0.40** | 1.1 to 1.2 |
| wheel, table | 286 | 64 | **0.22 to 0.23** | 0.6 to 0.7 |
| wheel, tree | 161 | 81 | **0.50 to 0.54** | 1.4 to 1.7 |

The ratios are of the lowest of all the rounds of a side, so they are not always those of the two times beside them.

| only the paint, in memory | native | ours | **ratio** | before |
|---|---|---|---|---|
| form | 1,408 | 325 | **0.22 to 0.23** | 0.21 to 0.25 |
| button | 22 | 4.7 | **0.21 to 0.23** | 0.23 |
| check box | 24 | 4.4 | **0.18 to 0.20** | 0.20 |
| field | 17 | 5.8 | **0.32 to 0.36** | 0.35 to 0.36 |
| progress | 20 | 6.0 | **0.31 to 0.33** | 0.32 to 0.34 |
| list of a combo box | 57 | 17 | **0.30 to 0.48** | 0.55 to 0.61 |
| list | 171 | 106 | **0.88 to 0.96** | 1.4 to 1.6 |
| table | 391 | 152 | **0.37 to 0.40** | 0.5 to 0.7 |
| tree | 177 | 109 | **0.78 to 0.79** | 1.2 to 1.3 |

**After the cheaper walk** (2 runs of 7 rounds, `d562d08` in the same rounds; times are 10th percentiles in us, the ratio of the lowest of each side):

| | window: before | now | **ratio** | memory: before | now | **ratio** |
|---|---|---|---|---|---|---|
| form | 456 to 462 | 457 to 461 | **0.14** | 278 to 292 | 279 to 292 | **0.22 to 0.23** |
| button pressed | 16.9 to 17.1 | 16.8 | **0.20** | 4.3 to 4.5 | 4.3 to 4.6 | **0.21 to 0.22** |
| check box | 32 to 33 | 32 | **0.37 to 0.38** | 4.0 to 4.2 | 3.7 to 3.9 | **0.17 to 0.18** |
| field | 16.0 to 16.3 | 15.5 | **0.25** | 5.3 to 5.5 | 5.1 to 5.3 | **0.32 to 0.33** |
| progress | 14.4 to 14.7 | 13.8 to 13.9 | **0.65** | 5.5 to 5.9 | 5.7 to 5.9 | **0.32 to 0.34** |
| list of a combo box | 56 to 58 | 54 to 56 | **0.28 to 0.31** | 16.1 to 16.6 | 15.3 to 16.1 | **0.45 to 0.46** |
| list: wheel, whole paint | 48 to 49 | 51 to 52 | **0.42** | 97 to 102 | 94 to 97 | **0.96** |
| table: wheel, whole paint | 55 to 57 | 58 | **0.25** | 140 to 147 | 133 to 137 | **0.35 to 0.37** |
| tree: wheel, whole paint | 48 to 49 | 51 to 52 | **0.56** | 99 to 103 | 96 to 100 | **0.77 to 0.79** |

- The walk is a small part of the time on this machine, so there is little to see: up to 8 % less, and nothing in a whole form.
- **A wheel step in a window is 3 to 7 % slower, on purpose:** what is painted next is not moved any more, so that no pixel is seen with what was there before (cause 11).
- The Windows 10/11 theme did the same against visual styles: 0 to 6 % less, a wheel step 2 to 7 % more, and the ratios of the table below, but for the open list in memory, 0.65 (the native one took 57 us and not 95).

**With strips of 256 KB** in place of 64 KB (3 runs of 3 rounds, by turns with commit `43b9be4`; the lowest 10th percentiles, us): a form painted again 458 to 291 (**0.09** times native), a first paint 1,551 to 1,388 (0.10), a list of a combo box
56 to 49 (0.24), a wheel step of a list 52 to 45 (**0.36**), of a table 58 to 49 (0.21) and of a tree 51 to 44 (**0.48**). Small inputs did not change. The other tables of this page are from before it. It costs up to 256 KB of memory for each thread that has windows.

`opt-level = 2` in place of `"s"` was measured before the fixes only: 15 to 25 % less in most paints in memory, about 10 % in a window.

## Windows 11: the Windows 10/11 theme against visual styles

One run of 7 rounds.

| | window: native | ours | **ratio** | before | memory: native | ours | **ratio** | before |
|---|---|---|---|---|---|---|---|---|
| form, made and painted | 19,649 | 1,966 | **0.09** | 0.08 to 0.10 | | | | |
| form, painted again | 4,386 | 538 | **0.12** | 0.11 to 0.13 | 2,128 | 352 | **0.17** | 0.16 to 0.17 |
| button pressed | 74 | 20 | not comparable (0.3) | 0.2 to 0.3 | 37 | 6.1 | **0.16** | 0.17 |
| button released | 86 | 21 | not comparable (0.2) | 0.2 to 0.3 | | | | |
| check box | 92 | 35 | **0.41** | 0.43 to 0.50 | 35 | 6.5 | **0.18** | 0.18 |
| field | 89 | 18 | **0.21** | 0.30 to 0.33 | 36 | 6.6 | **0.18** | 0.18 to 0.19 |
| progress | 32 | 16 | not comparable (0.5) | 0.9 to 1.0 | 14 | 6.5 | **0.45** | 0.44 to 0.46 |
| list of a combo box | 620 | 101 | **0.17** | 0.15 to 0.20 | 95 | 39 | **0.41** | 0.55 to 0.57 |
| the same, in a window of its own | 620 | 334 | **0.56** | 1.4 | | | | |
| list: wheel, whole paint | 208 | 98 | **0.50** | 0.8 to 1.0 | 266 | 104 | **0.39** | 0.52 to 0.53 |
| table: wheel, whole paint | 779 | 99 | **0.14** | 0.20 to 0.28 | 2,331 | 154 | **0.07** | 0.08 |
| tree: wheel, whole paint | 163 | 99 | **0.68** | 1.25 to 1.8 | 226 | 112 | **0.50** | 0.64 |

The popup in its own window is from before its image was kept too.

## Windows 11: the other themes

The lists have the rows of w9x here (17, 17 and 16 pixels), so that each theme shows and scrolls the same. Their own rows are of 26 (macOS), 44 (iOS),
40 / 32 (WinUI 3), 56 / 48 (Material) and 40 (dense): fewer rows to paint, more pixels in a step. One run of 5 rounds each (7 for dense), with w9x and the classic controls in the same rounds. The numbers are **times the classic controls**, with
**times our w9x** in brackets; w9x itself is faster now, so its column grows where the others gained less.

| window | macOS | iOS | WinUI 3 | Material | Material dense |
|---|---|---|---|---|---|
| form, made and painted | 0.16 (1.1) | 0.22 (1.5) | 0.19 (1.3) | 0.18 (1.3) | 0.19 (1.2) |
| form, painted again | 0.17 (1.2) | 0.24 (1.7) | 0.19 (1.4) | 0.17 (1.2) | 0.16 (1.2) |
| button pressed | 0.22 (1.1) | 0.33 (1.6) | 0.26 (1.2) | 0.33 (1.6) | 0.28 (1.4) |
| button released | 0.22 (1.1) | 0.34 (1.6) | 0.25 (1.2) | 0.32 (1.5) | 0.29 (1.4) |
| check box toggled | 0.43 (1.2) | 0.56 (1.5) | 0.44 (1.2) | 0.72 (1.9) | 0.47 (1.3) |
| a letter in a field | 0.30 (1.2) | 0.29 (1.1) | 0.29 (1.1) | 0.29 (0.8) | 0.30 (1.2) |
| progress | 0.65 (1.0), was 3.2 | 0.63 (0.9), was 4.0 | 0.60 (0.9), was 3.9 | 0.63 (0.9), was 1.9 | 0.63 (0.9), was 2.0 |
| list of a combo box | 0.76 (2.5) | **1.5** (4.9), was 1.6 | 0.90 (3.3) | 0.80 (2.7) | 0.76 (2.5) |
| wheel, list | 1.0 (2.6), was 2.1 | 0.87 (2.3), was 1.6 | 0.89 (2.4), was 1.8 | 0.95 (2.4), was 1.8 | 0.93 (2.4), was 2.0 |
| wheel, table | 0.47 (2.1) | 0.53 (2.3) | 0.43 (1.8) | 0.44 (1.9) | 0.42 (1.9) |
| wheel, tree | **1.4** (2.7), was 2.8 | **1.2** (2.3), was 2.1 | **1.2** (2.3), was 2.5 | **1.3** (2.4), was 2.6 | **1.2** (2.5), was 2.7 |

| only the paint, in memory | macOS | iOS | WinUI 3 | Material | Material dense |
|---|---|---|---|---|---|
| form | 0.32 (1.4) | 0.50 (2.2) | 0.34 (1.5) | 0.29 (1.3) | 0.28 (1.3) |
| button | 0.29 (1.3) | 0.71 (3.2) | 0.36 (1.7) | 0.46 (2.1) | 0.40 (1.8) |
| check box | 0.32 (1.7) | 0.51 (2.7) | 0.39 (2.1) | 0.34 (1.9) | 0.32 (1.7) |
| field | 0.50 (1.5) | 0.67 (2.0) | 0.54 (1.6) | 0.44 (1.4) | 0.42 (1.2) |
| progress | 0.30 (0.9) | 0.28 (0.8) | 0.22 (0.7) | 0.26 (0.8) | 0.25 (0.8) |
| list of a combo box | **1.6** (3.3), was 1.8 | **3.1** (6.5), was 3.3 | **2.1** (4.4), was 2.4 | 0.9 (3.0), was 2.0 | **1.2** (2.6), was 1.8 |
| list | **1.4** (1.5), was 1.9 | **1.3** (1.3), was 1.3 | **1.2** (1.3), was 1.5 | **1.2** (1.3), was 1.6 | **1.2** (1.3), was 1.5 |
| table | 0.53 (1.4) | 0.58 (1.4) | 0.49 (1.3) | 0.47 (1.3) | 0.49 (1.3) |
| tree | **1.2** (1.5), was 1.7 | **1.1** (1.4), was 1.1 | 1.0 (1.3), was 1.2 | **1.1** (1.4), was 1.4 | **1.1** (1.4), was 1.3 |

An open list is higher in these themes (142 pixels in macOS, 202 in WinUI 3, 264 in iOS and 304 in Material, against 110), so that row is not the same number of pixels.

## Windows 95

Times in us at 400,000 instructions a millisecond, medians of 3 rounds. The rounds of ours differ by less than 1 %; the native ones up to 10 % in the
paint of the whole form, and the whole paint of the tree was 284 in four runs and 390 in one.

**Two ratios.** "Card" is what was measured on the screen: there the card fills, moves and writes text, and the emulator counts nothing for it (a fill of 750 x 530
costs the same 5.8 us as one of 100 x 20). "Processor" is the native control painted by `WM_PRINT` in memory, and its copy. A real
machine is between the two. **Do not turn the native times into those of a real machine:** they have no time of the card. Ours may be, because the processor does nearly all of it.

| | native | w9x, first | w9x, `d562d08` | w9x now | **card**, first | `d562d08` | **now** | **processor**, now |
|---|---|---|---|---|---|---|---|---|
| form, made and painted | 5,203 | 11,204 | 11,321 | 11,044 | 2.2 | 2.2 | **2.1** | - |
| form, painted again | 2,656 | 6,371 | 6,523 | 6,246 | 2.4 | 2.5 | **2.4** | **1.2** |
| button pressed | 38 | 132 | 114 | 95 | 3.4 | 3.0 | **2.5** | **1.5** |
| button released | 45 | 136 | 118 | 100 | 3.0 | 2.6 | **2.2** | **1.5** |
| check box toggled (2 paints) | 61 | 342 | 219 | 155 | 5.6 | 3.6 | **2.5** | **1.1** |
| a letter in a field | 49 | 195 | 135 | 93 | 4.0 | 2.8 | **1.9** | **1.0** |
| progress | 64 | 200 | 119 | 83 | 3.1 | 1.9 | **1.3** | **0.7** |
| combo box list opens / closes | 350 / 313 | 811 / 405 | 770 / 394 | 655 / 359 | 2.3 / 1.3 | 2.2 / 1.3 | **1.9 / 1.1** | - |
| menu opens / closes | 280 / 151 | 970 / 493 | 896 / 463 | 722 / 401 | 3.5 / 3.3 | 3.2 / 3.1 | **2.6 / 2.7** | - |
| list box, painted again | 272 | 6,645 | 6,188 | 5,913 | 24 | 23 | **22** | **1.9** |
| list box, wheel | 85 | 2,049 | 701 | 577 | 24 | 8.2 | **6.8** | - |
| list view, made and filled | 22,723 | 14,297 | 13,608 | 12,928 | 0.6 | 0.6 | **0.6** | - |
| list view, painted again | 1,205 | 8,006 | 7,416 | 7,016 | 6.6 | 6.2 | **5.8** | **1.5** |
| list view, wheel | 529 | 2,564 | 1,008 | 860 | 4.8 | 1.9 | **1.6** | - |
| tree, made and filled | 21,686 | 10,245 | 9,782 | 9,685 | 0.5 | 0.5 | **0.4** | - |
| tree, painted again | 283 | 5,810 | 5,370 | 5,164 | 20 | 19 | **18** | **1.5** |
| tree, wheel | 2,364 | 2,049 | 731 | 623 | not comparable (0.9) | (0.3) | not comparable (0.3) | - |

"Now" and `d562d08` are two rounds of each, less than 1 % apart (a press 5 %: two builds of the same code differ as much). The native times are those of the first measure; two new rounds gave the same, but for the whole paint of the list view, 1,205 and about
2,340. The processor ratios of the small controls are the old ones, less the time that was gained.

**The walk alone:** the same inputs with a target that draws nothing, so events, tree, state, layout, sizes and colours of the theme and measures of text. About 23 of each input is Windows itself (the DC and `GdiFlush`). us, and times the whole native control:

| | native | w9x, `d562d08` | **w9x now** | macOS | Material |
|---|---|---|---|---|---|
| form, painted again | 2,656 | 853 | **580 (0.2)** | 719 to 546 | 738 to 547 |
| button pressed / released | 38 / 45 | 67 / 68 | **51 / 53 (1.3 / 1.2)** | 67 to 55 | 80 to 57 |
| check box toggled | 61 | 166 | **103 (1.7)** | 165 to 116 | 180 to 123 |
| a letter | 49 | 106 | **63 (1.3)** | 94 to 65 | 94 to 65 |
| progress | 64 | 76 | **40 (0.6)** | 75 to 40 | 74 to 39 |
| combo box list opens / closes | 350 / 313 | 280 / 120 | **165 / 85 (0.5 / 0.3)** | 452 to 214 | 1,004 to 549 |
| menu opens / closes | 280 / 151 | 380 / 170 | **207 / 109 (0.7 / 0.7)** | 477 to 230 | 934 to 463 |
| list box, all / wheel | 272 / 85 | 696 / 296 | **389 / 169 (1.4 / 2.0)** | 1,250 / 825 to 488 / 438 | 954 / 633 to 388 / 385 |
| list view, all / wheel | 1,205 / 529 | 1,030 / 384 | **616 / 231 (0.5 / 0.4)** | 1,556 / 923 to 696 / 494 | 1,140 / 690 to 551 / 418 |
| tree, all / wheel | 283 / 2,364 | 508 / 285 | **298 / 174 (1.1 / 0.1)** | 1,127 / 789 to 381 / 426 | 1,006 / 589 to 358 / 372 |

- **Processor, small controls:** the paint of the control in memory (button 49, check box 51, field 70, bar 87) and the time of our own copy of that place. It has no messages, so the true ratio is a little lower.
- **The step of the tree is not a win.** It is three `WM_VSCROLL` of one line, without dotted lines. It costs 8 whole paints of the same tree; with its drawing off it costs 70 us, so the cost is
  in how it draws while it scrolls, and `TVM_SETSCROLLTIME` of 0 does not change it. With one paint of all in the end it is 1,276, and ours is then 0.5 times that (it was 1.6).
- **The build is already the fast one.** `opt-level = 2` is used here; with the `"s"` of the release profile we were 1.2 to 1.7 times slower still, before the fixes.
- `WM_PRINT` leaves out the labels of the form.

**The other themes, times the native controls ("card").** Lists with the rows of the native ones (13, 14 and 16 pixels; Material does not go below 17). In brackets, `d562d08`.

| | macOS | iOS | WinUI 3 | Material | Material dense |
|---|---|---|---|---|---|
| form, painted again | 4.8 (4.9) | 8.2 (8.2) | 6.7 (6.8) | 4.0 (4.1) | 4.0 (4.1) |
| button pressed | 3.6 (4.0) | 5.3 (5.8) | 5.4 (5.8) | 8.9 (9.4) | 8.9 (9.4) |
| check box toggled | 5.8 (6.7) | 20 (21) | 7.1 (7.8) | 11 (12) | 9.8 (11) |
| a letter in a field | 3.8 (4.4) | 2.7 (3.2) | 3.2 (3.7) | 2.2 (2.8) | 2.2 (2.8) |
| combo box list opens | 13 (15) | 35 (41) | 26 (30) | 11 (12) | 9.7 (11) |
| menu opens | 14 (17) | 35 (41) | 20 (23) | 12 (13) | 11 (12) |
| progress | 1.4 (1.9) | 1.3 (1.8) | 1.0 (1.5) | 1.3 (1.9) | 1.3 (1.9) |
| list, painted again / wheel | 24 / 20 (31 / 32) | 26 / 27 (28 / 37) | 22 / 17 (24 / 25) | 21 / 17 (27 / 27) | 21 / 17 (27 / 27) |
| table, painted again / wheel | 6.4 / 3.6 (8.0 / 5.6) | 6.7 / 4.4 (7.2 / 6.6) | 5.8 / 3.1 (6.2 / 4.5) | 5.3 / 2.6 (6.6 / 4.8) | 5.5 / 3.0 (6.8 / 5.1) |
| tree, painted again | 20 (27) | 21 (22) | 18 (20) | 19 (25) | 19 (25) |

A step of the tree is 0.6 to 0.8 there (0.9 to 1.2).

Where their time went before that, from the instructions counted by function: in the open list of macOS, masks 28 % and the shadow 17 %; in that of WinUI 3, masks 22 %,
translucent layers 18 % and the shadow 11 %; in a wheel step, masks of smooth text 58 % (macOS) and 44 % (Material).

## The causes, and what is left

**Gone or smaller** (2026-12-24 and 25). The numbers are those of the first report.

- **1. A wheel step on Windows 11: too many small copies.** The call costs, not the pixels: a copy of 16 x 16 pixels takes 7 to 10 us, one of 256 x 64 only 10 to 14. We made 11 in w9x, now 3: only the thumb of the bar, no row for the
   pointer in a theme that does not light rows, and strips as high as their 64 KB allow. In Windows 10/11 a strip one pixel wide is still there, in one copy.
- **2. A whole list or tree: the background was painted twice.** The frame is painted only around the view, and in the strips a background only around the fill over it.
- **3. A popup in a window of its own.** The window of a popup that closed waits hidden for the next one, with its image up to 256 KB, and what is opaque is painted once. Without the image, which was tried first, it was 1.2 times native: making an image again and
   touching its memory for the first time took 40 to 60 us of 250.
- **5. A wheel step on Windows 95:** the damage of cause 1. 2,049 to 701 us in the list box.
- **6. Small inputs on Windows 95:** only the box, the text or the part of a bar that changed is painted (a check box 882 pixels, not 9,984; a letter 375, not 4,466; a step of a bar 1,344, not 8,832), and the nodes outside it are skipped.
- **10. The walk of the engine**, for every theme and host (evening of 2026-12-25). It went to 53 to 78 % in the inputs of w9x, and to 34 to 76 % in whole paints of w9x, macOS and Material. What was asked again and again is kept or not asked: sizes and lines of the theme, the fade of a state when nothing
   fades, children and hits by their bounds, the advances of ASCII, the layout after a change that keeps the size; a shape that is all inside one clip of a round frame goes on whole; the shadows of the themes divide less. The pixels are the same in every example and theme, in 10 ways of
   painting, and in 4,725 random walks against `d562d08`, but for a scroll bar of w9x or 3.11 too small for its arrows, which went past it. Memory: -2 to +4 KB in the bench. The program for Windows 95 went from 1,210 to 1,154 KB, the page from 1,574 to 1,579.
- **11. Pixels seen with what was there before, in a step of the wheel on Windows:** the row under the pointer and the thumb were moved with the rest and then painted. They are left out of the move now. It costs 2 to 3 us a step.

**Left:**

- **4. Whole paints on Windows 95: every pixel is written by us and then copied.** 4,972 of the 6,246 us of the form are paint (557 of them the walk) and 1,257 the copy. For the native controls the card fills, and the emulator counts nothing for it. See the trial below.
- **6. Small inputs on Windows 95** are still 1.3 to 2.5 times native. Of the 95 us of a press, about 23 are Windows (the DC and `GdiFlush`), 28 the walk, 28 the drawing of the whole button, 16 the copy of 2,573 pixels; the native control writes a few lines on the card. A click
   on a check box paints twice.
- **7. Menus and lists on Windows 95:** what opens is painted with what is around it. Not painting what a popup covers was tried when it opens, and cost as much as it saved.
- **8. The other themes, in a step of a tree or a list and in whole lists:** smooth text, mixed pixel by pixel, where the classic controls write letters of one bit; and the row under the pointer, painted where it was and where it is. An open list of iOS or
   WinUI 3 has a shadow and round corners too, and about twice the pixels.
- **9.** The form of w9x on Windows 95, 2 % slower after the first fixes, is 2 % faster than at the start.
- **12. What the walk still has**, by the instructions of w9x: a whole list is mostly the rows (theme, text and measures of each), a wheel step paints three rectangles and goes through the tree for each. A press makes three deliveries of events and two searches for what is under
   the pointer, a click on a check box six and three.
- **13. The fill of the renderer runs at two speeds**, 2.5 times apart, in different builds of the same code on Windows 11, whatever the change; the addresses of the buffers do not matter. How the loop falls in the program is the likely cause; it was not proved. A real window may have it.

**The strip is not cleared any more** (2026-12-25, night): after a small paint the strip was made longer again, which cleared all of it, to be painted over. Windows 95, w9x, us, against the table above: wheel step of a list 577 to 450 (5.3 times native),
of a table 860 to 702 (1.3), of a tree 623 to 465; a menu that opens 722 to 660 (2.4); a step of a bar 83 to 77 (1.2). The rest is the same. The strips stay of 64 KB there: larger ones gain nothing.

**Texts go to the renderer whole** (2026-12-27, `docs/windows-95.md`). Windows 95, w9x, us, the last commit before it and now: the form painted again 6,252 to 5,654; the list 6,039 to 4,892; the table 6,990 to 5,741, a wheel step 711 to 563
(**1.07** times native); the tree 5,164 to 4,495; a list that opens 660 to 569 (1.6); a menu 686 to 629 (1.6). A letter typed and erased takes 3 to 4 us more.
The wheel step of a list was 658 in that commit and not 450: since the lists of Material were completed it looked at all the items three times, to know whether one has a second line. The answers are kept with the items now: 442 (5.2). With more
items it was worse, on every system.

**A trial of large fills by GDI (2026-12-25, thrown away).** In a copy of the renderer, the list of what is drawn was put in cells of 64 x 16; rectangles of four cells or more of one colour went to the screen with `ExtTextOut`, and only the rest was
painted in strips and copied. The pixels were the same in every example and theme. Windows 95, w9x, us:

| | native | now | with the fills | card | pixels painted and copied |
|---|---|---|---|---|---|
| list box, painted again | 272 | 6,186 | **4,176** (-32 %) | 15 | 397,500 to 89,088 |
| tree, painted again | 283 | 5,366 | **3,201** (-40 %) | 11 | 397,500 to 89,088 |
| list view, painted again | 1,205 | 7,415 | **6,481** (-13 %) | 5.4 | 397,500 to 199,680 |
| list box, wheel | 85 | 701 | 608 (-13 %) | 7.2 | 13,860 to 5,592 |
| form, painted again | 2,656 | 6,513 | 7,804 (+20 %) | 2.9 | 397,500 to 299,264 |
| combo box list / menu opens | 350 / 280 | 770 / 896 | 843 / 935 | 2.4 / 3.3 | |

- It pays where there is a lot of one colour, and costs where there is not: a form has no large empty places, so it would have to stay as it is (one look at the cells tells). Cells of 16 x 8 were worse in all but the table and the wheel.
- The trial looks through all of the list for each piece that is left, so something better than this can be made; but with three fourths of the pixels gone, two thirds of the time of a list are still there. That is the walk, the list of
  what is drawn and the letters. **So fills alone do not meet the rule in Windows 95.** They take a list and a tree to 0.9 to 1.3 times what the processor needs for the native control, and still to 11 to 15 times what the card does.
- To get near the card, the letters have to go straight to the screen too, which is the GDI renderer once planned in `tecnica-de-desenho.md`. That was measured in the trial straight to the window, told there in §3.2: a list 3.0 and a form 0.9 times native. It was dropped. On a real card the native times are higher than here, since fills and letters are not free there.

`opt-level = 2` for the renderer is a separate choice: about 10 % in a window, for a larger file (the w9x and all the other themes with it go from 1.2 to 1.9 MB with the `dll` profile, part of it because that one unwinds).

## How to run it

```sh
cargo build --release -p uui-bench --examples
cargo build --profile dll -p uui-bench --examples                              # only for the sides with "dll"
export UUI_CPUS=FFF                                                            # only the fast cores of a machine with two kinds
target/release/examples/native rounds=7 way=window classic w9x "w9x dll"       # way=memory: only the paint
target/release/examples/native rounds=7 way=window themed w10
target/release/examples/native rounds=7 way=window classic w9x "macos rows"    # rows: with the rows of w9x
target/release/examples/native_ours w9x split                                  # where our time goes

poc/w95/versus.sh /d/tmp/w95-versus "w9x w9x.s macos.rows" 400000 2            # Windows 95; needs the emulator, see poc/w95/README.md
poc/w95/one.sh out.txt ours95 theme:w9x way:walk n:20                          # the walk alone; rows:9x with the other themes
```

- Two or three sides in each run. With nine, the first and the last ones got the quiet moments of the machine and the ratios were wrong by half.
- Three sides and 7 rounds are 21 programs of 2 to 3 seconds: about a minute when the machine is free, 3 to 5 with the load it had.
- Read "of the best". The medians are told too, and refused when the rounds fall in two groups.
- `UUI_ECO=1` measures a throttled process and `UUI_DESKTOP=user` the desktop of the user, to see how much they change.
- In Windows 95 a side takes 30 to 40 seconds. The load of the machine does not matter there.

## Limits

- `uui-bench` in a build with the slow fill (cause 13) says 2.5 times more for a whole paint of the same engine. Compare two versions in more than one format (`32`, `canvas`, `565`) before believing it. In 565, with neither slow, the cheaper walk is 0.91 (median of 114
  operations; the worst 1.01, whole paints of 500 components 0.74 to 0.78).
- One machine, one version of Windows 11, one emulator. No Windows between 95 and 11 was measured.
- The emulator gives every instruction the same cost: no cache and no slow memory of a card.
- The Windows 95 comparison left out 16 bits and hover this time; an earlier run in 16 bits gave nearly the same ratios.
