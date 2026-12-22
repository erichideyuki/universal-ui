# Origin — uui-core

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| Tree, passes, focus, layers, events | ours, after `docs/tecnica-de-desenho.md` §2 and `docs/temas.md` §3; written on 2026-12-21, corrected after the sceptics of the plan |
| `Flex`, `Flow`, `Scroll`, `ScrollBar` | ours; common algorithms (share of free space, line filling, proportional thumb) |
| Accessibility data | roles and states named after the public W3C WAI-ARIA vocabulary |

Our choices, to be reviewed: tooltip delay 600 ms, arrow step 40 px, smallest thumb 24 px; the focus of a removed component goes to the next one in
Tab order.
