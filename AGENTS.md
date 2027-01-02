# Universal UI

A lightweight engine, in Rust, for building cross-platform applications that run from Windows 9x onwards, including
on old and weak hardware, and on the web. First consumer: the UniversalBox configurator (`..\universal-box`,
`docs\configurador\`). Long-term goal: replace `D:\Projects\universal-material` and `D:\Projects\data-grid`.

Marks used below: **[D]** Eric's directive; **[P]** proposal not yet approved.

## Working rules

- Code, identifiers, public API, file and folder names, and specs are in English (2026-12-05); what is still in
  Portuguese migrates gradually (this file was migrated on 2026-12-15). Conversation with Eric is in Brazilian
  Portuguese.
- Commit only when Eric asks.
- Work follows workflow F in `docs\workflows.md` (plan, sceptics, implement, sceptics, test on hosts).
- `CLAUDE.md` only imports this file (one line, `@AGENTS.md`). Always edit `AGENTS.md`.
- No bitmap, theme, icon or font from another vendor goes into the repository. Operating-system themes are our own
  design, from scratch (same rule as the UniversalBox, `docs\projeto\18-visual-dos-controles.md` §3). [P]

## Directives [D] (2026-12-02)

- **Targets:** Windows 9x onwards, the other desktops, mobile and web. A single Rust codebase, with packages for
  other languages (Node, C#, Java...).
- **Lightweight:** a few MB compiled and low memory use. There are test milestones on old OSes (frequent, on modern
  hardware) and on simulated old hardware (less frequent).
- **Themes:** the look of each operating system is a theme, plus Material Design 3. Any theme runs on any system.
- **Native theme:** optionally, the theme reads the host environment: title bar colour, high contrast, light or
  dark, animations on or off, motion preference. This applies on the web too.
- **Host scale and fonts:** the system display scale, the font size chosen by the user and similar settings are
  respected.
- **Browser compatibility:** on the web, the floor is broad, on the order of Bootstrap's (cited as an example, not
  as an exact number). A web platform feature the library needs may raise the floor (the form-associated case,
  below). What is not allowed is a floor of "recent browsers only" because of Wasm or the toolchain: Wasm stays
  restricted to WebAssembly 1.0. "Old platform" applies to desktop, not to the web. The Universal Office floor
  (current browsers only, `D:\Projects\OfficeNext\README.md` §Browser support) is not enough.
- **Frame:** on desktop, the window frame is drawn by us.
- **Layout:** the Material Design 3 layout structure is the base.
- **Tokens:** layout tokens follow the Material 3 model; on the web, they are CSS variables.
- **Components:** every component of universal-material and data-grid will be implemented, with the API designed
  from scratch.

## Structure and the boundary with the personality [P] (2026-12-08)

- **Crates in `crates\`, prefix `uui-`.** The boundary with the UniversalBox personalities is three `no_std` crates,
  without `unsafe`:
  - `uui-scene`: the `Target`, the tier-0 primitives;
  - `uui-theme`: the `Theme`, which paints the chrome by part and state;
  - `uui-text`: the `TextEngine`.
- **Who owns what:** the personality owns what the program observes; universal-ui owns the chrome pixels and the
  text rasterization.
- Contract, crate structure and workflow F at this boundary: `docs\estrutura-e-fronteira.md`.
- The short list for the Win32 implementers' prompts: `docs\regras-para-a-personalidade.md`.
- Pipeline and renderers (banded software, GPU) and the measurement plan: `docs\tecnica-de-desenho.md`.
- **XP theme [D] (2026-12-08):**
  - Luna is out, because no Microsoft visual resource may be used;
  - the default is a "modern XP-like", our own design, that fits an i586 with 16 MB. It covers everything, from the
    frame to the controls, menus, taskbar and Start, because the controls are protected too. No bitmap, shape
    or exact colour from Luna; our own icons and wallpaper. The dimensions are those of the original controls
    (2026-12-22, same for the 7-like), each with an allowed source or marked as ours. Specification:
    `docs\tema-xp-like.md`;
  - a user-supplied `.msstyles` is supported as a theme source, read at run time and never versioned, not even as a
    test. The format comes only through the bridge (`..\universal-box\docs\plataformas\xp\`).

  Details: `docs\estrutura-e-fronteira.md` §3.6 and `docs\tecnica-de-desenho.md` §3.7.
- **Era themes validated in mockups [D] (2026-12-08):** `docs\mockups\xp-like.html` and `docs\mockups\7-like.html`,
  self-contained HTML.
  - **XP-like:** the mockup follows `docs\tema-xp-like.md`. The last title button ends on the client area line,
    without crossing into the border.
  - **Modern 7-like**, specified in `docs\tema-7-like.md`, our own design:
    - a light sky-blue glass frame in four levels (blurred on the GPU, translucent without blur, opaque, and no
      effect);
    - buttons with a two-tone gloss;
    - title buttons as a loose group, centred on the title and aligned with the client area (the strip attached to
      the top was dropped as the most recognisable trait of the original);
    - checked check boxes and radio buttons filled with blue.
  - **The UniversalBox has no desktop, taskbar or Start:** program windows appear as windows on the host.
  - **Open:** 7L6 to 7L10 in `tema-7-like.md`, among them the host compositor for the glass and the check by the
    dirty side.

## References

| path | what it has |
|---|---|
| `docs\workflows.md` (this repository) | workflow F, this library's own flow: roles and models, sceptics, per-artefact testing, host matrix, performance track and commit gate |
| `docs\aprendizados.md` (this repository) | what the POCs measured and what remained open; starting point of the spec |
| `docs\temas.md` (this repository) | host, control theme and frame as separate choices; the common components; each platform's conventions and host mode |
| `docs\accessibility.md` (this repository) | how accessibility works on the web and on Windows, what NVDA reads, what an app has to do, and the known gaps |
| `docs\tokens.md` (this repository) | the tokens an app can change: names, values, priority, CSS variables, density and ripple |
| `docs\motion.md` (this repository) | how things move: the settings and their order, how a component moves something, how a theme says how, the pace of the frames, cost |
| `docs\native-comparison.md` (this repository) | our themes against the native controls of Windows 11 and Windows 95 in the same scenes: ratios, how to run it, where we are slower and why |
| `docs\windows-95-host.md` (this repository) | windows all ours from Windows 95 on (`uui-platform-win9x`), the mail program that shows them, and what they take on a real machine |
| `docs\x11-host.md` (this repository) | windows on X11 (`uui-platform-x11`, `uui-text-freetype`), a compositor, and glass over what other programs show (`uui-glass`), on Windows 95 too |
| `docs\rtl.md` (this repository) | text and windows from right to left: the mirror at the door of `Ui`, order and joined letters, keys, themes, hosts, tests, cost and what stays out |
| `docs\styling.md` (this repository) | boxes styled in the code with chained methods (`uui-view`): what there is, states, accessibility, cost and what is left out |
| `docs\scaffold.md` (this repository) | the scaffold model: panes, `scaffold-spacing`, appbars in rows and columns, title bar and rail toggle; examples and open questions |
| `docs\drawing.md` (this repository) | drawing by program (`uui-paint`, `Canvas`): shapes, letters and pictures of the app, equal on every host |
| `docs\ribbon.md` (this repository) | the ribbon and the movable toolbars it collapses into: behaviour, how it is built, contract with the themes; the approved mockup is `docs\mockups\ribbon.html` |
| `docs\site\` (this repository) | documentation page with live examples of every component in every theme; how to build, serve and test it: `docs\packages.md` §6 |
| `docs\wrappers.md` (this repository) | entry into existing ecosystems: thin wrappers, the embedding API, per-host fitting and host content inside our components |
| `bindings\delphi\` (this repository) | the controls for Delphi 7 and Lazarus, over those of the VCL; `README.md` |
| `bindings\winforms\` (this repository) | the library for .NET Framework 4.8 and .NET 10 over `uui.dll` (`crates\uui-capi`, C interface in `include\uui.h`), its demo and tests; `README.md` |
| `poc\leitor\` (on disk only) | the examples of the documentation in a real Windows window, over `uui-platform-win32`, and the accessibility test |
| `poc\scaffold\` (on disk only) | the scaffold engine (`scaffold.js`), the page with the situations in the style of the M3 grid (`index.html`) and the live Mail app in a resizable window (`live.html`) |
| `poc\temas-desktop\` (on disk only) | canvas mockup of the same app in each system theme, with a separate frame and a simulated or detected host; the screen is built by the scaffold engine (page at `/temas-desktop/`, the server serves `poc`) |
| `poc\material-desktop\` (on disk only) | canvas mockup of "Material for desktop" (reference Material 3, Lite and super-dense); the compiled version is `material.exe` in `poc\janela` |
| `poc\web-integracao\` (on disk only) | POC of the canvas with Vue, React, Angular, server HTML and floor browsers; results in its `README.md` |
| `poc\w95\` (on disk only) | the engine in a real Windows 95, in an emulator at the speed of a 486, a Pentium 100, 166 and 233: what may move there, who tells the frames, what costs the most, and what a host for 9x has to do; the measures are in `docs\windows-95.md` |
| `poc\signals\` (on disk only) | POC of a signals runtime in Rust: time and memory on a heavy screen, and the survey of GCs in Rust |
| `poc\janela\` (on disk only) | POC of our own desktop window (Win32 with the 95 API), with the visuals and frame ported from the box; `material.exe` builds the screen with the scaffold engine in Rust (`src\layout.rs`) and, on Windows 11, can ask WinUI 3 for the common controls (`src\winui.rs`); `configurator.exe` is the UniversalBox configurator built on this engine; its `README.md` says what came from where |
| `D:\Projects\poc-flutter-canvas` | POC of the canvas + Wasm engine against HTML and Flutter; measurements in `CLAUDE.md` and in `docs\` |
| `..\universal-box\docs\configurador\README.md` | the first consumer's screens; §10 and Q-29 to Q-31 cover the host floor and the screen technology |
| `...\universal-box\docs\projeto\08-hosts-antigos.md` | 9x constraints, Rust on 9x, the Tiny Core i586 test machine |
| `...\universal-box\docs\projeto\18-visual-dos-controles.md` | visuals per Windows version; frame and controls as separate choices |
| `D:\Projects\universal-material` | the current M3 components (Lit), tokens in `scss\`, Angular and React packages |
| `D:\Projects\data-grid` | the current `<u-grid>`, `API.md` and `.specs\` |

**Proofs of concept [D] (2026-12-24):** `poc\` is not in the repository (`.gitignore`), only on disk. Nothing in the repository may need it to build or to be tested; what one of them
measured goes to `docs\`. Documents and `ORIGEM.md` files still name them as the place something was tried or came from.

UniversalBox code that already covers part of what this engine needs (2026-12-02):

| path in `...\universal-box` | what it is |
|---|---|
| `ui\core` (`ubox-ui-core`) | the configurator logic, without UI; it is this engine's consumer |
| `personality\win16\src\user\visual.rs`, `frame.rs`, `menutrack.rs` | drawing of the 3.11, 9x and 10/11 visuals, the 3.11 frame and the menus |
| `drivers\host\windows\client`, `drivers\host\linux\client` | window, input and surface on Windows and X11 (runs on i586) |
| `docs\configurador\prototipo-iced`, `tools\vm32\sonda-iced` | screen prototype in iced and the memory probe on the emulated Pentium |

The `universal-box` has its own clean-room rule (its `CLAUDE.md`). From here, read only the clean side's
documentation and code.

## Approved decisions

- **Licence (2026-12-05):** MPL-2.0, without the "Incompatible With Secondary Licenses" notice. The official text is in
  `LICENSE`, and the manifests (`Cargo.toml`, `package.json`) declare `MPL-2.0`. Reason: not to prevent anyone from
  publishing an app that uses the library.
  - **Third-party code (2026-12-08):** from another UI library or any other project, it is copied or ported only
    under a licence compatible with MPL-2.0 (MIT, Apache-2.0, BSD, MPL; WinUI 3 is MIT, GPUI is Apache-2.0), with the
    notice and attribution kept in the file and in ORIGEM.
  - **Incompatible or unclear licence:** it does not go in (Slint is GPL-3.0/Royalty-free/commercial: design study
    only, no copying). Wine (LGPL) and Darling (GPL) may be read, but never copied or ported here.
  - **New dependency:** only with a compatible licence.

  Workflow F's sceptics review this (`docs\workflows.md`).
- **Forms on the web (2026-12-02):** the controls are form-associated custom elements (`ElementInternals`), without a
  hidden native input. This raises the web floor to Chrome 77, Firefox 98 and Safari 16.4 (where `ElementInternals`
  exists), which is accepted.
- **Text field on the web (2026-12-03):** the exception to the rule above: it keeps a real editable element inside
  (`<input>` or contenteditable), and we paint around it. Without it, NVDA announces the field but does not follow
  the caret or selection (measured in `poc\web-integracao\README.md`), and there is no virtual keyboard, IME or
  autofill. Checkbox, radio, switch, slider and select stay form-associated only.
- **Everything is drawn by us (2026-12-02):** including what opens over the screen, such as the select list.
  universal-material's `u-select` is the reference, on mobile too; in the worst case, behaviours of the native mobile
  select are replicated.
- **Native theme: the system lends the appearance, never the behaviour (2026-12-03):** in host mode, a theme may ask
  the desktop toolkit in use to draw primitives or whole components. The native component is created off-screen, we
  dictate its state and copy the image. Focus, keyboard, accessibility, measurements and alignment remain ours, the
  same on every platform. A live native widget in the window, with system behaviour, is ruled out: it would require
  testing keyboard navigation on every platform. On Windows 11, the painter is WinUI 3 when a runtime is installed;
  otherwise, the Win32 `uxtheme` primitives. Details and per-host coverage in `docs\temas.md` §6.1.

## Dimensions, scale and tokens [D] (2026-12-22)

- **Dimensions:** the controls of a system theme have the original dimensions of their system. The XP-like and the
  7-like take the dimensions and keep our own drawing. What has no allowed source is marked as ours and asked of the
  dirty side (request 023).
- **Centring:** text, the dot of a radio button, ticks and arrows are never off centre, at any scale of the system or
  the browser.
- **Tokens:** the layout is customised by tokens, as in Material 3. The Material theme follows the updated tokens of
  Material's documentation, under their published names. Guide: `docs\tokens.md`.
- **Speed:** hover and clicks stay fast on a loaded machine, because the goal is weak hardware.

## Material for desktop [D] (2026-12-03, changed on 2026-12-22)

- There are only two levels: **Material** and **Material dense**. The lite version is gone.
- **The theme follows the present page of Material** (2026-12-26, replaces the option Expressive of 2026-12-23): what that update brought is the default. Progress in waves is an option, with or without dense; neither may become a theme of its own.
  Where the page gives a choice, it is listed and Eric decides (`docs\packages.md` §7).
- For buttons, density only picks which published size is the default: `small` (40), or `xsmall` (32) in dense. No size
  that Material does not publish, such as 28.
- Buttons have the M3 variants (filled, tonal, outlined, text). [P] They have the published full corner, replacing the
  earlier "radius smaller than the full corner", because the theme now follows the tokens.
- **The oracle is the tokens** of the page, a colour always with its opacity, and never a picture of it (2026-12-26). What they do not have comes from the text of the page, and is written down.
- Material has the ripple, at the 10 % of the pressed state and over the layer of the pointer, which stays. Without it there is one layer, and the pressed state takes the place of the pointer's (2026-12-26).
- Only a toggle button changes its corners under a press (2026-12-26).
- Menus are both of the page (2026-12-26): the vertical one, with its 2 px around the highlight, is the default, and an app asks for the baseline one menu by menu, where the hover touches the edges of the container, in dense too.
- Expensive effects (rounded corners, for example) have a low-resolution parameter.

## Text area [D] (2026-12-30)

- It has the height of its lines whatever room there is, and takes the room only when asked: a share with `grow(1)`, or all of its container with `fill()`.

## Platform themes [D] (2026-12-03)

- Material adapts to the platform theme: the Material components are written on top of common desktop components,
  and each theme draws them (on 9x the filled button is the default raised button, on macOS the blue button). This
  replaces the earlier "the same in every theme" and "in Material colours"; Material 3 is one theme among the others.
- **The screen arrangement is what the developer defined (2026-12-03, replaces that morning's "the host layout must
  work"):** there is no platform layout; the engine does not change the screen arrangement or the component per
  platform. Deciding what a card becomes on Windows is not the library's call. When a requirement asks for a
  different arrangement per platform, a per-target resource substitution mechanism comes in, in which the developer
  decides what becomes what and in which situation. The platform layouts the mockup once had were removed.
- **Host conventions that are not arrangement follow the host (2026-12-03), unless the developer overrides them:**
  where the menus go (global bar on macOS, main menu on GNOME, a bar in the window elsewhere), the dialog shape and
  the button order, ⌘ or Ctrl in shortcut text, where the preferences go. If the developer puts the menus in the
  window on macOS, the global bar holds only the app menu, somewhat useless, as happens in Wine.
- **Windows 10/11 is Win32 (2026-12-22):** one theme for both, with the look of the common controls; text
  boxes are those of Windows 11 (light sides, a line at the foot). WinUI 3 is a theme of its own, ported from the vendor's
  MIT repository. The iOS theme is ported from Flutter's Cupertino (BSD-3).
- Content (list, detail) always stands out from the window background, with a card or not; the rail takes the
  background colour, not the "view" colour. Exception: a theme with its own sidebar, such as macOS, draws the rail
  inside it (`docs\temas.md` §3.3).
- The macOS theme is macOS 27's (Golden Gate), not 26's (Tahoe): sidebar up to the window edge, without the floating
  panel with a shadow (`docs\temas.md` §3.2).
- The frame style is configurable separately from the control style, and the window buttons (design and side)
  belong to the frame: the macOS frame keeps the traffic lights on the left on a Windows host too
  (`docs\temas.md` §2.1). Having the background colour come from the control theme, including on the thick border of
  the 9x frame, is a proposal [P], with Eric leaning towards it.
- **Unified title bar (2026-12-03, rule of 2026-12-22):** the panes reach the top of the window and the window title disappears; the
  sidebar button follows the scaffold (`docs\scaffold.md` R1 and R2). It applies to
  every frame from Windows 10/11 on, except when a window button would be over a card: that never happens, and the frame then
  has a title bar of its own. macOS merges more often only because its buttons are on the other side. From Windows 7 down
  the title bar is never merged (`docs\scaffold.md` T3 and T4). With the menus in the window, the frame does not change at all (strip, background, window
  buttons, no divider): the strip carries the menu bar, the appbars move down to the next row, and the rail and the
  sidebar start below the menu bar. The separate macOS bar has the title centred, without an icon and without a line
  below (`docs\temas.md` §2.1).
- The proposed architecture [P], not yet approved: host, control theme and frame as separate choices; layers
  app → frame → common components → theme → host. Details in `docs\temas.md`.

## Scaffold [D] (2026-12-03)

- Panes have a `background`, transparent by default (token, hex, semantic colour or `card`).
- **Spacing (2026-12-04):** a single measurement, `scaffold-spacing` (S), instead of gutter and margin.
  - Every pane has a body with S padding on the sides and bottom, and on top too when an appbar from outside the
    card runs through its column. There is no gap between panes.
  - The first pane without a card that has the same colour as the rail is inset by S underneath it.
  - Where there is a card, the gap is S. Two neighbouring panes without a card and with the same background: the
    second is inset by S, so there are not 2 S between the contents.
  - The card body has S padding on all sides.
  - On medium screens and up, the card sits S from the bottom and from the window edge beside it; on the rail side,
    it touches the rail.
- The card wraps the pane and its appbars (`colspan` does not cross it) and disappears on small screens. A window
  button is never half over a card (2026-12-22); on macOS, closing the side bar moves no card, and the buttons go whole into
  the bar of the first one. An appbar declared `above` stays out of the card, in the row of the window
  buttons, and the cards start below it. Each theme says how the card stands out: in Material, by colour and without outline.
- Appbars outside a card live in the pane area, a grid: rows on top, columns aligned with the panes (`colspan`,
  `colskip`, `rowskip`); by default, each takes only its own column. Every appbar has S padding on the sides. They
  are transparent and have `start`, `center` (flex) and `end`. An appbar outside a card with a colour paints the
  whole row, up to the window edges, underneath the window buttons; inside the card, the colour fills the whole card.
- A row matches the height of the appbars and the window buttons. In the unified bar, the first row (or the menu
  strip, if the menus are in the window) is at least 56 high, and the window buttons at most 48 (2026-12-04). In a
  row taller than them, they sit at the top on Windows 10/11 and Linux (with the frame margin) and centred on macOS.
- The rail toggle leaves the rail only when the rail is closed, moving to the start of the first appbar. On macOS,
  with the sidebar open, it sits at the end of the sidebar strip, on the appbar row.
- **Split view (2026-12-30):** `SplitView` divides an area in two sides: which one is fixed and which takes the rest, whether the user may move the division, and what is between them (nothing, space, a line, a border, a grip) are
  the app's to say. The panes of the scaffold are made wider or narrower by the same code (P12). A side panel is a pane, and no component of its own.
- **A status bar is a container (2026-12-30):** the library draws its look and its height; the app puts in it what it wants, placed with the boxes of `uui-view`.
- **A tab is not a container (2026-12-30):** it tells the app of two clicks, of its menu and of where it is, and a name is edited in a field that the app opens over it.
- Rules, examples and the still unanswered questions are in `docs\scaffold.md`.

## Repository and packages [D] (2026-12-09)

- **One repository (monorepo), in packages by layer:** foundation, engine, themes, components, documents and the
  `universal-ui` facade. At the root there is a cargo workspace (closes FR7 in `docs\estrutura-e-fronteira.md`) and
  an npm workspace, for the bindings.
- **Components grouped by area:** `uui-controls`, `uui-inputs`, `uui-pickers`, `uui-lists`, `uui-navigation`,
  `uui-overlays`, `uui-surfaces`, `uui-grid` and `uui-grid-export`. The facade enables one feature per area.
- **Material is a theme, not a set of components.**
- **The grid lives in the monorepo,** in its own packages.
- **The XLSX and PDF writers** come from `D:\Projects\data-grid` as crates with no UI dependency, used by the grid
  export.
- **Bindings generated from a component manifest** remain a proposal [P].
- Tree, per-component map, market comparison, open items PK1–PK10 and what is built so far: `docs\packages.md`.

## Ecosystems [D] (2026-12-04)

- **No new ecosystem:** the library joins the existing ecosystems as a piece.
  - On the web, it comes in as a custom element, which already covers Electron.
  - In other languages and toolkits, it comes in through thin wrappers. The candidates mentioned are WinForms (.NET),
    Flutter, React Native and Qt.
- **Host content:** the host may draw inside our components (its widgets in our slots).
- Per-host fitting, the embedding API and the open slot questions are a proposal [P], in `docs\wrappers.md`.

## Styling, weak hardware and the first wrapper [D] (2026-12-23)

- **Chained styles:** the library has the Tailwind-like model of GPUI (Apache-2.0, ported with its notice): `uui-view`,
  `docs\styling.md`. The API is a first version, open to review.
- **Rendering for weak hardware:** no buffer of the size of the window, and no layout or paint of what did not change. Slint
  is looked at only through its published documentation. Measures: `docs\tecnica-de-desenho.md` §7.1 and `uui-bench`.
- **Speed against native [D] (2026-12-24, changed on 2026-12-25):** the native controls are the yardstick (our w9x theme against the classic ones), and a slowness that the user sees is a fault. A difference that is only measured is accepted: Eric
  prefers it to complex adapters. On Windows 11 we are not slower and stay so; on Windows 95 we are, and nothing more is built for it. Material may be a little slower than our other themes, for its shadows. Simulations of a 486 or a
  Pentium 100 are paused. Measures: `docs\native-comparison.md`.
- **No flicker [D] (2026-12-25):** what is on the screen never shows a step of a paint, in any host or theme, whatever the gain in speed.
- **No GDI renderer [D] (2026-12-25):** tried and dropped, with its adapter. The strips of `uui-render-soft` draw on every system; Windows only makes the images of the letters, takes the strips and moves pixels. Why: `docs\tecnica-de-desenho.md` §3.2.
- **Right to left** (2026-12-24) is always part of the library, never an option of the build (2026-12-25), with the size it costs: `docs\rtl.md`.
- **Windows Forms** is the first wrapper: `bindings\winforms`, over the C interface of `crates\uui-capi`.

## Delphi 7 [D] (2026-12-26)

- **The source of the VCL may be read,** from Eric's own copy of Delphi 7, and only to write the Delphi components. It is
  proprietary, and this is an exception to the rule on third-party code above.
- **Allowed:** to read it, to descend from its classes, and to use the same public names of properties, events and methods.
- **Not allowed:** to copy or translate the body of a method, or to bring a file of the VCL here, changed or not. The same goes
  for its resources (`.res`, `.dcr`, bitmaps, texts).
- **It stays in the wrapper:** the components live in `bindings\delphi`. What was read there is no source for the engine, the
  themes or the UniversalBox.
- **Record:** the units that were read are listed in `bindings\delphi\ORIGEM.md`, by name. Before a commit, a sceptic compares
  the wrapper with those units, looking for passages that are alike.
- **Now without Delphi 7** (Eric, 2026-12-26, after the points above): the components are written and tested in Lazarus, in Delphi mode, and what Delphi 7 needs is written from what we know of it. As they are a thin wrapper, the
  source of the VCL and the virtual machine were not needed. What stays to be proved there is in `bindings\delphi\ORIGEM.md`.
- **Virtual machine:** `uui-delphi7` (VirtualBox, `E:\uui-vms`), a clone with the snapshot `xp-clean`. It is there to build and
  test our components, never to study the original system. `wbx-oracle-xp` is the reference of other tests: do not use it.

## Components of Material and the grid [D] (2026-12-26)

- **All the components** of `universal-material` and of `data-grid` are implemented, with the states and variants that Material has and `universal-material` lacks. Our Rust API is our own, and those of
  Windows Forms, Delphi and what comes later are as natural as they can be on each platform.
- **The oracle is the page of Material** (m3.material.io), read when the component is planned and never from memory. Flutter (BSD-3, with its notice) may and should be a base too.
- As far as it can be, each component is also fitted to the other themes, in harmony with them.
- They are no copies of Windows, so their work follows workflow M (`docs\workflows.md`) and not F.
- **Memory:** every component passes the leak check (`docs\workflows.md`, workflow M).
- **Delivery in editions and pieces:** `docs\packages.md` §7.
- **.NET:** Framework 4.6.2 at least, and .NET 10; 2.0 to 4.0 are out (2026-12-26).
- **In the place of the original controls:** a program changes from `TEdit` to ours with a replace-all in the `.pas` and in the `.dfm`, and it compiles and behaves; the same for Windows Forms. Ours may have more properties. What goes in the property box is judged with care:
  only what is chosen while a screen is designed; the rest is for the code. Details: `docs\packages.md` §7.

## Looks for every theme together [D] (2026-12-28)

- Decided on a mockup with eight systems, in `docs\looks.md`: the kinds of button, the switch, the navigation, the chips, the
  cards and the data grid. A control that existed in a system keeps its look there; a list too.
- The default button is `Standard`, the one of the system. Elevated follows Material in every theme; filled, tonal and
  outlined are flat; icon buttons have no elevated one.
- A switch is never drawn as a check box.

## Ribbon [D] (2026-12-28)

- **One description, two forms:** the ribbon collapses into toolbars that the user moves as in the old Office. A group is a toolbar, and the tabs become a bar of menus with every command.
- In the themes of Win32 the ribbon is always one surface with the chosen tab.
- In WinUI its tabs are text with a mark under the chosen one, as in the mockup, and not cards; in Material there is no line under them (2026-12-29).
- In WinUI the mark goes from tab to tab and the groups change with a movement, as in Word; Material, macOS and iOS have each the version of its own system. In Material the ribbon has the square buttons, not the round ones (2026-12-29).
- 3.11 and 9x have the toolbars of Word 97, measured on two captures from Eric; no icon of it is used.
- A list may be drawn by the app (fonts, styles), in both forms. A tab or any command may open a screen of the app, in both forms.
- Locked, the handles go and the toolbars of a row are one.
- Details, and what is still **[P]**: `docs\ribbon.md`.

## Universal Office [D] (2026-12-29)

- Universal Office (Write, Sheet, Slides) is a consumer of this library. Its ribbon is painted by it: `crates\uui-web` and `bindings\web` are the module and the JavaScript host.
- **Goal:** Office is drawn whole by us. On the desktop it is native, without Electron; on the web everything is on the canvas but the content of the slots, which is of the host page.
- How the slots work is shown to Eric before it is built.

## Motion [D] (2026-12-23)

- The macOS, iOS, Material and WinUI themes have the animations of their components. Each kind of animation, and all of them, can
  be turned on or off; the default is "auto", which follows the motion preference of the operating system or browser.
- **One engine:** the pace of the frames (rate of each monitor, limit of cost on a slow machine, hidden windows) is decided by the
  same engine that animates (`Pacer`, in `uui-core`), for every animation and every host. A host only tells it facts.
- Model, tokens and cost: `docs\motion.md`.

## Open

Nothing more of the architecture is decided beyond the directives and decisions above. The pending decisions (web
rendering, API model, text, customisation, theme list and per-platform floors) are under discussion with Eric;
record each one here when he approves it.
