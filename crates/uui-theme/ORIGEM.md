# Origin — uui-theme

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`); `src/motion.rs` has a part under BSD-3-Clause too.

Skeleton of the boundary between `universal-ui` and the UniversalBox personalities, 2026-12-08. Contract and
reasons: [`../../docs/estrutura-e-fronteira.md`](../../docs/estrutura-e-fronteira.md).

## Where each thing came from

- The design is ours, from `docs/temas.md` §3, §3.1 and §6.1, from
  `../../../universal-box/docs/projeto/18-visual-dos-controles.md` §1 (behaviour of the guest, drawing of the
  visual; system colours travel with the visual) and from the parts our clean `ubox-ui-era` draws.
- `COLORREF` (`0x00BBGGRR`) and indexing colour tables by the public `COLOR_*` numbers: public Windows SDK
  conventions, already declared in `../ubox-ui-era/ORIGEM.md`.
- No code, table or comment from another project was copied, except in `src/motion.rs` (below). No dependency besides `uui-scene`.

## Prior knowledge declared

- Describing chrome as a **part plus a state**, painted into a given rectangle, is the shape of public theme
  interfaces (for example the documented `DrawThemeBackground` of `uxtheme`, which takes a part, a state and a
  rectangle). Only the idea of the interface is used; the `Part`, `State`, `Edge`, `Metric` and `Label` sets are
  ours, chosen from what our era themes and the Win32 personality draw.

## 2026-12-21: `style`

`Common`, `Style` and `nearest`: the common components of `docs/temas.md` §3.1 and the part names of `docs/tema-xp-like.md` §5.3 and `docs/tema-7-like.md` §5.3 (without task bar, Start and tray). Additive: the personality's `Theme` did not change. Compiled.

`edge` (`draw_edge`, used by every theme): the order of the layers, who owns the corners and what a missing side does come from our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21), recorded in `../uui-theme-era/ORIGEM-xp-like.md`.

## 2026-12-22: tokens, corners, effects, ink

- `token`, `Tuning`: names from the general to the specific, joined with dots, after the token layers that Material 3 publishes (m3.material.io, "Design tokens"). Only the idea and the form of the names; the `uui.*` names, the value notation and the fixed-point shares are ours. The `md.*` names belong to `uui-theme-material`.
- `Corner`, `Effect`, `Size`, `TextRole`: ours, one entry for each choice the themes here make differently.
- `Ink`, the press a theme may draw moving: ours, for the ripple Material 3 describes. The engine keeps the time and the place, the theme draws.
- `State::EMPHASIZED`: ours, for the selected rows of the list the keyboard works in, which the desktops paint stronger.
- `Style::spill` and `Style::reach`, how far a part is painted outside its rectangle: ours, for the damage of the engine.
- A line height given without its letters, or the reverse, keeps the proportion of the theme; a line lower than its letters becomes 5/4 of them. Our choice.
- `Size::RowPad`, `Common::SpinButton`, the `Place` of a column header, `ColorRole::InverseLink` and `Style::header_text`: ours. The first and the fourth exist because Material 3 publishes them (space of a list item, action of a snackbar); without a value of its own a theme uses the gap and the colour of the text.
- `Common::{Select, ListFrame}`, the `Place` of a tab, the `foot` of a dialog, `State::{NEAR, AFTER_SELECTED, NESTED}`, `TextRole::{Tab, Segment, Navigation}`, `Size::{NavigationIcon, ExpanderHeader}`, `GroupTitle` and the hooks `Style::{group_title, list_corner, expander_icon}`: ours, for what the WinUI, iOS and Windows 10/11 themes draw differently. Each has a fallback, so the other themes keep their pixels.

## 2026-12-23: waves and loading

- `Common::{ProgressWave, ProgressRingWave, Loading, LoadingBusy}`, `Common::is_rare`, `Style::waves`, `Size::{ProgressRing, Loading}`: ours. They exist because Material 3 Expressive publishes a wavy progress and a loading indicator; a theme without them draws the progress and the busy ring it has.

## 2026-12-23: movement

`src/motion.rs`: `bezier` is ours, by bisection. `busy_lines` and `busy_ring` have the times and the curves of Flutter,
`packages/flutter/lib/src/material/progress_indicator.dart`, at commit `fd84ba6db81a704a5cc59ea539c3ecc244c930b3` (BSD-3-Clause), written again in
integers: two lines in 1800 ms, each with a curve for its start and another for its end; an arc that grows and shrinks in 1333 ms and turns
in 2222. The Material, macOS and iOS themes draw their bar with them; that macOS and iOS do so is our choice.

What is busy gets the time, and not a phase, so that each theme has its own period. Ours too: the 2048 ms of the era themes, and the 120 ms in which a switch slides when a theme says nothing (`Style::moves`).

`src/moves.rs`, and `Motion`, `Animation` and `uui.motion.*` in `src/token.rs`: ours. The spring is the solution of the damped harmonic oscillator
of a textbook, in integers, with the exponential and the sine by their series; a test compares it with the same equation in floating point. That
Material 3 and iOS give springs as a damping ratio and a stiffness is their published notation; no values of theirs are here. Three settings, with `auto` the
default, are Eric's (2026-12-23). The words are those of CSS and of common settings.

`Tuning::moves` looks only at the last token that is set, since those of movement are the last ones, and `Tuning::text_or` only for those of its role (2026-12-25, ours).

The licence of what `src/motion.rs` has of Flutter:

```text
Copyright 2014 The Flutter Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above
      copyright notice, this list of conditions and the following
      disclaimer in the documentation and/or other materials provided
      with the distribution.
    * Neither the name of Google Inc. nor the names of its
      contributors may be used to endorse or promote products derived
      from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## 2026-12-26: sizes of a button

`ButtonSize`, `IconButtonWidth` and `ButtonForm` have the names and the choices of Material 3 (`md.comp.button.<size>`, `md.comp.icon-button.<size>`; numbers in `../uui-theme-material/ORIGEM.md`). A theme without sizes grows its own
button, its label and its icon in the proportions of those numbers: `small` is the button of the theme. That is ours, and so is that a square button is, in such a theme, the ordinary one. A filled toggle button that is off is drawn as an outlined one there, or it would look on;
one that is on stays down in 3.11, 9x, 10 and the 7-like, and is filled in the iOS theme (`uui-docs/tests/toggles.rs` checks all of them).

`Common::JoinedButton`, `FabKind`, `FabSize`, `Style::{group,split,fab,fab_menu}` (2026-12-26) follow the choices that Material 3 publishes; what a theme without them draws is ours: its segments, two of its buttons one pixel apart, and a menu.
