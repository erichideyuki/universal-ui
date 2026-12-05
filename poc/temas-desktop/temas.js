'use strict';
// Os temas. Cada tema pinta o mesmo conjunto de componentes comuns de desktop (moldura, barra de menus, menu,
// barra de ferramentas, botão, caixa de seleção, opção, interruptor, campo, lista suspensa, abas, segmentado,
// deslizante, progresso, linha de lista, item da barra lateral, painel, cabeçalho de lista, barra de status).
// O Material é um desses temas, não uma camada à parte: os componentes do Material (app.js) são escritos sobre os
// componentes comuns, e cada tema os desenha a seu modo.
//
// Tudo é desenho nosso, do zero: os temas de sistema são evocações (ideias gerais, medidas aproximadas), sem
// bitmap, fonte ou ícone de outro fornecedor.

// ---------- conteúdo comum de botões ----------
const TINT = { edit: '#c47a12', reply: '#2b6cb0', replyAll: '#2b6cb0', forward: '#2f8a3a', trash: '#6b6b6b', print: '#555d66', inbox: '#2b6cb0',
  folder: '#d9a520', star: '#d4a017', grid: '#7a4fb0', chat: '#2f8a3a', video: '#b0442b', gear: '#555d66', send: '#2b6cb0', search: '#555d66', archive: '#8a6d3b' };
const tint = (name, fg) => (TH.colorIcons ? TINT[name] || fg : fg);
function btnContent(x, y, w, h, label, fg, o, weight, dy = 0) {
  if (!label) { icon(o.icon, x + w / 2 + dy, y + h / 2 + dy, fg, Math.min(18, h - 8), o.fill); return; }
  const iw = o.icon ? 22 : 0, tw = TW(label, F.ui, weight), sx = Math.round(x + (w - tw - iw) / 2) + dy;
  if (o.icon) icon(o.icon, sx + 8, y + h / 2 + dy, fg, 16);
  T(label, sx + iw, y + h / 2 + dy, fg, F.ui, weight);
}
/** Botão de barra de ferramentas: só ícone, ícone e rótulo ao lado, ou ícone com rótulo embaixo. */
function toolW(o) {
  if (o.below) return Math.max(54, Math.round(TW(o.label, F.small) + 14));
  if (!o.label) return M.ib;
  return Math.round(8 + 16 + 6 + TW(o.label, F.ui) + 10);
}
function toolContent(x, y, w, h, o, fg, dy = 0) {
  const ic = o.dis ? fg : tint(o.icon, fg);
  if (o.below) { icon(o.icon, x + w / 2 + dy, y + 5 + 11 + dy, ic, 22); T(fit(o.label, w - 4, F.small), x + w / 2 + dy, y + h - 9 + dy, fg, F.small, 400, 'center'); return; }
  if (!o.label) { icon(o.icon, x + w / 2 + dy, y + h / 2 + dy, ic, Math.min(18, h - 10), o.fill); return; }
  icon(o.icon, x + 16 + dy, y + h / 2 + dy, ic, 16); T(o.label, x + 30 + dy, y + h / 2 + dy, fg, F.ui);
}
function theme(base, o) {
  return Object.assign({}, base, o, { r: Object.assign({}, base.r, o.r), m: Object.assign({}, base.m, o.m), font: Object.assign({}, base.font, o.font) });
}

// ---------- base plana (Windows 11, macOS, GNOME, KDE e Material partem dela) ----------
const FLAT = {
  noDark: false, hasSwitch: true, labelPos: 'above', menuIcons: true, colorIcons: false, toolLabels: 'right', tabsStyle: 'tabs',
  titleWeight: 400, btnWeight: 400, btnPad: 14, panelHead: 32,
  r: { win: 8, btn: 4, field: 4, menu: 6, item: 4, panel: 6, cb: 3, tab: 4 },
  m: { title: 32, bar: 28, tool: 40, btn: 28, field: 28, row: 24, row3: 72, side: 32, cb: 16, header: 24, status: 22, ib: 30, ih: 28, menuV: 4, menuInset: 4, menuLead: 10, sep: 9 },
  font: { family: '"Segoe UI", system-ui, sans-serif', ui: 13, small: 11, title: 18, bold: 600 },

  frameBegin(x, y, w, h) {
    shadow(x, y, w, h, this.r.win, 34, 12, 0.32);
    rr(x, y, w, h, this.r.win, C.win);
    g.save(); g.beginPath(); g.roundRect(x, y, w, h, this.r.win); g.clip();
    return { x, y, w, h };
  },
  frameEnd(x, y, w, h) { g.restore(); rr(x, y, w, h, this.r.win, null, C.frameLine); },
  /** Barra de título; `l` é o que os botões da janela ocupam à esquerda. */
  titleBar(x, y, w, h, title, align = 'left', l = 0) { rect(x, y, w, h, C.title); this.titleText(x + l, y, w - l, h, title, align); },
  titleText(x, y, w, h, title, align) {
    if (align === 'center') { T(title, x + w / 2, y + h / 2, C.titleText, F.ui, this.titleWeight, 'center'); return; }
    this.appIcon(x + 10, y + Math.round((h - 16) / 2), 16); T(title, x + 34, y + h / 2, C.titleText, F.small + 1, this.titleWeight);
  },
  capSize(h) { return { w: Math.round(46 * h / 32), h, gap: 0, pad: 0 }; }, // a largura acompanha a altura (scaffold A9)
  capBtn(kind, x, y, w, h, st) {
    if (st.hover) rect(x, y, w, h, kind === 'close' ? '#c42b1c' : mix(C.title, C.titleText, st.pressed ? 0.14 : 0.08));
    icon(kind, x + w / 2, y + h / 2, st.hover && kind === 'close' ? '#ffffff' : C.titleText, 12, false, 1.2);
  },
  appIcon(x, y, s) { rr(x, y, s, s, Math.round(s / 4), C.accent); icon('envelope', x + s / 2, y + s / 2, C.onAccent, s - 2, false, 1.6); },

  menuBar(x, y, w, h) { rect(x, y, w, h, C.bar); },
  menuTop(x, y, w, h, label, st, open) {
    if (open || st.hover) rr(x, y + 3, w, h - 6, this.r.item, open ? C.press : C.hover);
    T(label, x + w / 2, y + h / 2, C.text, F.ui, 400, 'center');
  },
  menuBox(x, y, w, h) { shadow(x, y, w, h, this.r.menu, 18, 5, 0.2); rr(x, y, w, h, this.r.menu, C.menu, C.menuLine); },
  menuHi(x, y, w, h) { rr(x, y, w, h, this.r.item, C.menuSel); return C.menuSelText; },
  menuSep(x, y, w) { rect(x, y, w, 1, C.menuLine); },

  toolbar(x, y, w, h) { rect(x, y, w, h, C.tool); rect(x, y + h - 1, w, 1, C.line); },
  toolBtn(x, y, w, h, o, st) {
    if (st.pressed || o.on) rr(x, y, w, h, this.r.btn, C.press); else if (st.hover) rr(x, y, w, h, this.r.btn, C.hover);
    toolContent(x, y, w, h, o, o.dis ? C.dis : C.toolIcon || C.text);
  },
  btnW(label, o = {}) { return label ? Math.round(TW(label, F.ui, this.btnWeight) + (o.icon ? 22 : 0) + 2 * this.btnPad) : M.btn; },
  button(x, y, w, h, label, v, st, o = {}) {
    let bg = C.btn, fg = C.btnText, line = C.btnLine;
    if (v === 'filled') { bg = C.accent; fg = C.onAccent; line = null; }
    if (v === 'text') { bg = null; line = null; fg = C.link || C.accent; }
    if (o.disabled) { fg = C.dis; if (bg) bg = v === 'filled' ? mix(C.win, C.text, 0.1) : bg; }
    else if (bg) bg = mix(bg, fg, st.pressed ? 0.14 : st.hover ? 0.06 : 0);
    else if (st.hover) bg = st.pressed ? C.press : C.hover;
    if (bg || line) rr(x, y, w, h, this.r.btn, bg, line);
    btnContent(x, y, w, h, label, fg, o, this.btnWeight);
  },
  checkbox(x, y, on, st, dis) {
    const s = M.cb;
    if (on) { rr(x, y, s, s, this.r.cb, dis ? C.dis : C.accent); icon('check', x + s / 2, y + s / 2, C.onAccent, s - 2, false, 2); }
    else rr(x, y, s, s, this.r.cb, C.field, st.hover ? C.accent : C.border);
    return s;
  },
  radio(x, y, on, st) {
    const s = M.cb;
    if (on) { disc(x + s / 2, y + s / 2, s, C.accent); disc(x + s / 2, y + s / 2, Math.round(s * 0.4), C.onAccent); }
    else disc(x + s / 2, y + s / 2, s, C.field, st.hover ? C.accent : C.border);
    return s;
  },
  switchSize() { return [Math.round(M.cb * 2.4), Math.round(M.cb * 1.3)]; },
  switch(x, y, on, st) {
    const [w, h] = this.switchSize(), k = h - 4;
    rr(x, y, w, h, FULL, on ? C.accent : C.track);
    disc(on ? x + w - 2 - k / 2 : x + 2 + k / 2, y + h / 2, k, '#ffffff');
    return w;
  },
  field(x, y, w, h, text, o, st) {
    rr(x, y, w, h, this.r.field, C.field, o.focus ? C.accent : C.fieldLine, o.focus ? 2 : 1);
    this.fieldText(x, y, w, h, text, o);
  },
  fieldText(x, y, w, h, text, o) {
    let tx = x + 8;
    if (o.search) { icon('search', tx + 7, y + h / 2, C.dim, 14); tx += 20; }
    T(fit(text || o.placeholder || '', x + w - tx - 8), tx, y + h / 2, text ? C.text : C.dim);
    if (o.focus && o.caret) rect(Math.round(tx + TW(text)) + 1, y + h / 2 - 7, 1, 14, C.text);
  },
  select(x, y, w, h, text, st, open) {
    this.button(x, y, w, h, '', 'outlined', st, { icon: null });
    T(fit(text, w - 34), x + 10, y + h / 2, C.btnText);
    icon('chevron', x + w - 14, y + h / 2, C.dim, 14);
  },
  tabBase(x, y, w, h) { rect(x, y + h - 1, w, 1, C.line); },
  tab(x, y, w, h, label, on, st) {
    if (st.hover && !on) rr(x + 2, y + 3, w - 4, h - 6, this.r.item, C.hover);
    T(label, x + w / 2, y + h / 2, on ? C.text : C.dim, F.ui, on ? 600 : 400, 'center');
    if (on) rect(x + 6, y + h - 2, w - 12, 2, C.accent);
  },
  segTrack(x, y, w, h) { rr(x, y, w, h, this.r.btn, C.btn, C.btnLine); },
  seg(x, y, w, h, label, on, st, i, n) {
    const r = this.r.btn, shape = n === 1 ? r : i === 0 ? [r, 0, 0, r] : i === n - 1 ? [0, r, r, 0] : 0;
    if (on || st.hover) rr(x + 1, y + 1, w - 2, h - 2, shape, on ? C.accent : C.hover);
    if (i) rect(x, y + 1, 1, h - 2, C.btnLine);
    T(label, x + w / 2, y + h / 2, on ? C.onAccent : C.btnText, F.ui, 400, 'center');
  },
  slider(x, y, w, v, st) {
    const vx = Math.round(x + w * v);
    rr(x, y - 2, w, 4, 2, C.track); rr(x, y - 2, vx - x, 4, 2, C.accent);
    disc(vx, y, 16, '#ffffff', st.hover ? C.accent : C.border);
  },
  progress(x, y, w, v) { rr(x, y - 2, w, 4, 2, C.track); rr(x, y - 2, Math.round(w * v), 4, 2, C.accent); },
  /** Fundo de uma linha de lista; devolve [cor do texto, cor do texto secundário]. `o.card` é a linha em cartão. */
  row(x, y, w, h, o, st) {
    const r = o.card ? this.r.panel : this.r.item;
    if (o.sel) rr(x, y, w, h, r, C.sel); else if (st.hover) rr(x, y, w, h, r, C.hover); else if (o.card) rr(x, y, w, h, r, C.card, C.cardLine);
    return o.sel ? [C.selText, C.selDim || C.selText] : [C.text, C.dim];
  },
  sideItem(x, y, w, h, o, st) {
    if (o.sel) rr(x, y, w, h, this.r.item, C.sideSel); else if (st.hover) rr(x, y, w, h, this.r.item, C.hover);
    const fg = o.sel ? C.sideSelText || C.text : C.text;
    if (o.vertical) {
      icon(o.icon, x + w / 2, y + h * 0.38, tint(o.icon, fg), 20); T(fit(o.label, w - 4, F.small), x + w / 2, y + h * 0.78, fg, F.small, 400, 'center');
      if (o.badge) this.badge(x + w / 2 + 12, y + 8, o.badge);
      return;
    }
    icon(o.icon, x + 10 + 8, y + h / 2, o.sel && C.sideIcon ? C.sideIcon : tint(o.icon, C.sideIcon || fg), 16);
    T(fit(o.label, w - 60), x + 34, y + h / 2, fg, F.ui, o.sel ? 600 : 400);
    if (o.badge) T(String(o.badge), x + w - 10, y + h / 2, C.dim, F.small, 400, 'right');
  },
  badge(x, y, n) { const s = String(n), bw = Math.max(16, TW(s, F.small - 1, 600) + 8); rr(x - bw / 2, y - 8, bw, 16, FULL, C.badge || C.accent); T(s, x, y, '#ffffff', F.small - 1, 600, 'center'); },
  panel(x, y, w, h, title) {
    rr(x, y, w, h, this.r.panel, C.card, C.cardLine);
    if (title) T(fit(title, w - 24, F.ui, 600), x + 12, y + 16, C.text, F.ui, 600);
    return title ? 32 : 12;
  },
  pane(x, y, w, h, bg) { rect(x, y, w, h, bg || C.view); return { x, y, w, h }; },
  header(x, y, w, h, cols) {
    rect(x, y, w, h, C.view);
    cols.forEach(([label, cx], i) => { if (i) rect(cx, y + 4, 1, h - 8, C.line); T(label, cx + 8, y + h / 2, C.dim, F.small, 600); });
    rect(x, y + h - 1, w, 1, C.line);
  },
  status(x, y, w, h, text) { rect(x, y, w, h, C.status || C.win); rect(x, y, w, 1, C.line); T(text, x + 10, y + h / 2, C.dim, F.small); },
  vsep(x, y, h) { rect(x, y, 1, h, C.line); },
  chip(x, y, w, h, label, on, st) { // filtro: botão de alternar
    rr(x, y, w, h, this.r.btn, on ? C.press : mix(C.btn, C.text, st.hover ? 0.06 : 0), C.btnLine);
    btnContent(x, y, w, h, label, C.btnText, { icon: on ? 'check' : null }, this.btnWeight);
  },
  chipW(label, on) { return Math.round(TW(label, F.ui, this.btnWeight) + 2 * this.btnPad + (on ? 22 : 0)); },
  dialogBox(x, y, w, h) { shadow(x, y, w, h, 10, 40, 14, 0.35); rr(x, y, w, h, 10, C.win, C.menuLine); },
};

// ---------- Material (o "Material para desktop", estilo Lite) ----------
// Cor: o cálculo do Material (HCT) a partir da cor de destaque, como no mockup de poc\material-desktop.
const hexLin = (h) => hexRgb(h).map(lin);
const delin = (v) => 255 * (v <= 0.0031308 ? v * 12.92 : 1.055 * Math.pow(v, 1 / 2.4) - 0.055);
const linXyz = ([r, gg, b]) => [41.233895 * r + 35.762064 * gg + 18.051042 * b, 21.26 * r + 71.52 * gg + 7.22 * b, 1.932 * r + 11.916 * gg + 95.034 * b];
const xyzLin = ([x, y, z]) => [(3.2413774792388685 * x - 1.5376652402851851 * y - 0.49885366846268053 * z) / 100,
  (-0.9691452513005321 * x + 1.8758853451067872 * y + 0.04156585616912061 * z) / 100, (0.05562093689691305 * x - 0.20395524564742123 * y + 1.0571799111220335 * z) / 100];
const yFromL = (l) => { const f = (l + 16) / 116; return 100 * (f * f * f > 216 / 24389 ? f * f * f : (116 * f - 16) / (24389 / 27)); };
const VC = (() => {
  const [X, Y, Z] = [95.047, 100, 108.883], la = (200 / Math.PI) * yFromL(50) / 100, f = 1, c = 0.69, nc = 1;
  const w = [0.401288 * X + 0.650173 * Y - 0.051461 * Z, -0.250268 * X + 1.204414 * Y + 0.045854 * Z, -0.002079 * X + 0.048952 * Y + 0.953127 * Z];
  const d = Math.max(0, Math.min(1, f * (1 - (1 / 3.6) * Math.exp((-la - 42) / 92))));
  const rgbD = w.map((v) => d * (100 / v) + 1 - d);
  const k = 1 / (5 * la + 1), k4 = k * k * k * k, fl = k4 * la + 0.1 * (1 - k4) * (1 - k4) * Math.cbrt(5 * la);
  const n = yFromL(50) / 100, z = 1.48 + Math.sqrt(n), nbb = 0.725 / Math.pow(n, 0.2);
  const a = w.map((v, i) => { const p = Math.pow(fl * rgbD[i] * v / 100, 0.42); return 400 * p / (p + 27.13); });
  return { n, aw: (2 * a[0] + a[1] + 0.05 * a[2]) * nbb, nbb, ncb: nbb, c, nc, rgbD, fl, z };
})();
function camHue(hex) {
  const [x, y, z] = linXyz(hexLin(hex));
  const raw = [0.401288 * x + 0.650173 * y - 0.051461 * z, -0.250268 * x + 1.204414 * y + 0.045854 * z, -0.002079 * x + 0.048952 * y + 0.953127 * z];
  const [rA, gA, bA] = raw.map((v, i) => { const p = Math.pow(VC.fl * Math.abs(v * VC.rgbD[i]) / 100, 0.42); return Math.sign(v) * 400 * p / (p + 27.13); });
  return (Math.atan2((rA + gA - 2 * bA) / 9, (11 * rA - 12 * gA + bA) / 11) * 180 / Math.PI + 360) % 360;
}
function camXyz(J, chroma, hue) {
  const alpha = chroma === 0 || J === 0 ? 0 : chroma / Math.sqrt(J / 100);
  const t = Math.pow(alpha / Math.pow(1.64 - Math.pow(0.29, VC.n), 0.73), 1 / 0.9), hr = hue * Math.PI / 180;
  const eHue = 0.25 * (Math.cos(hr + 2) + 3.8), ac = VC.aw * Math.pow(J / 100, 1 / VC.c / VC.z);
  const p1 = eHue * (50000 / 13) * VC.nc * VC.ncb, p2 = ac / VC.nbb, hs = Math.sin(hr), hc = Math.cos(hr);
  const gamma = 23 * (p2 + 0.305) * t / (23 * p1 + 11 * t * hc + 108 * t * hs), a = gamma * hc, b = gamma * hs;
  const f = [(460 * p2 + 451 * a + 288 * b) / 1403, (460 * p2 - 891 * a - 261 * b) / 1403, (460 * p2 - 220 * a - 6300 * b) / 1403]
    .map((v, i) => Math.sign(v) * (100 / VC.fl) * Math.pow(Math.max(0, 27.13 * Math.abs(v) / (400 - Math.abs(v))), 1 / 0.42) / VC.rgbD[i]);
  return [1.86206786 * f[0] - 1.01125463 * f[1] + 0.14918677 * f[2], 0.38752654 * f[0] + 0.62144744 * f[1] - 0.00897398 * f[2], -0.0158415 * f[0] - 0.03412294 * f[1] + 1.04996444 * f[2]];
}
function hct(hue, chroma, tone) {
  if (tone <= 0.01) return '#000000';
  if (tone >= 99.99) return '#ffffff';
  const yT = yFromL(tone);
  const at = (ch) => {
    let lo = 0, hi = 100, xyz = null;
    for (let i = 0; i < 26; i++) { const J = (lo + hi) / 2; xyz = camXyz(J, ch, hue); if (xyz[1] < yT) lo = J; else hi = J; }
    const l = xyzLin(xyz);
    return l.every((v) => v >= -0.003 && v <= 1.003) ? l : null;
  };
  let best = at(chroma);
  if (!best) {
    let lo = 0, hi = chroma;
    best = at(0) || [yT / 100, yT / 100, yT / 100];
    for (let i = 0; i < 14; i++) { const m = (lo + hi) / 2, r = at(m); if (r) { lo = m; best = r; } else hi = m; }
  }
  return rgbHex(best.map((v) => delin(Math.max(0, Math.min(1, v)))));
}
const schemeCache = {};
function m3Scheme(seed, dark) {
  const key = seed + dark;
  if (schemeCache[key]) return schemeCache[key];
  const hue = camHue(seed), P = (t) => hct(hue, 36, t), Sx = (t) => hct(hue, 16, t), N = (t) => hct(hue, 6, t), NV = (t) => hct(hue, 8, t), E = (t) => hct(25, 84, t);
  return (schemeCache[key] = dark
    ? { primary: P(80), onPrimary: P(20), primaryContainer: P(30), onPrimaryContainer: P(90), secondaryContainer: Sx(30), onSecondaryContainer: Sx(90),
      surface: N(12), surfaceLow: N(10), surfaceContainer: N(6), surfaceHigh: N(17), surfaceHighest: N(22), onSurface: N(90), onSurfaceVariant: NV(80), outline: NV(60), outlineVariant: NV(30), error: E(80), onError: E(20) }
    : { primary: P(40), onPrimary: P(100), primaryContainer: P(90), onPrimaryContainer: P(10), secondaryContainer: Sx(90), onSecondaryContainer: Sx(10),
      surface: N(99), surfaceLow: N(96), surfaceContainer: N(94), surfaceHigh: N(92), surfaceHighest: N(90), onSurface: N(10), onSurfaceVariant: NV(30), outline: NV(50), outlineVariant: NV(80), error: E(40), onError: E(100) });
}

const THEMES = {};
THEMES.material = theme(FLAT, {
  label: 'Material 3 (Lite)', accent0: ['#415f91', '#415f91'], labelPos: 'inside', toolLabels: 'none', btnWeight: 600, btnPad: 16, panelHead: 44,
  dialogActions: 'text', // no Material, os botões do diálogo são de texto (chapados), inclusive a ação principal
  r: { win: 8, btn: 12, field: 4, menu: 8, item: 8, panel: 12, cb: 2, tab: 0, search: 12 },
  m: { title: 30, bar: 32, tool: 48, btn: 32, field: 40, row: 36, row3: 76, side: 52, cb: 16, header: 28, status: 24, ib: 32, ih: 32, menuV: 4, menuInset: 4, menuLead: 10, chip: 28 },
  font: { family: '"Segoe UI", Roboto, system-ui, sans-serif', ui: 13, small: 12, title: 20 },
  pal(dark, accent) {
    const s = m3Scheme(accent, dark);
    return { m: s, win: s.surfaceContainer, view: s.surface, side: s.surfaceLow, text: s.onSurface, dim: s.onSurfaceVariant, dis: mix(s.surface, s.onSurface, 0.38),
      line: s.outlineVariant, border: s.onSurfaceVariant, hover: mix(s.surface, s.onSurface, 0.08), press: mix(s.surface, s.onSurface, 0.12),
      sel: s.secondaryContainer, selText: s.onSecondaryContainer, accent: s.primary, onAccent: s.onPrimary, link: s.primary,
      title: s.surfaceHigh, titleText: s.onSurface, bar: s.surfaceLow, tool: s.surfaceLow, menu: s.surface, menuLine: s.outline, menuSel: mix(s.surface, s.onSurface, 0.08), menuSelText: s.onSurface,
      btn: s.secondaryContainer, btnText: s.onSecondaryContainer, btnLine: s.outline, field: s.surface, fieldLine: s.outline, track: s.surfaceHighest,
      card: s.surface, cardLine: null, frameLine: s.outlineVariant, sideSel: s.secondaryContainer, sideSelText: s.onSecondaryContainer, badge: s.error, status: s.surfaceLow };
  },
  menuTop(x, y, w, h, label, st, open) {
    if (open || st.hover) rr(x, y + 3, w, h - 6, 4, open ? C.sel : C.hover);
    T(label, x + w / 2, y + h / 2, open ? C.selText : C.text, F.ui + 1, 400, 'center');
  },
  menuBox(x, y, w, h) { rr(x, y, w, h, this.r.menu, C.menu, C.menuLine); }, // Lite: contorno no lugar da sombra
  toolbar(x, y, w, h) { rect(x, y, w, h, C.tool); },
  toolBtn(x, y, w, h, o, st) { // botão de ícone padrão: fundo só no hover
    const under = o.under || C.tool;
    if (o.on || st.hover) rr(x, y, w, h, 8, mix(o.on ? C.sel : under, C.text, st.pressed ? 0.12 : st.hover ? 0.08 : 0));
    toolContent(x, y, w, h, o, o.on ? C.selText : C.dim);
  },
  button(x, y, w, h, label, v, st, o = {}) {
    const under = o.under || C.view, s = C.m;
    let bg = under, fg = C.accent, line = null;
    if (v === 'filled') { bg = s.primary; fg = s.onPrimary; }
    if (v === 'tonal') { bg = s.secondaryContainer; fg = s.onSecondaryContainer; }
    if (v === 'outlined') line = s.outline;
    if (o.disabled) {
      fg = mix(under, s.onSurface, 0.38);
      if (v === 'filled' || v === 'tonal') bg = mix(under, s.onSurface, 0.12);
      if (line) line = mix(under, s.onSurface, 0.12);
    } else if (st.pressed) bg = mix(bg, fg, 0.16); else if (st.hover) bg = mix(bg, fg, 0.08);
    if (!label) { fg = v === 'standard' ? s.onSurfaceVariant : fg; }
    if (v !== 'text' || st.hover) rr(x, y, w, h, label ? this.r.btn : 8, bg, line);
    btnContent(x, y, w, h, label, fg, o, 600);
  },
  checkbox(x, y, on, st, dis) {
    const s = M.cb, off = dis ? C.dis : null;
    if (st.hover) rr(x - 10, y - 10, s + 20, s + 20, 8, C.hover);
    if (on) { rr(x, y, s, s, 2, off || C.accent); icon('check', x + s / 2, y + s / 2, dis ? C.view : C.onAccent, s); }
    else rr(x, y, s, s, 2, C.view, off || C.dim, 2);
    return s;
  },
  radio(x, y, on, st) {
    const s = M.cb + 2;
    if (st.hover) rr(x - 9, y - 9, s + 18, s + 18, 8, C.hover);
    disc(x + s / 2, y + s / 2, s, C.view, on ? C.accent : C.dim);
    rr(x + 0.5, y + 0.5, s - 1, s - 1, FULL, null, on ? C.accent : C.dim, 2);
    if (on) disc(x + s / 2, y + s / 2, Math.round(s / 2), C.accent);
    return s;
  },
  switchSize() { return [40, 22]; },
  switch(x, y, on, st) {
    const [w, h] = [40, 22];
    if (on) { rr(x, y, w, h, 8, st.hover ? mix(C.accent, C.onAccent, 0.08) : C.accent); rr(x + w - h + 3, y + 3, h - 6, h - 6, 5, C.onAccent); }
    else { rr(x, y, w, h, 8, C.track, C.m.outline, 2); rr(x + 5, y + 5, h - 10, h - 10, 3, st.hover ? C.dim : C.m.outline); }
    return w;
  },
  field(x, y, w, h, text, o, st) {
    const focus = o.focus, r = 4, tx = x + 14;
    let ty = y + h / 2;
    if (o.search) { // a barra de busca: recipiente preenchido, sem contorno
      const bg = mix(C.m.surfaceHigh, C.text, st.hover ? 0.06 : 0);
      rr(x, y, w, h, this.r.search, bg);
      icon('search', x + 22, y + h / 2, C.dim, 18);
      T(fit(text || o.placeholder, w - 60, F.ui + 1), x + 40, y + h / 2, text ? C.text : C.dim, F.ui + 1);
      return;
    }
    if (o.filled) {
      const fill = mix(C.m.surfaceHighest, C.text, st.hover ? 0.08 : 0), line = focus ? C.accent : C.dim, lw = focus ? 2 : 1;
      rr(x, y, w, h, r, line); rr(x, y, w, h - lw, r, fill);
      if (o.label) { T(o.label, tx, y + 11, focus ? C.accent : C.dim, 10); ty = y + 26; }
    } else {
      rr(x, y, w, h, r, o.under || C.view, focus ? C.accent : st.hover ? C.text : C.m.outline, focus ? 2 : 1);
      if (o.label) { const lw = TW(o.label, 12); rect(tx - 4, y - 1, lw + 8, 3, o.under || C.view); T(o.label, tx, y, focus ? C.accent : C.dim, 12); }
    }
    T(fit(text, w - 40, F.ui + 1), tx, ty, C.text, F.ui + 1);
    if (focus && o.caret) rect(Math.round(tx + TW(text, F.ui + 1)) + 1, ty - 8, 1, 16, C.accent);
    if (o.chevron) icon('chevron', x + w - 18, y + h / 2, C.dim, 16);
  },
  select(x, y, w, h, text, st, open, o = {}) { this.field(x, y, w, h, text, Object.assign({}, o, { chevron: true, focus: open }), st); },
  tab(x, y, w, h, label, on, st) {
    if (st.hover) rect(x, y, w, h, mix(C.view, C.accent, 0.08));
    T(label, x + w / 2, y + h / 2, on ? C.accent : C.dim, F.ui, 600, 'center');
    if (on) rr(x + 8, y + h - 3, w - 16, 3, 0, C.accent);
  },
  segTrack(x, y, w, h) { rr(x, y, w, h, this.r.btn, C.view, C.m.outline); },
  seg(x, y, w, h, label, on, st, i, n) {
    const r = Math.max(0, this.r.btn - 1), shape = i === 0 ? [r, 0, 0, r] : i === n - 1 ? [0, r, r, 0] : 0;
    if (on || st.hover) rr(x + 1, y + 1, w - (i === n - 1 ? 2 : 1), h - 2, shape, on ? C.sel : C.hover);
    if (i) rect(x, y + 1, 1, h - 2, C.m.outline);
    const tw = TW(label, F.ui, 600), tx = x + w / 2 - tw / 2 + (on ? 10 : 0);
    if (on) icon('check', tx - 12, y + h / 2, C.selText, 16);
    T(label, tx, y + h / 2, on ? C.selText : C.text, F.ui, 600);
  },
  slider(x, y, w, v, st) {
    const vx = Math.round(x + w * v);
    rr(x, y - 2, w, 4, 2, C.sel); rr(x, y - 2, vx - x, 4, 2, C.accent);
    rr(vx - 3, y - 11, 6, 22, 2, st.hover ? mix(C.accent, C.onAccent, 0.12) : C.accent);
  },
  progress(x, y, w, v) { rr(x, y - 2, w, 4, 2, C.sel); rr(x, y - 2, Math.round(w * v), 4, 2, C.accent); },
  row(x, y, w, h, o, st) {
    const r = o.card ? 12 : 8;
    if (o.sel) rr(x, y, w, h, r, mix(C.sel, C.selText, st.hover ? 0.06 : 0));
    else if (o.card) rr(x, y, w, h, r, mix(C.view, C.text, st.pressed ? 0.1 : st.hover ? 0.05 : 0));
    else if (st.hover) rr(x, y, w, h, r, C.hover);
    return o.sel ? [C.selText, C.selText] : [C.text, C.dim];
  },
  sideItem(x, y, w, h, o, st) { // rail: o destino escolhido é o bloco inteiro pintado
    const fg = o.sel ? C.selText : C.dim, fill = o.sel ? mix(C.sel, C.selText, st.hover ? 0.08 : 0) : mix(C.win, C.text, st.pressed ? 0.14 : 0.08);
    if (o.sel || st.hover) rr(x, y, w, h, o.vertical ? 8 : 12, fill);
    if (o.vertical) {
      icon(o.icon, x + w / 2, y + h * 0.36, fg, 20); T(fit(o.label, w - 4, F.small - 1), x + w / 2, y + h * 0.76, fg, F.small - 1, o.sel ? 600 : 400, 'center');
      if (o.badge) { rr(x + w / 2 + 4, y + 3, 17, 15, FULL, C.badge); T(String(o.badge), x + w / 2 + 12.5, y + 10.5, C.m.onError, F.small - 2, 600, 'center'); }
      return;
    }
    icon(o.icon, x + 16 + 10, y + h / 2, fg, 20); T(o.label, x + 16 + 20 + 12, y + h / 2, fg, F.ui, o.sel ? 600 : 400);
    if (o.badge) T(String(o.badge), x + w - 16, y + h / 2, fg, F.small, 600, 'right');
  },
  panel(x, y, w, h, title) {
    rr(x, y, w, h, 12, C.view);
    if (title) T(fit(title, w - 32, F.small + 1, 600), x + 16, y + 16 + F.small / 2, C.dim, F.small + 1, 600);
    return title ? 16 + F.small + 16 : 16;
  },
  header(x, y, w, h, cols) {
    cols.forEach(([label, cx]) => T(label, cx + 8, y + h / 2, C.dim, F.small, 600));
    rect(x, y + h - 1, w, 1, C.line);
  },
  chip(x, y, w, h, label, on, st) { // chip de filtro
    const fg = on ? C.selText : C.dim;
    let bg = on ? C.sel : C.view;
    if (st.hover) bg = mix(bg, fg, st.pressed ? 0.16 : 0.08);
    rr(x, y, w, h, 8, bg, on ? null : C.m.outline);
    const p = Math.round(h / 2);
    if (on) icon('check', x + p / 2 + 8, y + h / 2, fg, 16);
    T(label, x + (on ? p / 2 + 16 + p / 2 : p), y + h / 2, fg, F.ui, 600);
  },
  chipW(label, on) { const p = 14; return Math.round(TW(label, F.ui, 600) + (on ? p / 2 + 16 + p / 2 : p) + p); },
  dialogBox(x, y, w, h) { rr(x, y, w, h, 12, C.m.surfaceHigh, C.m.outlineVariant); },
});

// ---------- Windows 11 (serve de 10/11) ----------
THEMES.w11 = theme(FLAT, {
  label: 'Windows 10/11', accent0: ['#005fb8', '#4cc2ff'], panelHead: 40,
  r: { win: 8, btn: 4, field: 4, menu: 8, item: 4, panel: 8, cb: 4 },
  m: { title: 32, bar: 30, tool: 44, btn: 32, field: 32, row: 32, row3: 74, side: 36, cb: 20, header: 28, status: 24, ib: 34, ih: 30 },
  font: { family: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif', ui: 14, small: 12, title: 20 },
  pal(dark, accent) {
    return dark
      ? { win: '#202020', view: '#272727', side: '#202020', text: '#ffffff', dim: '#c5c5c5', dis: '#787878', line: '#3a3a3a', border: '#a0a0a0', hover: '#2d2d2d', press: '#292929',
        sel: '#2d2d2d', selText: '#ffffff', selDim: '#c5c5c5', accent, onAccent: onColor(accent), title: '#202020', titleText: '#ffffff', bar: '#202020', tool: '#202020',
        menu: '#2c2c2c', menuLine: '#454545', menuSel: '#383838', menuSelText: '#ffffff', btn: '#2d2d2d', btnText: '#ffffff', btnLine: '#3a3a3a', field: '#2d2d2d', fieldLine: '#3a3a3a',
        track: '#9a9a9a', card: '#2b2b2b', cardLine: '#1c1c1c', frameLine: 'rgba(255,255,255,0.12)', sideSel: '#2d2d2d', status: '#202020', fieldBottom: '#9a9a9a' }
      : { win: '#f3f3f3', view: '#ffffff', side: '#f3f3f3', text: '#1a1a1a', dim: '#5f5f5f', dis: '#a0a0a0', line: '#e5e5e5', border: '#8a8a8a', hover: '#e9e9e9', press: '#e2e2e2',
        sel: '#ededed', selText: '#1a1a1a', selDim: '#5f5f5f', accent, onAccent: onColor(accent), title: '#f3f3f3', titleText: '#1a1a1a', bar: '#f3f3f3', tool: '#f3f3f3',
        menu: '#f9f9f9', menuLine: '#d8d8d8', menuSel: '#ececec', menuSelText: '#1a1a1a', btn: '#fbfbfb', btnText: '#1a1a1a', btnLine: '#e0e0e0', field: '#ffffff', fieldLine: '#e3e3e3',
        track: '#8a8a8a', card: '#fbfbfb', cardLine: '#e5e5e5', frameLine: 'rgba(0,0,0,0.22)', sideSel: '#eaeaea', status: '#f3f3f3', fieldBottom: '#868686' };
  },
  toolbar(x, y, w, h) { rect(x, y, w, h, C.tool); },
  button(x, y, w, h, label, v, st, o = {}) {
    if (v === 'text') { // botão "sutil": sem fundo até o mouse passar
      if (st.hover && !o.disabled) rr(x, y, w, h, 4, st.pressed ? C.press : C.hover);
      btnContent(x, y, w, h, label, o.disabled ? C.dis : C.text, o, 400); return;
    }
    FLAT.button.call(this, x, y, w, h, label, v, st, o);
    if (v !== 'filled' && !o.disabled) rect(x + 3, y + h - 1, w - 6, 1, C.fieldLine === '#3a3a3a' ? '#303030' : '#d0d0d0');
  },
  checkbox(x, y, on, st, dis) {
    const s = M.cb;
    if (on) { rr(x, y, s, s, 4, dis ? C.dis : mix(C.accent, C.view, st.hover ? 0.1 : 0)); icon('check', x + s / 2, y + s / 2, C.onAccent, 14, false, 1.6); }
    else rr(x, y, s, s, 4, st.hover ? C.hover : C.field, C.border);
    return s;
  },
  radio(x, y, on, st) {
    const s = M.cb;
    if (on) { disc(x + s / 2, y + s / 2, s, C.accent); disc(x + s / 2, y + s / 2, st.hover ? 10 : 8, C.onAccent); }
    else { disc(x + s / 2, y + s / 2, s, st.hover ? C.hover : C.field, C.border); }
    return s;
  },
  switchSize() { return [40, 20]; },
  switch(x, y, on, st) {
    if (on) { rr(x, y, 40, 20, FULL, C.accent); disc(x + 30, y + 10, st.hover ? 14 : 12, C.onAccent); }
    else { rr(x, y, 40, 20, FULL, st.hover ? C.hover : C.field, C.dim); disc(x + 10, y + 10, st.hover ? 14 : 12, C.dim); }
    return 40;
  },
  field(x, y, w, h, text, o, st) {
    rr(x, y, w, h, 4, o.focus ? C.view : st.hover ? C.hover : C.field, C.fieldLine);
    g.save(); g.beginPath(); g.roundRect(x, y, w, h, 4); g.clip();
    rect(x, y + h - (o.focus ? 2 : 1), w, o.focus ? 2 : 1, o.focus ? C.accent : C.fieldBottom); g.restore();
    this.fieldText(x, y, w, h, text, o);
  },
  tab(x, y, w, h, label, on, st) {
    if (st.hover && !on) rr(x + 2, y + 3, w - 4, h - 6, 4, C.hover);
    T(label, x + w / 2, y + h / 2 - 1, on ? C.text : C.dim, F.ui, on ? 600 : 400, 'center');
    if (on) rr(x + w / 2 - 8, y + h - 4, 16, 3, 2, C.accent);
  },
  tabBase() {},
  seg(x, y, w, h, label, on, st, i) {
    if (on) { rr(x + 2, y + 2, w - 4, h - 4, 4, C.view, C.btnLine); rr(x + w / 2 - 8, y + h - 5, 16, 3, 2, C.accent); }
    else if (st.hover) rr(x + 2, y + 2, w - 4, h - 4, 4, C.hover);
    T(label, x + w / 2, y + h / 2 - 1, on ? C.text : C.dim, F.ui, on ? 600 : 400, 'center');
  },
  segTrack(x, y, w, h) { rr(x, y, w, h, 6, C.win, C.btnLine); },
  slider(x, y, w, v, st) {
    const vx = Math.round(x + w * v);
    rr(x, y - 2, w, 4, 2, C.track); rr(x, y - 2, vx - x, 4, 2, C.accent);
    disc(vx, y, 20, C.btn, C.btnLine); disc(vx, y, st.hover ? 14 : 12, C.accent);
  },
  progress(x, y, w, v) { rect(x, y, w, 1, C.track); rr(x, y - 1, Math.round(w * v), 3, 2, C.accent); },
  row(x, y, w, h, o, st) {
    if (o.card) { // cartão do WinUI: camada mais clara que o fundo, borda fina; a seleção leva a marca de destaque
      rr(x, y, w, h, 8, o.sel ? mix(C.card, C.text, 0.05) : st.hover ? mix(C.card, C.text, 0.03) : C.card, o.sel ? mix(C.cardLine, C.text, 0.12) : C.cardLine);
      if (o.sel) rr(x + 1, y + h / 2 - 12, 3, 24, 2, C.accent);
    } else if (o.sel) { rr(x, y, w, h, 4, st.hover ? C.hover : C.sel); rr(x, y + h / 2 - 8, 3, 16, 2, C.accent); }
    else if (st.hover) rr(x, y, w, h, 4, C.hover);
    return [C.text, C.dim];
  },
  sideItem(x, y, w, h, o, st) {
    if (o.sel) { rr(x, y, w, h, 4, st.hover ? C.hover : C.sideSel); rr(x, y + h / 2 - 8, 3, 16, 2, C.accent); }
    else if (st.hover) rr(x, y, w, h, 4, C.hover);
    if (o.vertical) { // rail: ícone centrado, rótulo pequeno embaixo; o escolhido leva o ícone na cor de destaque
      icon(o.icon, x + w / 2, y + h * 0.38, o.sel ? C.accent : C.text, 18, false, 1.3);
      T(fit(o.label, w - 4, F.small), x + w / 2, y + h * 0.76, o.sel ? C.text : C.dim, F.small, o.sel ? 600 : 400, 'center');
      if (o.badge) this.badge(x + w / 2 + 12, y + 9, o.badge);
      return;
    }
    icon(o.icon, x + 14 + 8, y + h / 2, C.text, 16, false, 1.3);
    T(fit(o.label, w - 70), x + 44, y + h / 2, C.text, F.ui);
    if (o.badge) this.badge(x + w - 18, y + h / 2, o.badge);
  },
  panel(x, y, w, h, title) {
    rr(x, y, w, h, 8, C.card, C.cardLine);
    if (title) T(fit(title, w - 32, F.ui, 600), x + 16, y + 20, C.text, F.ui, 600);
    return title ? 40 : 16;
  },
  chip(x, y, w, h, label, on, st) { // botão de alternar: ligado, fica na cor de destaque
    if (on) rr(x, y, w, h, 4, mix(C.accent, C.view, st.hover ? 0.1 : 0)); else this.button(x, y, w, h, '', 'outlined', st);
    btnContent(x, y, w, h, label, on ? C.onAccent : C.text, {}, 400);
  },
  chipW(label) { return Math.round(TW(label, F.ui) + 2 * this.btnPad); },
  dialogBox(x, y, w, h) { shadow(x, y, w, h, 8, 40, 14, 0.35); rr(x, y, w, h, 8, C.view, C.menuLine); },
});

// ---------- macOS (o atual, 27 "Golden Gate") ----------
// Medidas em pontos, tiradas de capturas do 26 e do 27 com o semáforo como régua e de medições publicadas (docs\temas.md
// §3.2): semáforo de 14 com passo de 23, centrado a 26 do canto na faixa de 52; barra de título separada de 32;
// canto da janela de 16; botão comum de 24 com canto de 6 (cápsula a partir de 28, tamanho "large"); busca em
// cápsula de 28; botões da barra de ferramentas em vidro, círculos de 36. Do 27: a barra lateral vai até a borda
// da janela, sem recuo nem sombra, seleção cinza bem sutil e ícones coloridos.
THEMES.mac = theme(FLAT, {
  label: 'macOS', accent0: ['#007aff', '#0a84ff'], toolLabels: 'none', tabsStyle: 'segmented', menuIcons: false, titleWeight: 600, btnPad: 14,
  sideToggleIcon: 'sidebar',
  r: { win: 16, btn: 6, field: 6, menu: 10, item: 8, panel: 12, cb: 4 },
  m: { title: 32, bar: 24, tool: 52, btn: 24, field: 24, search: 28, barBtn: 36, row: 26, row3: 78, side: 32, cb: 14, header: 24, status: 22, ib: 28, ih: 24, menuV: 5, menuInset: 5, menuLead: 9, sep: 11 },
  font: { family: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Helvetica Neue", "Segoe UI", sans-serif', ui: 13, small: 11, title: 17, barTitle: 15 },
  pal(dark, accent) {
    return dark
      ? { win: '#2b2b2d', view: '#1e1e1e', side: '#2f2e33', text: '#e6e6e6', dim: '#9a9a9d', dis: '#5f5f61', line: '#3a3a3c', border: '#6a6a6d', hover: '#36363a', press: '#424246',
        sel: accent, selText: '#ffffff', selDim: mix(accent, '#ffffff', 0.75), accent, onAccent: '#ffffff', title: '#2b2b2d', titleText: '#d8d8d8', bar: '#2b2b2d', tool: '#2b2b2d', toolIcon: '#b4b4b6',
        menu: '#2f2f31', menuLine: '#505053', menuSel: accent, menuSelText: '#ffffff', btn: '#3e3e41', btnText: '#ececec', btnLine: '#3e3e41', field: '#2a2a2c', fieldLine: '#4c4c4f',
        track: '#3e3e41', card: '#262628', cardLine: '#3a3a3c', frameLine: 'rgba(0,0,0,0.85)', frameInner: 'rgba(255,255,255,0.13)', sideSel: '#38383b', sideIcon: accent, status: '#2b2b2d', glass: 'rgba(40,40,44,0.72)',
        sidePanel: '#262628', glassBtn: '#38383b', glassLine: 'rgba(255,255,255,0.10)', searchFill: 'rgba(255,255,255,0.10)' }
      : { win: '#ececec', view: '#ffffff', side: '#e6e6e9', text: '#262626', dim: '#7f7f82', dis: '#b4b4b6', line: '#e3e3e3', border: '#b3b3b5', hover: '#e8e8e8', press: '#dcdcdc',
        sel: accent, selText: '#ffffff', selDim: mix(accent, '#ffffff', 0.78), accent, onAccent: '#ffffff', title: '#ececec', titleText: '#4c4c4c', bar: '#ececec', tool: '#ececec', toolIcon: '#6e6e72',
        menu: '#f1f1f1', menuLine: '#c9c9c9', menuSel: accent, menuSelText: '#ffffff', btn: '#e3e3e5', btnText: '#262626', btnLine: '#e3e3e5', field: '#ffffff', fieldLine: '#d6d6d8',
        track: '#e0e0e2', card: '#f4f4f5', cardLine: '#e1e1e3', frameLine: 'rgba(0,0,0,0.20)', sideSel: '#e0e0e0', sideIcon: accent, status: '#ececec', glass: 'rgba(246,246,246,0.78)',
        sidePanel: '#ebebeb', glassBtn: '#f8f8f8', glassLine: 'rgba(0,0,0,0.09)', searchFill: 'rgba(0,0,0,0.09)' };
  },
  frameBegin(x, y, w, h) { // sombra larga e macia, mais uma de contato; canto de 16
    shadow(x, y, w, h, 16, 60, 22, 0.32); shadow(x, y, w, h, 16, 3, 1, 0.18);
    rr(x, y, w, h, 16, C.win);
    g.save(); g.beginPath(); g.roundRect(x, y, w, h, 16); g.clip();
    return { x, y, w, h };
  },
  frameEnd(x, y, w, h) { // contorno fino e escuro; no escuro, mais um filete claro por dentro
    g.restore();
    rr(x + 0.5, y + 0.5, w - 1, h - 1, 16, null, C.frameLine);
    if (C.frameInner) rr(x + 1.5, y + 1.5, w - 3, h - 3, 15, null, C.frameInner);
  },
  /** Semáforo: discos de 14 com passo de 23, com margem igual em cima e à esquerda (19 na faixa de 52, 9 na barra de
   *  título de 32). */
  capSize(h) { return { w: 14, h: 14, gap: 9, pad: Math.round((h - 14) / 2) }; },
  /** A barra de título separada do macOS: no fundo da janela, sem linha embaixo, o título centrado na janela
   *  inteira, sem ícone do app (o macOS só põe o ícone de documento, que o correio não tem). */
  titleBar(x, y, w, h, title) {
    rect(x, y, w, h, C.win);
    T(fit(title, w - 200, F.ui, 600), x + w / 2, y + h / 2, C.titleText, F.ui, 600, 'center');
  },
  /** A barra lateral do macOS 27: vai até a borda da janela, sem recuo nem sombra (o painel flutuante do 26 saiu),
   *  sem divisória. O vidro é uma cor opaca (sem translucidez nem o tom do papel de parede no mockup); na
   *  janela inativa ele clareia, o que o mockup não mostra. Devolve a área de dentro, onde o rail se desenha. */
  sidePanel(x, y, w, h) {
    rect(x, y, w, h, C.sidePanel);
    return { x, y, w, h, fill: C.sidePanel };
  },
  vsep() {}, // na barra do Mac os grupos se separam por espaço, não por linha
  capBtn(kind, x, y, w, h, st) {
    const c = { close: ['#ff5a5f', '#e0444e'], min: ['#fcc800', '#dfb320'], max: ['#33c95a', '#24ad4c'] }[kind];
    disc(x + 7, y + 7, 14, c[0], c[1]);
    if (st.hover) icon(kind === 'max' ? 'chevUp' : kind, x + 7, y + 7, 'rgba(0,0,0,0.55)', 9, false, 1.6);
  },
  menuTop(x, y, w, h, label, st, open, bold) {
    if (open) rr(x, y + 2, w, h - 4, 4, A(C.text === '#262626' ? '#000000' : '#ffffff', 0.12));
    T(label, x + w / 2, y + h / 2, C.text, F.ui, bold ? 700 : 400, 'center');
  },
  /** Grupo de botões da barra de ferramentas: cápsula de vidro (círculo, com um botão só), sombra bem leve e
   *  contorno fino. Os botões dentro dela não têm fundo próprio, só o realce ao passar o mouse. */
  barGroup(x, y, w, h) { shadow(x, y, w, h, FULL, 6, 1, 0.10); rr(x, y, w, h, FULL, C.glassBtn, C.glassLine); },
  menuBox(x, y, w, h) { shadow(x, y, w, h, 10, 22, 8, 0.28); rr(x, y, w, h, 10, C.menu, C.menuLine); },
  menuHi(x, y, w, h) { rr(x, y, w, h, 6, C.menuSel); return C.menuSelText; },
  toolBtn(x, y, w, h, o, st) { // botão de ícone: fundo redondo ao passar o mouse, sem relevo
    if (st.pressed || o.on) rr(x, y, w, h, FULL, A(C.text === '#262626' ? '#000000' : '#ffffff', 0.12));
    else if (st.hover) rr(x, y, w, h, FULL, A(C.text === '#262626' ? '#000000' : '#ffffff', 0.06));
    toolContent(x, y, w, h, o, o.dis ? C.dis : C.toolIcon);
  },
  button(x, y, w, h, label, v, st, o = {}) {
    if (v === 'text') { btnContent(x, y, w, h, label, o.disabled ? C.dis : st.pressed ? mix(C.accent, C.text, 0.3) : C.accent, o, 400); return; }
    const def = v === 'filled' && !o.disabled, r = h >= 28 ? FULL : 6;
    rr(x, y, w, h, r, def ? (st.pressed ? mix(C.accent, '#000000', 0.15) : C.accent) : st.pressed ? mix(C.btn, C.text, 0.1) : st.hover ? mix(C.btn, C.text, 0.04) : C.btn);
    btnContent(x, y, w, h, label, o.disabled ? C.dis : def ? '#ffffff' : C.btnText, o, 400);
  },
  checkbox(x, y, on, st, dis) {
    const s = M.cb;
    if (on) { rr(x, y, s, s, 4, dis ? C.dis : C.accent); icon('check', x + s / 2, y + s / 2, '#ffffff', 12, false, 2); }
    else rr(x, y, s, s, 4, C.field, C.border);
    return s;
  },
  radio(x, y, on, st) {
    const s = M.cb;
    if (on) { disc(x + s / 2, y + s / 2, s, C.accent); disc(x + s / 2, y + s / 2, 6, '#ffffff'); }
    else disc(x + s / 2, y + s / 2, s, C.field, C.border);
    return s;
  },
  switchSize() { return [32, 18]; },
  switch(x, y, on, st) {
    rr(x, y, 32, 18, FULL, on ? C.accent : C.track);
    const kx = on ? x + 23 : x + 9;
    g.save(); g.shadowColor = 'rgba(0,0,0,0.3)'; g.shadowBlur = 2; g.shadowOffsetY = 0.5; disc(kx, y + 9, 16, '#ffffff'); g.restore();
    return 32;
  },
  field(x, y, w, h, text, o, st) {
    // a busca é uma cápsula: cinza no conteúdo, de vidro na barra de ferramentas; o campo comum tem canto de 6
    if (o.search && o.bar) this.barGroup(x, y, w, h);
    else if (o.search) rr(x, y, w, h, FULL, C.searchFill);
    else rr(x, y, w, h, 6, C.field, C.fieldLine);
    if (o.focus) rr(x - 3.5, y - 3.5, w + 7, h + 7, o.search ? FULL : 9, null, A(C.accent, 0.5), 3.5);
    this.fieldText(x, y, w, h, text, o);
  },
  fieldText(x, y, w, h, text, o) {
    let tx = x + (o.search ? h / 2 - 2 : 7);
    if (o.search) { icon('search', tx + 6, y + h / 2, C.dim, 14); tx += 20; }
    T(fit(text || o.placeholder || '', x + w - tx - 8), tx, y + h / 2, text ? C.text : C.dim);
    if (o.focus && o.caret) rect(Math.round(tx + TW(text)) + 1, y + h / 2 - 7, 1, 14, C.text);
  },
  select(x, y, w, h, text, st, open) { // botão de lista suspensa: o botão cinza com as setas duplas (sem o quadrado azul de antes do 26)
    this.button(x, y, w, h, '', 'outlined', st, { icon: null });
    T(fit(text, w - 34), x + 10, y + h / 2, C.btnText);
    icon('updown', x + w - 14, y + h / 2, C.btnText, 12, false, 1.5);
  },
  segTrack(x, y, w, h) { rr(x, y, w, h, FULL, A(C.text === '#262626' ? '#000000' : '#ffffff', 0.08)); },
  seg(x, y, w, h, label, on, st, i, n) { // segmentado em cápsula; o escolhido é uma cápsula clara por cima
    if (on) { shadow(x + 2, y + 2, w - 4, h - 4, FULL, 2, 0.5, 0.12); rr(x + 2, y + 2, w - 4, h - 4, FULL, C.text === '#262626' ? '#ffffff' : '#636366'); }
    else if (i && !S._segPrevOn) rect(x, y + 5, 1, h - 10, C.border);
    S._segPrevOn = on;
    T(label, x + w / 2, y + h / 2, C.text, F.ui, on ? 600 : 400, 'center');
  },
  slider(x, y, w, v, st) {
    const vx = Math.round(x + w * v);
    rr(x, y - 2, w, 4, 2, C.track); rr(x, y - 2, vx - x, 4, 2, C.accent);
    g.save(); g.shadowColor = 'rgba(0,0,0,0.35)'; g.shadowBlur = 3; g.shadowOffsetY = 1; disc(vx, y, 20, st.pressed ? '#f0f0f0' : '#ffffff'); g.restore();
  },
  progress(x, y, w, v) { rr(x, y - 3, w, 6, 3, C.track); rr(x, y - 3, Math.round(w * v), 6, 3, C.accent); },
  row(x, y, w, h, o, st) {
    if (o.sel) rr(x, y, w, h, 12, C.sel); else if (o.card) rr(x, y, w, h, 12, st.hover ? mix(C.view, C.text, 0.03) : C.view, C.cardLine);
    return o.sel ? [C.selText, C.selDim] : [C.text, C.dim];
  },
  sideItem(x, y, w, h, o, st) {
    if (o.sel) rr(x, y, w, h, 8, C.sideSel); else if (st.hover) rr(x, y, w, h, 8, mix(C.sidePanel || C.win, C.sideSel, 0.5));
    const wt = o.sel ? 600 : 400;
    if (o.vertical) { icon(o.icon, x + w / 2, y + h * 0.38, C.sideIcon, 20); T(fit(o.label, w - 4, F.small, wt), x + w / 2, y + h * 0.78, C.text, F.small, wt, 'center'); return; }
    icon(o.icon, x + 8 + 9, y + h / 2, C.sideIcon, 18, false, 1.5);
    T(fit(o.label, w - 60, F.ui, wt), x + 34, y + h / 2, C.text, F.ui, wt);
    if (o.badge) T(String(o.badge), x + w - 10, y + h / 2, C.dim, F.ui, 400, 'right');
  },
  panel(x, y, w, h, title) { // caixa de grupo: o título fica acima da caixa
    if (title) T(fit(title, w - 8, F.ui, 600), x + 2, y + 8, C.text, F.ui, 600);
    const top = title ? 20 : 0;
    rr(x, y + top, w, h - top, 12, C.card, C.cardLine);
    return top + 12;
  },
  chip(x, y, w, h, label, on, st) { // botão de alternar "embutido"
    if (on || st.hover) rr(x, y, w, h, 7, A(C.text === '#262626' ? '#000000' : '#ffffff', on ? 0.14 : 0.06));
    btnContent(x, y, w, h, label, C.text, {}, on ? 600 : 400);
  },
  chipW(label) { return Math.round(TW(label, F.ui, 600) + 20); },
  dialogBox(x, y, w, h) { shadow(x, y, w, h, 22, 50, 20, 0.4); rr(x, y, w, h, 22, C.menu, C.menuLine); },
});

// ---------- GNOME (Adwaita) ----------
THEMES.gnome = theme(FLAT, {
  label: 'GNOME (Adwaita)', accent0: ['#3584e4', '#3584e4'], panelHead: 36, toolLabels: 'none', tabsStyle: 'switcher', menuIcons: false, titleWeight: 700, btnWeight: 700, btnPad: 16,
  r: { win: 12, btn: 6, field: 6, menu: 12, item: 6, panel: 12, cb: 4 },
  m: { title: 46, bar: 46, tool: 46, btn: 34, field: 34, row: 36, row3: 80, side: 38, cb: 16, header: 28, status: 24, ib: 34, ih: 32, menuV: 6, menuInset: 6, menuLead: 12, sep: 13 },
  font: { family: '"Adwaita Sans", Cantarell, Inter, "Segoe UI", system-ui, sans-serif', ui: 14, small: 12, title: 20 },
  pal(dark, accent) {
    return dark
      ? { win: '#222226', view: '#1d1d20', side: '#2e2e32', text: '#ffffff', dim: '#9d9da0', dis: '#5c5c5f', line: '#38383c', border: '#6c6c70', hover: '#34343a', press: '#3e3e44',
        sel: '#3a3a3f', selText: '#ffffff', selDim: '#b0b0b3', accent, onAccent: '#ffffff', link: mix(accent, '#ffffff', 0.4), title: '#2e2e32', titleText: '#ffffff', bar: '#2e2e32', tool: '#2e2e32',
        menu: '#36363a', menuLine: '#4a4a4e', menuSel: '#46464a', menuSelText: '#ffffff', btn: '#3a3a3f', btnText: '#ffffff', btnLine: null, field: '#38383d', fieldLine: null,
        track: '#4a4a50', card: '#36363a', cardLine: '#2a2a2e', frameLine: 'rgba(0,0,0,0.75)', sideSel: '#46464b', status: '#2e2e32', destructive: '#e01b24' }
      : { win: '#fafafb', view: '#ffffff', side: '#ebebed', text: '#323235', dim: '#77777b', dis: '#b4b4b6', line: '#e4e4e6', border: '#a8a8ab', hover: '#ececee', press: '#dcdcdf',
        sel: '#e2e2e5', selText: '#323235', selDim: '#77777b', accent, onAccent: '#ffffff', link: mix(accent, '#000000', 0.15), title: '#ffffff', titleText: '#323235', bar: '#ffffff', tool: '#ffffff',
        menu: '#ffffff', menuLine: '#d7d7d9', menuSel: '#ededef', menuSelText: '#323235', btn: '#e6e6e8', btnText: '#323235', btnLine: null, field: '#e8e8ea', fieldLine: null,
        track: '#d4d4d7', card: '#ffffff', cardLine: '#dededf', frameLine: 'rgba(0,0,6,0.23)', sideSel: '#d9d9dc', status: '#fafafb', destructive: '#e01b24' };
  },
  capSize(h, set) { return { w: 24, h: 24, gap: set === 'close' ? 0 : 12, pad: 12 }; },
  capBtn(kind, x, y, w, h, st) {
    disc(x + 12, y + 12, 24, mix(C.title, C.text, st.pressed ? 0.2 : st.hover ? 0.15 : 0.1));
    icon(kind === 'max' ? 'chevUp' : kind === 'min' ? 'chevron' : 'close', x + 12, y + 12, C.text, kind === 'close' ? 10 : 12, false, 1.8);
  },
  toolBtn(x, y, w, h, o, st) { // botões chapados no header bar
    const by = y + (h - 34) / 2, bh = Math.min(34, h);
    if (st.pressed || o.on) rr(x, by, w, bh, 6, mix(o.under || C.tool, C.text, 0.15)); else if (st.hover) rr(x, by, w, bh, 6, mix(o.under || C.tool, C.text, 0.08));
    toolContent(x, y, w, h, o, o.dis ? C.dis : C.text);
  },
  button(x, y, w, h, label, v, st, o = {}) {
    if (v === 'text') { if (st.hover) rr(x, y, w, h, 6, st.pressed ? C.press : C.hover); btnContent(x, y, w, h, label, o.disabled ? C.dis : C.text, o, 700); return; }
    FLAT.button.call(this, x, y, w, h, label, v, st, o);
  },
  checkbox(x, y, on, st, dis) {
    const s = M.cb;
    if (on) { rr(x, y, s, s, 4, dis ? C.dis : mix(C.accent, '#ffffff', st.hover ? 0.1 : 0)); icon('check', x + s / 2, y + s / 2, '#ffffff', 13, false, 2.2); }
    else rr(x, y, s, s, 4, null, st.hover ? mix(C.border, C.text, 0.3) : C.border, 2);
    return s;
  },
  radio(x, y, on, st) {
    const s = M.cb;
    if (on) { disc(x + s / 2, y + s / 2, s, C.accent); disc(x + s / 2, y + s / 2, 6, '#ffffff'); }
    else rr(x, y, s, s, FULL, null, st.hover ? mix(C.border, C.text, 0.3) : C.border, 2);
    return s;
  },
  switchSize() { return [44, 24]; },
  switch(x, y, on, st) {
    rr(x, y, 44, 24, FULL, on ? C.accent : mix(C.track, C.text, st.hover ? 0.06 : 0));
    g.save(); g.shadowColor = 'rgba(0,0,0,0.25)'; g.shadowBlur = 2; g.shadowOffsetY = 1; disc(on ? x + 32 : x + 12, y + 12, 20, '#ffffff'); g.restore();
    return 44;
  },
  field(x, y, w, h, text, o, st) {
    rr(x, y, w, h, 6, mix(C.field, C.text, st.hover ? 0.04 : 0));
    if (o.focus) rr(x, y, w, h, 6, null, A(C.accent, 0.55), 2);
    this.fieldText(x, y, w, h, text, o);
  },
  select(x, y, w, h, text, st, open) {
    this.button(x, y, w, h, '', 'outlined', st, { icon: null });
    T(fit(text, w - 40), x + 12, y + h / 2, C.btnText); icon('chevron', x + w - 16, y + h / 2, C.text, 14, false, 1.8);
  },
  segTrack() {},
  seg(x, y, w, h, label, on, st, i, n) { // botões ligados ("linked"): juntos, com um vão de 1 px
    const r = 6, shape = n === 1 ? r : i === 0 ? [r, 0, 0, r] : i === n - 1 ? [0, r, r, 0] : 0;
    rr(x, y, w - (i < n - 1 ? 1 : 0), h, shape, on ? mix(C.btn, C.text, 0.15) : mix(C.btn, C.text, st.hover ? 0.05 : 0));
    T(label, x + w / 2, y + h / 2, C.text, F.ui, 700, 'center');
  },
  slider(x, y, w, v, st) {
    const vx = Math.round(x + w * v);
    rr(x, y - 2, w, 4, 2, C.track); rr(x, y - 2, vx - x, 4, 2, C.accent);
    g.save(); g.shadowColor = 'rgba(0,0,0,0.3)'; g.shadowBlur = 3; g.shadowOffsetY = 1; disc(vx, y, 20, '#ffffff'); g.restore();
  },
  progress(x, y, w, v) { rr(x, y - 4, w, 8, 4, C.track); rr(x, y - 4, Math.round(w * v), 8, 4, C.accent); },
  row(x, y, w, h, o, st) {
    if (o.sel) rr(x, y, w, h, o.card ? 12 : 6, mix(C.sel, C.text, st.hover ? 0.03 : 0));
    else if (o.card) rr(x, y, w, h, 12, st.hover ? C.hover : C.card, C.cardLine);
    else if (st.hover) rr(x, y, w, h, 6, C.hover);
    return [C.text, C.dim];
  },
  panel(x, y, w, h, title) { // grupo de preferências: título acima, cartão arredondado embaixo
    if (title) T(fit(title, w - 8, F.ui, 700), x + 4, y + 9, C.text, F.ui, 700);
    const top = title ? 22 : 0;
    rr(x, y + top, w, h - top, 12, C.card, C.cardLine);
    return top + 14;
  },
  chip(x, y, w, h, label, on, st) {
    rr(x, y, w, h, FULL, on ? mix(C.btn, C.text, 0.16) : mix(C.btn, C.text, st.hover ? 0.05 : 0));
    btnContent(x, y, w, h, label, C.text, { icon: on ? 'check' : null }, 700);
  },
  chipW(label, on) { return Math.round(TW(label, F.ui, 700) + 32 + (on ? 22 : 0)); },
  dialogBox(x, y, w, h) { shadow(x, y, w, h, 16, 40, 12, 0.35); rr(x, y, w, h, 16, C.menu, C.menuLine); },
});

// ---------- KDE (Breeze) ----------
THEMES.kde = theme(FLAT, {
  label: 'KDE (Breeze)', accent0: ['#3daee9', '#3daee9'], titleWeight: 400, panelHead: 34,
  r: { win: 6, btn: 4, field: 4, menu: 5, item: 3, panel: 4, cb: 3 },
  m: { title: 30, bar: 28, tool: 42, btn: 30, field: 30, row: 26, row3: 72, side: 28, cb: 18, header: 26, status: 26, ib: 32, ih: 28 },
  font: { family: '"Noto Sans", "Segoe UI", system-ui, sans-serif', ui: 13, small: 11, title: 17 },
  pal(dark, accent) {
    return dark
      ? { win: '#202326', view: '#141618', side: '#141618', text: '#fcfcfc', dim: '#a1a9b1', dis: '#5f6468', line: '#3b4045', border: '#646a70', hover: mix('#141618', accent, 0.2), press: mix('#141618', accent, 0.35),
        sel: accent, selText: '#ffffff', selDim: '#eaf6fc', accent, onAccent: '#ffffff', title: '#2a2e32', titleText: '#fcfcfc', bar: '#2a2e32', tool: '#2a2e32',
        menu: '#292c30', menuLine: '#4d5156', menuSel: mix('#292c30', accent, 0.25), menuSelText: '#fcfcfc', btn: '#292c30', btnText: '#fcfcfc', btnLine: '#4d5156', field: '#141618', fieldLine: '#4d5156',
        track: '#3b4045', card: '#25292c', cardLine: '#3b4045', frameLine: 'rgba(0,0,0,0.7)', sideSel: accent, sideSelText: '#ffffff', status: '#202326' }
      : { win: '#eff0f1', view: '#ffffff', side: '#ffffff', text: '#232629', dim: '#707d8a', dis: '#a0a6ab', line: '#d1d4d7', border: '#8f969c', hover: mix('#ffffff', accent, 0.2), press: mix('#ffffff', accent, 0.35),
        sel: accent, selText: '#ffffff', selDim: '#eaf6fc', accent, onAccent: '#ffffff', title: '#dee0e2', titleText: '#232629', bar: '#dee0e2', tool: '#dee0e2',
        menu: '#ffffff', menuLine: '#bfc3c7', menuSel: mix('#ffffff', accent, 0.25), menuSelText: '#232629', btn: '#fcfcfc', btnText: '#232629', btnLine: '#b4b8bc', field: '#ffffff', fieldLine: '#b4b8bc',
        track: '#c8ccd0', card: '#e8e9ea', cardLine: '#cfd2d5', frameLine: 'rgba(0,0,0,0.32)', sideSel: accent, sideSelText: '#ffffff', status: '#eff0f1' };
  },
  titleText(x, y, w, h, title) { T(title, x + w / 2, y + h / 2, C.titleText, F.ui, 400, 'center'); },
  capSize() { return { w: 18, h: 18, gap: 8, pad: 8 }; },
  capBtn(kind, x, y, w, h, st) {
    if (st.hover) disc(x + 9, y + 9, 18, kind === 'close' ? '#da4453' : mix(C.title, C.text, 0.2));
    icon(kind === 'max' ? 'chevUp' : kind === 'min' ? 'chevron' : 'close', x + 9, y + 9, st.hover && kind === 'close' ? '#ffffff' : C.titleText, kind === 'close' ? 11 : 13, false, 1.4);
  },
  menuTop(x, y, w, h, label, st, open) {
    if (open || st.hover) rr(x, y + 2, w, h - 4, 3, mix(C.bar, C.accent, open ? 0.3 : 0.2), C.accent);
    T(label, x + w / 2, y + h / 2, C.text, F.ui, 400, 'center');
  },
  menuHi(x, y, w, h) { rr(x, y, w, h, 3, C.menuSel, C.accent); return C.menuSelText; },
  toolbar(x, y, w, h) { rect(x, y, w, h, C.tool); rect(x, y + h - 1, w, 1, mix(C.tool, C.text, 0.15)); },
  toolBtn(x, y, w, h, o, st) {
    if (st.pressed || o.on) rr(x, y + 2, w, h - 4, 3, mix(C.tool, C.accent, 0.35), C.accent);
    else if (st.hover) rr(x, y + 2, w, h - 4, 3, mix(C.tool, C.accent, 0.18), C.accent);
    toolContent(x, y, w, h, o, o.dis ? C.dis : C.text);
  },
  button(x, y, w, h, label, v, st, o = {}) {
    if (v === 'text') { if (st.hover) rr(x, y, w, h, 4, mix(C.win, C.accent, 0.2), C.accent); btnContent(x, y, w, h, label, o.disabled ? C.dis : C.text, o, 400); return; }
    const def = v === 'filled' && !o.disabled;
    rr(x, y, w, h, 4, o.disabled ? C.win : st.pressed ? mix(C.btn, C.accent, 0.35) : def ? mix(C.btn, C.accent, 0.15) : C.btn, !o.disabled && (st.hover || def) ? C.accent : C.btnLine);
    btnContent(x, y, w, h, label, o.disabled ? C.dis : C.btnText, o, 400);
  },
  checkbox(x, y, on, st, dis) { // ligado: a borda e a marca ficam na cor de destaque
    const s = M.cb;
    rr(x, y, s, s, 3, on ? mix(C.field, C.accent, 0.15) : C.field, on || st.hover ? (dis ? C.dis : C.accent) : C.border);
    if (on) icon('check', x + s / 2, y + s / 2, dis ? C.dis : C.accent, 14, false, 2);
    return s;
  },
  radio(x, y, on, st) {
    const s = M.cb;
    disc(x + s / 2, y + s / 2, s, on ? mix(C.field, C.accent, 0.15) : C.field, on || st.hover ? C.accent : C.border);
    if (on) disc(x + s / 2, y + s / 2, 8, C.accent);
    return s;
  },
  switchSize() { return [36, 18]; },
  switch(x, y, on, st) {
    rr(x, y + 1, 36, 16, FULL, on ? C.accent : C.track);
    disc(on ? x + 27 : x + 9, y + 9, 20, C.btn, st.hover ? C.accent : C.border);
    return 36;
  },
  field(x, y, w, h, text, o, st) {
    rr(x, y, w, h, 4, C.field, o.focus || st.hover ? C.accent : C.fieldLine);
    this.fieldText(x, y, w, h, text, o);
  },
  tabBase(x, y, w, h) { rect(x, y + h - 1, w, 1, C.line); },
  tab(x, y, w, h, label, on, st) {
    if (on) { rr(x, y + 2, w, h - 1, [4, 4, 0, 0], C.view, C.line); rect(x + 1, y + h - 1, w - 2, 1, C.view); rr(x + 1, y + 2, w - 2, 2, [4, 4, 0, 0], C.accent); }
    else if (st.hover) rr(x + 1, y + 4, w - 2, h - 5, [4, 4, 0, 0], mix(C.win, C.accent, 0.15));
    T(label, x + w / 2, y + h / 2 + 1, C.text, F.ui, 400, 'center');
  },
  seg(x, y, w, h, label, on, st, i, n) {
    const r = 4, shape = i === 0 ? [r, 0, 0, r] : i === n - 1 ? [0, r, r, 0] : 0;
    if (on || st.hover) rr(x + 1, y + 1, w - 2, h - 2, shape, on ? mix(C.btn, C.accent, 0.3) : mix(C.btn, C.accent, 0.12));
    if (i) rect(x, y + 1, 1, h - 2, C.btnLine);
    T(label, x + w / 2, y + h / 2, C.text, F.ui, 400, 'center');
  },
  slider(x, y, w, v, st) {
    const vx = Math.round(x + w * v);
    rr(x, y - 3, w, 6, 3, C.track); rr(x, y - 3, vx - x, 6, 3, C.accent);
    disc(vx, y, 20, C.btn, st.hover ? C.accent : C.border);
  },
  progress(x, y, w, v) { rr(x, y - 3, w, 6, 3, C.track); rr(x, y - 3, Math.round(w * v), 6, 3, C.accent); },
  row(x, y, w, h, o, st) {
    if (o.card) rr(x, y, w, h, 4, o.sel ? C.sel : st.hover ? C.hover : C.view, o.sel ? C.sel : st.hover ? C.accent : C.cardLine);
    else if (o.sel) rect(x, y, w, h, C.sel); else if (st.hover) rect(x, y, w, h, C.hover);
    return o.sel ? [C.selText, C.selDim] : [C.text, C.dim];
  },
  sideItem(x, y, w, h, o, st) {
    if (o.vertical) return FLAT.sideItem.call(this, x, y, w, h, o, st);
    if (o.sel) rect(x, y, w, h, C.sideSel); else if (st.hover) rect(x, y, w, h, C.hover);
    const fg = o.sel ? C.sideSelText : C.text;
    icon(o.icon, x + 12 + 8, y + h / 2, o.sel ? fg : C.accent, 16, false, 1.4);
    const lab = fit(o.label, w - 70, F.ui, o.badge ? 700 : 400);
    T(lab, x + 36, y + h / 2, fg, F.ui, o.badge ? 700 : 400);
    if (o.badge) T('(' + o.badge + ')', x + 40 + TW(lab, F.ui, 700), y + h / 2, o.sel ? fg : C.accent, F.ui, 700);
  },
  panel(x, y, w, h, title) {
    if (title) T(fit(title, w - 8, F.ui, 700), x + 2, y + 9, C.text, F.ui, 700);
    const top = title ? 22 : 0;
    rr(x, y + top, w, h - top, 4, C.card, C.cardLine);
    return top + 12;
  },
  header(x, y, w, h, cols) {
    rect(x, y, w, h, C.view);
    cols.forEach(([label, cx], i) => { if (i) rect(cx, y + 3, 1, h - 6, C.line); T(label, cx + 8, y + h / 2, C.text, F.ui); });
    rect(x, y + h - 1, w, 1, C.line);
  },
  chip(x, y, w, h, label, on, st) {
    rr(x, y, w, h, 4, on ? mix(C.btn, C.accent, 0.3) : st.hover ? mix(C.btn, C.accent, 0.12) : C.btn, on || st.hover ? C.accent : C.btnLine);
    btnContent(x, y, w, h, label, C.text, { icon: on ? 'check' : null }, 400);
  },
});

// ---------- base dos Windows antigos (3.11 e 9x desenham com relevo; XP e 7 partem dela) ----------
const CLASSIC = theme(FLAT, {
  noDark: true, hasSwitch: false, menuIcons: false, colorIcons: true, toolLabels: 'below', titleWeight: 700, btnPad: 12, classicCaps: true, panelHead: 20,
  r: { win: 0, btn: 0, field: 0, menu: 0, item: 0, panel: 0, cb: 0 },
  m: { title: 18, bar: 19, tool: 44, btn: 23, field: 21, row: 18, row3: 54, side: 20, cb: 13, header: 18, status: 20, ib: 24, ih: 18, menuV: 3, menuInset: 3, menuLead: 20, sep: 8 },
  font: { family: 'Tahoma, "Microsoft Sans Serif", "MS Sans Serif", Arial, sans-serif', ui: 11, small: 11, title: 13, bold: 700 },
  btnMin: 75,
  pal() {
    return { win: '#c0c0c0', face: '#c0c0c0', view: '#ffffff', side: '#ffffff', text: '#000000', dim: '#000000', dis: '#808080', line: '#808080', border: '#808080',
      hi: '#ffffff', lt: '#dfdfdf', sh: '#808080', dk: '#000000', hover: '#c0c0c0', press: '#c0c0c0', sel: '#000080', selText: '#ffffff', accent: '#000080', onAccent: '#ffffff',
      title: '#000080', title2: '#1084d0', titleText: '#ffffff', bar: '#c0c0c0', tool: '#c0c0c0', menu: '#c0c0c0', menuSel: '#000080', menuSelText: '#ffffff',
      btn: '#c0c0c0', btnText: '#000000', field: '#ffffff', card: '#c0c0c0', status: '#c0c0c0', sideSel: '#000080', sideSelText: '#ffffff' };
  },
  frameBegin(x, y, w, h) { raised(x, y, w, h, false, C.face); return { x: x + 4, y: y + 4, w: w - 8, h: h - 8 }; },
  frameEnd() {},
  titleBar(x, y, w, h, title) {
    rect(x, y, w, h, lgx(x, w, [[0, C.title], [1, C.title2]]));
    this.appIcon(x + 2, y + 1, 16);
    T(title, x + 21, y + h / 2, C.titleText, F.ui, 700);
  },
  appIcon(x, y, s) { rect(x + 1, y + 3, s - 2, s - 6, '#ffffff'); bevel(x + 1, y + 3, s - 2, s - 6, '#808080', '#000000'); icon('envelope', x + s / 2, y + s / 2, '#000080', s - 4, false, 1.4); },
  capSize() { return { w: 16, h: 14, gap: 0, pad: 2, closeGap: 2 }; },
  capBtn(kind, x, y, w, h, st) {
    raised(x, y, w, h, st.pressed, C.face);
    const d = st.pressed ? 1 : 0, cx = x + w / 2 + d, cy = y + h / 2 + d, ink = C.capInk || '#000';
    if (kind === 'min') rect(cx - 4, cy + 2, 6, 2, ink);
    if (kind === 'max') { rect(cx - 5, cy - 4, 9, 2, ink); bevel(cx - 5, cy - 4, 9, 8, ink, ink); }
    if (kind === 'close') icon('close', cx - 0.5, cy, ink, 11, false, 1.8);
  },
  menuBar(x, y, w, h) { rect(x, y, w, h, C.face); },
  menuTop(x, y, w, h, label, st, open) { // como no 98: relevo fino no hover, afundado aberto
    if (open) thin(x, y + 1, w, h - 2, true); else if (st.hover) thin(x, y + 1, w, h - 2, false);
    T(label, x + w / 2 + (open ? 1 : 0), y + h / 2 + (open ? 1 : 0), C.text, F.ui, 400, 'center');
  },
  menuBox(x, y, w, h) { raised(x, y, w, h, false, C.menu); },
  menuHi(x, y, w, h) { rect(x, y, w, h, C.menuSel); return C.menuSelText; },
  menuSep(x, y, w) { rect(x, y, w, 1, C.sh); rect(x, y + 1, w, 1, C.hi); },
  toolbar(x, y, w, h) { rect(x, y, w, h, C.tool); rect(x, y, w, 1, C.hi); rect(x, y + h - 2, w, 1, C.sh); rect(x, y + h - 1, w, 1, C.hi); },
  toolBtn(x, y, w, h, o, st) {
    if (o.on) { rect(x, y, w, h, '#e0e0e0'); thin(x, y, w, h, true); } else if (st.pressed) thin(x, y, w, h, true); else if (st.hover) thin(x, y, w, h, false);
    toolContent(x, y, w, h, o, o.dis ? C.dis : C.text, st.pressed || o.on ? 1 : 0);
  },
  btnW(label, o = {}) { return label ? Math.max(this.btnMin, Math.round(TW(label, F.ui) + (o.icon ? 22 : 0) + 2 * this.btnPad)) : M.btn; },
  button(x, y, w, h, label, v, st, o = {}) {
    if (v === 'text') { this.toolBtn(x, y, w, h, { icon: o.icon, label: null }, st); if (label) btnContent(x, y, w, h, label, o.disabled ? C.dis : C.text, o, 400); return; }
    if (v === 'filled' && !o.disabled) { bevel(x, y, w, h, C.dk, C.dk); raised(x + 1, y + 1, w - 2, h - 2, st.pressed, C.face); }
    else raised(x, y, w, h, st.pressed, C.face);
    const d = st.pressed ? 1 : 0;
    if (o.disabled) { btnContent(x, y, w, h, label, C.hi, o, 400, 1); btnContent(x, y, w, h, label, C.sh, o, 400); }
    else btnContent(x, y, w, h, label, C.text, o, 400, d);
  },
  checkbox(x, y, on, st, dis) {
    const s = M.cb;
    sunken(x, y, s, s, st.pressed || dis ? C.face : C.field);
    if (on) icon('check', x + s / 2, y + s / 2, dis ? C.sh : '#000', 11, false, 2);
    return s;
  },
  radio(x, y, on, st) {
    const s = 12, cx = x + 6, cy = y + 6;
    disc(cx, cy, 12, st.pressed ? C.face : C.field);
    const arc = (r, a0, a1, c) => { g.beginPath(); g.arc(cx, cy, r, a0, a1); g.strokeStyle = c; g.lineWidth = 1; g.stroke(); };
    arc(5.5, Math.PI * 0.75, Math.PI * 1.75, C.sh); arc(5.5, Math.PI * 1.75, Math.PI * 2.75, C.hi);
    arc(4.5, Math.PI * 0.75, Math.PI * 1.75, C.dk); arc(4.5, Math.PI * 1.75, Math.PI * 2.75, C.lt);
    if (on) disc(cx, cy, 4, '#000');
    return s;
  },
  field(x, y, w, h, text, o) { sunken(x, y, w, h, C.field); this.fieldText(x + 1, y, w - 2, h, text, o); },
  select(x, y, w, h, text, st, open) {
    sunken(x, y, w, h, C.field);
    T(fit(text, w - 26), x + 5, y + h / 2, C.text);
    const bx = x + w - 18, by = y + 2;
    raised(bx, by, 16, h - 4, open, C.face);
    g.fillStyle = '#000'; g.beginPath(); g.moveTo(bx + 4, by + 7); g.lineTo(bx + 11, by + 7); g.lineTo(bx + 7.5, by + 10.5); g.fill();
  },
  tabBase(x, y, w, h) { rect(x, y + h - 1, w, 1, C.hi); },
  tab(x, y, w, h, label, on, st) {
    const t = on ? y : y + 2, bh = on ? h + 1 : h - 2;
    rect(x, t, w, bh, C.face);
    rect(x + 2, t, w - 4, 1, C.hi); rect(x, t + 2, 1, bh - 2, C.hi); rect(x + 1, t + 1, 1, 1, C.hi);
    rect(x + w - 1, t + 2, 1, bh - 2, C.dk); rect(x + w - 2, t + 1, 1, 1, C.dk); rect(x + w - 2, t + 2, 1, bh - 2, C.sh);
    T(label, x + w / 2, t + (h - 2) / 2 + 1, C.text, F.ui, 400, 'center');
  },
  segTrack() {},
  seg(x, y, w, h, label, on, st) {
    if (on) { rect(x, y, w, h, '#e0e0e0'); raised(x, y, w, h, true); } else raised(x, y, w, h, st.pressed, C.face);
    T(label, x + w / 2 + (on ? 1 : 0), y + h / 2 + (on ? 1 : 0), C.text, F.ui, 400, 'center');
  },
  slider(x, y, w, v, st) {
    sunken(x, y - 2, w, 4, C.field);
    const vx = Math.round(x + w * v);
    raised(vx - 5, y - 10, 11, 20, false, C.face);
  },
  progress(x, y, w, v) {
    sunken(x, y - 8, w, 16, C.face);
    for (let bx = x + 3; bx + 8 <= x + 3 + (w - 6) * v; bx += 10) rect(bx, y - 5, 8, 10, C.sel);
  },
  row(x, y, w, h, o, st) {
    if (o.sel) rect(x, y, w, h, C.sel); else if (o.card) { rect(x, y, w, h, C.view); thin(x, y, w, h, false); }
    return o.sel ? [C.selText, C.selText] : [C.text, C.dim];
  },
  sideItem(x, y, w, h, o, st) { // árvore: ícone, e a seleção pinta só o rótulo
    if (o.vertical) return FLAT.sideItem.call(this, x, y, w, h, o, st);
    icon(o.icon, x + 12, y + h / 2, tint(o.icon, C.text), 14, false, 1.3);
    const lab = o.label + (o.badge ? ' (' + o.badge + ')' : ''), wt = o.badge ? 700 : 400, tw = TW(lab, F.ui, wt);
    if (o.sel) rect(x + 23, y + 1, tw + 6, h - 2, C.sideSel);
    T(lab, x + 26, y + h / 2, o.sel ? C.sideSelText : C.text, F.ui, wt);
  },
  panel(x, y, w, h, title) { // caixa de grupo gravada, com o título sobre a linha
    etched(x, y + 6, w, h - 6);
    if (title) { const t = fit(title, w - 20), tw = TW(t); rect(x + 7, y, tw + 6, 13, C.win); T(t, x + 10, y + 6, C.text); }
    return 20;
  },
  pane(x, y, w, h, bg) { sunken(x, y, w, h, bg || C.view); return { x: x + 2, y: y + 2, w: w - 4, h: h - 4 }; },
  header(x, y, w, h, cols) {
    cols.forEach(([label, cx], i) => { const nx = i + 1 < cols.length ? cols[i + 1][1] : x + w; raised(cx, y, nx - cx, h, false, C.face); T(fit(label, nx - cx - 10), cx + 5, y + h / 2, C.text); });
  },
  status(x, y, w, h, text) { rect(x, y, w, h, C.face); thin(x + 2, y + 2, w - 4, h - 3, true); T(text, x + 6, y + h / 2 + 1, C.text); },
  vsep(x, y, h) { rect(x, y, 1, h, C.sh); rect(x + 1, y, 1, h, C.hi); },
  chip(x, y, w, h, label, on, st) { this.seg(x, y, w, h, label, on, st); },
  chipW(label) { return Math.round(TW(label) + 24); },
  dialogBox(x, y, w, h) { raised(x, y, w, h, false, C.face); },
});

THEMES.w9x = theme(CLASSIC, { label: 'Windows 9x' });

THEMES.w311 = theme(CLASSIC, {
  label: 'Windows 3.11', toolLabels: 'none',
  m: { title: 20, bar: 20, tool: 30, btn: 24, field: 22, ib: 24 },
  font: { family: '"Microsoft Sans Serif", "MS Sans Serif", Arial, sans-serif', ui: 12, small: 11 },
  pal() {
    return Object.assign(CLASSIC.pal(), { win: '#ffffff', title: '#000080', title2: '#000080', menu: '#ffffff', bar: '#ffffff', card: '#ffffff', sideSel: '#000080' });
  },
  frameBegin(x, y, w, h) { // borda larga com entalhes nos cantos
    rect(x, y, w, h, C.face); bevel(x, y, w, h, '#000', '#000'); bevel(x + 3, y + 3, w - 6, h - 6, '#000', '#000');
    for (const [ax, ay, aw, ah] of [[x + 23, y, 1, 4], [x + w - 24, y, 1, 4], [x + 23, y + h - 4, 1, 4], [x + w - 24, y + h - 4, 1, 4], [x, y + 23, 4, 1], [x + w - 4, y + 23, 4, 1], [x, y + h - 24, 4, 1], [x + w - 4, y + h - 24, 4, 1]]) rect(ax, ay, aw, ah, '#000');
    rect(x + 4, y + 4, w - 8, h - 8, C.win);
    return { x: x + 4, y: y + 4, w: w - 8, h: h - 8 };
  },
  titleBar(x, y, w, h, title) { rect(x, y, w, h, C.title); rect(x, y + h - 1, w, 1, '#000'); T(title, x + w / 2, y + h / 2, C.titleText, F.ui, 700, 'center'); },
  capSize(h) { return { w: h, h: h - 1, gap: 0, pad: 0 }; },
  capBtn(kind, x, y, w, h, st) {
    if (kind === 'sys') { rect(x, y, w, h, C.face); rect(x + w - 1, y, 1, h, '#000'); rect(x + 4, y + h / 2 - 2, w - 9, 3, '#fff'); bevel(x + 4, y + h / 2 - 2, w - 9, 4, '#000', '#000'); rect(x + 5, y + h / 2 + 2, w - 9, 1, C.sh); return; }
    rect(x, y, 1, h, '#000'); raised(x + 1, y, w - 1, h, st.pressed, C.face);
    const cx = x + w / 2 + 0.5, cy = y + h / 2;
    g.fillStyle = '#000'; g.beginPath();
    if (kind === 'min') { g.moveTo(cx - 4, cy - 2); g.lineTo(cx + 4, cy - 2); g.lineTo(cx, cy + 2); }
    else { g.moveTo(cx - 4, cy + 2); g.lineTo(cx + 4, cy + 2); g.lineTo(cx, cy - 2); }
    g.fill();
  },
  menuBar(x, y, w, h) { rect(x, y, w, h, C.bar); rect(x, y + h - 1, w, 1, '#000'); },
  menuTop(x, y, w, h, label, st, open) {
    if (open) rect(x, y, w, h - 1, C.menuSel);
    T(label, x + w / 2, y + h / 2, open ? C.menuSelText : C.text, F.ui, 700, 'center');
  },
  menuBox(x, y, w, h) { rect(x + 2, y + 2, w, h, '#000'); rect(x, y, w, h, C.menu); bevel(x, y, w, h, '#000', '#000'); },
  menuSep(x, y, w) { rect(x, y, w, 1, '#000'); },
  toolbar(x, y, w, h) { rect(x, y, w, h, C.face); rect(x, y + h - 1, w, 1, '#000'); },
  toolBtn(x, y, w, h, o, st) { // no 3.11 os botões da barra são sempre em relevo
    rect(x, y, w, h, '#000'); raised(x + 1, y + 1, w - 2, h - 2, st.pressed || o.on, C.face);
    toolContent(x, y, w, h, o, o.dis ? C.dis : C.text, st.pressed || o.on ? 1 : 0);
  },
  button(x, y, w, h, label, v, st, o = {}) { // borda preta de cantos cortados, relevo de 2 px por dentro
    if (v === 'text') { CLASSIC.button.call(this, x, y, w, h, label, v, st, o); return; }
    const b = v === 'filled' && !o.disabled ? 2 : 1;
    rect(x + 1, y, w - 2, h, '#000'); rect(x, y + 1, w, h - 2, '#000');
    const ix = x + b, iy = y + b, iw = w - 2 * b, ih = h - 2 * b;
    rect(ix, iy, iw, ih, C.face);
    if (st.pressed) { rect(ix, iy, iw, 1, C.sh); rect(ix, iy, 1, ih, C.sh); }
    else { rect(ix, iy, iw - 1, 2, C.hi); rect(ix, iy, 2, ih - 1, C.hi); rect(ix, iy + ih - 2, iw, 2, C.sh); rect(ix + iw - 2, iy, 2, ih, C.sh); }
    btnContent(x, y, w, h, label, o.disabled ? C.sh : C.text, o, 700, st.pressed ? 1 : 0);
  },
  btnW(label, o = {}) { return label ? Math.max(this.btnMin, Math.round(TW(label, F.ui, 700) + (o.icon ? 22 : 0) + 2 * this.btnPad)) : M.btn; },
  checkbox(x, y, on, st, dis) {
    const s = 12;
    rect(x, y, s, s, st.pressed ? C.face : C.field); bevel(x, y, s, s, '#000', '#000');
    if (on) { g.strokeStyle = dis ? C.sh : '#000'; g.lineWidth = 1; g.beginPath(); g.moveTo(x + 1, y + 1); g.lineTo(x + s - 1, y + s - 1); g.moveTo(x + s - 1, y + 1); g.lineTo(x + 1, y + s - 1); g.stroke(); }
    return s;
  },
  radio(x, y, on, st) { disc(x + 6, y + 6, 12, st.pressed ? C.face : C.field, '#000'); if (on) disc(x + 6, y + 6, 6, '#000'); return 12; },
  field(x, y, w, h, text, o) { rect(x, y, w, h, C.field); bevel(x, y, w, h, '#000', '#000'); this.fieldText(x, y, w, h, text, o); },
  select(x, y, w, h, text, st, open) {
    this.field(x, y, w - h, h, text, {});
    const bx = x + w - h + 2;
    rect(bx, y, h - 2, h, '#000'); raised(bx + 1, y + 1, h - 4, h - 2, open, C.face);
    g.fillStyle = '#000'; g.beginPath(); g.moveTo(bx + 5, y + 8); g.lineTo(bx + h - 8, y + 8); g.lineTo(bx + (h - 2) / 2, y + 12); g.fill(); rect(bx + 5, y + 14, h - 12, 2, '#000');
  },
  row(x, y, w, h, o) {
    if (o.card) { rect(x, y, w, h, o.sel ? C.sel : C.view); bevel(x, y, w, h, '#000', '#000'); } // o fundo já é branco: a borda preta separa
    else if (o.sel) rect(x, y, w, h, C.sel);
    return o.sel ? [C.selText, C.selText] : [C.text, C.text];
  },
  panel(x, y, w, h, title) {
    bevel(x, y + 6, w, h - 6, '#000', '#000');
    if (title) { const t = fit(title, w - 20), tw = TW(t); rect(x + 7, y, tw + 6, 13, C.win); T(t, x + 10, y + 6, C.text); }
    return 20;
  },
  pane(x, y, w, h, bg) { rect(x, y, w, h, bg || C.view); bevel(x, y, w, h, '#000', '#000'); return { x: x + 1, y: y + 1, w: w - 2, h: h - 2 }; },
  status(x, y, w, h, text) { rect(x, y, w, h, C.face); rect(x, y, w, 1, '#000'); T(text, x + 6, y + h / 2 + 1, C.text); },
  dialogBox(x, y, w, h) { rect(x, y, w, h, C.win); bevel(x, y, w, h, '#000', '#000'); bevel(x + 3, y + 3, w - 6, h - 6, '#000', '#000'); },
});

THEMES.xp = theme(CLASSIC, {
  label: 'Windows XP', menuIcons: false,
  m: { title: 30, bar: 22, tool: 48, btn: 23, field: 21, row: 19, side: 22, cb: 13, header: 22, status: 22, ih: 20 },
  font: { family: 'Tahoma, "Segoe UI", Arial, sans-serif', ui: 11, small: 11 },
  pal() {
    return Object.assign(CLASSIC.pal(), { win: '#ece9d8', face: '#ece9d8', hi: '#ffffff', lt: '#f1efe2', sh: '#aca899', dk: '#716f64', line: '#aca899', dis: '#aca899',
      sel: '#316ac5', accent: '#316ac5', bar: '#ece9d8', tool: '#ece9d8', menu: '#ffffff', menuLine: '#aca899', menuSel: '#316ac5', btn: '#ece9d8', card: '#ece9d8', status: '#ece9d8', sideSel: '#316ac5' });
  },
  frameBegin(x, y, w, h) {
    rr(x, y, w, h, [8, 8, 0, 0], '#0831d9');
    rr(x + 1, y + 1, w - 2, h - 2, [7, 7, 0, 0], lgx(x, w, [[0, '#166aee'], [0.5, '#0055ea'], [1, '#0a46cf']]));
    rect(x + 4, y + 30, w - 8, h - 34, C.win);
    g.save(); g.beginPath(); g.roundRect(x, y, w, h, [8, 8, 0, 0]); g.clip();
    return { x: x + 4, y, w: w - 8, h: h - 4 };
  },
  frameEnd() { g.restore(); },
  titleBar(x, y, w, h, title) {
    rect(x - 4, y, w + 8, h, lg(y, h, [[0, '#3d95ff'], [0.08, '#0a66e8'], [0.4, '#0058e6'], [0.88, '#0050d8'], [1, '#003bb5']]));
    this.appIcon(x + 3, y + 7, 16);
    T(title, x + 26, y + h / 2 + 1, '#0a1e6e', 13, 700); T(title, x + 25, y + h / 2, '#ffffff', 13, 700);
  },
  capSize() { return { w: 21, h: 21, gap: 2, pad: 3 }; },
  capBtn(kind, x, y, w, h, st) {
    const red = kind === 'close', top = red ? (st.hover ? '#f39b7d' : '#e8805f') : st.hover ? '#6fa6ff' : '#3d88f8', bot = red ? (st.hover ? '#d55b3a' : '#c23d1b') : st.hover ? '#2b6ee8' : '#1356d8';
    rr(x, y, w, h, 3, lg(y, h, [[0, top], [1, st.pressed ? top : bot]]), '#ffffff');
    const cx = x + w / 2, cy = y + h / 2;
    if (kind === 'min') rect(cx - 5, cy + 3, 7, 3, '#fff');
    if (kind === 'max') { bevel(cx - 5, cy - 5, 11, 11, '#fff', '#fff'); rect(cx - 5, cy - 5, 11, 3, '#fff'); }
    if (kind === 'close') icon('close', cx, cy, '#fff', 13, false, 2.4);
  },
  appIcon(x, y, s) { rr(x + 1, y + 3, s - 2, s - 6, 2, '#ffffff', '#7f9db9'); icon('envelope', x + s / 2, y + s / 2, '#2b6cb0', s - 4, false, 1.4); },
  menuTop(x, y, w, h, label, st, open) {
    if (open || st.hover) rect(x, y + 1, w, h - 2, C.menuSel);
    T(label, x + w / 2, y + h / 2, open || st.hover ? '#ffffff' : C.text, F.ui, 400, 'center');
  },
  menuBox(x, y, w, h) { shadow(x, y, w, h, 0, 6, 2, 0.25); rect(x, y, w, h, C.menu); bevel(x, y, w, h, C.menuLine, C.menuLine); },
  menuSep(x, y, w) { rect(x, y, w, 1, C.menuLine); },
  toolbar(x, y, w, h) { rect(x, y, w, h, lg(y, h, [[0, '#fbfbf9'], [1, '#e6e3d2']])); rect(x, y + h - 1, w, 1, '#c5c2b2'); },
  toolBtn(x, y, w, h, o, st) {
    if (st.pressed || o.on) rr(x, y, w, h, 3, lg(y, h, [[0, '#e1dfd5'], [1, '#f0efe9']]), '#9d9d92');
    else if (st.hover) rr(x, y, w, h, 3, lg(y, h, [[0, '#ffffff'], [1, '#ebeae4']]), '#cecec3');
    toolContent(x, y, w, h, o, o.dis ? C.dis : C.text);
  },
  button(x, y, w, h, label, v, st, o = {}) {
    if (v === 'text') { CLASSIC.button.call(this, x, y, w, h, label, v, st, o); return; }
    const dis = o.disabled;
    rr(x, y, w, h, 3, dis ? '#f5f4ea' : st.pressed ? lg(y, h, [[0, '#e3e3db'], [1, '#e5e4de']]) : lg(y, h, [[0, '#ffffff'], [0.85, '#ecebe6'], [1, '#d6d0c5']]), dis ? '#c9c7ba' : '#003c74');
    if (!dis && !st.pressed && (st.hover || v === 'filled')) rr(x + 1, y + 1, w - 2, h - 2, 2, null, st.hover ? '#f8b330' : '#7fa8ea', 2);
    btnContent(x, y, w, h, label, dis ? C.dis : C.text, o, 400);
  },
  checkbox(x, y, on, st, dis) {
    const s = 13;
    rr(x, y, s, s, 0, dis ? '#f5f4ea' : lg(y, s, [[0, st.hover ? '#fff0cf' : '#dcdcd7'], [1, '#ffffff']]), dis ? '#cac8bb' : '#1c5180');
    if (on) icon('check', x + s / 2, y + s / 2, dis ? '#cac8bb' : '#21a121', 10, false, 2.2);
    return s;
  },
  radio(x, y, on, st) {
    disc(x + 6.5, y + 6.5, 13, lg(y, 13, [[0, st.hover ? '#fff0cf' : '#dcdcd7'], [1, '#ffffff']]), '#1c5180');
    if (on) disc(x + 6.5, y + 6.5, 5, lg(y + 4, 5, [[0, '#5ed65a'], [1, '#1d9c1d']]));
    return 13;
  },
  field(x, y, w, h, text, o) { rect(x, y, w, h, C.field); bevel(x, y, w, h, '#7f9db9', '#7f9db9'); this.fieldText(x, y, w, h, text, o); },
  select(x, y, w, h, text, st, open) {
    this.field(x, y, w, h, text, {});
    const bx = x + w - 18, by = y + 2;
    rr(bx, by, 16, h - 4, 2, lg(by, h - 4, open ? [[0, '#a9c0f5'], [1, '#c6d6fb']] : [[0, '#c6d6fb'], [1, '#a9c0f5']]), '#b6c8f4');
    icon('chevron', bx + 8, y + h / 2, '#4d6185', 10, false, 2);
  },
  tabBase(x, y, w, h) { rect(x, y + h - 1, w, 1, '#919b9c'); },
  tab(x, y, w, h, label, on, st) {
    const t = on ? y : y + 2;
    rr(x, t, w, h - (t - y) + (on ? 1 : 0), [3, 3, 0, 0], on ? '#fcfcfe' : lg(t, h, [[0, '#ffffff'], [1, '#ecebe5']]), '#919b9c');
    if (on || st.hover) rr(x, t, w, 3, [3, 3, 0, 0], on ? '#e68b2c' : '#ffc83c');
    T(label, x + w / 2, t + (h - (t - y)) / 2 + 1, C.text, F.ui, 400, 'center');
  },
  seg(x, y, w, h, label, on, st) {
    rr(x, y, w, h, 3, on ? lg(y, h, [[0, '#e3e3db'], [1, '#eeede8']]) : lg(y, h, [[0, '#ffffff'], [1, '#ecebe6']]), on ? '#003c74' : '#9d9d92');
    T(label, x + w / 2, y + h / 2, C.text, F.ui, 400, 'center');
  },
  slider(x, y, w, v, st) {
    rect(x, y - 2, w, 1, '#9d9c99'); rect(x, y - 1, w, 2, '#f3f3f3'); rect(x, y + 1, w, 1, '#ffffff');
    const vx = Math.round(x + w * v);
    rr(vx - 5, y - 10, 11, 20, 2, lg(y - 10, 20, [[0, '#ffffff'], [1, '#e4e3dc']]), st.hover ? '#e2a540' : '#7a9eb2');
    rect(vx - 4, y + 7, 9, 2, '#21a121');
  },
  progress(x, y, w, v) {
    rr(x, y - 8, w, 16, 3, '#ffffff', '#686868');
    for (let bx = x + 3; bx + 6 <= x + 3 + (w - 6) * v; bx += 8) rect(bx, y - 5, 6, 10, lg(y - 5, 10, [[0, '#9ae89a'], [0.5, '#2fbd2f'], [1, '#1d9c1d']]));
  },
  row(x, y, w, h, o) {
    if (o.card) { rect(x, y, w, h, o.sel ? C.sel : C.view); bevel(x, y, w, h, '#7f9db9', '#7f9db9'); }
    else if (o.sel) rect(x, y, w, h, C.sel);
    return o.sel ? ['#ffffff', '#ffffff'] : [C.text, '#444444'];
  },
  panel(x, y, w, h, title) {
    rr(x, y + 6, w, h - 6, 3, null, '#d0d0bf');
    if (title) { const t = fit(title, w - 20), tw = TW(t); rect(x + 7, y, tw + 6, 13, C.win); T(t, x + 10, y + 6, '#0046d5'); }
    return 20;
  },
  pane(x, y, w, h, bg) { rect(x, y, w, h, bg || C.view); bevel(x, y, w, h, '#7f9db9', '#7f9db9'); return { x: x + 1, y: y + 1, w: w - 2, h: h - 2 }; },
  header(x, y, w, h, cols) {
    rect(x, y, w, h, lg(y, h, [[0, '#ffffff'], [1, '#ebeadb']])); rect(x, y + h - 3, w, 3, '#e2decd');
    cols.forEach(([label, cx], i) => { if (i) { rect(cx, y + 4, 1, h - 9, '#c7c5b2'); rect(cx + 1, y + 4, 1, h - 9, '#ffffff'); } T(label, cx + 6, y + h / 2 - 1, C.text); });
  },
  status(x, y, w, h, text) { rect(x, y, w, h, C.face); rect(x, y, w, 1, '#ffffff'); T(text, x + 6, y + h / 2 + 1, C.text); },
  dialogBox(x, y, w, h) { rect(x, y, w, h, C.win); bevel(x, y, w, h, '#0831d9', '#0831d9'); },
});

THEMES.w7 = theme(CLASSIC, {
  label: 'Windows 7', toolLabels: 'right', menuIcons: true,
  m: { title: 30, bar: 22, tool: 34, btn: 23, field: 23, row: 20, side: 22, cb: 13, header: 24, status: 22, ih: 22, menuLead: 32 },
  font: { family: '"Segoe UI", Tahoma, Arial, sans-serif', ui: 12, small: 11 },
  pal() {
    return Object.assign(CLASSIC.pal(), { win: '#f0f0f0', face: '#f0f0f0', hi: '#ffffff', lt: '#f0f0f0', sh: '#a0a0a0', dk: '#696969', line: '#d5d5d5', dis: '#8d8d8d',
      dim: '#5a5a5a', sel: '#cce8ff', selText: '#000000', accent: '#3399ff', bar: '#f0f0f0', tool: '#f0f0f0', menu: '#f0f0f0', menuLine: '#979797', menuSel: '#e2eefb', menuSelText: '#000000',
      btn: '#f0f0f0', card: '#f0f0f0', status: '#f0f0f0', sideSel: '#cce8ff', sideSelText: '#000000' });
  },
  frameBegin(x, y, w, h) { // vidro: aproximado por um degradê opaco
    shadow(x, y, w, h, 6, 20, 6, 0.4);
    rr(x, y, w, h, [7, 7, 2, 2], lg(y, h, [[0, '#c6d9ef'], [0.06, '#b5cce8'], [1, '#a9c3e2']]), '#3e5574');
    rr(x + 1, y + 1, w - 2, h - 2, [6, 6, 1, 1], null, 'rgba(255,255,255,0.55)');
    rect(x + 8, y + 30, w - 16, h - 38, C.win); bevel(x + 7, y + 29, w - 14, h - 36, '#8ea4c1', '#d9e4f1');
    return { x: x + 8, y, w: w - 16, h: h - 8 };
  },
  frameEnd() {},
  titleBar(x, y, w, h, title) {
    this.appIcon(x, y + 7, 16);
    g.save(); g.shadowColor = 'rgba(255,255,255,0.95)'; g.shadowBlur = 8; T(title, x + 24, y + h / 2, '#000000', 12); g.restore();
  },
  appIcon(x, y, s) { rr(x + 1, y + 3, s - 2, s - 6, 2, lg(y, s, [[0, '#ffffff'], [1, '#dfe9f5']]), '#5a7fae'); icon('envelope', x + s / 2, y + s / 2, '#2b5fa3', s - 4, false, 1.4); },
  capSize() { return { w: 26, h: 19, gap: 0, pad: 0, closeW: 43, dy: -5 }; },
  capBtn(kind, x, y, w, h, st) {
    const red = kind === 'close';
    const top = red ? (st.hover ? '#f3b2a3' : '#e9a99a') : st.hover ? '#e5f2fb' : '#dbe6f3', bot = red ? (st.hover ? '#d7412a' : '#c4452f') : st.hover ? '#8ec8ea' : '#b2c6e0';
    rr(x, y - 1, w, h + 1, kind === 'min' ? [0, 0, 0, 4] : red ? [0, 0, 4, 0] : 0, lg(y, h, [[0, top], [0.5, mix(top, bot, 0.5)], [0.5, bot], [1, mix(bot, top, 0.3)]]), '#3e5574');
    const cx = x + w / 2, cy = y + h / 2, ink = red ? '#ffffff' : '#2b3c56';
    if (kind === 'min') rect(cx - 4, cy + 2, 8, 2, ink);
    if (kind === 'max') { bevel(cx - 5, cy - 4, 10, 8, ink, ink); rect(cx - 5, cy - 4, 10, 2, ink); }
    if (kind === 'close') icon('close', cx, cy, ink, 11, false, 2);
  },
  menuBar(x, y, w, h) { rect(x, y, w, h, lg(y, h, [[0, '#ffffff'], [1, '#e5ecf5']])); },
  menuTop(x, y, w, h, label, st, open) {
    if (open) rr(x, y + 1, w, h - 2, 3, lg(y, h, [[0, '#e3ebf4'], [1, '#cfdbe8']]), '#7a8ca5');
    else if (st.hover) rr(x, y + 1, w, h - 2, 3, lg(y, h, [[0, '#fdfeff'], [1, '#e2ecf8']]), '#a8c8eb');
    T(label, x + w / 2, y + h / 2, C.text, F.ui, 400, 'center');
  },
  menuBox(x, y, w, h) { shadow(x, y, w, h, 0, 8, 3, 0.3); rect(x, y, w, h, C.menu); bevel(x, y, w, h, C.menuLine, C.menuLine); rect(x + 27, y + 2, 1, h - 4, '#e2e3e3'); rect(x + 28, y + 2, 1, h - 4, '#ffffff'); },
  menuHi(x, y, w, h) { rr(x, y, w, h, 3, lg(y, h, [[0, '#f2f7fd'], [1, '#dde9f8']]), '#aecff7'); return '#000000'; },
  menuSep(x, y, w) { rect(x + 28, y, w - 28, 1, '#e0e0e0'); rect(x + 28, y + 1, w - 28, 1, '#ffffff'); },
  toolbar(x, y, w, h) { rect(x, y, w, h, lg(y, h, [[0, '#f5faff'], [0.5, '#e6eef9'], [0.5, '#dce6f4'], [1, '#dde9f7']])); rect(x, y + h - 1, w, 1, '#a0afc3'); },
  toolBtn(x, y, w, h, o, st) {
    const by = y + 4, bh = h - 8;
    if (st.pressed || o.on) rr(x, by, w, bh, 3, lg(by, bh, [[0, '#c9daef'], [1, '#e1ebf7']]), '#7a8fae');
    else if (st.hover) rr(x, by, w, bh, 3, lg(by, bh, [[0, '#fafcfe'], [0.5, '#e8f1fb'], [0.5, '#dbe8f7'], [1, '#e2edfa']]), '#a2b9d8');
    toolContent(x, y, w, h, o, o.dis ? C.dis : '#1e395b');
  },
  button(x, y, w, h, label, v, st, o = {}) {
    if (v === 'text') { CLASSIC.button.call(this, x, y, w, h, label, v, st, o); return; }
    const dis = o.disabled;
    const stops = dis ? [[0, '#f4f4f4'], [1, '#f4f4f4']] : st.pressed ? [[0, '#e5f4fc'], [0.5, '#c4e5f6'], [0.5, '#98d1ef'], [1, '#68b3db']]
      : st.hover ? [[0, '#eaf6fd'], [0.5, '#d9f0fc'], [0.5, '#bee6fd'], [1, '#a7d9f5']] : [[0, '#f2f2f2'], [0.5, '#ebebeb'], [0.5, '#dddddd'], [1, '#cfcfcf']];
    rr(x, y, w, h, 3, lg(y, h, stops), dis ? '#adb2b5' : st.pressed ? '#2c628b' : st.hover ? '#3c7fb1' : v === 'filled' ? '#3399ff' : '#707070');
    if (!dis) rr(x + 1, y + 1, w - 2, h - 2, 2, null, v === 'filled' && !st.hover ? 'rgba(51,153,255,0.45)' : 'rgba(255,255,255,0.75)');
    btnContent(x, y, w, h, label, dis ? C.dis : C.text, o, 400);
  },
  checkbox(x, y, on, st, dis) {
    const s = 13;
    rect(x, y, s, s, dis ? '#f4f4f4' : '#f6f6f6'); bevel(x, y, s, s, dis ? '#c5c5c5' : st.hover ? '#3c7fb1' : '#8e8f8f', dis ? '#c5c5c5' : st.hover ? '#3c7fb1' : '#8e8f8f');
    rect(x + 2, y + 2, s - 4, s - 4, lg(y + 2, s - 4, st.hover ? [[0, '#b1dffd'], [1, '#e9f7fe']] : [[0, '#cbcfd5'], [1, '#f6f6f6']]));
    if (on) icon('check', x + s / 2, y + s / 2, dis ? '#a0a0a0' : '#4d6185', 10, false, 2.2);
    return s;
  },
  radio(x, y, on, st) {
    disc(x + 6.5, y + 6.5, 13, '#f6f6f6', st.hover ? '#3c7fb1' : '#8e8f8f');
    disc(x + 6.5, y + 6.5, 9, lg(y + 2, 9, [[0, '#cbcfd5'], [1, '#f6f6f6']]));
    if (on) disc(x + 6.5, y + 6.5, 5, lg(y + 4, 5, [[0, '#8ed1f6'], [1, '#1d5b8f']]));
    return 13;
  },
  field(x, y, w, h, text, o) { rect(x, y, w, h, C.field); bevel(x, y, w, h, o.focus ? '#3d7bad' : '#abadb3', o.focus ? '#a4c9e3' : '#e3e9ef'); this.fieldText(x, y, w, h, text, o); },
  select(x, y, w, h, text, st, open) {
    this.button(x, y, w, h, '', 'outlined', st);
    T(fit(text, w - 26), x + 6, y + h / 2, C.text);
    g.fillStyle = '#000'; g.beginPath(); g.moveTo(x + w - 13, y + h / 2 - 1); g.lineTo(x + w - 6, y + h / 2 - 1); g.lineTo(x + w - 9.5, y + h / 2 + 2.5); g.fill();
  },
  tabBase(x, y, w, h) { rect(x, y + h - 1, w, 1, '#898c95'); },
  tab(x, y, w, h, label, on, st) {
    const t = on ? y : y + 2;
    rr(x, t, w, h - (t - y) + (on ? 1 : 0), [3, 3, 0, 0], on ? '#ffffff' : lg(t, h, st.hover ? [[0, '#eaf6fd'], [1, '#a7d9f5']] : [[0, '#f2f2f2'], [1, '#dbdbdb']]), '#898c95');
    T(label, x + w / 2, t + (h - (t - y)) / 2 + 1, C.text, F.ui, 400, 'center');
  },
  seg(x, y, w, h, label, on, st, i, n) { this.button(x, y, w, h, label, 'outlined', on ? { pressed: true } : st); },
  slider(x, y, w, v, st) {
    rect(x, y - 2, w, 4, '#e7eaea'); bevel(x, y - 2, w, 4, '#b0b0b0', '#e7eaea');
    const vx = Math.round(x + w * v);
    rr(vx - 5, y - 10, 11, 20, 2, lg(y - 10, 20, st.hover ? [[0, '#eaf6fd'], [1, '#a7d9f5']] : [[0, '#f2f2f2'], [1, '#cfcfcf']]), st.hover ? '#3c7fb1' : '#707070');
  },
  progress(x, y, w, v) {
    rr(x, y - 8, w, 16, 2, lg(y - 8, 16, [[0, '#f3f3f3'], [1, '#e2e2e2']]), '#bcbcbc');
    rr(x + 1, y - 7, Math.round((w - 2) * v), 14, 1, lg(y - 7, 14, [[0, '#a6f2a1'], [0.45, '#37d33a'], [0.55, '#06b025'], [1, '#1dc23e']]));
  },
  row(x, y, w, h, o, st) {
    if (o.card && !o.sel) rr(x, y, w, h, 3, st.hover ? lg(y, h, [[0, '#fafbfd'], [1, '#ebf3fd']]) : C.view, st.hover ? '#b8d6fb' : '#c5ccd4');
    else if (o.sel) rr(x, y, w, h, 3, lg(y, h, [[0, '#dcebfc'], [1, '#c1dbfc']]), '#7da2ce');
    else if (st.hover) rr(x, y, w, h, 3, lg(y, h, [[0, '#fafbfd'], [1, '#ebf3fd']]), '#b8d6fb');
    return [C.text, C.dim];
  },
  sideItem(x, y, w, h, o, st) {
    if (o.vertical) return FLAT.sideItem.call(this, x, y, w, h, o, st);
    if (o.sel) rr(x + 2, y, w - 4, h, 3, lg(y, h, [[0, '#dcebfc'], [1, '#c1dbfc']]), '#7da2ce');
    else if (st.hover) rr(x + 2, y, w - 4, h, 3, lg(y, h, [[0, '#fafbfd'], [1, '#ebf3fd']]), '#b8d6fb');
    icon(o.icon, x + 16, y + h / 2, tint(o.icon, C.text), 14, false, 1.3);
    T(fit(o.label, w - 70), x + 30, y + h / 2, C.text);
    if (o.badge) T('(' + o.badge + ')', x + 34 + TW(fit(o.label, w - 70)), y + h / 2, '#0066cc', F.ui, 700);
  },
  panel(x, y, w, h, title) {
    rr(x, y + 6, w, h - 6, 3, null, '#d5dfe5');
    if (title) { const t = fit(title, w - 20), tw = TW(t); rect(x + 7, y, tw + 6, 13, C.win); T(t, x + 10, y + 6, C.text); }
    return 20;
  },
  pane(x, y, w, h, bg) { rect(x, y, w, h, bg || C.view); bevel(x, y, w, h, '#828790', '#828790'); return { x: x + 1, y: y + 1, w: w - 2, h: h - 2 }; },
  header(x, y, w, h, cols) {
    rect(x, y, w, h, lg(y, h, [[0, '#ffffff'], [0.5, '#ffffff'], [0.5, '#f7f8fa'], [1, '#f1f2f4']])); rect(x, y + h - 1, w, 1, '#d5d5d5');
    cols.forEach(([label, cx], i) => { if (i) rect(cx, y, 1, h, '#e5e5e5'); T(label, cx + 6, y + h / 2, '#4c607a'); });
  },
  status(x, y, w, h, text) { rect(x, y, w, h, lg(y, h, [[0, '#f1f4f8'], [1, '#e8edf3']])); rect(x, y, w, 1, '#d6dbe9'); T(text, x + 8, y + h / 2, C.text); },
  dialogBox(x, y, w, h) { shadow(x, y, w, h, 6, 20, 6, 0.4); rr(x, y, w, h, 6, '#bcd2ec', '#3e5574'); rect(x + 8, y + 30, w - 16, h - 38, C.win); },
});
