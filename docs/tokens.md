# Tokens

A token is a value of the theme with a name, as in Material 3. An app changes the look and the layout by setting tokens,
without writing a theme. The Tokens page of `docs/site` lists the ones of each theme and changes them live.

## The names

| names | where they exist | example |
|---|---|---|
| `uui.size.*`, `uui.corner.*`, `uui.color.*`, `uui.text.<role>.{size,line,weight}`, `uui.effect.*`, `uui.motion`, `uui.motion.*` | every theme | `uui.size.button` |
| `md.ref.*` (reference), `md.sys.*` (role), `md.comp.*` (component) | the Material theme, with the names and values Material publishes (version 42.1.24) | `md.sys.color.primary` |
| `md.density`, `md.ripple.*` | the Material theme; the names are ours | `md.density` |

- In Material, a component token points to a role, and a role to the reference: changing `md.sys.color.primary` changes
  every component that uses it.
- A `uui.*` name stands for the `md.*` one of the same thing. When an app sets both, the `md.*` one wins, because it is
  more specific.

## The values

| kind | written as |
|---|---|
| measure, in logical pixels | `32px`; `full` for the roundest corner |
| colour | `#6750A4` or `#abc` |
| number: a weight, a time in milliseconds, a step, on (1) or off (0) | `500` |
| share | `8%` or `0.08` |
| whether something moves | `auto`, `on` or `off` |

A name the theme does not have, or a value of another kind, is refused and changes nothing. The theme converts
measures to display pixels, so a token never has to know the scale.

## In Rust

```rust
ui.set_token("uui.size.button", Some(Value::Px(34)));
ui.set_token("uui.size.button", None); // back to the value of the theme
```

A new theme starts without changes: a host that keeps its tokens sets them again. Those of movement stay by themselves: they are of the user and not of the look ([`motion.md`](motion.md)). `Style::token` reads one, and `Style::own_tokens` lists the names a theme has besides the `uui.*` ones. Tokens are
resolved when something changes, never while painting.

## On the web

A token is a CSS variable, with hyphens in place of the dots:

```css
.stage { --uui-size-button: 34px; --md-sys-color-primary: #415F91; }
```

The documentation page reads the variables when an example gets its theme or its size, not on every frame. A page that
changes a class at run time has to ask for them to be read again; there is no public call for that yet.

## Density and effects

- **`md.density`**, 0 to 3: each step takes 4 px of height from fields, menus and rows. Text, icons and corners stay.
  Material is 0 and Material dense is 2.
- **Progress in waves** is an option beside the density (`Material::waves`), not a token; the flat one is the default, as in the page of Material. The presets `material`, `material-dense`, `material-wavy` and `material-wavy-dense` are the four
  combinations. With waves,
  `md.comp.progress-indicator.linear.active-indicator.wave.amplitude` at 0 makes its bars straight, and
  `md.comp.progress-indicator.circular.active-indicator.wave.amplitude` (in thousandths of a pixel) its rings.
- **Buttons do not shrink by steps.** They only change which published size is the default one: `small` (40), or
  `xsmall` (32) from step 2 on, with the padding, gap and icon Material publishes for it. `uui.size.button` changes the
  button in use, whichever it is; `md.comp.button.small.*` and `md.comp.button.xsmall.*` (and those of `icon-button`)
  change one size.
- **`uui.effect.ripple`**: 0 leaves a flat pressed layer, for weak hardware. The times of the ripple are
  `md.ripple.{grow,fade-out}.duration`, with `md.ripple.opacity` and `md.ripple.softness`, the width of its soft edge.
  Each press has a ripple of its own, up to six at a time.
- **`uui.effect.shadow`** and **`uui.effect.smooth`**: 0 drops the shadows, and cuts the corners hard.
- **`uui.effect.glass`**: 0 makes solid what shows, blurred, what is below it: in WinUI, menus, lists that drop, tooltips and the like.

- **`uui.motion`** and **`uui.motion.*`**: what moves, all of it or one sort: [`motion.md`](motion.md).
- **`md.sys.motion.*`** say how fast in Material: `duration.{short,medium,long,extra-long}{1..4}`, in milliseconds, and
  `spring.{fast,default,slow}.{spatial,effects}.{damping,stiffness}`. A damping ratio is a share: `0.9`, and `1.0` for one that never swings (a plain `1`
  is one thousandth). `md.ripple.hover.duration` is how long the layer of the pointer takes.

## The `uui.*` tokens

The same texts are on the Tokens page, which also shows the values of each theme.

| token | meaning |
|---|---|
| `uui.size.button` | Height of a button |
| `uui.size.button-pad` | Space on each side of a button's label |
| `uui.size.button-icon` | Side of the icon in a button |
| `uui.size.button-gap` | Space between the icon and the label of a button |
| `uui.size.button-min` | Smallest width of a button |
| `uui.size.icon-button` | Side of an icon button |
| `uui.size.icon-button-width` | Width of an icon button, when it is not square |
| `uui.size.icon-button-icon` | Side of the icon in an icon button |
| `uui.size.navigation-icon` | Side of the icon of an item of a navigation bar |
| `uui.size.icon` | Side of an icon |
| `uui.size.fab` | Side of a floating action button |
| `uui.size.fab-pad` | Space on each side of the contents of a floating action button with a label |
| `uui.size.fab-gap` | Space between the icon and the label of a floating action button |
| `uui.size.field` | Height of a field, without a label above it |
| `uui.size.select` | Height of a drop-down list |
| `uui.size.field-pad` | Space on each side of a field's text |
| `uui.size.check` | Side of the box of a check box |
| `uui.size.radio` | Side of the circle of a radio button |
| `uui.size.check-row` | Smallest height of the row of a check box, a radio button or a switch |
| `uui.size.label-gap` | Space between the box of a check box or a radio button and its label |
| `uui.size.switch-width` | Width of a switch |
| `uui.size.switch-height` | Height of a switch |
| `uui.size.slider-thumb` | Diameter or width of a slider thumb |
| `uui.size.slider-thumb-height` | Height of a slider thumb |
| `uui.size.slider-track` | Height of the area of a slider track |
| `uui.size.progress` | Height of a progress bar |
| `uui.size.progress-ring` | Side of a progress ring |
| `uui.size.loading` | Side of a loading indicator, with its container |
| `uui.size.tab` | Height of a tab |
| `uui.size.tab-pad` | Space on each side of a tab's label |
| `uui.size.segment` | Height of a segment |
| `uui.size.chip` | Height of a chip |
| `uui.size.row` | Height of a list row with one line |
| `uui.size.row-2` | Height of a list row with two lines |
| `uui.size.row-3` | Height of a list row with three lines |
| `uui.size.tree-row` | Height of a tree row |
| `uui.size.table-row` | Height of a table row |
| `uui.size.list-inset` | Space between the highlight of a row and the sides of its list |
| `uui.size.row-pad` | Space on each side of what is in a row of a list, a tree or a table, inside its highlight |
| `uui.size.column-header` | Height of a column header |
| `uui.size.menu-item` | Height of a menu item |
| `uui.size.menu-separator` | Height of a menu separator |
| `uui.size.menu-pad` | Space between the border of a menu and its items, above and below |
| `uui.size.menu-pad-x` | Space between the border of a menu and its items, at the sides; 0 when the highlight goes from edge to edge |
| `uui.size.menu-lead` | Column before the label of a menu item (check mark, icon) |
| `uui.size.menu-bar` | Height of a menu bar |
| `uui.size.tool-bar` | Height of a tool bar or app bar |
| `uui.size.tool-group-pad` | Space inside a group of tool-bar buttons |
| `uui.size.tool-group-gap` | Space between two groups of tool-bar buttons; 0 when a line separates them |
| `uui.size.status-bar` | Height of a status bar |
| `uui.size.side-item` | Height of a side-bar item |
| `uui.size.side-section` | Height of the title of a section of a side bar |
| `uui.size.side-inset` | Space between the highlight of a side-bar item and the sides of the bar |
| `uui.size.side-indent` | Indent of each level of a side bar or a tree |
| `uui.size.rail-item` | Height of a rail item |
| `uui.size.rail` | Width of a rail |
| `uui.size.side-bar` | Width of an open side bar |
| `uui.size.navigation-bar` | Height of a navigation bar |
| `uui.size.scroll-bar` | Thickness of a scroll bar |
| `uui.size.expander-header` | Height of the header of an expansion panel |
| `uui.size.card-pad` | Space inside a card or a panel |
| `uui.size.dialog-pad` | Space inside a dialog |
| `uui.size.gap` | Space between related controls |
| `uui.size.spacing` | Space around the panes of a window and between its cards: the scaffold-spacing of docs/scaffold.md (P2) |
| `uui.size.calendar-day` | Height of a calendar day |
| `uui.size.calendar-day-width` | Width of a calendar day, when it is not square |
| `uui.size.tool` | Height of a tool of a ribbon or of a movable toolbar |
| `uui.size.tool-width` | Width of a tool with an icon alone, when it is not square |
| `uui.size.tool-icon` | Side of the icon of a tool |
| `uui.size.tool-icon-large` | Side of the icon of a large tool |
| `uui.size.ribbon-title` | Height of the names of the groups of a ribbon |
| `uui.size.loose-title` | Height of the title of a loose toolbar |
| `uui.corner.button` | Corner radius: buttons |
| `uui.corner.icon-button` | Corner radius: icon buttons |
| `uui.corner.fab` | Corner radius: floating action button |
| `uui.corner.field` | Corner radius: text fields and selects |
| `uui.corner.chip` | Corner radius: chips |
| `uui.corner.segment` | Corner radius: outer corners of a row of segments |
| `uui.corner.check` | Corner radius: the box of a check box |
| `uui.corner.card` | Corner radius: cards and panels |
| `uui.corner.dialog` | Corner radius: dialogs |
| `uui.corner.menu` | Corner radius: menus and drop-down lists |
| `uui.corner.menu-item` | Corner radius: the highlight of a menu item |
| `uui.corner.row` | Corner radius: the highlight of a list row |
| `uui.corner.side-item` | Corner radius: the highlight of a side-bar item |
| `uui.corner.tooltip` | Corner radius: tooltips |
| `uui.corner.snackbar` | Corner radius: snackbars |
| `uui.color.window` | Background of a window |
| `uui.color.backdrop` | Background of a window whose panes are cards |
| `uui.color.view` | Background of contents (lists, documents) |
| `uui.color.text` | Text of controls and contents |
| `uui.color.text-dim` | Secondary text |
| `uui.color.placeholder` | Hint in an empty field |
| `uui.color.text-disabled` | Disabled text |
| `uui.color.accent` | Accent: main buttons, marks that are on, progress |
| `uui.color.on-accent` | Text and icons on the accent |
| `uui.color.link` | Links and text buttons |
| `uui.color.line` | Separators and quiet borders |
| `uui.color.selection` | Selection background |
| `uui.color.on-selection` | Text on the selection |
| `uui.color.error` | Errors and destructive actions |
| `uui.color.on-error` | Text on the error colour |
| `uui.color.side-bar` | Side bar background |
| `uui.color.inverse-link` | The action of a snackbar: a link on a surface that may be the reverse of the window |
| `uui.text.body.size` | Text of controls and rows: height of the characters |
| `uui.text.body.line` | Text of controls and rows: height of a line |
| `uui.text.body.weight` | Text of controls and rows: weight, 1 to 1000 |
| `uui.text.strong.size` | Body with emphasis: height of the characters |
| `uui.text.strong.line` | Body with emphasis: height of a line |
| `uui.text.strong.weight` | Body with emphasis: weight, 1 to 1000 |
| `uui.text.button.size` | Label of buttons: height of the characters |
| `uui.text.button.line` | Label of buttons: height of a line |
| `uui.text.button.weight` | Label of buttons: weight, 1 to 1000 |
| `uui.text.button-medium.size` | Label of a medium button: height of the characters |
| `uui.text.button-medium.line` | Label of a medium button: height of a line |
| `uui.text.button-medium.weight` | Label of a medium button: weight, 1 to 1000 |
| `uui.text.fab-medium.size` | Label of a medium floating action button: height of the characters |
| `uui.text.fab-medium.line` | Label of a medium floating action button: height of a line |
| `uui.text.fab-medium.weight` | Label of a medium floating action button: weight, 1 to 1000 |
| `uui.text.button-large.size` | Label of a large button: height of the characters |
| `uui.text.button-large.line` | Label of a large button: height of a line |
| `uui.text.button-large.weight` | Label of a large button: weight, 1 to 1000 |
| `uui.text.button-xlarge.size` | Label of an extra large button: height of the characters |
| `uui.text.button-xlarge.line` | Label of an extra large button: height of a line |
| `uui.text.button-xlarge.weight` | Label of an extra large button: weight, 1 to 1000 |
| `uui.text.small.size` | Secondary text: height of the characters |
| `uui.text.small.line` | Secondary text: height of a line |
| `uui.text.small.weight` | Secondary text: weight, 1 to 1000 |
| `uui.text.title.size` | Title of a pane, a dialog or a card: height of the characters |
| `uui.text.title.line` | Title of a pane, a dialog or a card: height of a line |
| `uui.text.title.weight` | Title of a pane, a dialog or a card: weight, 1 to 1000 |
| `uui.text.headline.size` | Large heading: height of the characters |
| `uui.text.headline.line` | Large heading: height of a line |
| `uui.text.headline.weight` | Large heading: weight, 1 to 1000 |
| `uui.text.caption.size` | Title of a window: height of the characters |
| `uui.text.caption.line` | Title of a window: height of a line |
| `uui.text.caption.weight` | Title of a window: weight, 1 to 1000 |
| `uui.text.menu.size` | Menu items: height of the characters |
| `uui.text.menu.line` | Menu items: height of a line |
| `uui.text.menu.weight` | Menu items: weight, 1 to 1000 |
| `uui.text.tab.size` | Label of a tab: height of the characters |
| `uui.text.tab.line` | Label of a tab: height of a line |
| `uui.text.tab.weight` | Label of a tab: weight, 1 to 1000 |
| `uui.text.segment.size` | Label of a segment: height of the characters |
| `uui.text.segment.line` | Label of a segment: height of a line |
| `uui.text.segment.weight` | Label of a segment: weight, 1 to 1000 |
| `uui.text.chip.size` | Text of a chip: height of the characters |
| `uui.text.chip.line` | Text of a chip: height of a line |
| `uui.text.chip.weight` | Text of a chip: weight, 1 to 1000 |
| `uui.text.row.size` | First line of a row of a list: height of the characters |
| `uui.text.row.line` | First line of a row of a list: height of a line |
| `uui.text.row.weight` | First line of a row of a list: weight, 1 to 1000 |
| `uui.text.row-strong.size` | First line of a row that stands out: height of the characters |
| `uui.text.row-strong.line` | First line of a row that stands out: height of a line |
| `uui.text.row-strong.weight` | First line of a row that stands out: weight, 1 to 1000 |
| `uui.text.row-detail.size` | The other lines of a row: height of the characters |
| `uui.text.row-detail.line` | The other lines of a row: height of a line |
| `uui.text.row-detail.weight` | The other lines of a row: weight, 1 to 1000 |
| `uui.text.row-note.size` | A few words over a row or at its end: height of the characters |
| `uui.text.row-note.line` | A few words over a row or at its end: height of a line |
| `uui.text.row-note.weight` | A few words over a row or at its end: weight, 1 to 1000 |
| `uui.text.navigation.size` | Label below the icon in a rail or in a navigation bar: height of the characters |
| `uui.text.navigation.line` | Label below the icon in a rail or in a navigation bar: height of a line |
| `uui.text.navigation.weight` | Label below the icon in a rail or in a navigation bar: weight, 1 to 1000 |
| `uui.effect.shadow` | Shadows; 0 is off |
| `uui.effect.ripple` | The ripple of a press; 0 is off |
| `uui.effect.smooth` | Smooth corners, in place of hard ones; 0 is off |
| `uui.effect.glass` | Surfaces that show, blurred, what is below them, in place of solid ones; 0 is off |
| `uui.motion` | Whether anything moves: on, off, or auto, as the system says |
| `uui.motion.state` | What the pointer, the keyboard focus, an error or being disabled does to the colours of a control: on, off, or auto, as uui.motion says |
| `uui.motion.toggle` | The mark of a check box, a radio button or a switch: on, off, or auto, as uui.motion says |
| `uui.motion.selection` | The mark of what is chosen in a list, a row of tabs or segments, or a navigation: on, off, or auto, as uui.motion says |
| `uui.motion.ripple` | The ripple of a press: on, off, or auto, as uui.motion says |
| `uui.motion.shape` | A control that changes its shape or its size: on, off, or auto, as uui.motion says |
| `uui.motion.open` | Menus, lists, dialogs, side panels, messages and tooltips that open and close: on, off, or auto, as uui.motion says |
| `uui.motion.expand` | What unfolds in its place: an expander, a branch, a pane, the error of a field: on, off, or auto, as uui.motion says |
| `uui.motion.label` | A label that floats out of a field, and the like: on, off, or auto, as uui.motion says |
| `uui.motion.progress` | Progress: the bar that grows and what is busy: on, off, or auto, as uui.motion says |
| `uui.motion.scroll` | A scroll that glides, and a scroll bar that comes and goes: on, off, or auto, as uui.motion says |
| `uui.motion.caret` | The blink of a caret: on, off, or auto, as uui.motion says |
