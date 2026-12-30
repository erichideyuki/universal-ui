# Accessibility

What assistive technology gets from the library, how it is checked, and what is still missing.

## How it works

- **One description.** Every component tells its role, name, state, value and items through `Widget::access`,
  `access_items` and `access_text` (`crates/uui-core/src/event.rs`). `Ui::access` gives the tree. `Ui::access_do` and
  `Ui::access_write` do what a screen reader asks for. The words the library says by itself, such as "Close", are in
  `Env::words`, in English until the app changes them.
- **Web** (`docs/site/site.js` and `crates/uui-docs/src/web.rs` for the documentation page, `bindings/web/src/mirror.js` and
  `crates/uui-web` for the web package; both take the tree as JSON from `crates/uui-platform-web/src/access.rs`): over the canvas there is one transparent element for each
  line of the tree, with its ARIA role and states. These elements have the real focus. A text field is a real `<input>`
  or `<textarea>`, kept equal to the text, caret and selection of the engine; a slider is a real range input.
- **Windows** (`crates/uui-access-win32`): one UI Automation provider for each line of the tree, on Windows 7 and later,
  and `IAccessible` (MSAA) where there is no UI Automation. Both are loaded when the first client asks.
- **From right to left** (`rtl.md` §6): the tree, its order and what is said are those of left to right; only the rectangles change place. What a
  reader takes as a character or a word is what the arrows cross. UI Automation is told which way the lines of a text go (`UIA_TextFlowDirectionsAttributeId`)
  when one of them goes from right to left, and the elements of the page have `dir`.
- **macOS, iOS, Android, Linux:** nothing yet outside of the browser.

## What an app has to do

- Give a name to lists, trees, tables and tabs (`.named("...")`), and to check boxes and switches without a text.
- Mark a label that only repeats the name of a control with `Label::names_control()`.
- Say what a button opens with `.opens(...)`, and keep `set_open` up to date.
- Set `Env::words` before building the screen, in the language of the app.
- Make a status bar `quiet()` when its texts change while the user types, such as a count of words: they are read, and not announced each time.
- Call `uui_testkit::assert_accessible(&mut ui)` in its tests: it reports what has no name, a wrong position, an error
  without a reason, and more.

## Measured with NVDA

NVDA 2025.3.3 on Windows 11, on 2026-12-22 and 23, with `tools/nvda/nvda.py`: 23 examples on the desktop
(`poc/leitor`), the same ones and browse mode in Chrome and Firefox. "Yes" means that NVDA said what `tools/nvda/components.json`
expects.

| | desktop, UI Automation | Chrome and Firefox | desktop, MSAA only |
|---|---|---|---|
| fields: name, value, description, error when typing | yes | yes | yes; "invalid" is not said, the reason is |
| fields: caret by letter, word and line; selection | yes | yes | **no**, only the whole value |
| password: only "bullet" | yes | yes | nothing is said |
| check boxes, radio buttons, sliders, expanders | yes | yes | yes |
| switches | yes, as a toggle button | yes | yes, as a check box |
| toggle buttons and filter chips | yes | yes | the state is said, **its change is not** |
| select, combo box, number | yes | yes | yes |
| calendar: day, weekday, month | yes | yes | the day, without the weekday |
| lists, with 10,000 rows | yes | yes | yes |
| table, by row | yes | yes; by cell too, in browse mode | yes |
| tree | yes, with the level | yes, with the level | yes, without the level |
| tabs, bars, side bars, menus | yes | yes | yes |
| dialog and snackbar | yes | yes | yes |

What NVDA showed that no other test had:

- A window has to tell where the focus is after the first question of a client. Before that, NVDA had the first control
  as an MSAA object and did not say its changes.
- NVDA said "level 1" for every item of a flat tree, although the Level property was right: the items are now nested.
- NVDA presses the middle of an element in Chrome: what is told as its rectangle has to be where it takes a press.
- Chrome does not tell a change that a script makes in a range input, unless `aria-valuetext` changes.
- A calendar cell that becomes another day has to be another element.
- Firefox tells of a new menu after a focus given in it at once, and NVDA then keeps the first Escape: the focus goes in
  a moment later.

## Known gaps

Not built:

- UI Automation has no Scroll pattern here, and nothing tells high contrast.
- The arrow keys do not go from cell to cell of a table.
- Rows out of view are not in the tree. The arrow keys reach them, browse mode does not.
- Assistive technology cannot add one item to a multiple selection; the keyboard can.
- The caret goes by `char`, not by grapheme cluster, but for a Hebrew or Arabic letter with its marks.
- The language of a text is not told, so a reader may read Hebrew or Arabic with the voice of another language. The documentation page puts `lang` on its own two examples only.
- `leitor.exe` is a test program: there is no window host for apps yet, and it does not start before Windows 8.

Not measured:

- Safari and the floor versions of Chrome and Firefox; VoiceOver, TalkBack, Orca, Narrator and JAWS; braille; touch on real devices.
- Real Windows 7, XP and 9x. MSAA was measured on Windows 11, with UI Automation turned off in the program.
- Input methods with a screen reader, and screen magnifiers.
- Any screen reader with Hebrew or Arabic. A client of UI Automation in .NET got the direction of each line right (2026-12-24).

Not explained:

- In about 1 of 50 windows opened by the test client (`poc/leitor/test`), events come late or not at all. It was not seen
  with NVDA.
- The test client closed by itself once, in `ucrtbase.dll`, on a machine under heavy load. It did not happen again in 14
  repetitions of that part.

## How to check

| what | command | needs |
|---|---|---|
| data of the components | `cargo test --workspace` | |
| page: ARIA, focus, caret, input method | `node docs/site/test.mjs` | Chrome, headless |
| Windows, as a client sees it | `poc/leitor/test/test.ps1` | Windows; the window stays off screen |
| speech | `python -I tools/nvda/nvda.py tools/nvda/components.json desktop` (or `chrome`, `firefox`, `msaa`) | NVDA, a visible window and a machine nobody is using |
