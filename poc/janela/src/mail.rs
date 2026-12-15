//! A POC de cliente de email: o layout canônico de lista e detalhe do Material Design 3.
//!
//! - A navegação é uma barra embaixo na janela estreita, um rail na média e um rail expandido na grande.
//! - O corpo mostra a lista e o detalhe lado a lado quando há largura; se não, um de cada vez (abrir uma mensagem
//!   troca a lista pelo detalhe, e o detalhe ganha o botão de voltar).
//! - O tema é o Material ou o visual de um sistema operacional (3.11, 9x, 10/11, nativo); o botão de menu troca.
//!
//! A tela é descrita uma vez; `scaffold` decide a estrutura pela largura e `kit` desenha cada componente no tema.
//! Não há teclado, edição, nem os outros destinos: escrever, responder e os outros itens da navegação só respondem
//! ao clique. O texto é Latin-1 (as fontes da POC só montam esses caracteres).
use crate::app::{App, Command, Host, Key, Mouse, Reply, Window};
use crate::canvas::{Canvas, Rect, inside};
use crate::frame::{self, Part};
use crate::icons::Icon;
use crate::kit::Kit;
use crate::m3::mix;
use crate::scaffold::{self, Class, Nav, Scaffold};
use crate::visual::*;
use alloc::string::String;
use alloc::vec::Vec;

struct Message {
    from: &'static str,
    initials: &'static str,
    color: usize,
    time: &'static str,
    body: &'static str,
}

struct Mail {
    subject: &'static str,
    to: &'static str,
    thread: &'static [Message],
    starred: bool,
}

const fn msg(from: &'static str, initials: &'static str, color: usize, time: &'static str, body: &'static str) -> Message {
    Message { from, initials, color, time, body }
}

fn mails() -> Vec<Mail> {
    let m = |subject, to, thread| Mail { subject, to, thread, starred: false };
    alloc::vec![
        m("Feijoada de sábado", "Para mim, Zeca e Lia", const { &[
            msg("Dona Marta", "DM", 1, "há 10 min", "Tudo bem por aí? Ontem passei naquele restaurante de que você gosta e pedi a feijoada completa. Comendo, lembrei de você. Sábado eu faço uma aqui em casa: traga a farinha e a fome."),
        ] }),
        m("Clube do jantar", "Para mim, Zeca e Lia", const { &[
            msg("Sofia Duarte", "SD", 0, "há 20 min", "Acho que chegou a hora de a gente experimentar aquela casa de massas nova do centro, a que não tem cardápio. Alguém tem outra sugestão para o clube do jantar desta semana? Estou muito curiosa com a ideia de um restaurante em que ninguém escolhe o próprio prato: pode ser divertido, pode ser um desastre, pode ser os dois :)\n\nSofia"),
            msg("Eu", "EK", 3, "há 4 min", "Boa! Eu tinha esquecido desse lugar. Topo arriscar nesta semana e deixar o controle na mão da cozinha. Se der errado, a sobremesa é por minha conta.\n\nAlguém consegue reservar para as oito? Somos cinco, seis se o Zeca levar a irmã."),
            msg("Lia Macedo", "LM", 2, "há 2 min", "Reservo eu. Mesa para seis, às oito, em nome do clube."),
        ] }),
        m("Este programa de culinária é a sua cara", "Para mim", const { &[
            msg("Lia Macedo", "LM", 2, "há 2 horas", "Você ia adorar o programa de culinária que comecei a ver. Quem produz é um baterista que largou a banda para cozinhar, e cada episódio é numa cozinha de rua diferente. O terceiro é todo sobre caldos, e eu pensei em você do começo ao fim."),
        ] }),
        m("Orçamento do conserto", "Para mim", const { &[
            msg("Oficina do Raul", "OR", 4, "há 3 horas", "Bom dia. Segue o orçamento do conserto: troca das pastilhas, alinhamento e uma lâmpada da lanterna traseira. Fica pronto na quinta, até o meio-dia. Se quiser que eu veja também o barulho na porta, me avise até amanhã."),
        ] }),
        m("Fotos da trilha", "Para mim, Bia e Tom", const { &[
            msg("Bia Nogueira", "BN", 5, "ontem", "Subi as fotos da trilha para a pasta de sempre. As do mirante ficaram ótimas, apesar da neblina. A do Tom escorregando na lama é a melhor de todas, e ele já pediu para ninguém publicar, então é claro que vai para o grupo."),
            msg("Tom Reis", "TR", 0, "ontem", "Eu vi essa ameaça. Lembrem que eu também tenho fotos de vocês na subida."),
        ] }),
        m("Reunião de condomínio", "Para os moradores", const { &[
            msg("Síndico", "SI", 1, "ontem", "Prezados, a reunião de condomínio fica para a terça que vem, às 19h30, no salão. Na pauta: a pintura da fachada, o portão da garagem e o horário da obra do 302. Quem não puder ir pode mandar o voto por escrito."),
        ] }),
        m("Sua assinatura vence em 5 dias", "Para mim", const { &[
            msg("Jornal da Cidade", "JC", 4, "segunda", "Olá! Sua assinatura vence em 5 dias. Para continuar recebendo a edição de domingo em casa e o acesso completo ao site, renove até sexta. Quem renova por um ano ganha dois meses."),
        ] }),
        m("Receita do pão", "Para mim", const { &[
            msg("Vó Nena", "VN", 2, "domingo", "Meu filho, a receita do pão é esta: um quilo de farinha, dois ovos, um copo de leite morno, uma colher de fermento, sal e paciência. Sova bem e deixa crescer até dobrar. Não abre o forno antes da hora, que ele murcha."),
        ] }),
    ]
}

const NAV: [(Icon, &str, &str); 4] = [(Icon::Inbox, "Entrada", "4"), (Icon::Article, "Artigos", ""), (Icon::Chat, "Conversas", ""), (Icon::Video, "Vídeo", "")];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Target {
    #[default]
    None,
    Frame(Part),
    /// O botão de menu: nesta POC, troca o tema.
    Menu,
    Fab,
    Nav(usize),
    Mail(usize),
    Star(usize),
    /// A estrela de uma mensagem do detalhe (sem efeito ainda).
    MessageStar(usize),
    Back,
    Delete,
    More,
    Reply,
    ReplyAll,
}

type Hits = Vec<(Rect, Target)>;

/// Registra que `r` (nas coordenadas atuais do canvas) é de `target`, cortado pelos limites de quem desenha (e não
/// pela área repintada: as regiões são sempre as da janela inteira).
fn mark(cv: &Canvas, hits: &mut Hits, r: Rect, target: Target) {
    let [ox, oy] = cv.origin;
    let b = cv.bounds;
    let c = [(r[0] + ox).max(b[0]), (r[1] + oy).max(b[1]), (r[2] + ox).min(b[2]), (r[3] + oy).min(b[3])];
    if c[0] < c[2] && c[1] < c[3] {
        hits.push((c, target));
    }
}

pub struct MailApp {
    kit: Kit,
    host_colors: [u32; 21],
    active: bool,
    hot: Target,
    pressed: Target,
    nav: usize,
    selected: usize,
    /// Com um pane só: o detalhe está aberto no lugar da lista.
    open: bool,
    mails: Vec<Mail>,
    list_scroll: i32,
    detail_scroll: i32,
    list_max: i32,
    detail_max: i32,
    /// Onde a lista e o detalhe rolam, em coordenadas da janela (da última pintura).
    list_area: Rect,
    detail_area: Rect,
    /// Da última pintura: há dois panes, e onde está o do detalhe (coordenadas da janela).
    two: bool,
    detail_pane: Rect,
    /// O botão de escrever, quando flutua sobre a lista (janela compacta): ele não rola com ela.
    overlay: Rect,
    /// O que cada região da janela é, da última pintura; as de cima vêm depois.
    hits: Hits,
}

impl MailApp {
    pub fn new(host: &mut dyn Host, visual: Visual) -> MailApp {
        let host_colors = host.system_colors();
        let mut mails = mails();
        mails[4].starred = true;
        MailApp { kit: Kit::new(host, visual, &host_colors), host_colors, active: true, hot: Target::None, pressed: Target::None, nav: 0, selected: 1, open: false, mails, list_scroll: 0, detail_scroll: 0, list_max: 0, detail_max: 0, list_area: [0; 4], detail_area: [0; 4], two: false, detail_pane: [0; 4], overlay: [0; 4], hits: Vec::new() }
    }

    pub fn visual(&self) -> Visual {
        self.kit.theme.visual
    }

    pub fn set_visual(&mut self, host: &mut dyn Host, visual: Visual) {
        self.kit = Kit::new(host, visual, &self.host_colors);
    }

    /// Com um pane só, mostra o detalhe (ou volta para a lista).
    pub fn show_detail(&mut self, open: bool) {
        self.open = open;
    }

    pub fn selected_subject(&self) -> &str {
        self.mails.get(self.selected).map_or("", |m| m.subject)
    }

    fn hot(&self, t: Target) -> bool {
        self.hot == t
    }

    fn down(&self, t: Target) -> bool {
        self.pressed == t && self.hot == t
    }

    // ------------------------------------------------------------------------------------------------ navegação

    fn paint_nav(&self, cv: &mut Canvas, hits: &mut Hits, sc: &Scaffold) {
        let (k, r, m) = (&self.kit, sc.nav_rect, self.kit.material());
        k.nav_edge(cv, r, sc.nav);
        let item = |cv: &mut Canvas, hits: &mut Hits, i: usize, rect: Rect| {
            let t = Target::Nav(i);
            k.nav_item(cv, rect, sc.nav, NAV[i].0, NAV[i].1, self.nav == i, self.hot(t), NAV[i].2);
            mark(cv, hits, rect, t);
        };
        if sc.nav == Nav::Bottom {
            let w = (r[2] - r[0]) / NAV.len() as i32;
            for i in 0..NAV.len() {
                item(cv, hits, i, [r[0] + i as i32 * w, r[1] + 2 * !m as i32, r[0] + (i as i32 + 1) * w, r[3]]);
            }
            return;
        }
        let expanded = sc.nav == Nav::RailExpanded;
        let (menu, fab, first, step, item_rect): (Rect, Rect, i32, i32, Rect) = match (m, expanded) {
            (true, false) => ([r[0] + 16, 8, r[0] + 64, 56], [r[0] + 12, 64, r[0] + 68, 120], 144, 64, [r[0], 0, r[2], 60]),
            (true, true) => ([r[0] + 12, 8, r[0] + 60, 56], [r[0] + 16, 64, r[0] + 166, 120], 144, 60, [r[0] + 12, 0, r[2] - 12, 56]),
            (false, false) => ([r[0] + 6, 6, r[2] - 8, 34], [r[0] + 6, 40, r[2] - 8, 94], 104, 54, [r[0] + 6, 0, r[2] - 8, 50]),
            (false, true) => ([r[0] + 6, 6, r[0] + 40, 34], [r[0] + 6, 40, r[2] - 8, 70], 82, 30, [r[0] + 6, 0, r[2] - 8, 28]),
        };
        let bg = k.background();
        k.icon_button(cv, menu, Icon::Menu, self.hot(Target::Menu), self.down(Target::Menu), if m { None } else { Some(bg) }, bg, k.ink(), 24);
        mark(cv, hits, menu, Target::Menu);
        k.fab(cv, fab, if expanded || !m { Some("Escrever") } else { None }, self.hot(Target::Fab), self.down(Target::Fab));
        mark(cv, hits, fab, Target::Fab);
        for i in 0..NAV.len() {
            let y = first + i as i32 * step;
            item(cv, hits, i, [item_rect[0], y, item_rect[2], y + item_rect[3]]);
        }
    }

    // ---------------------------------------------------------------------------------------------------- lista

    fn item_height(&self) -> i32 {
        let (k, f) = (&self.kit, &self.kit.fonts);
        if k.material() { 16 + 40 + 12 + f.subject.height + 6 + 2 * k.line(&f.body) + 14 } else { 5 + 3 * k.line(&f.body) + 6 }
    }

    /// A primeira mensagem de um email, numa linha só (o resumo da lista).
    fn snippet(mail: &Mail) -> &'static str {
        mail.thread[0].body.split('\n').next().unwrap_or("")
    }

    fn paint_item(&self, cv: &mut Canvas, hits: &mut Hits, i: usize, r: Rect) {
        let (k, f, mail) = (&self.kit, &self.kit.fonts, &self.mails[i]);
        let first = &mail.thread[0];
        let w = r[2] - r[0];
        let selected = self.selected == i;
        let star_target = Target::Star(i);
        let star = if k.material() {
            [r[2] - 56, r[1] + 16, r[2] - 16, r[1] + 56]
        } else {
            let line = k.line(&f.body);
            [r[2] - 26, r[1] + 4 + line, r[2] - 6, r[1] + 4 + line + 18]
        };
        mark(cv, hits, r, Target::Mail(i));
        mark(cv, hits, star, star_target);
        // as regiões valem sempre; o desenho, só se o item toca a área que está sendo repintada
        if !cv.visible(r) {
            return;
        }
        let (ink, dim) = k.list_item(cv, r, selected, self.hot(Target::Mail(i)));
        let star_icon = if mail.starred { Icon::StarFilled } else { Icon::Star };
        if k.material() {
            let s = &k.scheme;
            k.avatar(cv, r[0] + 36, r[1] + 36, 20, first.initials, first.color);
            cv.text_fit(&f.small, r[0] + 68, r[1] + 19, w - 68 - 64, first.from, ink);
            cv.text(&f.small, r[0] + 68, r[1] + 19 + f.small.height + 1, first.time, dim);
            let container = if selected { mix(s.selected, 0xFFFFFF, 150) } else { s.bright };
            k.icon_button(cv, star, star_icon, self.hot(star_target), self.down(star_target), Some(container), container, if mail.starred { s.primary } else { dim }, 20);
            let y = r[1] + 68;
            cv.text_fit(&f.subject, r[0] + 16, y, w - 32, mail.subject, ink);
            let y = y + f.subject.height + 6;
            let text = MailApp::snippet(mail);
            let lines = f.body.wrap(text, w - 32);
            cv.text(&f.body, r[0] + 16, y, lines[0], dim);
            if lines.len() > 1 {
                let rest = &text[lines[1].as_ptr() as usize - text.as_ptr() as usize..];
                cv.text_fit(&f.body, r[0] + 16, y + k.line(&f.body), w - 32, rest, dim);
            }
        } else {
            let line = k.line(&f.body);
            let tw = f.small.width(first.time);
            cv.text_fit(&f.bold, r[0] + 6, r[1] + 5, w - 22 - tw, first.from, ink);
            cv.text(&f.small, r[2] - 8 - tw, r[1] + 5, first.time, dim);
            let under = if selected { k.theme.c(COLOR_HIGHLIGHT) } else { k.theme.c(COLOR_WINDOW) };
            k.icon_button(cv, star, star_icon, self.hot(star_target), false, None, under, ink, 0);
            cv.text_fit(&f.subject, r[0] + 6, r[1] + 5 + line, w - 38, mail.subject, ink);
            cv.text_fit(&f.body, r[0] + 6, r[1] + 5 + 2 * line, w - 14, MailApp::snippet(mail), dim);
        }
    }

    fn paint_list(&mut self, cv: &mut Canvas, hits: &mut Hits, r: Rect, compact: bool) {
        let m = self.kit.material();
        let search = [r[0], r[1], r[2], r[1] + if m { 56 } else { 24 }];
        // na janela estreita não há rail: o botão de menu fica na frente da busca
        let lead = [search[0], search[1], search[0] + if m { 56 } else { 26 }, search[3]];
        self.kit.search(cv, search, if compact { Icon::Menu } else { Icon::Search }, compact && self.hot(Target::Menu), "Buscar nas mensagens");
        if compact {
            mark(cv, hits, lead, Target::Menu);
        }
        let area = [r[0], search[3] + if m { 8 } else { 6 }, r[2], r[3]];
        self.kit.pane(cv, area, true);
        let n = if m { 0 } else { self.kit.theme.field_inset() };
        let view = [area[0] + n, area[1] + n, area[2] - n, area[3] - n];
        let (h, gap) = (self.item_height(), if m { 8 } else { 0 });
        let content = self.mails.len() as i32 * (h + gap) - gap;
        self.list_max = (content - (view[3] - view[1])).max(0);
        self.list_scroll = self.list_scroll.clamp(0, self.list_max);
        let saved = cv.enter(view);
        self.list_area = cv.bounds;
        let (vw, vh) = (view[2] - view[0], view[3] - view[1]);
        for i in 0..self.mails.len() {
            let y = i as i32 * (h + gap) - self.list_scroll;
            if y < vh && y + h > 0 {
                self.paint_item(cv, hits, i, [0, y, vw, y + h]);
            }
        }
        cv.leave(saved);
    }

    // -------------------------------------------------------------------------------------------------- detalhe

    /// (linhas do corpo, altura) de uma mensagem numa largura `w`.
    fn message_layout(&self, message: &'static Message, w: i32, first: bool) -> (Vec<&'static str>, i32) {
        let (k, f) = (&self.kit, &self.kit.fonts);
        if k.material() {
            let lines = f.subject.wrap(message.body, w - 40);
            let h = 108 + lines.len() as i32 * (f.subject.height + 5) + if first { 56 } else { 0 } + 20;
            (lines, h)
        } else {
            let lines = f.body.wrap(message.body, w - 20);
            let line = k.line(&f.body);
            let h = 8 + 2 * line + 8 + lines.len() as i32 * line + if first { 34 } else { 0 } + 10;
            (lines, h)
        }
    }

    fn paint_message(&self, cv: &mut Canvas, hits: &mut Hits, index: usize, message: &'static Message, to: &str, lines: &[&str], r: Rect, first: bool) {
        let (k, f) = (&self.kit, &self.kit.fonts);
        k.message(cv, r);
        let (ink, dim) = (k.ink(), k.dim());
        let star_target = Target::MessageStar(index);
        if k.material() {
            k.avatar(cv, r[0] + 40, r[1] + 40, 20, message.initials, message.color);
            cv.text(&f.small, r[0] + 72, r[1] + 23, message.from, ink);
            cv.text(&f.small, r[0] + 72, r[1] + 23 + f.small.height + 1, message.time, dim);
            let star = [r[2] - 60, r[1] + 20, r[2] - 20, r[1] + 60];
            k.icon_button(cv, star, Icon::Star, self.hot(star_target), self.down(star_target), Some(k.scheme.card), k.scheme.card, dim, 20);
            mark(cv, hits, star, star_target);
            cv.text_fit(&f.small, r[0] + 20, r[1] + 76, r[2] - r[0] - 40, to, dim);
            let step = f.subject.height + 5;
            let mut y = r[1] + 108;
            for text in lines {
                cv.text(&f.subject, r[0] + 20, y, text, ink);
                y += step;
            }
            if first {
                let (y, mid) = (y + 16, (r[0] + r[2]) / 2);
                for (target, label, b) in [(Target::Reply, "Responder", [r[0] + 20, y, mid - 4, y + 40]), (Target::ReplyAll, "Responder a todos", [mid + 4, y, r[2] - 20, y + 40])] {
                    k.button(cv, b, label, self.hot(target), self.down(target));
                    mark(cv, hits, b, target);
                }
            }
        } else {
            let line = k.line(&f.body);
            let tw = f.small.width(message.time);
            cv.text(&f.bold, r[0] + 10, r[1] + 8, message.from, ink);
            cv.text(&f.small, r[2] - 10 - tw, r[1] + 8, message.time, dim);
            cv.text_fit(&f.small, r[0] + 10, r[1] + 8 + line, r[2] - r[0] - 20, to, dim);
            let mut y = r[1] + 8 + 2 * line + 8;
            for text in lines {
                cv.text(&f.body, r[0] + 10, y, text, ink);
                y += line;
            }
            if first {
                let y = y + 8;
                for (target, label, b) in [(Target::Reply, "Responder", [r[0] + 10, y, r[0] + 100, y + 24]), (Target::ReplyAll, "Responder a todos", [r[0] + 108, y, r[0] + 248, y + 24])] {
                    k.button(cv, b, label, self.hot(target), self.down(target));
                    mark(cv, hits, b, target);
                }
            }
        }
    }

    fn paint_detail(&mut self, cv: &mut Canvas, hits: &mut Hits, r: Rect, back: bool) {
        let m = self.kit.material();
        self.kit.pane(cv, r, false);
        let Some(mail) = self.mails.get(self.selected) else {
            cv.text(&self.kit.fonts.body, r[0] + 20, r[1] + 20, "Nenhuma mensagem selecionada.", self.kit.dim());
            self.detail_area = [0; 4];
            return;
        };
        let (subject, to, thread) = (mail.subject, mail.to, mail.thread);
        let header_h;
        {
            let (k, f) = (&self.kit, &self.kit.fonts);
            let under = k.header_color();
            header_h = if m { 76 } else { f.title.height + f.small.height + 12 };
            let mut x = r[0] + if m { 20 } else { 2 };
            if back {
                let b = if m { [r[0] + 12, r[1] + 18, r[0] + 52, r[1] + 58] } else { [r[0], r[1] + 4, r[0] + 28, r[1] + 28] };
                k.icon_button(cv, b, Icon::Back, self.hot(Target::Back), self.down(Target::Back), if m { None } else { Some(under) }, under, k.ink(), 20);
                mark(cv, hits, b, Target::Back);
                x = b[2] + 8;
            }
            // os botões do cabeçalho, da direita para a esquerda
            let (size, top, gap, edge) = if m { ([40, 40], r[1] + 18, 8, 16) } else { ([28, 24], r[1] + 4, 4, 0) };
            let mut right = r[2] - edge;
            for (target, glyph) in [(Target::More, Icon::More), (Target::Delete, Icon::Delete)] {
                let b = [right - size[0], top, right, top + size[1]];
                k.icon_button(cv, b, glyph, self.hot(target), self.down(target), Some(if m { k.scheme.bright } else { under }), under, k.ink(), 12);
                mark(cv, hits, b, target);
                right = b[0] - gap;
            }
            cv.text_fit(&f.title, x, r[1] + if m { 12 } else { 2 }, right - x, subject, k.ink());
            let mut count = String::new();
            crate::mail::number(&mut count, thread.len() as u32);
            count.push_str(if thread.len() == 1 { " mensagem" } else { " mensagens" });
            cv.text(&f.small, x, r[1] + if m { 14 } else { 4 } + f.title.height, &count, k.dim());
        }
        let view = [r[0], r[1] + header_h, r[2], r[3]];
        let (vw, vh) = (view[2] - view[0], view[3] - view[1]);
        let gap = 6;
        let layouts: Vec<(Vec<&str>, i32)> = thread.iter().enumerate().map(|(i, message)| self.message_layout(message, vw, i == 0)).collect();
        let content: i32 = layouts.iter().map(|l| l.1 + gap).sum::<i32>() - gap;
        self.detail_max = (content - vh).max(0);
        self.detail_scroll = self.detail_scroll.clamp(0, self.detail_max);
        let saved = cv.enter(view);
        self.detail_area = cv.bounds;
        let mut y = -self.detail_scroll;
        for (i, (message, (lines, h))) in thread.iter().zip(&layouts).enumerate() {
            if y < vh && y + h > 0 {
                self.paint_message(cv, hits, i, message, to, lines, [0, y, vw, y + h], i == 0);
            }
            y += h + gap;
        }
        cv.leave(saved);
    }

    // --------------------------------------------------------------------------------------------------- entrada

    fn target(&self, win: Window, x: i32, y: i32) -> Target {
        let l = frame::layout(self.visual(), win.w, win.h, win.maximized);
        match frame::hit(&l, x, y, win.w, win.h, win.maximized) {
            Part::Client => self.hits.iter().rev().find(|(r, _)| inside(*r, x, y)).map_or(Target::None, |h| h.1),
            Part::None => Target::None,
            part => Target::Frame(part),
        }
    }

    /// Onde `target` está na janela (da última pintura): o que redesenhar quando só ele muda de estado.
    fn area(&self, win: Window, target: Target) -> Option<Rect> {
        match target {
            Target::None => None,
            // os botões da moldura ficam todos na faixa do título
            Target::Frame(_) => Some([0, 0, win.w, frame::layout(self.visual(), win.w, win.h, win.maximized).client[1]]),
            _ => self.hits.iter().filter(|h| h.1 == target).map(|h| h.0).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]),
        }
    }

    /// Abre o email `i`. Devolve o que redesenhar: com dois panes, o item que perdeu e o que ganhou a seleção e o
    /// pane do detalhe (e a lista, se ela rolou para mostrar o item); com um pane só, `None`: a janela inteira.
    fn select(&mut self, win: Window, i: usize) -> Option<Vec<Rect>> {
        let old = self.selected;
        if i != old {
            self.detail_scroll = 0;
        }
        self.selected = i;
        self.open = true;
        if !self.two {
            return None;
        }
        let mut areas = Vec::new();
        // o item escolhido pelo teclado pode estar fora da vista: a lista rola até ele aparecer inteiro
        let (h, gap) = (self.item_height(), if self.kit.material() { 8 } else { 0 });
        let view = self.list_area[3] - self.list_area[1];
        let top = i as i32 * (h + gap);
        let scroll = self.list_scroll.min(top).max(top + h - view).clamp(0, self.list_max);
        if scroll != self.list_scroll {
            self.list_scroll = scroll;
            areas.push(self.list_area);
        } else {
            // o que ganhou a seleção vai primeiro: o host mostra cada área assim que ela fica pronta
            areas.extend(self.area(win, Target::Mail(i)));
            areas.extend(self.area(win, Target::Mail(old)));
        }
        areas.push(self.detail_pane);
        Some(areas)
    }

    fn click(&mut self, host: &mut dyn Host, target: Target) -> Command {
        match target {
            Target::Frame(Part::Min) => return Command::Minimize,
            Target::Frame(Part::Max) => return Command::ToggleMaximize,
            Target::Frame(Part::Close) => return Command::Close,
            Target::Menu => self.set_visual(host, self.visual().next()),
            Target::Nav(i) => self.nav = i,
            Target::Star(i) => self.mails[i].starred = !self.mails[i].starred,
            Target::Back => self.open = false,
            Target::Delete => {
                if self.selected < self.mails.len() {
                    self.mails.remove(self.selected);
                    self.selected = self.selected.min(self.mails.len().saturating_sub(1));
                    self.detail_scroll = 0;
                    self.open = false;
                }
            }
            _ => {}
        }
        Command::None
    }
}

/// Acrescenta um número em decimal.
fn number(out: &mut String, n: u32) {
    if n >= 10 {
        number(out, n / 10);
    }
    out.push((b'0' + (n % 10) as u8) as char);
}

impl App for MailApp {
    fn title(&self) -> &str {
        "Universal UI - Correio"
    }

    fn part(&mut self, win: Window, x: i32, y: i32) -> Part {
        let l = frame::layout(self.visual(), win.w, win.h, win.maximized);
        frame::hit(&l, x, y, win.w, win.h, win.maximized)
    }

    fn mouse(&mut self, host: &mut dyn Host, win: Window, kind: Mouse, x: i32, y: i32) -> Reply {
        let over = if kind == Mouse::Leave { Target::None } else { self.target(win, x, y) };
        // só o que muda de estado é redesenhado: quem perdeu e quem ganhou o mouse, e quem foi apertado ou solto
        let mut reply = Reply::default();
        let mut all = false;
        if over != self.hot {
            reply.areas.extend(self.area(win, self.hot));
            reply.areas.extend(self.area(win, over));
        }
        self.hot = over;
        match kind {
            Mouse::Down | Mouse::DoubleClick => {
                self.pressed = over;
                reply.areas.extend(self.area(win, over));
                if kind == Mouse::DoubleClick && over == Target::Frame(Part::Sys) {
                    reply.command = Command::Close;
                }
            }
            Mouse::Up => {
                let pressed = core::mem::take(&mut self.pressed);
                reply.areas.extend(self.area(win, pressed));
                if let (true, Target::Mail(i)) = (pressed == over, pressed) {
                    match self.select(win, i) {
                        Some(areas) => reply.areas.extend(areas),
                        None => all = true,
                    }
                } else if pressed == over {
                    reply.command = self.click(host, pressed);
                    // estes mudam mais que o próprio botão (tema, destino, voltar, apagar): a janela inteira
                    all = matches!(pressed, Target::Menu | Target::Nav(_) | Target::Back | Target::Delete);
                }
            }
            _ => {}
        }
        if all {
            reply.areas.clear();
        }
        reply.repaint = all || !reply.areas.is_empty();
        reply
    }

    fn wheel(&mut self, _win: Window, x: i32, y: i32, notches: i32) -> Reply {
        let mut reply = Reply::default();
        let (area, scroll, max) = if inside(self.list_area, x, y) {
            (self.list_area, &mut self.list_scroll, self.list_max)
        } else if inside(self.detail_area, x, y) {
            (self.detail_area, &mut self.detail_scroll, self.detail_max)
        } else {
            return reply;
        };
        let new = (*scroll - notches * 60).clamp(0, max);
        let delta = new - *scroll;
        *scroll = new;
        if delta == 0 {
            return reply;
        }
        reply.repaint = true;
        // O que já está desenhado é deslocado, e só a faixa que apareceu é redesenhada. O pé do pane não rola (no
        // Material, os cantos redondos de baixo): essa faixa é redesenhada junto. Com o botão de escrever flutuando
        // por cima, ou rolando quase a altura toda, o pane é redesenhado inteiro.
        const FOOT: i32 = 28;
        let o = self.overlay;
        let covered = o[0] < area[2] && o[2] > area[0] && o[1] < area[3] && o[3] > area[1];
        if covered || delta.abs() + FOOT >= area[3] - area[1] {
            reply.areas.push(area);
        } else {
            reply.scroll = Some((area, -delta));
            if delta > 0 {
                reply.areas.push([area[0], area[3] - delta - FOOT, area[2], area[3]]);
            } else {
                reply.areas.push([area[0], area[1], area[2], area[1] - delta]);
                reply.areas.push([area[0], area[3] - FOOT, area[2], area[3]]);
            }
        }
        reply
    }

    fn key(&mut self, win: Window, key: Key) -> Reply {
        let i = match key {
            Key::Up => self.selected.saturating_sub(1),
            Key::Down => (self.selected + 1).min(self.mails.len().saturating_sub(1)),
            _ => return Reply::default(),
        };
        if i == self.selected || self.mails.is_empty() {
            return Reply::default();
        }
        match self.select(win, i) {
            Some(areas) => Reply { repaint: true, areas, scroll: None, command: Command::None },
            None => Reply { repaint: true, ..Reply::default() },
        }
    }

    fn activate(&mut self, win: Window, active: bool) -> Reply {
        let changed = self.active != active;
        self.active = active;
        // só a moldura muda: a faixa do título e as três outras bordas
        let c = frame::layout(self.visual(), win.w, win.h, win.maximized).client;
        let areas = alloc::vec![[0, 0, win.w, c[1]], [0, c[1], c[0], win.h], [c[2], c[1], win.w, win.h], [c[0], c[3], c[2], win.h]];
        Reply { repaint: changed, areas, scroll: None, command: Command::None }
    }

    fn paint(&mut self, cv: &mut Canvas, win: Window) {
        let l = frame::layout(self.visual(), win.w, win.h, win.maximized);
        let part = |t: Target| if let Target::Frame(p) = t { p } else { Part::None };
        let pressed = if self.pressed == self.hot { part(self.pressed) } else { Part::None };
        let state = frame::State { title: self.title(), active: self.active, maximized: win.maximized, hot: part(self.hot), pressed };
        frame::paint(&self.kit.theme, cv, &self.kit.fonts.frame, &l, &state);

        let mut hits = core::mem::take(&mut self.hits);
        hits.clear();
        (self.list_area, self.detail_area, self.overlay) = ([0; 4], [0; 4], [0; 4]);
        let saved = cv.enter(l.client);
        let (cw, ch) = (l.client[2] - l.client[0], l.client[3] - l.client[1]);
        cv.fill([0, 0, cw, ch], self.kit.background());
        let sc = scaffold::layout(cw, ch, &self.kit.metrics());
        self.paint_nav(cv, &mut hits, &sc);
        let compact = sc.class == Class::Compact;
        self.two = sc.two;
        let [ox, oy] = cv.origin;
        self.detail_pane = if sc.two { [sc.panes[1][0] + ox, sc.panes[1][1] + oy, sc.panes[1][2] + ox, sc.panes[1][3] + oy] } else { [0; 4] };
        if sc.two {
            self.paint_list(cv, &mut hits, sc.panes[0], false);
            self.paint_detail(cv, &mut hits, sc.panes[1], false);
        } else if self.open {
            self.paint_detail(cv, &mut hits, sc.panes[0], true);
        } else {
            self.paint_list(cv, &mut hits, sc.panes[0], compact);
        }
        if compact && !self.open {
            // sem rail, o botão de escrever flutua sobre a lista
            let top = sc.nav_rect[1];
            let fab = if self.kit.material() { [cw - 72, top - 72, cw - 16, top - 16] } else { [cw - 64, top - 54, cw - 14, top - 12] };
            self.kit.fab(cv, fab, None, self.hot(Target::Fab), self.down(Target::Fab));
            mark(cv, &mut hits, fab, Target::Fab);
            self.overlay = [fab[0] + cv.origin[0], fab[1] + cv.origin[1], fab[2] + cv.origin[0], fab[3] + cv.origin[1]];
        }
        cv.leave(saved);
        self.hits = hits;
    }
}
