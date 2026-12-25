# Origin: uui-capi

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository, and no code of another project read or used.

The interface, the format of the items and the shared text engine are ours, written on 2026-12-23 after `docs/wrappers.md` section 3. The list
of themes is that of `uui-docs/src/themes.rs`, and a test keeps the two equal.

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
