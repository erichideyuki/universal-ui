// SPDX-License-Identifier: MPL-2.0
// The documentation page: loads the engine (uui_docs.wasm, made by build.mjs), and runs each example on a canvas.
'use strict';

const $ = (id) => document.getElementById(id);
const KEYS = ['Enter', ' ', 'Escape', 'Tab', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown', 'Backspace', 'Delete'];
const CURSORS = ['default', 'pointer', 'text', 'ew-resize', 'ns-resize', 'nwse-resize', 'nesw-resize'];
const FIELDS = ['textbox', 'searchbox', 'combobox'];
const still = window.matchMedia('(prefers-reduced-motion: reduce)');

// Pages about a theme: `show` lists [example, theme, options].
const THEME_PAGES = [
  { id: 'xp-like', title: 'XP-like', text: ['Most dimensions follow the original: a button of 75 by 23, a tab of 20, a slider thumb of 11 by 22. The others come from the controls of the same version that Windows still has, or are ours. The drawing, the colours and the icons are ours; docs/tema-xp-like.md has every measure and where it comes from.', 'The modern mode is the default. The era mode uses flat bands and hard corners, for old hardware. In the browser its text is smoothed all the same.'], show: [['window', 'xp-like'], ['window', 'xp-like-era'], ['settings', 'xp-like'], ['window_editor', 'xp-like']] },
  { id: '7-like', title: '7-like', text: ['Most dimensions follow the published ones of the original, which was not measured here; the others, such as the heights of rows and menus, are ours. The drawing is ours too. docs/tema-7-like.md has every measure and where it comes from.', 'The glass frame has levels. These examples show the translucent, the opaque and the plain ones; the blurred one needs a GPU renderer, which does not exist yet.'], show: [['window', '7-like'], ['window', '7-like-opaque'], ['window', '7-like-plain'], ['settings', '7-like'], ['window_notes', '7-like']] },
  { id: 'macos', title: 'macOS-like', text: ['The three windows show how an app declares its screen. In Notes the panes are flat, with a line between them; the editor has an inspector that can be hidden; the last one puts the contents in cards, as Material does.', 'The arrangement belongs to the app: Material and the Windows themes give the same panes, with their own drawing. The window buttons belong to the frame.', 'The accents and most colours are still written from memory of the original and are to be replaced. A few measures and the colours of the window buttons come from screenshots and from measurements published by developers; whether they may stay is an open decision (P13). The text sizes are the published ones, and the rest is our own.'], show: [['window_notes', 'macos'], ['window_notes', 'macos', { dark: true }], ['window_editor', 'macos'], ['window_editor', 'macos', { dark: true }], ['window_cards', 'macos'], ['window_cards', 'macos', { dark: true }], ['settings', 'macos']] },
  { id: 'material', title: 'Material', text: ['The names and values follow the published tokens of Material 3 (42.1.24), and an app changes them by the same names (see Tokens). The purple scheme is the published one; the others are computed from their seed. What Material has no token for is ours, under uui.*. Dense is the same theme with two steps of density: rows, menus and fields lose 8 px of height, and the default button is the published xsmall one (32) in place of the small one (40).', 'A press spreads from where the pointer is. With reduced motion only the pressed colour shows.'], show: [['settings', 'material'], ['settings', 'material-dense'], ['buttons', 'material'], ['menus', 'material'], ['menus', 'material-dense'], ['window_notes', 'material'], ['window_cards', 'material'], ['settings', 'material-dense', { dark: true }]] },
  { id: 'winui', title: 'WinUI 3', text: ['Ported from the XAML of WinUI 3 (MIT, release 2.7.2): colours, measures and states come from there. The colours stay translucent, so a control is right over any surface.', 'The window background is the solid colour that WinUI falls back to; the translucent materials (Mica and acrylic) and the animations between states are not here yet.'], show: [['settings', 'winui'], ['settings', 'winui', { dark: true }], ['window_notes', 'winui'], ['window_files', 'winui'], ['window_cards', 'winui', { dark: true }], ['buttons', 'winui'], ['menus', 'winui'], ['dialogs', 'winui']] },
  { id: 'ios', title: 'iOS', text: ['Ported from Cupertino, of Flutter (BSD-3): colours, measures and shadows come from there. Corners are continuous curves, a line is one pixel of the display, and a control that is held fades.', 'It is the look before Liquid Glass, which Cupertino does not have. iOS has no window frame, so the one around these examples is ours. In a narrow window each example shows one pane at a time, as on a phone.'], show: [['settings', 'ios'], ['settings', 'ios', { dark: true }], ['window_notes', 'ios'], ['window_files', 'ios'], ['window_cards', 'ios', { dark: true }], ['buttons', 'ios'], ['lists', 'ios'], ['dialogs', 'ios']] },
  { id: 'classic', title: 'Windows classic', text: ['Windows 3.11, 9x and 10/11 looks. 10/11 is one theme, with the common controls that Win32 programs have on both; WinUI is a theme of its own. Its dimensions and colours were read from the controls of a Windows 11 through public functions, and the shapes are drawn by us. Most dimensions of the 9x controls follow the original: they come from the vendor\'s guide and from the version 5 controls that Windows still has, not from a 95 or 98. Most of the measures of 3.11 are still our own.', 'From Windows 7 down the title bar is always separate from the contents. The browser only gives smoothed text, also where the original system did not smooth it.'], show: [['window', 'w311'], ['window', 'w9x'], ['window', 'w10'], ['settings', 'w9x'], ['settings', 'w10'], ['window_notes', 'w10'], ['window_notes', 'w9x']] },
];

let ex = null; // exports of the engine
let catalogue = null;
let open = []; // stages on the page
const look = { theme: 'xp-like', frame: '', scheme: 0, zoom: 0, dark: false, low: false, tokens: {} }; // tokens: what the panel changed, by theme and name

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
function give(text) {
  const bytes = new TextEncoder().encode(text);
  const at = ex.uui_input(bytes.length);
  new Uint8Array(ex.memory.buffer, at, bytes.length).set(bytes);
}

// ----- fonts: the module "text" that uui-text-web imports -----

const fonts = [];
const pen = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
const GENERIC = ['serif', 'sans-serif', 'monospace', 'system-ui', 'cursive'];

const text = {
  // Sizes and advances are in 1/64 of a pixel.
  font_open(ptr, len, size64, weight) {
    const size = size64 / 64;
    const faces = read(ptr, len).split(',').map((f) => f.trim()).filter(Boolean).map((f) => (GENERIC.includes(f) ? f : '"' + f + '"'));
    const face = faces.concat('sans-serif').join(',');
    const css = weight + ' ' + size + 'px ' + face;
    let id = fonts.findIndex((f) => f.css === css);
    if (id < 0) {
      pen.font = css;
      const m = pen.measureText('Hg');
      // fontBoundingBox is newer than the canvas: the usual share of the size serves where it is missing.
      const ascent = Math.round(m.fontBoundingBoxAscent || size * 0.93);
      const descent = Math.round(m.fontBoundingBoxDescent || size * 0.24);
      // The height of a capital, from a large one: at the size of a label it would be a whole number of pixels.
      pen.font = weight + ' 512px ' + face;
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
    const c = String.fromCodePoint(code);
    const { css, cell: CELL } = fonts[font];
    // A new size clears the canvas and its font.
    if (pen.canvas.width < CELL) pen.canvas.width = pen.canvas.height = CELL;
    pen.font = css;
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

// ----- a running example -----

class Stage {
  constructor(example, pinned) {
    this.example = example;
    this.pinned = pinned;
    this.id = -1;
    this.seen = false;
    this.lines = '';
    this.told = -100; // when the mirror was written
    this.telling = 0; // the timer of the next time
    this.nodes = []; // the lines of the mirror and their elements
    this.given = '{}'; // tokens the engine has
    this.away = false; // the browser window lost the focus, not this example
    this.el = document.createElement('div');
    this.el.className = 'stage';
    this.canvas = this.el.appendChild(document.createElement('canvas'));
    this.canvas.setAttribute('aria-hidden', 'true');
    // Typing goes to a real text area: dead keys and input methods need one.
    this.input = this.el.appendChild(document.createElement('textarea'));
    this.input.setAttribute('role', 'application');
    this.input.setAttribute('aria-label', example.title + ' example');
    this.input.setAttribute('autocapitalize', 'off');
    this.input.setAttribute('spellcheck', 'false');
    this.mirror = this.el.appendChild(document.createElement('div'));
    this.mirror.className = 'mirror';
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
    let [w, h] = this.size();
    choose(this.pinned, this.scale);
    if (this.id < 0) this.id = ex.uui_open(this.example.index, w, h);
    else ex.uui_restyle(this.id);
    this.tokens();
    // A window fills its desktop; other examples take the height of the content, or more when they open lists.
    if (!this.example.desktop) h = Math.max(h, ex.uui_natural(this.id, w));
    ex.uui_resize(this.id, w, h);
    if (this.canvas.width !== w) this.canvas.width = w;
    if (this.canvas.height !== h) this.canvas.height = h;
    this.canvas.style.width = w / this.dpr + 'px';
    this.canvas.style.height = h / this.dpr + 'px';
    this.mirror.style.transform = 'scale(' + 1 / this.dpr + ')';
    this.mirror.style.transformOrigin = '0 0';
    this.wake();
  }

  // The tokens of this example: the CSS variables of its element, and over them what the panel changed.
  tokens() {
    const theme = (this.pinned || look).theme;
    const wanted = Object.assign(variables(this, theme), look.tokens[theme]);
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
    cancelAnimationFrame(this.frame);
    this.frame = 0;
    if (this.id >= 0) ex.uui_close(this.id);
    this.id = -1;
    this.given = '{}';
    this.keep(0);
    this.lines = '';
  }

  wake() {
    if (!this.frame && this.seen && this.id >= 0) this.frame = requestAnimationFrame(() => this.draw());
  }

  draw() {
    this.frame = 0;
    clearTimeout(this.timer);
    if (this.id < 0) return;
    if (ex.uui_tick(this.id, performance.now() | 0, !still.matches)) {
      const count = ex.uui_paint(this.id);
      const { width, height } = this.canvas;
      const image = new ImageData(new Uint8ClampedArray(ex.memory.buffer, ex.uui_image(this.id), width * height * 4), width, height);
      const changed = new Int32Array(ex.memory.buffer, ex.uui_changed(), count * 4);
      const pen = this.canvas.getContext('2d');
      for (let i = 0; i < changed.length; i += 4) {
        const [x0, y0, x1, y1] = changed.subarray(i, i + 4);
        pen.putImageData(image, 0, 0, x0, y0, x1 - x0, y1 - y0);
      }
      this.tell();
    }
    const last = out(ex.uui_last(this.id));
    if (last !== this.last.textContent) this.last.textContent = last;
    const wait = ex.uui_wake(this.id);
    if (ex.uui_tick(this.id, performance.now() | 0, !still.matches)) this.wake();
    else if (wait >= 0) this.timer = setTimeout(() => this.wake(), wait + 1);
  }

  // Describes at once, but not again within 100 ms: a scroll or a drag changes the tree at every frame.
  tell() {
    if (this.telling) return;
    const now = () => { this.telling = 0; this.told = performance.now(); this.describe(); };
    const wait = this.told + 100 - performance.now();
    if (wait > 0) this.telling = setTimeout(now, wait);
    else now();
  }

  // The accessibility tree, as invisible elements over the canvas. Typing, scrolling and dragging change a few
  // values of it: the elements stay, and only what is different is written.
  describe() {
    const json = out(ex.uui_access(this.id));
    if (json === this.lines) return;
    this.lines = json;
    const lines = JSON.parse(json);
    const path = [];
    let active = '';
    lines.forEach((n, line) => {
      const old = this.nodes[line];
      if (old && (old.depth !== n.depth || old.role !== n.role)) this.keep(line);
      const parent = path[n.depth - 1];
      const node = this.nodes[line] || (this.nodes[line] = this.element(n, line, parent));
      Object.assign(node, { focused: n.focused, active: n.active, rect: n.rect });
      this.write(node, n, parent ? parent.rect : [0, 0]);
      if (n.focused) active = node.el.id;
      if (n.item !== undefined && parent && parent.focused && parent.active === n.item) active = node.el.id;
      path.length = n.depth;
      path[n.depth] = node;
    });
    this.keep(lines.length);
    if (active === (this.input.getAttribute('aria-activedescendant') || '')) return;
    if (active) this.input.setAttribute('aria-activedescendant', active);
    else this.input.removeAttribute('aria-activedescendant');
  }

  // Takes out the lines from `count` on. A parent comes before its children, so what is left is whole.
  keep(count) {
    for (const node of this.nodes.splice(count)) node.el.remove();
  }

  // What does not change while a line keeps its role.
  element(n, line, parent) {
    const el = document.createElement('div');
    el.id = 's' + this.id + '-' + line;
    if (n.role) el.setAttribute('role', n.role);
    if (n.role === 'heading') el.setAttribute('aria-level', '3');
    // Chrome gives the text of a combo box as its value only when it can have the focus.
    if (n.role === 'combobox') { el.tabIndex = -1; el.onfocus = () => this.take(); }
    el.onclick = (e) => { e.stopPropagation(); this.take(); send(this, 'uui_activate', line); this.after(); };
    const text = el.appendChild(document.createTextNode(''));
    (parent ? parent.el : this.mirror).appendChild(el);
    return { el, text, depth: n.depth, role: n.role, had: {} };
  }

  write(node, n, from) {
    const now = {};
    const labelled = n.role && n.role !== 'heading';
    if (labelled) now['aria-label'] = n.name;
    // The value of a field is its text; aria-valuetext is for components with a range.
    const field = FIELDS.includes(n.role);
    if (!field && n.value !== undefined) now['aria-valuetext'] = n.value;
    if (n.range) ['now', 'min', 'max'].forEach((key, i) => { now['aria-value' + key] = n.range[i]; });
    for (const key of ['checked', 'selected', 'expanded', 'disabled']) if (n[key] !== undefined) now['aria-' + key] = n[key];
    if (n.position) [now['aria-posinset'], now['aria-setsize']] = n.position;
    now.style = 'left:' + (n.rect[0] - from[0]) + 'px;top:' + (n.rect[1] - from[1]) + 'px;width:' + (n.rect[2] - n.rect[0]) + 'px;height:' + (n.rect[3] - n.rect[1]) + 'px';
    for (const key in now) if (now[key] !== node.had[key]) node.el.setAttribute(key, now[key]);
    for (const key in node.had) if (!(key in now)) node.el.removeAttribute(key);
    node.had = now;
    const text = field ? n.value || '' : labelled ? '' : n.name;
    if (node.text.data !== text) node.text.data = text;
  }

  after() {
    const copied = ex.uui_copied(this.id);
    if (copied >= 0 && navigator.clipboard) navigator.clipboard.writeText(out(copied)).catch(() => {});
    this.canvas.style.cursor = CURSORS[ex.uui_cursor(this.id)];
    this.wake();
  }

  // Gives the keyboard to the example, without entering it as Tab does.
  take() {
    this.quiet = true;
    this.input.focus({ preventScroll: true });
    this.quiet = false;
  }

  at(e) {
    const r = this.canvas.getBoundingClientRect();
    return [Math.floor((e.clientX - r.left) * this.dpr), Math.floor((e.clientY - r.top) * this.dpr)];
  }

  listen() {
    const { canvas, input } = this;
    const mods = (e) => (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.altKey ? 4 : 0) | (e.metaKey ? 8 : 0);
    const pointer = (kind, e, count) => {
      const [x, y] = this.at(e);
      send(this, 'uui_pointer', kind, x, y, count, mods(e));
      this.after();
    };
    let clicks = 0, when = 0, where = [0, 0];
    canvas.addEventListener('pointerdown', (e) => {
      if (e.button !== 0 && e.button !== 2) return;
      e.preventDefault();
      this.take();
      canvas.setPointerCapture(e.pointerId);
      const p = this.at(e);
      const near = Math.abs(p[0] - where[0]) < 4 * this.dpr && Math.abs(p[1] - where[1]) < 4 * this.dpr;
      clicks = near && e.timeStamp - when < 500 ? clicks + 1 : 1;
      when = e.timeStamp;
      where = p;
      pointer(0, e, 0);
      pointer(e.button ? 4 : 1, e, clicks);
    });
    canvas.addEventListener('pointermove', (e) => pointer(0, e, 0));
    canvas.addEventListener('pointerup', (e) => pointer(2, e, 0));
    canvas.addEventListener('pointercancel', (e) => { pointer(3, e, 0); pointer(2, e, 0); });
    canvas.addEventListener('pointerleave', (e) => pointer(3, e, 0));
    canvas.addEventListener('contextmenu', (e) => e.preventDefault());
    canvas.addEventListener('wheel', (e) => {
      if (e.ctrlKey) return;
      const [x, y] = this.at(e);
      const dy = Math.round((e.deltaY * (e.deltaMode === 1 ? 20 : 1)) * this.dpr);
      // The page scrolls when nothing in the example does.
      if (send(this, 'uui_wheel', x, y, dy)) e.preventDefault();
      this.after();
    }, { passive: false });

    input.addEventListener('keydown', (e) => {
      if (e.isComposing) return;
      const known = KEYS.indexOf(e.key);
      const fn = /^F(\d+)$/.exec(e.key);
      const chord = e.ctrlKey || e.metaKey || e.altKey;
      // AltGr comes as Ctrl+Alt and types characters.
      const letter = chord && !(e.ctrlKey && e.altKey) && e.key.length === 1;
      const code = known >= 0 ? known : fn ? 100 + Number(fn[1]) : letter ? 1000 + e.key.toLowerCase().codePointAt(0) : -1;
      if (code < 0) return;
      const used = send(this, 'uui_key', code, mods(e));
      // The paste event brings the text of Ctrl+V.
      if (used && !ex.uui_wants_paste(this.id)) e.preventDefault();
      this.after();
    });
    const typed = () => {
      for (const c of input.value) if (c !== '\n') send(this, 'uui_char', c.codePointAt(0));
      input.value = '';
      this.after();
    };
    input.addEventListener('input', (e) => { if (!e.isComposing) typed(); });
    input.addEventListener('compositionend', typed);
    input.addEventListener('paste', (e) => {
      e.preventDefault();
      give(e.clipboardData.getData('text/plain'));
      send(this, 'uui_paste');
      this.after();
    });
    input.addEventListener('focus', () => {
      this.el.classList.toggle('in', !this.quiet);
      if (this.id < 0) this.fit();
      // Back from another window, the example still has its focus.
      if (this.away) send(this, 'uui_active', 1);
      else if (!this.quiet) send(this, 'uui_key', 3, back ? 1 : 0);
      this.away = false;
      this.after();
    });
    input.addEventListener('blur', () => {
      this.el.classList.remove('in');
      this.away = document.activeElement === input;
      if (this.away) send(this, 'uui_active', 0);
      else send(this, 'uui_blur');
      this.after();
    });
  }
}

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
  const changed = () => look.tokens[theme] || {};
  const shown = () => Array.from(rows).filter(([, row]) => !row.el.hidden);

  const filter = () => {
    const words = $('token-filter').value.toLowerCase().split(/\s+/);
    for (const [name, row] of rows) row.el.hidden = !words.every((w) => name.includes(w) || variable(name).includes(w) || row.about.includes(w)) || ($('token-changed').checked && !(name in changed()));
    $('token-count').textContent = shown().length + ' of ' + rows.size;
  };
  // One change of the examples for each frame, however fast the input is.
  const apply = () => { frame = frame || requestAnimationFrame(() => { frame = 0; saveLook(); refit(); }); };
  const set = (name, value) => {
    const own = Object.assign({}, changed());
    if (value) own[name] = value;
    else delete own[name];
    look.tokens[theme] = own;
    apply();
  };
  const make = (name, value) => {
    const color = value[0] === '#';
    const el = document.createElement('div');
    el.innerHTML = '<code></code><input><span></span><button type="button" title="Reset">&#x21ba;</button><small></small>';
    const [code, input, unit, reset, small] = el.children;
    small.textContent = meaning(name);
    code.textContent = code.title = name;
    input.type = color ? 'color' : 'number';
    input.setAttribute('aria-label', name);
    const px = /px$|^full$/.test(value) ? 'px' : '';
    input.oninput = () => { if (input.value) set(name, color ? input.value.toUpperCase() : input.value + px); };
    reset.setAttribute('aria-label', 'Reset ' + name);
    reset.onclick = () => set(name, '');
    return { el, input, unit, reset, color, px, about: small.textContent.toLowerCase() };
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
        const row = rows.get(name), text = row.color ? value.toLowerCase() : String(parseInt(value, 10) || (value === 'full' ? '' : 0));
        if (document.activeElement !== row.input && row.input.value !== text) row.input.value = text;
        row.input.placeholder = value;
        row.unit.textContent = row.color ? value : row.px;
        row.reset.hidden = !(name in changed());
      }
      filter();
    },
  };
  $('token-filter').oninput = $('token-changed').onchange = filter;
  $('token-reset').onclick = () => { delete look.tokens[theme]; apply(); };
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

function choose(pinned, scale) {
  const own = pinned || look;
  const style = themeIndex(own.theme);
  const frame = own.frame ? themeIndex(own.frame) : style;
  ex.uui_choose(style, frame, own.dark ? 1 : 0, own.scheme || 0, look.low ? 1 : 0, Math.round(scale * 65536));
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
  saveLook();
}

function saveLook() {
  try { localStorage.setItem('uui-look', JSON.stringify(look)); } catch (e) { /* private mode */ }
}

// What was saved may come from another version of the page.
function loadLook() {
  try { Object.assign(look, JSON.parse(localStorage.getItem('uui-look') || '{}')); } catch (e) { /* private mode */ }
  const now = (id) => (catalogue.themes.some((t) => t.id === id) ? id : /^material/.test(id) ? 'material' : '');
  look.theme = now(look.theme) || catalogue.themes[0].id;
  look.frame = now(look.frame);
  if (!look.tokens || typeof look.tokens !== 'object') look.tokens = {};
}

// ----- pages -----

const escape = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
const paint = (code) => escape(code).replace(/(\/\/.*)|("(?:[^"\\]|\\.)*")|\b(use|pub|fn|let|mut|match|if|else|move|impl|for|in|as|true|false|const|static|struct|return)\b/g,
  (all, comment, string) => (comment ? '<u>' + all + '</u>' : string ? '<i>' + all + '</i>' : '<b>' + all + '</b>'));

const watcher = new IntersectionObserver((entries) => {
  for (const e of entries) {
    const stage = open.find((s) => s.el === e.target);
    if (!stage) continue;
    stage.seen = e.isIntersecting;
    if (stage.seen && stage.id < 0) stage.fit();
    stage.wake();
  }
}, { rootMargin: '200px' });

function addExample(main, example, pinned, heading) {
  const section = document.createElement('section');
  section.id = example.id + (pinned ? '-' + open.length : '');
  section.innerHTML = '<h2></h2><p></p>';
  section.firstChild.textContent = heading || example.title;
  if (pinned) section.lastChild.remove();
  else section.lastChild.textContent = example.note;
  const stage = new Stage(example, pinned);
  // Keeps the page still until the example is made. With the height alone the canvas would keep its proportions.
  stage.canvas.style.width = '100%';
  stage.canvas.style.height = example.height + 'px';
  section.append(stage.el, stage.last);
  const details = document.createElement('details');
  details.innerHTML = '<summary>Code</summary><pre><code>' + paint(example.code) + '</code></pre>';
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
  panel = null;
  main.innerHTML = '<h1></h1>';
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
    about(area, []);
    for (const e of catalogue.examples) if (e.area === area) addExample(main, e);
  } else {
    about('Overview', [
      'Every example here runs in the Rust engine, compiled to WebAssembly, and is painted on a canvas. The pickers above change the theme of the controls and the theme of the window frame, separately.',
      'The API is a first version, open to review.',
    ]);
    addExample(main, find('window'));
    const h = main.appendChild(document.createElement('h1'));
    h.textContent = 'The same window in each theme';
    h.style.marginTop = '48px';
    const pair = main.appendChild(document.createElement('div'));
    pair.className = 'pair';
    for (const t of catalogue.themes) addExample(pair, find('window'), { theme: t.id }, t.name);
  }
  const link = (to, name) => '<a href="#' + to + '"' + (to === id ? ' aria-current="page"' : '') + '>' + escape(name) + '</a>';
  $('nav').innerHTML = link('overview', 'Overview') + '<h2>Themes</h2>' + THEME_PAGES.map((t) => link(t.id, t.title)).join('') +
    '<h2>Components</h2>' + link('tokens', 'Tokens') + areas.filter((a) => a !== 'Tokens').map((a) => link(slug(a), a)).join('');
  window.scrollTo(0, 0);
}

function refit() {
  for (const s of open) if (s.id >= 0) s.fit();
  if (panel) panel.update();
}

function start() {
  catalogue = JSON.parse(out(ex.uui_catalogue()));
  catalogue.examples.forEach((e, i) => { e.index = i; });
  loadLook();
  const options = catalogue.themes.map((t) => '<option value="' + t.id + '">' + escape(t.name) + '</option>').join('');
  $('theme').innerHTML = options;
  $('frame').innerHTML = '<option value="">Same as theme</option>' + options;
  const change = (id, get) => $(id).addEventListener('change', (e) => { look[id] = get(e.target); showLook(); refit(); });
  change('theme', (el) => el.value);
  change('frame', (el) => el.value);
  change('scheme', (el) => Number(el.value));
  change('zoom', (el) => Number(el.value));
  change('dark', (el) => el.checked);
  change('low', (el) => el.checked);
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
  window.addEventListener('hashchange', () => { show(); $('main').focus({ preventScroll: true }); });
  showLook();
  show();
}

fetch('uui_docs.wasm')
  .then((r) => { if (!r.ok) throw new Error('uui_docs.wasm: ' + r.status); return r.arrayBuffer(); })
  .then((bytes) => WebAssembly.instantiate(bytes, { text }))
  .then((result) => { ex = result.instance.exports; start(); })
  .catch((e) => { $('main').textContent = 'The engine did not load (' + e.message + '). Build it with: node docs/site/build.mjs'; throw e; });
