//! O canvas: um retângulo de pixels em memória, onde tudo é desenhado. As cores entram como COLORREF (0x00BBGGRR),
//! como no código de onde os visuais vieram, e são guardadas como 0x00RRGGBB, o formato que o host mostra.
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::OnceCell;

/// [esquerda, cima, direita, baixo], com a direita e o baixo de fora.
pub type Rect = [i32; 4];

pub fn inside(r: Rect, x: i32, y: i32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}

/// Desloca de `dy` linhas (positivo: para baixo) os pixels de `r`, numa imagem de largura `w`. O que entra de
/// fora de `r` não é tocado: quem chama redesenha a faixa que ficou exposta.
pub fn scroll(pixels: &mut [u32], w: i32, r: Rect, dy: i32) {
    let (rows, width) = (r[3] - r[1], (r[2] - r[0]) as usize);
    if dy == 0 || dy.abs() >= rows || r[2] <= r[0] {
        return;
    }
    let at = |y: i32| (y * w + r[0]) as usize;
    if dy < 0 {
        for y in r[1]..r[3] + dy {
            pixels.copy_within(at(y - dy)..at(y - dy) + width, at(y));
        }
    } else {
        for y in (r[1] + dy..r[3]).rev() {
            pixels.copy_within(at(y - dy)..at(y - dy) + width, at(y));
        }
    }
}

pub(crate) fn pixel(colorref: u32) -> u32 {
    (colorref & 0xFF) << 16 | (colorref & 0xFF00) | (colorref >> 16 & 0xFF)
}

/// Um caractere de uma fonte: quanto o cursor anda e a cobertura (0 a 255) de cada pixel do desenho.
#[derive(Default, Clone)]
pub struct Glyph {
    pub advance: i32,
    pub w: i32,
    pub h: i32,
    pub dx: i32,
    pub dy: i32,
    pub coverage: Vec<u8>,
}

/// De onde saem os caracteres de uma fonte: o host desenha um por vez, quando pedido (ver `win32`).
pub trait Glyphs {
    fn glyph(&self, code: u8) -> Glyph;
}

/// Uma fonte do host num tamanho, com os caracteres 20h a FFh. Cada caractere é montado na primeira vez em que é
/// usado (medir também conta): montar os 224 de uma vez custa segundos num Pentium, e uma tela usa uns 70.
pub struct Font {
    pub height: i32,
    pub ascent: i32,
    source: Box<dyn Glyphs>,
    glyphs: Vec<OnceCell<Glyph>>,
}

impl Font {
    pub fn new(height: i32, ascent: i32, source: Box<dyn Glyphs>) -> Font {
        Font { height, ascent, source, glyphs: (0x20..0x100).map(|_| OnceCell::new()).collect() }
    }

    pub fn glyph(&self, c: char) -> &Glyph {
        let code = c as usize;
        let code = if (0x20..0x100).contains(&code) { code } else { b'?' as usize };
        self.glyphs[code - 0x20].get_or_init(|| self.source.glyph(code as u8))
    }

    /// Quantos caracteres já foram montados.
    pub fn built(&self) -> usize {
        self.glyphs.iter().filter(|g| g.get().is_some()).count()
    }

    pub fn width(&self, text: &str) -> i32 {
        text.chars().map(|c| self.glyph(c).advance).sum()
    }

    /// Quanto de `text` cabe em `width` (em bytes, sempre no fim de um caractere).
    pub fn fit(&self, text: &str, width: i32) -> usize {
        let mut w = 0;
        for (i, c) in text.char_indices() {
            w += self.glyph(c).advance;
            if w > width {
                return i;
            }
        }
        text.len()
    }

    /// Quebra `text` em linhas de até `width`, nos espaços (uma palavra maior que a linha é cortada).
    pub fn wrap<'t>(&self, text: &'t str, width: i32) -> Vec<&'t str> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let mut rest = paragraph;
            loop {
                let n = self.fit(rest, width);
                if n == rest.len() {
                    lines.push(rest);
                    break;
                }
                let cut = match rest[..n].rfind(' ') {
                    Some(space) if space > 0 => space,
                    _ => n.max(rest.chars().next().map_or(1, |c| c.len_utf8())),
                };
                lines.push(&rest[..cut]);
                rest = rest[cut..].trim_start();
            }
        }
        lines
    }
}

pub struct Canvas<'a> {
    pub pixels: &'a mut [u32],
    pub w: i32,
    pub h: i32,
    /// Somado a toda coordenada (a área do cliente desenha a partir do seu canto).
    pub origin: [i32; 2],
    /// Onde se pode desenhar agora, em coordenadas do canvas (já com a origem): os limites, cortados pela área que
    /// está sendo repintada.
    pub clip: Rect,
    /// Os limites de quem está desenhando (o `enter` mais de dentro), sem o corte da área repintada: é o que a
    /// aplicação usa para saber onde cada coisa está na janela, que não muda com o quanto se repinta.
    pub bounds: Rect,
}

/// O que se guarda num `enter` para devolver no `leave`.
pub type Saved = ([i32; 2], Rect, Rect);

fn cut(r: Rect, by: Rect) -> Rect {
    [r[0].max(by[0]), r[1].max(by[1]), r[2].min(by[2]), r[3].min(by[3])]
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u32], w: i32, h: i32) -> Canvas<'a> {
        Canvas { pixels, w, h, origin: [0, 0], clip: [0, 0, w, h], bounds: [0, 0, w, h] }
    }

    /// Um canvas em que só `area` é repintada: a aplicação desenha a janela toda do mesmo jeito, e o que cai fora
    /// é descartado antes de tocar em pixel.
    pub fn damaged(pixels: &'a mut [u32], w: i32, h: i32, area: Rect) -> Canvas<'a> {
        Canvas { pixels, w, h, origin: [0, 0], clip: cut(area, [0, 0, w, h]), bounds: [0, 0, w, h] }
    }

    /// Algum pixel de `r` (coordenadas atuais) vai ser desenhado?
    pub fn visible(&self, r: Rect) -> bool {
        self.clipped(r).is_some()
    }

    /// Passa a desenhar dentro de `r` (coordenadas atuais): a origem vai para o canto dele e nada sai de dentro.
    pub fn enter(&mut self, r: Rect) -> Saved {
        let saved = (self.origin, self.clip, self.bounds);
        let [ox, oy] = self.origin;
        let r = [r[0] + ox, r[1] + oy, r[2] + ox, r[3] + oy];
        self.clip = cut(r, self.clip);
        self.bounds = cut(r, self.bounds);
        self.origin = [r[0], r[1]];
        saved
    }

    pub fn leave(&mut self, saved: Saved) {
        (self.origin, self.clip, self.bounds) = saved;
    }

    /// `r` em coordenadas do canvas, já cortado; `None` se não sobra nada.
    fn clipped(&self, r: Rect) -> Option<Rect> {
        let [ox, oy] = self.origin;
        let c = [
            (r[0] + ox).max(self.clip[0]),
            (r[1] + oy).max(self.clip[1]),
            (r[2] + ox).min(self.clip[2]),
            (r[3] + oy).min(self.clip[3]),
        ];
        if c[0] < c[2] && c[1] < c[3] { Some(c) } else { None }
    }

    pub fn fill(&mut self, r: Rect, colorref: u32) {
        let Some([x0, y0, x1, y1]) = self.clipped(r) else { return };
        let color = pixel(colorref);
        for y in y0..y1 {
            let row = (y * self.w) as usize;
            self.pixels[row + x0 as usize..row + x1 as usize].fill(color);
        }
    }

    pub fn invert(&mut self, r: Rect) {
        let Some([x0, y0, x1, y1]) = self.clipped(r) else { return };
        for y in y0..y1 {
            let row = (y * self.w) as usize;
            for p in &mut self.pixels[row + x0 as usize..row + x1 as usize] {
                *p ^= 0x00FF_FFFF;
            }
        }
    }

    /// O contorno de 1 pixel de `r`.
    pub fn outline(&mut self, r: Rect, colorref: u32) {
        self.fill([r[0], r[1], r[2], r[1] + 1], colorref);
        self.fill([r[0], r[3] - 1, r[2], r[3]], colorref);
        self.fill([r[0], r[1], r[0] + 1, r[3]], colorref);
        self.fill([r[2] - 1, r[1], r[2], r[3]], colorref);
    }

    pub fn line_h(&mut self, x0: i32, x1: i32, y: i32, colorref: u32) {
        self.fill([x0, y, x1, y + 1], colorref);
    }

    pub fn line_v(&mut self, x: i32, y0: i32, y1: i32, colorref: u32) {
        self.fill([x, y0, x + 1, y1], colorref);
    }

    /// Texto numa linha, a partir do canto de cima à esquerda. Devolve onde o texto acabou.
    pub fn text(&mut self, font: &Font, x: i32, y: i32, text: &str, colorref: u32) -> i32 {
        let color = pixel(colorref);
        let (cr, cg, cb) = (color >> 16 & 0xFF, color >> 8 & 0xFF, color & 0xFF);
        let mut pen = x + self.origin[0];
        let top = y + self.origin[1];
        // fora da área desenhada: a linha inteira só é medida, e cada caractere fora dela só avança o cursor
        if top >= self.clip[3] || top + font.height <= self.clip[1] || pen >= self.clip[2] || self.clip[0] >= self.clip[2] {
            return x + font.width(text);
        }
        for c in text.chars() {
            let g = font.glyph(c);
            if pen + g.dx + g.w <= self.clip[0] || pen + g.dx >= self.clip[2] {
                pen += g.advance;
                continue;
            }
            // a parte do caractere que cai na área, calculada uma vez
            let (left, up) = (pen + g.dx, top + g.dy);
            let (gx0, gx1) = ((self.clip[0] - left).max(0), (self.clip[2] - left).min(g.w));
            let (gy0, gy1) = ((self.clip[1] - up).max(0), (self.clip[3] - up).min(g.h));
            for gy in gy0..gy1 {
                let row = ((up + gy) * self.w + left) as usize;
                let cover = &g.coverage[(gy * g.w + gx0) as usize..(gy * g.w + gx1) as usize];
                for (p, a) in self.pixels[row + gx0 as usize..row + gx1 as usize].iter_mut().zip(cover) {
                    let a = *a as u32;
                    if a == 0 {
                        continue;
                    }
                    if a == 255 {
                        *p = color;
                    } else {
                        let mix = |d: u32, s: u32| (d * (255 - a) + s * a) / 255;
                        *p = mix(*p >> 16 & 0xFF, cr) << 16 | mix(*p >> 8 & 0xFF, cg) << 8 | mix(*p & 0xFF, cb);
                    }
                }
            }
            pen += g.advance;
        }
        pen - self.origin[0]
    }

    /// Texto numa linha que não passa de `width`: se não couber, é cortado e leva reticências.
    pub fn text_fit(&mut self, font: &Font, x: i32, y: i32, width: i32, text: &str, colorref: u32) {
        if !self.visible([x, y, x + width, y + font.height]) {
            return;
        }
        if font.width(text) <= width {
            self.text(font, x, y, text, colorref);
            return;
        }
        let n = font.fit(text, width - font.width("..."));
        let end = self.text(font, x, y, text[..n].trim_end(), colorref);
        self.text(font, end, y, "...", colorref);
    }

    /// Texto centrado na vertical dentro de `r`; na horizontal, à esquerda (`align` 0), centrado (1) ou à direita (2).
    pub fn text_in(&mut self, font: &Font, r: Rect, align: u8, text: &str, colorref: u32) {
        if !self.visible(r) {
            return;
        }
        let w = font.width(text);
        let x = match align {
            0 => 0,
            1 => (r[2] - r[0] - w) / 2,
            _ => r[2] - r[0] - w,
        };
        let saved = self.enter(r);
        self.text(font, x, (r[3] - r[1] - font.height) / 2, text, colorref);
        self.leave(saved);
    }

    /// A imagem com o canto em (x, y), por cima do que já está desenhado.
    pub fn image(&mut self, img: &Image, x: i32, y: i32) {
        self.image3(img, x, y, img.w, [0, 0]);
    }

    /// A imagem na largura `w`, esticada pelo miolo: as `caps` colunas da esquerda e da direita ficam como estão e
    /// a coluna do meio se repete (é como um botão desenhado numa largura serve para qualquer rótulo). Na largura da
    /// própria imagem, ela sai como é.
    pub fn image3(&mut self, img: &Image, x: i32, y: i32, w: i32, caps: [i32; 2]) {
        let Some([x0, y0, x1, y1]) = self.clipped([x, y, x + w, y + img.h]) else { return };
        let [ox, oy] = self.origin;
        let l = caps[0].min(w / 2).min(img.w);
        let r = caps[1].min(w - l).min(img.w - l);
        let mid = ((l + (img.w - r)) / 2).clamp(0, img.w - 1);
        for py in y0..y1 {
            let src = ((py - oy - y) * img.w) as usize;
            let row = (py * self.w) as usize;
            for px in x0..x1 {
                let dx = px - ox - x;
                let sx = if w == img.w || dx < l {
                    dx
                } else if dx >= w - r {
                    img.w - (w - dx)
                } else {
                    mid
                };
                let s = img.px[src + sx as usize];
                let d = &mut self.pixels[row + px as usize];
                *d = over(s, *d);
            }
        }
    }

    /// The image stretched to `r` as a nine-slice: the `caps` ([left, top, right, bottom], in pixels of the image)
    /// stay as they are and the middle row and column repeat, so a surface painted once serves any size (`image3` only
    /// stretches horizontally). At the size of the image it comes out as it is.
    pub fn image9(&mut self, img: &Image, r: Rect, caps: [i32; 4]) {
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0 || h <= 0 || img.w <= 0 || img.h <= 0 {
            return;
        }
        let Some([x0, y0, x1, y1]) = self.clipped(r) else { return };
        let [ox, oy] = self.origin;
        let (l, rt) = (caps[0].min(w / 2).min(img.w / 2), caps[2].min(w / 2).min(img.w / 2));
        let (t, b) = (caps[1].min(h / 2).min(img.h / 2), caps[3].min(h / 2).min(img.h / 2));
        let (midx, midy) = (((l + (img.w - rt)) / 2).clamp(0, img.w - 1), ((t + (img.h - b)) / 2).clamp(0, img.h - 1));
        for py in y0..y1 {
            let dy = py - oy - r[1];
            let sy = if dy < t { dy } else if dy >= h - b { img.h - (h - dy) } else { midy };
            let row = (py * self.w) as usize;
            for px in x0..x1 {
                let dx = px - ox - r[0];
                let sx = if dx < l { dx } else if dx >= w - rt { img.w - (w - dx) } else { midx };
                let s = img.px[(sy * img.w + sx) as usize];
                let d = &mut self.pixels[row + px as usize];
                *d = over(s, *d);
            }
        }
    }
}

/// `s` (pré-multiplicado, 0xAARRGGBB) por cima de `d` (0x00RRGGBB).
fn over(s: u32, d: u32) -> u32 {
    let a = s >> 24;
    if a == 0 {
        return d;
    }
    if a == 255 {
        return s & 0xFF_FFFF;
    }
    let k = 255 - a;
    let ch = |sh: u32| ((s >> sh & 255) + ((d >> sh & 255) * k + 127) / 255).min(255) << sh;
    ch(0) | ch(8) | ch(16)
}

/// Uma cor pré-multiplicada (0xAARRGGBB) por cima de um COLORREF, dando um COLORREF.
pub fn over_colorref(s: u32, under: u32) -> u32 {
    let p = over(s, pixel(under));
    pixel(p)
}

/// Uma imagem com alfa pré-multiplicado: `0xAARRGGBB`, linha a linha, de cima para baixo. São as imagens que o
/// sistema desenha para o tema no modo host (`docs\temas.md` §6.1).
#[derive(Clone, Default)]
pub struct Image {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Image {
    /// O retângulo dos pixels que não são transparentes (vazio se a imagem toda é).
    pub fn bounds(&self) -> Rect {
        let mut b = [self.w, self.h, 0, 0];
        for y in 0..self.h {
            for x in 0..self.w {
                if self.px[(y * self.w + x) as usize] >> 24 != 0 {
                    b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
                }
            }
        }
        b
    }

    /// O pedaço `r` da imagem.
    pub fn crop(&self, r: Rect) -> Image {
        let [x0, y0, x1, y1] = [r[0].max(0), r[1].max(0), r[2].min(self.w), r[3].min(self.h)];
        if x0 >= x1 || y0 >= y1 {
            return Image::default();
        }
        let mut px = Vec::with_capacity(((x1 - x0) * (y1 - y0)) as usize);
        for y in y0..y1 {
            px.extend_from_slice(&self.px[(y * self.w + x0) as usize..(y * self.w + x1) as usize]);
        }
        Image { w: x1 - x0, h: y1 - y0, px }
    }
}
