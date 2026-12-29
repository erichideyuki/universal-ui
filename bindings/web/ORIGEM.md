# Origin — bindings/web

> Licence: MPL-2.0 (`../../LICENSE`). No dependency; the tests in a browser use Playwright (Apache-2.0), which is not shipped. No code of another project was read or used for what is here.

| What | Source |
|---|---|
| `src/text.js`, `src/aria.js`, and the model of `src/mirror.js` and `src/input.js` | ours, from `../../docs/site/site.js`: how letters are drawn and measured, the tables of roles, one element for each line, and the focus |
| `src/tape.js`, `src/engine.js`, `src/ribbon.js`, `src/surfaces.js` | ours, written on 2026-12-29 with `../../crates/uui-web`, which is the other side |
| the tables of `src/aria.js` | WAI-ARIA 1.2, published by the W3C, as in the documentation page |
| `build.mjs` | ours, from `../../docs/site/build.mjs` |
| `test.mjs`, `test/`, `unit/` | ours. The icons of `test/page.js` were drawn for it |

What the build brings from others is in `licences.txt`, beside the module: the notices in the `ORIGEM.md` of each crate, and those of the standard library of Rust, taken from the toolchain that compiled it.

Our choices, to be reviewed:

- The names `uo-menu`, `uo-gal-pop` and `uo-dialog`, by which `src/input.js` knows what the app has open over the page, are those of the Universal Office, the first consumer.
- The letters are read back from a canvas (`getImageData`). A browser that changes what is read, for privacy, may show damaged ones. **Prior knowledge**, not tested.
- A press goes to the module with its `mousedown`, and not with its `pointerdown`, for the page to hear it first. For a finger and a pen the script sends one and stops that of the browser, which for a finger comes only when it is up. How the events of a pointer and
  those of a mouse go together: Pointer Events, published by the W3C (its section on compatibility mouse events) (**prior knowledge** of its text, and seen in Chrome 159 with a mouse and a finger in `test.mjs`; not seen with a pen).
- The new menu gets the focus 50 ms after it opens, for Firefox with NVDA, as in the documentation page.
