# Windows on X11, and glass over what other programs show

Written on 2027-01-01, for the Universal Shell on Linux. Four packages, each alone:

| package | what it is |
|---|---|
| `uui-platform-x11` | windows all ours on X11, with the app's side of `uui-platform-win9x`: `Window::open`, `update`, `run_every`; also what a desktop needs (`Desk`), and a compositor (`compose`) |
| `uui-text-freetype` | the text engine over FreeType, with the files that Fontconfig finds |
| `uui-glass` | surfaces that let through what is behind a window; no system, no `unsafe`. The host of Windows 95 uses it too |
| `uui-platform-win9x` | has `Window::set_glass`, `wallpaper` and `Options::desktop` since then |

## Glass, without the themes knowing of it

A theme paints its surfaces in their solid colours, as always. `Glazed` is a target between it and the pixels, and each `Pane` says which of these colours is a glass and how much of it is left. So any theme may have
glass, and none was changed for it. Changes of colour (the gloss of a title) are made clear apart from that, and not inside the frame.

- **Where windows have an opacity** (a compositor of X11): the surface is painted with its opacity over nothing. What is black and comes before the surface is its shadow, and is left out where the surface will be: a theme paints it
  there too, for a solid one covers it.
- **Where they have none** (Windows before compositors, X11 without one): under the surface goes a picture, blurred once. Through a menu it is what the screen has when it opens; through a window it is the picture behind all the
  windows, for what other programs show under it cannot be known.

What is inside one window and shows what is below it in the same tree is another thing, and is of `uui_core` (`Style::glass`). An app that uses `set_glass` turns that off by the token `uui.effect.glass`.

## The compositor

`compose` puts the windows together where nothing else does: shadows, opacity, coming and going, and the blur of what is behind a window that asks for it (`_KDE_NET_WM_BLUR_BEHIND_REGION`, as KWin and others read). Of what changed it
paints only that part. A blur is made of a copy of an eighth of the size. In WSL2, on a screen without acceleration of 1280 x 800, it uses no measurable processor when nothing moves, and 6 MB.

A window with a shape of its own (one cut to round corners before the compositor was there, or that of any program) is painted only where its shape is, and its shadow has the same corners. The clip is that of what is painted on: one on the picture of the window has no effect on the server.

## What was seen, and what was not

- Seen: Xvfb and Xephyr in WSL2 with openbox, all nine looks. Tests with real windows: `xvfb-run cargo test -p uui-platform-x11`.
- Not seen: another window manager, a real machine with Linux, several monitors, a display of 16 bits.
- Not there: accessibility (AT-SPI), dragging files, scales other than that of the tree, Wayland.
- openbox says that it is there before it is ready, and a window that opens between the two is lost: `_NET_CLIENT_LIST` is what to wait for.
