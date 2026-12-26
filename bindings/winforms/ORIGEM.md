# UniversalUI.WinForms: origin of the choices

All the code is ours. Nothing was copied or ported from the source of Windows Forms (`dotnet/winforms`, MIT) or from another
library, and that source was not opened for the choices of 2026-12-23 below. What `uui.dll` brings from others is in the
`ORIGEM.md` of each theme crate and, for whoever receives the DLLs, in `THIRD-PARTY-NOTICES.txt`.

## Sources

| id | what |
|---|---|
| REF | the published reference of Windows Forms: `System.Windows.Forms.xml` of `Microsoft.WindowsDesktop.App.Ref` 10.0.5, the same text as learn.microsoft.com (read 2026-12-23) |
| WIN | the published reference of the Win32 messages: their numbers and what they carry |
| HOST | the public behaviour of a control of Windows Forms, measured on Windows 11 with .NET Framework 4.8 on 2026-12-23. "test" names the one in `test/` that keeps it |
| UUI | `crates/uui-capi/include/uui.h` |

## Behaviour

| what | where | source |
|---|---|---|
| `UniversalTheme.Motion` and its three values; it is the token `uui.motion`, so a control of its own theme follows it too | `UniversalTheme` | ours, after the setting of the engine; test "motion" |
| `UniversalLoadingIndicator`: busy from the start, `Value` from 0 to 100 without it, 48 by 48 | `Status.cs` | ours, after `LoadingIndicator` of the engine; test "motion" |
| `SetToken` refuses a value that no token takes and keeps nothing of it; spaces around it do not count | `UniversalTheme` | ours, as `uui_set_token` reads it; test "motion" |
| `UniversalTextBox`, `UniversalButton` and `UniversalCheckBox` descend from the original controls (2026-12-26), and what they do is of these; `ClassName` null gives a window of Windows Forms with the default procedure | `Skin.cs`, `Classic.cs` | `CreateParams`, `DefWndProc`, `FlatStyle.System` in REF; HOST: `replace/replace.py`, beside the original controls |
| `WM_GETOBJECT` goes to us first, and `WM_PRINT` goes by `TextBox` | `Generated.cs` | HOST: tests "access" and "themes" |
| a click brings the focus, `ActiveControl` changes and the other field gets `Leave` | `UniversalControl.WndProc` | HOST beside `Button`, test "click focus"; `Control.Focus` in REF |
| when a field refuses in `Validating`, the press does nothing | `UniversalControl.WndProc` | HOST beside `Button`, test "validation" |
| a menu bar and a tool bar do not take the focus from a click | `FocusOnPress` | HOST beside `ToolStrip`, test "click focus" |
| `PerformClick` and Enter on the default button validate first, by `CausesValidation` and `AutoValidate` | `UniversalButton` | HOST beside `Button` in the 12 cases of the test "validation"; `ContainerControl.Validate`, `AutoValidate` in REF |
| Enter on the default button takes the number that was typed | `TakeTyped` | HOST beside `NumericUpDown`, test "commits"; for a date it is our choice, for the same reason |
| what is chosen stays the same when other items come or go, without an event | `ItemsChanging`, `PutKept` | HOST beside `ListBox` and `ComboBox` with a window |
| the chosen item goes: nothing is chosen, with an event | `ChosenWent` | HOST beside `ListBox` with a window. The native `ComboBox` gives no event and, without a window, neither keeps the choice right: ours is the same in all |
| choosing in a combo box changes `Text`: `TextChanged`, then `SelectedIndexChanged`, also before there is a window | `UniversalComboBox` | HOST beside `ComboBox`, test "combo". A text that is no item gives index -1 here; the native one keeps the old index |
| the chosen page goes: the first one is chosen, with an event; another goes: the same page stays | `UniversalTabControl.ShowPage` | HOST beside `TabControl` with a window, test "pages" |
| a child only tells its own `Visible` while its parents show | `UniversalExpander.ShowContent` | `Control.Visible` in REF |
| a closed expander keeps the height it opens with, and `ExpandedHeight` writes it in the designer | `UniversalExpander` | our choice; there is no such control in Windows Forms |
| the designer of a container by the whole name of its assembly | `Containers.cs` | HOST: a real `DesignSurface` finds none with the short name, in .NET Framework; test "designing" |
| height of a control that follows the theme, and the size given to the layout panels | `SetBoundsCore` | parameters in REF; that a `TableLayoutPanel` reads the height that was asked for is prior knowledge |
| the page of a tab control inside the frame | `Tabs` in `uui-navigation` | our drawing: each theme says how thick its frame is |

## Prior knowledge, to be replaced by a test or by the reference

These came with the first version (2026-12-23), written without noting a source:

- The order of `base.WndProc` and of our own handling for each message: Windows Forms first for keys, focus and presses, ours
  first for `WM_LBUTTONUP`, `WM_MOUSEMOVE`, `WM_CAPTURECHANGED`, `WM_DPICHANGED_AFTERPARENT` and `WM_MOUSELEAVE` (0x2A3). The
  numbers are of WIN.
- `Padding` is in pixels of the display, and scales with the form.
- `Select(directed, forward)` is called with `directed` by Tab, and `ShowFocusCues` tells whether the keyboard is in use.
- A handler that is called while a window goes away may find the handle of the control gone.
- A designer runs a copy of the assembly, whose `CodeBase` is the place it came from.
- Setting a bound to the number it has does nothing. A `Minimum` above `Maximum` moves `Maximum`, and the reverse, and takes
  `Value` along with an event.
- Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+Page Up and Ctrl+Page Down go round the pages of a tab control from any control inside.
- `CheckedChanged` comes before `CheckStateChanged`, and `DialogResult` is set in the form before the `Click` handlers run.
- Mnemonics: `&&` is one `&`, a single one marks the next letter; Alt and the letter select the control and press it. The native
  `Button` is pressed without being selected (HOST), and ours is selected: our choice.
