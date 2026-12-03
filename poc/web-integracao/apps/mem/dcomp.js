// Os componentes da POC do canvas refeitos em DOM, com um shadow root por componente e uma folha de estilo
// compartilhada por tipo (adoptedStyleSheets). Servem de termo de comparação na medição de memória: mesmos
// atributos, mesmos recursos (variantes, camada de estado animada, anel de foco, desabilitado, teclado, ARIA,
// slots do cartão, rótulo flutuante do campo, lista virtual com o evento uui-range, --uui-bg e --uui-radius).
(function () {
  var TOKENS = '--primary:#6750a4;--on-primary:#fff;--surface:#fef7ff;--on-surface:#1d1b20;--container:#f3edf7;--outline:#79747e;';
  var DARK = '--primary:#d0bcff;--on-primary:#381e72;--surface:#141218;--on-surface:#e6e0e9;--container:#211f26;--outline:#938f99;';
  var GROW = '::slotted([grow]){flex:1 1 0;min-width:0}';
  var DISABLED = ':host([disabled]){pointer-events:none;opacity:.38}';

  var CSS = {
    app: ':host{display:flex;flex-direction:column;gap:8px;height:100vh;overflow:hidden;box-sizing:border-box;padding:16px;' +
      TOKENS + 'background:var(--surface);color:var(--on-surface);font:400 14px/20px Roboto,"Segoe UI",system-ui,sans-serif}' +
      '@media (prefers-color-scheme:dark){:host{' + DARK + '}}',
    column: ':host{display:flex;flex-direction:column;gap:8px;min-width:0}',
    row: ':host{display:flex;align-items:center;gap:8px;min-width:0}:host([align=start]){align-items:flex-start}' +
      ':host([justify=between]){justify-content:space-between}:host([justify=end]){justify-content:flex-end}' + GROW,
    text: ':host{display:block}:host([size=title]){font-size:22px;line-height:28px}:host([size=label]){font-size:12px;line-height:16px}',
    button: ':host{position:relative;display:inline-flex;align-items:center;justify-content:center;box-sizing:border-box;' +
      'height:40px;padding:0 24px;border-radius:var(--uui-radius,20px);cursor:pointer;user-select:none;outline:none;' +
      'font-weight:500;white-space:nowrap;background:var(--uui-bg,var(--primary));color:var(--on-primary)}' +
      ':host([variant=outlined]){background:var(--uui-bg,none);color:var(--primary);border:1px solid var(--outline)}' +
      ':host([variant=text]){background:var(--uui-bg,none);color:var(--primary)}' +
      '.layer{position:absolute;inset:0;border-radius:inherit;background:currentColor;opacity:0;transition:opacity .15s}' +
      ':host(:hover) .layer{opacity:.08}:host(:active) .layer{opacity:.12}' +
      ':host(:focus-visible){box-shadow:0 0 0 3px var(--surface),0 0 0 5px var(--primary)}' + DISABLED,
    checkbox: ':host{position:relative;display:flex;align-items:center;gap:8px;min-height:40px;cursor:pointer;user-select:none;outline:none}' +
      '.target{position:relative;flex:none;width:40px;height:40px;display:flex;align-items:center;justify-content:center}' +
      '.layer{position:absolute;inset:0;border-radius:50%;background:var(--on-surface);opacity:0;transition:opacity .15s}' +
      ':host([checked]) .layer{background:var(--primary)}:host(:hover) .layer{opacity:.08}:host(:active) .layer{opacity:.12}' +
      '.box{box-sizing:border-box;width:18px;height:18px;border:2px solid var(--on-surface);border-radius:var(--uui-radius,2px);opacity:.8}' +
      ':host([checked]) .box{opacity:1;border-color:var(--uui-bg,var(--primary));background:var(--uui-bg,var(--primary))}' +
      '.mark{display:none;width:4px;height:9px;margin:0 0 0 5px;border:solid var(--on-primary);border-width:0 2px 2px 0;transform:rotate(45deg)}' +
      ':host([checked]) .mark{display:block}:host(:focus-visible) .box{outline:2px solid var(--primary);outline-offset:3px}' + DISABLED,
    card: ':host{display:flex;flex-direction:column;gap:8px;box-sizing:border-box;padding:16px;min-width:0;' +
      'border-radius:var(--uui-radius,12px);background:var(--uui-bg,var(--container))}' +
      '.actions{display:flex;justify-content:flex-end;align-items:center;gap:8px}',
    field: ':host{position:relative;display:block;box-sizing:border-box;height:56px;width:280px;border:1px solid var(--outline);border-radius:4px}' +
      ':host(:focus-within){border:2px solid var(--primary)}' +
      '.label{position:absolute;left:16px;top:16px;font-size:16px;line-height:24px;opacity:.7;pointer-events:none;transition:all .15s}' +
      ':host(:focus-within) .label,:host([has-value]) .label{top:-8px;left:12px;padding:0 4px;font-size:12px;line-height:16px;opacity:1;background:var(--surface)}' +
      ':host(:focus-within) .label{color:var(--primary)}' +
      '::slotted(input){position:absolute;left:16px;top:0;width:calc(100% - 32px);height:100%;box-sizing:border-box;border:0;outline:0;' +
      'background:transparent;margin:0;padding:0;font:400 16px/24px inherit;font-family:inherit;color:var(--on-surface)}',
    list: ':host{display:block;position:relative;overflow-y:auto;box-sizing:border-box;border:1px solid var(--outline);border-radius:4px;outline:none}' +
      '.spacer{position:relative}',
    item: ':host{position:absolute;left:0;right:0;display:flex;align-items:center;gap:16px;box-sizing:border-box;padding:0 16px;' +
      'border-bottom:1px solid rgba(121,116,126,.3);transition:background-color .15s}' +
      ':host(:hover){background:rgba(121,116,126,.08)}' + GROW,
  };
  var HTML = {
    app: '<slot></slot>', column: '<slot></slot>', row: '<slot></slot>', text: '<slot></slot>', item: '<slot></slot>',
    button: '<span class="layer"></span><slot></slot>',
    checkbox: '<span class="target"><span class="layer"></span><span class="box"><span class="mark"></span></span></span><slot></slot>',
    card: '<slot name="title"></slot><slot></slot><div class="actions"><slot name="actions"></slot></div>',
    field: '<span class="label"></span><slot></slot>',
    list: '<div class="spacer"><slot></slot></div>',
  };
  var sheets = {}, templates = {};

  function mount(el, name) {
    if (el.shadowRoot) return el.shadowRoot;
    if (!sheets[name]) {
      sheets[name] = new CSSStyleSheet();
      sheets[name].replaceSync(CSS[name]);
      templates[name] = document.createElement('template');
      templates[name].innerHTML = HTML[name];
    }
    var root = el.attachShadow({ mode: 'open' });
    root.adoptedStyleSheets = [sheets[name]];
    root.appendChild(templates[name].content.cloneNode(true));
    return root;
  }

  // gap, width e height do elemento, como na biblioteca do canvas.
  function box(el) {
    var gap = el.getAttribute('gap'), width = el.getAttribute('width'), height = el.getAttribute('height');
    if (gap !== null) el.style.gap = gap + 'px';
    if (width !== null) { el.style.width = width + 'px'; el.style.flex = 'none'; }
    if (height !== null) el.style.height = height + 'px';
  }

  function reflect(proto, name) {
    Object.defineProperty(proto, name, {
      get: function () { return this.hasAttribute(name); },
      set: function (v) { if (v) this.setAttribute(name, ''); else this.removeAttribute(name); },
    });
  }

  function activateOnKeys(el) {
    el.addEventListener('keydown', function (e) {
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); el.click(); }
    });
  }

  function simple(name) {
    return class extends HTMLElement { connectedCallback() { mount(this, name); box(this); } };
  }

  class DText extends HTMLElement {
    connectedCallback() {
      mount(this, 'text');
      box(this);
      if (this.getAttribute('size') === 'title' && !this.hasAttribute('role')) {
        this.setAttribute('role', 'heading');
        this.setAttribute('aria-level', '2');
      }
    }
  }

  class DButton extends HTMLElement {
    static get observedAttributes() { return ['disabled']; }
    connectedCallback() {
      mount(this, 'button');
      box(this);
      if (!this.hasAttribute('role')) this.setAttribute('role', 'button');
      this._sync();
      if (!this._wired) { this._wired = true; activateOnKeys(this); }
    }
    attributeChangedCallback() { this._sync(); }
    _sync() {
      this.setAttribute('tabindex', this.disabled ? '-1' : '0');
      if (this.disabled) this.setAttribute('aria-disabled', 'true'); else this.removeAttribute('aria-disabled');
    }
  }
  reflect(DButton.prototype, 'disabled');

  class DCheckbox extends HTMLElement {
    static get observedAttributes() { return ['checked', 'disabled']; }
    connectedCallback() {
      mount(this, 'checkbox');
      box(this);
      if (!this.hasAttribute('role')) this.setAttribute('role', 'checkbox');
      this._sync();
      if (!this._wired) {
        this._wired = true;
        activateOnKeys(this);
        this.addEventListener('click', function () {
          if (this.disabled) return;
          this.checked = !this.checked;
          this.dispatchEvent(new Event('change', { bubbles: true }));
        });
      }
    }
    attributeChangedCallback() { this._sync(); }
    _sync() {
      this.setAttribute('aria-checked', String(this.checked));
      this.setAttribute('tabindex', this.disabled ? '-1' : '0');
      if (this.disabled) this.setAttribute('aria-disabled', 'true'); else this.removeAttribute('aria-disabled');
    }
  }
  reflect(DCheckbox.prototype, 'checked');
  reflect(DCheckbox.prototype, 'disabled');

  class DField extends HTMLElement {
    static get observedAttributes() { return ['label']; }
    connectedCallback() {
      this._label = mount(this, 'field').querySelector('.label');
      box(this);
      this._label.textContent = this.getAttribute('label') || '';
      if (!this._wired) {
        this._wired = true;
        this.addEventListener('input', this._sync);
      }
      this._sync();
    }
    attributeChangedCallback(_name, _old, value) { if (this._label) this._label.textContent = value || ''; }
    _sync() {
      var input = this.querySelector('input,textarea');
      if (input && input.value !== '') this.setAttribute('has-value', ''); else this.removeAttribute('has-value');
    }
  }

  class DList extends HTMLElement {
    static get observedAttributes() { return ['count', 'item-height']; }
    connectedCallback() {
      this._spacer = mount(this, 'list').querySelector('.spacer');
      box(this);
      if (!this.hasAttribute('role')) this.setAttribute('role', 'list');
      if (!this._wired) {
        this._wired = true;
        var self = this;
        this.addEventListener('scroll', function () { self._emit(false); });
      }
      this._size();
      var list = this;
      requestAnimationFrame(function () { list._emit(true); });
    }
    attributeChangedCallback() { if (this._spacer) { this._size(); this._emit(true); } }
    get itemHeight() { return parseFloat(this.getAttribute('item-height')) || 48; }
    get count() { return parseFloat(this.getAttribute('count')) || 0; }
    get range() {
      var h = this.itemHeight;
      var start = Math.max(0, Math.floor(this.scrollTop / h) - 2);
      var end = Math.min(this.count, Math.ceil((this.scrollTop + this.clientHeight) / h) + 2);
      return { start: start, end: Math.max(start, end) };
    }
    _size() { this._spacer.style.height = this.count * this.itemHeight + 'px'; }
    _emit(force) {
      var r = this.range;
      if (!force && this._range && this._range.start === r.start && this._range.end === r.end) return;
      this._range = r;
      this.dispatchEvent(new CustomEvent('uui-range', { detail: r, bubbles: true }));
    }
  }

  class DItem extends HTMLElement {
    static get observedAttributes() { return ['index']; }
    connectedCallback() {
      mount(this, 'item');
      if (!this.hasAttribute('role')) this.setAttribute('role', 'listitem');
      this._place();
    }
    attributeChangedCallback() { this._place(); }
    _place() {
      var list = this.parentNode, index = parseInt(this.getAttribute('index'), 10);
      if (!list || !list.itemHeight || isNaN(index)) return;
      this.style.top = index * list.itemHeight + 'px';
      this.style.height = list.itemHeight + 'px';
      this.setAttribute('aria-posinset', String(index + 1));
      this.setAttribute('aria-setsize', String(list.count));
    }
  }

  window.defineDComponents = function () {
    customElements.define('d-app', simple('app'));
    customElements.define('d-column', simple('column'));
    customElements.define('d-row', simple('row'));
    customElements.define('d-card', simple('card'));
    customElements.define('d-text', DText);
    customElements.define('d-button', DButton);
    customElements.define('d-checkbox', DCheckbox);
    customElements.define('d-text-field', DField);
    customElements.define('d-virtual-list', DList);
    customElements.define('d-list-item', DItem);
  };
})();
