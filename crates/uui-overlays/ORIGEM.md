# uui-overlays: origin of the choices

| what | source |
|---|---|
| menu and menu button: keys, roles, submenu, type to move, disabled entries focusable | W3C WAI-ARIA Authoring Practices, "Menu and Menubar" and "Menu Button" patterns |
| popup list: keys, no wrapping (passive, for a combo box, it wraps), type-ahead, passive mode for combo boxes | WAI-ARIA APG, "Listbox" and "Combobox" patterns |
| dialog: modal, focus trap, initial focus, Escape | WAI-ARIA APG, "Dialog (Modal)" and "Alert and Message Dialogs" patterns |
| dialog shapes and button order (`WindowsClassic`, `Windows`, `Macos`, `Gnome`, `Kde`) | `docs/temas.md` §4 (conventions recorded there from memory) |
| `Ios` shape: 270 wide, actions at least 45 high, two side by side unless one is longer than half, more below each other, lines above and between them, centred text of 13 under the title, no icon | Flutter, `packages/flutter/lib/src/cupertino/dialog.dart` (`_kCupertinoDialogWidth`, `_kDialogMinButtonHeight`), commit `6fb584fd1c06fd404b02b659dc5f9917d103db68`, BSD-3-Clause: two numbers and the arrangement, no code. The notice is in `../uui-theme-ios/ORIGEM.md` |
| dialog actions as data, theme only draws | `docs/temas.md` §3.2 |
| snackbar never takes the focus | WAI-ARIA APG, "Alert" pattern |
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
- Snackbar: 5000 ms; the pointer over it holds the time, which starts again when it leaves; close mark always shown;
  the action is a text button with `ColorRole::InverseLink`.
- Drawer: `Size::SideBar` wide, leaving at least two row heights of window.

## Prior knowledge, to be replaced

- None beyond what `docs/temas.md` §4 already marks as from memory.
