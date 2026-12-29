# Origin — uui-web

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository, and no code of another project read or used.

| What | Source |
|---|---|
| `exports.rs`, `page.rs`, `tape.rs` (what the page and the module say to each other) | ours, written on 2026-12-29 with `bindings/web`, which is the other side. The functions of the clock, of the pictures, of the input and of the accessibility tree are those of `../uui-docs/src/web.rs` |
| `stage.rs` | ours. A surface for each thing over the page, and all of it again when it goes to another place, are as in `../uui-platform-win32/src/popup.rs` |

Our choices, to be reviewed:

- A tape with anything that is not known, or out of its range, is refused whole. A number or an id of something that the ribbon does not have is not an error, and changes nothing.
- A menu that is no menu is as no answer: the app opens its own.
- Where two surfaces of the window meet, each pixel that is seen through is painted in one of them: in the highest toolbar that has it, or else in the lowest surface.
- What is seen through is painted 65,536 pixels at a time.
- The family of the app comes before the faces of the theme, and only in the themes of Material, which are the ones with no system behind their font (`ThemeInfo::own_font`).
- Of the tabs that come and go one at a time is counted for how high the ribbon may still get (`most`).
- `uui.effect.glass` is always 0: what is below a menu is the document of the page, which the module cannot see.
