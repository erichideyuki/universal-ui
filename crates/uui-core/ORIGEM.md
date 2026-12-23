# Origin — uui-core

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| Tree, passes, focus, layers, events | ours, after `docs/tecnica-de-desenho.md` §2 and `docs/temas.md` §3; written on 2026-12-21, corrected after the sceptics of the plan |
| `Flex`, `Flow`, `Scroll`, `ScrollBar` | ours; common algorithms (share of free space, line filling, proportional thumb) |
| Scales, damage in parts, the press shown moving, reach of a part | ours, 2026-12-22, after `docs/tecnica-de-desenho.md`; nothing copied. How a ripple grows and fades is in `uui-theme-material/ORIGEM.md` |
| Accessibility data | roles and states named after the public W3C WAI-ARIA vocabulary |

Our choices, to be reviewed: tooltip delay 600 ms, arrow step 40 px, smallest thumb 24 px; the focus of a removed component goes to the next one in
Tab order.

Also ours, to be reviewed:

- A press ends as if the pointer had left when its component is disabled, hidden, removed or covered by a new layer.
- A press shown moving ends at once when its component moves or scrolls, instead of running over what took its place.
- After a wheel or a new layout, what is under the resting pointer is hot, without a move of the pointer.
- What a part paints outside its rectangle is learned while it is painted; the damage of a change takes that, and `Style::reach` until then.
- A popup that fits neither below nor above its anchor takes the larger side, and is measured again with that room.
- A scroll bar is told `State::NEAR` while the pointer is anywhere over it or drags its thumb; that repaints the bar alone.
- `Widget::card_under` says that a child stands on a card; everything below it gets `State::NESTED`.
- What a frame with round corners holds is painted once, with a target that splits only the operations that reach a corner (`corner_clips`, `Paint::in_clips`); a pixel the curve crosses stays as the frame painted it.
