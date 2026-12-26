# UniversalUI for Delphi: origin of the choices

All the code is ours. **No unit of the VCL was read** (the rule is in `AGENTS.md`, "Delphi 7").

| what | source |
|---|---|
| the messages that the controls answer | the published reference of Win32 (`EM_`, `BM_`, `WM_`, `EN_`, `BN_`), and a control of the system beside ours: `crates/uui-capi/tests/classic.rs` |
| to descend from the original class and have only the window procedure under it | ours |
| in Lazarus: `GetWin32WindowInfo` and its `DefWndProc`, `needParentPaint`, `WM_PAINT` with the place to paint in, `CalculatePreferredSize` | the source of the LCL 4.8, read on 2026-12-26: `interfaces/win32/win32proc.pp`, `win32wscontrols.pp`, `win32wsstdctrls.pp`, `win32callback.inc` (LGPL 2 with the exception for linking). Read and used by their interface; nothing copied |
| the behaviour expected in the test | the original controls of the LCL, in the same program |

## Prior knowledge, to be proved in Delphi 7

At Eric's request (2026-12-26), Delphi 7 is not used now, and what is only for it comes from what we know of its public interface:

- `TCreateParams.WindowClass.lpfnWndProc`, changed after the inherited `CreateParams`, is the procedure that the VCL calls by default, and the class is registered by the name of the Delphi class;
- the VCL reads the text and the state from the window before it destroys it, and gives them back;
- `TWMEraseBkgnd`, `CM_PARENTCOLORCHANGED`, `Brush` and `ComponentState` as in the published help; `TButton` has a virtual `SetButtonStyle`, so ours have other names;
- strings are ANSI and windows too, so the messages carry ANSI;
- what the compiler does not take: `for in`, `strict`, `inline`, class helpers, generics, `NativeInt` (`test/test.py`);
- the IDE puts the unit of a registered component in the `uses` when the form is saved.
