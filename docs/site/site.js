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
  { id: 'xp-like', title: 'XP-like', text: ['Our own design, described in docs/tema-xp-like.md. No bitmap, measure or colour was taken from the original; the check for accidental matches is still to be made.', 'The modern mode is the default. The era mode uses flat bands and hard corners, for old hardware. In the browser its text is smoothed all the same.'], show: [['window', 'xp-like'], ['window', 'xp-like-era'], ['settings', 'xp-like']] },
  { id: '7-like', title: '7-like', text: ['Our own design, described in docs/tema-7-like.md.', 'The glass frame has levels. These examples show the translucent, the opaque and the plain ones; the blurred one needs a GPU renderer, which does not exist yet.'], show: [['window', '7-like'], ['window', '7-like-opaque'], ['window', '7-like-plain'], ['settings', '7-like']] },
  { id: 'macos', title: 'macOS-like', text: ['The window buttons are drawn by the frame, on the left. The title bar can be separate, unified with the app bars, or reserved.', 'Some measures and the button colours were taken from screenshots of the original; whether they may stay is an open decision (P13). The other values are our own mockup\'s.'], show: [['window', 'macos'], ['window_unified', 'macos'], ['window_reserved', 'macos'], ['window_unified', 'macos', { dark: true }], ['settings', 'macos']] },
  { id: 'material', title: 'Material', text: ['The same components in three densities: reference (Material 3), lite and dense, both for the desktop.'], show: [['settings', 'material'], ['settings', 'material-lite'], ['settings', 'material-dense'], ['settings', 'material-lite', { dark: true }]] },
  { id: 'classic', title: 'Classic', text: ['Windows 3.11, 9x and 10/11 looks. The frame of the last one is that of Windows 11.', 'The basic controls and the 3.11 and 10/11 frames follow the drawing the UniversalBox uses. The rest, including the 9x frame, comes from our mockups and is still to be checked.', 'The browser only gives smoothed text, also where the original system did not smooth it.'], show: [['window', 'w311'], ['window', 'w9x'], ['window', 'w10'], ['settings', 'w9x']] },
];

let ex = null; // exports of the engine
let catalogue = null;
let open = []; // stages on the page
const look = { theme: 'xp-like', frame: '', scheme: 0, zoom: 0, dark: false, low: false };

// ----- text between the page and the engine -----

const utf8 = new TextDecoder();
const read = (ptr, len) => utf8.decode(new Uint8Array(ex.memory.buffer, ptr, len));
const out = (len) => read(ex.uui_out(), len);
function give(text) {
  const bytes = new TextEncoder().encode(text);
  const at = ex.uui_input(bytes.length);
  new Uint8Array(ex.memory.buffer, at, bytes.length).set(bytes);
}

// ----- fonts: the module "text" that uui-text-web imports -----

const CELL = 128;
const fonts = [];
const pen = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
pen.canvas.width = pen.canvas.height = CELL;
const GENERIC = ['serif', 'sans-serif', 'monospace', 'system-ui', 'cursive'];

const text = {
  font_open(ptr, len, size, weight) {
    const faces = read(ptr, len).split(',').map((f) => f.trim()).filter(Boolean).map((f) => (GENERIC.includes(f) ? f : '"' + f + '"'));
    const css = weight + ' ' + size + 'px ' + faces.concat('sans-serif').join(',');
    let id = fonts.findIndex((f) => f.css === css);
    if (id < 0) {
      pen.font = css;
      const m = pen.measureText('Hg');
      // fontBoundingBox is newer than the canvas: the usual share of the size serves where it is missing.
      const ascent = Math.round(m.fontBoundingBoxAscent || size * 0.93);
      const descent = Math.round(m.fontBoundingBoxDescent || size * 0.24);
      id = fonts.push({ css, ascent, descent }) - 1;
    }
    return id;
  },
  font_metrics(font, at) {
    new Int32Array(ex.memory.buffer, at, 2).set([fonts[font].ascent, fonts[font].descent]);
  },
  glyph(font, code, bits, capacity, at) {
    const c = String.fromCodePoint(code);
    pen.font = fonts[font].css;
    const advance = Math.round(pen.measureText(c).width);
    const x = 32, y = 88; // room on every side for what leaves the advance box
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
    const dpr = window.devicePixelRatio || 1;
    this.scale = (look.zoom || Math.max(1, Math.round(dpr))) / dpr;
    const room = Math.floor((this.el.clientWidth - 2) / this.scale);
    return [Math.max(120, Math.min(room, this.example.width)), this.example.height];
  }

  fit() {
    let [w, h] = this.size();
    choose(this.pinned);
    if (this.id < 0) this.id = ex.uui_open(this.example.index, w, h);
    else ex.uui_restyle(this.id);
    // A window fills its desktop; other examples take the height of the content, or more when they open lists.
    if (!this.example.desktop) h = Math.max(h, ex.uui_natural(this.id, w));
    ex.uui_resize(this.id, w, h);
    if (this.canvas.width !== w) this.canvas.width = w;
    if (this.canvas.height !== h) this.canvas.height = h;
    this.canvas.style.width = w * this.scale + 2 + 'px';
    this.canvas.style.height = h * this.scale + 2 + 'px';
    this.mirror.style.transform = 'scale(' + this.scale + ')';
    this.mirror.style.transformOrigin = '0 0';
    this.wake();
  }

  close() {
    clearTimeout(this.timer);
    cancelAnimationFrame(this.frame);
    if (this.id >= 0) ex.uui_close(this.id);
    this.id = -1;
  }

  wake() {
    if (!this.frame && this.seen && this.id >= 0) this.frame = requestAnimationFrame(() => this.draw());
  }

  draw() {
    this.frame = 0;
    clearTimeout(this.timer);
    if (this.id < 0) return;
    if (ex.uui_tick(this.id, performance.now() | 0, !still.matches)) {
      const at = ex.uui_paint(this.id);
      const { width, height } = this.canvas;
      const bytes = new Uint8ClampedArray(ex.memory.buffer, at, width * height * 4);
      this.canvas.getContext('2d').putImageData(new ImageData(bytes, width, height), 0, 0);
      this.describe();
    }
    const last = out(ex.uui_last(this.id));
    if (last !== this.last.textContent) this.last.textContent = last;
    const wait = ex.uui_wake(this.id);
    if (ex.uui_tick(this.id, performance.now() | 0, !still.matches)) this.wake();
    else if (wait >= 0) this.timer = setTimeout(() => this.wake(), wait + 1);
  }

  // The accessibility tree, as invisible elements over the canvas.
  describe() {
    const json = out(ex.uui_access(this.id));
    if (json === this.lines) return;
    this.lines = json;
    const top = document.createDocumentFragment();
    const path = [];
    let active = '';
    JSON.parse(json).forEach((n, line) => {
      const el = document.createElement('div');
      const parent = path[n.depth - 1];
      el.id = 's' + this.id + '-' + line;
      if (n.role) el.setAttribute('role', n.role);
      if (n.role === 'heading') el.setAttribute('aria-level', '3');
      if (n.role && n.role !== 'heading') el.setAttribute('aria-label', n.name);
      else el.textContent = n.name;
      // The value of a field is its text; aria-valuetext is for components with a range.
      if (FIELDS.includes(n.role)) el.textContent = n.value || '';
      else if (n.value !== undefined) el.setAttribute('aria-valuetext', n.value);
      // Chrome gives the text of a combo box as its value only when it can have the focus.
      if (n.role === 'combobox') { el.tabIndex = -1; el.onfocus = () => this.take(); }
      if (n.range) ['now', 'min', 'max'].forEach((key, i) => el.setAttribute('aria-value' + key, n.range[i]));
      for (const key of ['checked', 'selected', 'expanded', 'disabled']) if (n[key] !== undefined) el.setAttribute('aria-' + key, n[key]);
      if (n.position) { el.setAttribute('aria-posinset', n.position[0]); el.setAttribute('aria-setsize', n.position[1]); }
      const from = parent ? parent.rect : [0, 0];
      el.style.cssText = 'left:' + (n.rect[0] - from[0]) + 'px;top:' + (n.rect[1] - from[1]) + 'px;width:' + (n.rect[2] - n.rect[0]) + 'px;height:' + (n.rect[3] - n.rect[1]) + 'px';
      el.onclick = (e) => { e.stopPropagation(); this.take(); ex.uui_activate(this.id, line); this.after(); };
      if (n.focused) active = el.id;
      if (n.item !== undefined && parent && parent.focused && parent.active === n.item) active = el.id;
      (parent ? parent.el : top).appendChild(el);
      path.length = n.depth;
      path[n.depth] = Object.assign(n, { el });
    });
    this.mirror.textContent = '';
    this.mirror.appendChild(top);
    if (active) this.input.setAttribute('aria-activedescendant', active);
    else this.input.removeAttribute('aria-activedescendant');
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
    return [Math.floor((e.clientX - r.left - 1) / this.scale), Math.floor((e.clientY - r.top - 1) / this.scale)];
  }

  listen() {
    const { canvas, input } = this;
    const mods = (e) => (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.altKey ? 4 : 0) | (e.metaKey ? 8 : 0);
    const pointer = (kind, e, count) => {
      const [x, y] = this.at(e);
      ex.uui_pointer(this.id, kind, x, y, count, mods(e));
      this.after();
    };
    let clicks = 0, when = 0, where = [0, 0];
    canvas.addEventListener('pointerdown', (e) => {
      if (e.button !== 0 && e.button !== 2) return;
      e.preventDefault();
      this.take();
      canvas.setPointerCapture(e.pointerId);
      const p = this.at(e);
      const near = Math.abs(p[0] - where[0]) < 4 && Math.abs(p[1] - where[1]) < 4;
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
      const dy = Math.round((e.deltaY * (e.deltaMode === 1 ? 20 : 1)) / this.scale);
      // The page scrolls when nothing in the example does.
      if (ex.uui_wheel(this.id, x, y, dy)) e.preventDefault();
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
      const used = ex.uui_key(this.id, code, mods(e));
      // The paste event brings the text of Ctrl+V.
      if (used && !ex.uui_wants_paste(this.id)) e.preventDefault();
      this.after();
    });
    const typed = () => {
      for (const c of input.value) if (c !== '\n') ex.uui_char(this.id, c.codePointAt(0));
      input.value = '';
      this.after();
    };
    input.addEventListener('input', (e) => { if (!e.isComposing) typed(); });
    input.addEventListener('compositionend', typed);
    input.addEventListener('paste', (e) => {
      e.preventDefault();
      give(e.clipboardData.getData('text/plain'));
      ex.uui_paste(this.id);
      this.after();
    });
    input.addEventListener('focus', () => {
      this.el.classList.toggle('in', !this.quiet);
      if (this.id < 0) this.fit();
      // Back from another window, the example still has its focus.
      if (this.away) ex.uui_active(this.id, 1);
      else if (!this.quiet) ex.uui_key(this.id, 3, back ? 1 : 0);
      this.away = false;
      this.after();
    });
    input.addEventListener('blur', () => {
      this.el.classList.remove('in');
      this.away = document.activeElement === input;
      if (this.away) ex.uui_active(this.id, 0);
      else ex.uui_blur(this.id);
      this.after();
    });
  }
}

// Which way Tab goes, to enter an example by the right end.
let back = false;
document.addEventListener('keydown', (e) => { if (e.key === 'Tab') back = e.shiftKey; }, true);

// ----- look -----

const themeIndex = (id) => Math.max(0, catalogue.themes.findIndex((t) => t.id === id));

function choose(pinned) {
  const own = pinned || look;
  const style = themeIndex(own.theme);
  const frame = own.frame ? themeIndex(own.frame) : style;
  ex.uui_choose(style, frame, own.dark ? 1 : 0, own.scheme || 0, look.low ? 1 : 0);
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
  try { localStorage.setItem('uui-look', JSON.stringify(look)); } catch (e) { /* private mode */ }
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
  stage.canvas.style.height = example.height + 2 + 'px';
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
  main.innerHTML = '<h1></h1>';
  const about = (title, lines) => {
    main.firstChild.textContent = title;
    document.title = title + ' · Universal UI';
    for (const line of lines) main.appendChild(document.createElement('p')).textContent = line;
  };
  const find = (name) => catalogue.examples.find((e) => e.id === name);
  const theme = THEME_PAGES.find((t) => t.id === id);
  const area = areas.find((a) => slug(a) === id);
  if (theme) {
    about(theme.title, theme.text.concat('The examples on this page keep their own theme; the theme picker does not change them.'));
    for (const [name, look, options] of theme.show) {
      const pinned = Object.assign({ theme: look }, options);
      const label = catalogue.themes[themeIndex(look)].name + (pinned.dark ? ', dark' : '');
      addExample(main, find(name), pinned, find(name).title + ': ' + label);
    }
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
    '<h2>Components</h2>' + areas.map((a) => link(slug(a), a)).join('');
  window.scrollTo(0, 0);
}

function refit() {
  for (const s of open) if (s.id >= 0) s.fit();
}

function start() {
  catalogue = JSON.parse(out(ex.uui_catalogue()));
  catalogue.examples.forEach((e, i) => { e.index = i; });
  try { Object.assign(look, JSON.parse(localStorage.getItem('uui-look') || '{}')); } catch (e) { /* private mode */ }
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
  window.addEventListener('hashchange', () => { show(); $('main').focus({ preventScroll: true }); });
  showLook();
  show();
}

fetch('uui_docs.wasm')
  .then((r) => { if (!r.ok) throw new Error('uui_docs.wasm: ' + r.status); return r.arrayBuffer(); })
  .then((bytes) => WebAssembly.instantiate(bytes, { text }))
  .then((result) => { ex = result.instance.exports; start(); })
  .catch((e) => { $('main').textContent = 'The engine did not load (' + e.message + '). Build it with: node docs/site/build.mjs'; throw e; });
