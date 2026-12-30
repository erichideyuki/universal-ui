# Origin — uui-render-soft

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| `Pixels` | ours, after `docs/tecnica-de-desenho.md` §3.1 (whole buffer, 32 bpp) and §3.5 (integer blending) |
| `Bands` (strips of the dirty rectangles in one small buffer), `Scene` (the flat list) | ours, after `docs/tecnica-de-desenho.md` §2.3 and §3.1. Slint's published API pages were read on 2026-12-23 for what they offer, after the first version was written: `docs.rs/slint/latest/slint/platform/software_renderer/` (index and `struct.SoftwareRenderer.html`). Its source was not opened and nothing was copied. GPUI was not read for this |
| `Pixel`, `Rgba`, `Rgb565` | common pixel formats; two components (three in `Rgb565`, spread in a 32-bit word) mixed in one multiplication is a common integer technique. Our choices: nearest colour in 16 bits, coverage in 32 steps, of a mask and of a `veil` alike |
| `paint_clear`, `straight` (`src/clear.rs`: the opacity of each pixel from two paintings, over black and over white, and its colour not multiplied) | ours, taken out of `uui-platform-win32` (`src/popup.rs`) on 2026-12-29: common arithmetic of transparency |
| `Argb` (a premultiplied pixel with its own opacity, 2026-12-29) | ours: the usual arithmetic of one picture over another |
| Ordered dithering of gradients and images in 16 bits | the 4 × 4 matrix of Bayer, a common algorithm |

Our choices, measured with `uui-bench`: 1,024 rows and 64 KB for a strip (256 KB in the windows of `uui-platform-win32`; 64 rows before 2026-12-25: a scroll bar was 7 copies, and on Windows the call costs more than the pixels), 256 places in the table of glyphs, 256 KB of list
kept between paints.

Groups with an opacity (2026-12-23), ours: what is on the strip is copied, the group is painted over it, and both are mixed; the copy is never larger than a
strip, and its memory is given back by the first paint without a group. Up to four, one inside the other.
- `slide` (`src/slide.rs`, 2026-12-24): ours, a copy of rows inside a buffer.

Tests of drawing from right to left (`tests/mirror.rs`, 2026-12-24): ours. What is expected is the picture of left to right turned over, by definition.

Painting less in a strip (2026-12-25), ours: a fill under another one that takes more than 3/4 of the strip is painted only around it, and a rounded fill of one colour with 32 rows or more free of corners is
painted as a plain fill and its two ends. Both numbers are ours. Not painting what is hidden is a common technique.
