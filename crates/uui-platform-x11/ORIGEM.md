# Origin: uui-platform-x11

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository but the libraries of the system, and no code of another project read or used.

| What | Source |
|---|---|
| Windows, events, popups, the pace of the frames | ours, after `uui-platform-win9x` |
| Functions, structures and numbers of Xlib and of Shape, Composite, Damage and Render | the published interfaces ("Xlib - C Language X Interface", the headers of X.Org) |
| Properties and messages of the desktop | ICCCM and "Extended Window Manager Hints", as published |
| The blur of a region (`_KDE_NET_WM_BLUR_BEHIND_REGION`) | name and meaning published by KDE; no code of KWin was read |
| `_XROOTPMAP_ID` and `ESETROOT_PMAP_ID` | convention of the programs that show a wallpaper; prior knowledge |
| The compositor: painting from the lowest to the highest what changed, a shadow of nine parts as one mask, a blur made small | ours; that a compositor works so is prior knowledge, and no other one was read |

Our choices, to be reviewed: the shadow and how long a window takes to come are told by the app (`Looks`); a window of 32 bits that is not ours has no shadow, for it may have its own.
