# Origin — uui-scene

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`).

Skeleton of the boundary between `universal-ui` and the UniversalBox personalities, 2026-12-08. Contract and
reasons: [`../../docs/estrutura-e-fronteira.md`](../../docs/estrutura-e-fronteira.md); drawing technique:
[`../../docs/tecnica-de-desenho.md`](../../docs/tecnica-de-desenho.md).

## Where each thing came from

- The design is ours, from `docs/temas.md` §3 and from the drawing needs of our clean `ubox-ui-era` (`Canvas`
  operations, the six control families, the 3.11 frame).
- `Rect` keeps the `[left, top, right, bottom]` layout of our `ubox-win-draw` and `ubox-ui-era`.
- No code, table or comment from another project was consulted or copied. No dependency.

## Prior knowledge declared

- The tier-0 operations (solid fill, 8×8 one-bit pattern, inversion, coverage mask, image copy, linear gradient)
  are common raster-graphics primitives; the selection follows what the era themes draw and what a host 2D API
  can accelerate (`tecnica-de-desenho.md` §3.4).

## 2026-12-21: `shape`

Rounded rectangles, rings, lines, polygons, translucent fills and shadows composed from the tier-0 operations. Derived from our `poc/janela/src/vector.rs` (16 samples per border pixel, quick test by the pixel centre). Ours: the quadratic fall-off of the shadow, the brushes. Compiled and tested (`uui-core/tests/tree.rs`).
