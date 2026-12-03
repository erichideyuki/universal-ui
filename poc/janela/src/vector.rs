//! Formas com borda suavizada no `Canvas`: retângulos de cantos arredondados, círculos, anéis, linhas grossas e
//! polígonos. Só aritmética inteira (o alvo é um Pentium sem ponto flutuante rápido).
//!
//! A suavização vem de 16 amostras por pixel, mas só nos pixels da borda: cada forma tem um teste barato que diz,
//! pelo centro do pixel, se ele está todo dentro ou todo fora, e só o que sobra é amostrado. Sem isso, um disco de
//! 40 pixels custava 250 mil instruções e um ícone de estrela 700 mil, e passar o mouse por um cartão levava mais
//! de 100 ms num Pentium 100. O polígono é preenchido por linhas de varredura (4 por pixel).
//!
//! As funções com `16` no nome recebem coordenadas em 1/16 de pixel.
use crate::canvas::{Canvas, Rect, pixel};
use alloc::vec::Vec;

/// Um pixel está todo de um lado de uma borda se o centro dele está a mais que isto dela (meia diagonal do pixel,
/// em 1/16 de pixel, arredondada para cima).
const REACH: i32 = 12;

/// Mistura `color` (0x00RRGGBB) em `p` com cobertura `n` de 16.
#[inline]
fn blend(p: &mut u32, color: u32, n: u32) {
    if n >= 16 {
        *p = color;
    } else if n > 0 {
        let mix = |d: u32, s: u32| (d * (16 - n) + s * n) / 16;
        *p = mix(*p >> 16 & 0xFF, color >> 16 & 0xFF) << 16 | mix(*p >> 8 & 0xFF, color >> 8 & 0xFF) << 8 | mix(*p & 0xFF, color & 0xFF);
    }
}

impl Canvas<'_> {
    /// Pinta, dentro de `bbox`, os pixels em que `inside` diz que a amostra está na forma. `inside` recebe a posição
    /// da amostra em 1/16 de pixel, nas coordenadas de quem chama. `quick` recebe o centro do pixel e responde se
    /// ele está todo dentro (`Some(true)`), todo fora (`Some(false)`) ou na borda (`None`: é amostrado).
    pub fn shape(&mut self, bbox: Rect, colorref: u32, quick: impl Fn(i32, i32) -> Option<bool>, inside: impl Fn(i32, i32) -> bool) {
        let [ox, oy] = self.origin;
        let (x0, y0) = ((bbox[0] + ox).max(self.clip[0]), (bbox[1] + oy).max(self.clip[1]));
        let (x1, y1) = ((bbox[2] + ox).min(self.clip[2]), (bbox[3] + oy).min(self.clip[3]));
        let color = pixel(colorref);
        for py in y0..y1 {
            let ly = (py - oy) * 16;
            let row = (py * self.w) as usize;
            for px in x0..x1 {
                let lx = (px - ox) * 16;
                let n = match quick(lx + 8, ly + 8) {
                    Some(false) => continue,
                    Some(true) => 16,
                    None => {
                        let mut n = 0u32;
                        for sy in [2, 6, 10, 14] {
                            for sx in [2, 6, 10, 14] {
                                n += inside(lx + sx, ly + sy) as u32;
                            }
                        }
                        n
                    }
                };
                blend(&mut self.pixels[row + px as usize], color, n);
            }
        }
    }

    /// Disco de centro (`cx`, `cy`) e raio `r`, em 1/16 de pixel, só dentro de `bbox` (em pixels).
    pub(crate) fn disc_in(&mut self, bbox: Rect, cx: i32, cy: i32, r: i32, colorref: u32) {
        let d2 = move |x: i32, y: i32| (x - cx) * (x - cx) + (y - cy) * (y - cy);
        let (rr, far, near) = (r * r, (r + REACH) * (r + REACH), (r - REACH).max(0) * (r - REACH).max(0));
        self.shape(
            bbox,
            colorref,
            |x, y| {
                let d = d2(x, y);
                if d >= far {
                    Some(false)
                } else if d <= near && r > REACH {
                    Some(true)
                } else {
                    None
                }
            },
            |x, y| d2(x, y) <= rr,
        );
    }

    /// Retângulo de cantos arredondados. O meio é preenchido direto; só os quatro cantos passam pela amostragem.
    pub fn round(&mut self, r: Rect, radius: i32, colorref: u32) {
        let rad = radius.min((r[2] - r[0]) / 2).min((r[3] - r[1]) / 2);
        if rad <= 0 {
            self.fill(r, colorref);
            return;
        }
        if !self.visible(r) {
            return;
        }
        self.fill([r[0] + rad, r[1], r[2] - rad, r[3]], colorref);
        self.fill([r[0], r[1] + rad, r[0] + rad, r[3] - rad], colorref);
        self.fill([r[2] - rad, r[1] + rad, r[2], r[3] - rad], colorref);
        for (bx, by, cx, cy) in [(r[0], r[1], r[0] + rad, r[1] + rad), (r[2] - rad, r[1], r[2] - rad, r[1] + rad), (r[0], r[3] - rad, r[0] + rad, r[3] - rad), (r[2] - rad, r[3] - rad, r[2] - rad, r[3] - rad)] {
            self.disc_in([bx, by, bx + rad, by + rad], cx * 16, cy * 16, rad * 16, colorref);
        }
    }

    /// Círculo cheio de centro (`cx`, `cy`) e raio `r`, em pixels.
    pub fn disc(&mut self, cx: i32, cy: i32, r: i32, colorref: u32) {
        self.round([cx - r, cy - r, cx + r, cy + r], r, colorref);
    }

    pub fn disc16(&mut self, cx: i32, cy: i32, r: i32, colorref: u32) {
        self.disc_in([(cx - r) >> 4, (cy - r) >> 4, ((cx + r) >> 4) + 1, ((cy + r) >> 4) + 1], cx, cy, r, colorref);
    }

    /// Anel: o contorno de um círculo de raio `r` (até o meio do traço) e traço de largura `w`.
    pub fn ring16(&mut self, cx: i32, cy: i32, r: i32, w: i32, colorref: u32) {
        let (outer, inner) = (r + w / 2, (r - w / 2).max(0));
        let (oo, ii) = (outer * outer, inner * inner);
        let far = (outer + REACH) * (outer + REACH);
        let hole = (inner - REACH).max(0) * (inner - REACH).max(0);
        let d2 = move |x: i32, y: i32| (x - cx) * (x - cx) + (y - cy) * (y - cy);
        self.shape(
            [(cx - outer) >> 4, (cy - outer) >> 4, ((cx + outer) >> 4) + 1, ((cy + outer) >> 4) + 1],
            colorref,
            |x, y| {
                let d = d2(x, y);
                // o traço é fino: não vale a pena procurar o pixel todo dentro
                if d >= far || (inner > REACH && d <= hole) { Some(false) } else { None }
            },
            |x, y| {
                let d = d2(x, y);
                d <= oo && d >= ii
            },
        );
    }

    /// Linha de largura `w` com as pontas redondas.
    pub fn line16(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, w: i32, colorref: u32) {
        let h = w / 2;
        let (dx, dy) = ((x1 - x0) as i64, (y1 - y0) as i64);
        let len2 = dx * dx + dy * dy;
        // a amostra está a até `reach` do segmento?
        let within = move |x: i32, y: i32, reach: i32| {
            let rr = (reach as i64) * (reach as i64);
            let (px, py) = ((x - x0) as i64, (y - y0) as i64);
            let dot = px * dx + py * dy;
            if dot <= 0 {
                px * px + py * py <= rr
            } else if dot >= len2 {
                let (qx, qy) = ((x - x1) as i64, (y - y1) as i64);
                qx * qx + qy * qy <= rr
            } else {
                // distância à reta: |cruz| / comprimento, comparada sem dividir
                let cross = px * dy - py * dx;
                cross * cross <= rr * len2
            }
        };
        let bbox = [(x0.min(x1) - h) >> 4, (y0.min(y1) - h) >> 4, ((x0.max(x1) + h) >> 4) + 1, ((y0.max(y1) + h) >> 4) + 1];
        self.shape(
            bbox,
            colorref,
            |x, y| {
                if !within(x, y, h + REACH) {
                    Some(false)
                } else if h > REACH && within(x, y, h - REACH) {
                    Some(true)
                } else {
                    None
                }
            },
            |x, y| within(x, y, h),
        );
    }

    /// Polígono cheio (regra par-ímpar), por linhas de varredura: 4 por pixel, e em cada uma a cobertura exata na
    /// horizontal.
    pub fn polygon16(&mut self, points: &[[i32; 2]], colorref: u32) {
        let (mut bx0, mut by0, mut bx1, mut by1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for p in points {
            bx0 = bx0.min(p[0]);
            by0 = by0.min(p[1]);
            bx1 = bx1.max(p[0]);
            by1 = by1.max(p[1]);
        }
        let [ox, oy] = self.origin;
        // em pixels, nas coordenadas de quem chama
        let (left, right) = (bx0 >> 4, (bx1 >> 4) + 1);
        let (top, bottom) = (((by0 >> 4) + oy).max(self.clip[1]), ((by1 >> 4) + 1 + oy).min(self.clip[3]));
        if points.len() < 3 || left + ox >= self.clip[2] || right + ox <= self.clip[0] || top >= bottom {
            return;
        }
        let color = pixel(colorref);
        // por pixel da linha: quanto dele está coberto, em 1/64 (4 varreduras de até 16)
        let mut cover: Vec<u32> = alloc::vec![0; (right - left) as usize];
        let mut crossings: Vec<i32> = Vec::with_capacity(points.len());
        for py in top..bottom {
            cover.fill(0);
            let ly = (py - oy) * 16;
            for sy in [2, 6, 10, 14] {
                let y = ly + sy;
                crossings.clear();
                let mut a = points[points.len() - 1];
                for &b in points {
                    if (a[1] > y) != (b[1] > y) {
                        crossings.push(a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
                    }
                    a = b;
                }
                crossings.sort_unstable();
                for span in crossings.chunks_exact(2) {
                    let (x0, x1) = (span[0].max(left * 16), span[1].min(right * 16));
                    let mut px = x0 >> 4;
                    while px * 16 < x1 {
                        let part = x1.min(px * 16 + 16) - x0.max(px * 16);
                        cover[(px - left) as usize] += part.max(0) as u32;
                        px += 1;
                    }
                }
            }
            let row = (py * self.w) as usize;
            for (i, c) in cover.iter().enumerate() {
                let px = left + i as i32 + ox;
                if *c != 0 && px >= self.clip[0] && px < self.clip[2] {
                    blend(&mut self.pixels[row + px as usize], color, (*c + 2) / 4);
                }
            }
        }
    }
}
