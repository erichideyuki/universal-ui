# Origin — uui-platform-web

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| `access.rs` (the tree as JSON), `input.rs` (keys, pointer, shapes and actions by number), `numbers.rs`, `themes.rs` | ours; taken out of `uui-docs` (`src/web.rs`, `src/themes.rs`) on 2026-12-29, so that other modules for a page use them |
| Names of the roles | WAI-ARIA 1.2 (`https://www.w3.org/TR/wai-aria-1.2/`), written from knowledge of the recommendation, as told in `../uui-docs/ORIGEM.md` |
| `themes::with_accent`: the palette of Material nearest to a colour | ours, the same as in `../uui-capi/src/themes.rs` |

Our choice: 1,024 components that are not told any more keep their numbers, before they are forgotten.

Prior knowledge, to be replaced: the accents Purple `0x8E44AD`, Green `0x2E8B57`, Orange `0xC8641E` and Graphite `0x697077` (`src/themes.rs`).
`../uui-docs/ORIGEM.md` tells what is known of them. Blue is `Macos::ACCENT`.
