# Origin — uui-core

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository. The order and the joined letters of a text come from `uui-bidi`,
> whose tables are Unicode data under the Unicode License V3 (its `ORIGEM.md`).

| What | Source |
|---|---|
| Tree, passes, focus, layers, events | ours, after `docs/tecnica-de-desenho.md` §2 and `docs/temas.md` §3; written on 2026-12-21, corrected after the sceptics of the plan |
| `Flex`, `Flow`, `Scroll`, `ScrollBar` | ours; common algorithms (share of free space, line filling, proportional thumb) |
| Scales, damage in parts, the press shown moving, reach of a part | ours, 2026-12-22, after `docs/tecnica-de-desenho.md`; nothing copied. How a ripple grows and fades is in `uui-theme-material/ORIGEM.md` |
| Accessibility data | roles and states named after the public W3C WAI-ARIA vocabulary |
| What is inside a button is told after it, at its level, and not below it | WAI-ARIA 1.2, `button`, "Children Presentational: True" (https://www.w3.org/TR/wai-aria-1.2/#button) |
| `Ui::access_do`, `access_write`, `access_text`, `tab_order`, `visible_part`, `clip_of`, `owned_layer`, `Words` | ours, 2026-12-22 |
| Sizes kept with the limit they answer, `Place`, `Pass`, the bound of what is below a node | ours, 2026-12-23. The model of the two passes, and that a measure makes the last arrangement invalid, are the published contract of `UIElement.Measure` (https://learn.microsoft.com/en-us/uwp/api/windows.ui.xaml.uielement.measure). That toolkits skip a node whose limit and content did not change is prior knowledge of a common technique; no code was read for it |
| Right to left: `Ui::{set_direction, set_host_direction, is_rtl}`, the turn of x at the public functions of `Ui`, `Run`, `LineMap`, `src/line.rs` | ours, 2026-12-24, after `docs/rtl.md` §1 to §4, whose sources are listed there. No code of a toolkit was read for it. That the spaces where a line was broken hang, and that a broken word keeps its joined letters, is CSS Text Module Level 3, as read for that document |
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
- After a wheel or a new layout, what is under the resting pointer is hot, without a move of the pointer. After a layout that moved it the component
  gets an `Event::Move` there, for the item, but not in a layer that closes by itself (menu, list), where the keyboard has the highlight too.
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
- `Ui::measure` answers with the size at the end of what moves (2026-12-23). A layer that covers its anchor opens from the side of its nearest edge.
- What moves (`src/motion.rs`, 2026-12-23): ours, described in `docs/motion.md`; no code of a toolkit was read for it. That a value starts again from where it is when
  its target changes is prior knowledge of what transitions of style sheets do. Our choices: 24 parts and 24 changes kept for each component; a closed layer is painted
  over the layers it was over; a component past those limits changes at once.
- `Pacer` (`src/pace.rs`, 2026-12-23): ours. The policy was written and measured first in `uui-platform-win32` (see its `ORIGEM.md`), and moved here for every
  host by Eric's directive. Our choices: at most half of the thread; a machine is slow after three frames in a row of more than 83 ms, for 5 s,
  and for twice as long each time that it is slow again, up to 5 minutes, until 300 frames in a row were not; after one frame that took much longer than the one before, a
  rest of 83 ms. That a system tells 59 for a rate of 59.94 is prior knowledge; the tests have both numbers. That 12
  drawings a second still are seen as a movement is prior knowledge of drawn films. Also prior knowledge: that a system says 0 or 1 of a monitor whose rate it does not know,
  and that a timer of Windows takes at least 10 ms and goes in steps of about 16.
- What scrolls and is moved by the host (`Ui::take_slides`, `src/still.rs`, 2026-12-24): ours. Moving pixels that stay and painting what comes in is a common algorithm; what the host needs from
  its system is a copy of a rectangle, so no contract of a system is used here.
- After a change of direction, or of width from right to left, the component under a pointer that stands still gets an `Event::Move`: its place in the tree is another.
- Right to left (2026-12-24), our choices: `Anchor::At` is a pixel and not an edge, so a menu opened at the pointer has its corner on the same pixel in both directions; the two halves of a
  lam-alef are equal; `Left` and `Right` of the keyboard are changed over once, for all components. That a caret between two directions has two places, told apart by one bit, is prior knowledge of
  text editors in general.
- Painting less for a small change (2026-12-25), ours: a component tells what of it shows the pointer and a press (`Widget::state_rect`), and what an app changed (`Widget::painted`, `Widget::changed`); a bar on its way is
  painted between where it was and where it is (`Paint::filled`). A layer is asked once what it covers with one opaque fill (`Cover`, `src/still.rs`); a paint that is all inside that starts at the layer, unless
  something below it changed. Leaving out only the covered part of a larger paint, as when a popup opens, was built, measured and taken out: finding it cost as much as it saved. Culling of what is hidden is a common
  algorithm; no code of a toolkit was read for it.
- Asking less in an input and in a paint (2026-12-25), ours; what was changed was found by counting the instructions of our own scenes, and no code of a toolkit was read for it:
  - `Env` keeps the sizes of the theme and the lines of its roles in display pixels, until the theme, a token or the scale changes. A build with debug assertions asks the theme again each time, and stops when it changed behind them;
  - what is out of the clip is left out earlier: a child by its bound in a paint and under the pointer, and a part of the theme when nothing at all is painted, after its state was noted. Leaving out a part by its reach was
    built and taken out: an expander on its way draws under the corners of its header, and some parts go past their reach where there is little room;
  - a scroll bar paints only in its strip, so beside it nothing of it is drawn. In a bar too thin or too short for its arrows they went past it before; that is the one place where pixels changed;
  - in `Paint::in_clips` what is all inside one of the clips goes on whole. A gradient, an arc and, in a window from right to left, a polygon go always
    by rows: whole they are not the same to the last bit, and a pixel would depend on what is painted with it;
  - a component that tells what of it changed (`Widget::painted`) is measured again after `Ui::get_mut`, and laid out again only when it answers another size. Four sizes are kept, so when one
    was dropped it is laid out;
  - `EventCx::child_rects`, a list made for each event, is now `EventCx::child_rect(i)`;
  - tried and taken out: the clip kept in `Scaled` too, one function for all the operations of `Cut`, a loop over the near children only (0 to 2 % each); and one clip alone set as the clip of the target, 7 % of a whole list of w9x: a component then learned another reach than with corners in
    view, and was painted twice.
- For the ribbon (2026-12-28 and 29), ours: a face of the app for a text (`Face`, `Env::draw_face`); a component that a component brings to the front (`EventCx::raise`), that gives the focus to the first in another (`focus_in`) or
  takes back what one inside it told (`taken`); a tip for each place of a component; a page that takes the place of another (`Paint::enter`). No code of a toolkit was read for them.
- The two constants of the random numbers of `tests/rtl.rs` are those of a common linear congruential generator (prior knowledge).
- For the ribbon in a page (2026-12-29), ours: where the layer of a component is, for it (`EventCx::owned`); fonts that change and leave open what is open (`Ui::fonts_changed`); a layer in the place of another, at once; and a mark in another colour (`Paint::in_color`, over `uui_scene::Tinted`).
- A layer that takes the focus and is neither modal nor light stays open while what is below it is used (2026-12-30), ours: a press or F6 takes the keyboard across and it goes to who had it there last; the one
  that gets it comes to the front of the others like it; `Ui::move_layer` keeps it inside the window. That F6 goes between the parts of a window is prior knowledge of desktop programs; no code of a toolkit was read for it.
