# Repository and package layout

State: **[D]** approved by Eric on 2026-12-09 (the division below), except where a line says **[P]**. What is
built today, and where it differs from this plan, is in section 6 (`estrutura-e-fronteira.md` §4 has the engine and
boundary crates in detail).

## 1. Decisions

- **One repository (monorepo), split into packages by layer** [D]: a cargo workspace at the root (closes FR7 of
  `estrutura-e-fronteira.md`) and an npm workspace for the bindings. A new repository only when a part gets another
  owner and another pace, or another licence (a paid tier, as MUI X or AG Grid Enterprise do) [P, not now].
- **Components grouped by area**, about ten packages, not one package per component [D]. A facade crate,
  `universal-ui`, re-exports everything with one feature per area; an app pulls only the areas it turns on, which
  keeps the binary small on the 9x.
- **Material is a theme, not a set of components** [D] (directive of 2026-12-03): every component is written once and
  every theme draws it.
- **The data grid lives in the monorepo as its own packages** (`uui-grid`, `uui-grid-export`) [D].
- **The XLSX and PDF writers move from `D:\Projects\data-grid` (`xlsx\`, `pdf\`) into the monorepo as crates with no
  UI dependency**, usable on their own (by the Universal Office, servers, scripts) [D]. The grid export only uses them.
  Crate names are open [P].
- **Bindings generated from a manifest of the components** (properties, events, slots) [P], so web, React, Angular,
  Vue and later Node, C# and Java do not drift apart by hand. `universal-material` already has a
  `custom-elements.json`; DevExtreme generates its React, Angular and Vue packages from metadata the same way.

## 2. Tree

```
universal-ui/
├─ crates/
│  ├─ foundation ── uui-scene · uui-theme · uui-text            (no_std; used by the UniversalBox)
│  ├─ engine ────── uui-core · uui-layout
│  │                uui-render-soft · -gdi · -wgpu
│  │                uui-text-gdi · -dwrite · -cosmic · -bitmap
│  │                uui-platform-win32 · -x11 · -wayland · -web
│  ├─ themes ────── uui-theme-era (3.11, 9x, XP-like, 7-like, 10/11)
│  │                uui-theme-material · uui-theme-macos · uui-theme-winui · uui-theme-ios
│  │                uui-theme-host · uui-theme-msstyles
│  ├─ components ── (section 3)
│  ├─ documents ─── xlsx · pdf                                   (no UI; names open)
│  └─ universal-ui                                               (facade: re-exports, one feature per area)
├─ bindings/        web (custom elements) · react · angular · vue · later node, c#, java
└─ docs/ · tools/
```

A layer depends only on the layers below it. The UniversalBox personality uses the foundation and the themes and
never the engine (`estrutura-e-fronteira.md` §1).

## 3. Component packages

| package | components | comes from |
|---|---|---|
| `uui-controls` | button (standard, elevated, filled, tonal, outlined, text; icon button and FAB as variants), icon, badge, checkbox, radio, switch, slider, progress, tooltip, scrollbar, label | universal-material: button, icon, badge, checkbox, radio, switch, slider, progress; new: tooltip, scrollbar, label |
| `uui-inputs` | field (the shared base of the fields), text field, text area, button field, select, chip, chip field, search, typeahead (combobox) | universal-material: field, text-field, text-area, button-field, select, chip, chip-field, search, typeahead |
| `uui-pickers` | calendar, date picker, palette and colour picker; later time picker | universal-material: calendar, datepicker |
| `uui-lists` | list, the virtualizer (scrolling over many items), tree view | universal-material: list; the virtualizer comes out of data-grid and is shared; tree view is new |
| `uui-navigation` | scaffold (panes, appbars, rail; `scaffold.md`), split view, app bar, navigation rail, navigation bar, drawer, tab bar; later breadcrumb | universal-material: scaffold, app-bar, navigation, navigation-rail, navigation-bar, tab-bar |
| `uui-overlays` | the layer system above the screen, menu, overflow menu, dialog, snackbar, popover | universal-material: menu, overflow-menu, dialog, snackbar; the select's list also opens in it |
| `uui-surfaces` | card, expansion panel, collapse, divider | universal-material: card, expansion-panel, collapse |
| `uui-grid` | row model, columns, data source, paging and infinite scrolling, sorting, filtering, grouping, summaries, tree data, selection and cell ranges, keyboard, editing, bands, fixed and full-width rows, header menu, toolbar and context menu, templates, saved state, i18n | data-grid: `row-model`, `data`, `features`, `state`, `render`, `grid-i18n` |
| `uui-ribbon` | ribbon, and the movable toolbars it collapses into: docked at the four sides, loose, locked; galleries and lists drawn by the app; screens opened by a tab (`ribbon.md`) | new (2026-12-28) |
| `uui-grid-export` | export of the grid to XLSX and PDF, over the `xlsx` and `pdf` crates | data-grid: `export-xlsx`, `export-pdf` |

Parts of universal-material that do not become components: **ripple** and **elevation** become state and tokens of
the theme; **theme** becomes `uui-theme-material`; **shared** goes to `uui-core`.

Later, in the same mould, one package each: `uui-charts`, `uui-scheduler`, `uui-richtext`.

Dependencies between the component packages:

```
controls ◄── inputs ◄── pickers
   ▲           ▲
   │           └──── grid (editing uses the inputs) ◄── grid-export ──► xlsx, pdf
   ├── lists ◄──────┘ (virtualizer)
   ├── overlays ◄── inputs (the select's list), navigation (menus)
   └── surfaces, navigation
all of them ──► uui-core, uui-layout, uui-theme
```

An app uses the facade: `universal-ui = { features = ["controls", "inputs", "grid"] }`.

## 4. How the market does it (looked up on 2026-12-09)

| library | repository | packages | grid | themes | XLSX/PDF export | framework wrappers |
|---|---|---|---|---|---|---|
| DevExtreme (DevExpress, web) | one monorepo | one `devextreme` package with every control | inside it | `devextreme-scss`, `devextreme-themebuilder` | inside | `devextreme-react`, `-angular`, `-vue`, generated from `devextreme-metadata` |
| DevExpress .NET | closed | one NuGet package per product and platform (`DevExpress.Win.Grid`...) | own package | separate theme packages | own packages | one product line per platform |
| Kendo / Telerik | closed, except the themes | KendoReact: one package per area (`kendo-react-grid`, `-buttons`, `-inputs`...) | own package | a separate theme monorepo shared by every product (`kendo-themes`) | engines in their own packages | one product per framework over the same themes |
| Syncfusion EJ2 | one monorepo (`controls/`, ~70 folders) | one package per area (`base`, `buttons`, `inputs`, `navigations`, `popups`, `grids`...) | `grids` | separate | `excelexport`, `pdfexport`, `compression`, `fileutils` as packages with no UI | one product per framework |
| MUI (MIT) | `material-ui` for the core | `mui-material`, `mui-system`, `mui-utils`, `mui-icons-material` | separate repository `mui-x`, free/pro/premium | the style system is its own package | in the premium grid | React only |
| Fluent UI v9 | one monorepo | one package per component plus the `react-components` meta package | — | separate | — | React; web components elsewhere |
| AG Grid | one monorepo | `ag-grid-community`, `ag-grid-enterprise` (the licence draws the line) | the product | inside | enterprise | `ag-grid-react`, `-angular`, `-vue3` in the same monorepo |
| Avalonia (MIT) | core in one repository | layers: `Base`, `Controls`, `Desktop`, `Skia`, `X11`... | out of the core: `Avalonia.Controls.DataGrid` in its own repository | `Themes.Fluent`, `Fluent2`, `Simple` as packages | — | — |
| WinUI 3 | `microsoft-ui-xaml` | one framework | out: in the Community Toolkit | inside | — | — |
| egui (Rust) | one workspace | layered crates (`emath`, `epaint`, `egui`, `egui-winit`, `egui-wgpu`, `eframe`); tables and plots in `egui_extras`, `egui_plot` | `egui_extras` | — | — | — |
| iced (Rust) | one workspace | `core`, `widget`, `graphics`, `renderer`, `wgpu`, `winit`... plus the root `iced` crate re-exporting with features | — | inside | — | — |

What the layout above takes from them: monorepo in layers (all of them); components by area (Syncfusion, Kendo);
themes as a package family (Kendo, Avalonia); exporters as packages with no UI (Syncfusion, Kendo); a facade with
features (iced, the Fluent meta package); bindings from metadata (DevExtreme). The open repositories were read on
GitHub (tree of each); for the closed ones (DevExpress .NET, Telerik, KendoReact) only the published packages.

Sources: <https://github.com/mui/material-ui>, <https://github.com/mui/mui-x>, <https://github.com/microsoft/fluentui>,
<https://github.com/ag-grid/ag-grid>, <https://github.com/DevExpress/DevExtreme>,
<https://github.com/syncfusion/ej2-javascript-ui-controls>, <https://github.com/telerik/kendo-themes>,
<https://github.com/AvaloniaUI/Avalonia>, <https://github.com/AvaloniaUI/Avalonia.Controls.DataGrid>,
<https://github.com/CommunityToolkit/Windows>, <https://github.com/microsoft/microsoft-ui-xaml>,
<https://github.com/emilk/egui>, <https://github.com/iced-rs/iced>.

## 5. Open

| mark | question |
|---|---|
| PK1 | names of the two document crates (`xlsx`/`pdf` today) |
| PK2 | the component manifest format and the binding generator |
| PK3 | when the npm workspace starts. The first binding, `bindings/winforms`, started on 2026-12-23 (§6) |
| PK4 | if a paid tier ever exists (grid pro, charts, scheduler): split it as MUI X or AG Grid Enterprise do |

## 6. State (2026-12-23)

Second round, with an API still to be reviewed by Eric. Root cargo workspace, no external dependency.

| layer | built | not built |
|---|---|---|
| foundation | `uui-scene`, `uui-theme`, `uui-text`, `uui-bidi` (order and joined letters of text from right to left: `rtl.md`) | |
| engine | `uui-core` (tree, layout, events, focus, layers, accessibility, display scale, tokens, the life of a ripple, the movement and its settings, and the `Pacer`, which says when a frame is painted: `motion.md`), `uui-render-soft`, `uui-paint` (drawing by program: `drawing.md`), `uui-text-web`, `uui-text-gdi` (one glyph for each character, or for a Hebrew or Arabic letter with its marks, without shaping), `uui-platform-win32` (a tree in a window of a host), `uui-platform-web` (keys, accessibility tree and themes for a page), `uui-access-win32` (UI Automation and MSAA) | GPU and GDI renderers; text with DirectWrite, on Linux and on macOS, and complex scripts; hosts for X11, Wayland and macOS; accessibility on macOS and Linux, high contrast |
| themes | `uui-theme-era` (3.11, 9x, 10/11, XP-like, 7-like), `uui-theme-macos`, `uui-theme-winui` (WinUI 3), `uui-theme-ios`, `uui-theme-material` (Material, from the published tokens, with two options: density and progress in waves) | GNOME and KDE, `.msstyles`, host painter; task bar, Start and tray; the blurred glass |
| components | `uui-controls`, `-surfaces`, `-overlays`, `-lists`, `-inputs`, `-pickers`, `-navigation`; `uui-grid` (first two slices); `uui-ribbon`; `uui-view` (boxes styled in the code) | time picker |
| bindings | `uui-capi` (`uui.dll`), `bindings/winforms`, `uui-web` (`uui-web.wasm`) and `bindings/web`: the ribbon for a page | web elements, React, Angular, Vue, Node, Java; the generator |
| documents, facade | | all |
| tools | `uui-testkit`, `uui-docs`, `uui-bench` | |

Differences from the plan above, **[P]** until Eric confirms them:

- Layout is a module of `uui-core`, not `uui-layout`. Tooltips and scrolling are also in `uui-core`.
- `uui-access-win32` is new: the accessibility of a window on Windows, for any host that has a window handle.
- `uui-testkit` (tests without a window, reference images) and `uui-docs` (the documentation page) are new. So is
  `uui-bench`: times, memory and a hash of the pixels of every example in every theme (`tecnica-de-desenho.md` §7.1). With `rtl` it measures windows from right to left,
  with `arabic` the same screen in Arabic, and with `web` the text engine of the page.
- `uui-text-gdi` is the text engine of `uui.dll` and `poc/leitor`. What it does and does not do: `tecnica-de-desenho.md` §5.
- The window frame (`WindowFrame`) is in `uui-navigation`, beside the scaffold.
- `uui-core` keeps the layout between changes (2026-12-23), and only what changed is measured again. `uui-docs/tests/kept_layout.rs` compares it with a full one
  after random changes in the examples; `UUI_WALKS=30` takes more of them.
- A host with a small window gives the layers a room outside it (`Ui::set_layer_room`), and paints each popup in a window of its own.
- `uui-view` is new (2026-12-23): boxes styled in the code, with the names of Tailwind as GPUI has them. Guide: `styling.md`.

The documentation page is `docs/site`: `node docs/site/build.mjs` compiles the engine to WebAssembly 1.0 and puts the
licences of what was ported next to it (`licences.txt`), the `docs-site` entry of `.claude/launch.json` serves it on port
8340, and `node docs/site/test.mjs` tests it in Chrome.

`poc/leitor` shows the same examples in a real Windows window, to test accessibility; `poc/leitor/test/test.ps1` reads
it off screen as an assistive technology does. `tools/nvda/nvda.py` runs NVDA over the page and over `poc/leitor`; it
needs a visible window and a machine nobody is using (P5 in `workflows.md`).

### The Windows host and the first binding (2026-12-23) [P]

- `uui-platform-win32`: a tree in a window that somebody else owns. The host gives it every message of the window. It has input,
  painting in strips, caret, clipboard, scale, accessibility, and popups in windows of their own. `poc/leitor` and `uui.dll`
  use it.
- `uui-capi`: `uui.dll`, the components with a C interface (`include/uui.h`), for x64 and x86. It is built with the profile
  `dll` of the root `Cargo.toml`, which unwinds, so that a panic does not end the program of somebody else.
- `bindings/delphi`: the controls for Delphi 7 and Lazarus; details in its `README.md`.
- `bindings/winforms`: the library `UniversalUI.WinForms` for .NET Framework 4.8 and .NET 10, a demo and its tests. Build it with
  `bindings/winforms/build.ps1`; details in its `README.md`.
- Written by hand, not generated from a manifest: `uui_kinds` lists the kinds for a generator to come.

### The ribbon for a page (2026-12-29) [P]

- `uui-platform-web`: what a page and the engine say to each other and is the same for every module: keys, cursors, the accessibility tree as JSON, the numbers of the components, the list of themes. `uui-docs` and `uui-web` use it.
- `uui-web`: the module `uui-web.wasm`, only with the ribbon, its menus and every theme. The description, the state and the menus come as one binary tape.
- `bindings/web`: the script that loads it and has the elements of the page, its tests in Chrome, and `build.mjs`, which makes a folder to be copied to another repository, with the licences, the commit and the sum of each file. First
  consumer: the Universal Office. It is not one of the custom elements of §1, and is not published in npm. Guide: `bindings/web/README.md`.

### Known gaps of the theme contract

To settle in the API review:

- a card cannot be given a fill colour, so a coloured app bar inside a card covers its border and corners;
- the macOS contour is missing along the bottom corners of a window, and 3.11 draws the notches of a resizable window on
  dialogs too: `WindowBack` does not say which border it is;
- the place of the title buttons is computed both in `uui-navigation` and in `Dialog`.

### Decisions for Eric

| mark | question |
|---|---|
| PK5 | macOS-like: may the measures and button colours taken from screenshots stay (P13)? The accents and some greys of the mockup are recognisable system colours, declared as prior knowledge; replace them? |
| PK6 | closed on 2026-12-22: the Material theme follows the published tokens, so buttons are fully rounded in both levels; an app that wants another radius sets the token |
| PK7 | the rail has a colour of its own in XP-like, 7-like and Material; `temas.md` §3.3 gives it the window background |
| PK8 | requests to the dirty side for the accidental-match checks of XP-like (XL7) and 7-like (7L9): not written |
| PK9 | closed on 2026-12-22: the width follows only the display scale, as the bridge measured (w11/01 §2); only the height stretches |
| PK10 | one light and one dark theme in a unified bar: the frame paints a block of its own colour behind the window buttons; keep it? |
| PK11 | closed by Eric on 2026-12-22: density only picks the default button, the published `small` (40) or, in dense, `xsmall` (32); Material has no button of 28. Menu rows stay at step -2 (40) |
| PK12 | closed by Eric on 2026-12-23: the ripple is that of universal-material, and each press has its own. Its opacity was 20 %, and is that of the pressed state in the tokens, 10 %, since 2026-12-26 (Eric) |

## 7. Editions, pieces and bindings [D] (2026-12-26)

- **Desktop:** a program gets one library, not several, which would repeat the engine: an edition with the basic components, a full one with the grid and the rest, or one made to measure by areas and themes. Nothing is prepared for all the
  components when it starts; a fixed base address; no packer.
- **Web:** pieces by area and by theme, compiled together and cut after, inside WebAssembly 1.0. **Not tried:** first a proof with the main piece and one theme, with size, time to load, and Chrome 77. The tool that cuts (Binaryen) has to be downloaded,
  with Eric's yes.
- **The engine names no heavy component:** they register themselves. A limit of size for each component, and in the CI only the tests of what changed.
- **One description of the components** (closes PK2 when it is proved) makes the C interface and the repeated part of each binding; the grid gets a natural layer by hand (`DataSource` and `BindingList` in .NET, `TDataSource` and `TDataSet` in Delphi).
  Proved with three components in Windows Forms and in Delphi before the others.
- **One description, as it was proved** (2026-12-26, with an edit, a button and a check box; closes PK2):
  - a control of ours **descends from the original one** (`TEdit`, `TextBox`...), and under it, in the place of the window procedure of Windows, is `uui.dll`, which answers the messages of the original
    (`UUI_SURFACE_CLASSIC`, `crates/uui-capi/src/classic.rs`). The properties, methods, events, defaults and the type are inherited, and nothing of them is written again in any language;
  - `bindings/components.json` has only what ours have besides, with the column of the property box and the reason of what is not in it; the numbers are those of `uui.h`. `tools/bindings.py` makes the classes and the
    numbers of both bindings, and `--check` fails when they are old;
  - `tools/replace_controls.py` is the replace-all, and a test in each binding uses one form with the original controls and with ours: 301 lines the same in Lazarus, and 2,045 and 2,140 in .NET Framework and .NET 10;
  - a component that has no original control keeps the way of before (`UniversalControl` in .NET). The others go to the new one when their turn comes: combo box, list, tree, tabs. A `TextBox` with `Multiline` is still that
    of Windows, until the text area answers the same messages.
- **Delphi 7** is 32 bits and ANSI. What may be read of the VCL and the virtual machine: `AGENTS.md`, "Delphi 7". Lazarus may be downloaded (Eric, 2026-12-26).
- **In the place of the original controls** (Eric, 2026-12-26: a replace-all in the `.pas` and in the `.dfm` has to be enough; the same for Windows Forms). **[P]** What follows from it, for the plan of each component:
  - the public properties, methods and events have the same names, types, defaults and signatures; an old property that means nothing to us is taken and written back;
  - the base class is decided by component: a routine that takes a `TCustomEdit` or a `TWinControl` only takes ours when it descends from it. Which messages sent to the handle (`EM_*`...) are answered is written down;
  - the new name is easy to replace as a whole word; whether the IDE adds the unit by itself is to be seen;
  - the test: a project of ours with the original components, the replace-all done by a script, compiled, and both compared. First with an edit, a button and a check box.
- **The property box:** what is chosen while a screen is designed (text, variant, icon, size, initial state). What changes while the program runs, fine measures and tokens are for the code. The plan of a component has both columns, with the reason.
- **[P] Two families of the library:** the present one (Windows 10 and 11), and one over what already runs in Windows 95, without the `std`: 32 bits from 95 to 11, and 64 bits from 7 to 11. If the second does all that the first does, it is the only one. To solve: a
  panic of ours, which the first holds and the second ends the program with; and the accessibility without the `std`.
- **Windows 7** may come later, but nothing may close its door: a function that it does not have is asked for at run time, and a check of the imports of the library fails when another one comes in; the same for what the C# calls. Not built yet.

### The components of the page of Material, and where we are

The list of m3.material.io/components on 2026-12-26. "There" means that the component exists; only the buttons (all that is in this table with that word, and the FAB), the chips and the lists were compared with their tokens yet (`crates/uui-theme-material/ORIGEM.md`, "Buttons against their tokens").

| component | here | component | here |
|---|---|---|---|
| app bars | in the scaffold | menus | there, and the overflow menu |
| badges | there | navigation bar, rail | in the scaffold |
| button groups | there: beside each other, and joined (the segmented button) | navigation drawer | side bar and drawer |
| buttons | there: five sizes, round and square, toggle | progress, loading | there |
| cards | there | radio, checkbox, switch | there |
| carousel | **no** | scroll fields | **no** |
| chips, chip field | there: filter, input, raised, person, with a menu, and a set of them; assist and suggestion are "no longer recommended" (an extra small button) | search | a field only |
| date pickers | one date; **no range, no week** | segmented buttons | there |
| dialogs | there | sheets, bottom and side | **no** |
| divider, lists | there: standard and with a surface for each row, words over a row, people, a button in a row, marks; **no pictures, and rows do not expand (the tree does)** | sliders | there |
| extended FAB, FAB | there: three sizes, six colours | snackbar | there |
| FAB menu | there | split button | there: five sizes, four colours |
| icon buttons | there: five sizes, three widths, round and square, toggle | tabs | there |
| time pickers | **no** | text fields | there |
| toolbars | the docked one | tooltips | there |

### Choices that the page itself gives (read on 2026-12-26)

| component | choice | here now |
|---|---|---|
| progress | flat (default) or wavy; thickness | both shapes; thickness by token |
| buttons | round (default) or square; 5 sizes; `small` with 16 of padding (recommended) or 24 | round and `small` unless the app says otherwise, 16; 24 by the token `md.comp.button.small.leading-space` |
| buttons, a press | 10 % in the tokens; the corners *can* change | a ripple of 10 % over the layer of the pointer, which stays; without the ripple one layer, whose 10 % take the place of the 8 % of the pointer. Only a toggle button changes its corners (Eric, 2026-12-26) |
| buttons, target of a touch | 48 around `xsmall` and `small` "to be accessible" | **the button itself, 32 or 40**: open |
| menus | vertical (recommended) or baseline; colours standard or vibrant; whole or in groups with a gap | **vertical and baseline, by menu** (Eric, 2026-12-26: both); standard, whole |
| lists | expressive (recommended) or baseline; standard or segmented | expressive; standard, or segmented when the app says so |
| chips | outlined or elevated | outlined unless the app says otherwise |
| segmented buttons | "no longer recommended": the connected button group | the connected group |

The other pages are read when their components are compared.

### Order

1. The memory check (done on 2026-12-26, `docs\workflows.md`, workflow M). 2. The one description, with three components in two bindings (done on 2026-12-26; see "One description" below). 3. What exists against its page, the buttons first, and then what is missing. 4. The grid in slices, in `uui-grid`:
   1. rows and columns that come as they are seen (done on 2026-12-26): the source of the data, kinds and formats, widths, shares and sides, resizing, the keyboard from cell to cell, what is told;
   2. sorting and filtering (done on 2026-12-26): by one or more columns, by the user and by the app, with an order of the app for a column; a filter as an expression, a row of fields that
      filter, and a search that marks what it finds; many rows in pieces, so that the window answers meanwhile, with the rows in view first and a panel that tells how much is done when it takes long; or all of it left to the app. The values of a column to
      choose from open from its header (2026-12-27). A bar at the foot tells the filters in words, turns them off and on and clears them (2026-12-28). Not there yet: a menu of the operations of a field, and a message that tells the count of the rows by itself; 3. choosing and copying (done on 2026-12-27): one row, several with or without boxes, or rectangles of cells; the rows are known by a key of the source; Ctrl+C takes them as text. Not there yet:
      HTML in the clipboard, pasting, which comes with editing, and a sum of the chosen cells;
   4. groups and totals (done on 2026-12-27, before the third one: Eric): by one or more columns, by the app or by the user, who drags the headers to a strip, or uses the keyboard; what is open is kept by the values of the groups; sum, average, smallest, largest and count
      of each group and of all the rows. Not there yet: a total that the app works out, a line of totals after the rows of a group, groups by a range of values such as a decade, and the menu of the strip; 5. editing; 6. export.

   Moving columns is there (2026-12-27). Not placed yet: headers in bands, hiding columns, saved state, tree data, details of a row, and the layer for .NET and Delphi. Its specifications are in `.specs` of our `data-grid`. Docking and charts stay out; the ribbon is a package of its own (`ribbon.md`).
