# Origin — uui-scene

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`).

Skeleton of the boundary between `universal-ui` and the UniversalBox personalities, 2026-12-08. Contract and
reasons: [`../../docs/estrutura-e-fronteira.md`](../../docs/estrutura-e-fronteira.md); drawing technique:
[`../../docs/tecnica-de-desenho.md`](../../docs/tecnica-de-desenho.md).

## Where each thing came from

- The design is ours, from `docs/temas.md` §3 and from the drawing needs of our clean `ubox-ui-era` (`Canvas`
  operations, the six control families, the 3.11 frame).
- `Rect` keeps the `[left, top, right, bottom]` layout of our `ubox-win-draw` and `ubox-ui-era`.
- No code, table or comment from another project was copied. For `scale` the behaviour of other libraries was compared
  (below). No dependency.

## Prior knowledge declared

- The tier-0 operations (solid fill, 8×8 one-bit pattern, inversion, coverage mask, image copy, linear gradient)
  are common raster-graphics primitives; the selection follows what the era themes draw and what a host 2D API
  can accelerate (`tecnica-de-desenho.md` §3.4).

## 2026-12-21: `shape`

Rounded rectangles, rings, lines, polygons, translucent fills and shadows composed from the tier-0 operations. Derived from our `poc/janela/src/vector.rs` (16 samples per border pixel, quick test by the pixel centre). Ours: the quadratic fall-off of the shadow, the brushes. Compiled and tested (`uui-core/tests/tree.rs`).

A veil of one colour over a rounded rectangle goes in rows of constant coverage, and only the pixels of the border are sampled.
`blend_stroke` is the border with an opacity, for `uui-view`.

## 2026-12-22: `scale`

`Scale`, `px`, `stroke`, `mid` and `fit`: ours. How Flutter 3.50.4, Compose (AndroidX `c6ccc207`), egui 0.38.1 and Avalonia 12.2.2 place controls at fractional scales was compared first; nothing was copied. Our choices: 16.16 fixed point, a measure converted once and before any sum, what is not zero never becomes zero, a larger measure never comes out smaller.

## 2026-12-22: `Target::scale` and `Scaled`

Ours: a drawing whose detail depends on the scale (the strokes of an icon) asks the target; the tree wraps the target of the
host once, so renderers do not need to know it.
- `Offset`, a target moved, for a popup with a surface of its own (2026-12-23, ours).

## 2026-12-23: `Shape`, `Target::veil`, `Target::shape` and `Target::polygon`

Ours: operations with a default, so that a target may keep a whole shape or paint a translucent rectangle by rows; a target
that does not know them gets the tier-0 operations. The shapes no longer test 16 samples for each pixel: on each line of
samples they find where the border is (the half chord of a circle, a few steps from the line before; an integer square root
for the first) and count. The coverage is the same, and `tests/shapes.rs` compares it with the definition.

## 2026-12-23: `Target::begin_group` and `end_group`

Ours: one opacity for all that is drawn between the two. That a group is painted and then mixed as one image, as the opacity of CSS and
SVG, is prior knowledge; how it is done is of each target, and one that cannot answers false.

## 2026-12-23: polygons of up to 256 sides

Ours: `polygon16` for the outline of a wave or of a round shape. Only the sides that cross a row are looked at for it, and a row in several pieces is added up
piece by piece. Every pixel is what the definition by samples gives, which `tests/shapes.rs` checks.

## 2026-12-24: `Mirror`, `upright`, `Target::mask_back` and `mirrored`

Ours, designed in `docs/rtl.md` §2: a target turned over, left for right, for windows that read from right to left. No code of a toolkit was
read for it. That such windows are drawn turned over, and that images may keep their pixels in them, comes from the published pages named in "Sources" of
that document. In a mirrored window of Windows bitmaps turn over by default; here they do not, and that is our choice, for the Windows themes too.

## 2026-12-25: one to one

Ours: `Scale::px` and `Scale::stroke` answer at once when the scale is one to one, with the same numbers. The rest of `px` is not copied into every place that
asks.

## 2026-12-29: a target of one colour

Ours: `Tinted` gives everything that is drawn on it the same colour, for the mark of a tab that has a colour of its own.
