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

- What moves by itself follows the display: a thread waits in `DwmFlush` (published: it waits until the display is composed) and posts a
  message to each window that asked. It lives only while something moves, and holds the module while it runs (`GetModuleHandleExW`,
  `FreeLibraryAndExitThread`). Without it (Windows XP and before) a timer does it, about 64 times a second. A hidden window stands still.
- Hidden is what `IsWindowVisible` says, or a window inside one that `IsIconic` says is minimised (published reference of both; test
  "a_minimised_window_stands_still_and_so_does_what_is_in_it").
- What moves takes at most half of the thread: all its windows are painted in one frame, and the next waits as long as that took. A window
  takes only the pictures its monitor shows (`EnumDisplaySettingsW`, published), when the display is composed faster than that.
  Since 2026-12-23 these decisions are in `uui-core` (`Pacer`), for every host; here is only what tells it the facts of Windows.
- What is on its way in a window that is not shown goes to its end.

Measured here on 2026-12-23, on Windows 11, with a display of 165 Hz: a timer of 16 ms set again after each paint gave a frame every
30.7 ms; with `DwmFlush`, every 6.1 ms. Four windows that take 20 ms each to paint
took 46 % of the thread, and every other message came; before the limit nothing else was answered. One busy bar takes 5.5 % of a core, four take 9 %, and hidden ones nothing.

Measured here on 2026-12-23, on Windows 11: `ScrollWindowEx` with `SW_SCROLLCHILDREN` sends only `WM_MOVE` to the children it moves.

Prior knowledge: which functions Windows 95 lacks (`TrackMouseEvent`, `MonitorFromWindow`, `GetMonitorInfoW`, `UpdateLayeredWindow`,
`GetDpiForWindow`, `DwmFlush`, `GetModuleHandleExW`, `EnumDisplaySettingsW`), which is why they are looked up at run time. It was not run on Windows 95, and the popups without layered
windows were not run at all.

Also prior knowledge: that `DwmFlush` fails on a Windows 7 without effects (then the thread sleeps 15 ms), that `GetTickCount` moves in steps of about 16 ms, that Windows Forms
gives its controls `WS_CLIPSIBLINGS`, that its usual transparent panel has `WS_EX_TRANSPARENT`, and that `WS_EX_COMPOSITED` is a usual way to have less flicker there. The code looks at
the answers and at the styles when it runs. The two constants of the random numbers of the tests are those of a common linear congruential generator.

Also prior knowledge, not tested on those systems: that `SetDIBitsToDevice` does not count the first row of an image from the top
in the same way in every version, which is why only whole rows from the first are given to it, and that an old system has no hand
cursor.

A client of accessibility that asks for the window of a popup gets only a pane: its content is in the tree of the control.

Movement (2026-12-23). A popup on its way gets its opacity and its place from the same `UpdateLayeredWindow` that shows it, with the image it already has. Published (learn.microsoft.com,
read on 2026-12-23): in "Window Features", that a layered window with `WS_EX_TRANSPARENT` lets the mouse through to the windows below, which one that
leaves does; in "WM_SETTINGCHANGE", that it goes to top-level windows. A control therefore asks `SPI_GETCLIENTAREAANIMATION` by itself; that it does it at most once a second, and
only when something happens in it, is ours. So is ending a movement at once when the window it belongs to moves or hides.

What scrolls (2026-12-24). The pixels that stay are moved with `ScrollDC`, and not with `ScrollWindowEx`: it works on the DC that is painted next, with the same clip, and says nothing of
carets, child windows or invalid parts. Published (learn.microsoft.com, read on 2026-12-24): `ScrollDC`, `ScrollWindowEx`, `GetUpdateRect`, `GetWindow`,
`GetWindowLongW`, `GetWindowRect`, `IsWindowVisible`, "Window Styles" (`WS_CHILD`, `WS_CLIPSIBLINGS`) and "Extended Window Styles" (`WS_EX_TRANSPARENT`, `WS_EX_LAYOUTRTL`, `WS_EX_COMPOSITED`). The pages give a later system as the first; that `ScrollDC` is in
Windows 95 was prior knowledge, and was seen in `poc/w95` on 2026-12-24. The contract does not say what `ScrollDC` does with a part the system still has to ask for, so that is asked too, with `GetUpdateRect`.

Measured here on Windows 11 (tests in `src/slide.rs`, `src/popup.rs` and `tests/scrolls.rs`, which read the window back):

- `lprcUpdate` has the bounds of what came in, of what came from under another window and of what still waits to be painted. In a window out of every screen it is empty, and nothing of it shows.
- The pixels are right in a window half out of the screen, in one with a DC of its own (`CS_OWNDC`, `CS_CLASSDC`, `CS_PARENTDC`) and in a control cut by what it is in.
- A window mirrored from right to left gets bounds that cannot be used: there all is painted.
- The pixels of a window that is over the list go along, and nothing tells it, when that window has `WS_EX_TRANSPARENT`, or when the list has no `WS_CLIPSIBLINGS`. It is the same one level up, with a window over the
  panel the list is in. So all is painted when a visible one of these covers a part of the list, at any level up to the top-level window.
- Inside `WS_EX_COMPOSITED` the pixels and the bounds are right, so they are moved there too. The system asks again for what was drawn when the DC is given back, so a `WM_PAINT` of the
  area comes after each step all the same: what is saved there is one of two paints.
- With a child window in it, all is painted: it is on the DC too.
- `SetDIBitsToDevice` gives a colour of 32 bits the same value at every place of an image of 16 or 8 bits, so any step may be moved.
- The palette of a screen of 256 colours (`colors.rs`): the published functions `CreatePalette`, `SelectPalette` and `RealizePalette`, and the messages
  `WM_QUERYNEWPALETTE` and `WM_PALETTECHANGED`. That the twenty static colours have to be in it is prior knowledge. Tried in Windows 95 with
  256 colours, by another host with the same calls (`poc/w95`, 2026-12-28): with it the greys of the theme are there, without it they are white. The messages, and
  another program that takes the colours, were not tried.

From right to left (2026-12-24), after `docs/rtl.md` section 6. `WS_EX_LAYOUTRTL` says that the program wants it; the bit is taken from the window, at the start and at `WM_STYLECHANGED`, because GDI and the
tree would both turn the drawing over. Published (learn.microsoft.com, read on 2026-12-24): "Window Features", Window Layout and Mirroring (`SetWindowLong` and then `InvalidateRect`; child windows
inherit the bit), `LOCALE_IREADINGLAYOUT` (Windows 7 on; 1 is from right to left), `LOCALESIGNATURE`, and `GetUserDefaultUILanguage` (Windows 2000 on). Since the bit is taken, a program that changes another style
later still has a window from right to left, and to go back it says so in the tree: ours. Prior knowledge: the numbers of the constants (`0x70`, `0x58`, `WM_STYLECHANGED` 0x7D), that `GetLocaleInfoW` answers 0 on Windows 95, and that before Windows 2000 the language of the
user stands for that of the interface. That bit 123 of the signature tells the side was read for `docs/rtl.md`. Seen here on Windows 11: a child of a mirrored window has the bit, and after it is taken the mouse, the popups and `ScrollDC` are right (`tests/direction.rs`, `tests/scrolls.rs`).
A window with the frame of the system loses its mirrored title bar with the bit (measured on 2026-12-24 on Windows 11, by `WM_GETTITLEBARINFOEX`), so such a program attaches to a child of it.

Kept windows and one paint (2026-12-25), ours, from the measures of `docs/native-comparison.md`: the window of a popup that closed stays hidden for the next one, with its image up to 256 KB, one for each surface; and what
`Ui::popup_cover` says is opaque is painted once, over black. Prior knowledge: a window that is destroyed gives the capture back and one that is hidden may not, so it is given back by hand; windows that are owned go with their owner.

Pixels that are painted next are left out of the move of what scrolls (2026-12-25), ours: moved, they would be seen for a moment with what was there. `ScrollDC` takes a place it may not write as lost and asks for the paint of
where it was to go (measured on Windows 11), so then one `BitBlt` moves the area, with those places out of the clip, and only when `GetClipBox` says that all of it shows.
That `BitBlt` copies right between places of one DC that go over each other, and that the clip box of a DC from `GetDC` tells what another window covers, is prior knowledge of the published interface, as are `ExcludeClipRect`, `SaveDC`
and `RestoreDC`; no page was read for it. The tests of `src/slide.rs` check both on real windows (`what_is_painted_next_does_not_change_before`).

The caret of the system (2026-12-25), ours: it is looked for after every input but a move of the pointer that painted nothing, because to look for it measures the text of the field. Measured on Windows 11 with the focus in a text area
of 300 lines: such a move went from 340 to 6 us. After a key it is always looked for: in a field out of view the caret moves and nothing is painted (`tests/scrolls.rs`).
