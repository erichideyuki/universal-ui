# Movement

How things move in `universal-ui`, and who decides what. Eric's directives of 2026-12-23: every component that has an animation in the original
of a theme has it here; each sort can be turned off alone, and all of them together; the default is what the system or the browser says; and when
a frame is painted is decided in the same engine.

| who | what it says | where |
|---|---|---|
| component | which value goes somewhere, and what is painted meanwhile | `Paint::share`, `value`, `slide`; `Measure::share`, `value` |
| theme | how long it takes and along which curve, or that it does not move | `Style::moves`, `Style::passage`, `Style::draw_moving` |
| tree (`uui-core`) | where each thing is now, and what is painted again | `src/motion.rs` |
| `Pacer` (`uui-core`) | when a window is painted | `src/pace.rs` |
| host | facts: the time, the pictures of the display, the preference of the system | `Ui::tick`, `Pacer`, `Ui::set_system_motion` |

**Everything is a function of the clock.** A value is worked out from where it started and when, each time it is asked. So a frame that is not
painted changes neither the speed nor the end; every paint of one moment is the same; and nothing is kept for each frame.

**At rest there is no movement at all.** The last frame of a movement, and every paint after it, is what the theme paints without it, to the pixel. With
movement off, all is painted as if this did not exist.

## Turning it off

| token | what moves | without it |
|---|---|---|
| `uui.motion` | everything | each as below |
| `uui.motion.state` | colours under the pointer, with the focus, with an error, disabled | the new colour at once |
| `uui.motion.toggle` | the mark of a check box, a radio button, a switch | on or off at once |
| `uui.motion.selection` | the mark of what is chosen in lists, tabs, segments, navigation | at its place at once |
| `uui.motion.ripple` | the ripple of a press | a flat pressed colour |
| `uui.motion.shape` | a control that changes its shape or size | the new shape at once |
| `uui.motion.open` | menus, lists, dialogs, side panels, messages, tooltips | there at once, gone at once |
| `uui.motion.expand` | expanders, branches, panes, the error of a field, and their marks | open or closed at once |
| `uui.motion.label` | a label that floats out of its field | at its place at once |
| `uui.motion.progress` | the bar that grows, and what is busy | the new length at once; what is busy stands still, with something of it in sight |
| `uui.motion.scroll` | a scroll that glides, a scroll bar that comes and goes | at its place at once |
| `uui.motion.caret` | the blink of a caret | steady |

Each is `auto` (the default), `on` or `off`. An `on` or `off` of its own wins; `auto` follows `uui.motion`; and `auto` there follows the system
(`SPI_GETCLIENTAREAANIMATION`, `prefers-reduced-motion`).

```rust
ui.set_motion(Motion::Off);                                   // the token uui.motion
ui.set_token("uui.motion.ripple", Value::parse("on"));        // and only this moves
ui.set_system_motion(false);                                  // what the host tells
```

```css
.stage { --uui-motion: auto; --uui-motion-ripple: off; }
```

These tokens are of the user and not of the look: they stay when the theme changes. A theme with no movement for a thing does not move it
even with `on`. `uui.effect.ripple` still says whether a theme has ripples at all.

## How a component moves something

It asks for the value it wants, at every paint, and gets the one there is now. It keeps nothing.

```rust
fn paint(&self, cx: &mut Paint<'_>) {
    // 0 to ONE; only `track` is painted while it moves
    let share = cx.share(THUMB, Animation::Toggle, Part::Common(Common::Switch { position: 0 }), self.on, track);
    // the mark under the chosen tab goes from where it was to `tab`
    let mark = cx.slide(MARK, Animation::Selection, Part::Common(Common::Mark(Mark::Tab)), tab);
}
```

- The key (`THUMB`) tells the values of one component from each other.
- The part and the animation say who asks. The theme answers for them.
- When the wanted value changes on the way, it goes on from where it is.
- `put` takes it there at once: a drag. `shift` is a `value` that moves other parts of the component, such as the rows that make room; `EventCx::begin`
  starts one from an end, when the same key is now of another thing.
- `mark` is all of it for the mark of what is chosen.
- `enter` is for a component that takes the place of another, such as the page of a tab: it begins when it comes into sight, and `on` tells the theme whether it is what comes or what goes.
- **It is there at once** the first time it is asked, after the component was hidden, when nobody can see the component change, after a change of
  theme, scale, tokens or window size, and in a tree whose clock was never given (`Ui::tick`): a program without one sees every end. A `slide`
  also does not move when the component has another size.
- `EventCx::share` asks it in an event, for a movement that starts at the time of the event and not of the next frame.
- `Env::moved(key)` reads it in an event or for assistive technology.
- What never ends (`Widget::animates`) is painted at every frame and reads `Env::clock`; its paint asks `Env::moves(Animation::Progress)`.

**The states of a part need nothing.** `Paint::part`, `common`, `try_part` and `Env::frame_part` notice that a part of the same kind in the same place (its
top left corner: its size may change meanwhile) has
another state, and give the theme how far it has come; the label painted right after it, with `label` or `label_text`, goes along. What a component owes:

- ask for the paint of what changed (`redraw_in`), as always;
- when it scrolls its own rows, tell it with `ScrollBar::scrolled` and `glide_rows`, or with `ScrollBar::jumped` when they do not glide, and paint them in `Paint::in_scroll`: the states of the parts go along with their pixels;
- give every event to `ScrollBar::follow` and then to `ScrollBar::event`: a button or the track of the bar that is held scrolls on by `Event::Repeat`, which the tree sends while the press holds (`EventCx::repeat_at`: 400 ms first, then each 60). It stops where the thumb comes to the pointer, out of the button and at the end, and wakes nobody then;
- call `EventCx::drop_ink` or `no_ink` when what is at a place is another thing: rows that scrolled, a branch that opened. The tree does it after a wheel;
- call `Paint::renew` in the frame where parts at the end of the rows go along with a scroll bar that comes or goes;
- draw with the colour of `label` only inside the rectangle of the part, or with `label_text` anywhere: that is what is painted again.

**A height or a width that moves** is asked in `measure` and `arrange`:

```rust
fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
    let share = cx.share(BODY, Animation::Expand, Part::Common(Common::ExpanderBody), self.open);
    (w, head + part_of(body, share))
}
```

`Ui::measure`, for a host that sizes its window by what is in it, answers with the size at the end of what moves: the host asks once, after the change. When it
then gives the window another size, what was on its way ends, as after any `Ui::resize`.

While it moves, this component and those above it are measured and placed again at every frame. The others keep their sizes, except what
comes after it in a column of a limited height, which is asked again because the room left is another. `Ui::rect` and the pointer follow what is on the
screen. A body that closes is placed with `Arrange::place_leaving`: it is seen, and for the pointer, the keyboard and assistive technology it is
gone.

**A layer needs nothing either.** `Ui::open_layer` and `close_layer` ask the theme by the surface of the layer: `Widget::surface`, or by its place, a dialog
in the middle, a snackbar at the foot, a side bar at the edge, a menu elsewhere. For the program a closed layer is gone at once: its nodes do not exist,
the focus went back, nothing in it is told or pressed. It is only still painted.

## How a theme says how things move

```rust
fn moves(&self, change: Change) -> Option<Move> {
    Some(match change.animation {
        Animation::State => Move::linear(if change.on { 100 } else { 150 }),
        Animation::Shape => Move::spring(600, 800),
        Animation::Toggle => Move::bezier(200, [200, 0, 0, 1000]),
        _ => return None,
    })
}
```

- `Change` has the animation, the part, the bit of the state that comes or goes, and the direction. `None`: at once. It is asked at every frame, so it
  only reads tables.
- `Curve` is a line, a `cubic-bezier`, several cubics in a row (`Path`, for the emphasized curve of Material 3), or a spring by its damping ratio and
  stiffness. A spring has no time of its own to give: `Move::length` is when it is 1/1000 from the end. It may go past the end, and so may a
  `cubic-bezier`.
- The bits map to the animations: `CHECKED` and `MIXED` to toggle, `SELECTED` and `EMPHASIZED` to selection (in a menu item, to state), `OPEN` to
  expand, `NEAR` to scroll, the others to state. Every bit is asked once more with `Animation::Shape`, for what a theme changes in size or
  roundness, which has another curve.

**`draw_moving` is asked only while something moves,** in place of `draw`, with the presses (`Moving::inks`) and the states on their way (`Moving::fade`). A theme
that has a function from a state to a colour needs little:

```rust
let face = moving.fade.mix(|state| self.face(part, state));          // a colour
let ring = moving.fade.number(|state| self.ring(state));             // a width, an opacity
let corner = moving.fade.measure(|state| self.corner_of(state));     // the shape: another curve
let check = moving.fade.of(State::CHECKED);                          // 0 to ONE
```

At rest each of these is the function of the state, so one body can serve `draw` (with `Fade::rest(state)`) and `draw_moving`, and the last frame is
`draw`. A part that paints nothing at rest should fade from the colour it is on, or with an opacity: from white it would jump. The default
of `draw_moving` paints the final state, and that of `label_moving` mixes the two colours. A theme whose container and label cross on the way (light to dark, dark to light) changes the label at once in the middle, as Material does (`readable`).

**A layer** has a `Passage` for each direction:

| | |
|---|---|
| `fade` | opacity of all of it, as one thing |
| `slide` | it comes from some pixels, or a share of its size, away: on the side of what it opens from |
| `grow` | it grows from that side, with its container (border, corners, shadow) or only uncovered; what is in it is at its place, or comes along with the edge (`carries`). One that opens over a box (`Anchor::Over`) grows both ways from it |
| `scrim` | what dims the rest |

Each with a movement of its own. A layer that goes takes the same backwards. One that closes while it opens goes from where it is.

The whole of a layer scaled up or down, as some systems do, is not here: text is not scaled in integers. `grow` is what there is instead.

Old systems (`uui-theme-era`) answer `None` for all, but for the slide that a switch always had here.

## What the components ask

The contract between the components and the themes: each row is a movement that a component asks, with the part and the animation that
`Style::moves` gets, `state` empty. What a theme answers `None` to is there at once. "on" is the direction in `Change::on`.

| component | part | animation | what moves |
|---|---|---|---|
| switch | `Switch` | `Toggle` | `position`, 0 to 1000 |
| tabs, segments, side bar, rail, navigation bar, tabs of a ribbon | `Mark(Tab \| Segment \| Side \| Rail \| Navigation \| RibbonTab)` | `Selection` | the rectangle of the mark, from one item to the other; only in a theme with `Style::slides(mark)`, which paints the mark as a part of its own also at rest, and leaves it out of the item. `on` is asked for the sides that go in front, off for those behind: with two answers it stretches |
| ribbon | `Ribbon { over: false }` | `Selection` | the groups of a tab take the place of those of another, as `ToolShape::turn` says: how far they go and come, whether they fade, whether one is in front. `on` is asked for those that come, or for those in front, off for the others |
| ribbon that becomes toolbars, and back | `MovableBar { whole: false }` | `Expand` | each toolbar, from the place of its group to its own |
| screen of a tab of the ribbon | `SideBar` | `Expand` | its content comes in from the start side, 14 away |
| slider | `SliderThumb` | `Selection` | thumb and filled part, after a click or a key; a drag is at once |
| progress bar, ring, loading indicator | `Progress`, `ProgressRing`, `Loading` | `Progress` | `value`; the first one after a busy time is there at once |
| the same as a wave | `ProgressWave`, `ProgressRingWave` | `Progress` | `swing`, how much of a wave it is; only in a theme with `Style::waves`, between the two values it gives. There the wave moves all the time: such a bar never rests, also with a value |
| expander | `ExpanderBody` | `Expand` | height of the body, which is uncovered; its arrow turns with it; the header is `MIXED` on the way, while the body is high enough for the corners of the foot |
| tree, side bar | `TreeToggle` | `Expand` | the rows of a branch or of a section are uncovered, those below make room; an arrow of ours turns with it (one of the theme gets `OPEN` in its `Fade`) |
| field, select, date with the label inside | `Field`, `Select`, `Combo` | `Label` | the label from the place of the value to its own, with its size, and the gap in the border (`notch`); on is up. What an empty field shows comes in the last fourth of it |
| field, helper and error | `Field`, `Select`, `Combo` | `Expand` | height of the line below |
| anything that scrolls | `Scroll { part: Thumb }` | `Scroll` | how far it is scrolled, after the wheel, the track or a page key; a drag of the thumb and what the keyboard brings into view are at once |
| calendar | `CalendarDay` | `Scroll` | a month goes out and the other comes in; on is a later one |
| filter chip | `Chip` | `Expand` | the room of its check mark. A chip that is removed is gone at once |
| side bar of the scaffold | `SideBar` | `Expand` | it goes out to the side whole, and the panes and appbars go from one screen to the other; what is in them is laid out at each frame |
| box with styles (`uui-view`) | none: its own `.transition()` | `State` | colours of `hover`, `active` and the like |

At once in every theme: the groups of a task pane, which only the older systems have; the text area, menus and lists that drop, when they scroll; the rows of
a list that come, go or are sorted, since a list does not know its rows from each other; the panes of a scaffold that the app shows or hides; and a chip removed.

The states come by themselves (`Moving::fade`): `HOT`, `PUSHED`, `FOCUSED`, `ERROR`, `DISABLED` with `State`; `CHECKED`, `MIXED` with `Toggle`; `SELECTED`,
`EMPHASIZED`, `AFTER_SELECTED` with `Selection`; `OPEN` with `Expand`; `NEAR` with `Scroll`; and each again with `Shape`.

A layer that takes the place of another, closed and opened by the same component in one event, is there at once, and the other is gone: from one title of a menu bar to the next, or from one submenu to another. Both seen through, one over the other, could not be read (2026-12-29).

Layers ask `Style::passage` with these surfaces: `MenuPopup` (menus, submenus, and what opens from something and says nothing else), `PopupList` (select, combo box),
`Card(Elevated)` (the calendar of a date), `Dialog { foot: 0 }`, `Snackbar`, `SideBar` (a drawer), `Tooltip`. The side they
open from is known to the engine, and so is which of them have a scrim.

## The pace

`Pacer` decides when windows are painted. It knows nothing of Windows or of the browser: the host tells facts and asks. One serves all the windows of a
thread, or all the examples of a page. The reasons are at the top of `crates/uui-core/src/pace.rs`.

| the host tells | |
|---|---|
| `moves(window, on)` | `Ui::needs_paint`, after an input and after a paint |
| `monitor(window, hz)` | pictures a second of its monitor, if known; `wants_monitor` says when to look again |
| `hidden(window, on)` | nobody can see it |
| `display(tells)` | the display does not say when it goes to a new picture |
| `picture(now)`, `timer(now)` | it does now; the timer came |
| `end(now)` | the frame is painted: what it took |

| it answers | |
|---|---|
| `ask(window)` | sleep until `Ui::next_wake`; the next picture, with a timer behind it; or a timer |
| `request(now)` | from which moment the next picture is a frame, once for each frame |
| `picture` or `timer`: true | a frame begins: paint each `next_window` |
| `is_slow(now)` | tell the trees to `Ui::hurry` |

- A frame is for all the windows at once, at a picture of the display. A window on a slower monitor takes as many as that one shows.
- What moves takes at most half of the thread.
- What a program does when it is told of a change is not of the frame: tell it after `end`, for it may open a dialog with frames of its own.
- **A slow machine gives up frames first,** and nothing else changes. Below 12 frames a second (`Pacer::SLOWEST_MS`, three with fewer than 30 quicker ones between them) what is seen is not a
  movement any more: then what has an end goes to it at once, a press shows no ripple, and only what is busy goes on. It is tried again after 5 seconds; if it is
  slow again after 10, then 20, up to 5 minutes. After 300 frames in a row that were not too slow, it is 5 seconds again.
- One frame that took much longer than the one before it, because a file was read or the machine slept, is followed by a rest of 83 ms and not of as much.
- The rate of a monitor is told as a whole number, and 59.94 may be told as 59: a window that is ahead by so little takes every picture.
- The time is in microseconds: at 240 Hz a millisecond is a fourth of a frame.

Windows (`uui-platform-win32`): `DwmFlush` in a thread, a message, `EnumDisplaySettings`. Web: `requestAnimationFrame`, one for the page
(`beat` and `picture` in `docs/site/site.js`). A host with one window and nothing else to do can still only `tick`, `take_damage`, paint, and sleep until `next_wake` when
`needs_paint` is false.

The preference of the system is a fact too. A window with a frame gets `WM_SETTINGCHANGE`; a control in the window of another toolkit does not, and asks once a second,
when something happens in it. The page listens to `prefers-reduced-motion`.

A window that is not shown, or is minimised, should call `Ui::settle`: what is on its way ends, and nothing plays when it shows.

### Popups in windows of their own

`Ui::popups` has for each its `opacity` and `offset`, and `leaving`. `Ui::paint_popup` paints it whole and in its place, so a fade or a slide paints nothing
again: the host gives the opacity and the position to its surface. A popup keeps its name while it leaves. Only one that grows
is painted at each frame. Where a surface cannot be translucent, show it at once and close it when `leaving`.

`uui-platform-win32` gives both to `UpdateLayeredWindow`, which has the image already. A window on its way out lets the pointer through (`WS_EX_TRANSPARENT`); it goes at
once when the window it belongs to moves, hides or closes, and on Windows 95 and 98, which have no such call.

## Cost

- At rest: 8 bytes in each component for what moves, and 8 for the frame it was first seen in. A component that shows a state or a value that can move keeps some
  200 bytes more (a switch, 208), taken when it is first painted. At most 24 parts of a component are kept: in a list with more marked rows, those past them change at once.
- While something moves: only its area is painted, and nothing is allocated.
- A layer with an opacity is painted on the strip and mixed with a copy of what was there (`Target::begin_group`): no buffer of the size of the window or
  of the layer, but each pixel of it three times. A target that cannot do it paints the layer at once.
- A scrim that comes paints the whole window at each frame. It is the dearest thing here; `uui.motion.open` turns it off, and the pace keeps it to half
  of the thread.

Measured on 2026-12-23 on the development machine, a window of 800 by 600 with 60 buttons, opt-level 2, a frame:

| | time | pixels |
|---|---|---|
| the whole window, nothing moving | 146 µs | 480,000 |
| a hover that fades | 2.3 µs | 3,570 |
| a menu of 200 by 300 that fades and grows | 102 µs | 61,000 |
| a dialog of 340 by 200 with its scrim | 325 µs | 480,000 |

## Testing

- `uui_testkit::Lively` is a plain theme where everything moves, each thing with a time of its own.
- `crates/uui-docs/tests/moving.rs` has what each component moves, one by one.
- `crates/uui-docs/tests/motion.rs` walks every example, and each component that scrolls with much more in it than it shows (`tests/long`), with random input, and once more mostly scrolling, in a window too short for it: at each moment moving what scrolled and painting in parts is the whole paint, and when all has come to rest the image
  is that of a tree where nothing moves. `UUI_SEED=n` takes another walk, and `UUI_THEME=material` only that theme, in every example; `UUI_EXAMPLE=trees` only that one, `UUI_PAINTS=1` with a host
  that cannot move pixels, and `UUI_DUMP=folder` writes the two images that differ.
- `cargo run --release -p uui-docs --example film -- out.png THEME EXAMPLE click:60,30` puts moments of a movement side by side. Look at them: most mistakes in a
  movement are seen at once and hard to test.

## Open

- A movement that is turned back starts again from rest: the speed it had is not kept, not even in a spring.
- The tree knows the parts of a component by their place. A component that gives its rows other places without scrolling has to tell it (`drop_ink`).
