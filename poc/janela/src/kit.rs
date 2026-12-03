//! Os componentes da POC de email, cada um com dois desenhos: o do Material e o do sistema operacional (que por sua
//! vez muda com o visual: 3.11, 9x, 10/11, nativo). A aplicação descreve a tela uma vez só, com estes componentes; o
//! tema escolhe o desenho e as medidas.
//!
//! No visual de sistema, cada componente vira o que aquele sistema teria no lugar: o item da navegação é um botão de
//! barra de ferramentas, o cartão da lista é uma linha de lista com a cor de seleção, o botão tonal é um botão de
//! apertar, a busca é um campo de edição.
use crate::app::Host;
use crate::canvas::{Canvas, Font, Rect};
use crate::icons::{Icon, icon};
use crate::m3::{AVATARS, Scheme, mix};
use crate::scaffold::{Metrics, Nav};
use crate::visual::*;

pub struct Fonts {
    /// O título da janela.
    pub frame: Font,
    pub title: Font,
    pub subject: Font,
    pub body: Font,
    pub bold: Font,
    pub small: Font,
}

pub struct Kit {
    pub theme: Theme,
    pub scheme: Scheme,
    pub fonts: Fonts,
}

impl Kit {
    pub fn new(host: &mut dyn Host, visual: Visual, host_colors: &[u32; 21]) -> Kit {
        // As fontes são as do host. O Material pede a Roboto, que não vem no Windows: fica a Segoe UI.
        let fonts = match visual {
            Visual::Material => Fonts { frame: host.font("Segoe UI", 15, false), title: host.font("Segoe UI", 29, false), subject: host.font("Segoe UI", 21, false), body: host.font("Segoe UI", 19, false), bold: host.font("Segoe UI", 19, true), small: host.font("Segoe UI", 16, false) },
            Visual::W311 => Fonts { frame: host.font("System", 16, true), title: host.font("System", 16, true), subject: host.font("System", 16, true), body: host.font("System", 16, true), bold: host.font("System", 16, true), small: host.font("System", 16, true) },
            Visual::W9x => Fonts { frame: host.font("MS Sans Serif", 13, true), title: host.font("MS Sans Serif", 16, true), subject: host.font("MS Sans Serif", 13, true), body: host.font("MS Sans Serif", 13, false), bold: host.font("MS Sans Serif", 13, true), small: host.font("MS Sans Serif", 13, false) },
            _ => Fonts { frame: host.font("Segoe UI", 15, false), title: host.font("Segoe UI", 24, false), subject: host.font("Segoe UI", 15, true), body: host.font("Segoe UI", 15, false), bold: host.font("Segoe UI", 15, true), small: host.font("Segoe UI", 15, false) },
        };
        Kit { theme: Theme::new(visual, host_colors), scheme: Scheme::light(), fonts }
    }

    pub fn material(&self) -> bool {
        self.theme.visual == Visual::Material
    }

    /// As medidas do scaffold neste tema.
    pub fn metrics(&self) -> Metrics {
        if self.material() { Metrics { rail: 80, rail_expanded: 220, bottom: 80, pad: 12, gap: 12, list: 360 } } else { Metrics { rail: 76, rail_expanded: 180, bottom: 54, pad: 8, gap: 8, list: 300 } }
    }

    pub fn background(&self) -> u32 {
        if self.material() { self.scheme.background } else { self.theme.c(COLOR_BTNFACE) }
    }

    pub fn ink(&self) -> u32 {
        if self.material() { self.scheme.on_surface } else { self.theme.c(COLOR_WINDOWTEXT) }
    }

    pub fn dim(&self) -> u32 {
        if self.material() { self.scheme.on_surface_variant } else { self.theme.c(COLOR_GRAYTEXT) }
    }

    /// O espaço de uma linha de texto na fonte.
    pub fn line(&self, font: &Font) -> i32 {
        font.height + if self.material() { 3 } else { 2 }
    }

    /// Avatar: um círculo com as iniciais.
    pub fn avatar(&self, cv: &mut Canvas, cx: i32, cy: i32, r: i32, initials: &str, color: usize) {
        cv.disc(cx, cy, r, AVATARS[color % AVATARS.len()]);
        let font = if r >= 18 { &self.fonts.bold } else { &self.fonts.small };
        cv.text(font, cx - font.width(initials) / 2, cy - font.height / 2, initials, 0xFFFFFF);
    }

    /// O selo com um número (mensagens não lidas), centrado em (`cx`, `cy`).
    pub fn badge(&self, cv: &mut Canvas, cx: i32, cy: i32, text: &str) {
        let font = &self.fonts.small;
        let r = font.height / 2 + 1;
        cv.disc(cx, cy, r, self.scheme.error);
        cv.text(font, cx - font.width(text) / 2, cy - font.height / 2, text, self.scheme.on_error);
    }

    /// Um destino da navegação, no rail, no rail expandido ou na barra de baixo.
    pub fn nav_item(&self, cv: &mut Canvas, r: Rect, nav: Nav, glyph: Icon, label: &str, selected: bool, hot: bool, badge: &str) {
        let cx = (r[0] + r[2]) / 2;
        let mid = (r[1] + r[3]) / 2;
        if self.material() {
            let s = &self.scheme;
            let fill = if selected { Some(if hot { mix(s.selected, s.on_selected, 20) } else { s.selected }) } else if hot { Some(mix(s.background, s.on_surface, 20)) } else { None };
            let ink = if selected { s.on_selected } else { s.on_surface_variant };
            if nav == Nav::RailExpanded {
                if let Some(c) = fill {
                    cv.round(r, (r[3] - r[1]) / 2, c);
                }
                icon(cv, glyph, r[0] + 16, mid - 12, 24, ink);
                cv.text(&self.fonts.bold, r[0] + 52, mid - self.fonts.bold.height / 2, label, ink);
                if !badge.is_empty() {
                    cv.text(&self.fonts.small, r[2] - 20 - self.fonts.small.width(badge), mid - self.fonts.small.height / 2, badge, ink);
                }
                return;
            }
            // o indicador é uma pílula em volta do ícone; o rótulo fica embaixo
            let (half, top) = if nav == Nav::Bottom { (32, r[1] + 12) } else { (28, r[1] + 4) };
            if let Some(c) = fill {
                cv.round([cx - half, top, cx + half, top + 32], 16, c);
            }
            icon(cv, glyph, cx - 12, top + 4, 24, ink);
            let font = &self.fonts.small;
            cv.text(font, cx - font.width(label) / 2, top + 36, label, if selected { s.on_surface } else { s.on_surface_variant });
            if !badge.is_empty() {
                self.badge(cv, cx + 12, top + 6, badge);
            }
            return;
        }
        // visual de sistema: um botão de barra de ferramentas, afundado quando é o destino atual
        let t = &self.theme;
        let face = t.c(COLOR_BTNFACE);
        let mut ink = t.c(COLOR_BTNTEXT);
        match t.painter() {
            Visual::W10 => {
                if selected {
                    cv.fill(r, mix(face, t.accent(), 50));
                    if nav == Nav::Bottom {
                        cv.fill([r[0], r[3] - 3, r[2], r[3]], t.accent());
                    } else {
                        cv.fill([r[0], r[1], r[0] + 3, r[3]], t.accent());
                    }
                } else if hot {
                    cv.fill(r, mix(face, ink, 22));
                }
            }
            Visual::W311 if selected => {
                // no 3.11 o item escolhido leva a cor de seleção
                cv.fill(r, t.c(COLOR_HIGHLIGHT));
                ink = t.c(COLOR_HIGHLIGHTTEXT);
            }
            _ => {
                if selected {
                    t.push(cv, r, true, false, false, false, face);
                } else if hot {
                    t.push(cv, r, false, false, false, true, face);
                }
            }
        }
        let o = (selected && t.painter() == Visual::W9x) as i32;
        let font = &self.fonts.small;
        if nav == Nav::RailExpanded {
            icon(cv, glyph, r[0] + 8 + o, mid - 9 + o, 18, ink);
            let end = cv.text(font, r[0] + 34 + o, mid - font.height / 2 + o, label, ink);
            if !badge.is_empty() {
                self.badge(cv, end + 14, mid, badge);
            }
        } else {
            icon(cv, glyph, cx - 10 + o, r[1] + 6 + o, 20, ink);
            cv.text(font, cx - font.width(label) / 2 + o, r[3] - 5 - font.height + o, label, ink);
            if !badge.is_empty() {
                self.badge(cv, cx + 14, r[1] + 9, badge);
            }
        }
    }

    /// O botão de ação principal (escrever): o FAB do Material, com o rótulo quando há espaço.
    pub fn fab(&self, cv: &mut Canvas, r: Rect, label: Option<&str>, hot: bool, pressed: bool) {
        let mid = (r[1] + r[3]) / 2;
        if self.material() {
            let s = &self.scheme;
            cv.round(r, 16, mix(s.fab, s.on_fab, if pressed { 40 } else if hot { 20 } else { 0 }));
            match label {
                Some(text) => {
                    icon(cv, Icon::Edit, r[0] + 16, mid - 12, 24, s.on_fab);
                    cv.text(&self.fonts.bold, r[0] + 52, mid - self.fonts.bold.height / 2, text, s.on_fab);
                }
                None => icon(cv, Icon::Edit, (r[0] + r[2]) / 2 - 12, mid - 12, 24, s.on_fab),
            }
            return;
        }
        let t = &self.theme;
        let o = t.push(cv, r, pressed, true, false, hot, t.c(COLOR_BTNFACE));
        let ink = t.c(COLOR_BTNTEXT);
        let font = &self.fonts.small;
        match label {
            Some(text) if r[2] - r[0] > 110 => {
                icon(cv, Icon::Edit, r[0] + 10 + o, mid - 9 + o, 18, ink);
                cv.text(font, r[0] + 36 + o, mid - font.height / 2 + o, text, ink);
            }
            Some(text) => {
                let cx = (r[0] + r[2]) / 2;
                icon(cv, Icon::Edit, cx - 10 + o, r[1] + 8 + o, 20, ink);
                cv.text(font, cx - font.width(text) / 2 + o, r[3] - 7 - font.height + o, text, ink);
            }
            None => icon(cv, Icon::Edit, (r[0] + r[2]) / 2 - 10 + o, mid - 10 + o, 20, ink),
        }
    }

    /// Botão só com ícone. `container`: a cor do fundo do botão (no Material; `None` = sem fundo); `under`: a cor do
    /// que está por baixo; `ink`: a cor do ícone.
    pub fn icon_button(&self, cv: &mut Canvas, r: Rect, glyph: Icon, hot: bool, pressed: bool, container: Option<u32>, under: u32, ink: u32, radius: i32) {
        let (cx, cy) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        if self.material() {
            let layer = if pressed { 40 } else if hot { 22 } else { 0 };
            if container.is_some() || layer > 0 {
                cv.round(r, radius, mix(container.unwrap_or(under), ink, layer));
            }
            icon(cv, glyph, cx - 12, cy - 12, 24, ink);
            return;
        }
        let t = &self.theme;
        let mut o = 0;
        if container.is_some() {
            o = t.push(cv, r, pressed, false, false, hot, under);
        } else if hot && t.painter() == Visual::W10 {
            cv.fill(r, mix(under, ink, 30));
        }
        let size = (r[3] - r[1] - 6).min(18);
        icon(cv, glyph, cx - size / 2 + o, cy - size / 2 + o, size, if container.is_some() { t.c(COLOR_BTNTEXT) } else { ink });
    }

    /// O campo de busca, com um ícone na frente.
    pub fn search(&self, cv: &mut Canvas, r: Rect, glyph: Icon, hot: bool, text: &str) {
        let mid = (r[1] + r[3]) / 2;
        if self.material() {
            let s = &self.scheme;
            cv.round(r, (r[3] - r[1]) / 2, s.bright);
            if hot {
                cv.disc(r[0] + 28, mid, 20, mix(s.bright, s.on_surface, 22));
            }
            icon(cv, glyph, r[0] + 16, mid - 12, 24, s.on_surface_variant);
            cv.text_fit(&self.fonts.body, r[0] + 56, mid - self.fonts.body.height / 2, r[2] - r[0] - 120, text, s.on_surface_variant);
            self.avatar(cv, r[2] - 28, mid, 16, "EK", 3);
            return;
        }
        let t = &self.theme;
        cv.fill(r, t.c(COLOR_WINDOW));
        t.field_frame(cv, r, false);
        let n = t.field_inset();
        if hot {
            cv.fill([r[0] + n, r[1] + n, r[0] + n + 22, r[3] - n], mix(t.c(COLOR_WINDOW), t.c(COLOR_WINDOWTEXT), 30));
        }
        icon(cv, glyph, r[0] + n + 3, mid - 8, 16, t.c(COLOR_WINDOWTEXT));
        cv.text_fit(&self.fonts.body, r[0] + n + 26, mid - self.fonts.body.height / 2, r[2] - r[0] - 34, text, t.c(COLOR_GRAYTEXT));
    }

    /// Botão com texto: tonal no Material, de apertar no visual de sistema.
    pub fn button(&self, cv: &mut Canvas, r: Rect, label: &str, hot: bool, pressed: bool) {
        if self.material() {
            let s = &self.scheme;
            cv.round(r, (r[3] - r[1]) / 2, mix(s.tonal, s.on_tonal, if pressed { 40 } else if hot { 20 } else { 0 }));
            cv.text_in(&self.fonts.bold, r, 1, label, s.on_tonal);
            return;
        }
        let t = &self.theme;
        let o = t.push(cv, r, pressed, false, false, hot, t.c(COLOR_WINDOW));
        cv.text_in(&self.fonts.body, [r[0] + o, r[1] + o, r[2] + o, r[3] + o], 1, label, t.c(COLOR_BTNTEXT));
    }

    /// O fundo de um item da lista. Devolve as cores do texto e do texto secundário sobre ele.
    pub fn list_item(&self, cv: &mut Canvas, r: Rect, selected: bool, hot: bool) -> (u32, u32) {
        if self.material() {
            let s = &self.scheme;
            let (bg, on) = if selected { (s.selected, s.on_selected) } else { (s.card, s.on_surface) };
            cv.round(r, 12, if hot { mix(bg, on, 16) } else { bg });
            return (on, if selected { mix(s.on_selected, s.selected, 60) } else { s.on_surface_variant });
        }
        let t = &self.theme;
        if selected {
            cv.fill(r, t.c(COLOR_HIGHLIGHT));
            let on = t.c(COLOR_HIGHLIGHTTEXT);
            return (on, mix(on, t.c(COLOR_HIGHLIGHT), 70));
        }
        let window = t.c(COLOR_WINDOW);
        cv.fill(r, if hot && t.painter() == Visual::W10 { mix(window, t.accent(), 28) } else { window });
        cv.line_h(r[0], r[2], r[3] - 1, mix(window, t.c(COLOR_WINDOWTEXT), 40));
        (t.c(COLOR_WINDOWTEXT), t.c(COLOR_GRAYTEXT))
    }

    /// O fundo de um pane: um cartão no Material; no visual de sistema, a área afundada de uma lista (`sunken`) ou
    /// nada.
    pub fn pane(&self, cv: &mut Canvas, r: Rect, sunken: bool) {
        if self.material() {
            if !sunken {
                cv.round(r, 12, self.scheme.card);
            }
        } else if sunken {
            cv.fill(r, self.theme.c(COLOR_WINDOW));
            self.theme.field_frame(cv, r, false);
        }
    }

    /// O fundo de uma mensagem no detalhe.
    pub fn message(&self, cv: &mut Canvas, r: Rect) {
        if self.material() {
            cv.round(r, 12, self.scheme.bright);
        } else {
            cv.fill(r, self.theme.c(COLOR_WINDOW));
            self.theme.field_frame(cv, r, false);
        }
    }

    /// A cor de fundo de uma mensagem (o que fica por baixo dos botões dentro dela).
    pub fn message_color(&self) -> u32 {
        if self.material() { self.scheme.bright } else { self.theme.c(COLOR_WINDOW) }
    }

    /// A cor do cabeçalho do detalhe.
    pub fn header_color(&self) -> u32 {
        if self.material() { self.scheme.card } else { self.theme.c(COLOR_BTNFACE) }
    }

    /// A linha que separa a navegação do corpo, no visual de sistema.
    pub fn nav_edge(&self, cv: &mut Canvas, r: Rect, nav: Nav) {
        if self.material() {
            return;
        }
        let (sh, hl) = (self.theme.c(COLOR_BTNSHADOW), self.theme.c(COLOR_BTNHIGHLIGHT));
        if nav == Nav::Bottom {
            cv.line_h(r[0], r[2], r[1], sh);
            cv.line_h(r[0], r[2], r[1] + 1, hl);
        } else {
            cv.line_v(r[2] - 2, r[1], r[3], sh);
            cv.line_v(r[2] - 1, r[1], r[3], hl);
        }
    }
}
