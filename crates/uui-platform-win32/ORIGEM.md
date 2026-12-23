# Origin: uui-platform-win32

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository, and no code of another project read or used.

| What | Source |
|---|---|
| Messages, keyboard, caret, clipboard, accessibility host | ours, moved from `poc/leitor/src/main.rs` on 2026-12-23 |
| Functions, structures and numbers of messages | the published Win32 interface, by name and signature: SDK headers `winuser.h`, `wingdi.h`, `imm.h`, `winbase.h` |
| Opacity of a popup from two paintings, over black and over white | ours: common arithmetic of transparency |

Our choices, to be reviewed:

- The popups of a control close with hooks of its own thread, set only while one is open: `WH_GETMESSAGE` sees a press in another window
  of the program, and `WH_CALLWNDPROC` sees the form move, scroll, hide or stop being the active one. The press still acts where it was
  made. A press in another program takes the keyboard away, and that closes them.
- The class of the popups is of the module this code is in, found with `VirtualQuery`: the address of the allocation is the handle of the
  module (published in the pages of `VirtualQuery` and `DllMain`). It is registered anew at the first popup after each load, because the
  classes of a DLL stay after it is unloaded (published in the page of `RegisterClassW`).
- A popup goes on top without raising the window it belongs to.
- On `WM_PAINT` what changed and is not painted yet is asked for together with what the system asks. `WM_PRINTCLIENT` leaves it to be
  painted.
- After a panic the surface closes itself: popups, hooks, timer and accessibility.
- A window on no monitor has room for its popups around it. The tests, off the screen, use it.
- After the program changes something, the screen follows by a posted message, so many changes are painted once.
- A control loses the focus of its tree with the keyboard, and gets it back in the same component.
- Without layered windows, a popup is opaque, without shadow and with square corners.

Measured here on 2026-12-23, on Windows 11: `ScrollWindowEx` with `SW_SCROLLCHILDREN` sends only `WM_MOVE` to the children it moves.

Prior knowledge: which functions Windows 95 lacks (`TrackMouseEvent`, `MonitorFromWindow`, `GetMonitorInfoW`, `UpdateLayeredWindow`,
`GetDpiForWindow`), which is why they are looked up at run time. It was not run on Windows 95, and the popups without layered
windows were not run at all.

Also prior knowledge, not tested on those systems: that `SetDIBitsToDevice` does not count the first row of an image from the top
in the same way in every version, which is why only whole rows from the first are given to it, and that an old system has no hand
cursor.

A client of accessibility that asks for the window of a popup gets only a pane: its content is in the tree of the control.
