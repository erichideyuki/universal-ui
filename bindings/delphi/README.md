# UniversalUI for Delphi

The controls of universal-ui in the place of those of the VCL, for Delphi 7 and for Lazarus in Delphi mode. Written and tested in Lazarus 4.8 (Free Pascal 3.2.2, 32 bits). **It was not compiled in
Delphi 7 yet**: what is there for it was written from what we know of it, and `test/test.py` refuses words that came later.

| original | ours | what it has besides |
|---|---|---|
| `TEdit` | `TUniversalEdit` | `FieldStyle`, `Icon`, `LabelText`, `HelperText`, `PlaceholderText`, `Required`; in the code, `ErrorText` |
| `TButton` | `TUniversalButton` | `ButtonStyle`, `Icon`, `ButtonSize`, `Square` |
| `TCheckBox` | `TUniversalCheckBox` | |

All of them have `Theme`, `Dark` and `Accent`. `TUniversalTheme` on a form is the look of its controls, and `UniversalTheme.Theme := 'material'` that of all the others.

## In the place of the original ones

1. Replace the names as whole words in the `.pas` and in the `.dfm` or `.lfm`: `TEdit` by `TUniversalEdit`, `TButton` by `TUniversalButton`, `TCheckBox` by `TUniversalCheckBox`.
2. Put `UniversalUI` in the `uses` of the unit.
3. Put `uui.dll` (32 bits) beside the program. Without it the controls are those of Windows, and the program works as before.

`python -I tools/replace_controls.py delphi FROM TO` does the first two in a copy of a folder.

Each class descends from the original one. So it has its properties, its methods and its events, the form keeps what was written in it, and a routine that takes a `TCustomEdit` takes ours. The test compiles one
form with the original controls and again after the replace-all, uses both in the same way, and both say the same.

## How it works

A control of the VCL does what it does by messages to its window. Under the VCL, where the window procedure of Windows would be, is `uui.dll`, which answers them in the same way (`UUI_SURFACE_CLASSIC` in
`crates/uui-capi/include/uui.h`):

- **an edit:** `WM_SETTEXT`, `WM_GETTEXT`, `WM_GETTEXTLENGTH`, `WM_CUT`, `WM_COPY`, `WM_PASTE`, `WM_CLEAR`, `WM_UNDO`, `WM_SETFONT` and `WM_GETFONT` (kept, and not used), `WM_GETDLGCODE`, and of `EM_`: `GETSEL`,
  `SETSEL`, `REPLACESEL`, `SCROLLCARET`, `GETMODIFY`, `SETMODIFY`, `LIMITTEXT`, `GETLIMITTEXT`, `CANUNDO`, `UNDO`, `EMPTYUNDOBUFFER`, `SETREADONLY`, `SETPASSWORDCHAR`, `GETPASSWORDCHAR`, `GETLINE`, `GETLINECOUNT`,
  `LINEINDEX`, `LINELENGTH`, `LINEFROMCHAR`, `GETFIRSTVISIBLELINE`, `POSFROMCHAR`, `CHARFROMPOS`, `SETCUEBANNER`, `GETCUEBANNER`. It tells `EN_CHANGE`, `EN_UPDATE`, `EN_MAXTEXT`, `EN_SETFOCUS`, `EN_KILLFOCUS`;
- **a button and a check box:** the texts, `BM_CLICK`, `BM_GETCHECK`, `BM_SETCHECK`, `BM_GETSTATE`, `BM_SETSTATE`, `BM_SETSTYLE`. They tell `BN_CLICKED`.

`crates/uui-capi/tests/classic.rs` sends the same messages to a control of Windows and to ours, and compares.

## Files

- `UniversalUI.pas`, `UniversalUINumbers.pas` and `UniversalUIReg.pas` are made by `tools/bindings.py` from `bindings/components.json`: change that one.
- `UniversalUISkin.pas` is what they share.
- `UniversalUIPackage.dpk` (Delphi 7) and `UniversalUILazarus.lpk` put the controls in the palette.

## Test

`python -I bindings/delphi/test/test.py --lazarus D:/Tools/lazarus`, about 10 seconds, on a desktop of its own, so no window shows and the keys and the focus of the user stay out. `--pictures --out FOLDER` leaves the form in each theme. It needs the `uui.dll` of 32 bits, which
`bindings/winforms/build.ps1` makes.

## What is different or missing

- An edit with `AutoSize` has the height of the theme, which is more than that of Windows in some (56 pixels in Material, 24 in Windows 10): what is near it in a form may need to move. A button and a check box keep
  their size, and a text may not fit in a theme with larger letters.
- `Font`, `Color`, `BorderStyle`, `Ctl3D`, `HideSelection`, `Alignment` and the character of `PasswordChar` are kept and do not change the drawing: the theme gives it.
- The line below the letter of `&` is not drawn, and the letter works. A button pressed with Space acts, and does not look pressed.
- The menu of the right button (Cut, Copy...) of the edit of Windows does not show; a `PopupMenu` does.
- In the macOS theme the ring of the focus is cut at the corners of the edit.
- `TMemo`, `TMaskEdit` and the others were not made yet. The IDEs were not tried, only their compilers.
