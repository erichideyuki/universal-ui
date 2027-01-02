# Origin: uui-text-freetype

> Licence: MPL-2.0 (`../../LICENSE`). It is linked with FreeType and Fontconfig of the system (FTL or GPL-2.0, and a permissive one); no code of theirs is here.

| What | Source |
|---|---|
| The engine | ours, after `uui-text-gdi` |
| Functions and structures | the published interfaces of FreeType 2 and of Fontconfig |
| The height of a cell from `usWinAscent` and `usWinDescent` | the OpenType specification, table `OS/2` |
| Which face takes the place of another (`like`) | ours, by their widths; that Liberation has the widths of Arial is what its project says |
