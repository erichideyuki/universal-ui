# Origin — uui-text-web

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| Glyphs made one by one, on first use, and kept as A8 masks | ours, the technique of `poc/janela/src/win32.rs` (GDI) moved to the page's canvas |
| Host functions (`font_open`, `font_metrics`, `glyph`, `cluster`) | ours; the page implements them with the public Canvas 2D API (`measureText`, `fillText`, `getImageData`) |

`WebText::with` asks the host for other faces, for the family of an app (2026-12-29, ours).

Our choices, to be reviewed: advances in 1/64 of a pixel, each glyph drawn at the nearest whole pixel; whole-pixel
advances only for `Smoothing::Mono`; the height of a capital measured on an `H` of 512 px, and taken as 0.7 of the letter
where the browser does not tell it; no kerning and no shaping; the order and the joined
letters of a text from right to left are of `uui-bidi`, a Hebrew or Arabic letter is drawn with its marks in one call, and a
joined form drawn in the box of U+FFFF, which Unicode gives to no character, is taken as missing and gives place to its letter; smoothed text even in
the themes that ask for text without smoothing (thresholds 64, 85 and 110 were tried on 2026-12-21, and each one lost
stems or joined letters).

Measured here on 2026-12-24, without a window, in Chrome 159 and Firefox 162 on Windows 11: four faces, 22 sizes from 9 to 96 px and three weights at 14 px,
96 fonts in each. Chrome draws the same box for every character that no font has. Firefox writes the number of the character in the box, and only its place, size, advance and
corners are the same. Those four tell the characters that are missing from all the presentation forms from U+FB50 to U+FBFF and from U+FE70 to U+FEFC that this machine has: none
was taken for the other in any of the 192. No font without the forms was at hand, so the letter that takes the place of a form was seen only in the test
of the crate. Safari was not measured.

Marks over the joined forms, looked at on 2026-12-24 in Chrome 159 with the same letters as in `uui-text-gdi`, at weights 400 and 700: they are in their places in Segoe UI, Tahoma and Arial, so the forms stay. The way of `uui-text-gdi`
would not do: a U+200D at the end of a text is dropped, and an initial letter with a mark comes out alone (23.88 wide, and not 8.68).

Light letters are heavier than dark ones when a browser draws them. Measured on 2026-12-29 in Chrome 159 on Windows, by the public canvas and by a picture of the page: "Inserir Tabela" in Segoe UI at 14 covers 73,423 drawn in white and 53,057 in black, and the same text of the page, white on something
dark in a layer, has the weight of the white one to the pixel. So `LIGHT` has them drawn light in the dark form of a look. Not measured in Firefox, Safari or another system.
