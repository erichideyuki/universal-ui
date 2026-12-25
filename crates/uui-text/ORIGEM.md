# Origin — uui-text

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`).

Skeleton of the boundary between `universal-ui` and the UniversalBox personalities, 2026-12-08. Contract and
reasons: [`../../docs/estrutura-e-fronteira.md`](../../docs/estrutura-e-fronteira.md); engines planned:
[`../../docs/tecnica-de-desenho.md`](../../docs/tecnica-de-desenho.md) §5.

## Where each thing came from

- The design is ours: one engine both measures and draws, so extents match drawing; the caller keeps the layout
  rules (line breaks, prefixes, ellipses, tabs).
- The sign of `FontSpec::height64` follows the documented public `LOGFONT.lfHeight` convention: negative is the height
  of the characters, positive the height of the cell. The unit is ours, 1/64 of a display pixel, so a personality
  passes the guest's value times 64.
- Advances and the height of a capital (`FontMetrics::cap64`) are also in 1/64 of a pixel: our choice, so that a line
  has its real width and a label its real middle at any scale.
- No code, table or comment from another project was consulted or copied. No dependency besides `uui-scene` and `uui-bidi`.
- `Text::each`: a Hebrew or Arabic letter and the marks after it are one thing to draw (`docs/rtl.md` §3). The test of what a
  mark is comes from `uui-bidi`.

## Prior knowledge declared

- None beyond the public `LOGFONT` convention above.
