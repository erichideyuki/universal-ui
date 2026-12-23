# Origin — uui-theme

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`).

Skeleton of the boundary between `universal-ui` and the UniversalBox personalities, 2026-12-08. Contract and
reasons: [`../../docs/estrutura-e-fronteira.md`](../../docs/estrutura-e-fronteira.md).

## Where each thing came from

- The design is ours, from `docs/temas.md` §3, §3.1 and §6.1, from
  `../../../universal-box/docs/projeto/18-visual-dos-controles.md` §1 (behaviour of the guest, drawing of the
  visual; system colours travel with the visual) and from the parts our clean `ubox-ui-era` draws.
- `COLORREF` (`0x00BBGGRR`) and indexing colour tables by the public `COLOR_*` numbers: public Windows SDK
  conventions, already declared in `../ubox-ui-era/ORIGEM.md`.
- No code, table or comment from another project was copied. No dependency besides `uui-scene`.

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
