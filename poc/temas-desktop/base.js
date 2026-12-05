'use strict';
// Base do mockup: estado, canvas, cor, texto, ícones e entrada. Os temas (temas.js) pintam os componentes comuns;
// a tela (tela.js) é o arranjo do app; o app (app.js) descreve o correio e os controles uma vez só.

const S = {
  host: 'detect', theme: 'host', frame: 'theme', titlebar: 'frame', menus: 'host', scheme: 'host', accent: '', view: 'mail',
  sel: 1, popup: null, dialog: false, mx: -1, my: -1, down: false, downId: null, drag: null, focus: null,
  stars: { 4: true }, scroll: 0, scrollMax: 0, scroll2: 0, scroll2Max: 0, railOpen: false, detailBg: 'transparent', active: 0,
  check: [true, false], radio: 0, sw: [true, false], chips: [true, false, true], tab: 0, folder: 1, slider: 0.6, seg: 1,
  name: 'Sofia Duarte', subj: 'Clube do jantar', listSel: 0,
};
const cv = document.getElementById('c');
let g = cv.getContext('2d'), W = 0, H = 0, regions = [], layer = 0, clip = null;
/** O que está valendo neste quadro: tema, cores, fontes, medidas e ambiente do host. */
let TH = null, C = {}, F = {}, M = {}, ENV = {};
// a moldura (borda, barra de título, botões da janela) pode ter tema próprio: FR e a paleta dela, CF
let FR = null, CF = {};

// ---------- cor ----------
const hexRgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const rgbHex = (c) => '#' + c.map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')).join('');
const mix = (a, b, t) => { const p = hexRgb(a), q = hexRgb(b); return rgbHex(p.map((v, i) => v + (q[i] - v) * t)); };
const A = (hex, a) => { const [r, gg, b] = hexRgb(hex); return `rgba(${r},${gg},${b},${a})`; };
const lin = (v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); };
const lum = (hex) => { const [r, gg, b] = hexRgb(hex).map(lin); return 0.2126 * r + 0.7152 * gg + 0.0722 * b; };
const onColor = (hex) => (lum(hex) > 0.42 ? '#000000' : '#ffffff');

// ---------- desenho ----------
const FULL = 999;
function rect(x, y, w, h, c) {
  if (w > 0 && h > 0 && c) { g.fillStyle = c; g.fillRect(Math.round(x), Math.round(y), Math.round(w), Math.round(h)); }
}
/** Retângulo de cantos arredondados; `r` é um raio ou [cima-esq, cima-dir, baixo-dir, baixo-esq]. */
function rr(x, y, w, h, r, fill, stroke, sw = 1) {
  x = Math.round(x); y = Math.round(y); w = Math.round(w); h = Math.round(h);
  if (w <= 0 || h <= 0) return;
  const m = Math.min(w, h) / 2, ra = (Array.isArray(r) ? r : [r, r, r, r]).map((v) => Math.max(0, Math.min(v, m)));
  g.beginPath();
  if (stroke) {
    g.roundRect(x + sw / 2, y + sw / 2, w - sw, h - sw, ra.map((v) => Math.max(0, v - sw / 2)));
    if (fill) { g.fillStyle = fill; g.fill(); }
    g.strokeStyle = stroke; g.lineWidth = sw; g.stroke();
  } else if (fill) { g.roundRect(x, y, w, h, ra); g.fillStyle = fill; g.fill(); }
}
const disc = (cx, cy, d, fill, stroke) => rr(cx - d / 2, cy - d / 2, d, d, FULL, fill, stroke);
/** Degradê vertical (usado pelos temas do XP e do 7). */
function lg(y, h, stops) { const gr = g.createLinearGradient(0, y, 0, y + h); stops.forEach(([o, c]) => gr.addColorStop(o, c)); return gr; }
function lgx(x, w, stops) { const gr = g.createLinearGradient(x, 0, x + w, 0); stops.forEach(([o, c]) => gr.addColorStop(o, c)); return gr; }
function shadow(x, y, w, h, r, blur, oy, a) {
  g.save(); g.shadowColor = `rgba(0,0,0,${a})`; g.shadowBlur = blur; g.shadowOffsetY = oy;
  rr(x, y, w, h, r, '#808080'); g.restore();
}
// relevo dos temas antigos: tl = cima e esquerda, br = baixo e direita
function bevel(x, y, w, h, tl, br) { rect(x, y, w - 1, 1, tl); rect(x, y, 1, h - 1, tl); rect(x, y + h - 1, w, 1, br); rect(x + w - 1, y, 1, h, br); }
function raised(x, y, w, h, down, fill) {
  if (fill) rect(x, y, w, h, fill);
  if (down) { bevel(x, y, w, h, C.dk, C.hi); bevel(x + 1, y + 1, w - 2, h - 2, C.sh, C.lt); }
  else { bevel(x, y, w, h, C.hi, C.dk); bevel(x + 1, y + 1, w - 2, h - 2, C.lt, C.sh); }
}
function sunken(x, y, w, h, fill) { if (fill) rect(x, y, w, h, fill); bevel(x, y, w, h, C.sh, C.hi); bevel(x + 1, y + 1, w - 2, h - 2, C.dk, C.lt); }
function thin(x, y, w, h, down) { bevel(x, y, w, h, down ? C.sh : C.hi, down ? C.hi : C.sh); }
function etched(x, y, w, h) { bevel(x, y, w - 1, h - 1, C.sh, C.sh); bevel(x + 1, y + 1, w - 1, h - 1, C.hi, C.hi); }

// ---------- texto ----------
const font = (size, weight = 400) => `${weight} ${size}px ${F.family}`;
function T(s, x, y, color, size = F.ui, weight = 400, align = 'left') {
  g.font = font(size, weight); g.fillStyle = color; g.textAlign = align; g.textBaseline = 'middle'; g.fillText(s, x, Math.round(y) + 0.5);
}
function TW(s, size = F.ui, weight = 400) { g.font = font(size, weight); return g.measureText(s).width; }
function fit(s, maxw, size = F.ui, weight = 400) {
  if (maxw <= 0) return '';
  if (TW(s, size, weight) <= maxw) return s;
  while (s.length > 1 && TW(s + '…', size, weight) > maxw) s = s.slice(0, -1);
  return s.trimEnd() + '…';
}
function wrap(s, maxw, size = F.ui, weight = 400) {
  const lines = [];
  for (const par of s.split('\n')) {
    let line = '';
    for (const word of par.split(' ')) {
      const t = line ? line + ' ' + word : word;
      if (line && TW(t, size, weight) > maxw) { lines.push(line); line = word; } else line = t;
    }
    lines.push(line);
  }
  return lines;
}

// ---------- ícones: caminhos nossos, numa caixa de 18 (o desenho vai de -7 a 7) ----------
const DOT = (y) => `M-1.1 ${y}A1.1 1.1 0 1 0 1.1 ${y}A1.1 1.1 0 1 0 -1.1 ${y}`;
const ICONS = {
  menu: 'M-7 -5H7M-7 0H7M-7 5H7', back: 'M7 0H-6M-1 -5L-6 0L-1 5', edit: 'M-6 6V3L3 -6L6 -3L-3 6Z',
  inbox: 'M-7 -6H7V6H-7ZM-7 1H-3L-2 3.5H2L3 1H7', article: 'M-6 -7H6V7H-6ZM-3 -3H3M-3 0H3M-3 3H1',
  chat: 'M-7 -6H7V4H-1L-4 7V4H-7Z', video: 'M-7 -4.5H3V4.5H-7ZM3 -1L7 -4V4L3 1',
  gear: 'M-2.5 0A2.5 2.5 0 1 0 2.5 0A2.5 2.5 0 1 0 -2.5 0M0 -7V-5M0 5V7M-7 0H-5M5 0H7M-5 -5L-3.5 -3.5M3.5 3.5L5 5M-5 5L-3.5 3.5M3.5 -3.5L5 -5',
  search: 'M-6 -1.5A4.5 4.5 0 1 0 3 -1.5A4.5 4.5 0 1 0 -6 -1.5M2 2L6.5 6.5',
  star: 'M0 -7L2.1 -2.2L7 -1.8L3.2 1.6L4.4 6.6L0 3.9L-4.4 6.6L-3.2 1.6L-7 -1.8L-2.1 -2.2Z',
  trash: 'M-6 -4H6M-2 -4V-6H2V-4M-4.5 -4L-3.7 6.5H3.7L4.5 -4M-1.5 -1V4M1.5 -1V4',
  chevron: 'M-4 -2L0 2L4 -2', chevUp: 'M-4 2L0 -2L4 2', chevRight: 'M-2 -4L2 0L-2 4', updown: 'M-3 -1.5L0 -4.5L3 -1.5M-3 1.5L0 4.5L3 1.5',
  check: 'M-5 0L-1.5 3.5L5 -3.5', grid: 'M-7 -7H-1V-1H-7ZM1 -7H7V-1H1ZM-7 1H-1V7H-7ZM1 1H7V7H1Z',
  more: DOT(-5.5) + DOT(0) + DOT(5.5), moreH: 'M-6.6 0A1.1 1.1 0 1 0 -4.4 0A1.1 1.1 0 1 0 -6.6 0M-1.1 0A1.1 1.1 0 1 0 1.1 0A1.1 1.1 0 1 0 -1.1 0M4.4 0A1.1 1.1 0 1 0 6.6 0A1.1 1.1 0 1 0 4.4 0',
  close: 'M-5 -5L5 5M5 -5L-5 5', min: 'M-5 0H5', max: 'M-5 -5H5V5H-5Z',
  reply: 'M-1 -5L-6 0L-1 5M-6 0H2Q6 0 6 5', replyAll: 'M-4 -5L-7.5 0L-4 5M1 -5L-4 0L1 5M-4 0H3Q7 0 7 5', forward: 'M1 -5L6 0L1 5M6 0H-2Q-6 0 -6 5',
  print: 'M-4 -3V-7H4V-3M-7 -3H7V3H4M-7 -3V3H-4M-4 1H4V7H-4Z', folder: 'M-7 -5H-2L0 -3H7V6H-7Z',
  mute: 'M-7 -2H-4L0 -6V6L-4 2H-7ZM3 -3L7 3M7 -3L3 3', open: 'M-7 6V-2L0 -7L7 -2V6ZM-7 -2L0 3L7 -2',
  save: 'M-6 -6H4L6 -4V6H-6ZM-3 -6V-2H3V-6M-3 6V1H3V6', exit: 'M1 -6H-6V6H1M-2 0H7M4 -3L7 0L4 3',
  undo: 'M-3 -6L-7 -2L-3 2M-7 -2H2A4 4 0 0 1 2 6H-2', redo: 'M3 -6L7 -2L3 2M7 -2H-2A4 4 0 0 0 -2 6H2',
  cut: 'M-6 -6L4 5M6 -6L-4 5M-7 5A2 2 0 1 0 -3 5A2 2 0 1 0 -7 5M3 5A2 2 0 1 0 7 5A2 2 0 1 0 3 5',
  copy: 'M-3 -3H6V7H-3ZM-6 3V-7H3', paste: 'M-5 -5H5V7H-5ZM-2 -7H2V-4H-2Z', info: 'M-7 0A7 7 0 1 0 7 0A7 7 0 1 0 -7 0M0 -1V4M0 -4V-3.5',
  keyboard: 'M-7 -4H7V4H-7ZM-4 -1H-3.5M-0.2 -1H0.2M3.5 -1H4M-3 2H3',
  sidebar: 'M-7 -6H7V6H-7ZM-2 -6V6', archive: 'M-7 -6H7V-2H-7ZM-6 -2V6H6V-2M-2 1H2',
  warn: 'M0 -7L7.5 6H-7.5ZM0 -2.5V1.5M0 3.8V4', envelope: 'M-7 -5H7V5H-7ZM-7 -5L0 1L7 -5',
  question: 'M-7 0A7 7 0 1 0 7 0A7 7 0 1 0 -7 0M-2.5 -2.5A2.5 2.5 0 1 1 1 0Q0 1 0 2.5M0 4.6V4.8',
  send: 'M-7 -6L7 0L-7 6L-4.5 0ZM-4.5 0H2', flag: 'M-5 7V-7M-5 -6H5L3 -3L5 0H-5', restore: 'M-5 -2H3V6H-5ZM-2 -2V-5H6V3H3',
  refresh: 'M5 -3A6 6 0 1 0 6 1M5 -7V-3H1',
};
/** Ícone centrado em (cx, cy), numa caixa de `size` pixels. */
function icon(name, cx, cy, color, size = 18, fill = false, lw = 1.5) {
  const s = size / 18;
  g.save(); g.translate(Math.round(cx), Math.round(cy)); g.scale(s, s);
  const p = new Path2D(ICONS[name]);
  g.lineWidth = lw; g.lineJoin = 'round'; g.lineCap = 'round'; g.strokeStyle = color;
  if (fill || name === 'more' || name === 'moreH') { g.fillStyle = color; g.fill(p); }
  g.stroke(p); g.restore();
}
function clipBegin(x, y, w, h) { g.save(); g.beginPath(); g.rect(x, y, w, h); g.clip(); clip = [x, y, w, h]; }
function clipEnd() { g.restore(); clip = null; }

// ---------- entrada ----------
const inRect = (px, py, r) => px >= r.x && px < r.x + r.w && py >= r.y && py < r.y + r.h &&
  (!r.clip || (px >= r.clip[0] && px < r.clip[0] + r.clip[2] && py >= r.clip[1] && py < r.clip[1] + r.clip[3]));
const over = () => S.popup || S.dialog || S.modal; // há algo aberto por cima da janela
/** Registra uma região de clique e diz se o mouse está sobre ela e se ela está apertada. */
function hit(id, x, y, w, h, fn, o = {}) {
  const r = { id, x, y, w, h, fn, layer, clip, bar: o.bar, drag: o.drag, focus: o.focus };
  regions.push(r);
  const hover = inRect(S.mx, S.my, r) && (layer >= topLayer() || (o.bar != null && S.popup && !S.dialog)) && (!S.drag || S.downId === id);
  return { hover, pressed: hover && S.down && S.downId === id };
}
const topLayer = () => (S.popup ? 2 : S.dialog || S.modal ? 1 : 0);
function regionAt(px, py) {
  for (let i = regions.length - 1; i >= 0; i--) {
    const r = regions[i];
    if (!inRect(px, py, r)) continue;
    if (r.layer < topLayer() && !(r.bar != null && S.popup && !S.dialog)) continue;
    return r;
  }
  return null;
}
function pos(e) { const b = cv.getBoundingClientRect(); S.mx = e.clientX - b.left; S.my = e.clientY - b.top; }
cv.addEventListener('mousemove', (e) => {
  pos(e);
  if (S.drag) S.drag(S.mx, S.my);
  else if (S.popup && S.popup.bar != null) { // com um menu da barra aberto, passar por outro título abre o outro
    const r = regionAt(S.mx, S.my);
    if (r && r.bar != null && r.bar !== S.popup.bar) { S.popup = null; r.fn(); }
  }
  if (window.draw) draw(); // o mouse pode passar pelo canvas antes de a tela (tela.js) carregar
});
cv.addEventListener('mouseleave', () => { if (!S.down && window.draw) { S.mx = S.my = -1; draw(); } });
cv.addEventListener('mousedown', (e) => {
  pos(e); cv.focus();
  const r = regionAt(S.mx, S.my);
  S.focus = r && r.focus ? r.focus : null;
  if (!r && S.popup) { S.popup = null; draw(); return; }
  if (!r && S.modal) { S.modal = false; draw(); return; }
  S.down = true; S.downId = r ? r.id : null;
  if (r && r.drag) { S.drag = r.drag; S.drag(S.mx, S.my); }
  draw();
});
window.addEventListener('mouseup', (e) => {
  if (!S.down) return;
  pos(e);
  const r = regionAt(S.mx, S.my);
  S.down = false; S.drag = null;
  if (r && r.id === S.downId && r.fn) r.fn();
  S.downId = null; draw();
});
cv.addEventListener('wheel', (e) => {
  e.preventDefault();
  if (over()) return;
  if (S.view === 'mail') S.scroll = Math.max(0, Math.min(S.scrollMax, S.scroll + e.deltaY));
  else S.scroll2 = Math.max(0, Math.min(S.scroll2Max, S.scroll2 + e.deltaY));
  draw();
}, { passive: false });
cv.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && over()) { S.popup = null; S.dialog = false; S.modal = false; draw(); return; }
  if (S.focus === 'name' || S.focus === 'subj') {
    if (e.key === 'Backspace') S[S.focus] = S[S.focus].slice(0, -1);
    else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey) S[S.focus] += e.key;
    else return;
    e.preventDefault(); draw(); return;
  }
  if (S.view === 'mail' && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
    S.sel = Math.max(0, Math.min(MAILS.length - 1, S.sel + (e.key === 'ArrowDown' ? 1 : -1))); S.scroll = 0;
    e.preventDefault(); draw();
  }
});
