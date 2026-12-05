//! O scaffold de `docs\scaffold.md`, o mesmo motor de `poc\scaffold\scaffold.js` em Rust: recebe a declaração
//! (panes, appbars, rail, barra de título, menus) e o tamanho da janela e devolve os retângulos de tudo. Não desenha
//! nada; quem desenha é a aplicação. Todo espaço é medido em `scaffold-spacing` (S). As regras citadas (P3, C2,
//! A10...) são as do `docs\scaffold.md`; onde ele não decide, o palpite vem marcado com a pergunta (Q...).
//!
//! Só a moldura do Windows, que é também o alinhamento do Linux (botões da janela no topo, T1). A do macOS (semáforo
//! centrado, barra lateral com o toggle na faixa dela, R2) fica no motor em JS.
//!
//! O `scaffold.rs` é o modelo anterior, o das classes de tamanho do Material, e continua servindo o `email.exe`.
use crate::canvas::Rect;
use alloc::vec;
use alloc::vec::Vec;

/// A altura mínima da primeira linha na barra unificada (T2).
pub const UNIFIED_MIN: i32 = 56;
/// A altura máxima dos botões da janela (A9).
pub const CAP_MAX: i32 = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleBar {
    /// Os panes vão até o topo da janela e o título some.
    Unified,
    /// A barra de título da moldura, com o título.
    Separate,
    /// Uma faixa da altura da barra de título, só com os botões da janela (C8).
    Reserved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RailMode {
    None,
    Normal,
    Expanded,
    /// Fechado; abre por cima da tela. Em tela pequena, todo rail vira este.
    Modal,
}

/// O fundo de um pane (P1). Token, hex e cor semântica chegam aqui já resolvidos numa cor (COLORREF).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bg {
    Transparent,
    Card,
    Color(u32),
}

#[derive(Clone, Copy, Debug)]
pub struct PaneDecl {
    pub background: Bg,
    /// A fração da largura, como o `fr` do grid.
    pub fr: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BarDecl {
    /// 0 vale 1.
    pub colspan: usize,
    pub colskip: Option<usize>,
    pub rowskip: Option<usize>,
    /// 0: a altura padrão da appbar no tema.
    pub h: i32,
    /// A cor de fundo (A10); sem cor, a appbar é transparente.
    pub color: Option<u32>,
}

/// A declaração do scaffold, com as medidas que dependem do tema.
pub struct Config<'a> {
    pub titlebar: TitleBar,
    /// A barra de menus na janela.
    pub menus: bool,
    pub rail: RailMode,
    /// A cor do rail (P7); no Windows, a do fundo da janela, que é a do pane transparente.
    pub rail_bg: Bg,
    /// O `scaffold-spacing` (S).
    pub spacing: i32,
    /// A altura padrão da appbar.
    pub bar_h: i32,
    /// A barra de título da moldura (separada ou reservada).
    pub title_h: i32,
    /// A barra de menus quando não está na faixa unificada.
    pub menu_h: i32,
    /// O rail normal e o expandido.
    pub rail_w: [i32; 2],
    pub panes: &'a [PaneDecl],
    pub bars: &'a [BarDecl],
    /// O pane que aparece em tela pequena.
    pub active: usize,
    /// Abaixo desta largura, a tela é pequena: um pane por vez (C5).
    pub compact_below: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chrome {
    Title,
    Reserved,
    Menu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Transparent,
    /// Com cor.
    Fill,
    Card,
    /// Declarado como card numa tela pequena: o card some (C5).
    Plain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    None,
    /// No rail (rail aberto).
    Rail,
    /// No começo da primeira appbar (rail fechado, R1).
    Bar,
}

#[derive(Clone, Copy, Debug)]
pub struct Pane {
    /// O índice na declaração.
    pub i: usize,
    pub kind: Kind,
    pub bg: Bg,
    /// A coluna: x e largura.
    pub col: [i32; 2],
    /// O que a cor (ou o card) cobre.
    pub rect: Rect,
    /// O corpo, já sem o padding.
    pub content: Rect,
}

#[derive(Clone, Copy, Debug)]
pub struct Bar {
    /// O índice na declaração; `None` para a appbar que o scaffold cria para levar o toggle (R1).
    pub decl: Option<usize>,
    pub r: usize,
    pub c: usize,
    pub span: usize,
    /// Onde vai o conteúdo, já recuado dos botões da janela (A4).
    pub rect: Rect,
    /// O padding de cada lado (A11): S, ou 8 junto aos botões da janela.
    pub pad: [i32; 2],
    /// O fundo da appbar: o pane inteiro, também embaixo dos botões da janela.
    pub bg: Rect,
    pub in_card: bool,
    /// Leva o toggle do rail no começo.
    pub toggle: bool,
    pub color: Option<u32>,
}

#[derive(Debug)]
pub struct Layout {
    pub w: i32,
    pub h: i32,
    pub s: i32,
    pub compact: bool,
    pub rail: RailMode,
    pub rail_w: i32,
    pub rail_rect: Rect,
    /// -S quando o primeiro pane tem a cor do rail (P7); senão 0.
    pub rail_gap: i32,
    pub toggle: Toggle,
    /// As faixas do cromo, de cima para baixo: tipo, y e altura.
    pub chrome: Vec<(Chrome, i32, i32)>,
    pub row_h: Vec<i32>,
    /// Onde começam as linhas de appbar, o rail e a cor dos panes.
    pub app_top: i32,
    pub sum_h: i32,
    /// A altura da primeira faixa, a dos botões da janela.
    pub h0: i32,
    /// Os botões da janela: altura, largura de cada um e onde começam.
    pub cap_h: i32,
    pub bw: i32,
    pub cap_x: i32,
    pub gaps: Vec<i32>,
    pub panes: Vec<Pane>,
    pub bars: Vec<Bar>,
    /// As faixas de cor das appbars fora de card (A10): a linha inteira, de borda a borda.
    pub bands: Vec<(Rect, u32)>,
}

impl Layout {
    pub fn pane_of(&self, i: usize) -> Option<&Pane> {
        self.panes.iter().find(|p| p.i == i)
    }

    pub fn bar_of(&self, decl: usize) -> Option<&Bar> {
        self.bars.iter().find(|b| b.decl == Some(decl))
    }

    /// A appbar criada pelo scaffold para o toggle, se houver.
    pub fn implicit_bar(&self) -> Option<&Bar> {
        self.bars.iter().find(|b| b.decl.is_none())
    }

    /// A altura da primeira linha de appbar (o toggle no rail se centra nela).
    pub fn first_row(&self) -> i32 {
        self.row_h.first().copied().unwrap_or(self.h0)
    }
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    [x, y, x + w, y + h]
}

/// Posição das appbars na grade de `n` panes (A1, A3, C4): linha, coluna e quantas colunas.
pub fn place(bars: &[BarDecl], n: usize, is_card: impl Fn(usize) -> bool) -> Vec<(usize, usize, usize)> {
    let mut occ: Vec<(usize, usize)> = Vec::new();
    let span_at = |c: usize, want: usize| if (c..n.min(c + want)).any(&is_card) { 1 } else { want.min(n - c) };
    let fits = |occ: &Vec<(usize, usize)>, r: usize, c: usize, s: usize| c + s <= n && (c..c + s).all(|j| !occ.contains(&(r, j)));
    let mut out = Vec::with_capacity(bars.len());
    let mut cur = (0, 0);
    for b in bars {
        let want = b.colspan.max(1);
        let (mut r, mut c);
        if b.colskip.is_some() || b.rowskip.is_some() {
            c = b.colskip.unwrap_or(0).min(n - 1);
            r = b.rowskip.unwrap_or(0);
            while !fits(&occ, r, c, span_at(c, want)) {
                r += 1;
            }
        } else {
            // auto-flow, como no grid
            (r, c) = cur;
            if c >= n {
                (r, c) = (r + 1, 0);
            }
            while !fits(&occ, r, c, span_at(c, want)) {
                c += 1;
                if c >= n {
                    (r, c) = (r + 1, 0);
                }
            }
        }
        let span = span_at(c, want);
        occ.extend((c..c + span).map(|j| (r, j)));
        out.push((r, c, span));
        cur = (r, c + span);
    }
    out
}

pub fn layout(cfg: &Config, w: i32, h: i32) -> Layout {
    let (s, def, unified) = (cfg.spacing, cfg.bar_h, cfg.titlebar == TitleBar::Unified);
    // o primeiro pane existe sempre (P4)
    let total = cfg.panes.len().max(1);
    let decl = |i: usize| cfg.panes.get(i).copied().unwrap_or(PaneDecl { background: Bg::Transparent, fr: 1 });
    // tela pequena: só um pane por vez (C5)
    let compact = w < cfg.compact_below;
    let active = cfg.active.min(total - 1);
    let vis: Vec<usize> = if compact { vec![active] } else { (0..total).collect() };
    let bg_of = |i: usize| decl(i).background;
    let is_card = |i: usize| !compact && bg_of(i) == Bg::Card;

    // rail: em tela pequena vira modal (palpite)
    let rail = if compact && cfg.rail != RailMode::None { RailMode::Modal } else { cfg.rail };
    let rail_w = match rail {
        RailMode::Normal => cfg.rail_w[0],
        RailMode::Expanded => cfg.rail_w[1],
        _ => 0,
    };

    // appbars na grade de todos os panes; em tela pequena, ficam só as do pane visível (palpite, Q13)
    let mut bars: Vec<Bar> = place(cfg.bars, total, is_card)
        .into_iter()
        .enumerate()
        .map(|(i, (r, c, span))| Bar { decl: Some(i), r, c, span, rect: [0; 4], pad: [s, s], bg: [0; 4], in_card: false, toggle: false, color: cfg.bars[i].color })
        .collect();
    if compact {
        bars.retain(|b| b.c <= active && active < b.c + b.span);
        // as linhas que sobraram, em ordem (sem `sort`, que custa uns KB no executável)
        let last = bars.iter().map(|b| b.r).max().unwrap_or(0);
        let used: Vec<usize> = (0..=last).filter(|r| bars.iter().any(|b| b.r == *r)).collect();
        for b in &mut bars {
            b.r = used.iter().position(|r| *r == b.r).unwrap_or(0);
            (b.c, b.span) = (0, 1);
        }
    }
    let bar_h = |b: &Bar| b.decl.map_or(0, |i| cfg.bars[i].h);

    // toggle (R1): rail aberto, fica nele; fechado, vai para o começo da primeira appbar, que o scaffold cria se não
    // houver
    let toggle = match rail {
        RailMode::None => Toggle::None,
        RailMode::Modal => Toggle::Bar,
        _ => Toggle::Rail,
    };
    if toggle == Toggle::Bar {
        match bars.iter_mut().find(|b| b.r == 0 && b.c == 0) {
            Some(b) => b.toggle = true,
            None => bars.push(Bar { decl: None, r: 0, c: 0, span: 1, rect: [0; 4], pad: [s, s], bg: [0; 4], in_card: false, toggle: true, color: None }),
        }
    }

    // linhas: cromo (barra de título separada ou reservada, barra de menus) e linhas de appbar (A1, A9)
    let mut chrome: Vec<(Chrome, i32, i32)> = Vec::new();
    match cfg.titlebar {
        TitleBar::Separate => chrome.push((Chrome::Title, 0, cfg.title_h)),
        TitleBar::Reserved => chrome.push((Chrome::Reserved, 0, cfg.title_h)),
        TitleBar::Unified => {}
    }
    // com os menus na janela, a faixa unificada não muda: continua com o mínimo de 56 (T2)
    if cfg.menus {
        chrome.push((Chrome::Menu, 0, if unified { UNIFIED_MIN.max(def) } else { cfg.menu_h }));
    }
    let rows = bars.iter().map(|b| b.r + 1).max().unwrap_or(0);
    let mut row_h = vec![0; rows];
    for b in &bars {
        row_h[b.r] = row_h[b.r].max(if bar_h(b) > 0 { bar_h(b) } else { def });
    }
    for (i, rh) in row_h.iter_mut().enumerate() {
        if *rh == 0 {
            *rh = if i == 0 && chrome.is_empty() { cfg.title_h } else { def };
        }
    }
    if unified && chrome.is_empty() && rows > 0 {
        row_h[0] = row_h[0].max(UNIFIED_MIN); // T2
    }
    let mut y = 0;
    for r in &mut chrome {
        r.1 = y;
        y += r.2;
    }
    let (app_top, sum_h) = (y, row_h.iter().sum::<i32>());
    let h0 = match (chrome.first(), row_h.first()) {
        (Some(c), _) => c.2,
        (None, Some(r)) => *r,
        (None, None) => if unified { UNIFIED_MIN } else { cfg.title_h },
    };

    // botões da janela na primeira faixa (T1, A9): a altura da faixa até 48, encostados no topo, e a largura escala
    // na mesma proporção
    let cap_h = h0.min(CAP_MAX);
    let bw = (46 * cap_h + 16) / 32;
    let cap_x = w - 3 * bw;

    // colunas dos panes visíveis (P3, P6, C2, C3): sem gap; S onde houver card; -S entre fundos iguais sem card
    let n = vis.len();
    let gaps: Vec<i32> = (0..n - 1)
        .map(|k| {
            let (i, j) = (vis[k], vis[k + 1]);
            if is_card(i) || is_card(j) {
                s
            } else if bg_of(i) == bg_of(j) {
                -s
            } else {
                0
            }
        })
        .collect();
    // o primeiro pane sem card com a cor do rail recua S por baixo dele (P7)
    let rail_gap = if rail_w > 0 && !is_card(vis[0]) && bg_of(vis[0]) == cfg.rail_bg { -s } else { 0 };
    let inset_l = if is_card(vis[0]) && rail_w == 0 { s } else { rail_gap };
    let inset_r = if is_card(vis[n - 1]) { s } else { 0 };
    let frs: Vec<i32> = vis.iter().map(|i| decl(*i).fr.max(1)).collect();
    let tot: i32 = frs.iter().sum();
    let free = w - rail_w - inset_l - inset_r - gaps.iter().sum::<i32>();
    let mut x = rail_w + inset_l;
    let mut cols: Vec<[i32; 2]> = Vec::with_capacity(n);
    for (k, f) in frs.iter().enumerate() {
        let cw = (2 * free * f + tot) / (2 * tot);
        cols.push([x, cw]);
        x += cw + gaps.get(k).copied().unwrap_or(0);
    }
    cols[n - 1][1] = w - inset_r - cols[n - 1][0];

    // topo de uma linha numa coluna: dentro do card, desce o S do card (C6). Palpite: o card fica a S do topo da área
    // dos panes também abaixo do cromo (Q24)
    let card_top = app_top + s;
    let above = |r: usize| row_h[..r].iter().sum::<i32>();
    let row_y = |r: usize, k: usize| if is_card(vis[k]) { card_top } else { app_top } + above(r);
    let rows_in = |k: usize| bars.iter().filter(|b| b.c == k).map(|b| b.r + 1).max().unwrap_or(0);
    // o pane sem card por onde passa uma appbar de fora do card ganha padding de S em cima (P3)
    let bar_over = |k: usize| bars.iter().any(|b| b.c <= k && k < b.c + b.span);

    // panes (P3, C1 a C5): o corpo tem padding de S nos lados e embaixo; em cima, no card e onde passa appbar
    let panes: Vec<Pane> = vis
        .iter()
        .enumerate()
        .map(|(k, &i)| {
            let ([cx, cw], bg) = (cols[k], bg_of(i));
            if is_card(i) {
                let (top, bot) = (card_top, h - s);
                let ct = top + above(rows_in(k)) + s;
                return Pane { i, kind: Kind::Card, bg, col: [cx, cw], rect: [cx, top, cx + cw, bot], content: [cx + s, ct, cx + cw - s, bot - s] };
            }
            // card em tela pequena: o card some, e o corpo fica com o padding de S em todos os lados (C5)
            let plain = bg == Bg::Card;
            let ct = app_top + sum_h + if plain || bar_over(k) { s } else { 0 };
            let kind = match bg {
                Bg::Card => Kind::Plain,
                Bg::Transparent => Kind::Transparent,
                Bg::Color(_) => Kind::Fill,
            };
            // a cor sobe por trás das appbars (P5)
            Pane { i, kind, bg, col: [cx, cw], rect: [cx, app_top, cx + cw, h], content: [cx + s, ct, cx + cw - s, h - s] }
        })
        .collect();

    // appbars: alinhadas às colunas, com padding de S nos lados (A11); os botões da janela empurram o conteúdo (A4),
    // mas o fundo ocupa o pane inteiro. A cor da appbar fora do card vale para a linha inteira (A10)
    let mut bands: Vec<(Rect, u32)> = Vec::new();
    for b in &mut bars {
        let (p0, p1) = (panes[b.c], panes[b.c + b.span - 1]);
        b.in_card = p0.kind == Kind::Card;
        let (x1, right) = (p0.col[0], p1.col[0] + p1.col[1]);
        let (by, bh) = (row_y(b.r, b.c), row_h[b.r]);
        let mut x2 = right;
        if chrome.is_empty() && by < h0 && x2 > cap_x {
            x2 = cap_x;
            b.pad[1] = 8;
        }
        b.rect = [x1, by, x2, by + bh];
        b.bg = [x1, by, right, by + bh];
        if let Some(color) = b.color
            && !b.in_card
            && !bands.iter().any(|(r, _)| r[1] == by)
        {
            bands.push((rect(0, by, w, bh), color));
        }
    }

    let rail_rect = if rail_w > 0 { rect(0, app_top, rail_w, h - app_top) } else { [0; 4] };
    Layout { w, h, s, compact, rail, rail_w, rail_rect, rail_gap, toggle, chrome, row_h, app_top, sum_h, h0, cap_h, bw, cap_x, gaps, panes, bars, bands }
}
