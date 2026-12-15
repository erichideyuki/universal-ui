# Repository and package layout

State: **[D]** approved by Eric on 2026-12-09 (the division below), except where a line says **[P]**. Nothing here is
built yet; the crates that exist today are `uui-scene`, `uui-theme`, `uui-text` and `ubox-ui-era`
(`estrutura-e-fronteira.md` §4 has the engine and boundary crates in detail).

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
│  │                uui-theme-material · uui-theme-host · uui-theme-msstyles
│  ├─ components ── (section 3)
│  ├─ documents ─── xlsx · pdf                                   (no UI; names open)
│  └─ universal-ui                                               (facade: re-exports, one feature per area)
├─ bindings/        web (custom elements) · react · angular · vue · later node, c#, java
└─ docs/ · poc/ · tools/
```

A layer depends only on the layers below it. The UniversalBox personality uses the foundation and the themes and
never the engine (`estrutura-e-fronteira.md` §1).

## 3. Component packages

| package | components | comes from |
|---|---|---|
| `uui-controls` | button (filled, tonal, outlined, text; icon button and FAB as variants), icon, badge, checkbox, radio, switch, slider, progress, tooltip, scrollbar, label | universal-material: button, icon, badge, checkbox, radio, switch, slider, progress; new: tooltip, scrollbar, label |
| `uui-inputs` | field (the shared base of the fields), text field, text area, button field, select, chip, chip field, search, typeahead (combobox) | universal-material: field, text-field, text-area, button-field, select, chip, chip-field, search, typeahead |
| `uui-pickers` | calendar, date picker; later time picker, color picker | universal-material: calendar, datepicker |
| `uui-lists` | list, the virtualizer (scrolling over many items), tree view | universal-material: list; the virtualizer comes out of data-grid and is shared; tree view is new |
| `uui-navigation` | scaffold (panes, appbars, rail; `scaffold.md`), app bar, navigation rail, navigation bar, drawer, tab bar; later breadcrumb | universal-material: scaffold, app-bar, navigation, navigation-rail, navigation-bar, tab-bar |
| `uui-overlays` | the layer system above the screen, menu, overflow menu, dialog, snackbar, popover | universal-material: menu, overflow-menu, dialog, snackbar; the select's list also opens in it |
| `uui-surfaces` | card, expansion panel, collapse, divider | universal-material: card, expansion-panel, collapse |
| `uui-grid` | row model, columns, data source, paging and infinite scrolling, sorting, filtering, grouping, summaries, tree data, selection and cell ranges, keyboard, editing, bands, fixed and full-width rows, header menu, toolbar and context menu, templates, saved state, i18n | data-grid: `row-model`, `data`, `features`, `state`, `render`, `grid-i18n` |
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
| PK3 | when the npm workspace and the first binding start (after the first components exist) |
| PK4 | if a paid tier ever exists (grid pro, charts, scheduler): split it as MUI X or AG Grid Enterprise do |
