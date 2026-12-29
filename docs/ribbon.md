# Ribbon and movable toolbars

Asked for and approved by Eric on 2026-12-28, over the mockup `docs/mockups/ribbon.html`, which is the reference for the look and
the behaviour. This file says what is decided and how it is built. **[P]** marks what Eric has not seen yet.

One description of the commands makes two forms: the **ribbon**, and the **toolbars** it collapses into, which the user moves as in
the old Office. A command and its state are the same in both; only the place where they are changes.

## 1. Behaviour [D]

### 1.1 Forms

- The button at the end of the tabs turns one form into the other; so do Ctrl+F1 and two clicks on a tab with groups.
- With the ribbon, a tab shows its groups. In the themes of Win32 (3.11, 9x, XP-like, 7-like, 10/11) the chosen tab and what it opens are
  **one surface**: no line between them.
- With the toolbars, each group is a toolbar (or each tab, if the app says so), and the tabs are a bar of menus, with every command
  of each tab. So nothing is out of reach when a toolbar is hidden, and with all of them hidden only the tabs stay. A tab with no groups and nothing else to open opens nothing.
- Ctrl+F1 is heard also while something of the ribbon is open: it closes, and the form changes.
- In the themes that move (WinUI, macOS, iOS, Material) each toolbar comes from the place of its group, and goes back to it (`docs/motion.md`, "What the components ask"). In the others the change is at once.
- In the menu of a tab, a group of up to 5 commands is written in line, between separators; a larger one opens from its name.

### 1.2 What a tab opens

| the app gives | with the ribbon | with the toolbars |
|---|---|---|
| groups | the ribbon | a menu of them, or the ribbon over the document |
| a screen, with any content | the screen, over the whole window or below the tabs | **the screen**, or a menu that the app gives |
| a menu | the menu; the tab is not chosen | the menu |

- What a tab does over the toolbars is chosen **by tab** (`OverBars::Menu` or `OverBars::Open`). A tab may always open its screen, in both
  forms (Eric, 2026-12-28). A screen without a menu always opens itself.
- Any command, of the ribbon, of a toolbar or of a menu, may send to a screen: the app answers it with `Ribbon::visit`.
- Under a screen nothing is reached by the pointer, the keyboard or a screen reader. Escape leaves it, and the focus goes back to the tab.
  The arrows go past such a tab without opening it; Enter opens it. Over a screen below the tabs the arrows move over all of them and choose none.
- With a screen below the tabs, a press on its tab leaves it, and a press on another tab leaves it and opens that one. A change of form leaves it too, and the focus goes to the tabs.
- A title that opens its ribbon over the document looks open while it is, and a second press closes it.
- In the themes that move, a screen comes in from the start side.

### 1.3 What each thing becomes

| in the ribbon | in a toolbar | in a toolbar at a side |
|---|---|---|
| large button, or one with its text | icon; the name is the tip | the same |
| gallery | box with a list | button that opens the list |
| box with a list | the same | button that opens the list |
| check box | button that stays down | the same |
| corner button of a group (settings) | in the menu of the tab and in that of the right button | the same |

### 1.4 What opens may be drawn by the app

| the app gives | what comes of it |
|---|---|
| only names | rows of text, by the theme |
| a painter of one item | the inside of each row, tile or closed box is of the app |
| titles between the items, and actions at the end | the same, in the look of the theme; the actions stay in sight while the rows scroll |
| the whole content | only the frame and the place are ours |

- Always ours: the frame, the place, the mark of the chosen item and of the one under the pointer, the keyboard, and the name told to a
  screen reader.
- The painter gets the colour of the text of the theme. On a strong mark (where the text of a marked row has another colour) it must use it.
- A colour is a swatch before the name in a list, and a bar under the icon of the tool; the main half of a split tool applies the one it shows.
- The gallery opens **over itself**: its first tile stays where the first tile of the ribbon is. Where the window is too low its rows scroll, with the actions in sight.
- The popup of a group that became one button shows up to 4 tiles of its gallery, and fewer where there is no room.
- A toggle and one of a set leave the popup they are in open; a button closes it.
- The entries of the menus of the app show the state of their commands: enabled, and checked.

### 1.5 No room

- **Ribbon:** first the gallery loses tiles, one at a time, down to 3, the chosen one always among them. Then, one step at a time over all the groups, from the last to the first:
  the large buttons become medium; the texts go, and the gallery has 2 tiles; the group becomes one button that opens it; that button loses its text. What is left goes back to the gallery. The first tile in sight is
  `chosen / n * n`, as far as there are tiles after it: it depends on nothing else.
- **Toolbars:** the longest one of the row gives its last tool to a » at its end, over and over.
- **Tabs:** less space at the sides, then the last ones go to a », never the chosen one.

### 1.6 Moving a toolbar

- By its handle: to another place in the row, to a row of its own, to any of the four sides, or loose over the document. A line shows where it
  will stay. Ctrl held at the press keeps it loose **[P]** (in the mockup it may be pressed later, but a move of the pointer does not tell the keys). Escape takes it back.
- While it is dragged its place in the row stays empty, and it is loose under the pointer. An empty side shows a band where it would open. Carried by the keyboard, it has the mark of the focus around all of it.
- Two clicks on the handle, or on the title of a loose one, let it go or put it back where it was.
- A loose one takes other shapes when its end side is dragged. In a smaller window it is pushed in, and goes back when there is room.
- Keyboard: Enter on the handle picks it up, the arrows carry it (along the row, across rows and sides, and over the document in steps of 24),
  Enter leaves it, Escape takes it back. Assistive technology picks it up and puts it down by activating the handle.
- Tab comes into a toolbar at its first tool, or where the keyboard was; the arrows reach the handle. Shift+F10 opens the menu of the toolbars.
- A change of the places or of the lock by the app ends a drag or a carry, and what the app said stands.
- The right button, or the button beside the one that collapses: which ones are seen, let loose, lock, first arrangement, show the ribbon. It stays open while the toolbars are ticked. In a locked row it still knows to which toolbar the tool under the pointer belongs.
- A toolbar that is shown again goes to where it was; a new one goes to the end of the last top row, or to a row of its own when it does not fit.

### 1.7 Locked

The handles go. The toolbars of a row are one: one bar, a separator between them, one » at the end, one stop of Tab. From 3.11 to 10/11 it goes from side
to side; in the other themes it is as long as what it has. A loose one keeps its place and its title, and neither moves nor changes shape. Unlocking gives every one
back in its place. Each may still be hidden and shown.

### 1.8 Decided by us, for Eric to change [P]

- The bar of menus does not move. A loose toolbar stays inside the window. Toolbars of a row are packed, with no space between them.

## 2. How it is built

### 2.1 Crate

`crates/uui-ribbon`, a package of its own as the grid is, over `uui-core`, `uui-controls`, `uui-overlays` and `uui-navigation`. `no_std`, no `unsafe`. Nothing else in the library
names it.

| file | what is in it |
|---|---|
| `model.rs` | what the app declares, and the state of the commands |
| `place.rs` | `Arrangement`: where each toolbar is, and every move of it. Pure, no pixels |
| `fit.rs` | what gives way: groups, tiles, tools, tabs, rows of a loose bar. Pure: it takes widths and gives answers |
| `tools.rs` | one tool in each form: size, painting, where its parts are, what a press does. Used by the panels, the bars and the popups |
| `ribbon.rs` | the container, the shared state, the public functions |
| `strip.rs`, `ends.rs`, `panel.rs`, `bar.rs`, `dock.rs` | the tabs or menus; the buttons at their end; the groups of a tab; a toolbar; what is behind the docked ones, and the line of a drop |
| `popup.rs` | the tiles of a gallery, and the frame of a component of the app; the popups of a group and of a » are panels (`panel.rs`) |
| `menus.rs` | the menus made of what the app declared: of a tab, of the toolbars, of the tabs that do not fit |

### 2.2 The tree

`Ribbon` is a container that only places its children (`paints` is false), so that a bar that moves does not have the document painted again. `Ribbon::build` makes all of them once; nothing is added or removed while it runs. One that is not placed is hidden by the tree.

| child | how many |
|---|---|
| dock | one for each side |
| strip, end buttons | one of each |
| panel | **one for each tab**: a tool of one tab never fades into that of another |
| content of the app | one slot |
| bar | one for each toolbar there can be. A locked row is the bar of its first toolbar |
| screen | one slot for each |
| line of the drop | one, the last |

- **The strip reuses `Tabs` and `MenuBar`** of `uui-navigation`: it holds both and hands them the events, the painting and the accessibility. What they emit it takes back with `EventCx::taken`. Tabs that do not fit are not given to `Tabs`; the » is the first of the
  end buttons. `MenuBar` has its own.
- **The seam.** The surface `Common::Ribbon` begins one line above the panel, inside the strip. The strip paints it, cut to its own rectangle, and the tabs over it; the panel paints the same surface, cut to its own. So the chosen tab covers the line, as `Tabs` does
  over its `TabPanel`, and no child is over another. The top of the surface has the colour of the chosen `Common::Tab`. Over the document the surface is a layer, above the strip, so it paints the foot of the chosen tab again, over its own first line and shadow.
- **How the tabs stand** (`ToolShape::tabs`): `Joined` in the themes of Win32, as above, over the line that the chosen one covers; `Alone` in macOS, iOS and Material, with no line; `Marked` in WinUI: segments as wide as their texts, straight on the window, the chosen one
  stronger and with a mark of the accent below it, and no card, separator or line. The room of a tab is that of its stronger text, so choosing one moves none. Under the menus over the toolbars no theme has a line; in 3.11 and 9x they are in a bar in relief.
  A component `Tabs` of its own keeps the look it has in each theme, with the line of Material and the cards of WinUI.
- **State** is in one `Rc<Shared>` with cells, held by the container and its children. `Ribbon::arrange` works out every rectangle, and the parts of the docked panel, of the bars and of the end buttons, and leaves them there, each child relative to its own corner, because the tree may move them without asking. A popup works out its own.
- **A change by the app** (`set_on` and the like) writes `Shared` and touches only the leaves in sight that show the command, which answer `Widget::painted` and `changed` with the rectangle of the tool, and what the ribbon has open. The menus of the tabs are made when they may open, not at each change. An editor calls these at each move of the caret.
- **A change in an event** asks `relayout` when places change; a step of a drag asks `rearrange`. What only changes the state of a command paints the tools that show it.
- **The ribbon over the document** is a light layer of the strip, with a panel in it: a press outside or Escape closes it.
- **Focus:** the strip, the end buttons, the panel and each bar are one stop of Tab each, with arrows inside. Every change of form, lock, arrangement or screen first closes what is open, and gives the focus to an heir when its owner goes: the strip, or the first bar of the row. A
  screen with nothing to focus takes the focus itself, so that Escape works. `Ribbon::key` is for the app to pass Ctrl+F1 on when the focus is outside.
- **Order.** Painting: docks, strip, ends, panels, content, docked bars, loose bars, screens, line. After every change of the arrangement, and when a loose bar is pressed, one function raises the loose ones in the order of `Arrangement::over` (`EventCx::raise`). Reading and Tab: strip, ends, panel or docked bars (top, start), content,
  docked bars (end, bottom), loose bars; the container says it with `children_order`, by ids.
- `Start` and `End` are the names of the sides: from right to left the tree turns everything over.

**Movement.** When the form changes, `Ribbon::arrange` asks one share (`Animation::Expand`) and places each bar between the place of its group in the tab in sight and its own; the content is in its final place from the first frame (the bars move; they do not fade). A screen comes in by its content sliding from the start side. A bar whose group is not in sight is at its place at once. On the
way back the bars are placed with `place_leaving`, and take no presses. With the movement off the share is at its end at once.

**Another tab** (Eric, 2026-12-29). The mark goes from one tab to the other: in WinUI `Mark::RibbonTab`, which stretches to the new one and then leaves the old one, as in Word; in macOS, iOS and Material as in `Tabs`. The groups change in the way of each system, as `ToolShape::turn` says:

| | what goes and what comes | time |
|---|---|---|
| WinUI | the ones go 150 to one side and are gone, and then the others come from 200 on the side of the new tab: the page of an item on top of a navigation view | 150, then 300 |
| Material | side by side, all the way, with no fade and no parallax: the *lateral* transition of its page | 300 |
| iOS | those of the tab further on are a page in front: it comes over the others, which go a third of the way behind it, and back. It is the page of a navigation: a tab bar of iOS changes at once | 500 |
| macOS | one fades into the other where it is: the default of a tab view controller. Apple gives no time | 220, with the pill |
| 3.11 to 10/11 | at once | |

The panel of the new tab paints both, cut to the surface, along two shares (`Paint::enter`, `Animation::Selection` of `Ribbon`: on for what comes or is in front, off for the other). For the pointer, the keyboard and a screen reader the new groups are at their places from the first moment. A third tab chosen on the way
goes on from what is seen: what there is more of goes, and the third takes the place of what was coming. A change of form or a screen ends it.

### 2.3 What the app sees

```rust
let nodes = Ribbon::new("Letter", tabs)
    .bars(BarsPer::Group)
    .arrangement(Arrangement::new().top(&["clipboard", "font", "styles"]).top(&["paragraph", "editing"]))
    .build(ui, parent);          // RibbonNodes { ribbon, content, .. }
ui.add(nodes.content, document);
ui.add(nodes.screen(0).unwrap(), file_screen);
```

- `RibbonTab::groups(label, groups)`, `RibbonTab::screen(label, Cover)`, `RibbonTab::menu(label, entries)`; `.with_menu(entries)` and `.over_bars(OverBars)` on any.
- `RibbonGroup::columns(id, label, icon, tools)` (columns of 3; a large tool takes the three) or `::rows(id, label, icon, rows)`; `.settings(command)` is its corner button.
- `Tool::new(command, label, icon, kind)`, with `.large()`, `.medium()` (small without either), `.shortcut(..)`, `.enabled(..)`, `.swatch(Rgb)`. `ToolKind`: `Button`, `Toggle`, `Radio(set)`, `Check`, `Drop(Opens)`, `Split(Opens)`, `Box(Choice)`, `Gallery(Choice)`, `Separator`.
  A command that is in two places has one state.
- `Opens`: `Menu(entries)`, `List(Choice)`, or `Own(Rc<dyn Fn() -> Box<dyn Widget>>)`, a component of the app in our frame. What it emits as `Action::Command` goes to the app and closes the frame; nothing else goes out.
- `Choice`: names, `titles` between them, `actions` at the end, the width of the box, the size of a row and of a tile when the app draws them, and its `ItemPainter`.
- Every command comes out as `Action::Command(n)`, after its state changed: `is_on(n)`, `chosen(n)`. The numbers from `0xFFF0_0000` up are of the library: `Ribbon::CHANGED` for a new form, tab, arrangement or lock, `Ribbon::VISITED` and `Ribbon::LEFT` for the screens.
  `RibbonNodes::is_from(source)` tells the events of a ribbon.
- `Arrangement` goes to text and back (`to_text`, `from_text`), with the ids of the groups, or of the tabs with `BarsPer::Tab`, and loose places in logical pixels from the start. An id that is not there any more is left out, and a new one is hidden.
- Other builders: `.form_at_first(Form)`, `.tab_at_first(i)`, `.locked_at_first(bool)`; `Tool` has `.on(bool)` and `Tool::separator()`, `Choice::colors(&[(name, Rgb)])` is a list of colours, and `RibbonTab::id(..)` is the id of its bar.
- Functions with the tree: `visit`, `back`, `key`, `set_form`, `set_tab`, `set_on`, `set_chosen`, `set_enabled`, `set_swatch`, `set_arrangement`, `set_locked`. Getters: `form`, `tab`, `screen`, `arrangement_now`, `is_locked`, `is_on`, `is_enabled`, `chosen`, `swatch`. The functions with the tree emit nothing.
- The menu of a split tool has the command of its button half too: first in a menu, at the foot of a list. A component of the app (`Opens::Own`) has only itself.
- `ToolIcon`: an `Icon` of the library, or a `Drawing` that the app has as data: strokes in up to five inks (line, accent, fill, and paper and bright, which only 3.11 and 9x show), and whether it turns over from right to left; it may hold a letter, for bold and the like.
- `ItemPainter` (in `uui-overlays`) has one function, `paint`, told the item, its name, the place (`Row`, `Tile`, `Box`), the rectangle, the colour and whether the mark is strong. False leaves the name to the theme.

### 2.4 What is new below it

| where | what | why |
|---|---|---|
| `uui-core` | `Face` (faces, size, weight, italic), `Env::face_width`, `Env::draw_face`, with 32 fonts kept | a list of fonts in their own letters |
| `uui-core` | `EventCx::raise(id)`, `EventCx::focus_in(id)`, `Ui::focus_in`, `EventCx::taken`, `Cursor::Move` (and in the hosts: `uui-platform-win32`, `uui-docs`) | the loose bar in front; the focus into a screen; the strip over `Tabs`; the pointer over a handle |
| `uui-core` | `Widget::children_order` gives ids; `Widget::tip_at(env, r, x, y)`, a tip for each item | reading order after a `raise`; the name of an icon is its tip |
| `uui-overlays` | `ItemPainter`; `PopupList`: a painter, titles, actions at the foot, choices told as commands; `MenuEntry`: `swatch`, `stays`, `content`, `drawing`, `is_command`; `MenuPopup::{on_key, entries_mut}`, `PopupList::on_key` | one list for boxes and menus |
| `uui-navigation` | `TabItem::waits` (the arrows do not choose it), `Tabs` with none chosen, `Tabs::bare`, `Tabs::set_margins`, `MenuBar::set_opened`, `MenuBar::on_key`; `Menu::command` (a title that does something and opens nothing), `MenuBar::bare` | a tab that opens a screen, in both forms |
| `uui-controls` | `Drawing`, `draw_drawing`, on the strokes that `Icon` has; `paint_mark_line`, moved from the grid | icons of the app; the line of the drop |
| `uui-text-web`, `docs/site` | italics | the examples of styles |
| `uui-core` | a press on what the press itself takes out of sight holds no capture, and neither does one that a layout hides | a tab that opens a screen over itself |
| `Words` | move, more, more tabs, toolbars, the entries of their menu, and what is told of a carried one | |

## 3. The contract with the themes

New parts of `Common`, each with a nearest one, so that a theme without a drawing still works. The tabs, the menus, the lists and the frames of popups are those that exist.

| part | what it is | nearest | dark: from |
|---|---|---|---|
| `Ribbon { over }` | the surface of the groups; `over` the document it has a shadow | `TabPanel` | the chosen tab |
| `Tool { place, column }` | a tool, or a half of a split one: only the outer corners are round, and between the halves goes the line of `Style::split_line` (docs/looks.md). Plain, hot, pushed, open, checked | `IconButton(Standard)` | the same |
| `ToolBox` | a closed box, with its arrow; `content` is where the text goes | `Select`, with the arrow by the component | the same |
| `ToolSeparator` | across its longer side | `Divider` | `Line` |
| `ToolHandle` | along its longer side | `Divider` | `TextDim`, softened |
| `ToolDock { side }` | behind the docked bars | the face of a dialog | `Window` |
| `MovableBar { whole }` | a docked bar; `whole` is a locked row, and the bar of menus | `ToolBar` | the button of a group |
| `LooseBar { title }` | the window of a loose bar, with a title of that height | `Card(Elevated)` | the menu |
| `LooseClose` | its button, with its cross | `Tool` | the same |
| `Gallery { open }` | the frame of the tiles, in the ribbon and opened over itself | `ListFrame`, `PopupList` | `View` |
| `GalleryTile` | a tile: plain, hot, selected. The page behind what the app draws is always light | `ListRow` | `Accent` for its line |

Measures that an app may change are tokens (`Size`): `Tool` (height; from `IconButton`), `ToolWidth`, `ToolIcon`, `ToolIconLarge`, `RibbonTitle` (names of the groups), `LooseTitle`. The others are in `Style::tools() -> ToolShape`. `Style::drawing(part, state) -> DrawingInks` gives the inks of a
`Drawing`. The focus goes around a tool from XP on, so the one with the focus is painted last.

Values, in logical pixels. The source of all but 3.11 and 9x is the mockup, ours; dark, 256 and 16 colours were not in it **[P]**. In 3.11 and 9x every colour of the new parts is one of the 16.

| | 3.11, 9x | XP-like, 7-like, 10/11 | WinUI | macOS | iOS | Material |
|---|---|---|---|---|---|---|
| tool, height × width | 22 × 23 | 22 × 22 | 26 × 26 | 24 × 24 | 32 × 32 | 30 × 30 |
| icon, small and large | 16, 28 | 16, 28 | 16, 28 | 16, 28 | 19, 28 | 18, 24 |
| arrow part of a split one | 11 | 13 | 13 | 13 | 13 | 13 |
| tabs, and height of their row and of the menus | joined; of the theme | joined; of the theme | marked; 36, 36 | alone; of the theme | alone; of the theme | alone; of the theme |
| handle | 6 × 22 | dots, 7 × 16 | dots, 7 × 16 | dots, 7 × 16 | dots, 7 × 16 | dots, 7 × 16 |
| separator, box × line | 6 × 2, 22 long | 7 × 1, 18 | 7 × 1, 22 | 7 × 1, 14 | 7 × 1, 28 | 7 × 1, 26 |
| corner of a bar, and of a loose one | 0, 0 | 3, 3; 4, 4; 0, 0 | 6, 8 | 8, 10 | 19, 16 | 12, 16 |
| space inside a bar (start, top, end, bottom) | 4, 2, 2, 2 | 2 all | 2 all | 4, 2, 4, 2 | 7, 3, 7, 3 | 6, 3, 6, 3 |
| space around the bars (start, top, end, bottom), and between | 0; 0 | 4, 2, 4, 2; 3 (10/11: 2 all) | 8, 1, 8, 5; 5 | 8, 3, 8, 7; 6 | 8, 3, 8, 8; 8 | 8, 2, 8, 6; 8 |
| margin of the panel (start, top, end, bottom), and corner | 0; 0 | 0; 0 | 8, 0, 8, 6; 8 | 0; 0 | 8, 4, 8, 8; 14 | 8, 4, 8, 8; 16 |
| title of a loose one | 18, 15 | 18 | 20 | 20 | 22 | 22 |
| a locked row goes from side to side | yes | yes | no | no | no | no |

**Material** uses the square shape of its buttons and not the round one (Eric, 2026-12-29): tools, boxes and the frame of a gallery have `corner.small`, 8, and a bar has `corner.medium`, 12, around them. The square buttons that are published have 12 at 32 and at 40; at the 30 of a tool that is
almost round. A tool that is on keeps the square shape; the published toggle would go to the round one.

**3.11 and 9x** were measured on two captures of Word 97, on NT 3.51 and on Windows 95, that Eric sent on 2026-12-28 **[capture]**. No icon came from them.

- Bar: 26 high; light at the top and at the start, shade at the bottom and at the end, and shade wins in the corners it shares. Inside, 1 of space; before the handle, 3; after it, 3.
- Handle: two raised rules of 3 × 22 beside each other: light, face, shade; the light goes on over the face at the top, and the shade at the bottom.
- Tool: flat. On: sunken, shade at the top and at the start, light at the bottom and at the end, light wins in the corners; inside, a pattern of light and face, one pixel each; the icon goes 1 down and 1 to the end.
- Separator: shade and light, 1 each, 22 high, 2 of space on each side.
- Box: a white field of 15 in the 22, 3 from the top, flat; the arrow, 5 × 3, in a face of 9, 1 inside the field. 4 to the next one.
- Loose, 9x: face at the top and at the start and black at the others outside, light and shade inside, 4 in all; title of 15; the button 11 × 13. Loose, 3.11: black, face of 2, black; marks at 22 from the corners; title of 18; the button 16 × 16.
- Not in the captures, and ours: the tool under the pointer (raised by 1), a bar at a side, the » and the ribbon.

## 4. Accessibility

- Strip: `TabList` of `Tab`s; over the toolbars, `MenuBar` of `MenuItem`s, unless **every** tab with groups opens its ribbon there: then they are still tabs, with none chosen. End buttons: `ToolBar`.
- Panel: `TabPanel` with the name of the tab; its items are the groups (`Group`), and the tools one level below.
- Bar: `ToolBar` with the name of the group, or of all of a locked row, `vertical` at a side. The first item is the handle, "Move" and the name.
- A tool says its state, what opens from it, its shortcut and, when it chooses, its value. A list is a `List`; a drawn item has its name.
- Where a carried toolbar went is told (`Live::Polite`): the side, the row and the place.
- The words are in `Words`, in the language of the app.

## 5. Tests

- `place.rs` and `fit.rs`: tables of moves and widths, without a tree. Every arrangement goes to text and back.
- Behaviour, with `uui-testkit`: each rule of §1, by pointer, by keyboard and through assistive technology.
- The seam: in the themes that join, no pixel of a line under the chosen tab, with the ribbon, with it over the document and with a screen below the tabs. In the others, no line under the tabs; the change of tab is followed frame by frame (`tests/turns.rs`); in all but 3.11 and 9x, none under the menus.
- 3.11 and 9x: the relief of §3, pixel by pixel, written as text in the test and not as an image of the original.
- The example `ribbon` of the documentation brings the checks of every example: partial paint, kept layout, the mirror, memory, readers, geometry, in every theme and scale.
- Reference images of the form with groups, of the toolbars and of the locked ones, in every theme.

## 6. Left out

- A preview in the document while the pointer goes over a list, adding tools to a toolbar, and keys shown over the tabs with Alt.
- The bindings (C, Windows Forms, Delphi): when Eric asks. A natural shape there is a collection of tabs and groups made in the designer, with the commands as events.
