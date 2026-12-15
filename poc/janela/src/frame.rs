//! A moldura da janela, desenhada por nós: borda, barra de título e os botões da janela. A do 3.11 é porte de
//! `personality/win16/src/user/frame.rs` do UniversalBox (medidas da especificação de lá: título de 20, botões de
//! 18, borda de 4); as do 9x e do 10/11 foram desenhadas para esta POC, porque no box quem as desenha é o host.
//! O teste de onde o mouse está (bordas e cantos de redimensionar, título) vem do cliente do Windows de lá.
//!
//! O host continua movendo e redimensionando a janela: ele pergunta em que parte o mouse está e faz o arrasto
//! nativo. Os cliques nos botões chegam aqui.
use crate::canvas::{Canvas, Font, Rect, inside};
use crate::visual::*;

/// O que está sob o mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Part {
    #[default]
    None,
    Client,
    Caption,
    /// A caixa do menu de sistema (3.11).
    Sys,
    Min,
    Max,
    Close,
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// As partes de uma moldura, em coordenadas da janela.
#[derive(Clone, Copy, Debug, Default)]
pub struct Layout {
    /// A largura da borda.
    pub f: i32,
    pub caption: Rect,
    pub sys: Option<Rect>,
    pub min: Rect,
    pub max: Rect,
    pub close: Option<Rect>,
    pub client: Rect,
}

pub struct State<'a> {
    pub title: &'a str,
    pub active: bool,
    pub maximized: bool,
    pub hot: Part,
    pub pressed: Part,
}

/// Maximizada, a borda some (fica fora da tela, como no original).
pub fn layout(visual: Visual, w: i32, h: i32, maximized: bool) -> Layout {
    match visual.painter() {
        Visual::W311 => {
            let f = if maximized { 0 } else { 4 };
            let caption = [f, f, w - f, f + 18];
            let max = [w - f - 18, caption[1], w - f, caption[3]];
            let min = [max[0] - 18, caption[1], max[0], caption[3]];
            Layout { f, caption, sys: Some([f, caption[1], f + 18, caption[3]]), min, max, close: None, client: [f, f + 19, w - f, h - f] }
        }
        Visual::W9x => {
            let f = if maximized { 0 } else { 4 };
            let caption = [f, f, w - f, f + 18];
            let y = caption[1] + 2;
            let close = [caption[2] - 18, y, caption[2] - 2, y + 14];
            let max = [close[0] - 18, y, close[0] - 2, y + 14];
            let min = [max[0] - 16, y, max[0], y + 14];
            Layout { f, caption, sys: None, min, max, close: Some(close), client: [f, f + 19, w - f, h - f] }
        }
        _ => {
            let f = if maximized { 0 } else { 1 };
            let caption = [f, f, w - f, f + 30];
            let close = [w - f - 46, f, w - f, f + 30];
            let max = [close[0] - 46, f, close[0], f + 30];
            let min = [max[0] - 46, f, max[0], f + 30];
            Layout { f, caption, sys: None, min, max, close: Some(close), client: [f, f + 30, w - f, h - f] }
        }
    }
}

/// O que está sob o ponto (x, y) da janela de `w` por `h`.
pub fn hit(l: &Layout, x: i32, y: i32, w: i32, h: i32, maximized: bool) -> Part {
    if !maximized {
        // a borda fina do 10/11 teria 1 pixel para pegar: a área de redimensionar entra um pouco na janela
        let edge = l.f.max(5);
        let corner = 18 + l.f;
        let (left, right, top, bottom) = (x < edge, x >= w - edge, y < edge, y >= h - edge);
        let (lc, rc, tc, bc) = (x < corner, x >= w - corner, y < corner, y >= h - corner);
        // os botões da janela ganham da borda de cima (no 10/11 eles encostam nela)
        let on_button = inside(l.min, x, y) || inside(l.max, x, y) || l.close.is_some_and(|r| inside(r, x, y));
        if !on_button || l.f >= 4 {
            if (top && lc) || (left && tc) {
                return Part::TopLeft;
            }
            if (top && rc) || (right && tc) {
                return Part::TopRight;
            }
            if (bottom && lc) || (left && bc) {
                return Part::BottomLeft;
            }
            if (bottom && rc) || (right && bc) {
                return Part::BottomRight;
            }
            if left {
                return Part::Left;
            }
            if right {
                return Part::Right;
            }
            if top {
                return Part::Top;
            }
            if bottom {
                return Part::Bottom;
            }
        }
    }
    if l.sys.is_some_and(|r| inside(r, x, y)) {
        return Part::Sys;
    }
    if inside(l.min, x, y) {
        return Part::Min;
    }
    if inside(l.max, x, y) {
        return Part::Max;
    }
    if l.close.is_some_and(|r| inside(r, x, y)) {
        return Part::Close;
    }
    if inside(l.caption, x, y) {
        return Part::Caption;
    }
    if inside(l.client, x, y) { Part::Client } else { Part::None }
}

pub fn paint(theme: &Theme, cv: &mut Canvas, font: &Font, l: &Layout, s: &State) {
    match theme.painter() {
        Visual::W311 => paint_311(theme, cv, font, l, s),
        Visual::W9x => paint_9x(theme, cv, font, l, s),
        _ => paint_10(theme, cv, font, l, s),
    }
}

// ----------------------------------------------------------------------------------------------------------- 3.11

/// Um botão da barra de título (minimizar, maximizar, restaurar) em relevo, com o triângulo.
fn caption_button_311(theme: &Theme, cv: &mut Canvas, r: Rect, kind: u8, pressed: bool) {
    let (face, shadow, light, black) = (theme.c(COLOR_BTNFACE), theme.c(COLOR_BTNSHADOW), theme.c(COLOR_BTNHIGHLIGHT), theme.c(COLOR_WINDOWFRAME));
    cv.fill(r, face);
    let [x0, y0, x1, y1] = r;
    if pressed {
        cv.line_h(x0, x1, y0, shadow);
        cv.line_v(x0, y0, y1, shadow);
    } else {
        cv.line_h(x0, x1 - 1, y0, light);
        cv.line_v(x0, y0, y1 - 1, light);
        cv.line_h(x0 + 1, x1 - 2, y0 + 1, light);
        cv.line_v(x0 + 1, y0 + 1, y1 - 2, light);
        cv.line_h(x0, x1, y1 - 1, shadow);
        cv.line_v(x1 - 1, y0, y1, shadow);
        cv.line_h(x0 + 1, x1, y1 - 2, shadow);
        cv.line_v(x1 - 2, y0 + 1, y1, shadow);
    }
    let o = pressed as i32;
    let (cx, cy) = ((x0 + x1) / 2 + o, (y0 + y1) / 2 + o);
    // triângulos: 0 para baixo (minimizar), 1 para cima (maximizar), 2 os dois (restaurar)
    let mut tri = |cy: i32, up: bool, n: i32| {
        for i in 0..n {
            let y = cy - n / 2 + i;
            let half = if up { i } else { n - 1 - i };
            cv.fill([cx - half, y, cx + half + 1, y + 1], black);
        }
    };
    match kind {
        0 => tri(cy + 1, false, 4),
        1 => tri(cy, true, 4),
        _ => {
            tri(cy - 3, true, 3);
            tri(cy + 3, false, 3);
        }
    }
}

fn paint_311(theme: &Theme, cv: &mut Canvas, font: &Font, l: &Layout, s: &State) {
    // o tamanho da janela vem do layout, não do canvas: a moldura pode ser desenhada numa área menor (a
    // pré-visualização do configurador)
    let (f, ww, wh) = (l.f, l.client[2] + l.f, l.client[3] + l.f);
    let black = theme.c(COLOR_WINDOWFRAME);
    // borda
    if f >= 2 {
        let ring = theme.c(if s.active { COLOR_ACTIVEBORDER } else { COLOR_INACTIVEBORDER });
        for e in [[0, 0, ww, f], [0, wh - f, ww, wh], [0, 0, f, wh], [ww - f, 0, ww, wh]] {
            cv.fill(e, ring);
        }
        for a in [0, f - 1] {
            cv.outline([a, a, ww - a, wh - a], black);
        }
        // os entalhes dos cantos (onde o arrasto vira diagonal)
        let c = 18 + f;
        for x in [c, ww - c - 1] {
            cv.line_v(x, 0, f, black);
            cv.line_v(x, wh - f, wh, black);
        }
        for y in [c, wh - c - 1] {
            cv.line_h(0, f, y, black);
            cv.line_h(ww - f, ww, y, black);
        }
    }
    // barra de título
    let c = l.caption;
    cv.fill(c, theme.c(if s.active { COLOR_ACTIVECAPTION } else { COLOR_INACTIVECAPTION }));
    cv.line_h(f, ww - f, c[3], black);
    let mut left = c[0];
    if let Some(b) = l.sys {
        cv.fill(b, theme.c(COLOR_BTNFACE));
        cv.line_v(b[2], b[1], b[3], black);
        // a barra do menu de sistema: branca, com contorno preto e sombra
        let (cx, cy) = ((b[0] + b[2]) / 2, (b[1] + b[3]) / 2);
        cv.fill([cx - 6, cy - 1, cx + 7, cy + 3], theme.c(COLOR_BTNSHADOW));
        cv.fill([cx - 7, cy - 2, cx + 6, cy + 2], black);
        cv.fill([cx - 6, cy - 1, cx + 5, cy + 1], theme.c(COLOR_BTNHIGHLIGHT));
        if s.pressed == Part::Sys {
            cv.invert(b);
        }
        left = b[2] + 1;
    }
    cv.line_v(l.max[0] - 1, c[1], c[3], black);
    caption_button_311(theme, cv, l.max, if s.maximized { 2 } else { 1 }, s.pressed == Part::Max);
    cv.line_v(l.min[0] - 1, c[1], c[3], black);
    caption_button_311(theme, cv, l.min, 0, s.pressed == Part::Min);
    let text = theme.c(if s.active { COLOR_CAPTIONTEXT } else { COLOR_INACTIVECAPTIONTEXT });
    cv.text_in(font, [left + 2, c[1], l.min[0] - 3, c[3]], 1, s.title, text);
}

// ------------------------------------------------------------------------------------------------------------- 9x

/// O desenho de um botão da janela, numa grade de 8 por 7 (X = pixel).
fn glyph_9x(cv: &mut Canvas, r: Rect, rows: [&str; 7], o: i32, color: u32) {
    let (x0, y0) = (r[0] + (r[2] - r[0] - 8) / 2 + o, r[1] + (r[3] - r[1] - 7) / 2 + o);
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            if c == b'X' {
                cv.fill([x0 + x as i32, y0 + y as i32, x0 + x as i32 + 1, y0 + y as i32 + 1], color);
            }
        }
    }
}

fn paint_9x(theme: &Theme, cv: &mut Canvas, font: &Font, l: &Layout, s: &State) {
    // o tamanho da janela vem do layout, não do canvas: a moldura pode ser desenhada numa área menor (a
    // pré-visualização do configurador)
    let (f, ww, wh) = (l.f, l.client[2] + l.f, l.client[3] + l.f);
    let face = theme.c(COLOR_BTNFACE);
    if f > 0 {
        for e in [[0, 0, ww, f], [0, wh - f, ww, wh], [0, 0, f, wh], [ww - f, 0, ww, wh]] {
            cv.fill(e, face);
        }
        // relevo de fora: claro em cima e à esquerda, escuro embaixo e à direita
        let (hl, sh) = (theme.c(COLOR_BTNHIGHLIGHT), theme.c(COLOR_BTNSHADOW));
        cv.line_h(0, ww - 1, 0, face);
        cv.line_v(0, 0, wh - 1, face);
        cv.line_h(0, ww, wh - 1, 0x000000);
        cv.line_v(ww - 1, 0, wh, 0x000000);
        cv.line_h(1, ww - 2, 1, hl);
        cv.line_v(1, 1, wh - 2, hl);
        cv.line_h(1, ww - 1, wh - 2, sh);
        cv.line_v(ww - 2, 1, wh - 1, sh);
    }
    let c = l.caption;
    cv.fill(c, theme.c(if s.active { COLOR_ACTIVECAPTION } else { COLOR_INACTIVECAPTION }));
    cv.fill([c[0], c[3], c[2], c[3] + 1], face);
    let text = theme.c(if s.active { COLOR_CAPTIONTEXT } else { COLOR_INACTIVECAPTIONTEXT });
    cv.text_in(font, [c[0] + 4, c[1], l.min[0] - 4, c[3]], 0, s.title, text);
    const MIN: [&str; 7] = ["........", "........", "........", "........", "........", ".XXXXXX.", ".XXXXXX."];
    const MAX: [&str; 7] = ["XXXXXXXX", "XXXXXXXX", "X......X", "X......X", "X......X", "X......X", "XXXXXXXX"];
    const RESTORE: [&str; 7] = ["..XXXXXX", "..XXXXXX", "XXXXXX.X", "XXXXXX.X", "X....XXX", "X....X..", "XXXXXX.."];
    const CLOSE: [&str; 7] = ["XX....XX", ".XX..XX.", "..XXXX..", "...XX...", "..XXXX..", ".XX..XX.", "XX....XX"];
    let buttons = [(Some(l.min), Part::Min, MIN), (Some(l.max), Part::Max, if s.maximized { RESTORE } else { MAX }), (l.close, Part::Close, CLOSE)];
    for (r, part, rows) in buttons {
        let Some(r) = r else { continue };
        let pressed = s.pressed == part;
        cv.fill(r, face);
        theme.bevel9x(cv, r, pressed);
        glyph_9x(cv, r, rows, pressed as i32, theme.c(COLOR_BTNTEXT));
    }
}

// ---------------------------------------------------------------------------------------------------------- 10/11

fn paint_10(theme: &Theme, cv: &mut Canvas, font: &Font, l: &Layout, s: &State) {
    // o tamanho da janela vem do layout, não do canvas: a moldura pode ser desenhada numa área menor (a
    // pré-visualização do configurador)
    let (f, ww, wh) = (l.f, l.client[2] + l.f, l.client[3] + l.f);
    let dark = theme.c(COLOR_BTNFACE) < 0x404040;
    let (mut bar, mut text, mut dim) = if dark { (0x202020, 0xFFFFFF, 0x9A9A9A) } else { (0xFFFFFF, 0x000000, 0x999999) };
    let material = theme.visual == Visual::Material;
    if material {
        // a barra de título é do mesmo papel que o fundo da janela
        (bar, text, dim) = (theme.c(COLOR_BTNFACE), theme.c(COLOR_WINDOWTEXT), theme.c(COLOR_GRAYTEXT));
    }
    if f > 0 {
        cv.outline([0, 0, ww, wh], if material { theme.c(COLOR_WINDOWFRAME) } else if s.active { theme.accent() } else if dark { 0x404040 } else { 0xAAAAAA });
    }
    let c = l.caption;
    cv.fill(c, bar);
    cv.text_in(font, [c[0] + 10, c[1], l.min[0] - 8, c[3]], 0, s.title, if s.active { text } else { dim });
    for (r, part) in [(Some(l.min), Part::Min), (Some(l.max), Part::Max), (l.close, Part::Close)] {
        let Some(r) = r else { continue };
        let (hot, pressed) = (s.hot == part, s.pressed == part);
        let mut ink = if s.active { text } else { dim };
        if part == Part::Close && (hot || pressed) {
            cv.fill(r, if pressed { 0x7A70F1 } else { 0x2311E8 });
            ink = 0xFFFFFF;
        } else if hot || pressed {
            cv.fill(r, match (dark, pressed) {
                _ if material => crate::m3::mix(bar, text, if pressed { 40 } else { 22 }),
                (false, false) => 0xE5E5E5,
                (false, true) => 0xCCCCCC,
                (true, false) => 0x383838,
                (true, true) => 0x4A4A4A,
            });
        }
        let (cx, cy) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        match part {
            Part::Min => cv.line_h(cx - 5, cx + 5, cy, ink),
            Part::Max if s.maximized => {
                cv.outline([cx - 5, cy - 3, cx + 3, cy + 5], ink);
                cv.line_h(cx - 3, cx + 5, cy - 5, ink);
                cv.line_v(cx + 4, cy - 5, cy + 3, ink);
                cv.line_v(cx - 3, cy - 5, cy - 3, ink);
                cv.line_h(cx + 3, cx + 5, cy + 2, ink);
            }
            Part::Max => cv.outline([cx - 5, cy - 5, cx + 5, cy + 5], ink),
            _ => {
                for i in 0..10 {
                    cv.fill([cx - 5 + i, cy - 5 + i, cx - 4 + i, cy - 4 + i], ink);
                    cv.fill([cx + 4 - i, cy - 5 + i, cx + 5 - i, cy - 4 + i], ink);
                }
            }
        }
    }
}
