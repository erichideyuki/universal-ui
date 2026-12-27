# UniversalUI.WinForms

The controls of universal-ui in Windows Forms, for .NET Framework 4.8 and .NET 10, in 64 and 32 bits.

## Build and see the demo

From this folder, with Rust (targets `x86_64-pc-windows-msvc` and `i686-pc-windows-msvc`) and the .NET SDK. Nothing is downloaded.

```
powershell -NoProfile -ExecutionPolicy Bypass -File build.ps1 -Run
```

- `-Test` runs the tests instead (about 3 minutes, on a desktop of their own that nobody sees). `-SkipNative` builds only the C#.
- The demo is `demo\bin\Release\net48\UniversalUI.Demo.exe [theme] [dark] [page from 1 to 8]`; for example `material dark 3`.

## Use

Reference `UniversalUI.WinForms.dll`, and keep the folders `x64` and `x86` with `uui.dll` beside it.

**Licence:** MPL-2.0. A program that is given to others takes with it `UniversalUI.LICENSE.txt` and
`UniversalUI.THIRD-PARTY-NOTICES.txt`, which the build puts beside the DLL, and tells where the source of the library is.
`uui.dll` has parts from Flutter (BSD-3-Clause) and from WinUI 3 (MIT), whose notices have to go along.
Where each choice of this folder came from is in `ORIGEM.md`.

```csharp
var theme = new UniversalTheme { ContainerControl = this, Theme = "macos", Dark = true };  // or UniversalTheme.Default, for all
var save = new UniversalButton { Text = "&Save", ButtonStyle = UniversalButtonStyle.Filled };
save.Click += delegate { Save(); };
Controls.Add(save);
```

- Buttons: `UniversalButton` in the place of `Button`, `UniversalIconButton`, `UniversalButtonGroup` (an item with `Checked` set stays on or off), `UniversalSplitButton` (`Click` is of the action and `ItemClick` of the menu), `UniversalFloatingButton`,
  and `UniversalFloatingMenuButton`. Sizes, shapes and colours are properties; a theme without them draws the nearest it has.
- Chips and rows: `UniversalChip` (a filter, a person, with a menu in `Items`), `UniversalChipSet`, and `UniversalListBox` with `RowSurfaces`, `RowMark` and, in its items, `Overline`, `Person` and `ActionIcon`, whose press is `ItemAction`.
- Themes: `UniversalTheme.Names`. A control may have its own `Theme`, `Dark` and `Accent`. `SetToken` changes a token
  (`docs/tokens.md`).
- `UniversalTheme.Motion` is `Auto` (as Windows says), `On` or `Off`. Each sort of movement can be set alone, whatever `Motion` is:
  `theme.SetToken("uui.motion.ripple", "off")`. The list is in `docs/motion.md`.
- `AutoHeight`, on by default in fields and icon buttons, makes the height follow the theme.
- `UniversalCard`, `UniversalGroupBox`, `UniversalExpander` and `UniversalTabControl` take ordinary controls.
- A closed `UniversalExpander` is as high as its title. `ExpandedHeight` is the height it opens with.
- Without `uui.dll` a control draws a dashed box with its name, so a designer still opens the form. `UniversalTheme.Names` then
  has only one name.

## In the place of the original controls

Replace `TextBox`, `Button` and `CheckBox` by `UniversalTextBox`, `UniversalButton` and `UniversalCheckBox`, and `System.Windows.Forms.` by `UniversalUI.WinForms.` before them, also in the `.Designer.cs`.
`python -I tools/replace_controls.py winforms FROM TO` does it in a copy of a folder. Each descends from the original, so all of its members are there; `replace/replace.py` proves it with a form.

- A text box has the height of the theme while `AutoSize` is on, which is more than that of Windows in some themes. With `Multiline` it is the control of Windows, as it was.
- A button and a check box have the size they are given; with `AutoSize`, that of the theme.
- `FlatStyle`, `Font`, `ForeColor`, `BorderStyle`, `TextAlign`, `Image` and the character of `PasswordChar` are kept and do not change the drawing. `UseMnemonic = false` neither.
- `AutoComplete` was not tried.

These three and the numbers are in `Generated.cs`, made by `tools/bindings.py` from `bindings/components.json`.

## What is missing

- `RightToLeft` has no effect. `Font` and `ForeColor` neither: the theme gives them.
- The line below the letter of a mnemonic is not drawn.
- The items of a table cannot be edited in the designer, and the Visual Studio designer was not tried.
- Texts of the library for screen readers ("Clear", "Previous month") are in English.
- Native controls inside a dark theme keep the parts that Windows draws.
- `Paint` is not raised.
- A menu of `UniversalMenuBar` or `UniversalToolBar` opened by the mouse takes no keys: the focus stays in the field, as with the
  strips of WinForms.
- `Visible = false` given to a control inside a closed `UniversalExpander` is lost when it opens.
