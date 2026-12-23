# Origin — uui-core

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| Tree, passes, focus, layers, events | ours, after `docs/tecnica-de-desenho.md` §2 and `docs/temas.md` §3; written on 2026-12-21, corrected after the sceptics of the plan |
| `Flex`, `Flow`, `Scroll`, `ScrollBar` | ours; common algorithms (share of free space, line filling, proportional thumb) |
| Scales, damage in parts, the press shown moving, reach of a part | ours, 2026-12-22, after `docs/tecnica-de-desenho.md`; nothing copied. How a ripple grows and fades is in `uui-theme-material/ORIGEM.md` |
| Accessibility data | roles and states named after the public W3C WAI-ARIA vocabulary |
| What is inside a button is told after it, at its level, and not below it | WAI-ARIA 1.2, `button`, "Children Presentational: True" (https://www.w3.org/TR/wai-aria-1.2/#button) |
| `Ui::access_do`, `access_write`, `access_text`, `tab_order`, `visible_part`, `clip_of`, `owned_layer`, `Words` | ours, 2026-12-22 |
| Sizes kept with the limit they answer, `Place`, `Pass`, the bound of what is below a node | ours, 2026-12-23. The model of the two passes, and that a measure makes the last arrangement invalid, are the published contract of `UIElement.Measure` (https://learn.microsoft.com/en-us/uwp/api/windows.ui.xaml.uielement.measure). That toolkits skip a node whose limit and content did not change is prior knowledge of a common technique; no code was read for it |
| `Ui::{set_layer_room, popups, paint_window, paint_popup, take_damage_in}`, `PopupLayer` | ours, 2026-12-23, for hosts whose window is one control |

Our choices, to be reviewed: tooltip delay 600 ms, arrow step 40 px, smallest thumb 24 px; the focus of a removed component goes to the next one in
Tab order.

Also ours, to be reviewed:

- The tooltip of a component without a description is its description, unless it repeats the name.
- A layer that takes the focus takes it from what is behind at once: with nothing in it to focus, nothing has the focus,
  the keys go to its root, and it is told as focused.
- A layer that neither holds the focus nor closes from outside (a message) is after the rest in Tab order, and the focus
  goes back to where it was when it closes. Below a dialog it is not reached.
- `AccessAction::Focus` scrolls to the component and shows the focus, as Tab does.
- The words of the components (`Words`) are given by the app before the screen is built, in `Env::words`; a text already shown stays as it was.
- A press ends as if the pointer had left when its component is disabled, hidden, removed or covered by a new layer.
- A press shown moving ends at once when its component moves or scrolls, instead of running over what took its place.
- After a wheel or a new layout, what is under the resting pointer is hot, without a move of the pointer.
- What a part paints outside its rectangle is learned while it is painted; the damage of a change takes that, and `Style::reach` until then.
- A popup that fits neither below nor above its anchor takes the larger side, and is measured again with that room.
- A scroll bar is told `State::NEAR` while the pointer is anywhere over it or drags its thumb; that repaints the bar alone.
- `Widget::card_under` says that a child stands on a card; everything below it gets `State::NESTED`.
- What a frame with round corners holds is painted once, with a target that splits only the operations that reach a corner (`corner_clips`, `Paint::in_clips`); a pixel the curve crosses stays as the frame painted it.
- For boxes styled in the code (`uui-view`, 2026-12-23), ours, after the inherited properties of CSS: `Inherited` with `Widget::inherit`, given down while
  painting; `Widget::{tints_children, passes_cursor, cursor_in}`; `Env::window`; `Measure::{widget, at}`, `Arrange::arrange_again`, `Paint::reaches`, `Ui::add_boxed`. `Widget::named_by_content` follows
  the W3C Accessible Name and Description Computation: the texts inside are the name and are not told again.
- `Ui::get_mut` and a layout paint again also what goes out of a component, when what cuts it changes.
- The layout is kept (2026-12-23): a component is asked again only after `Ui::get_mut`, `EventCx::relayout`, a change of its children or of the theme, scale or tokens,
  or `Ui::relayout`. When it only moved, `Widget::arrange` is not called: what it notes there is relative to its rectangle. After changing `Env::words`, or when a font
  arrives, the host calls `Ui::relayout`.
- Four sizes are kept per component: with three, a row inside a scrolling column lost them at every pass.
- With a room for layers, those that are not modal are surfaces of their own. A snackbar is still placed by the window, and may leave it.
- A press shown moving that one rectangle of a frame found over does not come back because of the next rectangle.
- Letters that leave a component shorter than them by more than the theme paints around it may stay after a change. Known, from before; not solved.
