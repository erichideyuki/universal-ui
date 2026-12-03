// POC: os custom elements são a árvore; o canvas é só a tinta.
//
// Cada <uui-*> no light DOM vira um nó do motor (Wasm). O motor faz o layout e devolve (a) a geometria de cada nó,
// que este arquivo aplica no elemento (transparente, por cima do canvas: é ele que recebe clique, foco e leitor de
// tela) e (b) uma display list, pintada no Canvas2D. Escrito em ES2017, sem shadow DOM fora da raiz, para caber no
// piso de navegadores do Bootstrap 5.

const WASM_B64 = '__WASM_B64__';

const FONT = 'Roboto, "Segoe UI", system-ui, -apple-system, sans-serif';
// Estilos de texto: [tamanho, altura da linha, peso]. A mesma tabela existe no motor (STYLES).
const STYLES = [[14, 20, 400], [22, 28, 400], [12, 16, 400], [14, 20, 500], [16, 24, 400]];
const FONTS = STYLES.map(function (s) { return s[2] + ' ' + s[0] + 'px ' + FONT; });

const KINDS = {
  'uui-app': 1, 'uui-column': 2, 'uui-row': 3, 'uui-text': 4, 'uui-button': 5, 'uui-card': 6, 'uui-checkbox': 7,
  'uui-text-field': 8, 'uui-virtual-list': 9, 'uui-list-item': 10,
};
const TAGS = Object.keys(KINDS);
const K_APP = 1, K_BUTTON = 5, K_CHECKBOX = 7, K_FIELD = 8, K_VLIST = 9, K_ITEM = 10;
const HAS_TEXT = { 4: true, 5: true, 7: true };
// Tipos que aceitam as variáveis CSS por elemento `--uui-bg` e `--uui-radius` (botão, cartão, checkbox).
const STYLED = { 5: true, 6: true, 7: true };
const INTERACTIVE = { 5: true, 7: true, 8: true, 10: true };

// atributo -> índice da propriedade no motor
const PROPS = {
  gap: 0, padding: 1, grow: 2, slot: 3, variant: 4, checked: 5, disabled: 6, count: 7, 'item-height': 8, index: 10,
  width: 11, height: 12, align: 13, size: 15, justify: 16,
};
const P_SCROLL = 9, P_HAS_VALUE = 14;
const ENUMS = {
  slot: { title: 1, actions: 2 },
  variant: { filled: 0, outlined: 1, text: 2 },
  align: { start: 1, center: 2, end: 3, stretch: 4 },
  size: { body: 0, title: 1, label: 2 },
  justify: { start: 0, end: 1, between: 2 },
};
const BOOLS = { checked: true, disabled: true, grow: true };
const OBSERVED = Object.keys(PROPS).concat(['label']);
// propriedade JS -> atributo (o `slot` já é refletido pelo navegador)
const JS_PROPS = {
  gap: 'gap', padding: 'padding', grow: 'grow', variant: 'variant', checked: 'checked', disabled: 'disabled',
  count: 'count', itemHeight: 'item-height', index: 'index', width: 'width', height: 'height', align: 'align',
  size: 'size', justify: 'justify', label: 'label',
};

const S_HOVER = 1, S_PRESSED = 2, S_FOCUS = 4;
const TOKENS = ['--uui-primary', '--uui-on-primary', '--uui-surface', '--uui-on-surface', '--uui-surface-container',
  '--uui-outline'];
const DEFAULT_COLORS = [0x6750A4FF, 0xFFFFFFFF, 0xFEF7FFFF, 0x1D1B20FF, 0xF3EDF7FF, 0x79747EFF];

/** CSS de que o modo canvas depende. É injetado pelo `start()`. */
export const css = (function () {
  const all = TAGS.filter(function (t) { return t !== 'uui-app'; });
  const sel = function (suffix) {
    return all.map(function (t) { return 'uui-app[ready] ' + t + (suffix || ''); }).join(',');
  };
  return [
    'uui-app{display:block}',
    'uui-app[ready]{position:relative;overflow:hidden;font:400 14px/20px ' + FONT + '}',
    sel() + '{position:absolute;display:block;box-sizing:border-box;margin:0;padding:0;left:0;top:0;' +
      'color:transparent;white-space:normal;-webkit-tap-highlight-color:transparent}',
    'uui-app[ready] ::selection{color:transparent;background:rgba(103,80,164,.3)}',
    'uui-app[ready] uui-text[size=title]{font-size:22px;line-height:28px}',
    'uui-app[ready] uui-text[size=label]{font-size:12px;line-height:16px}',
    'uui-app[ready] uui-button{cursor:pointer;text-align:center;line-height:40px;font-weight:500;' +
      'white-space:nowrap;outline:none;-webkit-user-select:none;user-select:none}',
    'uui-app[ready] uui-checkbox{display:flex;align-items:center;padding-left:48px;cursor:pointer;outline:none;' +
      '-webkit-user-select:none;user-select:none}',
    'uui-app[ready] uui-list-item{-webkit-user-select:none;user-select:none}',
    'uui-app[ready] uui-virtual-list{overflow:hidden;outline:none}',
    'uui-app[ready] [aria-disabled=true]{cursor:default}',
    'uui-app[ready] uui-text-field>input{position:absolute;left:16px;top:0;width:calc(100% - 32px);height:100%;' +
      'box-sizing:border-box;border:0;outline:0;background:transparent;margin:0;padding:0;' +
      'font:400 16px/24px ' + FONT + ';color:var(--uui-on-surface,#1d1b20)}',
  ].join('\n');
})();

let ex = null; // exports do Wasm
let booting = false;
let orphans = 0;
let started = null;
let Base = null;
const byId = new Map();
const measureCache = new Map();
const colorCache = new Map();
const styleColors = new Map();
let measureCtx = null;

/**
 * Carrega o motor e registra os elementos. No servidor (SSR) não faz nada e resolve com `false`.
 * Pode ser chamado mais de uma vez.
 */
export function start() {
  if (typeof window === 'undefined' || typeof customElements === 'undefined') return Promise.resolve(false);
  if (!started) started = boot();
  return started;
}

function boot() {
  const bin = atob(WASM_B64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  return WebAssembly.instantiate(bytes, { env: { measure: measure } }).then(function (result) {
    ex = result.instance.exports;
    measureCtx = document.createElement('canvas').getContext('2d');
    if (!document.querySelector('style[data-uui]')) {
      const style = document.createElement('style');
      style.setAttribute('data-uui', '');
      style.textContent = css;
      document.head.appendChild(style);
    }
    defineElements();
    return true;
  });
}

function measure(ptr, len, style) {
  const text = String.fromCharCode.apply(null, new Uint16Array(ex.memory.buffer, ptr, len));
  const key = style + '|' + text;
  let w = measureCache.get(key);
  if (w === undefined) {
    measureCtx.font = FONTS[style];
    w = measureCtx.measureText(text).width;
    measureCache.set(key, w);
  }
  return w;
}

function attrValue(name, value) {
  if (value === null) return NaN;
  if (ENUMS[name]) { const v = ENUMS[name][value]; return v === undefined ? NaN : v; }
  if (BOOLS[name]) {
    if (value === 'false') return 0;
    const n = parseFloat(value);
    return isNaN(n) ? 1 : n;
  }
  return parseFloat(value);
}

/** O elemento <uui-*> mais próximo acima de `el` (atravessa elementos que não são nossos, como o host de um componente Angular). */
function nearest(el) {
  for (let n = el.parentNode; n; n = n.parentNode) {
    if (n.nodeType === 1 && KINDS[n.localName]) return n;
  }
  return null;
}

function defineElements() {
  Base = class extends HTMLElement {
    static get observedAttributes() { return OBSERVED; }

    constructor() {
      super();
      this._id = 0;
      this._kind = 0;
      this._kids = [];
      this._parent = null;
      this._root = null;
      this._text = '';
      this._scroll = 0;
      this._viewH = 0;
      this._range = null;
      this._rangeDirty = false;
      this._watch = 0;
      this._styleKey = '|';
    }

    /** Cria o nó do motor na primeira vez e repassa o que já estava no elemento (atributos e propriedades). */
    _node() {
      if (this._id) return this._id;
      this._kind = KINDS[this.localName];
      this._id = ex.node_create(this._kind);
      byId.set(this._id, this);
      // Propriedades postas antes do upgrade (o Angular faz isso) escondem os acessores da classe: recoloca.
      for (const prop in JS_PROPS) {
        if (Object.prototype.hasOwnProperty.call(this, prop)) {
          const v = this[prop];
          delete this[prop];
          this[prop] = v;
        }
      }
      for (let i = 0; i < OBSERVED.length; i++) {
        const name = OBSERVED[i];
        if (this.hasAttribute(name)) this._attr(name, this.getAttribute(name));
      }
      return this._id;
    }

    _attr(name, value) {
      if (name === 'label') { this._syncText(); return; }
      ex.node_prop(this._id, PROPS[name], attrValue(name, value));
      if (name === 'checked' && this._kind === K_CHECKBOX) this.setAttribute('aria-checked', String(this.checked));
      if (name === 'disabled') this._a11y();
      if (name === 'index' && this._kind === K_ITEM) this._a11y();
      // A faixa nova sai no próximo frame, nunca daqui: isto roda dentro do connectedCallback, no meio do commit do
      // framework, e um evento síncrono chegaria a um componente que ainda não montou.
      if ((name === 'count' || name === 'item-height') && this._kind === K_VLIST) this._rangeDirty = true;
    }

    attributeChangedCallback(name, _old, value) {
      if (!this._id) return;
      this._attr(name, value);
      invalidate(this._root);
    }

    connectedCallback() {
      if (!booting) this._connect();
    }

    _connect() {
      this._node();
      this._a11y();
      if (this._kind === K_APP) { rootSetup(this); this._adopt(); return; }
      const parent = nearest(this);
      if (!parent) return;
      // O pai ainda não subiu de classe (acontece com polyfill, ou com define() tardio): fica órfão até ele conectar.
      if (!(parent instanceof Base)) { orphans++; return; }
      parent._node();
      // A posição entre os irmãos sai da ordem do documento, porque pode haver elementos de terceiros no meio.
      const kids = parent._kids;
      let lo = 0, hi = kids.length;
      while (lo < hi) {
        const mid = (lo + hi) >> 1;
        if (kids[mid].compareDocumentPosition(this) & 4) lo = mid + 1; else hi = mid;
      }
      kids.splice(lo, 0, this);
      this._parent = parent;
      ex.node_insert(parent._id, this._id, lo);
      this._root = this.closest('uui-app');
      if (this._kind === K_FIELD && this._root) this._root._fields.add(this);
      if (STYLED[this._kind] && this._root) styleDirty(this._root, this);
      this._syncText();
      invalidate(this._root);
      this._adopt();
    }

    /** Liga os descendentes que conectaram antes deste elemento existir para o motor. */
    _adopt() {
      if (!orphans) return;
      const below = this.querySelectorAll(TAGS.join(','));
      for (let i = 0; i < below.length; i++) {
        const el = below[i];
        if (el instanceof Base && !el._parent && nearest(el) === this) { orphans--; el._connect(); }
      }
    }

    disconnectedCallback() {
      if (!this._id) return;
      const root = this._root;
      if (this._kind === K_APP) rootTeardown(this);
      if (this._parent) {
        const i = this._parent._kids.indexOf(this);
        if (i >= 0) this._parent._kids.splice(i, 1);
        this._parent = null;
        ex.node_detach(this._id);
      }
      if (root && root._fields) root._fields.delete(this);
      invalidate(root);
      // Um framework que só move o elemento desconecta e reconecta na mesma tarefa: só libera se continuar fora.
      const self = this;
      Promise.resolve().then(function () {
        if (!self.isConnected && self._id && !self._parent) {
          ex.node_free(self._id);
          byId.delete(self._id);
          self._id = 0;
          self._kids = [];
          self._root = null;
        }
      });
    }

    _syncText() {
      if (!this._id) return;
      let text;
      if (this._kind === K_FIELD) text = this.getAttribute('label') || '';
      else if (HAS_TEXT[this._kind]) text = (this.textContent || '').replace(/\s+/g, ' ').trim();
      else return;
      this._text = text;
      const ptr = ex.text_buf(text.length);
      const buf = new Uint16Array(ex.memory.buffer, ptr, text.length);
      for (let i = 0; i < text.length; i++) buf[i] = text.charCodeAt(i);
      ex.node_text(this._id, text.length);
    }

    /** Papel e foco padrão, só onde a página (ou o SSR) não definiu. */
    _a11y() {
      const k = this._kind;
      const dflt = (name, value) => { if (!this.hasAttribute(name)) this.setAttribute(name, value); };
      if (k === K_BUTTON || k === K_CHECKBOX) {
        dflt('role', k === K_BUTTON ? 'button' : 'checkbox');
        const off = this.disabled;
        this.setAttribute('tabindex', off ? '-1' : '0');
        if (off) this.setAttribute('aria-disabled', 'true'); else this.removeAttribute('aria-disabled');
        if (k === K_CHECKBOX) this.setAttribute('aria-checked', String(this.checked));
      } else if (k === K_VLIST) {
        dflt('role', 'list');
      } else if (k === K_ITEM) {
        dflt('role', 'listitem');
        const list = this._parent || nearest(this);
        const index = parseInt(this.getAttribute('index'), 10);
        if (list && list.localName === 'uui-virtual-list' && !isNaN(index)) {
          this.setAttribute('aria-posinset', String(index + 1));
          this.setAttribute('aria-setsize', list.getAttribute('count') || '0');
        }
      } else if (k === 4 && this.getAttribute('size') === 'title') {
        dflt('role', 'heading');
        dflt('aria-level', '2');
      }
    }

    // ---- lista virtual
    get scrollOffset() { return this._scroll; }
    set scrollOffset(value) {
      const itemH = parseFloat(this.getAttribute('item-height')) || 48;
      const count = parseFloat(this.getAttribute('count')) || 0;
      const max = Math.max(0, count * itemH - this._viewH);
      this._scroll = Math.min(max, Math.max(0, +value || 0));
      if (this._id) ex.node_prop(this._id, P_SCROLL, this._scroll);
      emitRange(this, false);
      invalidate(this._root);
    }

    /** Faixa de índices que a página deve renderizar como <uui-list-item index="...">: { start, end } (end exclusivo). */
    get range() { return this._range || computeRange(this); }
  };

  Object.keys(JS_PROPS).forEach(function (prop) {
    const attr = JS_PROPS[prop];
    const bool = !!BOOLS[attr];
    Object.defineProperty(Base.prototype, prop, {
      configurable: true,
      get: function () {
        const v = this.getAttribute(attr);
        return bool ? v !== null && v !== 'false' : v;
      },
      set: function (v) {
        if (v === null || v === undefined || v === false) this.removeAttribute(attr);
        else this.setAttribute(attr, v === true ? '' : String(v));
      },
    });
  });

  // Durante os define(), os elementos sobem de classe tag por tag, fora da ordem do documento (um filho pode subir
  // antes do pai). Por isso a ligação com o motor espera todos e é feita depois, na ordem do documento.
  booting = true;
  TAGS.forEach(function (tag) {
    if (!customElements.get(tag)) customElements.define(tag, class extends Base {});
  });
  booting = false;
  const present = document.querySelectorAll(TAGS.join(','));
  for (let i = 0; i < present.length; i++) {
    if (present[i] instanceof Base) present[i]._connect();
  }
}

// ---------------------------------------------------------------------------------------------------------- raiz

function rootSetup(root) {
  if (!root._canvas) {
    const canvas = document.createElement('canvas');
    canvas.setAttribute('aria-hidden', 'true');
    canvas.style.cssText = 'position:absolute;left:0;top:0;pointer-events:none';
    if (root.attachShadow) {
      // O único shadow root da biblioteca: guarda o canvas fora dos filhos que o framework gerencia.
      const shadow = root.attachShadow({ mode: 'open' });
      shadow.appendChild(canvas);
      shadow.appendChild(document.createElement('slot'));
    } else {
      root.insertBefore(canvas, root.firstChild);
    }
    root._canvas = canvas;
    root._ctx = canvas.getContext('2d');
    root._fields = new Set();
    root._colors = DEFAULT_COLORS.slice();
    root._hover = null;
    root._pressed = null;
    root._focus = null;
    root.frames = 0;
    listen(root);
  }
  root._root = root;
  root._live = true;
  root.setAttribute('ready', '');
  readTokens(root);

  root._mo = new MutationObserver(function (records) {
    for (let i = 0; i < records.length; i++) {
      let n = records[i].target;
      while (n && n !== root) {
        if (n instanceof Base && (HAS_TEXT[n._kind])) { n._syncText(); break; }
        n = n.parentNode;
      }
    }
    invalidate(root);
  });
  root._mo.observe(root, { subtree: true, childList: true, characterData: true });

  const onResize = function () { invalidate(root); };
  if (typeof ResizeObserver !== 'undefined') {
    root._ro = new ResizeObserver(onResize);
    root._ro.observe(root);
  } else {
    root._onResize = onResize;
    window.addEventListener('resize', onResize);
  }
  if (window.matchMedia) {
    root._mq = window.matchMedia('(prefers-color-scheme: dark)');
    root._onScheme = function () { readTokens(root); styleDirtyAll(root); invalidate(root); };
    if (root._mq.addEventListener) root._mq.addEventListener('change', root._onScheme);
    else root._mq.addListener(root._onScheme);
  }
  /** Relê as variáveis CSS do tema e as de cada elemento (não há evento do navegador para mudança de variável). */
  root.refreshTokens = function () { readTokens(root); styleDirtyAll(root); invalidate(root); };
  invalidate(root);
}

function rootTeardown(root) {
  root._live = false;
  if (root._mo) root._mo.disconnect();
  if (root._ro) root._ro.disconnect();
  if (root._onResize) window.removeEventListener('resize', root._onResize);
  if (root._mq) {
    if (root._mq.removeEventListener) root._mq.removeEventListener('change', root._onScheme);
    else root._mq.removeListener(root._onScheme);
  }
}

function readTokens(root) {
  const cs = getComputedStyle(root);
  for (let i = 0; i < TOKENS.length; i++) {
    const raw = cs.getPropertyValue(TOKENS[i]).trim();
    const rgba = raw ? parseColor(raw) : null;
    root._colors[i] = rgba === null ? DEFAULT_COLORS[i] : rgba;
  }
}

function styleDirty(root, el) {
  (root._styleDirty || (root._styleDirty = [])).push(el);
}

function styleDirtyAll(root) {
  const all = root.querySelectorAll('uui-button,uui-card,uui-checkbox');
  for (let i = 0; i < all.length; i++) styleDirty(root, all[i]);
}

/**
 * Lê `--uui-bg` e `--uui-radius` de cada elemento pendente e repassa ao motor. As variáveis seguem a cascata normal
 * do CSS (regra na página, classe, herança de um ancestral), porque quem resolve é o navegador, no elemento real.
 * Lê-se na conexão do elemento, na troca de claro/escuro e no `refreshTokens()`.
 */
function readStyles(root) {
  const list = root._styleDirty;
  if (!list || !list.length) return;
  root._styleDirty = [];
  for (let i = 0; i < list.length; i++) {
    const el = list[i];
    if (!el._id || !el.isConnected) continue;
    const cs = getComputedStyle(el);
    const bg = cs.getPropertyValue('--uui-bg').trim();
    const radius = cs.getPropertyValue('--uui-radius').trim();
    const key = bg + '|' + radius;
    if (key === el._styleKey) continue;
    el._styleKey = key;
    let rgba = null;
    if (bg) {
      rgba = styleColors.get(bg);
      if (rgba === undefined) { rgba = parseColor(bg); styleColors.set(bg, rgba); }
    }
    ex.node_style(el._id, rgba === null ? 0 : 1, rgba === null ? 0 : rgba, radius ? parseFloat(radius) : NaN);
  }
}

function parseColor(value) {
  measureCtx.fillStyle = '#000';
  measureCtx.fillStyle = value;
  const s = measureCtx.fillStyle;
  if (s.charAt(0) === '#') return ((parseInt(s.slice(1), 16) << 8) | 0xFF) >>> 0;
  const m = /rgba?\(([^)]+)\)/.exec(s);
  if (!m) return null;
  const p = m[1].split(',').map(parseFloat);
  const a = p.length > 3 ? Math.round(p[3] * 255) : 255;
  return ((p[0] << 24) | (p[1] << 16) | (p[2] << 8) | a) >>> 0;
}

function invalidate(root) {
  if (!root || root._pending || !root._live) return;
  root._pending = true;
  requestAnimationFrame(function (t) {
    root._pending = false;
    frame(root, t);
  });
}

function frame(root, time) {
  if (!root._live || !root._id) return;
  root._fields.forEach(function (field) {
    const input = field.querySelector('input,textarea');
    const has = input && input.value !== '' ? 1 : 0;
    if (field._has !== has) { field._has = has; ex.node_prop(field._id, P_HAS_VALUE, has); }
  });
  for (let i = 0; i < 6; i++) ex.theme_color(i, root._colors[i]);
  readStyles(root);

  const auto = root.hasAttribute('auto-height');
  const w = root.clientWidth;
  const animating = ex.frame(root._id, w, auto ? -1 : root.clientHeight, time);
  const h = auto ? ex.node_height(root._id) : root.clientHeight;
  if (auto) root.style.height = h + 'px';

  const dpr = window.devicePixelRatio || 1;
  const canvas = root._canvas;
  const cw = Math.round(w * dpr), ch = Math.round(h * dpr);
  if (canvas.width !== cw || canvas.height !== ch) {
    canvas.width = cw;
    canvas.height = ch;
    canvas.style.width = w + 'px';
    canvas.style.height = h + 'px';
  }
  paint(root._ctx, w, h, dpr);
  applyGeometry(root, time);
  root.frames++;
  if (animating) invalidate(root);
}

function applyGeometry(root, time) {
  const n = ex.geom_len();
  if (n) {
    const g = new Float32Array(ex.memory.buffer, ex.geom_ptr(), n);
    for (let i = 0; i < n; i += 5) {
      const el = byId.get(g[i]);
      if (!el || el === root) continue;
      const s = el.style;
      s.left = g[i + 1] + 'px';
      s.top = g[i + 2] + 'px';
      s.width = g[i + 3] + 'px';
      s.height = g[i + 4] + 'px';
      if (el._kind === K_VLIST && el._viewH !== g[i + 4]) {
        el._viewH = g[i + 4];
        emitRange(el, false);
      }
    }
  }
  const lists = root.querySelectorAll('uui-virtual-list');
  for (let i = 0; i < lists.length; i++) {
    const list = lists[i];
    if (list._rangeDirty) { list._rangeDirty = false; emitRange(list, false); }
  }
}

/**
 * Uma página hidratada depois do primeiro frame perde o evento da faixa (o ouvinte ainda não existia). Repete o
 * evento a cada 250 ms, por até 10 s, enquanto os itens renderizados não cobrirem a faixa. É por timer, e não no
 * frame, porque a hidratação não muda o DOM e o motor fica ocioso.
 */
function watchRange(list) {
  if (list._watch) return;
  let tries = 0;
  list._watch = setInterval(function () {
    const r = list._range;
    if (!list.isConnected || !r || list._kids.length >= r.end - r.start || ++tries > 40) {
      clearInterval(list._watch);
      list._watch = 0;
      return;
    }
    list.dispatchEvent(new CustomEvent('uui-range', { detail: r, bubbles: true }));
  }, 250);
}

function computeRange(list) {
  const itemH = parseFloat(list.getAttribute('item-height')) || 48;
  const count = parseFloat(list.getAttribute('count')) || 0;
  const viewH = list._viewH || 0;
  const start = Math.max(0, Math.floor(list._scroll / itemH) - 2);
  const end = Math.min(count, Math.ceil((list._scroll + viewH) / itemH) + 2);
  return { start: start, end: Math.max(start, end) };
}

function emitRange(list, force) {
  if (!list._id) return;
  const r = computeRange(list);
  if (!force && list._range && list._range.start === r.start && list._range.end === r.end) return;
  list._range = r;
  list.dispatchEvent(new CustomEvent('uui-range', { detail: r, bubbles: true }));
  watchRange(list);
}

// -------------------------------------------------------------------------------------------------------- pintura

function colorOf(rgba) {
  let s = colorCache.get(rgba);
  if (!s) {
    s = 'rgba(' + (rgba >>> 24) + ',' + ((rgba >>> 16) & 255) + ',' + ((rgba >>> 8) & 255) + ',' +
      ((rgba & 255) / 255) + ')';
    colorCache.set(rgba, s);
  }
  return s;
}

// `roundRect` do canvas só existe em navegador de 2022 em diante.
function rrect(ctx, x, y, w, h, r) {
  r = Math.max(0, Math.min(r, w / 2, h / 2));
  ctx.beginPath();
  if (r === 0) { ctx.rect(x, y, w, h); return; }
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}

function paint(ctx, w, h, dpr) {
  const n = ex.dl_len();
  const ptr = ex.dl_ptr();
  const u = new Uint32Array(ex.memory.buffer, ptr, n);
  const f = new Float32Array(ex.memory.buffer, ptr, n);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, w, h);
  ctx.textBaseline = 'alphabetic';
  let i = 0;
  while (i < n) {
    switch (u[i++]) {
      case 1:
        rrect(ctx, f[i], f[i + 1], f[i + 2], f[i + 3], f[i + 4]);
        ctx.fillStyle = colorOf(u[i + 5]);
        ctx.fill();
        i += 6;
        break;
      case 2:
        rrect(ctx, f[i], f[i + 1], f[i + 2], f[i + 3], f[i + 4]);
        ctx.lineWidth = f[i + 5];
        ctx.strokeStyle = colorOf(u[i + 6]);
        ctx.stroke();
        i += 7;
        break;
      case 3: {
        const el = byId.get(u[i + 2]);
        if (el) {
          ctx.font = FONTS[u[i + 5]];
          ctx.fillStyle = colorOf(u[i + 6]);
          ctx.fillText(el._text.substr(u[i + 3], u[i + 4]), f[i], f[i + 1]);
        }
        i += 7;
        break;
      }
      case 4:
        ctx.save();
        ctx.beginPath();
        ctx.rect(f[i], f[i + 1], f[i + 2], f[i + 3]);
        ctx.clip();
        i += 4;
        break;
      case 5:
        ctx.restore();
        break;
      case 6: {
        const x = f[i], y = f[i + 1], s = f[i + 2];
        ctx.beginPath();
        ctx.moveTo(x + s * 0.22, y + s * 0.52);
        ctx.lineTo(x + s * 0.42, y + s * 0.72);
        ctx.lineTo(x + s * 0.78, y + s * 0.3);
        ctx.lineWidth = 2;
        ctx.strokeStyle = colorOf(u[i + 3]);
        ctx.stroke();
        i += 4;
        break;
      }
      case 7:
        ctx.beginPath();
        ctx.arc(f[i], f[i + 1], f[i + 2], 0, Math.PI * 2);
        ctx.fillStyle = colorOf(u[i + 3]);
        ctx.fill();
        i += 4;
        break;
      default:
        return; // display list corrompida: para em vez de pintar lixo
    }
  }
}

// -------------------------------------------------------------------------------------------------------- entrada

function interactive(target, root) {
  for (let n = target; n && n !== root; n = n.parentNode) {
    if (n instanceof Base && INTERACTIVE[n._kind]) return n;
  }
  return null;
}

function setState(root, slot, el, mask) {
  const old = root[slot];
  if (old === el) return;
  if (old && old._id) ex.node_state(old._id, mask, 0);
  if (el && el._id) ex.node_state(el._id, mask, 1);
  root[slot] = el;
  invalidate(root);
}

function listen(root) {
  // Os elementos ficam por cima do canvas, então o alvo dos eventos já é o elemento certo: o motor não precisa de
  // teste de acerto, e os ouvintes que o framework põe no elemento (click, change) funcionam sem adaptador.
  const pointer = typeof PointerEvent !== 'undefined';
  root.addEventListener(pointer ? 'pointerover' : 'mouseover', function (e) {
    setState(root, '_hover', interactive(e.target, root), S_HOVER);
  });
  root.addEventListener(pointer ? 'pointerleave' : 'mouseleave', function () {
    setState(root, '_hover', null, S_HOVER);
  });
  root.addEventListener(pointer ? 'pointerdown' : 'mousedown', function (e) {
    setState(root, '_pressed', interactive(e.target, root), S_PRESSED);
  });
  const release = function () { setState(root, '_pressed', null, S_PRESSED); };
  window.addEventListener(pointer ? 'pointerup' : 'mouseup', release);
  if (pointer) window.addEventListener('pointercancel', release);

  root.addEventListener('focusin', function (e) {
    const el = interactive(e.target, root);
    let visible = true;
    try { visible = e.target.matches(':focus-visible'); } catch (_) { /* navegador sem :focus-visible */ }
    setState(root, '_focus', el && (visible || el._kind === K_FIELD) ? el : null, S_FOCUS);
  });
  root.addEventListener('focusout', function () { setState(root, '_focus', null, S_FOCUS); });

  root.addEventListener('click', function (e) {
    const el = interactive(e.target, root);
    if (!el) return;
    if (el.disabled) { e.stopImmediatePropagation(); e.preventDefault(); return; }
    if (el._kind === K_CHECKBOX) {
      el.checked = !el.checked;
      el.dispatchEvent(new Event('change', { bubbles: true }));
    }
  }, true);

  root.addEventListener('keydown', function (e) {
    const el = e.target;
    if (!(el instanceof Base) || (el._kind !== K_BUTTON && el._kind !== K_CHECKBOX)) return;
    if (e.key === 'Enter' || e.key === ' ' || e.key === 'Spacebar') {
      e.preventDefault();
      el.click();
    }
  });

  root.addEventListener('wheel', function (e) {
    let list = e.target;
    while (list && list !== root && !(list instanceof Base && list._kind === K_VLIST)) list = list.parentNode;
    if (!list || list === root) return;
    const before = list.scrollOffset;
    list.scrollOffset = before + (e.deltaMode === 1 ? e.deltaY * 16 : e.deltaY);
    if (list.scrollOffset !== before) e.preventDefault();
  }, { passive: false });
}
