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
- No code, table or comment from another project was consulted or copied. No dependency besides `uui-scene`.

## Prior knowledge declared

- Describing chrome as a **part plus a state**, painted into a given rectangle, is the shape of public theme
  interfaces (for example the documented `DrawThemeBackground` of `uxtheme`, which takes a part, a state and a
  rectangle). Only the idea of the interface is used; the `Part`, `State`, `Edge`, `Metric` and `Label` sets are
  ours, chosen from what our era themes and the Win32 personality draw.

## 2026-12-21: `style`

`Common`, `Style` and `nearest`: the common components of `docs/temas.md` §3.1 and the part names of `docs/tema-xp-like.md` §5.3 and `docs/tema-7-like.md` §5.3 (without task bar, Start and tray). Additive: the personality's `Theme` did not change. Compiled.

`edge` (`draw_edge`, used by every theme): the order of the layers, who owns the corners and what a missing side does come from our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21), recorded in `../uui-theme-era/ORIGEM-xp-like.md`.
