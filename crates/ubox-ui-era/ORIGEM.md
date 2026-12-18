# Origin — ubox-ui-era

> Licence: MPL-2.0, without the "Incompatible With Secondary Licenses" marker, the same as
> `universal-ui` and the UniversalBox (`../../LICENSE`; `../../../universal-box/docs/projeto/11-licencas-e-clean-room.md`).

`ubox-ui-era` is the first reusable module of `universal-ui` for the era visuals that the UniversalBox
can consume in its Win16 and Win32 personalities. It carries the selection between native, 3.11, 9x,
XP, 7 and 10/11, the built-in palettes, the drawing of the six control families of the reference
`visual.rs`, the 3.11 frame of `frame.rs` and the 10/11 frame of bridge spec w11/01. It carries no process, personality or guest-memory
concept. The contract is in [`../../docs/era-visuals.md`](../../docs/era-visuals.md).

## Where each thing came from

| What | Source | How it entered |
|---|---|---|
| Six visual options, painter resolution and the six control families | Our clean reference `../../../universal-box/personality/win16/src/user/visual.rs`, and its clean port to the canvas in `../../../universal-ui/poc/janela/src/visual.rs` | Ported to `src/visual.rs` and `src/palette.rs`. The pixel routines keep the reference's drawing order and values. The XP and 7 variants are added to the selection as the reference has them; they resolve to 9x and 10/11. |
| 10/11 control drawing (the `Painter::W10` arms) | Our own declared flat grammar over `Palette::W10`; the bridge has no 10/11 control-drawing line | Rewritten from the behaviour brief. Every rule, its source and its test are in [`ORIGEM-reescrita.md`](ORIGEM-reescrita.md). |
| 3.11 palette (21 system colours) | The clean reference reproduces `DEFAULT_COLORS` for the 3.11 visual; the same array is in the clean POC `../../../universal-ui/poc/janela/src/visual.rs`, whose comment records the origin as bridge spec w311, T-07 | Transcribed in `Palette::W311`. `tests/contract.rs` pins the array. |
| 9x and 10/11 palettes | **Prior knowledge**, registered in `../../../universal-box/docs/projeto/fontes-publicas.md` line 23 (2026-12-01 row: the public default colour schemes of Windows 95 and Windows 10, `GetSysColor` values; no page opened). The values are reproduced in the clean reference `visual.rs`, but they are not bridge measurements. | Transcribed in `Palette::W9X` and `Palette::W10`; `tests/contract.rs` pins both arrays. **The source must be replaced:** a host `GetSysColor` test for 10/11 and a bridge request for 9x. |
| `face`, `focus_dots` and `field_inset` queries | The clean reference's `visual_face` and `vis_focus_dots` decisions, and the clean POC's `Theme::face`/`field_inset` | Derived queries, not a new drawing: 3.11 uses the window colour as the dialog face, 9x and later the button face; 10/11 marks focus on the border; the field inset is the 9x bevel width (2) and the other frames' width (1). |
| 3.11 frame measures `CYCAPTION` 20, `CXSIZE` 18, `CYMENU` 18, `CXFRAME` 4 and the one-pixel thin border | Bridge spec w311, T-07: `SM_CXFRAME` measured 4 = `BorderWidth` 3 + 1 (`../../../universal-box/docs/plataformas/w311/27-testes-caixa-preta.md` line 160; the installation value in `../../../universal-box/docs/plataformas/w311/03-formatos.md` line 115); `SM_CXBORDER` 1 for the thin border. The clean reference `../../../universal-box/personality/win16/src/user/frame.rs` quotes the same T-07 metrics. | `src/frame311.rs`, public constants and `Frame311Layout`. |
| 3.11 frame chrome: thick/fixed/dialog/thin/no-border variants, optional caption, system-menu box and its selected inversion, minimize/maximize normal and pressed, restore glyphs of the maximized and minimized states, menu band and the selected menu item highlight | The clean reference `frame.rs` | Ported to `src/frame311.rs` with every drawing state the reference represents. The caller supplies the selected item rectangle; menu tracking, item widths and text are left to it. |
| 10/11 frame (`src/frame10.rs`): measures per DPI, border, corner radius, caption-button boxes and glyphs, icon and title places, resize bands, maximized layout, colours and states, hover fade | **Bridge spec w11/01**, "Moldura padrão de janela do Windows 11", the answer to request 022 (`../../../universal-box/docs/plataformas/w11/01-moldura-de-janela.md`; delivered on 2026-12-18 in the `universal-box2` checkout), measured on Windows 11 Pro 26200 at 96–192 DPI, light and dark, accent on title bar off and on. Each value cites its section (§1.1 to §5) in the code. | Written from the spec tables, nothing else. The POC frame (`../../poc/janela/src/frame.rs`: bar 30, button 46, border 1, glyph 10 and its colours) had no source and was **not** used; none of its numbers is in the crate. The choices the spec leaves open are listed under "10/11 frame: our choices and gaps" below. `tests/frame10.rs` checks the geometry and the colours against the spec tables, with the origin of each expected value marked. |
| `Canvas::blend` | Ours: per-channel alpha blend, rounded | Added for the translucent 10/11 border (w11/01 §4.0: grey ≈ 115 at ≈ 41 %, which gives the measured 47 over black and ≈ 197 over white). |
| Canvas and clipping | Our clean `../../../universal-ui/poc/janela/src/canvas.rs`; the `invert` colour rule is bridge spec w311, T-16 (`../../../universal-box/docs/plataformas/w311/29-barras-de-rolagem.md`): each component becomes 255 minus it | Reduced to the operations a theme needs (`fill`, `outline`, two line helpers, a clip and `invert` for the selected system-menu box). No text, fonts, images or scrolling. |
| Scope, layering and the separation of frame and controls | `../../docs/temas.md` §2, §2.1, §3 and §6.1; `../../../universal-box/docs/projeto/18-visual-dos-controles.md` §1, §2, §2a, §4 and §5 | The crate is the theme-drawing layer only. |
| Reference-image format | Binary PPM (`P6`, 24-bit RGB), written and read by `tests/common/mod.rs` | Ours; no encoder or decoder from another project. |
| Reference images | Generated by `cargo test --test reference_images -- --ignored regenerate_references` from the same public drawing API, on 2026-12-08, on the local Windows 11 x64 machine | Thirty-one files in `tests/reference/`: 18 control-family images (3.11, 9x and 10/11) and 13 frame images. No external image, theme, icon or font. |

## 10/11 frame: our choices and gaps

Everything in `src/frame10.rs` is a number of bridge spec w11/01 or follows a rule it states. What the
spec leaves open is below; the sceptic should read these first. Items marked [H] in the spec are gaps,
not guesses: the crate takes the approximation the spec gives, or leaves the value to the caller.

**Where the spec is read one way among two**

- **Icon and title places.** §1.4 gives x from the left visible border (x = 0 is its first pixel;
  window x 7 at 100 %), and the corrected spec says so with an example (icon drawing at window x 16).
  Maximized, the icon and the title do **not** keep their window x: the §3 table gives their places
  from the visible area per DPI (100 %: icon from x 2, text at 24), and the crate takes them from that
  table. Vertically they keep their window rows (§3: they rise exactly the frame). This replaces the
  earlier reading in window coordinates, which the dirty side corrected (2026-12-18).
- **200 % boxes.** §1.3 gives 92 × 55 with "the middle one 91", 1 px gaps and pitch 93. These agree if
  the pitch is from minimize to maximize (92 + 1); maximize to close is then 91 + 1. The crate keeps
  the 1 px gaps and the 91 px middle box.
- **Corner radius at 125 %.** The spec gives "9 to 10" and the rule ≈ 8 × scale; the crate uses 10.

**Our drawing choices (not in the spec)**

- The corner shape: a pixel is inside when its centre is inside the circle; no anti-aliasing. The inner
  edge of the border uses a concentric circle (radius − border).
- The 1 px stroke at 150 % and 175 % is drawn solid; the spec measured it smoothed to ≈ 1.5
  (`Frame10Metrics::stroke_smoothed` records it). The canvas has no anti-aliasing.
- The restore glyph: two overlapping hollow squares in the glyph square, the back one shifted by a fifth
  of the glyph (at least 2 px). The spec only says "the same size".
- The X at stroke 2 (200 %): each diagonal is 2 px wide horizontally.
- The minimize stroke is centred in the box (as measured at 100 %: y = 15); maximize, restore and close
  are centred squares (y 10–19 at 100 %, as measured).
- The icon cell starts where the default icon's drawing was measured to start (§1.4), which gives the
  6 px from the icon to the text at 100 % that §1.4 states; it is centred vertically in the bar below
  the top border ("approximately centred", §1.4).
- The title baseline is the row below the capital "S" rows measured in §1.4: a convention for the text
  engine, not a measure.
- The title rectangle ends at the minimize box: the gap before the buttons and the long-title cut are
  not measured [H] (§1.4, pending 4); the caller clips.
- The system-menu click zone is the measured `HTSYSMENU` at 100 %: window x 8 to 26 (the frame plus
  19 px), the bar below the top band (§1.5). At the other DPIs, and maximized, it is the frame plus
  19 × scale, our approximation [H]. Without an icon there is no system-menu zone (not measured).
- Over the caption buttons the top resize band has 8 rows, also where the top-right corner lies over
  close, so row 8 is already close; the 9-row corner holds only outside the buttons (§1.5, measured at
  100 %). The other DPIs were not measured over the buttons, and the crate applies the same rule [H]. The real
  pointer was not used on the edges (§1.5 [H]).
- The bottom resize corners are as tall as the bottom band; §1.5 gives their width only.
- The spec has no minimum window size. In a window too narrow for the three boxes, the boxes that would
  cross the left border are neither drawn nor hit (from minimize on), and the title rectangle is empty
  rather than inverted.
- The frame always has the three buttons. A window without minimize or maximize boxes was not measured.

**Colours**

- **Active bar with the accent off.** The original tints it from the wallpaper [H]; the spec recommends
  the plain grey of the inactive bar (243 light, 32 dark), which is the default. `Frame10Style::active_bar`
  lets a caller that samples a tone pass it.
- **Hover and press** are the spec's ratios over the bar (§4.0 and §4.1). With integer rounding they give
  exactly the measured 233 and 45 (hover over the plain grey) and (15, 128, 215) and (11, 126, 214) over the
  default accent, and the measured tinted values within ±1 (±2 for the dark press). The press over the
  plain active grey (237 light, 43 dark) is derived from the ratios, not measured: the spec measured press
  over the tinted bar only.
- **Disabled close glyph.** The four measured values (§5) on the plain bars. Elsewhere (accent on, or a
  caller's tone) the glyph moved 82 % towards the bar, the ratio the four measures share; derived, not
  measured. A disabled close shows no hover and no press: its hover was not measured [H].
- **Pressed on an inactive window** does not exist (pressing activates the window, §4.0); the crate draws
  the hover colour for it.
- **Another accent colour** [H] (pending 1): hover and press use the same ratios, the text and glyphs stay
  white; only the default accent (0, 120, 212) was measured.
- **Border:** grey 115 at alpha 105/255 (≈ 41 %, §4.0); with the accent on, the accent, opaque (§4.1).
- **Shadow:** only the first pixel's opacity was measured (§4.0); the crate returns it in `Frame10Text`
  and does not paint a shadow.
- **Hover fade:** linear, 100 ms in and 175 ms out (the spec: ≈ 100 ms and ≈ 150 to 200 ms; the curve is
  not measured). The press shows at once (§5).

**Not covered**

- DPIs other than the five measured: `Frame10Metrics::for_dpi` returns `None` and the caller builds the
  set; only the button width has the spec's approximation, `caption_button_width_for_dpi` (≈ 46 × scale,
  [H], §2).
- Windows 10: not in the study (pending 5). The frame is named 10/11 after the era; the numbers are
  Windows 11's.
- The extended title bar (§2): the spec says the buttons keep their normal size and place; the crate has
  no extended layout, and the hover there depends on the app [H] (pending 3).

## Prior knowledge declared

The clean-room rule allows language and common-algorithm knowledge, and asks that any other prior
knowledge used be declared. These are the only items in that class:

- **COLORREF packing** (`0x00BBGGRR`) and the **`COLOR_*` index numbers 0 to 20**. These are public
  Windows SDK names and conventions; the exact numbers are also present in the clean reference and in
  `../../../universal-ui/poc/janela/src/visual.rs`. `ColorIndex` records each public name and number
  next to the variant, and `tests/contract.rs` pins all 21 numbers.
- **The Windows 95 and Windows 10/11 default palettes** (`Palette::W9X`, `Palette::W10`). Prior
  knowledge, registered in `../../../universal-box/docs/projeto/fontes-publicas.md` line 23: the public
  default `GetSysColor` schemes, with **no page opened**. The values are reproduced in the clean
  reference `visual.rs`, but they are not bridge measurements. They must be replaced by a host
  `GetSysColor` test for 10/11 and a bridge request for 9x.
- **Binary PPM (`P6`, 24-bit RGB)**. A standard Netpbm format; the exact bytes this crate writes and
  reads are defined in `tests/common/mod.rs`. It was chosen because it is exact, inspectable, and needs
  no dependency in a crate that must stay free of them.

Everything else is either a public interface value recorded above or a drawing choice taken from our own
clean reference. No code, table or comment from Wine, ReactOS, another UI library or any other project
was consulted or copied. The pixel tables (the radio ring and dot, the check mark, the triangles) are
ours, from `visual.rs`; the palette indices are the public `COLOR_*` order, and the 9x/10/11 values are
the prior knowledge above.

## Dependencies

None. The library and the tests use only `core` and `std` (the tests). There is no build dependency, no
dev-dependency and no vendored code. The PPM codec is part of the test support. `Cargo.lock` therefore
contains only this package.

## Reference images

The thirty-one images are produced by the same code the tests exercise and compared pixel by pixel.
They are a **regression lock for our own drawing**, not an expected value from the bridge and not a
capture of the original system. They carry no font: labels, titles and menu items are the text
engine's, so the images contain chrome and colours only.

| Family | Files | States in the image |
|---|---|---|
| push | `push-w311.ppm`, `push-w9x.ppm`, `push-w10.ppm` | normal, default, focused, pushed, pushed+default, pushed+focused, default+focused, pushed+default+focused |
| checkbox | `checkbox-*.ppm` | unchecked, checked, indeterminate, each also pushed |
| radio | `radio-*.ppm` | unchecked, checked, pushed, pushed+checked |
| group | `group-*.ppm` | one frame |
| field | `field-*.ppm` | normal, focused |
| drop button | `drop-*.ppm` | released, pressed |

The thirteen frame images are 220 by 160 and use `Palette::W311`:

| File | State |
|---|---|
| `frame-w311-active.ppm` | thick frame, active |
| `frame-w311-inactive.ppm` | thick frame, inactive |
| `frame-w311-active-maximized.ppm` | borderless maximized layout, restore glyph on maximize |
| `frame-w311-active-minimized.ppm` | normal border, restore glyph on minimize |
| `frame-w311-active-min-pressed.ppm` | minimize pressed |
| `frame-w311-active-max-pressed.ppm` | maximize pressed |
| `frame-w311-active-system-menu.ppm` | system-menu box selected and inverted |
| `frame-w311-active-menu-selected.ppm` | selected menu item filled with the highlight colour |
| `frame-w311-active-dialog.ppm` | dialog ring in the active caption colour |
| `frame-w311-inactive-dialog.ppm` | dialog ring in the inactive caption colour |
| `frame-w311-active-fixed.ppm` | fixed frame without notches |
| `frame-w311-active-thin.ppm` | one-pixel border |
| `frame-w311-active-no-caption.ppm` | no caption, menu band below the border |

The `*` in the control rows is `w311`, `w9x` or `w10`. The push images use a light-blue COLORREF
`0x00FFC080` behind the buttons so the rounded 3.11 corners are visible; the
other scenes use the visual's dialog face and, for fields, the window colour.

## Known limits

- XP and 7 have no drawing or palette of their own; they resolve to 9x and 10/11. This is the reference's
  own pending state, not a new theme.
- The 9x and 10/11 palettes are prior knowledge (§ above), not bridge measurements. A host
  `GetSysColor` test must replace the 10/11 values and a bridge request the 9x values.
- The 10/11 control drawing is our own declared flat grammar (one-pixel edge, palette colours only),
  not a measure of the original; the rules and their tests are in `ORIGEM-reescrita.md`.
- Native has no built-in palette and no host painter in this crate. The consumer asks the host; when no
  painter exists, the crate's fallback is the 10/11 drawing with the host palette, as the reference does.
- The 3.11 frame drawing covers the thick, fixed, dialog, thin and borderless variants, the optional
  caption, active/inactive, pressed minimize/maximize, the restore glyphs of the maximized and
  minimized states, the selected system-menu box, the menu band and the selected menu item highlight.
  Menu tracking (which item is selected), item widths/labels, title and menu text/fonts, and
  hit-testing are outside this module; the caller supplies the selected rectangle.
- The 9x pushed push button is a shadow outline rather than a sunken bevel, because that is the
  reference behaviour; changing it would be a new drawing decision.
- The controls have no hover state: the one in `../../../universal-ui/poc/janela` is not in the
  reference `visual.rs` and is not here. The 10/11 frame's caption buttons do have hover, from bridge
  spec w11/01 §4 and §5.
- The 10/11 frame's open points are in "10/11 frame: our choices and gaps" above.

The full list of pending measures and trade-dress decisions is in `../../docs/era-visuals.md` §7.
