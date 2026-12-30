# uui-navigation: origin of the choices

| what | source |
|---|---|
| tabs: roles, arrows going round, Home/End, automatic activation, or manual for a tab that waits (`TabItem::waits`), one tab stop | W3C WAI-ARIA Authoring Practices (APG), "Tabs" |
| the menu of a tab (`Tabs::editable`): Shift+F10, and the tab told as having one | https://www.w3.org/WAI/ARIA/apg/patterns/tabs/ (read 2026-12-30) |
| menu bar: keys, open and move between menus, type to move | APG "Menu and Menubar"; the menus are `uui-overlays` |
| tool bar: one tab stop, arrows inside | APG "Toolbar" |
| breadcrumb as a navigation landmark, its levels links, the last one current | https://www.w3.org/WAI/ARIA/apg/patterns/breadcrumb/ (read 2026-12-22) |
| each panel of the tabs has the name of its tab | https://www.w3.org/WAI/ARIA/apg/patterns/tabs/ (read 2026-12-22) |
| menu titles: popup, expanded; a menu bar has a name | https://www.w3.org/WAI/ARIA/apg/patterns/menubar/ (read 2026-12-22) |
| tool bar told as horizontal, task pane as a vertical tool bar | https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/ (read 2026-12-22) |
| side bar that folds: level, position among siblings, expanded | https://www.w3.org/WAI/ARIA/apg/patterns/treeview/ (read 2026-12-22) |
| task pane headers | APG "Disclosure (Show/Hide)" |
| status bar role | WAI-ARIA 1.2 `status` role |
| scaffold rules (P, C, T, A, R) | `docs/scaffold.md`; P8 to P11, C9, C10, A12, A13 and R4 to R6 are proposals. P8 to P11 come from the arrangement of three macOS apps in screenshots Eric gave: only the arrangement, no measure |
| scaffold engine | our own `poc/scaffold/scaffold.js` and `poc/janela/src/layout.rs`, ported |
| frame parts and caption shape | `uui-theme` contract (`WindowBack`, `CaptionGroup`, `CaptionButton`, `CaptionShape`) |
| caption buttons belong to the frame; unified, separate and reserved bars | `docs/temas.md` §2.1 |
| side bar that folds: tree roles, Right/Left open, close and go to the parent | APG "Tree View"; same keys as `uui-lists`' `Tree` |
| pane widths (P10): share, freeze at the limits, share again | W3C CSS Flexible Box Layout Module Level 1, §9.7 "Resolving Flexible Lengths", in integers |
| dividers up to the top of the window (P9) | Apple, WWDC20 session 10104 (published reference) |
| split view: focusable separator with a value, arrows, Home and End | WAI-ARIA 1.2 `separator` role; APG "Window Splitter", prior knowledge, not read again |
| commands of the strip also in a menu (R5) | Apple Human Interface Guidelines, "Toolbars" (published reference) |
| side bar and rail in one component | `docs/scaffold.md` R1 to R3, `docs/temas.md` §3.3 |

No third-party code.

## Our choices, to be reviewed

- Tabs with one area for the content of the app: it goes inside the frame that the theme paints around the panel
  (`Theme::content` of `Common::TabPanel`), and inside its round corners.
- Side bar, rail and navigation bar: one tab stop; arrows move without choosing, Enter or Space chooses; side bar and
  rail wrap around; a section title is reachable only when it folds. No published pattern covers a rail.
- Side bar: to activate an item chooses it, also when it is chosen already; only a section folds so. The others fold with
  `Expand` and `Collapse`.
- Side bar: a flat list with levels. The fold mark of an item is before its icon, in a column that exists only when some
  item folds; that of a section is at the end, and a section does not indent what is under it. Collapsing an item that
  hides the selection selects it; a section keeps the hidden selection. The rail shows only the items of the lowest level,
  without counts. A count is dim text, in the colour of the label when selected. `Size::SideInset` is the only inset of
  the items. Icon, 2 px and label of a rail are centred as one block.
- Side bar, rail and navigation bar without levels are a navigation of links, and the chosen destination is the current one;
  badge and count are the description. A section title is a heading there; in a tree, where only rows can be, it is a
  disabled row whose level is above that of what is under it.
- Split view: the pointer takes the division in 8 px at least, and a press there leaves the focus where it was; the arrows move
  16 px, or 2 % of the room; two clicks bring back the first length. Each side keeps 48 px when the app says nothing.
- Task pane: a tool bar for assistive technology, for it is one Tab stop with arrows inside, and it holds commands.
- Items out of view are not told; they take `AccessAction::Focus` and `Reveal` by their index. `Focus` never chooses, except
  in tabs, whose focus is on the chosen one, unless the tab waits.
- A menu bar without a name is called `Words::menu_bar`. A pane has a name only when `Scaffold::set_named_pane` gives it.
- The rail toggle tells whether the rail shows. In a small window that says nothing of the app's drawer.
- Tool bar without a band: a run between separators is a `ToolGroup`; where `Size::ToolGroupGap` is 0, separators stay.
- Breadcrumb: one tab stop with Left/Right (the APG leaves the links in the Tab order); when it does not fit, the first
  levels go to a "…" menu. It is as tall as a button, and the text at its ends starts at `Size::FieldPad`.
- Task pane: one tab stop, Up/Down over headers and commands, Right/Left open and close, Left on a command goes to its
  header; commands are link-coloured text underlined under the pointer; the expand mark is drawn at the right end of
  the header, 4 px in, over the circle the XP-like theme draws.
- Tool bar: paints its own buttons from data; what does not fit goes to a "more" menu, and a separator at the cut is left
  out. In an appbar the parts at the end keep the width of a button before those at the start take the room.
- Tabs: a panel out of view is placed far outside the window; it is hidden from keyboard and access tree.
- A tab and a segment know their place, and the one after the chosen one gets `State::AFTER_SELECTED`: who draws a line
  between them draws it at the start of each and leaves it out beside the chosen one.
- The label under an icon is `TextRole::Navigation`; the icon of a navigation bar is `Size::NavigationIcon`, that of a rail
  stays `Size::Icon`.
- Renaming a tab: a field over it (`Tabs::open_field`), told of by two clicks; Enter, a press elsewhere and Escape are told apart. Ours.
- Status bar with children: only its fields are a live region, and they are as wide as their texts. Ours.
- Tabs drawn as segments keep `Size::Gap` from their panel; the other ones touch it.
- Menu bar: the menus that do not fit are submenus of a "…" menu at the end; an open title is `OPEN | SELECTED | HOT`, as the parent of an open submenu; a title under the pointer is
  `HOT`, as an entry of a menu; hovering another title while one is open switches to it.
- Window frame: the resize grip is the border, at least 4 px, and corners three times that along the other side;
  double click on the title, or where no control of a unified bar takes it, maximizes or restores; caption buttons are not in the Tab order; unified first row is
  `max(tool bar, 56)`; title icon 16 px; a centred title slides to stay between the buttons. A maximized window does
  not use a negative caption margin. In a unified bar, when only one of the two themes is dark, the frame paints its own
  title band behind the buttons, as wide as they are and as tall as the row, so that their glyphs show.
- Scaffold: compact below 600 (the guess of `scaffold.js`, Q20); the toggle in an appbar starts at half the bar
  padding; the side-bar toggle sits 8 px from its right edge (`scaffold.js`); 8 px of padding and 4 px of clearance
  beside the window buttons (`scaffold.js`); the card sits S below the top (Q24); in a small window only the bars of
  the shown pane stay (Q13) and the rail is modal; an open modal rail is the app's `Drawer`.
- The toggle in an open rail starts 4 px after window buttons on the left of the unified row; in a rail with no room for
  both, it goes under that row (A4 applied to the rail).
- P7 compares the theme's `SideBar` and `Window` colours; a theme that gives the rail a colour of its own gets S beside it,
  also when the pane has that same colour.
- Cards: half S above and below the contents of an appbar in a card; a card under buttons that stay at the top starts half
  S after them; a flush body leaves the border, and the scaffold paints the corners of the card again over it.
- The fold mark of a chosen item is that of a chosen tree row only when the theme gives both labels the same colour.
- The colour band of an appbar passes over the rail (Q25).
- Panes: a neighbour of a `flush` pane is not moved by S; the last pane fills the window even past its maximum; a row left
  with no bar by a hidden pane goes away; with every pane hidden the first one shows.
- Rail strip and footer: the strip ends a `Size::Gap` before the toggle; the footer has S beside it and `Gap` above and below.
- Heights are at least what the letters need: a row grows when the app makes its text larger, with 2 px more at the top and
  bottom of what themes draw with lines there (tabs, status bar, path, header of a task group); the band of a tool bar,
  of an appbar and of the unified row grows as much as its buttons.
- Pixel counts in this list are logical; the components convert them to the scale of the window.
- Pointer and keyboard repaint only the items that change; the layouts of paint and input are kept from the arrange pass.
- Movement (2026-12-23): when the rail opens or closes, panes and appbars go in straight lines from one screen to the other, and the rail goes out to the side with the
  width it has; the appbar that takes the toggle makes room for it on the way. The items of a side bar fold as the rows of a tree. For the pointer the items of
  a side bar are where they will be while they fold, and where they are seen while they glide (2026-12-24). All ours.
- Scrolling (2026-12-24): the items of a side bar and the lines of a task pane go along with their pixels; none is lit until the pointer is told again. Ours.
- Right to left (2026-12-24, `docs/rtl.md` §2 and §5): the window buttons go to the other side in every frame. AppKit publishes that the direction
  of a title bar includes its buttons (`NSWindow.windowTitlebarLayoutDirection`); for the frames of Windows it is what a mirrored window is (Microsoft
  Learn, "Window Features", Window Layout and Mirroring).

- For the ribbon (2026-12-28 and 29), ours: tabs with none chosen (`Tabs::set_none`), tabs that wait, a row without a background (`Tabs::bare`) that keeps clear of margins and may be made of segments with a mark; a title of a menu bar that
  does something and opens nothing (`Menu::command`), and a menu bar without a background that hears a key of its owner. A tab whose menu is open (`Tabs::set_opened`) looks as the title of a menu bar in the theme with marks. The mark of a tab with a colour of its own (`Tabs::set_color`) has it too.

## Prior knowledge, to be replaced

- `Words::menu_bar` is "Application", the name menu bars of Windows applications are commonly told by.
- Window controls: double click on a title bar toggles maximize (common desktop behaviour, not checked against a
  published reference).
