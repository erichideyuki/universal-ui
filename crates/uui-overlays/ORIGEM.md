# uui-overlays: origin of the choices

| what | source |
|---|---|
| menu and menu button: keys, roles, submenu, type to move, disabled entries focusable | W3C WAI-ARIA Authoring Practices, "Menu and Menubar" and "Menu Button" patterns |
| popup list: keys, no wrapping, type-ahead, passive mode for combo boxes | WAI-ARIA APG, "Listbox" and "Combobox" patterns |
| dialog: modal, focus trap, initial focus, Escape | WAI-ARIA APG, "Dialog (Modal)" and "Alert and Message Dialogs" patterns |
| dialog shapes and button order (`WindowsClassic`, `Windows`, `Macos`, `Gnome`, `Kde`) | `docs/temas.md` §4 (conventions recorded there from memory) |
| dialog actions as data, theme only draws | `docs/temas.md` §3.2 |
| snackbar never takes the focus | WAI-ARIA APG, "Alert" pattern |
| starting shape of the popup menu | `poc/janela/src/components/menu.rs` |

## Our choices, to be reviewed

- Menu minimum width 120; submenu arrow column as wide as a row is high; hovering a submenu entry opens it at once
  (no delay, no diagonal tolerance); a highlighted entry gets `SELECTED | HOT`.
- Popup list: 8 rows before scrolling; 1000 ms ends a typed prefix; the chosen option has a check, 3/4 of `Size::Icon`,
  in a column `Size::Icon + Size::Gap` wide. The list is a raised card with `Common::ListRow` rows, not a menu; a
  drop-down list has no part of its own in the theme contract.
- Dialog: aims at 340 pixels wide; padding is `CardPad + Gap/2`; "other" buttons sit between affirmative and cancel
  (before both when cancel comes first); the destructive label uses the error colour and the button gets
  `State::ERROR`; the macOS shape shows `Icon::App` without an icon of its own.
- Framed dialog: title band and buttons painted with the frame theme, client area with `Part::DialogFace`, both cut
  to the bottom corners of the frame; border `Metric::FixedBorder`. Of the buttons of the frame it has the close one
  and the system box, when there; the system box closes too, for the dialog has no system menu.
- Windows shape: a `Common::Divider` over the buttons, not a filled band: the contract does not tell the corners of
  `Common::Dialog`, which a band would have to follow.
- Enter with Ctrl, Alt or Meta does not answer a dialog.
- Snackbar: 5000 ms; the pointer over it holds the time, which starts again when it leaves; close mark always shown;
  the action is painted as a tonal button.
- Drawer: `Size::SideBar` wide, leaving at least two row heights of window.

## Prior knowledge, to be replaced

- None beyond what `docs/temas.md` §4 already marks as from memory.
