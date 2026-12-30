# uui-overlays: origin of the choices

| what | source |
|---|---|
| menu and menu button: keys, roles, submenu, type to move, disabled entries focusable | W3C WAI-ARIA Authoring Practices, "Menu and Menubar" and "Menu Button" patterns |
| popup list: keys, no wrapping (passive, for a combo box, it wraps), type-ahead, passive mode for combo boxes | WAI-ARIA APG, "Listbox" and "Combobox" patterns |
| dialog: modal, focus trap, initial focus, Escape | WAI-ARIA APG, "Dialog (Modal)" and "Alert and Message Dialogs" patterns |
| dialog shapes and button order (`WindowsClassic`, `Windows`, `Macos`, `Gnome`, `Kde`) | `docs/temas.md` §4 (conventions recorded there from memory) |
| `Ios` shape: 270 wide, actions at least 45 high, two side by side unless one is longer than half, more below each other, lines above and between them, centred text of 13 under the title, no icon | Flutter, `packages/flutter/lib/src/cupertino/dialog.dart` (`_kCupertinoDialogWidth`, `_kDialogMinButtonHeight`), commit `6fb584fd1c06fd404b02b659dc5f9917d103db68`, BSD-3-Clause: two numbers and the arrangement, no code. The notice is in `../uui-theme-ios/ORIGEM.md` |
| dialog actions as data, theme only draws | `docs/temas.md` §3.2 |
| snackbar does not take the focus when it appears; `alert` role | https://www.w3.org/WAI/ARIA/apg/patterns/alert/ (read 2026-12-22) |
| menu: popup and expanded only on entries that open, checked state, vertical, a name | https://www.w3.org/WAI/ARIA/apg/patterns/menubar/ and https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/ (read 2026-12-22) |
| popup list: position and total of options that are not all there | https://www.w3.org/WAI/ARIA/apg/patterns/listbox/ (read 2026-12-22) |
| dialog that stays open (`Dialog::stays_open`): not modal, Tab goes round inside it too, Escape closes it, the focus goes back where it was | https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/ (read 2026-12-30), which says of dialogs that are not modal only that Tab stays in them and that most have a way out for the keyboard. F6 as that way, only the cancel button closing it, and being carried by its title are our choices |
| dialog: named by its title, described by its message, modal | https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/ (read 2026-12-22) |
| highlight of a menu row from edge to edge when `Size::MenuPadX` is 0 | Material 3, menus, specs (m3.material.io/components/menus/specs, read 2026-12-22): baseline menu |
| starting shape of the popup menu | `poc/janela/src/components/menu.rs` |

## Our choices, to be reviewed

- Measures are logical pixels, converted once with the scale.
- The content of a menu or list row starts `MenuPad` (or `MenuPadX`, when larger) from the edge of the popup, so that
  the labels do not move when the highlight goes to the edges. The highlight stops at the sides `Theme::content` gives
  for the popup, and is cut by `Corner::Menu` when a row gets that far. It goes on under the scroll bar; the text keeps
  clear of the bar, and a menu that scrolls is wider by it.
- Menu minimum width 120; submenu arrow column as wide as a row is high; hovering a submenu entry opens it at once
  (no delay, no diagonal tolerance); a highlighted entry gets `SELECTED | HOT`.
- Popup list: 8 rows before scrolling; 1000 ms ends a typed prefix; the chosen option has a check, 3/4 of `Size::Icon`,
  in a column `Size::Icon + Size::Gap` wide. The list is a `Common::PopupList` whose options are `Part::MenuItem`
  (`HOT` for the active one, `CHECKED` for the current value), so that the pointer looks as in the menus of the theme.
- Dialog: aims at 340 pixels wide; padding is `DialogPad`; "other" buttons sit between affirmative and cancel
  (before both when cancel comes first); the destructive label uses the error colour and the button gets
  `State::ERROR`; the macOS shape shows `Icon::App` without an icon of its own.
- Framed dialog: title band and buttons painted with the frame theme, client area with `Part::DialogFace`, both cut
  to the bottom corners of the frame; border `Metric::FixedBorder`. Of the buttons of the frame it has the close one
  and the system box, when there; the system box closes too, for the dialog has no system menu.
- Windows shape: a `Common::Divider` over the buttons, not a filled band: the contract does not tell the corners of
  `Common::Dialog`, which a band would have to follow.
- `Ios` shape: with the actions in a column the main one is on top and cancel at the foot (Flutter keeps the order of the
  app); the marks of the pointer and of the focus stay 4 inside the action; the default action has the strong text.
- `Common::Dialog` has the height of the strip of the buttons, 0 without buttons: a theme that paints it need not know
  how many rows there are.
- The check of a list has the colour of the label of `Part::MenuCheck`.
- Buttons that do not fit side by side go in a column, the main action first and cancel last.
- Popup list: lower than its rows when the window has no room, but never under two; Enter with nothing highlighted closes
  it as Escape does; the highlighted row gets `State::EMPHASIZED`, for the keyboard works there.
- Enter with Ctrl, Alt or Meta does not answer a dialog.
- Snackbar: 5000 ms, or until it is dismissed when it has an action and the app gave no time; the pointer or the focus on
  it stops the time, which starts again when they leave; close mark always shown; the action is a text button with
  `ColorRole::InverseLink`.
- Snackbar, keyboard: one Tab stop after the screen, Left and Right between its buttons (Home and End too), Enter or
  Space, Escape closes. The focus mark is a line of 2 in the colour of its text, the only one sure to be seen on it.
- Assistive technology: the message of a dialog is its description and also an item, to be read again piece by piece; a
  dialog without a title has the message as its name. Of the title buttons of a framed dialog only one is told, for both
  close it. A popover is a dialog that is not modal; a drawer is modal.
- Only the entries and options in view are told, with their position; the others take `Focus` and `Reveal` by their index.
- A context menu without a name is called `Words::context_menu` (see "Prior knowledge").
- A snackbar without an action goes away by itself, which the "Alert" pattern advises against: `Snackbar::timeout(None)`
  keeps it.
- One snackbar at a time (2026-12-26): "Only one snackbar may be displayed at a time" and "a snackbar with updated information can immediately replace an outdated snackbar"
  (m3.material.io/components/snackbar/guidelines, read on that day). `show` replaces the open one, which emits `Dismiss`; the page also has them wait in turns, which is left to the app.
- Drawer: `Size::SideBar` wide, leaving at least two row heights of window.
- Movement (2026-12-23): the list of a select says it is a `PopupList` and a popover a raised card, for the theme to open each in its way (`Widget::surface`).
- Lists drawn by the app (2026-12-28, asked for by Eric for the fonts and the styles of a ribbon), ours: the app draws the inside of a row (`ItemPainter`), and the frame, the marks, the keyboard and what is told stay here. Titles between the
  options are not options; the actions at the end stay in sight while the rows scroll. An entry of a menu may have a swatch, a drawing, or content of the app, and may leave the menu open.

## Prior knowledge, to be replaced

- What `docs/temas.md` §4 marks as from memory.
- `Words::context_menu` is "Context", the name context menus of Windows are commonly told by.
- A menu or a list that drops moves its rows with their pixels when it scrolls; it does not glide (2026-12-24, ours).
- PageUp and PageDown do nothing in a menu: they scrolled it without painting it (2026-12-23, ours).
- The rows of a menu or a list that are painted again leave out the border of the popup, which no row reaches (2026-12-25, ours).
- The way of the pointer to a submenu (`Way`, 2026-12-29): the entries that it crosses are not chosen while it is inside the triangle from where it left the entry to the near side of what is open. That menus of desktop systems and of pages do so is **prior knowledge**: no code was read,
  and nothing was measured on another system. The geometry, the 300 ms without coming nearer, and the 320 above and below for what the app opens, whose size a menu does not know, are ours. A test on Windows and on macOS would say what theirs do.
