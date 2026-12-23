# Origin — uui-text-web

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| Glyphs made one by one, on first use, and kept as A8 masks | ours, the technique of `poc/janela/src/win32.rs` (GDI) moved to the page's canvas |
| Host functions (`font_open`, `font_metrics`, `glyph`) | ours; the page implements them with the public Canvas 2D API (`measureText`, `fillText`, `getImageData`) |

Our choices, to be reviewed: advances in 1/64 of a pixel, each glyph drawn at the nearest whole pixel; whole-pixel
advances only for `Smoothing::Mono`; the height of a capital measured on an `H` of 512 px, and taken as 0.7 of the letter
where the browser does not tell it; no kerning, no shaping, no right-to-left text; smoothed text even in
the themes that ask for text without smoothing (thresholds 64, 85 and 110 were tried on 2026-12-21, and each one lost
stems or joined letters).
