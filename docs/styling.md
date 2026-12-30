# Styling: boxes in the code

`uui-view` builds a screen from boxes with chained methods, under the names of Tailwind, as GPUI does. A box is a
component of the tree like the others: components go inside boxes, and boxes inside components.

```rust
use uui_view::prelude::*;

h_flex()
    .gap_3()
    .p(Size::CardPad)
    .bg(ColorRole::View)
    .border_1()
    .rounded(Corner::Card)
    .hover(|s| s.border_color(ColorRole::Accent).shadow_sm())
    .command(OPEN)
    .child(Icon::Folder)
    .child(v_flex().flex_1().min_w_0()
        .child(div().truncate().font_semibold().child(name))
        .child(div().text_xs().text_color(ColorRole::TextDim).child(about)))
    .child(Button::new("Share").command(SHARE))
    .build(ui, parent);
```

Three running examples are in the "Styling" page of `docs/site`; their source is in `crates/uui-docs/src/examples/view_*.rs`.

## When to use it

- **The arrangement of a screen** is still the scaffold's (`scaffold.md`): panes, bars, the title bar.
- **A control** is still a component: it has the behaviour, the keyboard, the accessibility and the look of each theme.
- **Everything between the two** is for boxes: the contents of a card, a list of a kind of its own, an empty page, a header.
- `Flex`, `Flow`, `Stack` and `Scroll` keep working, and are cheaper than a box when a plain row is enough.

## Colours: the theme first

| what | example | follows the theme |
|---|---|---|
| a role | `.bg(ColorRole::View)` | yes, with dark mode and the tokens of the app |
| a role with an opacity | `.bg(ColorRole::Accent.alpha(15))` | yes |
| a veil over the background | `.hover(\|s\| s.tint(ColorRole::Text.alpha(6)))` | yes: darker in a light theme, lighter in a dark one |
| colours that go from one state to the other in 150 ms | `.transition()`; `.transition_with(Move::linear(80))` for another time | yes, unless the user turned movement off ([`motion.md`](motion.md)) |
| a background of the theme | `.surface(Surface::Card(CardKind::Outlined))` | yes, with its bevel, its border and its states |
| a fixed colour | `.bg(rgb(0x2E8B57))` | no |

Use roles. A fixed colour is for what has a colour of its own (a label the user chose, a brand), and then give the text on it
one too. The same goes for measures: `.p(Size::CardPad)`, `.h(Size::Button)` and `.rounded(Corner::Card)` take the ones of
the theme, and follow its tokens (`tokens.md`); `.p_4()` and `.rounded_lg()` are the same in every theme.

On `ColorRole::Accent`, the text is `ColorRole::OnAccent`.

## Measures

Every measure is in logical pixels, and is converted once by the scale of the display (`tecnica-de-desenho.md` §2.2).

| in the name | value |
|---|---|
| `p_4`, `gap_2`, `w_64` | a step is 4 pixels: 16, 8, 256 |
| `p_1p5` | a step and a half: 6 |
| `h_px` | 1 pixel |
| `w_full`, `w_1_2`, `w_2_3` | a share of the container |
| `mx_auto` | what is left |

**From right to left** (`rtl.md`), what is called left is the side a window starts from: `pl_4` is at the right there. The names of Tailwind that say so are the same
functions: `ps_*`, `pe_*`, `ms_*`, `me_*`, `start_*`, `end_*`, `text_start` and `text_end`. Nothing asks for the left of the screen. `rounded_*` and `border_*` have no such names, and mean start and end too.

For any other value there is the same method with no step: `.w(210)`, `.w(fraction(3, 8))`, `.w(Size::Rail)`, `.mt(-4)`.

## What there is

| group | methods |
|---|---|
| arrangement | `block` (the default), `flex`, `flex_row`, `flex_col`, `flex_row_reverse`, `flex_col_reverse`, `flex_wrap`, `gap*`, `items_*`, `justify_*`, `content_*` |
| in its container | `flex_1`, `flex_auto`, `flex_none`, `flex_grow`, `flex_shrink`, `flex_basis`, `self_*`, `m*` |
| size | `w*`, `h*`, `size*`, `min_*`, `max_*`, `p*` |
| place | `relative`, `absolute` with `inset*`, `top*`, `right*`, `bottom*`, `left*` |
| overflow | `overflow_hidden`, `overflow_y_scroll` |
| look | `bg`, `tint`, `surface`, `border*`, `border_color`, `rounded*`, `shadow_*`, `cursor*` |
| text | `text_color`, `text_xs` to `text_3xl`, `text_role`, `font_*`, `text_left`, `text_center`, `text_right`, `truncate`, `whitespace_nowrap`, `line_clamp` |
| shown | `hidden` (takes no space), `invisible` (keeps it) |
| states | `hover`, `active`, `focus`, `disabled`, `group` with `group_hover` |
| behaviour | `command`, `clickable`, `enabled`, `tooltip`, `aria_label`, `role`, `heading`, `checked` |
| the chain | `child`, `children`, `id`, `style`, `when`, `when_else`, `when_some`, `map` |
| the window | `sm`, `md`, `lg`, `xl`, `from_width` |

Flexible boxes work as in CSS, down to the detail that a box does not get narrower than its longest word unless it has
`min_w_0` or cuts what is inside. A component does not shrink; `Table::new(..).grow(1)` makes it take the free space, and shrink. A `TextArea` keeps the height of its lines unless it has `grow(1)`, or `fill()` to be as large as its container. On a box, `grow(1)` is `flex_grow(1)`.

## Text

A string is a child: `.child("Save")`. Its colour, size, weight and alignment come from the boxes around it, as in a style sheet.
The theme has one font for each role, so the sizes of Tailwind are the nearest of them:

| method | role |
|---|---|
| `text_xs` | `Small` |
| `text_sm`, `text_base` | `Body`; with `font_medium`, `font_semibold` or `font_bold`, `Strong` |
| `text_lg`, `text_xl` | `Title` |
| `text_2xl`, `text_3xl` | `Headline` |

`text_role(TextRole::Navigation)` takes any other. An `Icon` is a child too, in the colour of the text around it. From right to left the icons that point
(back, reply, undo) turn over with the window, and the others do not; `icon(Icon::Right).upright()` keeps any of them as it is drawn, for an arrow that really means "to the right". A component
inside a box (a `Label`, a `Button`) keeps its own colours.

## States

```rust
.hover(|s| s.tint(ColorRole::Text.alpha(6)))
.active(|s| s.tint(ColorRole::Text.alpha(12)))
.disabled(|s| s.text_color(ColorRole::TextDisabled))
```

A state changes how a box is painted and not how it is arranged: `s` has colours, corners, shadow and cursor, and nothing else.
So a hover paints one box again and lays nothing out. They apply in this order, whatever the order in the source: focus, group,
hover, active, disabled.

- `focus` replaces the mark a box has with the keyboard focus. Leave it out and there is a visible one in every theme, over what
  is inside the box.
- A box that can be pressed has the hand, and the arrow while it is disabled; `cursor_*`, also in a state, gives another.
- `group()` on a card and `group_hover` on something inside: the inside follows the pointer over the card.
- Only the innermost thing that lights up is hovered. Over a button inside a card, the button is, and not the card. In CSS, both are.
- A box whose texts change colour is painted again with everything inside it.

## Events

There are no callbacks. `.command(7)` makes a box that can be pressed, with the pointer, Enter, Space or a screen reader, and it
emits `Action::Command(7)`; `.clickable()` emits `Action::Click`. The app reads them with `Ui::poll`, as those of any component.

For a screen reader such a box is a button, told by the texts inside it, or by its tooltip when it only has an icon.
`aria_label` gives it another name.

`checked(on)` makes it a button that is on or off by itself: each press has to change it. One choice among several is not that:
give each `.role(Role::Radio)` too, inside a box with a name (`aria_label`). Each is still a stop of Tab.

## Changing it after

```rust
let ids = v_flex()
    .child(text("0").id("total"))
    .children(rows.iter().enumerate().map(|(i, r)| row(r).id(("row", i))))
    .build_ids(ui, parent);

ui.get_mut::<Text>(ids.get("total")).unwrap().set_text("12");
restyle(ui, ids.get(("row", 3)), |s| s.bg(ColorRole::Selection));
```

- `build` gives the id of the outermost node, and `build_ids` also those of what has a key. A component takes one too:
  `Button::new("Save").id("save")`.
- `restyle` puts a style over the one a box has. The texts inside follow it.
- `ui.set_visible`, `ui.set_enabled`, `ui.remove` and `ui.get_mut` work as with any component. More boxes can be built inside one:
  `div().build(ui, ids.get("list"))`.
- A box with a width, a margin or another setting for its container, built straight into a container of another kind, gets a node of ours around
  it. Its rectangle is right, but to remove it with the gap it leaves, put the group in a box and remove that one.

## A style for several boxes

A component of the app is a function that gives a `Div`. A look alone is a `Style`:

```rust
fn quiet() -> Style { style().text_xs().text_color(ColorRole::TextDim) }

div().style(quiet()).child("2 minutes ago")
```

## The width of the window

```rust
v_flex().gap_3().sm(|s| s.flex_row().items_center())
```

`sm` is from 640 logical pixels on, `md` from 768, `lg` from 1024 and `xl` from 1280; `from_width(900, ..)` is any other. They change the
arrangement only, `hidden` and `overflow_*` included, and count the width of the **window**, not of the container. Inside a pane, prefer
`flex_wrap` with `min_w`, which follows the room there is. The panes themselves are the scaffold's.

## What it costs

Measured on 2026-12-23 on Eric's x64 machine, release profile (`opt-level = "s"`), with
`cargo run --release -p uui-view --example cost`:

| | 1000 boxes and 500 texts | 250 `Flex` rows and 500 `Label`s |
|---|---|---|
| build | 0.30 ms | 0.13 ms |
| lay out, or a new width of the window | 0.73 ms | 0.25 ms |
| paint a window of 800 x 600 | 0.05 ms | 0.02 ms |
| memory after the layout | 613 KB | 317 KB |

The text is synthetic, with no font behind it. A box is 104 bytes and a text 56, besides the node of the tree and what it holds.
No machine of the time was measured yet.

A row here is four boxes and two texts, and there one `Flex` and two labels: that is most of the difference.
For thousands of rows use `List` or `Table`, which only visit those in view.
Changing one box lays out only what depends on it, and painting never allocates in this crate.

## What is not there

| left out | why |
|---|---|
| `opacity` | a group of things over others needs a surface of its own, which a weak machine pays at each paint; a colour takes `alpha` |
| `grid` | later, if a real screen needs it |
| any font size, italic, underline | the engine has one font for each role of the theme [P: a font of any size in `Env`] |
| `items_baseline` | a component does not tell its baseline |
| dashed borders; round corners when the sides differ | the sides are then straight |
| round corners that cut what is inside | `overflow_hidden` cuts at the rectangle |
| margins that collapse, `order`, columns that wrap | |
| an absolute box with no width as wide as its longest word | it is no wider than the room it has |
| a movement of the size, the place, the corners or the text colour | `transition()` moves only the colours of the box: they cost one box painted again |
