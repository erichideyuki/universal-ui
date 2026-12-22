# Origin — uui-docs and docs/site

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository; the page test uses Playwright, installed for
> `poc/web-integracao/tests`.

| What | Source |
|---|---|
| Examples (`src/examples/`), their texts and data | ours; the people, messages and addresses are invented |
| `Stage`, the functions of `web.rs`, the page (`docs/site`) | ours |
| Wallpaper of the window examples (`stage.rs`: gradient, bands and their colours) | ours, drawn so that a translucent frame has something behind it |
| Canvas, pointer, keyboard, clipboard and `IntersectionObserver` calls | public web platform APIs |
| Roles, states and properties of the accessibility mirror | the public W3C WAI-ARIA vocabulary |
| Text and focusability of a combo box in the mirror | measured in Chrome on 2026-12-21 (accessibility tree over the DevTools protocol) |

Our choices, to be reviewed: examples no wider than 720 or 960 px, 500 ms and 4 px for a double click, 20 px for a wheel
line.

Prior knowledge, to be replaced:

- the accents Purple `0x8E44AD`, Green `0x2E8B57`, Orange `0xC8641E` and Graphite `0x697077` of the macOS-like example
  (`src/themes.rs`). They were not taken from a source; two of them match named colours of public palettes (Flat UI
  "Wisteria", CSS `seagreen`). They are choices of the page, not part of the theme. Blue is `Macos::ACCENT`, with its
  origin in `../uui-theme-macos/ORIGEM.md`;
- the shares of the font size used for the ascent (0.93) and the descent (0.24) where the browser does not have
  `fontBoundingBoxAscent` and `fontBoundingBoxDescent` (`docs/site/site.js`).
