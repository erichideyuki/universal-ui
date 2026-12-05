/* Motor do scaffold (docs/scaffold.md): recebe a declaração e o tamanho da janela e devolve os retângulos de tudo:
   linhas do cromo, rail, panes, appbars, faixas de cor, botões da janela e o lugar do toggle. Não desenha nada; quem
   desenha é a página. As regras citadas (P1, A3, C2...) são as do docs/scaffold.md; onde ele não decide, o palpite vem
   marcado com a pergunta (Q...). Todo espaço é medido em scaffold-spacing (S).

   As medidas que dependem do tema vêm na declaração, quando a página as tem (o mockup de temas):
   barHeight (appbar), titleHeight (barra de título da moldura), menuHeight (barra de menus fora da faixa
   unificada), railWidths { normal, expanded }, sidebar (o tema tem barra lateral própria, R2) e caption(h0), que
   diz quanto os botões da janela ocupam à esquerda e à direita numa faixa de altura h0: { left, right }. */
(function (global) {
  'use strict';
  const ROW = { win: 48, mac: 52 }; // altura padrão da appbar
  const TITLE = 32;                // barra de título da moldura (separada ou reservada)
  const UNIFIED_MIN = 56;          // altura mínima da faixa na barra unificada (T2)
  const CAP_MAX = 48;              // altura máxima dos botões da janela (A9)

  /* Posição das appbars na grade de panes (A1, A3, C4). Muta as appbars: r, c e span. */
  function place(bars, n, isCard) {
    const occ = new Set(), key = (r, c) => r + ',' + c;
    const spanAt = (c, want) => { for (let j = c; j < Math.min(n, c + want); j++) if (isCard(j)) return 1; return Math.min(want, n - c); };
    const fits = (r, c, s) => { if (c + s > n) return false; for (let j = c; j < c + s; j++) if (occ.has(key(r, j))) return false; return true; };
    let cur = { r: 0, c: 0 };
    for (const b of bars) {
      const want = b.colspan || 1;
      if (b.colskip != null || b.rowskip != null) {
        b.c = Math.min(b.colskip || 0, n - 1); b.r = b.rowskip || 0; b.span = spanAt(b.c, want);
        while (!fits(b.r, b.c, b.span)) b.r++;
      } else { // auto-flow, como no grid
        let r = cur.r, c = cur.c;
        if (c >= n) { r++; c = 0; } // a linha encheu: a próxima appbar começa a linha seguinte
        while (!fits(r, c, spanAt(c, want))) { c++; if (c >= n) { r++; c = 0; } }
        b.r = r; b.c = c; b.span = spanAt(c, want);
      }
      for (let j = b.c; j < b.c + b.span; j++) occ.add(key(b.r, j));
      cur = { r: b.r, c: b.c + b.span };
    }
  }

  function layout(cfg, W, H) {
    const mac = cfg.frame === 'mac', tb = cfg.titlebar || 'unified', unified = tb === 'unified';
    const S = cfg.spacing ?? 16, def = cfg.barHeight || ROW[cfg.frame] || 48, TITLE_H = cfg.titleHeight || TITLE;
    const side = cfg.sidebar ?? mac; // tema com barra lateral própria: o macOS (R2)
    const N = cfg.panes.length;
    // tela pequena: só um pane por vez (C5); o corte em 600 é o da classe compacta do M3 (palpite, Q20)
    const compact = W < (cfg.compactBelow ?? 600);
    const active = Math.min(cfg.activePane || 0, N - 1);
    const vis = compact ? [active] : cfg.panes.map((_, i) => i);
    const bgOf = i => cfg.panes[i].background || 'transparent';
    const isCard = i => i >= 0 && !compact && bgOf(i) === 'card';

    // rail: no macOS o normal vira a barra lateral expandida (R2); em tela pequena vira modal (palpite)
    let rail = cfg.rail || 'none';
    if (side && rail === 'normal') rail = 'expanded';
    if (compact && rail !== 'none') rail = 'modal';
    const railOpen = rail === 'normal' || rail === 'expanded';
    const RW = cfg.railWidths || { normal: 80, expanded: side ? 200 : 220 };
    const railW = rail === 'normal' ? RW.normal : rail === 'expanded' ? RW.expanded : 0;

    // appbars na grade de todos os panes; em tela pequena, ficam só as do pane visível (palpite, Q13)
    let bars = (cfg.appbars || []).map(b => ({ ...b, start: [...(b.start || [])], center: [...(b.center || [])], end: [...(b.end || [])] }));
    place(bars, N, isCard);
    if (compact) {
      bars = bars.filter(b => b.c <= active && active < b.c + b.span).map(b => ({ ...b, c: 0, span: 1 }));
      const used = [...new Set(bars.map(b => b.r))].sort((a, b) => a - b);
      bars.forEach(b => { b.r = used.indexOf(b.r); });
    }

    // toggle (R1, R2): rail aberto, fica nele (no macOS, no fim da faixa da barra lateral); fechado, vai para o
    // começo da primeira appbar, que o scaffold cria se não houver
    const toggle = rail === 'none' ? null : railOpen ? (side ? 'slot' : 'rail') : 'bar';
    if (toggle === 'bar') {
      let first = bars.find(b => b.r === 0 && b.c === 0);
      if (!first) { first = { r: 0, c: 0, span: 1, implicit: true, start: [], center: [], end: [] }; bars.push(first); }
      first.start.unshift({ type: 'toggle' });
    }

    // linhas: cromo (barra de título separada ou reservada, barra de menus) e linhas de appbar (A1, A9)
    const chrome = [];
    if (tb === 'separate') chrome.push({ kind: 'title', h: TITLE_H });
    if (tb === 'reserved') chrome.push({ kind: 'reserved', h: TITLE_H });
    // com os menus na janela, a faixa unificada não muda: continua com o mínimo de 56 (T2)
    if (cfg.menus) chrome.push({ kind: 'menu', h: unified ? Math.max(UNIFIED_MIN, def) : cfg.menuHeight || 30 });
    let R = bars.reduce((a, b) => Math.max(a, b.r + 1), 0);
    if (toggle === 'slot' && !R) R = 1;
    const rowH = Array(R).fill(0);
    for (const b of bars) rowH[b.r] = Math.max(rowH[b.r], b.h || def);
    for (let i = 0; i < R; i++) if (!rowH[i]) rowH[i] = i === 0 && !chrome.length && toggle !== 'slot' ? TITLE_H : def;
    if (unified && !chrome.length && R) rowH[0] = Math.max(rowH[0], UNIFIED_MIN); // T2
    let y = 0;
    for (const r of chrome) { r.y = y; y += r.h; }
    const appTop = y, sumH = rowH.reduce((a, v) => a + v, 0);
    const h0 = chrome.length ? chrome[0].h : R ? rowH[0] : unified ? UNIFIED_MIN : TITLE_H;

    // botões da janela na linha 1 (T1, A9): no Windows ocupam a altura da linha até 48 e escalam a largura na mesma
    // proporção; numa linha mais alta, encostam no topo (no macOS, o semáforo se centra na linha)
    const capH = Math.min(h0, CAP_MAX), capY = 0, bw = Math.round(46 * capH / 32);
    const capX = mac ? W : W - 3 * bw, lightsPad = (h0 - 14) / 2, lightsEnd = mac ? lightsPad + 60 : 0;
    // o que os botões da janela ocupam na linha 1: o que a página mede no tema da moldura, ou os do Windows e do macOS
    const cap = cfg.caption ? cfg.caption(h0) : { left: lightsEnd, right: W - capX };
    const capL = cap.left, capR = W - cap.right;

    // colunas dos panes visíveis (P3, P6, C2, C3): sem gap; S onde houver card; -S entre fundos iguais sem card
    const n = vis.length;
    const gaps = vis.slice(0, -1).map((i, k) => {
      const j = vis[k + 1];
      if (isCard(i) || isCard(j)) return S;
      return bgOf(i) === bgOf(j) ? -S : 0;
    });
    // o rail tem cor própria: no Windows, a do fundo da janela (transparente); no macOS, a da barra lateral. O primeiro
    // pane sem card com a mesma cor do rail recua S por baixo dele (P7)
    const railBg = railW ? (cfg.railBackground || (mac ? 'side' : 'transparent')) : null;
    const railGap = railW && !isCard(vis[0]) && bgOf(vis[0]) === railBg ? -S : 0;
    const insetL = isCard(vis[0]) && !railW ? S : railGap, insetR = isCard(vis[n - 1]) ? S : 0;
    const frs = vis.map(i => cfg.panes[i].fr || 1), tot = frs.reduce((a, v) => a + v, 0);
    const free = W - railW - insetL - insetR - gaps.reduce((a, v) => a + v, 0);
    let x = railW + insetL;
    const cols = frs.map((f, k) => { const c = { x, w: Math.round(free * f / tot) }; x += c.w + (gaps[k] || 0); return c; });
    cols[n - 1].w = W - insetR - cols[n - 1].x;

    // topo de uma linha de appbar numa coluna: dentro do card, desce o S do card (C6)
    const cardTop = appTop + S; // palpite: o card fica a S do topo da área dos panes também abaixo do cromo (Q24)
    const rowY = (r, k) => (k >= 0 && isCard(vis[k]) ? cardTop : appTop) + rowH.slice(0, r).reduce((a, v) => a + v, 0);
    const rowsIn = k => bars.reduce((a, b) => (b.c === k ? Math.max(a, b.r + 1) : a), 0);
    // o pane sem card por onde passa uma appbar de fora do card ganha padding de S em cima (P3)
    const barOver = k => bars.some(b => b.c <= k && k < b.c + b.span);

    // panes (P3, C1 a C5): o corpo tem padding de S nos lados e embaixo; em cima, no card e onde passa appbar
    const panes = vis.map((i, k) => {
      const c = cols[k], bg = bgOf(i), col = { x: c.x, w: c.w };
      if (isCard(i)) {
        const top = cardTop, bot = H - S;
        const ct = top + rowH.slice(0, rowsIn(k)).reduce((a, v) => a + v, 0) + S;
        return { i, k, kind: 'card', bg, col, x: c.x, y: top, w: c.w, h: bot - top,
          content: { x: c.x + S, y: ct, w: c.w - 2 * S, h: bot - S - ct } };
      }
      // card em tela pequena: o card some, e o corpo fica com o padding de S em todos os lados (C5)
      const plain = bg === 'card', ct = appTop + sumH + (plain || barOver(k) ? S : 0);
      return { i, k, kind: plain ? 'plain' : bg === 'transparent' ? 'transparent' : 'fill', bg, col,
        x: c.x, y: appTop, w: c.w, h: H - appTop, // a cor sobe por trás das appbars (P5)
        content: { x: c.x + S, y: ct, w: c.w - 2 * S, h: H - S - ct } };
    });

    // appbars: alinhadas às colunas, com padding de S nos lados (A11); os botões da janela empurram o conteúdo (A4),
    // mas o fundo ocupa o pane inteiro (b.bg). A cor da appbar fora do card vale para a linha inteira (A10)
    const bands = [];
    for (const b of bars) {
      const p0 = panes[b.c], p1 = panes[b.c + b.span - 1];
      b.inCard = p0.kind === 'card';
      let x1 = p0.col.x, x2 = p1.col.x + p1.col.w, padL = S, padR = S;
      const by = rowY(b.r, b.c), bh = rowH[b.r];
      if (!chrome.length && by < h0) {
        if (capL && x1 < capL + 4) { x1 = capL + 4; padL = 8; }
        if (x2 > capR) { x2 = capR; padR = 8; }
      }
      b.rect = { x: x1, y: by, w: x2 - x1, h: bh };
      b.padL = padL; b.padR = padR;
      b.pane = { x: p0.col.x, w: p1.col.x + p1.col.w - p0.col.x };
      b.bg = { x: b.pane.x, y: by, w: b.pane.w, h: bh };
      if (b.color && !b.inCard && !bands.some(r => r.r === b.r)) bands.push({ r: b.r, x: 0, y: by, w: W, h: bh });
    }

    const railRect = railW ? { x: 0, y: appTop, w: railW, h: H - appTop } : null;
    const r0 = R ? rowH[0] : def;
    const togglePos = toggle === 'rail' ? { x: (railW - 40) / 2, y: appTop + (r0 - 40) / 2 }
      : toggle === 'slot' ? { x: railW - 8 - 32, y: appTop + (r0 - 32) / 2 } : null;

    return { W, H, S, mac, tb, compact, rail, railW, railRect, railBg, railGap, toggle, togglePos, chrome, rowH, appTop, sumH, h0,
      bw, capH, capY, capX, capL, capR, lightsPad, lightsEnd, side, cols, gaps, panes, bars, bands, rowY, vis,
      sizeClass: W < 600 ? 'compacta' : W < 840 ? 'média' : 'expandida' };
  }

  global.Scaffold = { layout, place };
})(window);
