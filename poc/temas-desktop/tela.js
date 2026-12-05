'use strict';
// A tela do app: o arranjo é o que o dev definiu (aqui, o scaffold do Material 3: rail, barra de busca, cartões)
// e não muda com o tema nem com o host. O tema dos controles só desenha; a moldura desenha borda, título e botões
// da janela; o host decide as convenções que não são arranjo (onde ficam os menus, a forma do diálogo, ⌘ ou Ctrl).

// ---------- peças comuns ----------
/** Quem pinta os botões da janela (sempre dentro do tema da moldura, TH = FR): cada moldura pinta os seus; a
 *  moldura Material, que segue a convenção do host, pega o semáforo do macOS e o fechar redondo do GNOME. */
function capPainter(set) {
  if (TH.classicCaps || set === 'x') return TH;
  if (set === 'traffic' && TH !== THEMES.mac) return THEMES.mac;
  if (set === 'close' && TH !== THEMES.gnome) return THEMES.gnome;
  return TH;
}
/** Desenha os botões da janela na faixa (x, y, w, h), no tema da moldura; devolve o que ocupou à esquerda e à
 *  direita. `fns` dá ação a um botão (o fechar do diálogo). */
function caption(set, x, y, w, h, measure, fns = {}) { return inFrame(() => captionIn(set, x, y, w, h, measure, fns)); }
function captionIn(set, x, y, w, h, measure, fns) {
  const P = capPainter(set);
  if (set === 'w311') {
    const s = P.capSize(h);
    if (!measure) {
      P.capBtn('sys', x, y, s.w, s.h, hit('capsys', x, y, s.w, s.h, null));
      ['min', 'max'].forEach((k, i) => { const bx = x + w - (2 - i) * s.w; P.capBtn(k, bx, y, s.w, s.h, hit('cap' + k, bx, y, s.w, s.h, fns[k] || null)); });
    }
    return [s.w, 2 * s.w];
  }
  // 'x': só o fechar, no desenho da própria moldura (o diálogo); 'close': só o fechar, convenção do GNOME
  const s = P.capSize(h, set), kinds = set === 'close' || set === 'x' ? ['close'] : set === 'traffic' ? ['close', 'min', 'max'] : ['min', 'max', 'close'];
  const widths = kinds.map((k) => (k === 'close' && s.closeW ? s.closeW : s.w));
  const total = widths.reduce((a, b) => a + b, 0) + (kinds.length - 1) * s.gap + (s.closeGap || 0) + 2 * s.pad;
  if (!measure) {
    let bx = set === 'traffic' ? x + s.pad : x + w - total + s.pad;
    const by = y + Math.round((h - s.h) / 2) + (s.dy || 0);
    kinds.forEach((k, i) => {
      if (k === 'close' && s.closeGap) bx += s.closeGap;
      P.capBtn(k, bx, by, widths[i], s.h, hit('cap' + k, bx, by, widths[i], s.h, fns[k] || null));
      bx += widths[i] + s.gap;
    });
  }
  return set === 'traffic' ? [total, 0] : [0, total];
}
function menuBarRow(x, y, w, h, menus, inBand) {
  if (!inBand) TH.menuBar(x, y, w, h);
  const wt = TH === THEMES.w311 ? 700 : 400;
  let bx = x + 4;
  menus.forEach(([label, items], i) => {
    const tw = Math.round(TW(label, F.ui, wt) + (TH.classicCaps ? 14 : 18)), open = S.popup && S.popup.bar === i, ix = bx;
    const st = hit('bar' + i, bx, y, tw, h, () => { if (open) S.popup = null; else openMenu(ix, y + h, items, { bar: i }); }, { bar: i });
    TH.menuTop(bx, y, tw, h, label, st, open);
    bx += tw;
  });
}
/** Títulos de menu no jeito do Mac (o primeiro, o do app, em negrito): na barra global ou na faixa da janela. */
function macMenus(x, y, h, menus, native) {
  let bx = x;
  menus.forEach(([label, items], i) => {
    const bold = i === 0, tw = Math.round(TW(label, F.ui, bold ? 700 : 400) + 18), key = 'g' + i, open = S.popup && S.popup.bar === key, ix = bx;
    const st = hit(key, bx, y, tw, h, () => { if (open) S.popup = null; else openMenu(ix, y + h + 1, items, { bar: key, native }); }, { bar: key });
    TH.menuTop(bx, y, tw, h, label, st, open, bold);
    bx += tw;
  });
}
/** A barra de menus global do macOS: é do host, então é desenhada no visual do host, seja qual for o tema. */
function globalBar(menus) {
  const h = 24;
  withTheme('mac', () => {
    rect(0, 0, W, h, C.glass);
    rr(12, 5, 14, 14, 4, C.accent); icon('envelope', 19, 12, '#ffffff', 11, false, 1.5); // o ícone do app, não o logotipo do sistema
    macMenus(34, 0, h, menus, true);
    T('qui. 3 de dez.  10:41', W - 14, h / 2, C.text, F.ui, 400, 'right');
  });
  return h;
}
const delCmd = () => { S.dialog = true; };
const moreCmd = (id) => () => { const r = regions.find((q) => q.id === id); openMenu(r ? r.x + r.w - 220 : 100, r ? r.y + r.h + 2 : 100, messageMenu(), { id, right: r ? r.x + r.w : null }); };
const goView = (v) => () => { if (v === 'mail' || v === 'comp') { S.view = v; S.scroll = S.scroll2 = 0; S.modal = false; } };
const selMail = (i) => () => { S.sel = i; S.scroll = 0; S.active = 1; }; // na tela pequena, abre o detalhe
/** Destinos como itens de barra lateral (lista, árvore ou rail). */
function navItems(x, y, w, rh, o = {}) {
  let iy = y;
  DESTS.forEach((d) => {
    const st = hit('nav' + d.id, x, iy, w, rh, goView(d.id));
    TH.sideItem(x, iy, w, rh, { icon: d.icon, label: d.label, badge: d.badge, sel: S.view === d.id, vertical: o.vertical }, st);
    iy += rh + (o.gap || 0);
  });
  return iy;
}

// ---------- lista e detalhe do correio ----------
/** A lista em cartões: avatar, remetente e hora, assunto e duas linhas do começo do texto. */
function mailRows(x, y, w, h) {
  clipBegin(x, y, w, h);
  const mat = TH === THEMES.material, pad = mat ? 16 : 10, av = mat ? 36 : 28, gap = mat ? 8 : 6;
  const subjH = F.ui + 8, snipH = F.ui + 6, ch = pad + av + Math.round(pad * 0.6) + subjH + snipH * 2 + pad - 3;
  let cy = y;
  MAILS.forEach((mail, i) => {
    if (cy + ch > y + h) return;
    const st = hit('mail' + i, x, cy, w, ch, selMail(i)), [fg, dim] = TH.row(x, cy, w, ch, { sel: S.sel === i, card: true }, st);
    avatarDisc(x + pad, cy + pad, av, mail.ini, i);
    const tx = x + pad + av + Math.round(pad * 0.75), tw = w - pad * 2, sb = Math.min(M.ib, 32);
    T(fit(mail.from, x + w - pad - sb - tx, F.ui + 1, 600), tx, cy + pad + av / 2 - 8, fg, F.ui + 1, 600);
    T(mail.ago, tx, cy + pad + av / 2 + 9, dim, F.small);
    MC.iconButton('star' + i, x + w - pad - sb + 4, cy + pad + av / 2 - sb / 2, 'star', 'standard', { size: sb, fill: !!S.stars[i], onClick: () => { S.stars[i] = !S.stars[i]; }, under: S.sel === i ? C.sel : C.card });
    const ty = cy + pad + av + Math.round(pad * 0.6);
    T(fit(mail.subject, tw, F.ui + 2, 600), x + pad, ty + subjH / 2, fg, F.ui + 2, 600);
    const lines = wrap(mail.msgs[0][3].split('\n')[0], tw, F.ui);
    T(lines[0], x + pad, ty + subjH + snipH / 2, dim);
    if (lines[1]) T(fit(lines.slice(1).join(' '), tw), x + pad, ty + subjH + snipH * 1.5, dim);
    cy += ch + gap;
  });
  clipEnd();
}
/** O detalhe: cada mensagem da conversa num cartão; o assunto e os botões ficam na appbar do pane. Num pane com
 *  card, as mensagens não levam cartão próprio: uma linha as separa. */
function mailDetail(x, y, w, h, inCard) {
  const mail = MAILS[S.sel], pad = 16, lh = F.ui + 7, ip = inCard ? 0 : pad;
  clipBegin(x, y, w, h);
  let my = y - S.scroll;
  mail.msgs.forEach(([from, ini, time, body], k) => {
    const lines = wrap(body, w - 2 * ip, F.ui), av = 36, mh = ip + av + 12 + lines.length * lh + (k === 0 ? M.btn + pad : 0) + ip;
    if (!inCard) TH.row(x, my, w, mh, { card: true }, {});
    else if (k) rect(x, my - 12, w, 1, C.line);
    const ix = x + ip, iy = my + ip;
    avatarDisc(ix, iy, av, ini, ini === 'EK' ? 3 : MAILS.findIndex((q) => q.ini === ini));
    T(from, ix + av + 10, iy + av / 2 - 8, C.text, F.ui + 1, 600);
    T(mail.to, ix + av + 10, iy + av / 2 + 9, C.dim, F.small);
    T(time, x + w - ip, iy + av / 2 - 8, C.dim, F.small, 400, 'right');
    let ly = iy + av + 12 + lh / 2;
    for (const line of lines) { T(line, ix, ly, C.text); ly += lh; }
    if (k === 0) {
      const by = ly - lh / 2 + 6, w2 = TH.btnW('Responder a todos', { icon: 'replyAll' }), w1 = TH.btnW('Responder', { icon: 'reply' });
      MC.button('replyall', x + w - ip - w2, by, 'Responder a todos', 'tonal', { icon: 'replyAll' });
      MC.button('reply', x + w - ip - w2 - 8 - w1, by, 'Responder', 'outlined', { icon: 'reply' });
    }
    my += mh + (inCard ? 24 : 8);
  });
  S.scrollMax = Math.max(0, my + S.scroll - (y + h));
  clipEnd();
}

/** Botões de ícone numa barra de ferramentas: um grupo, que o tema pode desenhar como uma peça só (a cápsula de
 *  vidro do macOS). `items` é [id, ícone, ação, ativo]; devolve a largura. */
function barButtons(x, y, items, under) {
  const s = M.barBtn || M.ib, w = items.length * s;
  if (TH.barGroup) TH.barGroup(x, y, w, s);
  items.forEach(([id, name, fn, active], i) => MC.iconButton(id, x + i * s, y, name, 'standard', { size: s, under, onClick: fn, active, bar: true }));
  return w;
}

// ---------- a moldura: borda, barra de título e botões da janela, no tema dela ----------
/** A barra de título: é da moldura, com o tema e as medidas dela. Devolve a altura ocupada. */
function frameTitle(x, y, w, title, o = {}) {
  return inFrame(() => {
    const h = M.title, set = capSet(), [cl] = captionIn(set, x, y, w, h, true, {});
    TH.titleBar(x, y, w, h, title, o.align || 'left', cl);
    captionIn(set, x, y, w, h, false, {});
    if (TH.classicCaps) return h + (TH !== THEMES.w311 && TH.m.title < 24 ? 1 : 0);
    if (o.line) { rect(x, y + h, w, 1, C.line); return h + 1; }
    return h;
  });
}
const frameBegin = (r) => inFrame(() => TH.frameBegin(r.x, r.y, r.w, r.h));
const frameEnd = (r) => inFrame(() => TH.frameEnd(r.x, r.y, r.w, r.h));

// ---------- a tela do app sobre o scaffold (poc\scaffold\scaffold.js; as regras em docs\scaffold.md) ----------
// A tela declara panes e appbars; o scaffold diz onde fica cada coisa (linhas do cromo, rail, panes, appbars, o
// lugar do toggle e o que os botões da janela ocupam). As medidas vêm do tema dos controles e da moldura.

/** A barra de título que vale: unificada, separada ou reservada (uma faixa só com os botões da janela). */
const titleMode = () => (S.titlebar === 'reserved' ? 'reserved' : titleBand() ? 'unified' : 'separate');
/** A faixa em que os botões da janela são desenhados numa linha de altura h (T1, A9): o semáforo se centra na
 *  linha; os botões do Windows 10/11 ocupam a altura dela até 48, no topo; os outros ficam no topo, com a altura
 *  da barra de título da moldura. */
function capStrip(set, h) {
  if (set === 'traffic') return h;
  if (FR === THEMES.w11 || (FR === THEMES.material && set === 'win')) return Math.min(h, 48);
  return Math.min(h, inFrame(() => M.title));
}
/** A declaração do scaffold desta tela. */
function scaffoldCfg(w, place, set) {
  const mail = S.view === 'mail', mat = TH === THEMES.material, side = !!TH.sidePanel;
  const rail = S.side === false ? 'none' : S.railOpen ? 'expanded' : side ? 'collapsed' : 'normal';
  const titleH = inFrame(() => M.title + (TH.classicCaps && TH !== THEMES.w311 && TH.m.title < 24 ? 1 : 0));
  const primary = place === 'primary' ? [{ type: 'primary' }] : [];
  const appbars = mail
    ? [{ center: [{ type: 'search' }], end: [...(mat ? [{ type: 'avatar' }] : []), ...primary] },
      { start: [{ type: 'subject' }], end: [{ type: 'actions' }] }]
    : [{ start: [{ type: 'title', text: 'Controles' }], end: primary }];
  return {
    titlebar: titleMode(), menus: place === 'bar', rail, sidebar: side, spacing: 16, activePane: mail ? S.active : 0,
    panes: mail ? [{ background: 'transparent', fr: 1 }, { background: S.detailBg, fr: 1.6 }] : [{ background: 'transparent' }],
    appbars, barHeight: M.tool, titleHeight: titleH, menuHeight: M.bar, railWidths: { normal: 76, expanded: 216 },
    caption: (h0) => { const [left, right] = caption(set, 0, 0, w, capStrip(set, h0), true); return { left, right }; },
  };
}
/** O toggle do rail: abre e fecha o rail; com o rail modal (tela pequena), abre a gaveta. */
const railToggle = (L) => () => {
  if (L.rail === 'modal') S.modal = S.modal === 'drawer' ? false : 'drawer';
  else S.railOpen = !S.railOpen;
};

function drawApp(r, menus) {
  const f = frameBegin(r), place = menuPlace(), set = capSet();
  const L = Scaffold.layout(scaffoldCfg(f.w, place, set), f.w, f.h);
  if (!L.compact) S.active = 0;
  if (L.rail !== 'modal' && S.modal === 'drawer') S.modal = false;
  const X = (q) => ({ x: f.x + q.x, y: f.y + q.y, w: q.w, h: q.h });
  rect(f.x, f.y, f.w, f.h, C.win);
  if (L.railRect) railDraw(X(L.railRect), L);
  // panes: o card é o cartão do tema; o pane transparente fica no fundo da janela
  for (const p of L.panes) if (p.kind === 'card') { const q = X(p); TH.row(q.x, q.y, q.w, q.h, { card: true }, {}); }
  for (const p of L.panes) {
    const c = X(p.content);
    if (S.view !== 'mail') controlsView(c.x, c.y, c.w, c.h, 0);
    else if (p.i === 0) mailRows(c.x, c.y, c.w, c.h);
    else mailDetail(c.x, c.y, c.w, c.h, p.kind === 'card');
  }
  for (const b of L.bars) appbar(b, X(b.rect), L);
  // cromo: barra de título separada, faixa reservada, barra de menus (na faixa unificada, depois dos botões da janela)
  for (const row of L.chrome) {
    const y = f.y + row.y;
    if (row.kind === 'title') frameTitle(f.x, y, f.w, 'Correio - Universal UI');
    else if (row.kind === 'reserved') caption(set, f.x, y, f.w, capStrip(set, row.h), false);
    else if (L.tb === 'unified') menuBarRow(f.x + L.capL + 8, y + Math.round((row.h - M.bar) / 2), L.capR - L.capL - 16, M.bar, menus, true);
    else menuBarRow(f.x, y, f.w, row.h, menus);
  }
  if (L.tb === 'unified') caption(set, f.x, f.y, f.w, capStrip(set, L.h0), false);
  if (L.rail === 'modal' && S.modal === 'drawer') drawer(f, L);
  frameEnd(r);
}
/** O rail, a partir da primeira linha de appbar (R3), na cor do fundo da janela; o tema que tem barra lateral
 *  própria (o macOS) desenha o rail dentro dela. O toggle fica na primeira linha: no rail aberto, no começo; na barra
 *  lateral do macOS, no fim da faixa dela (R1, R2). */
function railDraw(q, L) {
  const open = L.rail === 'expanded', mat = TH === THEMES.material, mg = open ? 8 : 0;
  const p = TH.sidePanel ? TH.sidePanel(q.x, q.y, q.w, q.h) : { x: q.x, y: q.y, w: q.w, h: q.h, fill: C.win };
  const { x, y, w, h } = p, under = p.fill, r0 = L.rowH.length ? L.rowH[0] : M.tool, s = M.barBtn || M.ib;
  const by = q.y + Math.round((r0 - s) / 2), tog = [['railmenu', TH.sideToggleIcon || 'menu', railToggle(L)]];
  if (L.toggle === 'rail') barButtons(open ? x + mg + 4 : x + Math.round((w - s) / 2), by, tog, under);
  if (L.toggle === 'slot') barButtons(x + w - mg - s, by, tog, under);
  let cy = q.y + r0 + 8;
  // a ação principal (o FAB do Material; nos temas de sistema, o botão padrão, só com o ícone quando recolhido)
  const fw = open ? w - 2 * mg : mat ? w - 16 : 48, fh = open ? M.btn + 8 : mat ? 50 : M.btn + 6, fx = open ? x + mg : x + (w - fw) / 2, st = hit('compose', fx, cy, fw, fh, null);
  if (mat) {
    rr(fx, cy, fw, fh, 8, mix(C.accent, C.onAccent, st.pressed ? 0.16 : st.hover ? 0.08 : 0));
    if (open) { icon('edit', fx + 14 + 10, cy + fh / 2, C.onAccent, 20); T('Escrever', fx + 14 + 32, cy + fh / 2, C.onAccent, F.ui, 600); }
    else { icon('edit', fx + fw / 2, cy + fh * 0.36, C.onAccent, 20); T('Escrever', fx + fw / 2, cy + fh * 0.76, C.onAccent, F.small - 1, 600, 'center'); }
  } else TH.button(fx, cy, fw, fh, open ? 'Escrever' : '', 'filled', st, { icon: 'edit' });
  cy += fh + 12;
  const ih = open ? 40 : 52;
  navItems(x + (open ? mg : 6), cy, w - (open ? 2 * mg : 12), ih, { vertical: !open, gap: 4 });
  const sy = y + h - ih - 8;
  if (sy > cy + 4 * (ih + 4)) TH.sideItem(x + (open ? mg : 6), sy, w - (open ? 2 * mg : 12), ih, { icon: 'gear', label: 'Ajustes', vertical: !open }, hit('navcfg', x + 6, sy, w - 12, ih, null));
}
/** A gaveta do rail modal, por cima da janela, abaixo do cromo. */
function drawer(f, L) {
  layer = 1;
  const y = f.y + L.appTop, h = f.h - L.appTop, w = Math.min(280, f.w - 56);
  hit('scrim', f.x, f.y, f.w, f.h, () => { S.modal = false; });
  rect(f.x, f.y, f.w, f.h, 'rgba(0,0,0,0.32)');
  const p = TH.sidePanel ? TH.sidePanel(f.x, y, w, h) : (rect(f.x, y, w, h, C.win), { x: f.x, y, w, h });
  navItems(p.x + 8, y + 12, w - 16, 40, { gap: 4 });
  layer = 0;
}
/** Uma appbar do scaffold: o `end` da direita para a esquerda, depois o `start`, e o `center` com o que sobra (A6,
 *  A8). O título do detalhe é flexível: ocupa o que o `end` deixar. Na tela pequena, o detalhe ganha o voltar. */
function appbar(b, q, L) {
  const cy = q.y + q.h / 2, under = b.inCard ? C.card || C.view : C.win, s = M.barBtn || M.ib, gap = 8;
  const start = [...b.start];
  if (L.compact && S.view === 'mail' && S.active === 1 && b.r === 0) start.splice(start.findIndex((i) => i.type === 'toggle') + 1, 0, { type: 'back' });
  const width = (it) => ({ toggle: s, back: s, primary: s, avatar: 28, actions: 2 * s, title: Math.round(TW(it.text || '', F.barTitle || F.title, 700)) }[it.type] ?? 0);
  let sx = q.x + b.padL, ex = q.x + q.w - b.padR;
  for (const it of [...b.end].reverse()) { const w = width(it); ex -= w; barItem(it, ex, cy, w, under, L, s); ex -= gap; }
  for (const it of start) { const w = it.type === 'subject' ? Math.max(0, ex - sx) : width(it); barItem(it, sx, cy, w, under, L, s); sx += w + gap; }
  for (const it of b.center) barItem(it, sx, cy, Math.max(0, ex - sx), under, L, s);
}
function barItem(it, x, cy, w, under, L, s) {
  const by = Math.round(cy - s / 2);
  switch (it.type) {
    case 'toggle': barButtons(x, by, [['railmenu', TH.sideToggleIcon || 'menu', railToggle(L)]], under); break;
    case 'back': barButtons(x, by, [['back', 'back', () => { S.active = 0; }]], under); break;
    case 'avatar': avatarDisc(x, Math.round(cy - 14), 28, 'EK', 3); break;
    case 'actions': barButtons(x, by, [['dtrash', 'trash', delCmd], ['dmore', 'more', moreCmd('dmore'), S.popup && S.popup.id === 'dmore']], under); break;
    case 'primary': MC.iconButton('primary', x, by, 'menu', 'standard', { size: s, under, onClick: () => openMenu(x + s - 240, by + s + 4, primaryMenu(), { id: 'primary', right: x + s }) }); break;
    case 'title': T(it.text, x, cy, C.text, F.barTitle || F.title, 700); break;
    case 'subject': {
      const mail = MAILS[S.sel], ts = F.barTitle || F.title, count = mail.msgs.length === 1 ? '1 mensagem' : mail.msgs.length + ' mensagens';
      T(fit(mail.subject, w, ts, 700), x, cy - 7, C.text, ts, 700);
      T(count, x, cy + 11, C.dim, F.small);
      break;
    }
    case 'search': {
      const sh = M.search || M.field, st = hit('search', x, Math.round(cy - sh / 2), w, sh, null, { focus: 'search' });
      TH.field(x, Math.round(cy - sh / 2), w, sh, '', { search: true, bar: true, placeholder: 'Buscar nas mensagens', focus: S.focus === 'search', under }, st);
      break;
    }
  }
}


// ---------- diálogo de confirmação: a forma e a ordem dos botões são convenção do host; o desenho é do tema ----------
function drawDialog(win) {
  layer = 1;
  const L = ENV.conv, close = () => { S.dialog = false; }, ok = () => { S.dialog = false; };
  const title = 'Excluir a conversa?', body = '"' + MAILS[S.sel].subject + '" vai para a lixeira.';
  hit('dlgblock', 0, 0, W, H, null);
  // as ações do diálogo são um componente comum: a forma e a ordem são do host, o desenho é do tema (no Material,
  // botões de texto; nos sistemas, o botão padrão e o comum)
  const btn = (id, bx, by, bw, label, def, fn, o = {}) => {
    const st = hit(id, bx, by, bw, o.h || M.btn, fn), v = TH.dialogActions || (def ? 'filled' : 'outlined');
    TH.button(bx, by, bw, o.h || M.btn, label, v, st, Object.assign({ under: C.m ? C.m.surfaceHigh : C.win }, o));
  };
  if (L === 'gnome') { g.save(); g.beginPath(); g.roundRect(win.x, win.y, win.w, win.h, TH.r.win); g.clip(); rect(win.x, win.y, win.w, win.h, 'rgba(0,0,0,0.32)'); g.restore(); }
  if (L === 'win-classic' || L === 'kde') { // janela de diálogo com moldura; o Windows centraliza os botões da caixa de mensagem
    const dw = 340, dh = L === 'kde' ? 150 : 130, dx = win.x + Math.round((win.w - dw) / 2), dy = win.y + Math.round((win.h - dh) / 2);
    const dr = { x: dx, y: dy, w: dw, h: dh }, f = frameBegin(dr);
    rect(f.x, f.y, f.w, f.h, C.win);
    // na caixa de mensagem só há o fechar, no lado e no desenho da moldura (o 3.11 mantém o menu de controle)
    const cs = capSet(), set = cs === 'w311' || cs === 'traffic' ? cs : 'x';
    const th = inFrame(() => {
      const h = M.title, [cl] = captionIn(set, f.x, f.y, f.w, h, true, {});
      TH.titleBar(f.x, f.y, f.w, h, 'Correio', L === 'kde' ? 'center' : 'left', cl);
      captionIn(set, f.x, f.y, f.w, h, false, { close });
      return h;
    });
    const cy = f.y + th + 14;
    icon(L === 'kde' ? 'question' : 'warn', f.x + 30, cy + 14, L === 'kde' ? C.accent : '#d9a400', 32, L !== 'kde', 1.6);
    if (L !== 'kde') icon('warn', f.x + 30, cy + 14, '#000000', 32, false, 1.2);
    T(title, f.x + 60, cy + 6, C.text, F.ui, L === 'kde' ? 700 : 400); T(fit(body, f.w - 80), f.x + 60, cy + 26, C.text);
    const bw = Math.max(TH.btnW('Excluir'), TH.btnW('Cancelar')), by = f.y + f.h - M.btn - 12;
    if (L === 'kde') { btn('dlgok', f.x + f.w - 2 * bw - 20, by, bw, 'Excluir', true, ok, { icon: 'trash' }); btn('dlgno', f.x + f.w - bw - 12, by, bw, 'Cancelar', false, close); }
    else { const bx = f.x + Math.round((f.w - 2 * bw - 8) / 2); btn('dlgok', bx, by, bw, 'Excluir', true, ok); btn('dlgno', bx + bw + 8, by, bw, 'Cancelar', false, close); }
    frameEnd(dr);
    return;
  }
  if (L === 'win-modern') { // diálogo de conteúdo: faixa de baixo com botões de mesma largura, o principal primeiro
    const dw = 400, dh = 180, dx = win.x + Math.round((win.w - dw) / 2), dy = win.y + Math.round((win.h - dh) / 2);
    TH.dialogBox(dx, dy, dw, dh);
    T(title, dx + 24, dy + 34, C.text, 20, 600); T(fit(body, dw - 48), dx + 24, dy + 70, C.text);
    const band = 80; g.save(); g.beginPath(); g.roundRect(dx, dy, dw, dh, 8); g.clip(); rect(dx, dy + dh - band, dw, band, C.win); rect(dx, dy + dh - band, dw, 1, C.line); g.restore();
    const bw = Math.round((dw - 48 - 8) / 2), by = dy + dh - band + 24;
    btn('dlgok', dx + 24, by, bw, 'Excluir', true, ok); btn('dlgno', dx + 24 + bw + 8, by, bw, 'Cancelar', false, close);
    return;
  }
  if (L === 'mac') { // alerta do macOS (como no 26; não conferido no 27): ícone do app e texto à esquerda; Cancelar e o botão padrão, grandes, dividindo a largura
    const dw = 280, pad = 20, lines = wrap(body, dw - 2 * pad, F.ui), bh = 28;
    const dh = pad + 48 + 14 + 18 + lines.length * 17 + 20 + bh + pad, dx = win.x + Math.round((win.w - dw) / 2), dy = win.y + 70;
    TH.dialogBox(dx, dy, dw, dh);
    rr(dx + pad, dy + pad, 48, 48, 11, C.accent); icon('envelope', dx + pad + 24, dy + pad + 24, '#ffffff', 30, false, 1.6);
    let ty = dy + pad + 48 + 14 + 8;
    T(title, dx + pad, ty, C.text, F.ui, 700); ty += 18;
    lines.forEach((l) => { T(l, dx + pad, ty, C.text); ty += 17; });
    const bw = Math.round((dw - 2 * pad - 8) / 2), by = dy + dh - pad - bh;
    btn('dlgno', dx + pad, by, bw, 'Cancelar', false, close, { h: bh }); btn('dlgok', dx + pad + bw + 8, by, bw, 'Excluir', true, ok, { h: bh });
    return;
  }
  if (L === 'gnome') { // diálogo de alerta: título e texto centrados, botões lado a lado, a ação destrutiva em vermelho
    const dw = 320, dh = 170, dx = win.x + Math.round((win.w - dw) / 2), dy = win.y + Math.round((win.h - dh) / 2);
    TH.dialogBox(dx, dy, dw, dh);
    T(title, dx + dw / 2, dy + 36, C.text, F.title - 2, 700, 'center'); T(fit(body, dw - 40), dx + dw / 2, dy + 68, C.text, F.ui, 400, 'center');
    const bw = Math.round((dw - 48 - 12) / 2), by = dy + dh - M.btn - 24;
    btn('dlgno', dx + 24, by, bw, 'Cancelar', false, close);
    const st = hit('dlgok', dx + 24 + bw + 12, by, bw, M.btn, ok);
    TH.button(dx + 24 + bw + 12, by, bw, M.btn, '', TH.dialogActions || 'outlined', st, { under: C.m ? C.m.surfaceHigh : C.win });
    T('Excluir', dx + 24 + bw + 12 + bw / 2, by + M.btn / 2, C.destructive || '#c01c28', F.ui, 700, 'center');
    return;
  }
  // host sem convenção conhecida: o diálogo do Material (botões de texto à direita, Cancelar e depois a ação)
  const dw = 340, dh = 170, dx = win.x + Math.round((win.w - dw) / 2), dy = win.y + Math.round((win.h - dh) / 2);
  TH.dialogBox(dx, dy, dw, dh);
  T(title, dx + 24, dy + 36, C.text, F.title, 400); T(fit(body, dw - 48), dx + 24, dy + 76, C.dim);
  const w2 = TH.btnW('Excluir'), w1 = TH.btnW('Cancelar'), by = dy + dh - M.btn - 20;
  btn('dlgok', dx + dw - 20 - w2, by, w2, 'Excluir', true, ok);
  btn('dlgno', dx + dw - 20 - w2 - 8 - w1, by, w1, 'Cancelar', false, close);
}

// ---------- o quadro ----------
function desktop() {
  const d = ENV.hd.desk;
  if (d.length === 1) { rect(0, 0, W, H, d[0]); return; }
  const gr = g.createLinearGradient(0, 0, W * 0.6, H);
  d.forEach((c, i) => gr.addColorStop(i / (d.length - 1), c));
  g.fillStyle = gr; g.fillRect(0, 0, W, H);
}
function draw() {
  const dpr = window.devicePixelRatio || 1, b = cv.getBoundingClientRect();
  W = Math.floor(b.width); H = Math.floor(b.height);
  if (cv.width !== Math.round(W * dpr) || cv.height !== Math.round(H * dpr)) { cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr); }
  g.setTransform(dpr, 0, 0, dpr, 0, 0);
  resolve(); regions = []; layer = 0; clip = null;
  desktop();
  const place = menuPlace(), menus = place === 'primary' ? null : menusFor();
  // a barra global é do macOS e está sempre lá; se o dev pôs os menus na janela, ela fica só com o menu do app
  const top = ENV.host === 'mac' ? globalBar(place === 'global' ? menus : appMenuOnly()) : 0, m = W < 760 ? 6 : 16;
  const win = { x: m, y: top + m, w: W - 2 * m, h: H - top - 2 * m };
  drawApp(win, menus);
  layer = 0;
  if (S.dialog) drawDialog(win);
  drawPopup();
  info();
}
const PLACE = { bar: 'barra de menus na janela', global: 'barra de menus global do sistema', primary: 'botão de menu principal' };
const CAPS = { win: 'minimizar, maximizar e fechar à direita', traffic: 'semáforo à esquerda', close: 'só fechar, à direita', w311: 'menu de controle à esquerda, minimizar e maximizar à direita' };
function info() {
  const el = document.getElementById('info');
  const txt = `host: ${ENV.hd.label}${S.host === 'detect' ? ' (detectado)' : ' (simulado)'} · controles: ${TH.label} · moldura: ${FR.label} · barra de título: ${{ unified: menuPlace() === 'bar' ? 'unificada, com os menus na faixa' : 'unificada', separate: 'separada', reserved: 'reservada' }[titleMode()]} · menus: ${PLACE[menuPlace()]} · botões da janela: ${CAPS[capSet()]}` +
    ` · esquema: ${ENV.dark ? 'escuro' : TH.noDark ? 'claro (o tema não tem escuro)' : 'claro'}${TH.classicCaps ? '' : ' · destaque ' + ENV.accent}` + (S.host === 'detect' && DETECTED.note ? ` · ${DETECTED.note}` : '');
  if (el.textContent !== txt) el.textContent = txt;
}
function start() {
  const UI = { host: 'host', theme: 'theme', frame: 'frame', titlebar: 'titlebar', menus: 'menus', scheme: 'scheme', detailBg: 'detailBg' };
  for (const id in UI) document.getElementById(id).addEventListener('input', (e) => { S[UI[id]] = e.target.value; S.popup = null; S.dialog = false; draw(); });
  const acc = document.getElementById('accent'), accOn = document.getElementById('accentOn');
  const setAcc = () => { S.accent = accOn.checked ? acc.value.toLowerCase() : ''; S.popup = null; draw(); };
  acc.addEventListener('input', () => { accOn.checked = true; setAcc(); }); accOn.addEventListener('input', setAcc);
  if (location.hash) { // estado inicial pela URL, para capturas: #host=mac&theme=host&frame=theme&titlebar=frame&menus=host&scheme=dark&view=comp&dialog=1
    for (const [k, v] of new URLSearchParams(location.hash.slice(1))) {
      if (k in UI) { S[k] = v; setUi(k, v); }
      if (k === 'view') S.view = v; if (k === 'dialog') S.dialog = v === '1'; if (k === 'side') S.side = v !== '0'; if (k === 'rail') S.railOpen = v === '1';
      if (k === 'accent') { S.accent = '#' + v; acc.value = S.accent; accOn.checked = true; }
    }
  }
  new ResizeObserver(draw).observe(cv);
  draw();
}
