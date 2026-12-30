# Drawing by program

`uui-paint` lets a program draw on any `Target` of universal-ui: a window, a picture, a page. The names and the shape of the API follow what Slint publishes
about its `Path`, `Image` and brushes; the code is ours.

```rust
let mut p = Painter::new(target, &mut cache);
p.transform(Matrix::rotate(20.0).then(&Matrix::translate(40.0, 40.0)));
p.clip_path(&path, FillRule::EvenOdd);
p.fill(&path, &Brush::Linear { from, to, stops: &stops }, FillRule::NonZero);
p.stroke(&path, &Brush::Solid(Color::rgb(0x203040)), &Stroke { cap: Cap::Round, dash: &[6.0, 4.0], ..Stroke::new(2.0) });
p.image(&picture, [0.0, 0.0, 64.0, 64.0], [10.0, 10.0, 40.0, 40.0], Filter::Smooth);
p.glyphs(&fonts, font, 11.0, &ink, &[Glyph { id, x, y }]);
p.group(0.5, |p| { /* one thing with one opacity */ });
```

| what | how it is |
|---|---|
| `Path` | `move_to`, `line_to`, `quadratic_to`, `cubic_to`, `arc_to`, `close`; `rect`, `round_rect`, `ellipse`, `append`; `Path::from_svg` |
| state | `save` and `restore` keep the transform, the clip, the opacity and `anti_alias`. `Matrix::fit` is the view box |
| brushes | a colour, a linear or a radial gradient, a picture again and again. The colours of a gradient are mixed first and multiplied by their opacity later, as in a canvas |
| pictures | an `Image` of `uui-scene`, a part of it, scaled and turned. Smaller, each pixel is the mean of all that falls in it |
| letters | the app gives the outlines (`GlyphSource`) and the places; the masks are kept in `Cache`, up to a number of bytes. A quarter of a pixel across, whole pixels down unless the text is turned. Above 256 pixels an em, or half a thousand across, they are paths |
| contrast of the text | `TEXT_CONTRAST`, one number for every machine. 32 is the ink of Chrome on Windows for Liberation Sans of 11 points (1.01 of it; 1.05 to 1.07 with 96, 0.98 to 0.99 with 0). Ubuntu, which Chrome fits to the pixels and makes thinner, has 1.16 of it (1.22 with 96) |
| a picture apart | `Pixels<Argb>` of `uui-render-soft`: drawn over nothing, and shown later as an `Image` |

## In a window

`uui_surfaces::Canvas` is a component that asks the app to draw, in logical pixels. After a change the app says where: `ui.get_mut::<Canvas<_>>(id)`, then
`change(Some(area), |drawing| ..)`, and only that is painted. The example is `crates/uui-platform-win32/examples/drawing.rs`.

## The same pixels everywhere

A place is `f64` and goes through the transform with additions, products and divisions only. Then it is a whole number of 1/256 of a pixel, and so is everything after it.
No function of the platform is called. `tests/digest.rs` has one number for 214 drawings; it is the same in x86-64, in i686 (SSE2) and in WebAssembly
(`tools/paint-digest.mjs`). A processor with only the x87 rounds `f64` in its own way and was not tested.

What is painted does not depend on the part that is asked for: a strip or a rectangle has the pixels of the whole.

## What it costs

`cargo run --release -p uui-bench --example paint`, a page of A4 at 96 dots an inch on the development machine, 2026-12-29, without LTO. The white page (0.4 ms) is in each. The letters are ours, with 16 curves in a ring.

| what | time |
|---|---|
| 3,000 letters, 60 different, empty cache (240 masks) | 1.8 ms |
| the same with the masks | 1.2 ms |
| the same, a mask made for every letter | 8.3 ms |
| 200 shapes of ten curves and 100 pixels, filled | 15 ms |
| the same shapes, stroked | 34 ms |
| a picture of 4000 × 3000 on 600 × 450 | 47 ms |
| in WebAssembly (Node): the letters, empty cache and with the masks | 2.7 and 1.5 ms |

A window is painted by strips from a list of what is drawn (`tecnica-de-desenho.md`): 371 KB at most with the page of letters, and 2.2 MB for a moment with the 200 shapes,
which have thousands of short rows. A program with that many shapes looks at `Painter::view` and leaves out what is not seen.

## What stays out

- Gradients that repeat or go around, blending other than over, blur.
- More than four groups one inside the other: from there on each thing has the opacity by itself.
- A pixel where two edges of one shape cross has the sum of both, up to the whole: a common simplification.
- Hinting, letters by subpixels, and fonts themselves: they are of the app.
