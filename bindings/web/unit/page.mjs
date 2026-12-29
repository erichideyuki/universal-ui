// SPDX-License-Identifier: MPL-2.0
// As much of a page as the package asks for, for tests without a browser: a tree, events with capture, the focus, and canvases
// that remember what was put in them. There is no layout: an element has the rectangle a test gives it.

const HIDDEN = Symbol('listeners');

class Target {
  constructor() { this[HIDDEN] = []; }
  addEventListener(name, f, options) { this[HIDDEN].push({ name, f, capture: options === true || Boolean(options && options.capture) }); }
  removeEventListener(name, f) { this[HIDDEN] = this[HIDDEN].filter((l) => l.name !== name || l.f !== f); }
  get listeners() { return this[HIDDEN].length; }
}

export class Node extends Target {
  constructor(tag) {
    super();
    Object.assign(this, { tag, parentNode: null, childNodes: [], attributes: new Map(), disabled: false, lang: '', rect: { left: 0, top: 0, width: 0, height: 0 } });
    this.style = {};
    this.classList = { contains: (name) => (this.className || '').split(' ').includes(name) };
  }
  get firstChild() { return this.childNodes[0] || null; }
  get nextSibling() { const all = this.parentNode ? this.parentNode.childNodes : []; return all[all.indexOf(this) + 1] || null; }
  insertBefore(el, at) {
    el.remove();
    this.childNodes.splice(at ? this.childNodes.indexOf(at) : this.childNodes.length, 0, el);
    el.parentNode = this;
    return el;
  }
  appendChild(el) { return this.insertBefore(el, null); }
  remove() {
    const root = this.getRootNode();
    if (root.activeElement && this.contains(root.activeElement)) root.activeElement = null;
    if (this.parentNode) this.parentNode.childNodes.splice(this.parentNode.childNodes.indexOf(this), 1);
    this.parentNode = null;
  }
  contains(el) { for (let at = el; at; at = at.parentNode) if (at === this) return true; return false; }
  getRootNode() { let at = this; while (at.parentNode) at = at.parentNode; return at; }
  get isConnected() { return this.getRootNode() === document; }
  *all() { for (const c of this.childNodes) { yield c; yield* c.all(); } }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  // classes, and whatever has `stops` for the rest
  querySelectorAll(selector) {
    const names = selector.split(',').filter((s) => s.startsWith('.')).map((s) => s.slice(1).replace('[open]', ''));
    return Array.from(this.all()).filter((el) => (names.length ? names.some((n) => el.classList.contains(n)) : el.matches(selector)));
  }
  matches() { return this.stops === true; }
  getClientRects() { return this.isConnected ? [this.rect] : []; }
  compareDocumentPosition(el) { const all = Array.from(this.getRootNode().all()); return all.indexOf(el) > all.indexOf(this) ? 4 : 2; }
  getBoundingClientRect() { const r = this.rect; return { ...r, right: r.left + r.width, bottom: r.top + r.height }; }
  setAttribute(name, value) { this.attributes.set(name, String(value)); }
  getAttribute(name) { return this.attributes.has(name) ? this.attributes.get(name) : null; }
  hasAttribute(name) { return this.attributes.has(name); }
  removeAttribute(name) { this.attributes.delete(name); }
  get tabIndex() { return this.attributes.has('tabindex') ? Number(this.attributes.get('tabindex')) : this.stops ? 0 : -1; }
  set tabIndex(v) { this.setAttribute('tabindex', v); }
  get textContent() { return this.data !== undefined ? this.data : this.childNodes.map((c) => c.textContent).join(''); }
  set textContent(v) { this.childNodes = []; this.appendChild(document.createTextNode(v)); }
  setPointerCapture(id) { this.captured = id; }
  dispatchEvent({ type, more }) { return !fire(this, type, more).defaultPrevented; }
  focus() {
    const root = this.getRootNode(), from = root.activeElement;
    if (from === this) return;
    root.activeElement = null;
    if (from) fire(from, 'focusout', { relatedTarget: this });
    root.activeElement = this;
    fire(this, 'focusin', { relatedTarget: from });
  }
  getContext() {
    if (!this.pen) this.pen = pen(this);
    return this.pen;
  }
}

// Sizes from CSS: a letter is as wide as half its size, and is drawn as a block of 2 by 3 pixels over the base line.
function pen(canvas) {
  const p = { canvas, put: [], ink: null, log: [], transform: null, font: '' };
  const size = () => Number(/([\d.]+)px/.exec(p.font)[1]);
  return Object.assign(p, {
    putImageData: (image, x, y) => p.put.push([x, y, image.width, image.height, Array.from(image.data.slice(0, 4))]),
    measureText: (text) => ({ width: text.length * size() / 2, fontBoundingBoxAscent: size(), fontBoundingBoxDescent: size() / 4, actualBoundingBoxAscent: size() * 0.75 }),
    clearRect: () => { p.ink = null; },
    fillText: (text, x, y) => { p.log.push([p.font, text]); p.ink = [x, y - 3, x + 2, y]; },
    setTransform: (...m) => { p.transform = m; },
    fill: (path) => { p.log.push([path.d, p.transform]); const [a, , , d, x, y] = p.transform; p.ink = [x, y - 960 * d, x + 960 * a, y].map(Math.round); },
    getImageData: (_, __, w, h) => {
      const data = new Uint8ClampedArray(w * h * 4);
      if (p.ink) for (let y = p.ink[1]; y < p.ink[3]; y++) for (let x = p.ink[0]; x < p.ink[2]; x++) data[(y * w + x) * 4 + 3] = 200;
      return { data };
    },
  });
}

/** Sends an event; answers it, with `defaultPrevented` and `stopped`. */
export function fire(target, type, more = {}) {
  const path = [];
  for (let at = target; at; at = at.parentNode) path.push(at);
  if (path[path.length - 1] === document) path.push(window);
  const e = {
    type, target, timeStamp: 0, button: 0, clientX: 0, clientY: 0, pointerId: 1, detail: 0, relatedTarget: null, deltaMode: 0, defaultPrevented: false, stopped: false,
    ...more,
    preventDefault() { e.defaultPrevented = true; },
    stopPropagation() { e.stopped = true; },
    composedPath: () => path,
  };
  const run = (node, capture) => { for (const l of node[HIDDEN].slice()) if (l.name === type && l.capture === capture) l.f(e); };
  for (const node of path.slice().reverse()) if (!e.stopped) run(node, true);
  for (const node of path) if (!e.stopped) run(node, false);
  return e;
}

/** The browser goes to its next picture; how many asked for it. */
export function picture() {
  const now = frames.splice(0);
  now.forEach((f) => f());
  return now.length;
}
const frames = [];

/** Errors that were told to the page. */
export const errors = [];

export const document = new Node('#document');
export const window = Object.assign(new Target(), { devicePixelRatio: 1, innerWidth: 800, innerHeight: 600 });
document.createElement = (tag) => new Node(tag);
document.createTextNode = (data) => Object.assign(new Node('#text'), { data });
document.activeElement = null;

const { setTimeout } = globalThis;
Object.assign(globalThis, {
  document, window,
  setTimeout: (f, ms) => setTimeout(f, ms).unref(), // the tests do not wait for a message to go
  matchMedia: () => Object.assign(new Target(), { matches: false }),
  requestAnimationFrame: (f) => frames.push(f),
  MouseEvent: class { constructor(type, more) { Object.assign(this, { type, more }); } },
  Path2D: class { constructor(d) { this.d = d; } },
  ImageData: class { constructor(data, width, height) { Object.assign(this, { data, width, height }); } },
  reportError: (why) => errors.push(why),
});
