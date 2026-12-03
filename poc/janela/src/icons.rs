//! Os ícones da POC, desenhados por código (linhas, polígonos e círculos numa grade de 24): desenho nosso, nenhum
//! ícone de terceiros entra no repositório. Simples de propósito; o conjunto de verdade fica para depois.
use crate::canvas::Canvas;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Menu,
    Edit,
    Inbox,
    Article,
    Chat,
    Video,
    Search,
    Star,
    StarFilled,
    Delete,
    More,
    Back,
}

/// Desenha o ícone num quadrado de `size` pixels com o canto em (`x`, `y`).
pub fn icon(cv: &mut Canvas, icon: Icon, x: i32, y: i32, size: i32, color: u32) {
    // As coordenadas dos desenhos estão em quartos da grade de 24 (0 a 96); saem em 1/16 de pixel.
    let fx = |v: i32| x * 16 + v * size / 6;
    let fy = |v: i32| y * 16 + v * size / 6;
    let w = 8 * size / 6;
    let line = |cv: &mut Canvas, a: [i32; 2], b: [i32; 2]| cv.line16(fx(a[0]), fy(a[1]), fx(b[0]), fy(b[1]), w, color);
    let poly = |cv: &mut Canvas, points: &[[i32; 2]]| {
        let mut out = [[0i32; 2]; 12];
        for (o, p) in out.iter_mut().zip(points) {
            *o = [fx(p[0]), fy(p[1])];
        }
        cv.polygon16(&out[..points.len()], color);
    };
    const STAR: [[i32; 2]; 10] = [[48, 10], [59, 36], [86, 38], [65, 56], [72, 83], [48, 68], [24, 83], [31, 56], [10, 38], [37, 36]];
    match icon {
        Icon::Menu => {
            for v in [28, 48, 68] {
                line(cv, [14, v], [82, v]);
            }
        }
        Icon::Edit => {
            poly(cv, &[[56, 26], [70, 40], [32, 78], [16, 80], [18, 64]]);
            poly(cv, &[[62, 20], [68, 14], [82, 28], [76, 34]]);
        }
        Icon::Inbox => {
            for (a, b) in [([16, 16], [80, 16]), ([16, 16], [16, 80]), ([80, 16], [80, 80]), ([16, 80], [80, 80])] {
                line(cv, a, b);
            }
            poly(cv, &[[16, 54], [36, 54], [40, 64], [56, 64], [60, 54], [80, 54], [80, 80], [16, 80]]);
        }
        Icon::Article => {
            for (a, b) in [([16, 16], [80, 16]), ([16, 16], [16, 80]), ([80, 16], [80, 80]), ([16, 80], [80, 80])] {
                line(cv, a, b);
            }
            line(cv, [30, 34], [66, 34]);
            line(cv, [30, 48], [66, 48]);
            line(cv, [30, 62], [52, 62]);
        }
        Icon::Chat => {
            for (a, b) in [([14, 16], [82, 16]), ([14, 16], [14, 66]), ([82, 16], [82, 66]), ([14, 66], [82, 66])] {
                line(cv, a, b);
            }
            poly(cv, &[[14, 62], [34, 66], [14, 86]]);
        }
        Icon::Video => {
            for (a, b) in [([12, 28], [62, 28]), ([12, 28], [12, 68]), ([62, 28], [62, 68]), ([12, 68], [62, 68])] {
                line(cv, a, b);
            }
            poly(cv, &[[62, 42], [86, 28], [86, 68], [62, 54]]);
        }
        Icon::Search => {
            cv.ring16(fx(42), fy(42), 26 * size / 6, w, color);
            line(cv, [62, 62], [82, 82]);
        }
        Icon::Star => {
            for i in 0..10 {
                line(cv, STAR[i], STAR[(i + 1) % 10]);
            }
        }
        Icon::StarFilled => {
            poly(cv, &STAR);
            for i in 0..10 {
                line(cv, STAR[i], STAR[(i + 1) % 10]);
            }
        }
        Icon::Delete => {
            line(cv, [20, 26], [76, 26]);
            line(cv, [40, 16], [56, 16]);
            line(cv, [28, 28], [32, 80]);
            line(cv, [32, 80], [64, 80]);
            line(cv, [64, 80], [68, 28]);
        }
        Icon::More => {
            for v in [24, 48, 72] {
                cv.disc16(fx(48), fy(v), 7 * size / 6, color);
            }
        }
        Icon::Back => {
            line(cv, [18, 48], [80, 48]);
            line(cv, [18, 48], [42, 24]);
            line(cv, [18, 48], [42, 72]);
        }
    }
}
