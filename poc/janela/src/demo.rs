//! A tela de exemplo: uma caixa de configuração com os controles que já têm desenho (botões, caixas de seleção,
//! botões de opção, grupos, campo e caixa de combinação), dentro da moldura do visual escolhido. O botão "Trocar
//! visual" passa por 3.11, 9x, 10/11 e nativo.
//!
//! Ainda não há edição de texto, lista aberta da caixa de combinação, teclado nem menus: é o mínimo para ver a
//! janela desenhada por nós responder ao mouse.
use crate::app::{App, Command, Host, Mouse, Reply, Window};
use crate::canvas::{Canvas, Font, Rect, inside};
use crate::frame::{self, Part};
use crate::visual::*;
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Group,
    Label,
    Check,
    Radio(u8),
    Field,
    Combo,
    Button,
    DefaultButton,
}

struct Widget {
    kind: Kind,
    text: &'static str,
    /// Na área do cliente do tamanho de projeto (`DESIGN`).
    rect: Rect,
    /// Acompanha a direita / o fundo da janela; `stretch`: só a borda direita acompanha.
    right: bool,
    bottom: bool,
    stretch: bool,
    on: bool,
}

/// O tamanho da área do cliente para o qual as posições foram escritas.
const DESIGN: [i32; 2] = [520, 300];

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Target {
    #[default]
    None,
    Frame(Part),
    Widget(usize),
}

pub struct Demo {
    theme: Theme,
    host_colors: [u32; 21],
    font: Font,
    title_font: Font,
    active: bool,
    hot: Target,
    pressed: Target,
    focus: Option<usize>,
    widgets: Vec<Widget>,
}

const SWITCH: usize = 14;
const OK: usize = 15;
const CANCEL: usize = 16;

impl Demo {
    pub fn new(host: &mut dyn Host, visual: Visual) -> Demo {
        let w = |kind, text, rect| Widget { kind, text, rect, right: false, bottom: false, stretch: false, on: false };
        let mut widgets = alloc::vec![
            w(Kind::Group, "Vídeo", [12, 8, 252, 150]),
            w(Kind::Radio(0), "Janela", [26, 30, 240, 48]),
            w(Kind::Radio(0), "Tela cheia", [26, 52, 240, 70]),
            w(Kind::Radio(0), "Janela sem bordas", [26, 74, 240, 92]),
            w(Kind::Check, "Manter a proporção", [26, 100, 240, 118]),
            w(Kind::Check, "Suavizar a imagem", [26, 122, 240, 140]),
            w(Kind::Group, "Som", [264, 8, 508, 150]),
            w(Kind::Label, "Dispositivo de saída:", [278, 30, 496, 46]),
            w(Kind::Combo, "Alto-falantes (padrão)", [278, 50, 496, 73]),
            w(Kind::Check, "Sem som", [278, 86, 496, 104]),
            w(Kind::Check, "Som em 16 bits", [278, 108, 496, 126]),
            w(Kind::Label, "Pasta da box:", [12, 162, 300, 178]),
            w(Kind::Field, "C:\\BOXES\\WINDOWS-311", [12, 182, 508, 205]),
            w(Kind::Label, "", [12, 262, 150, 288]),
            w(Kind::Button, "Trocar visual", [150, 262, 270, 288]),
            w(Kind::DefaultButton, "OK", [322, 262, 410, 288]),
            w(Kind::Button, "Cancelar", [420, 262, 508, 288]),
        ];
        widgets[1].on = true;
        widgets[4].on = true;
        widgets[10].on = true;
        for i in [0, 6, 8, 12] {
            widgets[i].stretch = true;
        }
        for i in [7, 9, 10] {
            widgets[i].stretch = true;
        }
        for i in [13, 14] {
            widgets[i].bottom = true;
        }
        for i in [15, 16] {
            widgets[i].bottom = true;
            widgets[i].right = true;
        }
        let host_colors = host.system_colors();
        let (font, title_font) = Demo::fonts(host, visual);
        Demo { theme: Theme::new(visual, &host_colors), host_colors, font, title_font, active: true, hot: Target::None, pressed: Target::None, focus: Some(OK), widgets }
    }

    /// As fontes do host que cada visual usa (a do texto e a do título).
    fn fonts(host: &mut dyn Host, visual: Visual) -> (Font, Font) {
        match visual.painter() {
            Visual::W311 => (host.font("System", 16, true), host.font("System", 16, true)),
            Visual::W9x => (host.font("MS Sans Serif", 13, false), host.font("MS Sans Serif", 13, true)),
            _ => (host.font("Segoe UI", 15, false), host.font("Segoe UI", 15, false)),
        }
    }

    pub fn set_visual(&mut self, host: &mut dyn Host, visual: Visual) {
        self.theme = Theme::new(visual, &self.host_colors);
        (self.font, self.title_font) = Demo::fonts(host, visual);
    }

    pub fn visual(&self) -> Visual {
        self.theme.visual
    }

    /// O retângulo de um controle numa área do cliente de `cw` por `ch`.
    fn rect(&self, i: usize, cw: i32, ch: i32) -> Rect {
        let w = &self.widgets[i];
        let (dx, dy) = ((cw - DESIGN[0]).max(0), (ch - DESIGN[1]).max(0));
        let mut r = w.rect;
        if w.right {
            r[0] += dx;
            r[2] += dx;
        }
        if w.stretch {
            // os dois grupos dividem a largura; o que está na metade direita também anda
            let half = dx / 2;
            if w.rect[0] >= 260 {
                r[0] += half;
                r[2] += dx;
            } else if w.rect[2] > 260 {
                r[2] += dx;
            } else {
                r[2] += half;
            }
        }
        if w.bottom {
            r[1] += dy;
            r[3] += dy;
        }
        r
    }

    fn target(&self, win: Window, x: i32, y: i32) -> Target {
        let l = frame::layout(self.theme.visual, win.w, win.h, win.maximized);
        match frame::hit(&l, x, y, win.w, win.h, win.maximized) {
            Part::Client => {
                let (cx, cy) = (x - l.client[0], y - l.client[1]);
                let (cw, ch) = (l.client[2] - l.client[0], l.client[3] - l.client[1]);
                for (i, w) in self.widgets.iter().enumerate() {
                    if !matches!(w.kind, Kind::Group | Kind::Label) && inside(self.rect(i, cw, ch), cx, cy) {
                        return Target::Widget(i);
                    }
                }
                Target::None
            }
            Part::None => Target::None,
            part => Target::Frame(part),
        }
    }

    fn click(&mut self, host: &mut dyn Host, i: usize) -> Command {
        match self.widgets[i].kind {
            Kind::Check | Kind::Combo => self.widgets[i].on = !self.widgets[i].on,
            Kind::Radio(group) => {
                for w in &mut self.widgets {
                    if w.kind == Kind::Radio(group) {
                        w.on = false;
                    }
                }
                self.widgets[i].on = true;
            }
            Kind::Button | Kind::DefaultButton => match i {
                SWITCH => self.set_visual(host, self.theme.visual.next()),
                OK | CANCEL => return Command::Close,
                _ => {}
            },
            _ => {}
        }
        Command::None
    }

    fn paint_widget(&self, cv: &mut Canvas, i: usize, r: Rect) {
        let (t, w, font) = (&self.theme, &self.widgets[i], &self.font);
        let (hot, pressed, focused) = (self.hot == Target::Widget(i), self.pressed == Target::Widget(i) && self.hot == Target::Widget(i), self.focus == Some(i));
        let ink = t.c(COLOR_WINDOWTEXT);
        let mid = (r[1] + r[3]) / 2;
        match w.kind {
            Kind::Group => {
                t.group(cv, [r[0], r[1] + font.height / 2, r[2], r[3]]);
                let tw = font.width(w.text);
                cv.fill([r[0] + 7, r[1], r[0] + 11 + tw, r[1] + font.height], t.face());
                cv.text(font, r[0] + 9, r[1], w.text, ink);
            }
            Kind::Label => {
                let text = if i == 13 { self.theme.visual.name() } else { w.text };
                let x = if i == 13 { cv.text(font, r[0], mid - font.height / 2, "Visual: ", ink) } else { r[0] };
                cv.text(font, x, mid - font.height / 2, text, ink);
            }
            Kind::Check | Kind::Radio(_) => {
                let b = [r[0], mid - 6, r[0] + 13, mid + 7];
                if w.kind == Kind::Check {
                    t.checkbox(cv, b, w.on as u8, pressed);
                } else {
                    t.radio(cv, [b[0], b[1], b[0] + 12, b[1] + 12], w.on, pressed);
                }
                let x = r[0] + 19;
                let end = cv.text(font, x, mid - font.height / 2, w.text, ink);
                if focused && t.focus_dots() {
                    t.focus_rect(cv, [x - 2, mid - font.height / 2 - 1, end + 2, mid - font.height / 2 + font.height + 1]);
                }
            }
            Kind::Field | Kind::Combo => {
                cv.fill(r, t.c(COLOR_WINDOW));
                t.field_frame(cv, r, focused);
                let n = t.field_inset();
                let mut text_right = r[2] - n - 3;
                if w.kind == Kind::Combo {
                    let b = [r[2] - n - 17, r[1] + n, r[2] - n, r[3] - n];
                    t.drop_button(cv, b, w.on || pressed);
                    text_right = b[0] - 2;
                }
                cv.text_in(font, [r[0] + n + 3, r[1], text_right, r[3]], 0, w.text, ink);
            }
            Kind::Button | Kind::DefaultButton => {
                let o = t.push(cv, r, pressed, w.kind == Kind::DefaultButton, focused, hot, t.face());
                cv.text_in(font, [r[0] + o, r[1] + o, r[2] + o, r[3] + o], 1, w.text, t.c(COLOR_BTNTEXT));
                if focused && t.focus_dots() {
                    t.focus_rect(cv, [r[0] + 4 + o, r[1] + 4 + o, r[2] - 4 + o, r[3] - 4 + o]);
                }
            }
        }
    }
}

impl App for Demo {
    fn title(&self) -> &str {
        "Universal UI"
    }

    fn part(&mut self, win: Window, x: i32, y: i32) -> Part {
        let l = frame::layout(self.theme.visual, win.w, win.h, win.maximized);
        frame::hit(&l, x, y, win.w, win.h, win.maximized)
    }

    fn mouse(&mut self, host: &mut dyn Host, win: Window, kind: Mouse, x: i32, y: i32) -> Reply {
        let over = if kind == Mouse::Leave { Target::None } else { self.target(win, x, y) };
        let mut reply = Reply { repaint: over != self.hot, areas: alloc::vec::Vec::new(), scroll: None, command: Command::None };
        self.hot = over;
        match kind {
            Mouse::Down | Mouse::DoubleClick => {
                self.pressed = over;
                if let Target::Widget(i) = over {
                    self.focus = Some(i);
                }
                // no 3.11 não há botão de fechar: fecha-se com dois cliques na caixa do menu de sistema
                if kind == Mouse::DoubleClick && over == Target::Frame(Part::Sys) {
                    reply.command = Command::Close;
                }
                reply.repaint = true;
            }
            Mouse::Up => {
                let pressed = core::mem::take(&mut self.pressed);
                if pressed == over {
                    reply.command = match pressed {
                        Target::Frame(Part::Min) => Command::Minimize,
                        Target::Frame(Part::Max) => Command::ToggleMaximize,
                        Target::Frame(Part::Close) => Command::Close,
                        Target::Widget(i) => self.click(host, i),
                        _ => Command::None,
                    };
                }
                reply.repaint = true;
            }
            _ => {}
        }
        reply
    }

    fn activate(&mut self, _win: Window, active: bool) -> Reply {
        let changed = self.active != active;
        self.active = active;
        Reply { repaint: changed, areas: alloc::vec::Vec::new(), scroll: None, command: Command::None }
    }

    fn paint(&mut self, cv: &mut Canvas, win: Window) {
        let l = frame::layout(self.theme.visual, win.w, win.h, win.maximized);
        let part = |t: Target| if let Target::Frame(p) = t { p } else { Part::None };
        let pressed = if self.pressed == self.hot { part(self.pressed) } else { Part::None };
        let state = frame::State { title: self.title(), active: self.active, maximized: win.maximized, hot: part(self.hot), pressed };
        frame::paint(&self.theme, cv, &self.title_font, &l, &state);
        let saved = cv.enter(l.client);
        let (cw, ch) = (l.client[2] - l.client[0], l.client[3] - l.client[1]);
        cv.fill([0, 0, cw, ch], self.theme.face());
        for i in 0..self.widgets.len() {
            self.paint_widget(cv, i, self.rect(i, cw, ch));
        }
        cv.leave(saved);
    }
}
