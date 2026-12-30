# uui-ribbon: origin of the choices

No code, icon, bitmap or text of another product. The specification is `docs/ribbon.md`; the look and the behaviour are those of our mockup, `docs/mockups/ribbon.html`, which Eric asked for and approved between 2026-12-28 and 29.

| what | source |
|---|---|
| a ribbon that collapses into movable toolbars; lists and galleries drawn by the app; a tab that opens a screen, in both forms; toolbars that are locked | asked for by Eric, 2026-12-28 (`AGENTS.md`, "Ribbon") |
| how it answers the pointer and the keyboard: what docks, what goes loose, what gives way when there is no room | the mockup; what in it is not our own idea is under "Prior knowledge" |
| keys, roles and what is told of the tabs, of the menus over the toolbars, of a toolbar, of tools that stay down and of lists | the W3C patterns (WAI-ARIA APG) that the components it is made of follow: their addresses are in the `ORIGEM.md` of `uui-navigation`, `uui-controls` and `uui-overlays`. What is of the ribbon alone (a handle that picks a toolbar up, the place where it lands told politely) is ours |
| how the parts look and how they move | the themes; the origin of each value is in the `ORIGEM` file of its crate. This crate only asks (`docs/ribbon.md` §3) |

No third-party code.

## Our choices, to be reviewed

Numbers, in logical pixels where they are lengths:

- a group of up to 5 commands is written in line in the menu of its tab;
- the text of a large tool goes to two lines when it is more than 66 wide; its tool has no other limit;
- what comes with a choice has two rows more, or three when the third is more than half full, and the others three at most;
- a check box in a toolbar is 6 farther from the text before it than from its own;
- a step by which a group gives way gives 32 at least, and what comes back is there for 32 of the widths of the window; a smaller group closes in the place of a larger one when it gives half as much at most;
- a gallery loses tiles down to 3, and to 2 when its group has no texts; opened over itself, it has 4 in a row at least; a tile is 66 wide;
- a closed box is 100 wide when the app does not say;
- what is written before a closed box begins 4 from its start, or from the icon of the tool, and ends 6 from the box;
- the two arrows of a box that has them are 18 wide; the box is the field of the theme, and the arrows are its spin buttons;
- a loose toolbar that never was one is in one row, as far as 16 from the sides of the window; the arrows carry one in steps of 24, and take one 40 away from its side;
- the content of a screen comes in from 14 away;
- a tab chosen more than 500 ms before its panel is seen does not move in.

How things go:

- One description of the commands makes both forms, and each command has one state (`Shared`).
- The order in which things give way: `src/fit.rs` for the groups, the tabs and the toolbars, `src/place.rs` for where a carried toolbar lands. Both are tables and arithmetic of our own, with their tests. The steps of 2026-12-29 (columns of three, one column at a time, what comes back) and the rows of a loose toolbar are ours too: nothing was measured on another program.
- The arrangement as text (`Arrangement::to_text`) is a format of our own.
- The groups of a tab change in the way of each system (`docs/ribbon.md` §2.2, "Another tab"). That Word moves its mark and its groups is what Eric told on 2026-12-29; nothing was measured on it, and the numbers are those of WinUI.

## Prior knowledge, to be replaced

These came into the mockup from general knowledge of the programs of that time and of ribbons, and not from a source that was read. Eric approved the mockup with them:

- two clicks on the handle of a toolbar let it loose, and two on the title of a loose one put it back;
- Ctrl held during a drag keeps a toolbar loose;
- Ctrl+F1 and two clicks on a tab collapse a ribbon, and bring it back;
- a » at the end of a toolbar has what does not fit;
- the button in the corner of a group opens its settings;
- a ribbon gives way in steps: large, medium, icon, and the group in one button.
