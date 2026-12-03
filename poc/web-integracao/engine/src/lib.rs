//! POC: motor mínimo dirigido por custom elements.
//!
//! O host (JS) espelha a árvore do DOM aqui: cria um nó por elemento, define propriedades e texto, e pede um frame.
//! O motor faz o layout, devolve a geometria de cada nó (o host posiciona o elemento por cima do canvas) e uma
//! display list (o host pinta no Canvas2D). Sem dependências, sem `wasm-bindgen`: só `extern "C"`.

use core::cell::UnsafeCell;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// Largura de um trecho de texto (UTF-16) no estilo dado. O host mede com `measureText` e guarda em cache.
    fn measure(ptr: *const u16, len: u32, style: u32) -> f32;
}
#[cfg(not(target_arch = "wasm32"))]
unsafe fn measure(_ptr: *const u16, len: u32, style: u32) -> f32 {
    len as f32 * STYLES[style as usize].0 * 0.5
}

// Tipos de nó (o host usa os mesmos números).
const K_APP: u8 = 1;
const K_COLUMN: u8 = 2;
const K_ROW: u8 = 3;
const K_TEXT: u8 = 4;
const K_BUTTON: u8 = 5;
const K_CARD: u8 = 6;
const K_CHECKBOX: u8 = 7;
const K_FIELD: u8 = 8;
const K_VLIST: u8 = 9;
const K_ITEM: u8 = 10;

// Propriedades numéricas (NaN = não definida).
const P_GAP: usize = 0;
const P_PAD: usize = 1;
const P_GROW: usize = 2;
const P_SLOT: usize = 3; // 0 padrão, 1 title, 2 actions
const P_VARIANT: usize = 4; // 0 filled, 1 outlined, 2 text
const P_CHECKED: usize = 5;
const P_DISABLED: usize = 6;
const P_COUNT: usize = 7;
const P_ITEM_H: usize = 8;
const P_SCROLL: usize = 9;
const P_INDEX: usize = 10;
const P_WIDTH: usize = 11;
const P_HEIGHT: usize = 12;
const P_ALIGN: usize = 13; // 0 padrão do tipo, 1 start, 2 center, 3 end, 4 stretch
const P_HAS_VALUE: usize = 14;
const P_SIZE: usize = 15; // 0 body, 1 title, 2 label
const P_JUSTIFY: usize = 16; // 0 start, 1 end, 2 space-between
const NPROPS: usize = 17;

const S_HOVER: u32 = 1;
const S_PRESSED: u32 = 2;
const S_FOCUS: u32 = 4;

// Estilos de texto: (tamanho, altura da linha). O host tem a mesma tabela para montar a fonte.
const STYLES: [(f32, f32); 5] = [(14.0, 20.0), (22.0, 28.0), (12.0, 16.0), (14.0, 20.0), (16.0, 24.0)];
const ST_BUTTON: u32 = 3;
const ST_FIELD: u32 = 4;

// Cores do tema.
const C_PRIMARY: usize = 0;
const C_ON_PRIMARY: usize = 1;
const C_SURFACE: usize = 2;
const C_ON_SURFACE: usize = 3;
const C_CONTAINER: usize = 4;
const C_OUTLINE: usize = 5;

// Operações da display list (palavras de 32 bits; números em f32, cores em 0xRRGGBBAA).
const OP_RRECT: u32 = 1; // x y w h r cor
const OP_STROKE: u32 = 2; // x y w h r espessura cor
const OP_TEXT: u32 = 3; // x y(base) nó início tamanho estilo cor
const OP_CLIP_PUSH: u32 = 4; // x y w h
const OP_CLIP_POP: u32 = 5;
const OP_CHECK: u32 = 6; // x y lado cor
const OP_CIRCLE: u32 = 7; // cx cy r cor

struct Line {
    start: u32,
    len: u32,
    width: f32,
}

struct Node {
    kind: u8,
    alive: bool,
    parent: u32,
    kids: Vec<u32>,
    text: Vec<u16>,
    text_ver: u32,
    props: [f32; NPROPS],
    state: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    sent: [f32; 4],
    lines: Vec<Line>,
    wrap_key: (u32, f32, u32),
    layer: f32,
    /// Fundo e raio vindos das variáveis CSS do elemento (`--uui-bg`, `--uui-radius`); `None`/NaN = o do tema.
    bg: Option<u32>,
    radius: f32,
}

impl Node {
    fn new(kind: u8) -> Node {
        Node {
            kind,
            alive: true,
            parent: 0,
            kids: Vec::new(),
            text: Vec::new(),
            text_ver: 1,
            props: [f32::NAN; NPROPS],
            state: 0,
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            sent: [f32::NAN; 4],
            lines: Vec::new(),
            wrap_key: (u32::MAX, 0.0, 0),
            layer: 0.0,
            bg: None,
            radius: f32::NAN,
        }
    }
}

struct Engine {
    nodes: Vec<Node>,
    free: Vec<u32>,
    scratch: Vec<u16>,
    dl: Vec<u32>,
    geom: Vec<f32>,
    colors: [u32; 6],
    last_time: f64,
    dt: f32,
    animating: bool,
    /// Retângulo visível (x0, y0, x1, y1): o que cai fora não entra na display list.
    clip: [f32; 4],
}

struct Global(UnsafeCell<Option<Engine>>);
// O Wasm aqui tem uma thread só.
unsafe impl Sync for Global {}
static ENGINE: Global = Global(UnsafeCell::new(None));

fn engine() -> &'static mut Engine {
    let slot = unsafe { &mut *ENGINE.0.get() };
    slot.get_or_insert_with(|| Engine {
        nodes: vec![Node::new(0)],
        free: Vec::new(),
        scratch: Vec::new(),
        dl: Vec::new(),
        geom: Vec::new(),
        colors: [0x6750A4FF, 0xFFFFFFFF, 0xFEF7FFFF, 0x1D1B20FF, 0xF3EDF7FF, 0x79747EFF],
        last_time: 0.0,
        dt: 0.0,
        animating: false,
        clip: [0.0; 4],
    })
}

fn with_alpha(color: u32, alpha: f32) -> u32 {
    let a = ((color & 0xFF) as f32 * alpha.clamp(0.0, 1.0)) as u32;
    (color & 0xFFFF_FF00) | a.min(255)
}

impl Engine {
    fn ok(&self, id: u32) -> bool {
        id != 0 && (id as usize) < self.nodes.len() && self.nodes[id as usize].alive
    }

    fn prop(&self, id: u32, p: usize, default: f32) -> f32 {
        let v = self.nodes[id as usize].props[p];
        if v.is_nan() { default } else { v }
    }

    fn detach(&mut self, id: u32) {
        let parent = self.nodes[id as usize].parent;
        if parent != 0 {
            self.nodes[parent as usize].kids.retain(|&k| k != id);
            self.nodes[id as usize].parent = 0;
        }
        self.nodes[id as usize].sent = [f32::NAN; 4];
    }

    fn measure(&self, id: u32, start: u32, len: u32, style: u32) -> f32 {
        if len == 0 {
            return 0.0;
        }
        let text = &self.nodes[id as usize].text;
        unsafe { measure(text.as_ptr().add(start as usize), len, style) }
    }

    /// Quebra o texto do nó em linhas que caibam em `max_w` (quebra só em espaço; o host já normalizou os espaços).
    fn wrap(&mut self, id: u32, style: u32, max_w: f32) {
        let key = (style, max_w, self.nodes[id as usize].text_ver);
        if self.nodes[id as usize].wrap_key == key {
            return;
        }
        let total = self.nodes[id as usize].text.len() as u32;
        let space_w = if total > 0 { self.space_width(style) } else { 0.0 };
        let mut lines: Vec<Line> = Vec::new();
        let (mut cur_start, mut cur_len, mut cur_w) = (0u32, 0u32, 0.0f32);
        let mut i = 0u32;
        while i < total {
            let mut j = i;
            while j < total && self.nodes[id as usize].text[j as usize] != 0x20 {
                j += 1;
            }
            if j > i {
                let ww = self.measure(id, i, j - i, style);
                if cur_len == 0 {
                    (cur_start, cur_len, cur_w) = (i, j - i, ww);
                } else if cur_w + space_w + ww <= max_w {
                    cur_len = j - cur_start;
                    cur_w += space_w + ww;
                } else {
                    lines.push(Line { start: cur_start, len: cur_len, width: cur_w });
                    (cur_start, cur_len, cur_w) = (i, j - i, ww);
                }
            }
            i = j + 1;
        }
        if cur_len > 0 {
            lines.push(Line { start: cur_start, len: cur_len, width: cur_w });
        }
        let n = &mut self.nodes[id as usize];
        n.lines = lines;
        n.wrap_key = key;
    }

    fn space_width(&self, style: u32) -> f32 {
        static SPACE: [u16; 1] = [0x20];
        unsafe { measure(SPACE.as_ptr(), 1, style) }
    }

    fn text_extent(&self, id: u32) -> (f32, usize) {
        let n = &self.nodes[id as usize];
        let w = n.lines.iter().fold(0.0f32, |m, l| m.max(l.width));
        (w, n.lines.len())
    }

    fn text_style(&self, id: u32) -> u32 {
        (self.prop(id, P_SIZE, 0.0) as u32).min(2)
    }

    /// Layout de um nó: recebe a largura disponível, se ela é obrigatória (`tight`) e uma altura fixa (< 0 = livre).
    /// Grava `w`/`h` no nó e posiciona os filhos em relação a ele.
    fn layout(&mut self, id: u32, mut max_w: f32, mut tight: bool, fixed_h: f32) -> (f32, f32) {
        let fixed_w = self.prop(id, P_WIDTH, -1.0);
        if fixed_w >= 0.0 {
            max_w = max_w.min(fixed_w);
            tight = true;
        }
        let kind = self.nodes[id as usize].kind;
        let (w, h) = match kind {
            K_TEXT => {
                let style = self.text_style(id);
                self.wrap(id, style, max_w);
                let (lw, count) = self.text_extent(id);
                (if tight { max_w } else { lw.min(max_w) }, count.max(1) as f32 * STYLES[style as usize].1)
            }
            K_BUTTON => {
                self.wrap(id, ST_BUTTON, f32::MAX);
                let (lw, _) = self.text_extent(id);
                (if tight { max_w } else { (lw + 48.0).min(max_w) }, 40.0)
            }
            K_CHECKBOX => {
                self.wrap(id, 0, (max_w - 48.0).max(0.0));
                let (lw, count) = self.text_extent(id);
                (if tight { max_w } else { (lw + 48.0).min(max_w) }, (count as f32 * 20.0).max(40.0))
            }
            K_FIELD => {
                self.wrap(id, ST_FIELD, f32::MAX);
                (if tight { max_w } else { max_w.min(280.0) }, 56.0)
            }
            K_VLIST => {
                let h = if fixed_h >= 0.0 { fixed_h } else { self.prop(id, P_HEIGHT, 240.0) };
                let item_h = self.prop(id, P_ITEM_H, 48.0);
                let count = self.prop(id, P_COUNT, 0.0);
                let scroll = self.prop(id, P_SCROLL, 0.0).clamp(0.0, (count * item_h - h).max(0.0));
                self.nodes[id as usize].props[P_SCROLL] = scroll;
                for kid in self.nodes[id as usize].kids.clone() {
                    let index = self.prop(kid, P_INDEX, 0.0);
                    self.layout(kid, max_w, true, item_h);
                    let k = &mut self.nodes[kid as usize];
                    k.x = 0.0;
                    k.y = index * item_h - scroll;
                }
                (max_w, h)
            }
            K_CARD => self.layout_card(id, max_w, tight),
            K_ROW | K_ITEM => self.layout_row(id, max_w, tight, fixed_h),
            _ => self.layout_column(id, max_w, tight, fixed_h),
        };
        let n = &mut self.nodes[id as usize];
        n.w = w;
        n.h = h;
        (w, h)
    }

    fn layout_row(&mut self, id: u32, max_w: f32, tight: bool, fixed_h: f32) -> (f32, f32) {
        let is_item = self.nodes[id as usize].kind == K_ITEM;
        let pad = self.prop(id, P_PAD, if is_item { 16.0 } else { 0.0 });
        let gap = self.prop(id, P_GAP, if is_item { 16.0 } else { 8.0 });
        let kids = self.nodes[id as usize].kids.clone();
        let inner_w = (max_w - 2.0 * pad).max(0.0);
        let gaps = gap * kids.len().saturating_sub(1) as f32;
        let mut used = 0.0f32;
        let mut grow_sum = 0.0f32;
        for &k in &kids {
            let g = self.prop(k, P_GROW, 0.0);
            if g > 0.0 {
                grow_sum += g;
            } else {
                used += self.layout(k, (inner_w - gaps - used).max(0.0), false, -1.0).0;
            }
        }
        let rest = (inner_w - gaps - used).max(0.0);
        for &k in &kids {
            let g = self.prop(k, P_GROW, 0.0);
            if g > 0.0 {
                self.layout(k, rest * g / grow_sum, true, -1.0);
            }
        }
        let content_w: f32 = kids.iter().map(|&k| self.nodes[k as usize].w).sum::<f32>() + gaps;
        let content_h = kids.iter().fold(0.0f32, |m, &k| m.max(self.nodes[k as usize].h));
        let w = if tight { max_w } else { (content_w + 2.0 * pad).min(max_w) };
        let h = if fixed_h >= 0.0 { fixed_h } else { content_h + 2.0 * pad };
        let free = (w - 2.0 * pad - content_w).max(0.0);
        let justify = self.prop(id, P_JUSTIFY, 0.0) as u32;
        let (mut x, between) = match justify {
            1 => (pad + free, 0.0),
            2 if kids.len() > 1 => (pad, free / (kids.len() - 1) as f32),
            _ => (pad, 0.0),
        };
        let align = self.prop(id, P_ALIGN, 2.0) as u32;
        for &k in &kids {
            let kh = self.nodes[k as usize].h;
            let y = match align {
                1 => pad,
                3 => h - pad - kh,
                _ => (h - kh) / 2.0,
            };
            let n = &mut self.nodes[k as usize];
            n.x = x;
            n.y = y;
            x += n.w + gap + between;
        }
        (w, h)
    }

    fn layout_column(&mut self, id: u32, max_w: f32, tight: bool, fixed_h: f32) -> (f32, f32) {
        let is_app = self.nodes[id as usize].kind == K_APP;
        let pad = self.prop(id, P_PAD, if is_app { 16.0 } else { 0.0 });
        let gap = self.prop(id, P_GAP, 8.0);
        let align = self.prop(id, P_ALIGN, 4.0) as u32;
        let stretch = align == 4 || align == 0;
        let kids = self.nodes[id as usize].kids.clone();
        let inner_w = (max_w - 2.0 * pad).max(0.0);
        let gaps = gap * kids.len().saturating_sub(1) as f32;
        let mut used = 0.0f32;
        let mut grow_sum = 0.0f32;
        for &k in &kids {
            let g = self.prop(k, P_GROW, 0.0);
            if g > 0.0 && fixed_h >= 0.0 {
                grow_sum += g;
            } else {
                used += self.layout(k, inner_w, stretch, -1.0).1;
            }
        }
        if grow_sum > 0.0 {
            let rest = (fixed_h - 2.0 * pad - gaps - used).max(0.0);
            for &k in &kids {
                let g = self.prop(k, P_GROW, 0.0);
                if g > 0.0 {
                    used += self.layout(k, inner_w, stretch, rest * g / grow_sum).1;
                }
            }
        }
        let content_w = kids.iter().fold(0.0f32, |m, &k| m.max(self.nodes[k as usize].w));
        let w = if tight { max_w } else { (content_w + 2.0 * pad).min(max_w) };
        let h = if fixed_h >= 0.0 { fixed_h } else { used + gaps + 2.0 * pad };
        let mut y = pad;
        for &k in &kids {
            let kw = self.nodes[k as usize].w;
            let x = match align {
                2 => (w - kw) / 2.0,
                3 => w - pad - kw,
                _ => pad,
            };
            let n = &mut self.nodes[k as usize];
            n.x = x;
            n.y = y;
            y += n.h + gap;
        }
        (w, h)
    }

    /// Cartão: os filhos com `slot="title"` vão em cima, os sem slot no meio e os com `slot="actions"` numa linha
    /// alinhada à direita no fim, qualquer que seja a ordem em que aparecem no DOM.
    fn layout_card(&mut self, id: u32, max_w: f32, tight: bool) -> (f32, f32) {
        let pad = self.prop(id, P_PAD, 16.0);
        let gap = self.prop(id, P_GAP, 8.0);
        let kids = self.nodes[id as usize].kids.clone();
        let inner_w = (max_w - 2.0 * pad).max(0.0);
        let mut y = pad;
        let mut content_w = 0.0f32;
        for slot in [1.0f32, 0.0] {
            for &k in &kids {
                if self.prop(k, P_SLOT, 0.0) != slot {
                    continue;
                }
                let (kw, kh) = self.layout(k, inner_w, true, -1.0);
                let n = &mut self.nodes[k as usize];
                n.x = pad;
                n.y = y;
                y += kh + gap;
                content_w = content_w.max(kw);
            }
        }
        let actions: Vec<u32> = kids.iter().copied().filter(|&k| self.prop(k, P_SLOT, 0.0) == 2.0).collect();
        let w = if tight { max_w } else { (content_w + 2.0 * pad).min(max_w) };
        if actions.is_empty() {
            return (w, y - gap + pad);
        }
        let mut total = gap * (actions.len() - 1) as f32;
        let mut row_h = 0.0f32;
        for &k in &actions {
            let (kw, kh) = self.layout(k, inner_w, false, -1.0);
            total += kw;
            row_h = row_h.max(kh);
        }
        let mut x = (w - pad - total).max(pad);
        for &k in &actions {
            let n = &mut self.nodes[k as usize];
            n.x = x;
            n.y = y + (row_h - n.h) / 2.0;
            x += n.w + gap;
        }
        (w, y + row_h + pad)
    }

    fn f(&mut self, v: f32) {
        self.dl.push(v.to_bits());
    }

    fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
        self.dl.push(OP_RRECT);
        for v in [x, y, w, h, r] {
            self.f(v);
        }
        self.dl.push(color);
    }

    fn stroke(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, color: u32) {
        self.dl.push(OP_STROKE);
        for v in [x, y, w, h, r, width] {
            self.f(v);
        }
        self.dl.push(color);
    }

    fn text_lines(&mut self, id: u32, x: f32, y: f32, style: u32, color: u32) {
        let (size, line_h) = STYLES[style as usize];
        for i in 0..self.nodes[id as usize].lines.len() {
            let (start, len) = {
                let l = &self.nodes[id as usize].lines[i];
                (l.start, l.len)
            };
            self.dl.push(OP_TEXT);
            self.f(x);
            self.f(y + i as f32 * line_h + (line_h - size) / 2.0 + size * 0.82);
            self.dl.extend_from_slice(&[id, start, len, style, color]);
        }
    }

    /// Camada de estado (hover/pressionado): o alfa anda até o alvo em ~150 ms, o que mantém o laço de frames vivo.
    fn state_layer(&mut self, id: u32) -> f32 {
        let n = &self.nodes[id as usize];
        let disabled = n.props[P_DISABLED] > 0.0;
        let target = if disabled {
            0.0
        } else if n.state & S_PRESSED != 0 {
            0.16
        } else if n.state & S_HOVER != 0 {
            0.08
        } else {
            0.0
        };
        let step = self.dt / 150.0 * 0.16;
        let cur = n.layer;
        let next = if (target - cur).abs() <= step { target } else if target > cur { cur + step } else { cur - step };
        if next != target {
            self.animating = true;
        }
        self.nodes[id as usize].layer = next;
        next
    }

    fn paint(&mut self, id: u32, ox: f32, oy: f32) {
        let (kind, x, y, w, h, state) = {
            let n = &self.nodes[id as usize];
            (n.kind, ox + n.x, oy + n.y, n.w, n.h, n.state)
        };
        {
            let n = &mut self.nodes[id as usize];
            let now = [n.x, n.y, n.w, n.h];
            if now != n.sent {
                n.sent = now;
                self.geom.extend_from_slice(&[id as f32, now[0], now[1], now[2], now[3]]);
            }
        }
        // Corte: um nó fora do retângulo visível não gera desenho (a folga cobre o anel de foco). A geometria e os
        // filhos continuam sendo processados.
        let visible = x + w + 8.0 >= self.clip[0] && y + h + 8.0 >= self.clip[1] && x - 8.0 <= self.clip[2] && y - 8.0 <= self.clip[3];
        let mark = self.dl.len();
        let bg = self.nodes[id as usize].bg;
        let radius = self.nodes[id as usize].radius;
        let r_or = |default: f32| if radius.is_nan() { default } else { radius };
        let c = self.colors;
        let disabled = self.prop(id, P_DISABLED, 0.0) > 0.0;
        let fade = if disabled { 0.38 } else { 1.0 };
        match kind {
            K_APP => self.rrect(x, y, w, h, 0.0, c[C_SURFACE]),
            K_CARD => self.rrect(x, y, w, h, r_or(12.0), bg.unwrap_or(c[C_CONTAINER])),
            K_TEXT => {
                let style = self.text_style(id);
                self.text_lines(id, x, y, style, c[C_ON_SURFACE]);
            }
            K_BUTTON => {
                let variant = self.prop(id, P_VARIANT, 0.0) as u32;
                let layer = self.state_layer(id);
                let ink = if variant == 0 { c[C_ON_PRIMARY] } else { c[C_PRIMARY] };
                let r = r_or(20.0);
                let fill = bg.or(if variant == 0 { Some(c[C_PRIMARY]) } else { None });
                if let Some(fill) = fill {
                    self.rrect(x, y, w, h, r, if disabled { with_alpha(fill, 0.12) } else { fill });
                }
                if variant == 1 {
                    self.stroke(x + 0.5, y + 0.5, w - 1.0, h - 1.0, r, 1.0, with_alpha(c[C_OUTLINE], fade));
                }
                if layer > 0.0 {
                    self.rrect(x, y, w, h, r, with_alpha(ink, layer));
                }
                let (lw, _) = self.text_extent(id);
                let ink = if disabled { with_alpha(c[C_ON_SURFACE], 0.38) } else { ink };
                self.text_lines(id, x + (w - lw) / 2.0, y + 10.0, ST_BUTTON, ink);
                if state & S_FOCUS != 0 {
                    self.stroke(x - 3.0, y - 3.0, w + 6.0, h + 6.0, r + 3.0, 2.0, c[C_PRIMARY]);
                }
            }
            K_CHECKBOX => {
                let layer = self.state_layer(id);
                let checked = self.prop(id, P_CHECKED, 0.0) > 0.0;
                let (cx, cy) = (x + 20.0, y + h / 2.0);
                if layer > 0.0 {
                    self.dl.push(OP_CIRCLE);
                    for v in [cx, cy, 20.0] {
                        self.f(v);
                    }
                    self.dl.push(with_alpha(if checked { c[C_PRIMARY] } else { c[C_ON_SURFACE] }, layer));
                }
                if checked {
                    self.rrect(cx - 9.0, cy - 9.0, 18.0, 18.0, r_or(2.0), with_alpha(bg.unwrap_or(c[C_PRIMARY]), fade));
                    self.dl.push(OP_CHECK);
                    for v in [cx - 9.0, cy - 9.0, 18.0] {
                        self.f(v);
                    }
                    self.dl.push(c[C_ON_PRIMARY]);
                } else {
                    self.stroke(cx - 8.0, cy - 8.0, 16.0, 16.0, r_or(2.0), 2.0, with_alpha(c[C_ON_SURFACE], fade * 0.8));
                }
                let count = self.nodes[id as usize].lines.len() as f32;
                self.text_lines(id, x + 48.0, y + (h - count * 20.0) / 2.0, 0, with_alpha(c[C_ON_SURFACE], fade));
                if state & S_FOCUS != 0 {
                    self.stroke(cx - 13.0, cy - 13.0, 26.0, 26.0, 6.0, 2.0, c[C_PRIMARY]);
                }
            }
            K_FIELD => {
                let focus = state & S_FOCUS != 0;
                let line = if focus { c[C_PRIMARY] } else { c[C_OUTLINE] };
                let lw = if focus { 2.0 } else { 1.0 };
                self.stroke(x + lw / 2.0, y + lw / 2.0, w - lw, h - lw, 4.0, lw, line);
                if focus || self.prop(id, P_HAS_VALUE, 0.0) > 0.0 {
                    // Rótulo flutuando sobre a borda: mede no estilo pequeno e apaga a borda atrás dele.
                    let total = self.nodes[id as usize].text.len() as u32;
                    let label_w = self.measure(id, 0, total, 2);
                    self.rrect(x + 12.0, y - 2.0, label_w + 8.0, 6.0, 0.0, c[C_SURFACE]);
                    if total > 0 {
                        self.dl.push(OP_TEXT);
                        self.f(x + 16.0);
                        self.f(y + 4.0);
                        self.dl.extend_from_slice(&[id, 0, total, 2, line]);
                    }
                } else {
                    self.text_lines(id, x + 16.0, y + 16.0, ST_FIELD, with_alpha(c[C_ON_SURFACE], 0.7));
                }
            }
            K_ITEM => {
                let layer = self.state_layer(id);
                if layer > 0.0 {
                    self.rrect(x, y, w, h, 0.0, with_alpha(c[C_ON_SURFACE], layer));
                }
                self.rrect(x, y + h - 1.0, w, 1.0, 0.0, with_alpha(c[C_OUTLINE], 0.3));
            }
            _ => {}
        }
        if !visible {
            self.dl.truncate(mark);
        }
        let outer = self.clip;
        if kind == K_VLIST {
            self.clip = [x.max(outer[0]), y.max(outer[1]), (x + w).min(outer[2]), (y + h).min(outer[3])];
            self.dl.push(OP_CLIP_PUSH);
            for v in [x, y, w, h] {
                self.f(v);
            }
            self.stroke(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 4.0, 1.0, with_alpha(c[C_OUTLINE], 0.5));
        }
        for kid in self.nodes[id as usize].kids.clone() {
            self.paint(kid, x, y);
        }
        if kind == K_VLIST {
            let total = self.prop(id, P_COUNT, 0.0) * self.prop(id, P_ITEM_H, 48.0);
            if total > h && h > 0.0 {
                let thumb = (h * h / total).max(24.0);
                let pos = self.prop(id, P_SCROLL, 0.0) / (total - h) * (h - thumb);
                self.rrect(x + w - 8.0, y + pos, 6.0, thumb, 3.0, with_alpha(c[C_ON_SURFACE], 0.4));
            }
            self.dl.push(OP_CLIP_POP);
            self.clip = outer;
        }
    }
}

// ------------------------------------------------------------------------------------------------ interface com o host

#[unsafe(no_mangle)]
pub extern "C" fn node_create(kind: u32) -> u32 {
    let e = engine();
    let node = Node::new(kind as u8);
    if let Some(id) = e.free.pop() {
        e.nodes[id as usize] = node;
        id
    } else {
        e.nodes.push(node);
        (e.nodes.len() - 1) as u32
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn node_free(id: u32) {
    let e = engine();
    if !e.ok(id) {
        return;
    }
    e.detach(id);
    for kid in core::mem::take(&mut e.nodes[id as usize].kids) {
        e.nodes[kid as usize].parent = 0;
    }
    e.nodes[id as usize] = Node::new(0);
    e.nodes[id as usize].alive = false;
    e.free.push(id);
}

#[unsafe(no_mangle)]
pub extern "C" fn node_detach(id: u32) {
    let e = engine();
    if e.ok(id) {
        e.detach(id);
    }
}

/// Põe `child` em `parent` na posição `index` (o host calcula a posição pela ordem do documento).
#[unsafe(no_mangle)]
pub extern "C" fn node_insert(parent: u32, child: u32, index: u32) {
    let e = engine();
    if !e.ok(parent) || !e.ok(child) || parent == child {
        return;
    }
    e.detach(child);
    let kids = &mut e.nodes[parent as usize].kids;
    let at = (index as usize).min(kids.len());
    kids.insert(at, child);
    e.nodes[child as usize].parent = parent;
}

/// Área de rascunho para o host escrever um texto em UTF-16 antes de chamar `node_text`.
#[unsafe(no_mangle)]
pub extern "C" fn text_buf(len: u32) -> *mut u16 {
    let e = engine();
    e.scratch.clear();
    e.scratch.resize(len as usize, 0);
    e.scratch.as_mut_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn node_text(id: u32, len: u32) {
    let e = engine();
    if !e.ok(id) {
        return;
    }
    let len = (len as usize).min(e.scratch.len());
    let n = &mut e.nodes[id as usize];
    n.text.clear();
    n.text.extend_from_slice(&e.scratch[..len]);
    n.text_ver = n.text_ver.wrapping_add(1);
}

#[unsafe(no_mangle)]
pub extern "C" fn node_prop(id: u32, prop: u32, value: f32) {
    let e = engine();
    if e.ok(id) && (prop as usize) < NPROPS {
        e.nodes[id as usize].props[prop as usize] = value;
    }
}

/// Fundo e raio lidos das variáveis CSS do elemento. `has_bg` = 0 e `radius` NaN voltam ao padrão do tema.
#[unsafe(no_mangle)]
pub extern "C" fn node_style(id: u32, has_bg: u32, bg: u32, radius: f32) {
    let e = engine();
    if e.ok(id) {
        let n = &mut e.nodes[id as usize];
        n.bg = if has_bg != 0 { Some(bg) } else { None };
        n.radius = radius;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn node_get(id: u32, prop: u32) -> f32 {
    let e = engine();
    if e.ok(id) && (prop as usize) < NPROPS { e.nodes[id as usize].props[prop as usize] } else { f32::NAN }
}

#[unsafe(no_mangle)]
pub extern "C" fn node_state(id: u32, mask: u32, on: u32) {
    let e = engine();
    if e.ok(id) {
        let n = &mut e.nodes[id as usize];
        n.state = if on != 0 { n.state | mask } else { n.state & !mask };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn theme_color(index: u32, rgba: u32) {
    let e = engine();
    if (index as usize) < e.colors.len() {
        e.colors[index as usize] = rgba;
    }
}

/// Faz o layout e a pintura da árvore de `root`. `height` < 0 = a altura segue o conteúdo. Devolve 1 se há animação
/// em andamento (o host pede outro frame).
#[unsafe(no_mangle)]
pub extern "C" fn frame(root: u32, width: f32, height: f32, time_ms: f64) -> u32 {
    let e = engine();
    if !e.ok(root) {
        return 0;
    }
    e.dt = if e.last_time > 0.0 { ((time_ms - e.last_time) as f32).clamp(0.0, 100.0) } else { 16.0 };
    e.last_time = time_ms;
    e.animating = false;
    e.dl.clear();
    e.geom.clear();
    e.layout(root, width, true, height);
    {
        let n = &mut e.nodes[root as usize];
        n.x = 0.0;
        n.y = 0.0;
    }
    e.clip = [0.0, 0.0, width, if height < 0.0 { f32::INFINITY } else { height }];
    e.paint(root, 0.0, 0.0);
    if !e.animating {
        e.last_time = 0.0;
    }
    e.animating as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn dl_ptr() -> *const u32 {
    engine().dl.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn dl_len() -> u32 {
    engine().dl.len() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_ptr() -> *const f32 {
    engine().geom.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_len() -> u32 {
    engine().geom.len() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn node_height(id: u32) -> f32 {
    let e = engine();
    if e.ok(id) { e.nodes[id as usize].h } else { 0.0 }
}
