# uui-theme-material: origin

No code was copied. The tables of `src/motion.rs`, and the check mark that is drawn along its line and turns into a dash (`src/draw.rs`, `mark`), are written
again after Apache-2.0 code, whose notice is in those files and whose licence is at the end of this one. So are the waves and the loading indicator of
`src/expressive.rs`; the ripple (`src/ripple.rs`) is written again after BSD-3-Clause code, in the same way;
`tools/morphs.py` is a port, and `src/expressive/morphs.rs` is what it writes. Nothing here is a bitmap, icon or font of another vendor.

## Sources (read on 2026-12-22)

| id | what | version | licence and use |
|---|---|---|---|
| DOC | the token tables that m3.material.io loads | 42.1.24, published 2026-12-04 | public documentation: names and values only |
| PAGE | the text of m3.material.io (components, density, states) | same site build | public documentation: rules and measures |
| WEB | `material-components/material-web` | commit `86a9ab8b` | Apache-2.0: the shadows, movement |
| CMP | `androidx/androidx`, `compose/material3` | commit `3dba9d2e` | Apache-2.0: how the baseline menu and the list are laid out, movement |
| NG | `angular/components`, `src/material/**/_m3-*.scss` | commit `f83e5703` | MIT: the steps of density of single components |
| MCU | `@material/material-color-utilities` | 0.3.0 | Apache-2.0: run once to compute palettes, not a dependency |
| MDC | `material-components/material-components-android` | commit `3271f491` | Apache-2.0: the emphasized curve, what each spring is for |
| OURS | `docs/scaffold.md`, `poc/material-desktop` | working tree | the title bar, the shapes of the last rows |
| UM | universal-material, our components | working tree | BSD-3-Clause, `Copyright (c) 2019 Google LLC` in its `LICENSE` (its `package.json` says MIT): the ripple is written again after it; of the rest, numbers only |

## Tables and behaviour

| what | where | source |
|---|---|---|
| names and values of `md.sys.*` and `md.comp.*`, light and dark | `tokens.rs` | DOC; measures that are not tokens, PAGE |
| palette of the purple seed | `scheme.rs` | DOC, `md.ref.palette.*` |
| palettes of the other five seeds | `scheme.rs` | MCU, `SchemeTonalSpot` of the seed, contrast 0, at the tones the roles use |
| buttons and icon buttons: the five sizes, round and square, the three widths; without a size, `small`, and `xsmall` from the second step of density on | `tokens.rs` | DOC, `md.comp.button.<size>.*` and `md.comp.icon-button.<size>.*`. Segmented buttons take the same two heights: our choice |
| density of the rest: 4 px of height a step, at most 3 steps, text and icons as they are | `tokens.rs` | PAGE; NG for the steps of single components. Row of a list: 56 is DOC, 40 and 36 are steps -2 and -3 of NG (`_m3-list.scss`) |
| menu: rows from edge to edge, square, 8 above and below, corner 4 | `tokens.rs`, `chrome.rs` | DOC and PAGE, the baseline menu (not the newer one with inset rows); CMP |
| layers of 8/10/10/16 %, disabled 10 % and 38 %, focus ring of 3 at 2 outside or 3 inside | `tokens.rs`, `draw.rs` | DOC |
| ripple: soft edge of 64, growth with `cubic-bezier(.19, 1, .22, 1)` in 1080 ms times the 0.3 power of the size, sliding centre, twice the size and a fade of 750 ms after the release, opacity of the pressed state (10 %, Eric 2026-12-26; 20 % in UM), one for each press | `ripple.rs` | UM, `src/ripple/ripple.ts` and `ripple.styles.scss`, at Eric's request (2026-12-23); written again with whole numbers, and the notice is in the file. The fixed 300 ms of a press from the keyboard is its `show-forced`, and the fade after it is ours |
| busy bar and ring: times and curves | `common.rs` | `busy_lines` and `busy_ring` of `uui-theme`, from Flutter; the gaps are those of the bar with a value |
| the two shadows of each level, 30 % and 15 % | `draw.rs` `LEVELS` | WEB, `elevation/internal`: offsets, blurs, spreads |
| navigation bar of 64 with a pill of 56 x 32 | `tokens.rs`, `chrome.rs`, `common.rs` | UM (style sheets) and DOC |
| scrim of 32 % | `common.rs` `SCRIM` | UM, its dialog |
| indicator of a tab (the label less 2 at each side, at least 24), ring of 2 and dot of half the diameter in a radio button, label 2 below the icon of a rail item | `common.rs` | OURS, the mockup |
| title bar 40 on `secondary-container`, round buttons of 32 in cells of 40, 8 from the edge, window corners of 12, contour of 1 | `lib.rs`, `chrome.rs`, `common.rs` | our choice, after a screenshot of a desktop Material window that Eric gave (2026-12-22): the arrangement was read from it, the numbers are ours |
| card of a pane: `surface-container-lowest`, no outline, over `surface-container` | `common.rs`, `tokens.rs` | our choice of roles; same screenshot |
| text of the title bar | `tokens.rs` | DOC, `title-small` |
| `COLOR_*` numbers | `lib.rs` `index` | public `GetSysColor` contract |
| bevel layers of `Part::Edge` | `chrome.rs` | our `DrawEdge` test on the host (Windows 11, memory DC, 2026-12-21; colours told apart by `GetSysColor`): raised 3DLIGHT/3DDKSHADOW outside, BTNHIGHLIGHT/BTNSHADOW inside; sunken BTNSHADOW/BTNHIGHLIGHT outside, 3DDKSHADOW/3DLIGHT inside |

## Movement (sources read on 2026-12-23)

CMP is `compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3`. "Spatial" and "effects" are the springs of the standard scheme.

| what | how | source |
|---|---|---|
| `md.sys.motion.duration.*`, `md.sys.motion.spring.*`: names and values | | WEB, `tokens/versions/latest/sass/_md-sys-motion.scss`; the same values in CMP, `tokens/MotionTokens.kt` and `StandardMotionTokens.kt`. Damping ratios are in thousandths here |
| the emphasized curve, two cubics | | MDC, `motion/res/values/tokens.xml`, `m3_sys_motion_easing_emphasized_path_data` |
| the other curves | | WEB, `internal/motion/animation.ts`; CMP, `tokens/MotionTokens.kt` |
| layer of the pointer and of the focus | 200 ms, `ease`, as `md.ripple.hover.duration` | UM, `src/ripple/ripple.styles.scss`, with the ripple Eric chose. CMP and WEB have 15 ms |
| check box | colours: default effects in, fast effects out; mark drawn and turned into a dash: default spatial | CMP, `Checkbox.kt` |
| radio button | colour: default effects; dot: fast spatial | CMP, `RadioButton.kt` |
| switch | place and size of the handle, which is 28 under a press: fast spatial | CMP, `Switch.kt`; DOC, `md.comp.switch.pressed.handle.width`. The colours go with the place: ours (WEB: 67 ms; CMP: at once) |
| buttons and icon buttons that are toggled | corner: fast spatial; of an icon button, default effects; colour: default effects | CMP, `ToggleButton.kt`, `IconButton.kt` |
| elevated button, card, FAB | shadow in 120 ms, `cubic-bezier(.4, 0, .2, 1)` in and `(.4, 0, .6, 1)` out | CMP, `internal/Elevation.kt`; at the same time all the numbers of the two shadows |
| segments, chips, days | container: default effects in, fast or default effects out; width of a chip: fast spatial, default effects | CMP, `SegmentedButton.kt`, `Chip.kt`, `DatePicker.kt`. The first has no movement of the container of its own: that one is ours |
| tab | label: default effects in, fast effects out; line: default spatial | CMP, `Tab.kt`, `TabRow.kt`. Its front side goes with fast spatial: ours, for the stretch of MDC, `tabs/ElasticTabIndicatorInterpolator.java` |
| item of a rail and of a navigation bar | the pill grows from its middle: fast spatial; colour: default effects | CMP, `NavigationRail.kt`, `NavigationBar.kt` |
| field | colours: fast effects; thickness of the line and label: fast spatial | CMP, `internal/TextFieldImpl.kt` |
| menu, list, tooltip, snackbar | opacity: fast effects; size from 80 %: fast spatial | CMP, `Menu.kt`, `Tooltip.kt`, `SnackbarHost.kt`. There it is a scale; here the container grows in height |
| dialog | 50 px down in 500 ms, emphasized; back in 150 ms, emphasized accelerate | WEB, `dialog/internal/animations.ts`. Its opacity in 150 ms and a scrim of 300 ms (500 there): ours. The container that grows from 35 % is left out |
| drawer | comes with default spatial, goes with fast effects | CMP, `NavigationDrawer.kt`. There the drawer is made wider while the spring is past its end; here it stops at the edge (`uui-core`). Its scrim with default effects: ours |
| expander, branch, group, error of a field, arrows that turn | 200 ms, `ease-out` | UM, `src/collapse/collapse.ts`, `src/expansion-panel` |
| progress bar and ring to a new value | 250 ms, `cubic-bezier(.4, 0, .6, 1)`; 500 ms, `cubic-bezier(0, 0, .2, 1)` | WEB, `progress/internal/_linear-progress.scss`, `_circular-progress.scss` |
| focus ring | grows to 3 in 150 ms, gone at once | WEB, `focus/internal/_focus-ring.scss`. There it goes on to 8 and back in 450 ms more: left out, because every part with a ring would have to be painted again 5 px farther around at each change |
| month of a calendar, place of a scroll | default effects | CMP, `DatePicker.kt`; a scroll that never passes its end: ours |
| label of a button, segment, chip or day that is chosen | with its container; where the two would cross (light to dark, dark to light), at once, when the other colour reads better | ours: in CMP both go in a straight line, and the label cannot be read on the way |
| space before the title of a loose toolbar and after its button | 8, clear of the round corner | ours |
| groups of another tab of a ribbon | lateral: both slide in unison, no fade, no parallax, nothing that bounces; 300 ms, `Curves.ease` | the pattern: `styles/motion/transitions/transition-patterns` and `applying-transitions` of m3.material.io, read on 2026-12-29; the time and the curve: Flutter (BSD-3-Clause, commit `6fb584fd`), `material/constants.dart`, `kTabScrollDuration`, and `material/tabs.dart`, values only |
| width of a side bar, thumb of a slider and its thickness | default spatial, fast spatial | ours; the springs that MDC, `docs/theming/Motion.md`, gives for things of that size |
| which of two colours reads better (`light`, `contrast` in `src/draw.rs`) | contrast in thousandths | the published relative luminance and contrast ratio of WCAG 2; 7/10 of a square and 3/10 of a cube in place of the sRGB curve: ours |
| from enabled to disabled, and back | at once | CMP, `Checkbox.kt`, `RadioButton.kt` |

## Material 3 Expressive (sources read on 2026-12-23)

It was an option of the theme until 2026-12-26; since then (Eric) the theme follows the present page of Material, which recommends all this in the place of the baseline: menus, lists and segmented buttons ("no longer recommended"), pages
`components/{menus,lists,segmented-buttons,progress-indicators}` read on that day. Only the waves of the progress are an option, for that page gives both shapes and the flat one as the default. DOC is here the tables of
the build `2026-12-17_12-20-16` of m3.material.io, version 42.1.24: loading indicator, progress indicators, button groups, common buttons, icon buttons, menus, lists,
navigation rail, sliders. SHAPES is `androidx/androidx`, commit `3dba9d2e`, `graphics/graphics-shapes`.

| what | how | source |
|---|---|---|
| springs | fast .6/800, default .8/380, slow .8/200; those of effects are the same | CMP, `tokens/ExpressiveMotionTokens.kt` |
| loading indicator: sizes and colours | 38 in 48, primary, or on-primary-container on primary-container | DOC, `md.comp.loading-indicator.*`. Dense: 40, ours, in the 24 to 240 that PAGE allows |
| its shapes | soft burst, cookie of 9, pentagon, pill, sunny, cookie of 4, oval; with a value, circle to soft burst | CMP, `LoadingIndicator.kt`, `MaterialShapes.kt`; SHAPES, all of it that these use. Worked out before, as points in pairs: a morph moves each in a straight line, so nothing is lost but the 1/25 of a pixel of the short lines |
| its times | a shape each 650 ms, spring .6/200, a quarter of a turn with each, and a turn of all in 4666 ms | CMP, `LoadingIndicator.kt` |
| waves: thickness, height, amplitude, length | bar 4, 10, 3 and 40, or 20 when busy; ring 4, 48, 1.6 and 15 | DOC, `md.comp.progress-indicator.*` |
| where there is a wave | between 10 and 95 % of the value; it rises and lies down in 500 ms, standard and emphasized accelerate | CMP, `WavyProgressIndicator.kt` |
| how it moves | one wave a second, to the start | CMP, `internal/LinearWavyProgressModifiers.kt`, `internal/CircularWavyProgressModifiers.kt` |
| busy ring | three turns and four quarters in 6 s, arc from 10 to 87 % and back | CMP, `ProgressIndicator.kt` |
| busy bar | its two lines are those of `busy_lines`, from Flutter, as in Material | the 1750 ms of CMP are not used |
| corner of a button under a press | 8, with the fast spatial spring | DOC, `md.comp.{button,icon-button}.{small,xsmall}.pressed.container.shape` and its `corner-size.motion` |
| connected button group in place of the segmented button | 2 between, corners inside 8, 4 under a press, round when chosen; the colours of a filled toggle button | DOC, `md.comp.button-group.connected.*`, `md.comp.button.filled.{unselected,selected}.*`; PAGE, segmented buttons, which says to use it |
| menu | corner 16, `surface-container-low`, 2 around the items, items of 44, icons of 20, chosen on `tertiary-container` with corner 12 | DOC, `md.comp.menus.*` |
| rows of a list | corner 4, 12 under the pointer, 16 pressed, with the focus and chosen | DOC, `md.comp.list.list-item.*.expressive.shape` |
| handle of a slider, in Material too | 2 when it is held or has the focus | DOC, `md.comp.slider.{pressed,focus}.handle.width` |
| rail | 96, or 80 dense | DOC, `md.comp.nav-rail.collapsed{,.narrow}.container.width` |
| ring | 48, or 40 dense | DOC, `md.comp.progress-indicator.circular{.with-wave,}.size` |
| title and headline | the emphasized weight, 500 | DOC, `md.sys.typescale.emphasized.*`; that these two roles take it is ours |

Ours in it: the wave is a sine (CMP has quadratic curves, and a rounded star for the ring); a ring larger than some 100 px has longer waves; all items of a menu
have the corner of the first, the last and the chosen one, because the theme does not know which is which (published: 4 for the others); the rows of a tree and of a
table are those of a list; a line of the busy bar that comes in gets thicker with its length. Still, with less motion, a wave stands as it is, and the loading indicator is the soft burst.

The baseline menu (2026-12-26), for a menu that asks for it: end of `components/menus/specs`, "Menu (baseline)", read on that day: corner 4, entries of 48, icons of 24, 8 above and below, `surface-container`, chosen `surface-container-highest`, icons
`on-surface-variant`, divider `outline-variant`. The table of tokens of that page was not opened: the published values we had for the chosen entry (`secondary-container`) and the divider (`surface-variant`) gave way to its list of colours. Width: 112 at
least and 280 at most there, and ours is at least 120 and has no limit. Dense takes 4 px a step from the entries, which is ours.

The pressed shape of every button and icon button (2026-12-26) is told of all of them, as something a button *can* do; here only a toggle button does it (Eric, 2026-12-26): pages `components/buttons/specs` and `components/icon-buttons/specs` of m3.material.io, "Shape morph", read on that day.

**Buttons against their tokens (2026-12-26).** The oracle is DOC (Eric: a colour and its opacity, always together), and never a picture of the page. Read: `md.comp.button.*` and `md.comp.icon-button.*` of 42.1.24, all sizes, colours and states;
the test `a_state_is_a_colour_at_an_opacity` has 18 looks, plain, chosen and not, in five states and both schemes. What it changed:

- a disabled outlined or text button has a container (`on-surface` at 10 %). `md.comp.button.outlined.disabled.container` has the opacity and no colour of its own, except when chosen: the colour is that of the common set, `md.comp.button.disabled.container.color`.
  An icon button that is standard, or outlined and not chosen, has neither of the two in its set, and stays without one, although the text of its page speaks of a layer of 10 %;
- a filled or a tonal button rises to level 1 under the pointer, an elevated one to level 2, and all go back under a press;
- a filled toggle button that is off is `surface-container` with `on-surface-variant`, not a filled button. The same for an icon button;
- the content of a disabled button is `on-surface` at 38 % **over its container**, and not over the surface. The engine paints a text in one opaque colour, so what is under the button is taken for `surface`: over another background the mix is a little off;
- the label of a large button has the regular weight (400) that `headline-small` publishes, and not the 500 that we gave to our headline role.

Where the page and DOC disagree, DOC is followed: the inner corner of an `xsmall` connected group is 8 there and 4 in the text.

**What is made of buttons (2026-12-26).** DOC of the same day and version: `md.comp.button-group.*`, `md.comp.split-button.*`, `md.comp.fab.*`, `md.comp.extended-fab.*`, `md.comp.fab-menu.*`; keyboard and names, PAGE (`components/{button-groups,split-button,
fab-menu}/accessibility`). From PAGE and without a token: how far the mark of a split button is from the middle (1, 1, 2, 3, 6), the 48 of the smallest joined button, that a square group has outside the corners of its inside and that its chosen button is round on both sides (PAGE, specs, Variants, figure of the connected group; guidelines, "Selected": from square to round; corrected on 2026-12-28), and that an open split button keeps its colour and
only gets a layer; that it is the one of the pointer is ours. The label of the small extended FAB is `title-medium` (16), and was `label-large` (14).

Ours: what a wider button takes from those beside it (half from each, never more than the padding of one); it happens only where things move; the press of a toggle that turns it on or off is the same movement. The actions of a FAB keep to its start when there is no room at
its end, and are a menu when there is none over it. In the baseline of the web PAGE has a menu in their place: here it is what the other themes do.

**Chips and lists against their tokens (2026-12-26).** DOC of the same day and version: `md.comp.chips.*`, which takes the place of the four sets of the baseline, and `md.comp.list.*`; the rest from PAGE (`components/{chips,lists}/{specs,accessibility}`).

- A chip: corner 12, full when it is chosen and 8 under a press, which only one that stays chosen shows (as with the buttons); label of 14 with weight 500; icons of 18; the spaces beside it depend on what is at each end. `chips.hovered.container.elevation` has no colour
  of a container for a chip that is not chosen, so only one that has a container rises. The colour of the raised one is told by PAGE only.
- A row: label of 16, the other lines of 14, the words over it and at its end of 11; corners of 4, and of 16 at the ends of the list; icons of 20; 12 between things. The layer of a chosen row is of `on-surface`, and not of its text. A disabled row has a layer of 10 %, and a
  chosen one 38 % under it, as DOC says. The line between rows is of `outline` and starts 16 from each side; PAGE says `outline-variant`, and DOC is followed.
- Ours: the outline around a list and its corner; the height of a row at each step of density; a radio button, a check box or a switch may be in the row; the names of a set of chips.
- Not here: pictures and films in a row, rows that expand, that are dragged to another place or that are swiped (only in Android, says PAGE).

Not here: floating toolbar, vibrant menus, the gap between groups of a menu. No component of ours asks for them yet. Docked toolbar, navigation bar and slider already have the sizes of Expressive in Material.

## Different from what Material publishes, on purpose

- A piece of the slider track shorter than its round end is that end cut straight, and so is the stop dot: a new value
  changes only what is beside the handle.
- Check box, radio button and switch show a press as a flat circle, without a ripple: a ripple is painted
  again in the rectangle of its part, and the circle is larger; and a press on the label, which is not in that rectangle, would have none.
- A published text token that is a whole style (`md.comp.button.small.label-text`) is three here, one for each part a
  text has: `.size`, `.line-height` and `.weight`. The face is one for the whole theme.
- One focus ring colour and one layer rule for every component.
- Selected rows of lists, trees and tables are square: they share one part.
- Body text is `body-medium` (14), and there is no letter spacing: `TextStyle` has none.
- The shadow curve is our smooth step, not a Gaussian.

## Our choices, to be reviewed

- `md.density` and `md.ripple.*` (`md.ripple.hover.duration` too) are names of ours, and so is every `uui.*` entry of `tokens.rs`: Material has no
  token for them. Among their values: row of a tree 48, of a table 52, column header 56, menu bar 40, status bar 32,
  scroll bar 12, space before the text of a menu 36, side inset 12, side indent 24.
- Steps of the rows of a list: 48 at the first one (NG has 44), and 72/64/56/52 and 88/80/72/68 for two and three lines
  (NG has 64/60/56/52 and 88/84/80/76).
- The window is `surface` and what holds content (`uui.color.view`) `surface-container-lowest`, so that a menu, whose
  published face is `surface-container`, stands out from both.
- The colour roles no part of the theme draws (tertiary, error container, surface dim and bright, background,
  surface tint, the fixed ones) and level 0 are in the table for the app to read; to change them changes
  nothing of ours.
- Which scheme role fills each `COLOR_*` entry and each `ColorRole`.
- The label of a field is above it from the second step of density on.
- With shadows off, a raised surface has a line of `outline-variant`.
- Column header, tree toggle, expander, task pane, breadcrumb, navigation button, tool group, command bar, status bar,
  size grip and scroll bar: Material has none for the desktop; they combine the surfaces, lines and layers above.
- The track of a scroll bar is a see-through layer with the opacity of a hover, so that the highlight of a menu row shows
  up to the edge; with a `COLOR_SCROLLBAR` other than ours it is that colour, whole.
- Inactive title bar on `surface-container-high` with its text mixed towards it; every caption button, close too, shows the
  state layer of an icon button.
- The check, chevron and caption glyphs are our own polylines, drawn after the common shapes of those marks: **prior
  knowledge, to be replaced**.

---

Licence of material-web, androidx and material-components-android (Copyright Google LLC, The Android Open Source Project):

```text
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright 2018-2023 Google, Inc.

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```

Licence of universal-material (its `LICENSE`):

```text
BSD 3-Clause License

Copyright (c) 2019 Google LLC. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## Right to left (2026-12-24)

Ticks and the `?` of the Help button are not turned over; all else is, bevels too (`docs/rtl.md` §5). Sources: a measure of `DrawFrameControl` and
`DrawEdge` on Windows 11, in a memory DC with `LAYOUT_RTL`, and Apple's Human Interface Guidelines, "Right to left". Flutter turns its `help` icon over; one rule for
all themes here.

## Cost of the two shadows (2026-12-25)

Ours, and the same numbers as before (`a_shadow_is_as_dark_as_its_distances_say`): beside a corner the distance of a column starts from that of the one before and what it grew there, a shadow ends where it has no opacity left, and the
division by the blur is a multiplication by its reciprocal, a common algorithm. Prior knowledge: on a processor of the time of Windows 95 a division costs several multiplications.
