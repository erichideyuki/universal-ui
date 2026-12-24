# Origin: uui-text-gdi

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository, and no code of another project read or used.

| What | Source |
|---|---|
| Each character drawn once in a bitmap in memory, and kept as how much of each pixel it covers | ours, the technique of `poc/janela/src/win32.rs`, which came from the UniversalBox client for Windows |
| Functions, `BITMAPINFOHEADER`, the numbers of `lfQuality` and `lfPitchAndFamily` | the published Win32 interface, by name and signature: SDK headers `wingdi.h` and `winuser.h` |
| `TEXTMETRICW` read as numbers of 32 bits: the first seven fields are height, ascent, descent, internal and external leading, average and maximum width | `wingdi.h` |
| `GetTextFaceW` tells which face the system took in place of one it does not have | its published contract |
| `CreateFontA`, `GetTextMetricsA`, `GetTextFaceA` when the wide function answers 0; the first eleven numbers of `TEXTMETRICA` and `TEXTMETRICW` are the same | `wingdi.h`, and the test on Windows 95 below |

Measured here on 2026-12-23, on Windows 95 (`w95 probe` of `poc/w95`): `CreateFontW`, `GetTextMetricsW` and `GetTextFaceW` are there and answer 0,
with the error 120 (`ERROR_CALL_NOT_IMPLEMENTED`); `GetTextExtentPoint32W` and `TextOutW` work.

Measured here on 2026-12-23, on Windows 11, only through the public interface:

- Segoe UI from 11 to 32 pixels with `ANTIALIASED_QUALITY` has letters of two weights: at 14 pixels the stroke of "1" is two dark pixels
  and that of "7" is less than one. With `CLEARTYPE_QUALITY`, the three colours averaged, all are even and the widths are the same.
- MS Sans Serif draws the same bar for every character it does not have, U+2022, U+2026 and U+FFFF among them, and
  `GetGlyphIndicesW` still answers that it has the first two. So a missing character is known by its drawing, equal to that of U+FFFF,
  which Unicode gives to no character.

Our choices, to be reviewed:

- Smoothed text is asked with `CLEARTYPE_QUALITY` and made grey. Where an "O" comes out of it with no grey (the published contract
  says that it follows the smoothing chosen by the user), `ANTIALIASED_QUALITY` is asked. On the Windows 95 of `poc/w95` the text comes without grey.
- The average of black on white and white on black, because the system does not smooth the two alike.
- A character the font does not have comes from the next face of the theme that has it, then from Segoe UI and MS Shell Dlg. ASCII always
  comes from the first face.
- Room of one height on both sides of a character, for what it paints out of its advance.
- One glyph for each character: no shaping, no kerning, advances in whole pixels.

Prior knowledge: `MS Shell Dlg` as a name every Windows gives to its dialog font.
