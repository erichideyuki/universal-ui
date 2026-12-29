# Origin: uui-capi

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository, and no code of another project read or used.

The interface, the format of the items and the shared text engine are ours, written on 2026-12-23 after `docs/wrappers.md` section 3. The list
of themes is that of `uui-platform-web/src/themes.rs`, and a test keeps the two equal.

Our choices, to be reviewed:

- Numbers instead of pointers for surfaces and components: a wrong one is an error.
- Two types of property, text and whole number, and items as text with U+001E and U+001F, so that there is no structure to keep in step
  in each language.
- A property a component cannot change in place builds it again with all the others; the caret and the scroll are lost then.
- A panic is caught, and the surface where it happened answers only `UUI_E_BROKEN`. This needs the profile `dll`, which unwinds.
- At most 100 levels of items or of components, so that what walks them does not end the stack of the program.
- An event that waits for `uui_poll` wakes the window once, until somebody asks for the events.
- A surface whose window was destroyed answers `UUI_E_SURFACE`, except to messages, which still go on to the window.
- One text engine for each thread, because a form has a surface for each control.
- Material takes the nearest of its palettes for an accent.
- Names of months given by the host are kept for as long as the program runs, once for each language.
- `UUI_SURFACE_DIRECTION` (2026-12-24, version 1.1): what the window says is worth less than what the caller writes, as in `UUI_SURFACE_MOTION`.

## A window that answers as a control of Windows (`classic.rs`, 2026-12-26)

| what | source |
|---|---|
| the messages, their numbers and what each one promises | the published reference of Win32: "Edit Control", "Button Control" and "Window Messages" of learn.microsoft.com. The numbers were written from memory (prior knowledge) and each one that answers is proved by `tests/classic.rs` |
| where the reference says nothing: the limit of 30,000 at first, the answers of `EM_EMPTYUNDOBUFFER` and `EM_CANUNDO`, what is selected after an undo, that a text put by `EM_REPLACESEL` is a modification, `EN_MAXTEXT` when it is cut, that `BM_CLICK` takes the focus | a control of the system, asked beside ours by its messages on Windows 11 (`tests/classic.rs`) |
| `WM_STYLECHANGED` as the news of being disabled or the default button | measured with Windows Forms, whose change of style comes before `EnableWindow` |
| a disabled button does nothing with a press sent to it, where that of Windows acts | ours: nobody can do it by hand |

## 2026-12-26: a component that fills its window

A surface in the place of a control of Windows (`UUI_SURFACE_CLASSIC`) has the token `uui.effect.shadow` off: the component fills the window, and only the corners of a shadow would be seen, as stains. Found on a real screen at 125 %; the themes
draw a line in its place. A program that sets the token gets the shadow.
