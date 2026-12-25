# Origin — uui-bench

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| The dialog measured, the walk of the hashes, the three ways to paint a window | ours |
| The hash of the pixels | FNV-1a, public domain algorithm, over 32-bit pixels instead of bytes |
| The comparison with native controls (`examples/native*.rs`, `examples/native_common`) | ours; the controls are used and timed only through the interface published at learn.microsoft.com (window messages, `WM_PRINT`, `SetThemeAppProperties`, activation contexts), and nothing of what they draw is kept in the repository |
| The screen in Arabic (2026-12-24) | ours: common words of about the length of the English ones, not read by a speaker |

Prior knowledge declared, of the comparison with native controls:

- The numbers of the messages, styles and flags and the layouts of the structures are those of the public headers of the Windows SDK, where the page of a message gives only its name. They were not checked one by one against the headers.
- How the native controls behave from the outside: the list of a combo box is brought to the nearest monitor, a list box answers the wheel with a timer and slides, the border of a combo box is 6 pixels outside the height of its item, and the rows
  of a table follow the height of its small images. Only the last one is checked when the program runs.
