# Looks decided for every theme together

Decided by Eric on a mockup with eight systems side by side (2026-12-28). A control that existed in a system keeps the look
and the dimensions it had there; what is here is for the components that did not. The reference image, with every theme, is
`crates/uui-docs/tests/reference/kinds-light.png` (and `kinds-dark.png`).

## Buttons

| kind | what it is |
|---|---|
| standard | the push button of the system. It is the default. Material has none, and draws the outlined one |
| elevated | as in Material: light, with the relief or the shadow of the theme, and a label in the accent |
| filled | the accent, flat |
| tonal | the accent softened, flat |
| outlined | the colour of the contents and a line, flat |
| text | nothing at rest |

- An icon button is one of these without the text: filled, tonal, outlined, or standard, which is the one of text, with the
  same answer to the pointer and to a press. There is no elevated icon button.
- In 3.11 and 9x a press changes the relief and never the colour. A flat button goes down, as the one of text does, and
  only that one answers to the pointer. In the other themes a press changes the colour, as in the button of each system.
- In 3.11 the shade of the relief is a darker tone of the face.
- The text of the filled button is bold in 9x; in 3.11 all of them are.
- In iOS the text of the standard and of the outlined one is black, and not in the accent as in Cupertino.

- The outline of the focus is **around** a button, clear of it, in every theme from XP on; in 3.11 and 9x it is the dotted one,
  inside (Eric, 2026-12-28). That goes for every kind of button, the icon ones, the floating ones, chips, segments and each half of a
  split button. In 10/11 it is a black line of 2, for the dots do not go around a round corner. `Part::PushButton`, the button of a
  program that has a window of its own, keeps it inside: the window would cut it.

## Switch

Never a check box. In the Windows themes it is a box with a block that slides in it: square corners in 3.11 and 9x, those
of the theme in the others. WinUI, macOS, iOS and Material have their own.

## Navigation

- The rail and the side bar are one light surface, apart from the contents, with a line at the end. It is `#F3F3F3`, a
  neutral grey, in the Windows themes; macOS and iOS have theirs.
- The chosen item has the accent, as each system does it: softened behind it, with the icon in the full one (3.11, 9x,
  XP-like, 7-like); a mark at its side and the icon (10/11, WinUI); the icon and the label (macOS, iOS).

In macOS a button has the sizes of the system and never those of Material: 20, 24, 28 and 36 high, the last two in capsules, with the
label of 13 points in all of them; `Large` and `XLarge` are both 36, the second one wider. A split button is one button with a line in it.
A floating button is a capsule of 36, 44 or 52. In the dark scheme the light kinds are lighter than the window.

A split button is one button with a line in it, as in WinUI 3, in every theme of Windows and in macOS: one face and one edge, the part under the
pointer or a press alone changes, and both look pressed while the menu is open (`Style::split_line`). iOS and Material have their own.

## Chips, segments, cards and boxes that open, in 3.11 and 9x

White, or the grey of the navigation, with one quiet line. A chip or a card that is chosen has the accent softened and a
line of the accent; a segment, a grey. A filled card has a colour in every theme and no line but in 3.11 and 9x: a grey that is neither that of
the window nor that of the contents. An elevated card has a hard shadow. From XP to 10/11 it is soft,
2 down and 6 around, at the opacity of the mockup, and the line is that of the outlined card. In WinUI and macOS a chip that is on has the accent
softened too.

## The round progress in 3.11 and 9x

Twelve blocks in a ring, in whole pixels, as those of the progress bar. Busy, a head goes round and its tail fades into the window, in
a step of a twelfth each 100 ms; with a value, the blocks fill one by one. With 256 colours the tail has two blues, and with 16 a grey.

## Data grid

- In 3.11 and 9x the header is flat and the chosen row has the accent softened. So has the row of a list with more than one
  line of text, which these systems did not have. The other lists keep the raised header and the full selection of the system.
- The bar at the foot (`FilterBar`) tells the filters of the user in words, leaves them out and takes them again, and takes them away.
  At its end there may be a button of the app.
- In Material a row is square in every state, from side to side; only the rows of a list have round corners there.
- In every theme but iOS every other row is of another tone (`Grid::stripes`), and the panel of the groups and their rows
  have the colour of the navigation.

## Screens of few colours

A theme is told how many colours the screen has (`Style::set_screen`), and 3.11 and 9x have others for few. The images are
`kinds-256.png` and `kinds-16.png`, beside the others, and a test says that nothing else is painted there.

| | thousands or more | 256 | 16 |
|---|---|---|---|
| navigation, panel of the groups | `#F3F3F3` | `#ECECEC` | `#C0C0C0` |
| what is chosen | the accent softened | `#A6CAF0` | the accent, with its text in white |
| tonal button | the accent softened | `#A6CAF0` | `#008080`, with its text in white |
| every other row of the grid | a light grey | `#ECECEC` | the same as the others |
| under the pointer | a light grey | `#DCDCDC` | `#C0C0C0`, or a line |

- `#ECECEC`, `#DCDCDC` and the shades of the filled and the tonal button of 3.11 (`#000048`, `#6890C0`) are not of the system: the
  theme asks for them in `Style::palette`, and `uui-platform-win32` puts them in a palette with the twenty of the system. Another program
  in front may take them, and then the window behind has the nearest.
- With a colour of the app the others are made from it, as on any screen, and the system takes the nearest.
- The other themes have no colours for these screens.
