# Era visuals — `ubox-ui-era`

Status: first reusable module of `universal-ui` for the era visuals, 2026-12-08. The approved request
is pedido 02, kept with the orchestrator (no request file is changed by this round). Licence:
MPL-2.0, the same as the library; see
[`../crates/ubox-ui-era/ORIGEM.md`](../crates/ubox-ui-era/ORIGEM.md).

The module is the drawing half of the UniversalBox `Visual`: the selection among native, 3.11, 9x, XP,
7 and 10/11, the palettes, the six control families of `user/visual.rs` and the 3.11 frame of
`user/frame.rs`, and the 10/11 frame of bridge spec w11/01 (§2.5). It is consumed without the UniversalBox and carries no process, personality or
guest-memory concept.

## 1. Scope and non-goals

In scope:

- the six visual options and the painter each one resolves to;
- the 21-colour system palette of each version visual, and the host-palette entry for native;
- the drawing of push button, check box, radio button, group box, field frame and drop-down button;
- the measures, rectangles and chrome of the 3.11 top-level frame, as a choice separate from the
  control visual;
- off-screen pixel tests against our own reference images.

Out of scope, by design:

- behaviour: state, mouse, keyboard, focus traversal, hit-testing, accessibility, menu tracking;
- text: labels, titles, menu items, fonts, metrics and the dotted focus rectangle (the theme says
  whether the common component should draw dots, but does not draw them);
- the host painter itself, the host environment reading and the platform window;
- Material 3, the Material controls and the POC's hover state;
- anything of the guest: process, memory, messages, `W16`, GDI handles, boxfiles.

## 2. Contract

### 2.1 Selection and painter

```rust
pub enum EraVisual { Native, W311, W9x, Xp, W7, W10 }
pub enum Painter { W311, W9x, W10 }
```

`EraVisual::painter()` resolves exactly as the reference `Visual::painter`:

| visual | painter | palette |
|---|---|---|
| Native | 10/11 (documented fallback) | none; the host palette enters through `Theme::new` |
| W311 | 3.11 | `Palette::W311` |
| W9x | 9x | `Palette::W9X` |
| Xp | 9x (pending) | `Palette::W9X` (pending) |
| W7 | 10/11 (pending) | `Palette::W10` (pending) |
| W10 | 10/11 | `Palette::W10` |

`EraVisual::uses_host()` is true only for native. The contract is: the consumer asks the host for its
painter and colours; when the host has no painter, the crate's drawing is the already-covered 10/11
fallback with the host palette. This is not a new theme.

XP and 7 are marked but not drawn: inventing their appearance would be a trade-dress decision, so they
keep the reference's nearest drawing and palette until a round has the measures and the decision.

### 2.2 Palettes

`Palette` holds the 21 system colours in `ColorIndex` order, as COLORREF (`0x00BBGGRR`). The 3.11 array
comes from bridge spec w311 T-07. The 9x and 10/11 arrays are **prior knowledge**, registered in
`../../universal-box/docs/projeto/fontes-publicas.md` line 23 (the public default `GetSysColor`
schemes; no page opened), reproduced in the clean reference; they are not bridge measurements and must
be replaced by a host `GetSysColor` test for 10/11 and a bridge request for 9x.
`Palette::from_colorrefs` is the entry for a host palette. `Theme::new(visual, host)` fixes the
version palettes and uses `host` only for native. `Theme::color`, `Theme::colors`, `Theme::face`,
`Theme::focus_dots` and `Theme::field_inset` are the small queries the common components need.

### 2.3 Controls

`Theme` paints, on a caller-owned `Canvas`:

| method | states covered | what it does not draw |
|---|---|---|
| `push` | pushed, default, focused and all eight combinations | label, font, focus dots; returns the 1-pixel label offset of the old painters |
| `checkbox` | unchecked, checked, indeterminate; each also pushed | label, focus dots |
| `radio` | unchecked, checked; each also pushed | label |
| `group` | one frame | caption |
| `field_frame` | normal, focused | interior, text |
| `drop_button` | released, pressed | the rest of the combo box |

`Canvas` owns a `&mut [u32]` (`0x00RRGGBB`), a width, a height and a clip. Colours enter as COLORREF;
the canvas converts. A partial repaint is a `set_clip`; nothing allocates.

### 2.4 Frame

The frame is a separate API from the controls:

```rust
pub const CAPTION_HEIGHT: i32 = 20;       // CYCAPTION, bridge spec w311 T-07
pub const CAPTION_BUTTON_WIDTH: i32 = 18; // CXSIZE
pub const MENU_BAR_HEIGHT: i32 = 18;      // CYMENU
pub const FRAME_WIDTH: i32 = 4;           // SM_CXFRAME = BorderWidth 3 + 1 (T-07)
pub const THIN_FRAME_WIDTH: i32 = 1;      // SM_CXBORDER, the reference's f == 1 border

pub enum Frame311Border { Thick, Fixed, Dialog, Thin, NoBorder }
pub enum Frame311Button { Minimize, Maximize }
pub enum Frame311WindowState { Normal, Minimized, Maximized }

Frame311Layout::new(width, height, Frame311Style::default(), window)
paint_311(&Palette, &mut Canvas, &Frame311Layout, Frame311State {
    active,
    pressed: Option<Frame311Button>,
    system_menu_selected,
    menu_selected: Option<Rect>,
}) -> Frame311Text
```

The four-pixel frame is the measured `SM_CXFRAME`: 4 = `BorderWidth` 3 + 1 (w311 T-07);
`SM_CXDLGFRAME` also measures 4. `Frame311Style` chooses the border/caption shape (`border`), whether there is a caption, the
system-menu box, the minimize and maximize buttons and the menu band. `Frame311Layout` gives the
effective border, the caption (optional), the system-menu box, the buttons, the menu band, the title
text rectangle and the client rectangle. `Frame311Text` gives the title rectangle (when there is a
caption) and colour and the menu rectangle and colour, so the caller's text engine draws the title and
the labels.

`paint_311` covers the drawing paths of the reference `frame.rs`:

- **Borders:** `Thick` (four-pixel ring in the active/inactive border colour, black outlines and
  corner notches), `Fixed` (four-pixel ring, no notches), `Dialog` (four-pixel ring in the
  active/inactive caption colour, no notches), `Thin` (one-pixel black outline) and `NoBorder`.
- **Caption:** active and inactive; optional; the caption line.
- **System menu:** the box, its glyph, and the inverted box while the system menu is selected.
- **Caption buttons:** minimize and maximize, normal and pressed, with the reference's pressed bevel
  and shifted glyph. The maximize button becomes the restore glyph when the layout is maximized; the
  minimize button becomes the restore glyph when the layout is minimized, as the reference does.
- **Menu band:** the fill, the bottom line, and the highlight fill of the caller-provided selected
  item rectangle (`Frame311State.menu_selected`). Which item is selected, the item widths and the
  labels are the caller's; the theme only paints the highlight. When the caller draws the selected
  label, it uses `ColorIndex::HighlightText`, as the reference does.

A maximized layout is borderless (`NoBorder`, frame zero) and keeps the caption at the top edge, as
the reference's `frame_of` does; a minimized one keeps the normal border. The palette is an argument:
the caller can use `Palette::W311` (the frame's own colours) or the selected control palette, which is
what the reference does today. That
choice is pending (§7). Menu tracking, the item widths and labels, title/menu fonts and frame
hit-testing are outside this module; the selected item's highlight is in, from the caller's rectangle.

### 2.5 Frame 10/11

`src/frame10.rs`, from bridge spec w11/01 (the answer to request 022), measured on Windows 11 26200:

```rust
Frame10Metrics::for_dpi(dpi) -> Option<Frame10Metrics>   // 96, 120, 144, 168, 192 only
Frame10Layout::new(width, height, metrics, Frame10WindowState::{Normal, Maximized}, icon)
layout.hit(x, y) -> Frame10Part        // resize bands, caption, system menu, buttons = drawn boxes
paint_10(&mut Canvas, &layout, &Frame10Style { dark, accent, active_bar, icon },
         &Frame10State { active, buttons: [Frame10ButtonState { hover, pressed }; 3], close_disabled })
    -> Frame10Text                     // icon cell, title rect, baseline, font px, colour, shadow
hover_level(from, entering, elapsed_ms) -> u8
```

The layout is in window coordinates, the invisible resize bands included, as the spec measures. The
painting covers the translucent border (blended over what the caller put behind), the rounded corners,
the bar, the three caption buttons (hover with its fade, press, inactive, accent on, disabled close,
restore when maximized). Icon, title text and shadow are the caller's. The choices the spec leaves open
are in [`../crates/ubox-ui-era/ORIGEM.md`](../crates/ubox-ui-era/ORIGEM.md), "10/11 frame: our choices
and gaps".

## 3. Where the expected values come from

| value | origin |
|---|---|
| six options, painter resolution, palette selection | clean reference `../../universal-box/personality/win16/src/user/visual.rs`; clean canvas port `../poc/janela/src/visual.rs` |
| 3.11 palette | spec w311 T-07, reproduced by the clean reference and the clean POC |
| 9x and 10/11 palettes | **prior knowledge**, registered in `../../universal-box/docs/projeto/fontes-publicas.md` line 23 (public default `GetSysColor` schemes; no page opened), reproduced in the clean reference; **to be replaced** by a host `GetSysColor` test for 10/11 and a bridge request for 9x |
| control drawing order and pixel tables | clean reference `visual.rs` |
| 3.11 frame measures | bridge spec w311 T-07: `SM_CXFRAME` 4 = `BorderWidth` 3 + 1; `SM_CXBORDER` 1; also quoted by `../../universal-box/personality/win16/src/user/frame.rs` |
| 10/11 frame measures, colours and states | bridge spec w11/01 (`../../universal-box/docs/plataformas/w11/01-moldura-de-janela.md`), section cited at each value; the open points in `ORIGEM.md` |
| 3.11 frame chrome | clean reference `../../universal-box/personality/win16/src/user/frame.rs` |
| reference images | **regression lock of this crate's own drawing**, generated from it; not an expected value from the bridge and not a capture of the original; no external image, font or theme |

The native split, the frame-vs-controls split and the host-painter contract are the library's
own layering (`temas.md` §2, §2.1, §3 and §6.1; `18-visual-dos-controles.md` §1, §2a and §5).

No vendor bitmap, theme, icon or font enters the repository. The visuals are our own evocations, as
`18-visual-dos-controles.md` §3 and `temas.md` §8 require.

## 4. Modularisation yardstick (workflow F)

- **Behaviour** is one implementation in the common components; this crate draws only. It receives a
  rectangle and a state and returns geometry or a text offset. It never owns state, focus or input.
- **Theme drawing** is this crate. The shared pieces are the canvas, the palette type and the 9x bevel
  helper; the per-theme pieces are the three painter arms. A new era visual is a new `EraVisual`
  variant plus the corresponding painter, not a copy of a component.
- **Frame and controls are separate choices.** `frame311` has its own types and does not depend on
  `Theme`; `paint_311` takes a palette. A 3.11 frame can sit on 9x controls and vice versa.
- **Host stays outside.** Native is a selection marker (`uses_host`, `palette() == None`), not a fourth
  painter. The host toolkit painter, the environment read and the native control creation belong to
  the universal-ui host layer. The crate owns only the host-palette entry and the documented fallback.
- **No guest concepts.** The module has no process, personality, message, handle, boxfile or memory
  type. The names are the public `COLOR_*` and `CYCAPTION`/`CXSIZE`/`CYMENU`/`CXFRAME` metrics because
  they are the interface being implemented, not because the guest is present.
- **No more than the slice needs.** Material, fonts, menu tracking and labels, hit-testing, hover and
  other controls are left out; each would need its own reference round. The frame drawing states that
  the reference already represents are in this slice.

## 5. Tests

### 5.1 Artefacts

- `tests/contract.rs` is the text artefact: the 21 `COLOR_*` indices, the three palettes, painter and
  palette resolution, face, focus dots, field inset, the five frame metrics, the frame rectangles for
  the thick/fixed/dialog/thin/no-border variants, the maximized/minimized and no-caption layouts, the frame text
  contract, the push text offset, the canvas clip, the system-menu inversion and the selected menu
  item highlight.
- `tests/frame10.rs` checks the 10/11 frame against the w11/01 tables: measures at the five DPIs,
  boxes, glyph places, icon and title, maximized layout, resize bands and click zones, colours with the
  accent off and on, the border blend, the corners and the painted states. Each expected value names
  its section of the spec, or `nosso` for our own choice.
- `tests/reference_images.rs` is the image artefact: twenty-five PPM images compared pixel by pixel.
  The 10/11 control images are in quarantine for the `visual.rs` rewrite and return with it.

The images are one per control family for w311 and w9x (6 × 2 = 12) plus thirteen 3.11 frame images.
Each control-family image holds all states of the reference:

| family | states |
|---|---|
| push | normal, default, focused, pushed, pushed+default, pushed+focused, default+focused, pushed+default+focused |
| checkbox | unchecked, checked, indeterminate, each pushed |
| radio | unchecked, checked, pushed, pushed+checked |
| group | the frame |
| field | normal, focused |
| drop | released, pressed |

The frame images exercise the drawing paths of `frame.rs`:

| frame image | state |
|---|---|
| `frame-w311-active` | thick frame, active, all buttons and menu |
| `frame-w311-inactive` | thick frame, inactive |
| `frame-w311-active-maximized` | borderless maximized layout and restore glyph on maximize |
| `frame-w311-active-minimized` | normal border and restore glyph on minimize |
| `frame-w311-active-min-pressed` | minimize held down, pressed bevel and shifted glyph |
| `frame-w311-active-max-pressed` | maximize held down, pressed bevel and shifted glyph |
| `frame-w311-active-system-menu` | system-menu box selected and inverted |
| `frame-w311-active-menu-selected` | selected menu item filled with the highlight colour |
| `frame-w311-active-dialog` | dialog border ring in the active caption colour |
| `frame-w311-inactive-dialog` | dialog border ring in the inactive caption colour |
| `frame-w311-active-fixed` | fixed four-pixel frame without notches |
| `frame-w311-active-thin` | one-pixel border |
| `frame-w311-active-no-caption` | no caption, menu band directly below the border |

The comparison is exact, off-screen, with no window and no font. These images are a **regression lock
for our own drawing**, not an expected value from the bridge and not a capture of the original
system. The push scene uses a light-blue COLORREF behind the buttons so the rounded 3.11 corners are
visible; the other scenes use the visual's dialog face and window colour. `tests/common/mod.rs`
renders the scenes and holds the small PPM codec; the images are generated by the same public API the
tests call, never by a screenshot of another system.

### 5.2 Commands

```text
cd crates\ubox-ui-era
$env:CARGO_TARGET_DIR = "$env:TEMP\ubox-ui-era-target"
cargo test
cargo test --target i686-pc-windows-msvc
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --target i686-pc-windows-msvc -- -D warnings
cargo check --lib --target riscv32imac-unknown-none-elf   # the library is no_std
```

Regenerating the images is deliberate and only after an intentional drawing change:

```text
cargo test --test reference_images -- --ignored regenerate_references
```

While the 10/11 drawing is in quarantine, do not run the generator: it would recreate the 10/11 images
before the rewrite. The image set changes only in a round whose plan says so (workflow F, P4). Run
outputs do not enter the repository.

### 5.3 Host matrix

The slice is pure drawing and arithmetic. It has no window, font, DPI or platform API, so the exact
image comparison runs on every host. This round ran it on the local Windows 11 x64 and on the
`i686-pc-windows-msvc` target; the library also checks for `riscv32imac-unknown-none-elf`, proving it
does not reach for `std`. The host rows that exercise a real window, input or native painter belong to
the universal-ui engine and to the host layer, not to this crate.

## 6. How the UniversalBox consumes it

The box keeps its `Visual` parse, CLI, boxfile, `sys_colors`, frame hit-testing, menu tracking and
text drawing. The crate replaces the drawing bodies and the palette arrays.

1. **Dependency.** The self-contained crate is at `crates\ubox-ui-era` in `universal-ui`. A consuming
   crate can use a path dependency, for example from
   `../../universal-box/personality/win16/Cargo.toml`:
   `ubox-ui-era = { path = "../../../universal-ui/crates/ubox-ui-era" }`. The exact manifest change
   belongs to the consuming round; no manifest outside this crate was touched here.
2. **Selection.** Map `Visual` to `EraVisual`: nativo → `Native`, 311 → `W311`, 9x → `W9x`, xp → `Xp`,
   7 → `W7`, 10/11 → `W10`. `EraVisual::painter()` reproduces the old `Visual::painter()`; keep the
   old parse in the box.
3. **Palette.** In `apply_visual`, replace the old array with
   `visual.palette().unwrap_or(host).colors()` and copy it into `sys_colors`. `GetSysColor` keeps
   answering from the box's `sys_colors`; the crate only supplies the numbers. Native keeps the host
   palette read by the existing THEME path.
4. **Controls.** Replace the `vis_push`/`vis_checkbox`/`vis_radio`/`vis_group`/`vis_field_frame`/
   `vis_drop_button` bodies with a `Theme` call. The GDI-side adapter is the only new plumbing: the
   crate paints into a `Canvas` over a `u32` slice, so the consuming round either makes the target
   rectangle available as such a slice or paints into a small buffer and blits. The crate does not know
   GDI handles. Keep the label, font, dotted focus and hit-testing in the box; `Theme::focus_dots()`
   and `Theme::field_inset()` replace the old local decisions.
5. **Frame.** Keep the hit-test and menu-tracking logic (`frame_hit`, `frame_mouse`, `menutrack.rs`)
   and the text engine. Build `Frame311Style` from the window style bits: `WS_THICKFRAME` →
   `Frame311Border::Thick`; `WS_DLGFRAME` without thick → `Dialog` for a dialog and `Fixed`
   otherwise; `WS_BORDER` → `Thin`; no border → `NoBorder`. Pass `WS_CAPTION`, `WS_SYSMENU`,
   `WS_MINIMIZEBOX`, `WS_MAXIMIZEBOX` and the menu presence to the style, and the window state
   (`Normal`, `Minimized`, `Maximized`) to `Frame311Layout::new`. Replace the chrome part of
   `paint_frame` with
   `paint_311(&palette, &mut canvas, &layout, state)`, with `state.active`, `state.pressed` from
   `nc_press`, `state.system_menu_selected` from the menu track and `state.menu_selected` as the
   rectangle of the selected item (the box computes the item rectangles from its font and the menu
   track's selected index). Then draw the title in
   `Frame311Text.caption` with `caption_color` and the menu labels in `menu_bar` with
   `menu_text_color`. The frame still uses the selected palette, as the reference does today; the
   separate-palette decision is pending.
6. **Order.** Do the palette first (text-visible, no pixel risk), then the controls, then the frame. The
   box's `tests\notepad_invisivel.py --visual V --frame F` is the behavioural gate; this crate's images
   are the drawing gate. No box file is changed in this round.

## 7. Pending measures and decisions for the orchestrator

- **XP drawing and palette.** The visual is only marked. Its buttons, gradients, focus and palette need
  measures from the bridge or public documentation and a trade-dress decision; the crate does not
  invent them.
- **7 drawing and palette.** Same, for the glass/gradient look and its palette.
- **Palette sources.** The 9x and 10/11 arrays are prior knowledge (`fontes-publicas.md` line 23), not
  bridge measurements. Replace the 10/11 values with a host `GetSysColor` test and the 9x values with a
  bridge request.
- **10/11 drawing.** The flat shape is our own declared grammar (one-pixel edge, palette colours
  only), not a measure of the original. The rules, their sources and their tests are in
  [`../crates/ubox-ui-era/ORIGEM-reescrita.md`](../crates/ubox-ui-era/ORIGEM-reescrita.md).
- **Native host painter.** Which painter each host uses (uxtheme/WinUI 3, GTK, Qt, AppKit), how the
  off-screen component is created and copied, and how the host colours are read. The crate carries the
  selection and the palette entry; the host layer is not written. The 10/11 fallback has a dark branch
  only in the push button (the reference's); a dark host palette for the other controls is not
  designed.
- **High contrast and custom palettes.** A version visual always uses its built-in palette, as the
  reference does. Overriding it (for example with the host high-contrast colours in an old visual)
  needs an API decision and a reference round.
- **Frame palette.** Draw the 3.11 frame with `Palette::W311` or with the selected control palette
  (today's reference behaviour)? `temas.md` §2.1 has the background-from-controls proposal [P].
  The API accepts either.
- **Frame text and tracking.** Menu tracking (which item is selected), item labels and title/menu
  fonts, and the close button and button order of the 9x frame are pending (the 10/11 frame has them,
  from w11/01). The highlight fill of
  the caller-provided selected rectangle is already covered; frame hit-testing is common behaviour.
- **9x pressed push button.** The reference draws only a shadow outline, not a sunken bevel; changing it
  would be a new appearance.
- **10/11 frame gaps.** The spec's [H] points and our drawing choices (corner shape, smoothed stroke,
  restore shape, other DPIs, other accent colours, Windows 10 itself) are listed in `ORIGEM.md`,
  "10/11 frame: our choices and gaps". The two questions to the dirty side (the §1.4 coordinates and
  row 8 over close) were answered in the corrected spec and are in the crate.
- **Hover state.** The 10/11 frame buttons have the hover of w11/01. For the controls, `../poc/janela`
  added a 10/11 hover; the reference `visual.rs` has none. If the
  engine needs it, it is a new state with its own reference images.
- **Reference format.** PPM was chosen for exactness and zero dependencies. If the project prefers PNG,
  that is a tooling decision; the images themselves are ours either way.
- **Images across hosts.** The scenes are font-free, so the exact comparison is valid everywhere; if a
  future frame image includes text, workflow F's P3 (mask or do not compare across hosts) applies.

## 8. Provenance and licence

The full source table, the declared prior knowledge and the dependency statement are in
[`../crates/ubox-ui-era/ORIGEM.md`](../crates/ubox-ui-era/ORIGEM.md); the 10/11 rewrite rules are in
[`../crates/ubox-ui-era/ORIGEM-reescrita.md`](../crates/ubox-ui-era/ORIGEM-reescrita.md). The crate is
MPL-2.0, declares no dependency and contains no third-party code; the reference images were generated
from its own drawing code.
