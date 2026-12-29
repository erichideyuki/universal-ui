// SPDX-License-Identifier: MPL-2.0
// The documentation page: loads the engine (uui_docs.wasm, made by build.mjs), and runs each example on a canvas.
'use strict';

const $ = (id) => document.getElementById(id);
const KEYS = ['Enter', ' ', 'Escape', 'Tab', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown', 'Backspace', 'Delete'];
const CURSORS = ['default', 'pointer', 'text', 'ew-resize', 'ns-resize', 'nwse-resize', 'nesw-resize', 'move'];
const still = window.matchMedia('(prefers-reduced-motion: reduce)');

// Pages about a theme: `show` lists [example, theme, options].
const THEME_PAGES = [
  { id: 'xp-like', title: 'XP-like', text: ['Most dimensions follow the original: a button of 75 by 23, a tab of 20, a slider thumb of 11 by 22. The others come from the controls of the same version that Windows still has, or are ours. The drawing, the colours and the icons are ours; docs/tema-xp-like.md has every measure and where it comes from.', 'The modern mode is the default. The era mode uses flat bands and hard corners, for old hardware. In the browser its text is smoothed all the same.'], show: [['window', 'xp-like'], ['window', 'xp-like-era'], ['settings', 'xp-like'], ['window_editor', 'xp-like']] },
  { id: '7-like', title: '7-like', text: ['Most dimensions follow the published ones of the original, which was not measured here; the others, such as the heights of rows and menus, are ours. The drawing is ours too. docs/tema-7-like.md has every measure and where it comes from.', 'The glass frame has levels. These examples show the translucent, the opaque and the plain ones; the blurred one needs a GPU renderer, which does not exist yet.'], show: [['window', '7-like'], ['window', '7-like-opaque'], ['window', '7-like-plain'], ['settings', '7-like'], ['window_notes', '7-like']] },
  { id: 'macos', title: 'macOS-like', text: ['The three windows show how an app declares its screen. In Notes the panes are flat, with a line between them; the editor has an inspector that can be hidden; the last one puts the contents in cards, as Material does.', 'The arrangement belongs to the app: Material and the Windows themes give the same panes, with their own drawing. The window buttons belong to the frame.', 'The accents and most colours are still written from memory of the original and are to be replaced. A few measures and the colours of the window buttons come from screenshots and from measurements published by developers; whether they may stay is an open decision (P13). The text sizes are the published ones, and the rest is our own.'], show: [['window_notes', 'macos'], ['window_notes', 'macos', { dark: true }], ['window_editor', 'macos'], ['window_editor', 'macos', { dark: true }], ['window_cards', 'macos'], ['window_cards', 'macos', { dark: true }], ['settings', 'macos']] },
  { id: 'material', title: 'Material', text: ['The names and values follow the published tokens of Material 3 (42.1.24), and an app changes them by the same names (see Tokens). The purple scheme is the published one; the others are computed from their seed. What Material has no token for is ours, under uui.*. Dense is the same theme with two steps of density: rows, menus and fields lose 8 px of height, and the default button is the published xsmall one (32) in place of the small one (40).', 'It follows the page of Material as it is now: buttons more square under a press, connected buttons, the newer menus and lists, springs that go past the end, and the loading indicator, whose shapes are ported from androidx (Apache-2.0). Progress in waves is an option, and goes with dense.', 'A press spreads from where the pointer is, the line under a tab stretches on its way to another, the label of a field floats to its border, and menus and dialogs fade and grow from where they open. The springs, times and curves follow what Material and its own libraries publish. Motion, above, follows the system or the browser, or turns all of it on or off; each sort has a token too (see Motion). Without it only the pressed colour of a press shows.'], show: [['settings', 'material'], ['settings', 'material-dense'], ['buttons', 'material'], ['menus', 'material'], ['menus', 'material-dense'], ['window_notes', 'material'], ['window_cards', 'material'], ['settings', 'material-dense', { dark: true }], ['loading', 'material'], ['progress', 'material'], ['progress', 'material-wavy']] },
  { id: 'winui', title: 'WinUI 3', text: ['Ported from the XAML of WinUI 3 (MIT, release 2.7.2): colours, measures and states come from there. The colours stay translucent, so a control is right over any surface.', 'The window background is the solid colour that WinUI falls back to; the translucent materials (Mica and acrylic) are not here yet.', 'The times and curves come from the same sources: the mark of a side bar stretches from one item to the other, an expander unfolds under its header, and a scroll by the wheel glides. What WinUI changes at once, such as the colours of a check box, changes at once here too.'], show: [['settings', 'winui'], ['settings', 'winui', { dark: true }], ['window_notes', 'winui'], ['window_files', 'winui'], ['window_cards', 'winui', { dark: true }], ['buttons', 'winui'], ['menus', 'winui'], ['dialogs', 'winui']] },
  { id: 'ios', title: 'iOS', text: ['Ported from Cupertino, of Flutter (BSD-3): colours, measures and shadows come from there. Corners are continuous curves, a line is one pixel of the display, and a control that is held fades.', 'It is the look before Liquid Glass, which Cupertino does not have. iOS has no window frame, so the one around these examples is ours. In a narrow window each example shows one pane at a time, as on a phone.'], show: [['settings', 'ios'], ['settings', 'ios', { dark: true }], ['window_notes', 'ios'], ['window_files', 'ios'], ['window_cards', 'ios', { dark: true }], ['buttons', 'ios'], ['lists', 'ios'], ['dialogs', 'ios']] },
  { id: 'classic', title: 'Windows classic', text: ['Windows 3.11, 9x and 10/11 looks. 10/11 is one theme, with the common controls that Win32 programs have on both; WinUI is a theme of its own. Its dimensions and colours were read from the controls of a Windows 11 through public functions, and the shapes are drawn by us. Most dimensions of the 9x controls follow the original: they come from the vendor\'s guide and from the version 5 controls that Windows still has, not from a 95 or 98. Most of the measures of 3.11 are still our own.', 'From Windows 7 down the title bar is always separate from the contents. The browser only gives smoothed text, also where the original system did not smooth it.'], show: [['window', 'w311'], ['window', 'w9x'], ['window', 'w10'], ['settings', 'w9x'], ['settings', 'w10'], ['window_notes', 'w10'], ['window_notes', 'w9x']] },
];

// What a page of components says before its examples, and how far it is: [done, piece, what it has].
const AREA_PAGES = {
  'data-grid': {
    text: ['The grid is being built in slices, and this page follows them: each slice brings its examples here. So far it is in Rust only, not in Windows Forms or Delphi.'],
    slices: [
      [true, 'Rows and columns', 'cells asked for as they are seen, kinds and formats, widths, columns that stay at a side, resizing, the keyboard and what a screen reader is told'],
      [true, 'Sorting and filtering', 'by one or more columns, a row of fields that filter, a search that marks what it finds, the same from the app, and a panel when it takes long. A list of the values of a column to choose from is still to come'],
      [false, 'Selection', 'rows by key, ranges of cells and copying'],
      [false, 'Groups and summaries'],
      [false, 'Editing'],
      [false, 'Export'],
    ],
  },
};

let ex = null; // exports of the engine
let catalogue = null;
let open = []; // stages on the page
const look = { theme: 'xp-like', frame: '', direction: '', scheme: 0, zoom: 0, dark: false, low: false, tokens: {}, motion: {} }; // tokens: what the panel changed, by theme and name; motion: its tokens, of every theme

// ----- text between the page and the engine -----

const utf8 = new TextDecoder();
const read = (ptr, len) => utf8.decode(new Uint8Array(ex.memory.buffer, ptr, len));
const out = (len) => read(ex.uui_out(), len);
// Every input of an example goes through here. An animation it starts, such as the ripple, begins at the clock of the
// engine, and the last frame may have been long ago.
function send(stage, input, ...values) {
  ex.uui_tick(stage.id, performance.now() | 0, !still.matches);
  return ex[input](stage.id, ...values);
}
// The engine says which examples are painted in each picture of the browser: they share the time there is, and what
// moves leaves half of it to the page.
let beating = 0;
function beat() {
  if (!beating && ex.uui_request(performance.now())) beating = requestAnimationFrame(picture);
}
function picture() {
  beating = 0;
  if (ex.uui_picture(performance.now())) {
    for (let id = ex.uui_next(); id >= 0; id = ex.uui_next()) {
      const stage = open.find((s) => s.id === id);
      if (stage) stage.draw();
    }
    ex.uui_end(performance.now());
  }
  beat();
}
function give(text) {
  const bytes = new TextEncoder().encode(text);
  const at = ex.uui_input(bytes.length);
  new Uint8Array(ex.memory.buffer, at, bytes.length).set(bytes);
}

// ----- fonts: the module "text" that uui-text-web imports -----

const fonts = [];
const pen = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
const GENERIC = ['serif', 'sans-serif', 'monospace', 'system-ui', 'cursive'];

// The faces of a theme as CSS has them.
const family = (faces) => faces.split(',').map((f) => f.trim()).filter(Boolean).map((f) => (GENERIC.includes(f) ? f : '"' + f + '"')).concat('sans-serif').join(',');
const slant = (italic) => (italic ? 'italic ' : '');
const cssFont = (size64, weight, faces, italic) => slant(italic) + weight + ' ' + size64 / 64 + 'px ' + family(faces);

const text = {
  // Sizes and advances are in 1/64 of a pixel.
  font_open(ptr, len, size64, weight, italic) {
    const size = size64 / 64, face = family(read(ptr, len));
    const css = cssFont(size64, weight, read(ptr, len), italic);
    let id = fonts.findIndex((f) => f.css === css);
    if (id < 0) {
      pen.font = css;
      const m = pen.measureText('Hg');
      // fontBoundingBox is newer than the canvas: the usual share of the size serves where it is missing.
      const ascent = Math.round(m.fontBoundingBoxAscent || size * 0.93);
      const descent = Math.round(m.fontBoundingBoxDescent || size * 0.24);
      // The height of a capital, from a large one: at the size of a label it would be a whole number of pixels.
      pen.font = slant(italic) + weight + ' 512px ' + face;
      const cap = pen.measureText('H').actualBoundingBoxAscent || 512 * 0.7;
      // Room on every side for what leaves the advance box.
      const cell = Math.ceil(size * 2.5) + 8;
      id = fonts.push({ css, ascent, descent, cap: Math.round((cap / 512) * size64), cell }) - 1;
    }
    return id;
  },
  font_metrics(font, at) {
    const f = fonts[font];
    new Int32Array(ex.memory.buffer, at, 4).set([f.ascent, f.descent, f.cap, f.cell]);
  },
  glyph(font, code, bits, capacity, at) {
    text.draw(font, String.fromCodePoint(code), bits, capacity, at);
  },
  // A Hebrew or Arabic letter with its marks.
  cluster(font, ptr, len, bits, capacity, at) {
    text.draw(font, read(ptr, len), bits, capacity, at);
  },
  draw(font, c, bits, capacity, at) {
    const { css, cell: CELL } = fonts[font];
    // A new size clears the canvas and its font.
    if (pen.canvas.width < CELL) pen.canvas.width = pen.canvas.height = CELL;
    pen.font = css;
    // The place given is the left edge, whatever the page and the letter say; the change of size forgot this too.
    pen.textAlign = 'left';
    pen.direction = 'ltr';
    const advance = Math.round(pen.measureText(c).width * 64);
    const x = Math.round(CELL * 0.3), y = Math.round(CELL * 0.65);
    pen.clearRect(0, 0, CELL, CELL);
    pen.fillText(c, x, y);
    const data = pen.getImageData(0, 0, CELL, CELL).data;
    let l = CELL, t = CELL, r = -1, b = -1;
    for (let i = 3, n = 0; i < data.length; i += 4, n++) {
      if (!data[i]) continue;
      const px = n % CELL, py = (n / CELL) | 0;
      if (px < l) l = px;
      if (px > r) r = px;
      if (py < t) t = py;
      b = py;
    }
    const w = Math.max(0, r - l + 1), h = Math.max(0, b - t + 1);
    const to = new Uint8Array(ex.memory.buffer, bits, capacity);
    for (let py = 0; py < h; py++) for (let px = 0; px < w; px++) to[py * w + px] = data[((t + py) * CELL + l + px) * 4 + 3];
    new Int32Array(ex.memory.buffer, at, 5).set([w ? l - x : 0, h ? t - y : 0, w, h, advance]);
  },
};

// ----- pixels: the module "page" -----

const TRIES = 48; // steps of a scroll that find out what is faster
let shown = null; // the canvas that is painting
let moves = false, slid = false; // whether what scrolls in it is to be moved, and whether something scrolled
const pad = document.createElement('canvas').getContext('2d'); // what is on its way from one place of a canvas to another
let padded = 0;
const strips = {
  // The engine paints a strip at a time in one small buffer, the same for every example: only the canvas has the image.
  put(at, x, y, width, height) {
    shown.putImageData(new ImageData(new Uint8ClampedArray(ex.memory.buffer, at, width * height * 4), width, height), x, y);
  },
  // What scrolled is moved in the canvas. Its pixels are opaque and go to whole places, so they stay as they are. They go
  // through another canvas because one that draws itself is copied whole first: in memory that takes longer than painting.
  slide(x, y, width, height, dx, dy) {
    slid = true;
    if (!moves) return false;
    const { canvas } = pad;
    if (canvas.width < width) canvas.width = width;
    if (canvas.height < height) canvas.height = height;
    pad.imageSmoothingEnabled = shown.imageSmoothingEnabled = false;
    pad.globalCompositeOperation = 'copy';
    pad.drawImage(shown.canvas, x, y, width, height, 0, 0, width, height);
    shown.drawImage(canvas, 0, 0, width, height, x + dx, y + dy, width, height);
    clearTimeout(padded);
    padded = setTimeout(() => { canvas.width = canvas.height = 0; }, 1000); // its memory
    return true;
  },
};

// ----- the mirror: the accessibility tree as elements -----

// Roles whose current item is told with aria-activedescendant: their items come and go as they scroll. In the others
// the DOM focus goes to the item, which every screen reader follows, on touch screens too.
const KEEPS_FOCUS = /^(listbox|tree|grid|treegrid|table|textbox|searchbox|spinbutton|combobox)$/;
const FIELD = /^(textbox|searchbox)$/;
// Can have the focus when it is not one of the stops of Tab: a screen reader puts it on the item it reads.
const INTERACTIVE = /^(button|link|checkbox|radio|switch|slider|tab|menuitem|menuitemcheckbox|combobox|textbox|searchbox|spinbutton)$/;
// What WAI-ARIA lets each of these have inside. The engine also has the buttons of a calendar and the page of a tab
// there: they go next to it.
const OWNS = { listbox: /^option$/, list: /^listitem$/, tree: /^treeitem$/, tablist: /^tab$/, grid: /^row$/, treegrid: /^row$/, table: /^row$/, menu: /^menuitem/, menubar: /^menuitem/ };
// The name is the text inside; the others have aria-label.
const TEXT = /^(|heading|status|alert|tooltip|cell|gridcell|columnheader)$/;
// Where WAI-ARIA 1.2 allows a property that is not for every role.
const ALLOWED = {
  'aria-expanded': /^(button|checkbox|combobox|gridcell|link|listbox|menuitem|menuitemcheckbox|row|columnheader|switch|tab|treeitem)$/,
  'aria-selected': /^(gridcell|option|row|tab|columnheader|treeitem)$/,
  'aria-checked': /^(checkbox|menuitemcheckbox|option|radio|switch|treeitem)$/,
  'aria-level': /^(heading|row|treeitem)$/,
  'aria-posinset': /^(listitem|menuitem|menuitemcheckbox|option|radio|row|tab|treeitem)$/,
  'aria-invalid': /^(checkbox|combobox|gridcell|listbox|radiogroup|slider|spinbutton|textbox|tree|searchbox|switch)$/,
  'aria-required': /^(checkbox|combobox|gridcell|listbox|radiogroup|spinbutton|textbox|tree|searchbox|switch)$/,
  'aria-readonly': /^(checkbox|combobox|grid|treegrid|gridcell|listbox|radiogroup|slider|spinbutton|textbox|searchbox|switch|columnheader)$/,
  'aria-orientation': /^(listbox|menu|menubar|radiogroup|tree|slider|tablist|toolbar|separator)$/,
  'aria-multiselectable': /^(grid|treegrid|listbox|tablist|tree)$/,
  'aria-haspopup': /^(button|combobox|gridcell|columnheader|link|menuitem|menuitemcheckbox|slider|tab|textbox|searchbox|treeitem)$/,
  'aria-valuenow': /^(progressbar|slider|spinbutton|separator)$/,
  'aria-rowcount': /^(grid|treegrid|table)$/,
  'aria-rowindex': /^(row|cell|gridcell|columnheader)$/,
  'aria-colindex': /^(row|cell|gridcell|columnheader)$/,
};
ALLOWED['aria-setsize'] = ALLOWED['aria-posinset'];
ALLOWED['aria-colcount'] = ALLOWED['aria-rowcount'];
ALLOWED['aria-valuemin'] = ALLOWED['aria-valuemax'] = ALLOWED['aria-valuetext'] = ALLOWED['aria-valuenow'];

// The names of keys that aria-keyshortcuts takes; "Ctrl+Shift+S" is what the engine shows.
const SHORT = { ctrl: 'Control', cmd: 'Meta', win: 'Meta', '⌘': 'Meta', '⌃': 'Control', '⌥': 'Alt', '⇧': 'Shift', option: 'Alt', alt: 'Alt', shift: 'Shift', del: 'Delete', ins: 'Insert', esc: 'Escape', space: 'Space', plus: 'Plus', left: 'ArrowLeft', right: 'ArrowRight', up: 'ArrowUp', down: 'ArrowDown', pgup: 'PageUp', pgdn: 'PageDown' };
const shortcut = (shown) => (/[⌘⌃⌥⇧]/.test(shown) ? shown.replace(/[⌘⌃⌥⇧]/g, '$&+') : shown).split('+').map((k) => SHORT[k.trim().toLowerCase()] || k.trim()).filter(Boolean).join('+');

// What the element of a line is. Fields and sliders are the browser's own, so that input methods, virtual keyboards,
// magnifiers and the gestures of a touch screen reader work in them.
function kindOf(n) {
  if (n.text || FIELD.test(n.role)) return n.multiline ? 'textarea' : n.password ? 'password' : 'text';
  return n.role === 'slider' && n.range ? 'range' : 'div';
}

// The role by what is around it: the engine has one for the items of any component.
function roleOf(n, parent, next) {
  const inside = parent ? parent.role : '';
  switch (n.role || '') {
    case 'group': return next && next.depth > n.depth && next.item !== undefined && next.role === 'radio' ? 'radiogroup' : 'group';
    case 'menuitem': return n.checked ? 'menuitemcheckbox' : 'menuitem';
    case 'cell': return parent && parent.parent && /^(tree)?grid$/.test(parent.parent.role) ? 'gridcell' : 'cell';
    // a list of places to go to is links; a list box chooses a value
    case 'option': return inside === 'navigation' ? 'link' : parent && parent.kind !== 'div' ? 'listitem' : 'option';
    case 'img': return n.name ? 'img' : '';
    default: return n.role || '';
  }
}

// A grid whose rows have levels is a tree grid: only there may a row open and close.
function hasLevels(lines, line) {
  for (let i = line + 1; i < lines.length && lines[i].depth > lines[line].depth; i++) if (lines[i].role === 'row' && lines[i].level) return true;
  return false;
}

// What changed from one text to another: [from, to, new text], in UTF-16 units. `caret` is where the second one has
// its caret, which says which of two equal letters is the new one.
function change(before, now, caret) {
  const low = (s, i) => i > 0 && i < s.length && (s.charCodeAt(i) & 0xfc00) === 0xdc00;
  let end = 0, start = 0;
  const after = Math.min(before.length, now.length - caret);
  while (end < after && before[before.length - 1 - end] === now[now.length - 1 - end]) end++;
  while (end && low(now, now.length - end)) end--;
  const room = Math.min(before.length, now.length) - end;
  while (start < room && before[start] === now[start]) start++;
  while (start && (low(before, start) || low(now, start))) start--;
  return [start, before.length - end, now.slice(start, now.length - end)];
}

// Anchor and caret of a field of the browser.
const selection = (el) => (el.selectionDirection === 'backward' ? [el.selectionEnd, el.selectionStart] : [el.selectionStart, el.selectionEnd]);

// Messages that appeared: the regions are in the page from the start, because a screen reader only follows the ones it
// already knew. role=alert needs none.
function announce(text, how, lang) {
  const line = $(how).appendChild(document.createElement('div'));
  if (lang) line.lang = lang;
  line.textContent = text;
  setTimeout(() => line.remove(), 10000);
}

const DO = { focus: 0, activate: 1, increase: 2, decrease: 3, set: 4, expand: 5, collapse: 6 };
// For the elements that are not lines of the engine.
const attribute = (el, name, value) => { if (el.getAttribute(name) !== value) value === null ? el.removeAttribute(name) : el.setAttribute(name, value); };
// The examples whose text is not in English: their language, and they go from right to left when nothing else is chosen.
const LANGUAGE = { hebrew: 'he', arabic: 'ar' };

// How far a field that goes from right to left is scrolled, from its start. Browsers count it in three ways: below 0 now, and
// before that from the left end, or above 0. A field out of the page's way says which.
let counts = null;
function scrollField(el, far) {
  if (getComputedStyle(el).direction !== 'rtl') { el.scrollLeft = far; return; }
  if (!counts) {
    const probe = document.body.appendChild(document.createElement('input'));
    probe.dir = 'rtl';
    probe.style.cssText = 'position:absolute;top:0;left:0;width:20px;visibility:hidden';
    probe.value = 'x'.repeat(99);
    const start = probe.scrollLeft;
    probe.scrollLeft = -1;
    counts = start > 0 ? (el, far) => el.scrollWidth - el.clientWidth - far : probe.scrollLeft < 0 ? (el, far) => -far : (el, far) => far;
    probe.remove();
  }
  el.scrollLeft = counts(el, far);
}
let stages = 0; // how many there were, for the ids of the elements

// ----- a running example -----

class Stage {
  constructor(example, pinned) {
    this.example = example;
    this.pinned = pinned;
    this.id = -1;
    this.uid = 's' + ++stages + '-';
    this.seen = false;
    this.old = false; // it has not the look of the page yet
    this.lines = '';
    this.told = -100; // when the mirror was written
    this.telling = 0; // the timer of the next time
    this.nodes = new Map(); // the lines of the mirror, by component and item
    this.given = '{}'; // tokens the engine has
    this.inside = false; // the DOM focus is here
    this.away = false; // the browser window lost the focus, not this example
    this.busy = false; // the page is changing the elements, not the user
    this.composing = false; // an input method is at work in a field
    this.pressed = false; // the pointer pressed the drawing, so the click that comes is not from a screen reader
    this.el = document.createElement('div');
    this.el.className = 'stage';
    this.el.setAttribute('role', 'group');
    this.el.setAttribute('aria-label', example.title + ' example');
    this.el.tabIndex = 0; // until it is made, it is where Tab enters
    this.canvas = this.el.appendChild(document.createElement('canvas'));
    this.canvas.setAttribute('aria-hidden', 'true');
    // the card may go away, and the image with it
    this.canvas.addEventListener('contextrestored', () => { if (this.id >= 0) { ex.uui_repaint(this.id); this.wake(); } });
    this.mirror = this.el.appendChild(document.createElement('div'));
    this.mirror.className = 'mirror';
    if (LANGUAGE[example.id]) this.mirror.lang = LANGUAGE[example.id];
    this.root = { el: this.mirror, rect: [0, 0], role: '' };
    this.notes = this.el.appendChild(document.createElement('div'));
    this.notes.hidden = true; // descriptions of items, only pointed at
    this.last = document.createElement('p');
    this.last.className = 'last';
    this.listen();
  }

  size() {
    // Canvas pixels are the pixels of the display: the engine lays out and paints at that scale.
    this.dpr = window.devicePixelRatio || 1;
    this.scale = this.dpr * (look.zoom || 1);
    const room = Math.floor((this.el.clientWidth - 2) * this.dpr);
    const px = (v) => Math.round(v * this.scale);
    return [Math.max(px(120), Math.min(room, px(this.example.width))), px(this.example.height)];
  }

  fit() {
    this.old = false;
    let [w, h] = this.size();
    // what the page says of this place, when nobody chose; the canvas and the elements go by pixels from the left
    const says = look.direction || (LANGUAGE[this.example.id] ? 'rtl' : getComputedStyle(this.el.parentNode).direction);
    this.rtl = says === 'rtl';
    attribute(this.mirror, 'dir', this.rtl ? 'rtl' : null);
    choose(this.pinned, this.scale, this.rtl);
    if (this.id < 0) this.id = ex.uui_open(this.example.index, w, h);
    else ex.uui_restyle(this.id);
    this.tokens();
    // A window fills its desktop; other examples take the height of the content, or more when they open lists.
    if (!this.example.desktop) h = Math.max(h, ex.uui_natural(this.id, w));
    ex.uui_resize(this.id, w, h);
    if (this.canvas.width !== w) this.canvas.width = w;
    if (this.canvas.height !== h) this.canvas.height = h;
    this.canvas.style.width = w / this.dpr + 'px';
    this.wide = w;
    this.canvas.style.height = h / this.dpr + 'px';
    this.mirror.style.transform = 'scale(' + 1 / this.dpr + ')';
    this.mirror.style.transformOrigin = '0 0';
    const [size, weight, faces] = out(ex.uui_font(this.id)).split('\t');
    this.mirror.style.font = cssFont(size, weight, faces);
    for (const node of this.nodes.values()) node.home = null;
    this.lines = '';
    this.steps = this.lost = 0; // steps of a scroll in this size, and how many times moving lost to painting
    this.wake();
  }

  // The tokens of this example: the CSS variables of its element, and over them what the panel changed.
  tokens() {
    const theme = (this.pinned || look).theme;
    // what moves is a choice of the user, and holds in every theme, also in the examples that keep theirs
    const wanted = Object.assign(variables(this, theme), look.tokens[theme], look.motion);
    const key = JSON.stringify(wanted);
    if (key === this.given) return;
    ex.uui_tokens_reset(this.id);
    for (const name in wanted) {
      give(name + ': ' + wanted[name]);
      ex.uui_token(this.id);
    }
    this.given = key;
  }

  close() {
    clearTimeout(this.timer);
    clearTimeout(this.telling);
    this.telling = 0;
    if (this.id >= 0) ex.uui_close(this.id);
    this.id = -1;
    this.given = '{}';
    this.busy = true;
    for (const node of this.nodes.values()) this.drop(node);
    this.busy = false;
    this.nodes.clear();
    this.lines = '';
    this.inside = false;
    this.el.tabIndex = 0;
  }

  wake() {
    if (this.id < 0) return;
    ex.uui_moves(this.id, 1, this.seen);
    beat();
  }

  draw() {
    clearTimeout(this.timer);
    if (this.id < 0) return;
    if (ex.uui_tick(this.id, performance.now() | 0, !still.matches)) {
      shown = this.canvas.getContext('2d');
      // Moving is faster than painting with the canvas in the card. In memory it depends on the browser and on the size,
      // and nothing tells where it is: the first steps do one and the other in turns, and the one that wins more often stays.
      // Not the one with the lowest sum: in Firefox the first moves in the card are slow.
      moves = this.steps < TRIES ? this.steps % 2 > 0 : this.lost <= 0;
      slid = false;
      const start = performance.now();
      ex.uui_paint(this.id);
      const took = performance.now() - start;
      if (slid && this.steps++ < TRIES) {
        if (moves) this.lost += Math.sign(took - this.took);
        else this.took = took;
      }
      this.tell();
    }
    // a copy of many rows ends some time after the key; the browser takes it for a few seconds
    this.copied();
    const last = out(ex.uui_last(this.id));
    if (last !== this.last.textContent) this.last.textContent = last;
    const wait = ex.uui_wake(this.id);
    if (ex.uui_tick(this.id, performance.now() | 0, !still.matches)) this.wake();
    else if (wait >= 0) this.timer = setTimeout(() => this.wake(), wait + 1);
  }

  // Describes at once, but not again within 100 ms: a scroll or a drag changes the tree at every frame.
  tell() {
    if (this.telling) return;
    const now = () => { this.telling = 0; this.describe(); };
    const wait = this.told + 100 - performance.now();
    if (wait > 0) this.telling = setTimeout(now, wait);
    else now();
  }

  // Makes the elements and the DOM focus what the engine says. After a key it is done before the next event: a screen
  // reader reads the character at the caret as soon as the key is up.
  describe() {
    if (this.id < 0) return;
    this.told = performance.now();
    const json = out(ex.uui_access(this.id));
    this.busy = true;
    if (json !== this.lines) {
      const first = !this.lines;
      this.lines = json;
      this.mirrorLines(JSON.parse(json), first);
    }
    this.focus();
    this.cover(); // after the focus: the browser does not hide the element that has it
    this.entrances();
    this.busy = false;
  }

  // Hides what is behind a modal dialog, with what is next to it. There is no aria-modal: the page around the example
  // stays in use, and a screen reader that honours it would lose it.
  cover() {
    for (const node of this.nodes.values()) if (!node.parent) {
      const hidden = node.behind ? 'true' : null;
      this.set(node, 'aria-hidden', hidden);
      for (const more of [node.box, node.arrow, node.note]) if (more && more.parentNode === this.mirror) attribute(more, 'aria-hidden', hidden);
    }
  }

  // The elements stay while their component or item does, wherever it goes: only what is different is written.
  mirrorLines(lines, first) {
    const key = (n) => n.node + (n.item === undefined ? '' : '-' + n.item);
    const kept = new Map(), path = [];
    this.stops = [];
    this.focused = null;
    const order = lines.map((n, line) => {
      let parent = path[n.depth - 1] || null;
      const role = n.role === 'grid' && hasLevels(lines, line) ? 'treegrid' : roleOf(n, parent, lines[line + 1]), kind = kindOf(n), beside = parent && OWNS[parent.role] && !OWNS[parent.role].test(role) ? parent : null;
      if (beside) parent = beside.parent;
      const old = this.nodes.get(key(n));
      // Another day in the same place of a calendar is another cell: with the same element nobody hears that it changed.
      const same = old && old.kind === kind && old.role === role && old.parent === parent && (role !== 'gridcell' || old.n.name === n.name);
      const node = same ? old : this.element(kind, role, key(n), parent);
      Object.assign(node, { n, line, beside, rect: n.rect, behind: false, panel: null, last: null, next: lines[line + 1] });
      // Only with a header is there a row 0; a list whose rows have buttons is a grid without one.
      // A strip with its buttons may come before it.
      if (n.cell && /^(grid|treegrid|table)$/.test(role)) {
        const row = lines.findIndex((l, i) => i > line && l.role === 'row');
        node.base = row > 0 && lines[row + 1] && lines[row + 1].role === 'columnheader' ? 1 : 0;
      }
      kept.set(key(n), node);
      path.length = n.depth;
      path[n.depth] = node;
      if (n.stop) this.stops.push(node);
      if (n.focused && n.item === undefined) this.focused = node;
      return node;
    });
    // What was put next to its component keeps the order it is read in: its items before it, its children after it.
    for (const node of order.slice()) if (node.beside && node.n.item !== undefined) {
      order.splice(order.indexOf(node), 1);
      order.splice(order.indexOf(node.beside), 0, node);
    }
    for (const [k, node] of this.nodes) if (kept.get(k) !== node) this.drop(node);
    this.nodes = kept;
    this.root.last = null;
    const owners = new Set(order.map((node) => node.parent));
    for (const node of order) if (node.box && !owners.has(node)) { node.box.remove(); node.box = null; }
    // the page of a tab is next to the tabs
    for (const node of order) if (node.role === 'tabpanel' && node.beside) {
      node.tab = this.nodes.get(node.beside.key + '-' + node.beside.n.active);
      if (node.tab) node.tab.panel = node;
    }
    const modal = order.filter((node) => node.n.modal && !node.parent).pop();
    for (const node of order) {
      node.behind = Boolean(modal) && node.line < modal.line;
      this.place(node);
      this.write(node, first);
    }
  }

  // A new element in the place of the last one would lose the focus: only what is out of order moves.
  place(node) {
    const owner = node.parent || this.root;
    // Items of a field, such as its chips, cannot be inside an input: they have a box next to it.
    if (owner !== this.root && owner.kind !== 'div' && !owner.box) this.boxOf(owner, node.role === 'listitem');
    const box = owner.box || owner.el;
    const put = (el) => {
      const at = owner.last ? owner.last.nextSibling : owner.first ? owner.first.nextSibling : box.firstChild;
      if (at !== el) box.insertBefore(el, at);
      owner.last = el;
    };
    put(node.el);
    if (node.box) put(node.box);
    if (node.arrow) put(node.arrow);
    if (node.note && node.note.parentNode === box) put(node.note);
  }

  drop(node) {
    node.el.remove();
    for (const more of [node.box, node.arrow, node.note]) if (more) more.remove();
  }

  // What does not change while a line keeps its role.
  element(kind, role, key, parent) {
    const own = kind !== 'div';
    const el = document.createElement(own ? (kind === 'textarea' ? kind : 'input') : 'div');
    const node = { el, kind, role, key, parent, had: {}, text: null, home: null };
    el.id = this.uid + key;
    el.line = node;
    if (own) {
      if (kind !== 'textarea') el.type = kind;
      // the element has the roles of the first two by itself
      if (role !== 'textbox' && role !== 'slider') el.setAttribute('role', role);
      if (role === 'combobox') {
        // The button that opens it, for who cannot press Alt+Down: pressing the field is to write in it.
        const arrow = node.arrow = document.createElement('div');
        arrow.field = node;
        arrow.tabIndex = -1;
        arrow.setAttribute('role', 'button');
      }
      if (kind !== 'range') for (const [k, v] of [['autocomplete', kind === 'password' ? 'new-password' : 'off'], ['autocapitalize', 'off'], ['spellcheck', 'false']]) el.setAttribute(k, v);
    } else {
      if (role) el.setAttribute('role', role);
      node.first = node.text = el.appendChild(document.createTextNode(''));
    }
    return node;
  }

  set(node, name, value) {
    if (value === undefined || value === false || value === '') value = null;
    if ((node.had[name] === undefined ? null : node.had[name]) === value) return;
    node.had[name] = value;
    if (value === null) node.el.removeAttribute(name);
    else node.el.setAttribute(name, value);
  }

  write(node, first) {
    const { n, role, el, kind, parent } = node, from = (parent || this.root).rect;
    const set = (name, value) => this.set(node, name, value !== undefined && value !== null && (!ALLOWED[name] || ALLOWED[name].test(role)) ? String(value) : null);
    const flag = (name, on) => set(name, on ? 'true' : null);
    const field = kind !== 'div' && kind !== 'range', select = role === 'combobox' && !field;
    // The value of a list item, a button or a tab is a part of what it says.
    const spoken = (n.name || '') + (n.value !== undefined && n.value !== '' && !n.range && !field && !select && role !== 'dialog' ? (n.name ? ', ' : '') + n.value : '');
    const texts = TEXT.test(role);
    // what is inside a header is not a part of its name
    const holds = role === 'columnheader' && node.next && node.next.depth > n.depth;
    if (!texts || holds) set('aria-label', spoken || n.placeholder || (n.stop ? n.description : null));
    if (node.text) {
      const text = texts ? spoken : select ? n.value || '' : '';
      if (node.text.data !== text) node.text.data = text;
    }

    const said = node.said, says = [spoken, n.description].filter(Boolean).join('. ');
    node.said = says;
    // The region tells it; the element would tell it again.
    if (role === 'status') set('aria-live', 'off');
    if (role === 'alert') { if (n.live === 'polite') set('aria-live', 'polite'); }
    else if (n.live && !first && says && says !== said) announce(says, n.live, this.mirror.lang);

    if (role === 'button') set('aria-pressed', n.checked);
    else set('aria-checked', n.checked);
    for (const key of ['selected', 'expanded']) set('aria-' + key, n[key]);
    set('aria-current', role === 'link' && (n.current || n.selected) ? 'page' : n.current ? 'true' : null);
    // A native field that is disabled is also out of the reach of the focus, as it is in the engine.
    if (kind !== 'div') el.disabled = Boolean(n.disabled);
    else flag('aria-disabled', n.disabled);
    flag('aria-invalid', n.invalid);
    flag('aria-required', n.required);
    if (field) { if (el.readOnly !== Boolean(n.readonly)) el.readOnly = Boolean(n.readonly); }
    else flag('aria-readonly', n.readonly);
    flag('aria-multiselectable', n.multiselect);
    set('aria-orientation', n.vertical === undefined ? null : n.vertical ? 'vertical' : 'horizontal');
    set('aria-haspopup', n.popup || (role === 'combobox' ? 'listbox' : null));
    set('aria-keyshortcuts', n.shortcut ? shortcut(n.shortcut) : null);
    if (role === 'heading') set('aria-level', Math.min(6, (n.level || 1) + 2)); // under the two of the page
    else set('aria-level', n.level);
    if (n.position) { set('aria-posinset', n.position[0]); set('aria-setsize', n.position[1]); }
    if (role === 'columnheader') set('aria-sort', n.sorted === undefined ? null : n.sorted ? 'ascending' : 'descending');
    this.cells(node, set);

    if (kind === 'range') {
      for (const [key, i] of [['min', 1], ['max', 2]]) if (el[key] !== String(n.range[i])) el[key] = n.range[i];
      if (el.value !== String(n.range[0])) el.value = n.range[0];
    } else if (n.range) ['now', 'min', 'max'].forEach((key, i) => set('aria-value' + key, n.range[i]));
    // Chrome tells a change of the text, and not one of the number made by a script (measured with NVDA).
    const number = n.range && String(n.range[0]), words = n.range && n.value !== undefined ? n.value : number;
    set('aria-valuetext', kind === 'range' || words !== number ? words : null);

    // What a component opened, and what is chosen in it while the focus stays here.
    const popup = n.opens === undefined ? null : this.nodes.get(String(n.opens));
    const list = node.box && node.box.hasAttribute('role') ? node.box : null; // chips
    set('aria-controls', popup && !OWNS[role] ? popup.el.id : list ? list.id : node.panel ? node.panel.el.id : null);
    if (role === 'tabpanel') set('aria-labelledby', node.tab ? node.tab.el.id : null);
    if (node.arrow) this.arrow(node, popup);
    if (field && role === 'combobox') set('aria-autocomplete', n.popup === 'dialog' ? 'none' : 'list');
    if (field) { set('placeholder', n.placeholder); set('dir', n.dir); }
    if (parent && kind === 'div' && !parent.isBox) { parent.isBox = true; parent.el.classList.add('box'); }

    this.describeBy(node, role === 'dialog' ? n.value || n.description : n.description, set);
    // what waits out of view beside the example would make the page wider
    const x = n.rect[0] >= this.wide ? this.wide - n.rect[2] + n.rect[0] : n.rect[0];
    set('style', 'left:' + (x - from[0]) + 'px;top:' + (n.rect[1] - from[1]) + 'px;width:' + (n.rect[2] - n.rect[0]) + 'px;height:' + (n.rect[3] - n.rect[1]) + 'px' + (field ? this.inset(node) : ''));
    for (const more of [node.box, role !== 'dialog' && node.note]) if (more) [more.style.left, more.style.top] = [el.style.left, el.style.top];
    if (field) this.value(node);
  }

  cells(node, set) {
    const { n, role } = node;
    if (/^(grid|treegrid|table)$/.test(role)) {
      // The header is a row too, the first one.
      if (n.cell) { set('aria-rowcount', n.cell[0] + node.base); set('aria-colcount', n.cell[1]); }
    } else if (role === 'row') {
      const first = node.parent ? node.parent.base : 1;
      set('aria-rowindex', node.next && node.next.cell ? node.next.cell[0] + first : n.position ? n.position[0] + first : null);
    } else if (n.cell) {
      set('aria-colindex', n.cell[1]);
    }
  }

  // At the end of the box of the field, on the left when it goes from right to left: a square of its height.
  arrow(node, popup) {
    const { arrow, n, el } = node, t = n.text || [0, n.rect[1], n.rect[3] - n.rect[1]], side = t[2];
    const from = (node.parent || this.root).rect;
    for (const [name, value] of [
      ['aria-label', el.getAttribute('aria-label')], ['aria-haspopup', el.getAttribute('aria-haspopup')], ['aria-expanded', String(Boolean(n.expanded))],
      ['aria-controls', popup ? popup.el.id : null], ['aria-disabled', n.disabled ? 'true' : null],
      ['style', 'left:' + ((this.rtl ? n.rect[0] : n.rect[2] - side) - from[0]) + 'px;top:' + (t[1] - from[1]) + 'px;width:' + side + 'px;height:' + side + 'px'],
    ]) attribute(arrow, name, value);
  }

  // A list when it has the items of one; the button of a field is only next to it.
  boxOf(node, list) {
    const box = node.box = document.createElement('div');
    box.id = node.el.id + '-items';
    box.className = 'box';
    if (list) {
      box.setAttribute('role', 'list');
      box.setAttribute('aria-label', node.n.name || '');
      this.set(node, 'aria-controls', box.id);
    }
    [box.style.left, box.style.top] = [node.el.style.left, node.el.style.top];
    this.beside(node, box);
  }

  // Puts something new after an element, where the next one of the same owner goes after it.
  beside(node, more) {
    const owner = node.parent || this.root;
    node.el.parentNode.insertBefore(more, node.el.nextSibling);
    if (owner.last === node.el) owner.last = more;
  }

  // A description is text next to its component, to be read in passing too; of an item, only pointed at.
  describeBy(node, text, set) {
    // a dialog may have it as a text of its own
    if (node.role === 'dialog') for (const other of this.nodes.values()) if (text && other.parent === node && !other.role && other.n.name === text) {
      if (node.note) node.note.remove();
      node.note = null;
      node.first = node.text;
      return set('aria-describedby', other.el.id);
    }
    if (text && !node.note) {
      node.note = document.createElement(node.role === 'dialog' ? 'p' : 'span');
      node.note.id = node.el.id + '-note';
      if (node.role === 'dialog') {
        node.el.insertBefore(node.note, node.text.nextSibling);
        node.first = node.note;
      } else if (node.n.item !== undefined || (node.parent && node.parent.role !== 'dialog' && node.parent.role !== 'group')) this.notes.appendChild(node.note);
      else this.beside(node, node.note);
    }
    if (node.note && node.note.textContent !== (text || '')) node.note.textContent = text || '';
    set('aria-describedby', text ? node.note.id : null);
  }

  // Puts the text of a field under the one the engine draws. How far it scrolled comes from where the first line
  // went from where it is when nothing is scrolled. Places are from the side the window starts from.
  inset(node) {
    const { n } = node, t = n.text;
    if (!t) return '';
    const from = (x) => (this.rtl ? n.rect[2] - x : x - n.rect[0]);
    const x = from(t[0]), y = t[1] - n.rect[1], width = n.rect[2] - n.rect[0];
    // An element aligns by its own direction, and the engine by that of the window.
    const align = n.dir ? ';text-align:' + (this.rtl ? 'right' : 'left') : '';
    const home = node.home || (node.home = [x, y]);
    if (!n.focused || x > home[0]) home[0] = x;
    if (!n.focused || y > home[1]) home[1] = y;
    node.scroll = [home[0] - x, home[1] - y];
    const wrap = this.wrap(n.value || '', t.slice(3));
    const right = wrap ? Math.max(0, width - home[0] - wrap) : home[0];
    const pad = (end, start, bottom) => ';padding:' + home[1] + 'px ' + (this.rtl ? start : end) + 'px ' + bottom + 'px ' + (this.rtl ? end : start) + 'px;line-height:' + t[2] + 'px' + align;
    if (n.dir && !n.multiline) {
      // Its text starts at the other side and scrolls from there: what goes out of the field on each side is the scroll.
      const back = width - from(n.far);
      node.scroll = [Math.max(0, -back), 0];
      return pad(Math.max(0, back), Math.max(0, x), 0);
    }
    const bottom = n.multiline ? 0 : Math.max(0, n.rect[3] - n.rect[1] - home[1] - t[2]);
    return pad(right, home[0], bottom);
  }

  // A width at which the browser breaks a text where the engine did: a screen reader reads the lines of the browser.
  // It is between its longest line and the first one with room for the next word. The two do not measure the same:
  // the fonts of the old systems advance by whole pixels.
  wrap(value, starts) {
    if (!starts.length) return 0;
    pen.font = this.mirror.style.font;
    const wide = (text) => pen.measureText(text).width;
    let least = 0, most = Infinity;
    [0].concat(starts).forEach((from, i) => {
      const line = value.slice(from, starts[i]);
      least = Math.max(least, wide(line.replace(/\s+$/, '')));
      if (i < starts.length && !line.endsWith('\n')) most = Math.min(most, wide(line + /^\S*/.exec(value.slice(starts[i]))[0]));
    });
    return most === Infinity ? 0 : Math.max(least + 0.5, (least + most) / 2);
  }

  // The text the engine has, put in the element. Its history of undo stays when the change is done as an edit, which
  // only works in the element with the focus.
  value(node) {
    const { el, n } = node, want = n.value || '';
    if (this.composing || el.value === want) return;
    if (document.activeElement === el && !el.readOnly) {
      const [from, to, text] = change(el.value, want, want.length);
      el.setSelectionRange(from, to);
      document.execCommand(text ? 'insertText' : 'delete', false, text);
    }
    if (el.value !== want) el.value = want;
  }

  // Caret and selection of the field with the focus.
  caret(node) {
    if (this.composing || node.kind === 'div' || node.kind === 'range' || document.activeElement !== node.el) return;
    this.value(node);
    const at = ex.uui_caret(this.id, node.line); // before the buffer: a call may make the memory grow, which leaves the old one empty
    const [anchor, caret] = new Int32Array(ex.memory.buffer, at, 2);
    if (anchor < 0) return;
    node.at = [anchor, caret];
    const now = selection(node.el);
    if (now[0] !== anchor || now[1] !== caret) node.el.setSelectionRange(Math.min(anchor, caret), Math.max(anchor, caret), caret < anchor ? 'backward' : 'forward');
    if (node.scroll) { scrollField(node.el, node.scroll[0]); node.el.scrollTop = node.scroll[1]; }
  }

  // The line that has the DOM focus, by the focus of the engine; and in `active` the one it points at.
  target() {
    let node = this.focused, list = node;
    if (!node) return null;
    // The list of a combo box may have the focus in the engine; it is still the combo box for a screen reader.
    for (const n of this.nodes.values()) {
      if (n.role !== 'combobox' || n.n.opens === undefined) continue;
      const popup = this.nodes.get(String(n.n.opens));
      if (popup && popup.role === 'listbox' && (n === node || popup === node)) { node = n; list = popup; }
    }
    const item = list.n.active === undefined ? null : this.nodes.get(list.key + '-' + list.n.active) || null;
    if (item && (item.beside || (item.parent && item.parent.beside) || !KEEPS_FOCUS.test(node.role))) return { node: item, active: null };
    return { node, active: item };
  }

  focus() {
    const target = this.target(), pointing = target && target.active ? target.node : null;
    if (this.pointing && this.pointing !== pointing) this.set(this.pointing, 'aria-activedescendant', null);
    this.pointing = pointing;
    if (pointing) this.set(pointing, 'aria-activedescendant', target.active.el.id);
    if (!this.inside || this.away) return;
    // With nothing focused in the engine the keys still go to it, from the whole example.
    const el = target ? target.node.el : this.el;
    // Firefox tells of a new menu after a focus given in it at once, and NVDA then keeps the next Escape for itself.
    const menu = target && target.node.parent;
    if (menu && menu.role === 'menu' && !menu.told) {
      menu.told = true;
      // The menu that was here before took the focus with it: what opened this one has it meanwhile.
      const opener = this.el.contains(document.activeElement) ? null : Array.from(this.nodes.values()).filter((n) => n.n.expanded && n.n.popup && n.kind === 'div').pop();
      if (opener) {
        if (!opener.el.hasAttribute('tabindex')) opener.el.tabIndex = -1;
        opener.el.focus({ preventScroll: true });
      }
      setTimeout(() => { if (this.id >= 0) this.focus(); }, 50);
      return;
    }
    if (document.activeElement !== el) {
      if (!el.hasAttribute('tabindex')) el.tabIndex = -1;
      el.focus({ preventScroll: true });
      if (this.follow) this.show(el);
    }
    if (target) this.caret(target.node);
    const current = target && (target.active || target.node);
    if (this.follow && current !== this.current) this.show(current ? current.el : el);
    this.current = current;
    this.follow = false;
  }

  // The page scrolls to what the keyboard went to.
  show(el) {
    const r = el.getBoundingClientRect(), top = $('top').offsetHeight + 8;
    if (r.top < top) window.scrollBy(0, r.top - top);
    else if (r.bottom > window.innerHeight) window.scrollBy(0, Math.min(r.bottom - window.innerHeight + 8, r.top - top));
  }

  // Tab stops only at the ends while the focus is out, and only at the one with the focus while it is in: from there on
  // the engine says where it goes, until it lets it out.
  entrances() {
    const stops = this.stops.filter((node) => !node.behind);
    const ends = [stops[0], stops[stops.length - 1]].filter(Boolean).map((node) => {
      const item = node.n.active !== undefined && !KEEPS_FOCUS.test(node.role) && this.nodes.get(node.key + '-' + node.n.active);
      return item || node;
    });
    for (const node of this.nodes.values()) {
      const open = !node.behind && (this.inside ? document.activeElement === node.el : ends.includes(node));
      const can = (node.n.stop && (node.n.active === undefined || KEEPS_FOCUS.test(node.role))) || INTERACTIVE.test(node.role) || node === this.focused || document.activeElement === node.el;
      this.set(node, 'tabindex', open ? '0' : can && !node.n.disabled ? '-1' : null);
    }
    this.el.tabIndex = -1;
  }

  copied() {
    const copied = ex.uui_copied(this.id);
    if (copied >= 0 && navigator.clipboard) navigator.clipboard.writeText(out(copied)).catch(() => {});
  }

  after() {
    this.copied();
    this.el.style.cursor = CURSORS[ex.uui_cursor(this.id)];
    this.wake();
  }

  // After an input: the drawing at the next frame, the elements now.
  answer() {
    this.after();
    this.describe();
  }

  // Gives the keyboard to the example.
  take() {
    this.inside = true;
    this.away = false;
  }

  // The line an element is of.
  lineOf(el) {
    while (el && el !== this.el && !el.line) el = el.parentNode;
    return (el && el.line) || null;
  }

  // The browser changed the text of a field: typing, an input method, a correction, a paste, a drag, undo.
  typed(node) {
    const { el } = node, before = node.n.value || '', now = el.value;
    if (now === before) return;
    const at = selection(el);
    const [from, to, text] = change(before, now, el.selectionEnd);
    give(text);
    send(this, 'uui_edit', node.line, from, to);
    this.answer();
    // where the browser left the caret, when the text is the same in both
    if (this.composing || el.value !== now || !this.nodes.has(node.key)) return;
    this.select(node, at);
  }

  select(node, [anchor, caret]) {
    if (node.at && node.at[0] === anchor && node.at[1] === caret) return;
    send(this, 'uui_select', node.line, anchor, caret);
    this.answer();
  }

  // The selection of the browser changed: by a screen reader or a finger, or by this page, which is no news.
  selected() {
    const el = document.activeElement, node = this.inside && !this.busy && !this.composing && this.lineOf(el);
    if (!node || node.kind === 'div' || node.kind === 'range' || el.value !== (node.n.value || '')) return;
    this.select(node, selection(el));
  }

  at(e) {
    const r = this.canvas.getBoundingClientRect();
    return [Math.floor((e.clientX - r.left) * this.dpr), Math.floor((e.clientY - r.top) * this.dpr)];
  }

  listen() {
    const { canvas, el } = this;
    const mods = (e) => (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.altKey ? 4 : 0) | (e.metaKey ? 8 : 0);
    // The elements are over the drawing so that a screen reader finds them by the place on the screen; what the
    // pointer does goes to the engine by its position all the same.
    const pointer = (kind, e, count) => {
      if (this.id < 0) return;
      const [x, y] = this.at(e);
      send(this, 'uui_pointer', kind, x, y, count, mods(e));
      this.after();
    };
    const touched = (e) => { const node = e.pointerType === 'touch' && this.lineOf(e.target); return node && node.kind !== 'div' && node.kind !== 'range'; };
    let clicks = 0, when = 0, where = [0, 0], finger = false;
    el.addEventListener('pointerdown', (e) => {
      if ((e.button !== 0 && e.button !== 2) || this.id < 0) return;
      this.pressed = true;
      // A finger in a field goes on to the browser, which opens the virtual keyboard and the selection handles.
      finger = touched(e);
      if (!finger) {
        e.preventDefault();
        canvas.setPointerCapture(e.pointerId);
      }
      this.take();
      const p = this.at(e);
      const near = Math.abs(p[0] - where[0]) < 4 * this.dpr && Math.abs(p[1] - where[1]) < 4 * this.dpr;
      clicks = near && e.timeStamp - when < 500 ? clicks + 1 : 1;
      when = e.timeStamp;
      where = p;
      pointer(0, e, 0);
      pointer(e.button ? 4 : 1, e, clicks);
      this.describe();
    });
    // The focus and the selection of the browser are not for the mouse to change.
    el.addEventListener('mousedown', (e) => { if (!finger) e.preventDefault(); });
    el.addEventListener('pointermove', (e) => pointer(0, e, 0));
    el.addEventListener('pointerup', (e) => { pointer(2, e, 0); if (this.id >= 0) this.describe(); });
    el.addEventListener('pointercancel', (e) => { pointer(3, e, 0); pointer(2, e, 0); });
    el.addEventListener('pointerleave', (e) => pointer(3, e, 0));
    el.addEventListener('contextmenu', (e) => { if (!finger) e.preventDefault(); });
    el.addEventListener('wheel', (e) => {
      if (e.ctrlKey || this.id < 0) return;
      const [x, y] = this.at(e);
      const dy = Math.round((e.deltaY * (e.deltaMode === 1 ? 20 : 1)) * this.dpr);
      // The page scrolls when nothing in the example does.
      if (send(this, 'uui_wheel', x, y, dy)) e.preventDefault();
      this.after();
    }, { passive: false });
    // The click of a screen reader has no press before it.
    el.addEventListener('click', (e) => {
      const real = this.pressed && e.detail > 0, node = e.target.field || this.lineOf(e.target);
      this.pressed = false;
      if (real || !node || !node.role || this.id < 0) return;
      this.take();
      const action = e.target.field ? (node.n.expanded ? DO.collapse : DO.expand) : node.kind === 'div' ? DO.activate : DO.focus;
      send(this, 'uui_do', node.line, action, 0);
      this.answer();
    });

    el.addEventListener('keydown', (e) => {
      if (e.isComposing || e.keyCode === 229 || this.id < 0) return;
      const node = this.lineOf(e.target), own = Boolean(node) && node.kind !== 'div', field = own && node.kind !== 'range';
      const known = KEYS.indexOf(e.key);
      const fn = /^F(\d+)$/.exec(e.key);
      const chord = e.ctrlKey || e.metaKey || e.altKey;
      // AltGr comes as Ctrl+Alt and types characters.
      const letter = chord && !(e.ctrlKey && e.altKey) && e.key.length === 1;
      // To undo is for the browser, which has what was written in its own field; the text comes back by its `input`.
      if (field && letter && !e.altKey && /^[zy]$/i.test(e.key)) return;
      const code = known >= 0 ? known : fn ? 100 + Number(fn[1]) : letter ? 1000 + e.key.toLowerCase().codePointAt(0) : -1;
      if (code < 0) {
        // Outside of a field nothing else types.
        if (!field && !chord && Array.from(e.key).length === 1) {
          if (send(this, 'uui_char', e.key.codePointAt(0))) e.preventDefault();
          this.follow = true;
          this.answer();
        }
        return;
      }
      const used = send(this, 'uui_key', code, mods(e));
      // A space goes as text after its key: a field types it by itself.
      if (used === 2 && field) return this.after();
      if (used === 2) send(this, 'uui_char', 32);
      // The paste event brings the text of Ctrl+V. What the engine does nothing with is not for the element to do.
      const moves = own && known >= 4 && known <= (field ? 9 : 11) && !e.altKey && !e.metaKey;
      if ((used && !ex.uui_wants_paste(this.id)) || moves) e.preventDefault();
      this.after();
      if (!used && e.key === 'Tab') return; // the browser goes on from this element
      this.follow = true;
      this.describe();
    });
    const field = (e) => { const node = !this.busy && this.id >= 0 && this.lineOf(e.target); return node && node.kind !== 'div' ? node : null; };
    el.addEventListener('input', (e) => {
      const node = field(e);
      if (!node) return;
      if (node.kind !== 'range') return this.typed(node);
      // A gesture of a touch screen reader. The number may not be one the component takes: its step may be larger than
      // the one of the element, and then it goes one of its own.
      const before = node.n.range[0], wanted = Number(node.el.value);
      const act = (action) => { send(this, 'uui_do', node.line, action, wanted); this.lines = ''; this.answer(); };
      act(DO.set);
      if (wanted !== before && this.nodes.get(node.key) === node && node.n.range[0] === before) act(wanted > before ? DO.increase : DO.decrease);
    });
    // The engine shows what is being composed as text; the element is left to the input method until it ends.
    el.addEventListener('compositionstart', () => { this.composing = true; });
    el.addEventListener('compositionend', (e) => {
      const node = field(e);
      if (node) this.typed(node);
      this.composing = false;
      this.answer();
    });
    el.addEventListener('paste', (e) => {
      if (this.id < 0) return;
      e.preventDefault();
      give(e.clipboardData.getData('text/plain'));
      send(this, 'uui_paste');
      this.answer();
    });
    el.addEventListener('select', () => this.selected());

    el.addEventListener('focusin', (e) => {
      // The arrow of a field gives the focus to it; not when it is open, which would close it before the click.
      const field = e.target.field;
      if (this.busy || (field && field.n.expanded)) return;
      const enters = !this.inside, node = field || this.lineOf(e.target);
      this.inside = true;
      if (this.id < 0 || this.old) { this.fit(); this.describe(); }
      if (this.away) send(this, 'uui_active', 1); // back from another window, the example still has its focus
      else {
        const target = this.target();
        const there = node && ((target && target.node === node) || send(this, 'uui_do', node.line, DO.focus, 0));
        if (!there && enters) send(this, 'uui_key', 3, back ? 1 : 0);
        el.classList.toggle('in', enters || el.classList.contains('in'));
        this.follow = enters;
      }
      this.away = false;
      this.answer();
    });
    el.addEventListener('focusout', (e) => {
      if (this.busy || !this.inside || (e.relatedTarget && el.contains(e.relatedTarget))) return;
      el.classList.remove('in');
      this.away = document.activeElement === e.target;
      if (this.away) send(this, 'uui_active', 0);
      else {
        this.inside = false;
        send(this, 'uui_blur');
      }
      this.answer();
    });
  }
}

document.addEventListener('selectionchange', () => { for (const s of open) if (s.inside) s.selected(); });

// Which way Tab goes, to enter an example by the right end.
let back = false;
document.addEventListener('keydown', (e) => { if (e.key === 'Tab') back = e.shiftKey; }, true);

// ----- tokens -----

// The engine gives a line `name: value` for each token of the theme in use.
const tokensOf = (stage) => out(ex.uui_tokens(stage.id)).trim().split('\n').map((line) => line.split(': '));
const variable = (name) => '--' + name.replace(/\./g, '-');
const known = {}; // the tokens of each theme: name, CSS variable and whether it is a colour

// The tokens given as CSS variables. They are read when an example gets its theme or its size, never while it paints.
function variables(stage, theme) {
  known[theme] = known[theme] || tokensOf(stage).map(([name, value]) => [name, variable(name), value[0] === '#']);
  const style = getComputedStyle(stage.el);
  const found = {};
  for (const [name, css, color] of known[theme]) {
    const given = style.getPropertyValue(css).trim();
    const value = given && color ? hex(given) : given;
    if (value) found[name] = value;
  }
  return found;
}

// Any CSS colour without transparency, as the engine reads it.
const palette = document.createElement('canvas').getContext('2d');
// The canvas keeps the colour it had when the new one is not valid: empty then, and the theme's value stays.
function hex(color) {
  const over = (first) => { palette.fillStyle = first; palette.fillStyle = color; return palette.fillStyle; };
  const found = over('#000');
  return found === over('#fff') ? found : '';
}

// What each token is for, a line `name<tab>meaning`; those of Material without one say it in their names.
let meanings = null;
const meaning = (name) => {
  meanings = meanings || new Map(out(ex.uui_meanings()).trim().split('\n').map((line) => line.split('\t')));
  return meanings.get(name) || '';
};

// The tokens of movement: words, and not of a theme.
const MOVES = /^uui\.motion/;

// The list of tokens of the Tokens page; null on the others.
let panel = null;

function tokenPanel(main, stage) {
  const box = main.appendChild(document.createElement('div'));
  box.className = 'tokens';
  box.innerHTML = '<div class="tools"><label>Filter <input type="search" id="token-filter" placeholder="size.button"></label>' +
    '<label><input type="checkbox" id="token-changed"> Changed only</label>' +
    '<button type="button" id="token-copy">Copy as CSS</button><button type="button" id="token-reset">Reset all</button>' +
    '<span id="token-count" role="status"></span></div><div class="list" role="group" aria-label="Tokens" tabindex="0"></div>';
  const list = box.lastChild;
  let rows = new Map(), theme = '', frame = 0;
  const changed = () => Object.assign({}, look.tokens[theme], look.motion);
  const shown = () => Array.from(rows).filter(([, row]) => !row.el.hidden);

  const filter = () => {
    const words = $('token-filter').value.toLowerCase().split(/\s+/);
    for (const [name, row] of rows) row.el.hidden = !words.every((w) => name.includes(w) || variable(name).includes(w) || row.about.includes(w)) || ($('token-changed').checked && !(name in changed()));
    $('token-count').textContent = shown().length + ' of ' + rows.size;
  };
  // One change of the examples for each frame, however fast the input is.
  const apply = () => { frame = frame || requestAnimationFrame(() => { frame = 0; saveLook(); refit(); }); };
  const set = (name, value) => {
    const own = Object.assign({}, MOVES.test(name) ? look.motion : look.tokens[theme]);
    if (value) own[name] = value;
    else delete own[name];
    if (MOVES.test(name)) look.motion = own;
    else look.tokens[theme] = own;
    showMotion();
    apply();
  };
  const make = (name, value) => {
    const color = value[0] === '#', moves = MOVES.test(name);
    const el = document.createElement('div');
    el.innerHTML = '<code></code>' + (moves ? '<select><option>auto</option><option>on</option><option>off</option></select>' : '<input>') + '<span></span><button type="button" title="Reset">&#x21ba;</button><small></small>';
    const [code, input, unit, reset, small] = el.children;
    small.textContent = meaning(name);
    code.textContent = code.title = name;
    if (!moves) input.type = color ? 'color' : 'number';
    input.setAttribute('aria-label', name);
    const px = /px$|^full$/.test(value) ? 'px' : '';
    input.oninput = () => { if (input.value) set(name, color ? input.value.toUpperCase() : input.value + px); };
    if (moves) input.oninput = () => set(name, input.value === 'auto' ? '' : input.value);
    reset.setAttribute('aria-label', 'Reset ' + name);
    reset.onclick = () => set(name, '');
    return { el, input, unit, reset, color, moves, px, about: small.textContent.toLowerCase() };
  };

  panel = {
    // Shows the values the engine has: a change of one token reaches those that point to it.
    update() {
      const tokens = tokensOf(stage);
      if (theme !== look.theme) {
        theme = look.theme;
        rows = new Map(tokens.map(([name, value]) => [name, make(name, value)]));
        list.textContent = '';
        for (const row of rows.values()) list.appendChild(row.el);
      }
      for (const [name, value] of tokens) {
        const row = rows.get(name), text = row.moves ? value : row.color ? value.toLowerCase() : String(parseInt(value, 10) || (value === 'full' ? '' : 0));
        if (document.activeElement !== row.input && row.input.value !== text) row.input.value = text;
        if (!row.moves) row.input.placeholder = value;
        row.unit.textContent = row.color ? value : row.px;
        row.reset.hidden = !(name in changed());
      }
      filter();
    },
  };
  $('token-filter').oninput = $('token-changed').onchange = filter;
  $('token-reset').onclick = () => { delete look.tokens[theme]; look.motion = {}; showMotion(); apply(); };
  $('token-copy').onclick = () => {
    const css = tokensOf(stage).filter(([name]) => !rows.get(name).el.hidden).map(([name, value]) => '  ' + variable(name) + ': ' + value + ';\n');
    const done = (text) => { $('token-count').textContent = text; };
    navigator.clipboard.writeText('.stage {\n' + css.join('') + '}\n').then(() => done('Copied ' + css.length), () => done('The browser did not allow it'));
  };
}

const SHEET = '.stage {\n  --uui-size-button: 34px;\n  --uui-corner-button: 17px;\n  --uui-color-accent: rebeccapurple;\n}\n';

function styleSheet(main) {
  const section = main.appendChild(document.createElement('section'));
  section.innerHTML = '<h2>From a style sheet</h2><p>On the web a token is also a CSS variable: its name with hyphens in place of the dots, on the element of the component or on any one around it. Any theme takes the <code>--uui-*</code> ones, and Material its own <code>--md-*</code> too. The cascade, media queries and <code>var()</code> work as everywhere else. A measure is a number of <code>px</code>, or <code>full</code> for a corner; a colour is any opaque one. The variables are read when a component gets its theme or its size, not at every frame.</p>' +
    '<label><input type="checkbox" id="sheet-on"> Use this style sheet in the examples of this page</label><textarea id="sheet" rows="6" spellcheck="false" aria-label="Style sheet"></textarea><style></style>';
  const sheet = section.querySelector('style');
  $('sheet').value = SHEET;
  $('sheet').oninput = $('sheet-on').onchange = () => {
    sheet.textContent = $('sheet-on').checked ? $('sheet').value : '';
    refit();
  };
}

// ----- look -----

const themeIndex = (id) => Math.max(0, catalogue.themes.findIndex((t) => t.id === id));

function choose(pinned, scale, rtl) {
  const own = pinned || look;
  const style = themeIndex(own.theme);
  const frame = own.frame ? themeIndex(own.frame) : style;
  ex.uui_choose(style, frame, own.dark ? 1 : 0, own.scheme || 0, look.low ? 1 : 0, Math.round(scale * 65536), rtl ? 1 : 0);
}

function showLook() {
  const theme = catalogue.themes[themeIndex(look.theme)];
  const frame = catalogue.themes[themeIndex(look.frame || look.theme)];
  $('theme').value = theme.id;
  $('frame').value = look.frame;
  $('dark-box').hidden = !theme.dark && !frame.dark;
  $('low-box').hidden = theme.id.indexOf('material') !== 0;
  $('scheme-box').hidden = theme.schemes.length === 0;
  if (look.scheme >= theme.schemes.length) look.scheme = 0;
  $('scheme').innerHTML = theme.schemes.map((s, i) => '<option value="' + i + '">' + s + '</option>').join('');
  $('scheme').value = String(look.scheme);
  $('dark').checked = look.dark;
  $('low').checked = look.low;
  $('zoom').value = String(look.zoom);
  $('direction').value = look.direction;
  showMotion();
  saveLook();
}

$('changed-reset').onclick = () => {
  delete look.tokens[look.theme];
  saveLook();
  refit();
  $('theme').focus(); // the button goes away
};

function showMotion() {
  $('motion-of-all').value = look.motion['uui.motion'] || '';
}

// The changes of the Tokens page stay in the browser and reach every page: without a word about it, the theme seems to be like that.
function showChanged() {
  const names = Object.keys(look.tokens[look.theme] || {}), n = names.length;
  $('changed').textContent = n ? n + (n > 1 ? ' tokens' : ' token') + ' of this theme changed by you' : '';
  $('changed').title = names.join(', ');
  $('changed-reset').hidden = !n;
}

function saveLook() {
  showChanged();
  try { localStorage.setItem('uui-look', JSON.stringify(look)); } catch (e) { /* private mode */ }
}

// What was saved may come from another version of the page.
function loadLook() {
  try { Object.assign(look, JSON.parse(localStorage.getItem('uui-look') || '{}')); } catch (e) { /* private mode */ }
  const now = (id) => (catalogue.themes.some((t) => t.id === id) ? id : /^material/.test(id) ? 'material' : '');
  look.theme = now(look.theme) || catalogue.themes[0].id;
  look.frame = now(look.frame);
  for (const key of ['tokens', 'motion']) if (!look[key] || typeof look[key] !== 'object') look[key] = {};
}

// ----- pages -----

const escape = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
const paint = (code) => escape(code).replace(/(\/\/.*)|("(?:[^"\\]|\\.)*")|\b(use|pub|fn|let|mut|match|if|else|move|impl|for|in|as|true|false|const|static|struct|return)\b/g,
  (all, comment, string) => (comment ? '<u>' + all + '</u>' : string ? '<i>' + all + '</i>' : '<b>' + all + '</b>'));

// Makes the examples away from the screen, after the others are painted: a screen reader looks for the next button or
// field without scrolling. One at a time, so that the page answers between them; they are not painted.
let rest = null; // the work under way; null when there is none
function makeRest() {
  if (rest) return;
  const work = rest = {};
  const next = () => {
    if (rest !== work) return; // another page
    const stage = open.find((s) => s.id < 0 || s.old);
    if (!stage) { rest = null; return; }
    stage.fit();
    stage.describe();
    setTimeout(next);
  };
  // after the frame that paints the ones on the screen
  requestAnimationFrame(() => setTimeout(next, 50));
}

const watcher = new IntersectionObserver((entries) => {
  for (const e of entries) {
    const stage = open.find((s) => s.el === e.target);
    if (!stage) continue;
    stage.seen = e.isIntersecting;
    if (stage.seen && (stage.id < 0 || stage.old)) stage.fit();
    stage.wake();
  }
  makeRest();
}, { rootMargin: '200px' });

function addExample(main, example, pinned, heading) {
  const section = document.createElement('section');
  section.id = example.id + (pinned ? '-' + open.length : '');
  const level = main.id === 'main' ? 'h2' : 'h3';
  section.innerHTML = '<' + level + '></' + level + '><p></p>';
  section.firstChild.textContent = heading || example.title;
  if (pinned) section.lastChild.remove();
  else section.lastChild.textContent = example.note;
  const stage = new Stage(example, pinned);
  // Keeps the page still until the example is made. With the height alone the canvas would keep its proportions.
  stage.canvas.style.width = '100%';
  stage.canvas.style.height = example.height + 'px';
  section.append(stage.el, stage.last);
  const details = document.createElement('details');
  details.innerHTML = '<summary>Code<span class="unseen">&nbsp;of ' + escape(section.firstChild.textContent) + '</span></summary><pre tabindex="0" role="group" aria-label="Code"><code>' + paint(example.code) + '</code></pre>';
  section.append(details);
  main.append(section);
  open.push(stage);
  watcher.observe(stage.el);
}

const slug = (area) => area.toLowerCase().replace(/[^a-z0-9]+/g, '-');

function show() {
  const id = location.hash.slice(1) || 'overview';
  const areas = Array.from(new Set(catalogue.examples.map((e) => e.area)));
  const main = $('main');
  for (const s of open) { watcher.unobserve(s.el); s.close(); }
  open = [];
  rest = null;
  panel = null;
  main.innerHTML = '<h1 id="title"></h1>';
  const about = (title, lines) => {
    main.firstChild.textContent = title;
    document.title = title + ' · Universal UI';
    for (const line of lines) main.appendChild(document.createElement('p')).textContent = line;
  };
  const find = (name) => catalogue.examples.find((e) => e.id === name);
  const theme = THEME_PAGES.find((t) => t.id === id);
  const area = areas.find((a) => slug(a) === id && a !== 'Tokens');
  if (theme) {
    about(theme.title, theme.text.concat('The examples on this page keep their own theme; the theme picker does not change them.'));
    for (const [name, look, options] of theme.show) {
      const pinned = Object.assign({ theme: look }, options);
      const label = catalogue.themes[themeIndex(look)].name + (pinned.dark ? ', dark' : '');
      addExample(main, find(name), pinned, find(name).title + ': ' + label);
    }
  } else if (id === 'tokens') {
    about('Tokens', [
      'A token is a value of the theme with a name, as in Material 3. An app changes it without writing a theme, and every component that uses it follows. The names uui.* exist in every theme; Material also has its own md.* ones, from the reference (md.ref) to the role (md.sys) and the component (md.comp).',
      'These are the tokens of the theme chosen above. A change here reaches every example with that theme, on all the pages, and stays in this browser. Copy as CSS takes the ones the list shows.',
    ]);
    addExample(main, find('settings'));
    // The list needs a theme running, and is under an example to show what it does.
    open[0].fit();
    tokenPanel(main, open[0]);
    panel.update();
    styleSheet(main);
    for (const name of ['tokens', 'window']) addExample(main, find(name));
  } else if (area) {
    const page = AREA_PAGES[id];
    about(area, page ? page.text : []);
    if (page) {
      const slices = main.appendChild(document.createElement('ol'));
      slices.setAttribute('aria-label', 'Slices');
      slices.innerHTML = page.slices.map(([done, name, what]) => '<li><strong>' + escape(name) + '</strong> (' + (done ? 'done' : 'to come') + ')' + (what ? ': ' + escape(what) : '') + '</li>').join('');
    }
    for (const e of catalogue.examples) if (e.area === area) addExample(main, e);
  } else if (find(id)) {
    about(find(id).area, []);
    addExample(main, find(id));
  } else {
    about('Overview', [
      'Every example here runs in the Rust engine, compiled to WebAssembly, and is painted on a canvas. The pickers above change the theme of the controls and the theme of the window frame, separately.',
      'The API is a first version, open to review.',
    ]);
    addExample(main, find('window'));
    const h = main.appendChild(document.createElement('h2'));
    h.textContent = 'The same window in each theme';
    h.className = 'part';
    const pair = main.appendChild(document.createElement('div'));
    pair.className = 'pair';
    for (const t of catalogue.themes) addExample(pair, find('window'), { theme: t.id }, t.name);
  }
  const link = (to, name) => '<a href="#' + to + '"' + (to === id ? ' aria-current="page"' : '') + '>' + escape(name) + '</a>';
  const list = (links, title) => '<ul' + (title ? ' aria-label="' + title + '"' : '') + '><li>' + links.join('</li><li>') + '</li></ul>';
  $('nav').innerHTML = list([link('overview', 'Overview')]) + '<h2>Themes</h2>' + list(THEME_PAGES.map((t) => link(t.id, t.title)), 'Themes') +
    '<h2>Components</h2>' + list([link('tokens', 'Tokens')].concat(areas.filter((a) => a !== 'Tokens').map((a) => link(slug(a), a))), 'Components') +
    '<h2>About</h2>' + list(['<a href="licences.txt">Licences</a>'], 'About');
  window.scrollTo(0, 0);
}

function refit() {
  // what is not on the screen can wait
  for (const s of open) {
    if (s.seen || (panel && s === open[0])) s.fit(); // the list of tokens is of the first one
    else s.old = true;
  }
  makeRest();
  if (panel) panel.update();
}

function start() {
  catalogue = JSON.parse(out(ex.uui_catalogue()));
  catalogue.examples.forEach((e, i) => { e.index = i; });
  loadLook();
  const options = catalogue.themes.map((t) => '<option value="' + t.id + '">' + escape(t.name) + '</option>').join('');
  $('theme').innerHTML = options;
  $('frame').innerHTML = '<option value="">Same as theme</option>' + options;
  const change = (id, get, key = id) => $(id).addEventListener('change', (e) => { look[key] = get(e.target); showLook(); refit(); });
  change('theme', (el) => el.value);
  change('frame', (el) => el.value);
  change('scheme', (el) => Number(el.value));
  change('zoom', (el) => Number(el.value));
  change('direction', (el) => el.value);
  change('dark', (el) => el.checked);
  change('low', (el) => el.checked);
  change('motion-of-all', (el) => {
    const own = Object.assign({}, look.motion);
    if (el.value) own['uui.motion'] = el.value;
    else delete own['uui.motion'];
    return own;
  }, 'motion');
  // What is busy stands still or goes on at once; the rest is told with the next input.
  still.addEventListener('change', () => open.forEach((s) => s.wake()));
  // Not when only the height changes: a phone does that to show its keyboard, and a new size closes open lists.
  const room = () => window.innerWidth + ' ' + window.devicePixelRatio;
  let timer = 0, before = room();
  window.addEventListener('resize', () => {
    if (room() === before) return;
    before = room();
    clearTimeout(timer);
    timer = setTimeout(refit, 60);
  });
  // A style sheet may give other tokens to a dark page.
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', refit);
  // The direction of the page may change while it is open, and the engine only knows what it is told.
  const turned = new MutationObserver(refit);
  for (const el of [document.documentElement, document.body]) turned.observe(el, { attributes: true, attributeFilter: ['dir'] });
  // The address says which page it is, so this link cannot be left to the browser.
  $('skip').addEventListener('click', (e) => { e.preventDefault(); $('main').focus(); });
  window.addEventListener('hashchange', () => { show(); $('main').focus({ preventScroll: true }); });
  showLook();
  show();
}

fetch('uui_docs.wasm')
  .then((r) => { if (!r.ok) throw new Error('uui_docs.wasm: ' + r.status); return r.arrayBuffer(); })
  .then((bytes) => WebAssembly.instantiate(bytes, { text, page: strips }))
  .then((result) => { ex = result.instance.exports; start(); })
  .catch((e) => { $('main').textContent = 'The engine did not load (' + e.message + '). Build it with: node docs/site/build.mjs'; throw e; });
