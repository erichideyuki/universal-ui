# Origin — uui-docs and docs/site

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository; the page test uses Playwright, installed for
> `poc/web-integracao/tests`.

| What | Source |
|---|---|
| Examples (`src/examples/`), their texts and data | ours; the people, messages and addresses are invented |
| `Stage`, the functions of `web.rs`, the page (`docs/site`) | ours |
| `Stage::in_window` and `Stage::with_text`: the same examples in a window of the desktop (`poc/leitor`) | ours |
| Icons of the example of the ribbon (`src/drawings.rs`) | our own drawings, those of `docs/mockups/ribbon.html`; none is of another product |
| Wallpaper of the window examples (`stage.rs`: gradient, bands and their colours) | ours, drawn so that a translucent frame has something behind it |
| Canvas, pointer, keyboard, clipboard and `IntersectionObserver` calls | public web platform APIs |
| Arrangement of the examples "Notes", "Editor with inspector" and "Cards on one surface" | our design, from Apple's published guidance (Human Interface Guidelines and AppKit reference on split views, side bars and toolbars, read 2026-12-22); the widths are ours, except the inspector's 270 (`NSSplitViewItem`, inspector) |
| `licences.txt`, written by `build.mjs`: the notices of WinUI 3, Flutter and GPUI | the last block of the `ORIGEM.md` of `uui-theme-winui`, `uui-theme-ios` and `uui-view` |
| Tokens as CSS variables (`--uui-*`, `--md-*`), read with `getComputedStyle` | the CSS custom properties standard; the names come from the themes |
| What each `uui.*` token is for, on the Tokens page | the comments of the lists in `uui-theme`, made a table by `build.rs`; the Material roles marked as not drawn are found by `tests/tokens.rs` |
| Roles, states and properties of the accessibility mirror; which role takes which property and what may be inside it (`ALLOWED` and `OWNS` in `site.js`, the tables of `audited` in `test.mjs`) | WAI-ARIA 1.2 (`https://www.w3.org/TR/wai-aria-1.2/`), "Used in Roles", "Inherits into Roles", "Required Context Role", "Required Owned Elements" and "Children Presentational"; written from knowledge of the recommendation, not compared line by line with the page |
| Roles a native `<input>` and `<textarea>` may have | W3C ARIA in HTML (`https://www.w3.org/TR/html-aria/`), same remark |
| Where the DOM focus goes: on the item in tool bars, tab lists, menus and radio groups; on the component, with `aria-activedescendant`, in list boxes, trees, grids and combo boxes | W3C ARIA Authoring Practices Guide (`https://www.w3.org/WAI/ARIA/apg/`), the pattern of each one and "Developing a Keyboard Interface", same remark |
| The arrow of an editable combo box or date field as a button beside the input, out of the Tab order, with the name of the field | the APG pattern of the editable combo box (same link, same remark); its place, a square at the end of the box, is ours |
| No `aria-modal` on the dialog of an example: what is behind it in the example has `aria-hidden`, and the rest of the page stays in use | the APG dialog (modal) pattern, which keeps `aria-modal` for a dialog that blocks everything outside it |
| `aria-labelledby` on the page of a tab and `aria-controls` on its tab | WAI-ARIA 1.2, `tabpanel` |
| Going one step of the engine when the step of the native slider was too small for it; making the examples away from the screen one at a time after the first ones are painted | ours; the first paint and the memory of the engine were measured in headless Chrome on 2026-12-23 and did not grow |
| Reading what the browser changed from the `input` event, composition events, `selectionchange`, `setSelectionRange`, `execCommand` | HTML and UI Events standards; that `execCommand` keeps the history of undo and that a composition arrives as text was measured in Chrome 159 on 2026-12-22 (`test.mjs`: "paste, correction and undo", "an input method writes in the field") |
| Lines of the text area broken where the engine breaks them | our own; measured in Chrome 159 on 2026-12-22 in three themes (`test.mjs`: "lines of a text area break where they are drawn") |
| Text of a combo box without typing as its value | measured in Chrome on 2026-12-21 (accessibility tree over the DevTools protocol) |

Our choices, to be reviewed: examples no wider than 720 to 1080 px, 500 ms and 4 px for a double click, 20 px for a wheel
line, the height range of the token example's sliders and its three accent colours (`0xA83A3A`, `0x3A7A3A` and `0x3A5AA8`,
each with one channel or two above the others, from no palette); a message that appeared stays 10 s in the live region; a
heading of an example is two levels below its own, because the page has two above it.

Prior knowledge, to be replaced:

- that a live region has to be in the page before its text for a screen reader to follow it, that the elements have to be
  under the pointer to be found by place, and that VoiceOver and TalkBack change a native `<input type=range>` with their
  gestures. None was tested here with a screen reader;
- the accents Purple `0x8E44AD`, Green `0x2E8B57`, Orange `0xC8641E` and Graphite `0x697077` of the macOS-like example
  (now in `../uui-platform-web/src/themes.rs`). They were not taken from a source; two of them match named colours of public palettes (Flat UI
  "Wisteria", CSS `seagreen`). They are choices of the page, not part of the theme. Blue is `Macos::ACCENT`, with its
  origin in `../uui-theme-macos/ORIGEM.md`;
- the inks of the example of the ribbon (`src/examples/ribbon.rs`): Red `0xC0392B`, Green `0x2E7D32` and Purple `0x6750A4` match named colours of public palettes (Flat UI, Material). They were not taken from a source, and
  are choices of the example, not part of a theme;
- the shares of the font size used for the ascent (0.93) and the descent (0.24) where the browser does not have
  `fontBoundingBoxAscent` and `fontBoundingBoxDescent` (`docs/site/site.js`).

The random numbers of `tests/kept_layout.rs` and `tests/motion.rs` are of a common linear congruential generator; its two constants are prior knowledge.

Pixels (2026-12-23): the page keeps no image in the engine. `uui_paint` hands strips of one buffer, shared by all the
examples, to `page.put`, which puts them on the canvas (`putImageData`, HTML standard). The desktop behind a window is
drawn again for each paint, and put back pixel by pixel outside the rounded corners.

Movement (2026-12-23): `prefers-reduced-motion` is read with `matchMedia` and followed by its `change` event (Media Queries 5, CSSOM View). The example "What moves", the picker and the
list of switches are ours.

Moving what scrolls (2026-12-24): `drawImage` with a canvas, `globalCompositeOperation`, `imageSmoothingEnabled` and the events `contextlost` and `contextrestored` of the canvas are of the HTML standard,
written from knowledge of it. That Chrome copies the whole canvas when it draws itself in memory is what the times suggest (`docs/tecnica-de-desenho.md`, section 7.1); only the times are used. That some browsers change
what `getImageData` answers is prior knowledge, and only a reason not to use it. The two constants of the random numbers of `test.mjs` are
those of a common linear congruential generator, prior knowledge. `Browser.crashGpuProcess`, in
the test, is of the DevTools protocol.

From right to left (2026-12-24), after `docs/rtl.md` section 6: the control Direction, the examples `hebrew` and `arabic`, and the elements over them. The sentences of both, and of the tests, are ours, written by a machine and not read by a
speaker of either language. `getComputedStyle`, `dir`, `lang` and `text-align` are of the HTML standard and of CSS. Prior knowledge: that browsers count the `scrollLeft` of what goes from right to left in three ways (the page finds out which with a
field, and does not ask for the version), and that `dir="auto"` on a `textarea` gives each paragraph its own direction. Only Chrome 159 was tried, and it counts below 0. There, setting 1 in a field from right to left with Latin letters reads
back 1 although nothing scrolls, so the page sets -1 to find out. Our choice: the desktop behind a window is not turned over, being a picture.
`MutationObserver`, by which the page follows a change of `dir` in the document or its body, is of the DOM standard.
