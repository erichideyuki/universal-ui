# The ribbon for a web page

The ribbon of universal-ui (`docs/ribbon.md`) in a page that has its own document: an editor, a designer. The page gives the
description, the menus and the state of the commands, and shows its own controls in the places left for them. The engine paints
the rest, in WebAssembly 1.0. It is plain ES modules, without a dependency. First consumer: the Universal Office.

Not a custom element: those are still to come (`docs/packages.md` §6).

## Build and test

```sh
node bindings/web/build.mjs --out bindings/web/dist     # nightly Rust with rust-src
node --test "bindings/web/unit/*.test.mjs"              # the script alone, with a page that is not one
node bindings/web/test.mjs                              # the build in Chrome, without a window; needs Playwright
```

`test.mjs` finds Playwright from here or by `NODE_PATH`, which may be the `node_modules` of `docs/site`. With `UUI_SHOTS=<folder>`
it also takes pictures in three themes, for somebody to look at.

The folder of a build has all that a page needs, and is copied as it is:

| file | what it is |
|---|---|
| `index.js` and the others | the script. `index.js` finds the module beside itself |
| `uui-web.wasm` | the engine, with the ribbon and every theme |
| `index.d.ts` | what the page may use, and what each thing is for |
| `LICENSE`, `licences.txt` | the licence of this library, and the notices of what is ported in it and of the standard library of Rust. They go along with the module |
| `vendor.json` | the repository and the commit of the build, `dirty` when it had changes that are not in the commit, the version of the contract (`abi`) and the SHA-256 of each file |

A build with `dirty` cannot be made again from its commit, so it is not for publishing.

## Use

```js
import { load } from './universal-ui/index.js';

const engine = await load();
const ribbon = engine.createRibbon({
  container, layer,                                   // where the strip goes, and where what is over the page goes
  area: () => editor.getBoundingClientRect(),
  look: { theme: 'material', dark: false }, lang: 'en', words: {},
  description: {
    name: 'Ribbon', form: 0, locked: false, tab: '', places: '', firstPlaces: '', docks: ['top'], loose: true,
    tabs: [{ id: 'home', label: 'Home', groups: [{ id: 'home/text', label: 'Text', cells: [
      { rows: [[{ n: 1, kind: 'toggle', size: 0, icon: 'bold', label: 'Bold' }, { place: 0x10000001, label: 'Font', tall: false, base: 140, step: 0, least: 0, most: 0, small: 100 }]] },
    ] }] }],
  },
  iconPath: (name) => paths[name],
  ask: (place) => null,
  slot: (place) => fontField, slotShown() {},
  onRun: (n) => { run(n); ribbon.update([{ op: 'on', n, v: isOn(n) }]); },
  onPick() {}, onOpen() {}, onTab() {}, onForm() {}, onLock() {}, onPlaces: save, onHeight() {},
});
```

What to know, besides `index.d.ts`:

- **Numbers.** Commands are from 1 to `0x0FFFFFFF`, places (of a menu, of a slot) from `0x10000000`, entries of menus from `0x40000000`.
- **State.** A toggle has already turned when `onRun` comes: the page says what is true with `update`.
- **Focus.** A press on the ribbon leaves the focus and the selection in the document. With the keyboard, Tab enters the ribbon as any other control. What closes over the page with the focus
  in one of its slots gives it back to where it came from. When the focus goes from a slot in a panel to the page, the panel closes.
- **Menus of the page.** The page hears the `mousedown` of a press on the ribbon before the ribbon does anything by it, also that of a finger, for which the script makes one. So a menu, a grid or a pane of the page that closes with a
  `mousedown` outside closes, and needs nothing else; call `hostClosed()` as it closes, and a second press on its tool does not open it again. Listen in the capture phase of the document, or from the next task after `onOpen`: a menu that
  is opened by a press and hears the end of it would close at once.
- **Beside an entry.** An entry told with `beside`, and a tool in the menu of a tab over the toolbars whose `ask` answers `null`, have what the page opens at their side, also as the pointer comes to them: `onOpen` has `beside`, and the menu of the ribbon stays. A press on
  the ribbon is not one outside for it; `onShut` says when it is to close. When something is chosen there, `dismiss('menus')` closes the rest: also when it is a field in a
  slot of a menu, where Enter says that it is done.
- **Toolbars.** Until the user moves one, those that do not fit in a row go on in the next, and `onPlaces` says nothing of it. A press on the document may bring those of a `contextual` tab with what it chooses, and the strip gets another height in the middle of a double click.
  `onHeight` says also how high it may still get: a page that is fitted to what is left can keep that room, and one that scrolls can take the difference back in its scroll.
- **From right to left.** `look.rtl` turns all of it over, as the page around it; the anchors and the slots are where they are seen. A menu of the page beside an entry then goes to its left.
- **Pointer.** Below the strip everything is of the page: no element of the ribbon is there.
- **Keys.** While a menu or a panel is open the keys are of the ribbon, chords too: neither the document nor the page hears of them. Not so in a slot,
  where only Escape is, nor while a menu of the app is open.
- **Places.** What `onPlaces` gave goes back in `places`. `none` is that every toolbar is hidden, and an empty text that nothing was kept.
- **Calls.** `ask` runs inside a call of the module: a ribbon that is changed or destroyed there throws, and nothing of it is done.
- **Fonts.** After a font of the page arrives: `engine.fontsChanged()`; what is open stays. `look.family` is the font of the interface of the page, for the themes with no font of their own, which are those of Material. A theme that looks like a system keeps the font of that system.
- **What the page shows beside the ribbon**, as fields in the slots and menus: `ribbon.tokens()` has the colours and the sizes of the present look, and `ribbon.font()` the font of its labels, ready for CSS. Ask again after `setLook`.
- **Policy.** A page with a Content-Security-Policy needs `'wasm-unsafe-eval'` in `script-src`; nothing else, as no style sheet is put in the page. Without it `load` rejects.
- **Errors.** After an error in the module nothing of it works any more in that page: `onDead` tells it, what was over the page goes, and every call does nothing. The page shows something else.
- **Icons** are paths in one colour, in the box `0 -960 960 960`. A check without an icon is empty as a toolbar.

## Limits

- Tested only in Chrome on Windows. Not tested: Firefox, Safari, touch, input methods, a screen reader (what Chrome tells one is).
- The size and the memory are in `docs/tecnica-de-desenho.md` §7.2. All the themes are in the module.
