# uui-navigation: origin of the choices

| what | source |
|---|---|
| tabs: roles, arrows going round, Home/End, automatic activation, one tab stop | W3C WAI-ARIA Authoring Practices (APG), "Tabs" |
| menu bar: keys, open and move between menus, type to move | APG "Menu and Menubar"; the menus are `uui-overlays` |
| tool bar: one tab stop, arrows inside | APG "Toolbar" |
| breadcrumb as a navigation landmark | APG "Breadcrumb" |
| task pane headers | APG "Disclosure (Show/Hide)" |
| status bar role | WAI-ARIA 1.2 `status` role |
| scaffold rules (P, C, T, A, R) | `docs/scaffold.md` |
| scaffold engine | our own `poc/scaffold/scaffold.js` and `poc/janela/src/layout.rs`, ported |
| frame parts and caption shape | `uui-theme` contract (`WindowBack`, `CaptionGroup`, `CaptionButton`, `CaptionShape`) |
| caption buttons belong to the frame; unified, separate and reserved bars | `docs/temas.md` §2.1 |
| side bar and rail in one component | `docs/scaffold.md` R1 to R3, `docs/temas.md` §3.3 |

No third-party code.

## Our choices, to be reviewed

- Side bar, rail and navigation bar: one tab stop; arrows move without choosing, Enter or Space chooses; side bar and
  rail wrap around; section titles are not reachable. No published pattern covers a rail.
- Breadcrumb: one tab stop with Left/Right (the APG leaves the links in the Tab order); when it does not fit, the first
  levels go to a "…" menu.
- Task pane: one tab stop, Up/Down over headers and commands, Right/Left open and close, Left on a command goes to its
  header; commands are link-coloured text underlined under the pointer; the expand mark is drawn at the right end of
  the header, 4 px in, where the XP-like theme draws its own.
- Tool bar: paints its own buttons from data; what does not fit goes to a "more" menu.
- Tabs: a panel out of view is placed far outside the window; `Tabs::sync` hides it from keyboard and access tree.
- Menu bar: an open title is `OPEN | SELECTED | HOT`, as the parent of an open submenu; a title under the pointer is
  `HOT`, as an entry of a menu; hovering another title while one is open switches to it.
- Window frame: the resize grip is the border, at least 4 px, and corners three times that along the other side;
  double click on the title maximizes or restores; caption buttons are not in the Tab order; unified first row is
  `max(tool bar, 56)`; title icon 16 px; a centred title slides to stay between the buttons. A maximized window does
  not use a negative caption margin. In a unified bar, when only one of the two themes is dark, the frame paints its own
  title band behind the buttons, as wide as they are and as tall as the row, so that their glyphs show.
- Scaffold: compact below 600 (the guess of `scaffold.js`, Q20); the toggle in an appbar starts at half the bar
  padding; the side-bar toggle sits 8 px from its right edge (`scaffold.js`); 8 px of padding and 4 px of clearance
  beside the window buttons (`scaffold.js`); the card sits S below the top (Q24); in a small window only the bars of
  the shown pane stay (Q13) and the rail is modal; an open modal rail is the app's `Drawer`.
- The toggle in an open rail starts 4 px after window buttons on the left of the unified row; in a rail with no room for
  both, it goes under that row (A4 applied to the rail).
- P7 compares the theme's `SideBar` and `Window` colours; a theme that gives the rail a colour of its own gets S beside it.
- The colour band of an appbar passes over the rail (Q25).

## Prior knowledge, to be replaced

- Window controls: double click on a title bar toggles maximize (common desktop behaviour, not checked against a
  published reference).
