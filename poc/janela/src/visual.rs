//! O visual dos controles: porte de `personality/win16/src/user/visual.rs` do UniversalBox, com o desenho indo para
//! o `Canvas` em vez do GDI do convidado. A lógica de cada controle é uma só; o desenho muda com o visual escolhido:
//! o do host (`Native`) ou o de uma versão do Windows (3.11, 9x, 10/11).
//!
//! Tudo desenho nosso, do zero (sem bitmaps, temas ou recursos de ninguém): só as ideias gerais de cada época (relevo
//! cinza do 9x, botões planos do 10...).
use crate::canvas::{Canvas, Rect};

pub const COLOR_ACTIVECAPTION: usize = 2;
pub const COLOR_INACTIVECAPTION: usize = 3;
pub const COLOR_WINDOW: usize = 5;
pub const COLOR_WINDOWFRAME: usize = 6;
pub const COLOR_WINDOWTEXT: usize = 8;
pub const COLOR_CAPTIONTEXT: usize = 9;
pub const COLOR_ACTIVEBORDER: usize = 10;
pub const COLOR_INACTIVEBORDER: usize = 11;
pub const COLOR_HIGHLIGHT: usize = 13;
pub const COLOR_HIGHLIGHTTEXT: usize = 14;
pub const COLOR_BTNFACE: usize = 15;
pub const COLOR_BTNSHADOW: usize = 16;
pub const COLOR_GRAYTEXT: usize = 17;
pub const COLOR_BTNTEXT: usize = 18;
pub const COLOR_INACTIVECAPTIONTEXT: usize = 19;
pub const COLOR_BTNHIGHLIGHT: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Visual {
    /// O do host: o desenho plano do 10/11 com as cores do sistema do host.
    #[default]
    Native,
    W311,
    W9x,
    W10,
    /// O Material Design 3 (`m3`). Os controles que ainda só têm o desenho dos visuais de versão saem com o do 10/11.
    Material,
}

impl Visual {
    pub fn name(self) -> &'static str {
        match self {
            Visual::Native => "nativo",
            Visual::W311 => "3.11",
            Visual::W9x => "9x",
            Visual::W10 => "10/11",
            Visual::Material => "material",
        }
    }

    pub fn next(self) -> Visual {
        match self {
            Visual::W311 => Visual::W9x,
            Visual::W9x => Visual::W10,
            Visual::W10 => Visual::Native,
            Visual::Native => Visual::Material,
            Visual::Material => Visual::W311,
        }
    }

    /// O desenho que de fato se usa.
    pub fn painter(self) -> Visual {
        match self {
            Visual::Native | Visual::W10 | Visual::Material => Visual::W10,
            v => v,
        }
    }

    /// As cores padrão do sistema de cada visual de versão (COLORREF, índices COLOR_0..20). As do 3.11 são as da
    /// especificação do box (w311, T-07); as outras, as padrão públicas. O nativo pega as do host.
    pub fn palette(self) -> Option<[u32; 21]> {
        match self {
            Visual::W311 => Some([
                0xC0C0C0, 0xC0C0C0, 0x800000, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF, 0x000000, 0x000000, 0x000000, 0xFFFFFF, 0xC0C0C0, 0xC0C0C0, 0xFFFFFF, 0x800000, 0xFFFFFF, 0xC0C0C0, 0x808080, 0x808080, 0x000000, 0x000000, 0xFFFFFF,
            ]),
            Visual::W9x => Some([
                0xC0C0C0, 0x808000, 0x800000, 0x808080, 0xC0C0C0, 0xFFFFFF, 0x000000, 0x000000, 0x000000, 0xFFFFFF, 0xC0C0C0, 0xC0C0C0, 0x808080, 0x800000, 0xFFFFFF, 0xC0C0C0, 0x808080, 0x808080, 0x000000, 0xC0C0C0, 0xFFFFFF,
            ]),
            Visual::W10 => Some([
                0xC8C8C8, 0x000000, 0xD1B499, 0xDBCDBF, 0xF0F0F0, 0xFFFFFF, 0x646464, 0x000000, 0x000000, 0x000000, 0xB4B4B4, 0xFCF7F4, 0xABABAB, 0xD77800, 0xFFFFFF, 0xF0F0F0, 0xA0A0A0, 0x6D6D6D, 0x000000, 0x000000, 0xFFFFFF,
            ]),
            Visual::Material => Some(crate::m3::Scheme::light().system_colors()),
            Visual::Native => None,
        }
    }
}

/// O visual em uso e as cores do sistema dele.
#[derive(Clone, Copy)]
pub struct Theme {
    pub visual: Visual,
    pub colors: [u32; 21],
}

impl Theme {
    /// `host`: as cores do sistema do host, usadas pelo visual nativo.
    pub fn new(visual: Visual, host: &[u32; 21]) -> Theme {
        Theme { visual, colors: visual.palette().unwrap_or(*host) }
    }

    pub fn painter(&self) -> Visual {
        self.visual.painter()
    }

    pub fn c(&self, i: usize) -> u32 {
        self.colors[i]
    }

    /// Fundo dos diálogos e dos controles: no 3.11 é o da janela (branco); do 9x em diante, a face dos botões.
    pub fn face(&self) -> u32 {
        if self.painter() == Visual::W311 { self.c(COLOR_WINDOW) } else { self.c(COLOR_BTNFACE) }
    }

    fn dark(&self) -> bool {
        self.c(COLOR_BTNFACE) < 0x404040
    }

    /// Cor de destaque do visual 10/11 (a do realce do host, no nativo).
    pub fn accent(&self) -> u32 {
        self.c(COLOR_HIGHLIGHT)
    }

    /// Relevo do 9x: claro em cima e à esquerda, escuro embaixo e à direita (ou ao contrário, afundado).
    pub fn bevel9x(&self, cv: &mut Canvas, r: Rect, sunken: bool) {
        let (hl, sh, dk, lt) = (self.c(COLOR_BTNHIGHLIGHT), self.c(COLOR_BTNSHADOW), 0x000000, self.c(COLOR_BTNFACE));
        let (a, b, c, d) = if sunken { (sh, hl, dk, lt) } else { (hl, dk, lt, sh) };
        cv.fill([r[0], r[1], r[2], r[1] + 1], a);
        cv.fill([r[0], r[1], r[0] + 1, r[3]], a);
        cv.fill([r[0], r[3] - 1, r[2], r[3]], b);
        cv.fill([r[2] - 1, r[1], r[2], r[3]], b);
        let i = [r[0] + 1, r[1] + 1, r[2] - 1, r[3] - 1];
        cv.fill([i[0], i[1], i[2], i[1] + 1], c);
        cv.fill([i[0], i[1], i[0] + 1, i[3]], c);
        cv.fill([i[0], i[3] - 1, i[2], i[3]], d);
        cv.fill([i[2] - 1, i[1], i[2], i[3]], d);
    }

    /// Botão de apertar: fundo, moldura e face. `bg` é o fundo de onde ele está. Devolve o deslocamento do texto
    /// (apertado).
    pub fn push(&self, cv: &mut Canvas, r: Rect, pushed: bool, def: bool, focused: bool, hot: bool, bg: u32) -> i32 {
        let [x0, y0, x1, y1] = r;
        match self.painter() {
            Visual::W311 => {
                cv.fill(r, bg);
                let frame = self.c(COLOR_WINDOWFRAME);
                let b = if def { 2 } else { 1 };
                // moldura com os cantos arredondados (o pixel do canto fica com o fundo)
                cv.fill([x0 + 1, y0, x1 - 1, y0 + b], frame);
                cv.fill([x0 + 1, y1 - b, x1 - 1, y1], frame);
                cv.fill([x0, y0 + 1, x0 + b, y1 - 1], frame);
                cv.fill([x1 - b, y0 + 1, x1, y1 - 1], frame);
                let i = [x0 + b, y0 + b, x1 - b, y1 - b];
                let (face, shadow, light) = (self.c(COLOR_BTNFACE), self.c(COLOR_BTNSHADOW), self.c(COLOR_BTNHIGHLIGHT));
                cv.fill(i, face);
                if pushed {
                    cv.fill([i[0], i[1], i[2], i[1] + 1], shadow);
                    cv.fill([i[0], i[1], i[0] + 1, i[3]], shadow);
                } else {
                    cv.fill([i[0], i[1], i[2] - 1, i[1] + 1], light);
                    cv.fill([i[0], i[1], i[0] + 1, i[3] - 1], light);
                    cv.fill([i[0], i[3] - 2, i[2], i[3]], shadow);
                    cv.fill([i[2] - 2, i[1], i[2], i[3]], shadow);
                    cv.fill([i[0] + 1, i[1] + 1, i[2] - 2, i[1] + 2], light);
                    cv.fill([i[0] + 1, i[1] + 1, i[0] + 2, i[3] - 2], light);
                }
                pushed as i32
            }
            Visual::W9x => {
                cv.fill(r, self.c(COLOR_BTNFACE));
                let mut rr = r;
                if def || focused {
                    cv.outline(r, 0x000000);
                    rr = [x0 + 1, y0 + 1, x1 - 1, y1 - 1];
                }
                if pushed {
                    cv.outline(rr, self.c(COLOR_BTNSHADOW));
                } else {
                    self.bevel9x(cv, rr, false);
                }
                pushed as i32
            }
            _ => {
                // plano, cantos levemente arredondados; o padrão leva a cor de destaque na borda
                cv.fill(r, bg);
                let dark = self.dark();
                let face = match (dark, pushed, hot) {
                    (false, true, _) => 0xCCCCCC,
                    (false, false, true) => 0xFBF1E5,
                    (false, false, false) => 0xFDFDFD,
                    (true, true, _) => 0x3A3A3A,
                    (true, false, true) => 0x383838,
                    (true, false, false) => 0x2D2D2D,
                };
                let border = if def || focused || hot { self.accent() } else if dark { 0x555555 } else { 0xD0D0D0 };
                cv.fill([x0 + 1, y0 + 1, x1 - 1, y1 - 1], face);
                cv.fill([x0 + 1, y0, x1 - 1, y0 + 1], border);
                cv.fill([x0 + 1, y1 - 1, x1 - 1, y1], border);
                cv.fill([x0, y0 + 1, x0 + 1, y1 - 1], border);
                cv.fill([x1 - 1, y0 + 1, x1, y1 - 1], border);
                if def {
                    cv.outline([x0 + 1, y0 + 1, x1 - 1, y1 - 1], border);
                }
                0
            }
        }
    }

    /// Mostrar o retângulo pontilhado do foco em volta do texto? (O 10/11 marca o foco na borda.)
    pub fn focus_dots(&self) -> bool {
        self.painter() != Visual::W10
    }

    /// O retângulo pontilhado do foco.
    pub fn focus_rect(&self, cv: &mut Canvas, r: Rect) {
        let k = self.c(COLOR_WINDOWTEXT);
        let mut x = r[0];
        while x < r[2] {
            cv.fill([x, r[1], x + 1, r[1] + 1], k);
            cv.fill([x, r[3] - 1, x + 1, r[3]], k);
            x += 2;
        }
        let mut y = r[1];
        while y < r[3] {
            cv.fill([r[0], y, r[0] + 1, y + 1], k);
            cv.fill([r[2] - 1, y, r[2], y + 1], k);
            y += 2;
        }
    }

    /// A caixinha da caixa de seleção (`r` quadrado). `check`: 0, 1 ou 2 (indeterminado).
    pub fn checkbox(&self, cv: &mut Canvas, r: Rect, check: u8, pushed: bool) {
        let [x0, y0, x1, y1] = r;
        let bs = x1 - x0;
        let (window, face, text, gray) = (self.c(COLOR_WINDOW), self.c(COLOR_BTNFACE), self.c(COLOR_WINDOWTEXT), self.c(COLOR_GRAYTEXT));
        let inner = if pushed || check == 2 { face } else { window };
        match self.painter() {
            Visual::W311 => {
                cv.fill(r, self.c(COLOR_WINDOWFRAME));
                cv.fill([x0 + 1, y0 + 1, x1 - 1, y1 - 1], inner);
                if check != 0 {
                    let k = if check == 2 { gray } else { text };
                    for i in 2..bs - 2 {
                        cv.fill([x0 + i, y0 + i, x0 + i + 1, y0 + i + 1], k);
                        cv.fill([x1 - 1 - i, y0 + i, x1 - i, y0 + i + 1], k);
                    }
                }
            }
            Visual::W9x => {
                cv.fill(r, inner);
                self.bevel9x(cv, r, true);
                if check != 0 {
                    self.check_mark(cv, r, if check == 2 { gray } else { text });
                }
            }
            _ => {
                let acc = self.accent();
                if check != 0 {
                    cv.fill([x0 + 1, y0, x1 - 1, y1], acc);
                    cv.fill([x0, y0 + 1, x1, y1 - 1], acc);
                    self.check_mark(cv, r, 0xFFFFFF);
                } else {
                    cv.fill(r, inner);
                    cv.outline(r, 0x606060);
                }
            }
        }
    }

    fn check_mark(&self, cv: &mut Canvas, r: Rect, k: u32) {
        let bs = r[2] - r[0];
        let (x0, y0) = (r[0], r[1]);
        // um "visto": desce até 40% e sobe até o canto
        let mid = bs * 2 / 5;
        for i in 0..bs - 4 {
            let x = x0 + 2 + i;
            let y = if i <= mid - 2 { y0 + bs / 2 - 1 + i } else { y0 + bs / 2 - 1 + (mid - 2) - (i - (mid - 2)) };
            cv.fill([x, y, x + 1, y + 2], k);
        }
    }

    /// O círculo do botão de opção (`r` quadrado).
    pub fn radio(&self, cv: &mut Canvas, r: Rect, check: bool, pushed: bool) {
        // um círculo de 12×12 desenhado pixel a pixel (com cálculo de distância, o anel abre nas diagonais)
        const RING: [&str; 12] = [
            "....XXXX....",
            "..XX....XX..",
            ".X........X.",
            ".X........X.",
            "X..........X",
            "X..........X",
            "X..........X",
            "X..........X",
            ".X........X.",
            ".X........X.",
            "..XX....XX..",
            "....XXXX....",
        ];
        const DOT: [&str; 4] = [".XX.", "XXXX", "XXXX", ".XX."];
        let (frame, window, face, text) = (self.c(COLOR_WINDOWFRAME), self.c(COLOR_WINDOW), self.c(COLOR_BTNFACE), self.c(COLOR_WINDOWTEXT));
        let (shadow, light) = (self.c(COLOR_BTNSHADOW), self.c(COLOR_BTNHIGHLIGHT));
        let p = self.painter();
        let acc = self.accent();
        let (x0, y0) = (r[0] + (r[2] - r[0] - 12) / 2, r[1] + (r[3] - r[1] - 12) / 2);
        let modern = !matches!(p, Visual::W311 | Visual::W9x);
        let inner = if modern && check { acc } else if pushed { face } else { window };
        let ring_col = |x: usize, y: usize| -> u32 {
            match p {
                Visual::W311 => frame,
                // 9x: afundado (escuro em cima e à esquerda, claro embaixo e à direita)
                Visual::W9x => {
                    if x + y < 11 { shadow } else { light }
                }
                _ => {
                    if check { acc } else { 0x606060 }
                }
            }
        };
        for (y, row) in RING.iter().enumerate() {
            let b = row.as_bytes();
            let first = b.iter().position(|&c| c == b'X').unwrap_or(0);
            let last = b.iter().rposition(|&c| c == b'X').unwrap_or(0);
            for x in first..=last {
                let col = if b[x] == b'X' { ring_col(x, y) } else { inner };
                let (px, py) = (x0 + x as i32, y0 + y as i32);
                cv.fill([px, py, px + 1, py + 1], col);
            }
        }
        if check {
            let dot = if modern { 0xFFFFFF } else { text };
            for (y, row) in DOT.iter().enumerate() {
                for (x, c) in row.bytes().enumerate() {
                    if c == b'X' {
                        let (px, py) = (x0 + 4 + x as i32, y0 + 4 + y as i32);
                        cv.fill([px, py, px + 1, py + 1], dot);
                    }
                }
            }
        }
    }

    /// A moldura da caixa de grupo.
    pub fn group(&self, cv: &mut Canvas, r: Rect) {
        match self.painter() {
            Visual::W311 => cv.outline(r, self.c(COLOR_WINDOWFRAME)),
            Visual::W9x => {
                let (sh, hl) = (self.c(COLOR_BTNSHADOW), self.c(COLOR_BTNHIGHLIGHT));
                cv.outline([r[0] + 1, r[1] + 1, r[2], r[3]], hl);
                cv.outline([r[0], r[1], r[2] - 1, r[3] - 1], sh);
            }
            _ => cv.outline(r, if self.dark() { 0x555555 } else { 0xD0D0D0 }),
        }
    }

    /// Moldura de um campo (lista, caixa de combinação fechada, campo de edição com borda).
    pub fn field_frame(&self, cv: &mut Canvas, r: Rect, focused: bool) {
        match self.painter() {
            Visual::W311 => cv.outline(r, self.c(COLOR_WINDOWFRAME)),
            Visual::W9x => self.bevel9x(cv, r, true),
            _ => cv.outline(r, if focused { self.accent() } else { 0x8A8A8A }),
        }
    }

    /// Quanto a moldura de um campo ocupa de cada lado.
    pub fn field_inset(&self) -> i32 {
        if self.painter() == Visual::W9x { 2 } else { 1 }
    }

    /// O botão da seta de uma caixa de combinação.
    pub fn drop_button(&self, cv: &mut Canvas, b: Rect, pressed: bool) {
        let (face, text) = (self.c(COLOR_BTNFACE), self.c(COLOR_BTNTEXT));
        let i = match self.painter() {
            Visual::W311 => {
                cv.fill(b, self.c(COLOR_WINDOWFRAME));
                let i = [b[0] + 1, b[1] + 1, b[2] - 1, b[3] - 1];
                cv.fill(i, face);
                if !pressed {
                    cv.fill([i[0], i[1], i[2], i[1] + 1], self.c(COLOR_BTNHIGHLIGHT));
                    cv.fill([i[0], i[1], i[0] + 1, i[3]], self.c(COLOR_BTNHIGHLIGHT));
                    cv.fill([i[0], i[3] - 1, i[2], i[3]], self.c(COLOR_BTNSHADOW));
                    cv.fill([i[2] - 1, i[1], i[2], i[3]], self.c(COLOR_BTNSHADOW));
                }
                i
            }
            Visual::W9x => {
                cv.fill(b, face);
                if pressed {
                    cv.outline(b, self.c(COLOR_BTNSHADOW));
                } else {
                    self.bevel9x(cv, b, false);
                }
                b
            }
            _ => {
                let bg = if pressed { 0xCCCCCC } else { self.c(COLOR_WINDOW) };
                cv.fill(b, bg);
                b
            }
        };
        let (cx, cy) = ((i[0] + i[2]) / 2, (i[1] + i[3]) / 2);
        let arrow = if self.painter() == Visual::W10 { self.c(COLOR_WINDOWTEXT) } else { text };
        for d in 0..4 {
            cv.fill([cx - 3 + d, cy - 1 + d, cx + 4 - d, cy + d], arrow);
        }
    }
}
