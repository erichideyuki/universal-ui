# Origin: uui-platform-win9x

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository, and no code of another project read or used.

| What | Source |
|---|---|
| Window without a frame of the system, its hit test, its size and its place on the screen | ours, from `poc/janela/src/win32.rs` |
| Painting by strips in 16 and 32 bits, palette of 256 colours, the heap and the divisions of `runtime` | ours, from `poc/w95` |
| Keys, menu bar by Alt, press count, scrolling on the screen | ours, from `uui-platform-win32`, with the narrow functions |
| Functions, structures and numbers of messages | the published Win32 interface, by name and signature |
| The picture behind all the windows (`wallpaper`) | `PaintDesktop`, as published |
| Shadow and round corners of what opens, over a picture of the screen (`popup.rs`) | ours |
| Line around a window of round corners (`outline.rs`): the pixels beside the window, 7 parts to 3 of `0x757575` | ours; that the line of Windows 11 is translucent, and that grey: prior knowledge |
| Contents of the mail program of `demo` | ours, from `poc/janela/src/mail.rs` |

Our choices, to be reviewed:

- The window says that it has a sizing border (`WS_THICKFRAME`) and answers `WM_NCCALCSIZE` with nothing: without the first the system does not
  change its size by the answers of `WM_NCHITTEST` (seen on Windows 95 in the proof of concept).
- A press on the first row of a unified title bar, where no control is, is given to the system as a press on a title.
- Windows 95 does not tell when the pointer leaves a window: while it is over one, the window looks every 150 ms.
- The wheel comes by `WM_MOUSEWHEEL`, and by the registered message `MSWHEEL_ROLLMSG` where the driver of the mouse sends it (published).
- To scroll, the pixels on the screen are moved; once there are numbers of both, whichever of moving and painting is faster is used. To read
  the memory of some displays is slow.
- The windows and their numbers are of the first thread that opens one.

Prior knowledge, to be seen by a sceptic: the shortest `WM_TIMER` of Windows 95 is 55 ms, so our loop waits with `MsgWaitForMultipleObjects`, and
the timer is used only while the system moves the window or changes its size.
