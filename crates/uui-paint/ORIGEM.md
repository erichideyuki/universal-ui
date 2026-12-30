# Origin — uui-paint

> Licence: MPL-2.0 (`../../LICENSE`). Depends only on `uui-scene`.

| What | Source |
|---|---|
| Names and shape of the API: the commands of a path, fill rule, stroke (width, cap, join, miter limit 4, dash array and offset), view box and fit, anti alias, the part of a picture and how it is scaled, brushes | the published documentation of Slint, read on 2026-12-29: https://docs.slint.dev/latest/docs/slint/reference/elements/path/, `elements/image/` and `property-types/colors-and-brushes/`. Its source was not opened and nothing was copied |
| Order of the numbers of `Matrix`, places of the stops of a gradient, colours mixed before they are multiplied, `save` and `restore` | the public contract of the HTML canvas (prior knowledge of the interface) |
| `Path::from_svg`, `arc_to` | syntax and meaning of path data in SVG (prior knowledge of SVG 2, chapter 9 and appendix B.2.4). The arc is worked out here by vectors, without angles |
| Coverage from the signed area at the right of each line, summed along the row (`src/raster.rs`) | a common algorithm, known from the renderers of fonts; prior knowledge. Written from the geometry; no code was read or copied |
| Curves as a power of two of lines, by their second differences | common numerical analysis |
| The outline of a line (`src/stroke.rs`): inner corner where both sides meet, or through the middle | ours, from the geometry |
| Root by Newton, sine and cosine by the series of Taylor, whole root from a guess | textbook mathematics |
| Mean of a box of at least one pixel, which is the bilinear mix when a picture is larger (`src/brush.rs`) | common technique of images |
| Clip as runs, rows that are alike joined, masks in two generations (`src/clip.rs`, `src/out.rs`, `src/glyph.rs`) | ours |
| Letters of the tests (`tests/scenes`) | ours, made in the code |

No code of another project was ported.

## Our choices, to be reviewed

- `TEXT_CONTRAST` 32: a pixel of a letter covered by half gets 8 of 255 more. Chosen by the ink of whole pages against Chrome's (`docs/drawing.md`); 96, the first one, made a text of 11 points look half bold. With 0 the coverage is as it is.
- Curves are at most 0.05 of a pixel from their lines; 1,024 colours for a gradient; 1 MB of masks; quarters of a pixel; paths above 256 pixels an em.
- A line shorter than 1/1024 of a pixel is no line, and a part of a path that has only one point has its round or square ends.
- Dashes that would be more than about 50,000 in a part of a path are a whole line.
- In a closed part the dashes start at its first point, and the last one is not joined to the first.
