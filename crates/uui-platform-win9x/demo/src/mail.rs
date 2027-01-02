// SPDX-License-Identifier: MPL-2.0

//! The mail program, only with what the library has. It knows nothing of
//! Windows: `main.rs` gives it a window, and the tests a picture.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::{Avatar, Button, Icon, IconButton, Label};
use uui_core::{Action, Align, ButtonKind, ColorRole, Flex, NodeId, Scroll, TextRole, Ui, UiEvent};
use uui_inputs::SearchField;
use uui_lists::{List, ListItem};
use uui_navigation::{BarDecl, BarPart, Bg, Menu, MenuBar, NavItem, PaneDecl, RailMode, Scaffold, SideBar, WindowFrame};
use uui_overlays::{MenuEntry, Snackbar};

/// Commands of the app; a theme is `THEME` and its number.
pub const QUIT: u32 = 1;
pub const THEME: u32 = 100;
const DELETE: u32 = 2;
const REPLY: u32 = 3;

/// The names of the themes, in the order of their commands.
pub const THEMES: [&str; 6] = ["Material", "Material denso", "Windows 95", "Windows 3.11", "Estilo XP", "Estilo 7"];

struct Message {
    from: &'static str,
    time: &'static str,
    text: &'static str,
}

struct Mail {
    subject: &'static str,
    to: &'static str,
    thread: &'static [Message],
    starred: bool,
}

const fn message(from: &'static str, time: &'static str, text: &'static str) -> Message {
    Message { from, time, text }
}

fn mails() -> Vec<Mail> {
    let m = |subject, to, thread| Mail { subject, to, thread, starred: false };
    alloc::vec![
        m("Feijoada de sábado", "Para mim, Zeca e Lia", const { &[
            message("Dona Marta", "há 10 min", "Tudo bem por aí? Ontem passei naquele restaurante de que você gosta e pedi a feijoada completa. Comendo, lembrei de você. Sábado eu faço uma aqui em casa: traga a farinha e a fome."),
        ] }),
        m("Clube do jantar", "Para mim, Zeca e Lia", const { &[
            message("Sofia Duarte", "há 20 min", "Acho que chegou a hora de a gente experimentar aquela casa de massas nova do centro, a que não tem cardápio. Alguém tem outra sugestão para o clube do jantar desta semana? Estou muito curiosa com a ideia de um restaurante em que ninguém escolhe o próprio prato: pode ser divertido, pode ser um desastre, pode ser os dois :)\n\nSofia"),
            message("Eu", "há 4 min", "Boa! Eu tinha esquecido desse lugar. Topo arriscar nesta semana e deixar o controle na mão da cozinha. Se der errado, a sobremesa é por minha conta.\n\nAlguém consegue reservar para as oito? Somos cinco, seis se o Zeca levar a irmã."),
            message("Lia Macedo", "há 2 min", "Reservo eu. Mesa para seis, às oito, em nome do clube."),
        ] }),
        m("Este programa de culinária é a sua cara", "Para mim", const { &[
            message("Lia Macedo", "há 2 horas", "Você ia adorar o programa de culinária que comecei a ver. Quem produz é um baterista que largou a banda para cozinhar, e cada episódio é numa cozinha de rua diferente. O terceiro é todo sobre caldos, e eu pensei em você do começo ao fim."),
        ] }),
        m("Orçamento do conserto", "Para mim", const { &[
            message("Oficina do Raul", "há 3 horas", "Bom dia. Segue o orçamento do conserto: troca das pastilhas, alinhamento e uma lâmpada da lanterna traseira. Fica pronto na quinta, até o meio-dia. Se quiser que eu veja também o barulho na porta, me avise até amanhã."),
        ] }),
        m("Fotos da trilha", "Para mim, Bia e Tom", const { &[
            message("Bia Nogueira", "ontem", "Subi as fotos da trilha para a pasta de sempre. As do mirante ficaram ótimas, apesar da neblina. A do Tom escorregando na lama é a melhor de todas, e ele já pediu para ninguém publicar, então é claro que vai para o grupo."),
            message("Tom Reis", "ontem", "Eu vi essa ameaça. Lembrem que eu também tenho fotos de vocês na subida."),
        ] }),
        m("Reunião de condomínio", "Para os moradores", const { &[
            message("Síndico", "ontem", "Prezados, a reunião de condomínio fica para a terça que vem, às 19h30, no salão. Na pauta: a pintura da fachada, o portão da garagem e o horário da obra do 302. Quem não puder ir pode mandar o voto por escrito."),
        ] }),
        m("Sua assinatura vence em 5 dias", "Para mim", const { &[
            message("Jornal da Cidade", "segunda", "Olá! Sua assinatura vence em 5 dias. Para continuar recebendo a edição de domingo em casa e o acesso completo ao site, renove até sexta. Quem renova por um ano ganha dois meses."),
        ] }),
        m("Receita do pão", "Para mim", const { &[
            message("Vó Nena", "domingo", "A receita do pão é esta: um quilo de farinha, dois ovos, um copo de leite morno, uma colher de fermento, sal e paciência. Sova bem e deixa crescer até dobrar. Não abre o forno antes da hora, que ele murcha."),
        ] }),
    ]
}

fn folders() -> SideBar {
    let items = alloc::vec![
        NavItem::new(Icon::Inbox, "Entrada").badge("4"),
        NavItem::new(Icon::Star, "Favoritos"),
        NavItem::new(Icon::Chat, "Conversas"),
        NavItem::new(Icon::Trash, "Lixeira"),
    ];
    SideBar::new("Pastas", items).rail().selected(0)
}

/// The program: its tree, and what it keeps.
pub struct App {
    /// The frame, for the window.
    pub frame: NodeId,
    screen: NodeId,
    /// The list of mails.
    pub list: NodeId,
    /// The area where the mail is read.
    pub page: NodeId,
    thread: NodeId,
    mails: Vec<Mail>,
    open: usize,
}

impl App {
    /// Builds it in an empty tree, with the theme of this number marked in the menu.
    pub fn build(ui: &mut Ui, theme: usize) -> App {
        let root = ui.root();
        let frame = ui.add(root, WindowFrame::new("Correio"));
        ui.set_grow(frame, 1);
        let mut mails = mails();
        mails[4].starred = true;
        App::fill(ui, frame, mails, theme, 1)
    }

    /// Makes the contents again, for another theme: the frame stays.
    pub fn change(&mut self, ui: &mut Ui, theme: usize) {
        ui.clear(self.frame);
        *self = App::fill(ui, self.frame, core::mem::take(&mut self.mails), theme, self.open);
    }

    fn fill(ui: &mut Ui, frame: NodeId, mails: Vec<Mail>, theme: usize, open: usize) -> App {
        // in Material each mail is a surface; in the others the list is one
        let material = theme < 2;
        let screen = ui.add(
            frame,
            Scaffold::new()
                .rail(RailMode::Normal)
                .rail_background(Bg::Transparent)
                .pane(if material { PaneDecl::new() } else { PaneDecl::card().flush() }.width(340).limits(260, 420))
                .pane(PaneDecl::card())
                .appbar(BarDecl::new().height(48))
                .appbar(BarDecl::new().height(48)),
        );
        let themes = THEMES.iter().enumerate().map(|(i, name)| MenuEntry::new(THEME + i as u32, name).checked(i == theme));
        Scaffold::set_menu_bar(ui, screen, MenuBar::new(alloc::vec![
            Menu::new("Arquivo", alloc::vec![MenuEntry::new(QUIT, "Sair").shortcut("Alt+F4")]),
            Menu::new("Mensagem", alloc::vec![MenuEntry::new(REPLY, "Responder").icon(Icon::Reply), MenuEntry::separator(), MenuEntry::new(DELETE, "Excluir").icon(Icon::Trash)]),
            Menu::new("Tema", themes.collect()),
        ])
        .bare());
        Scaffold::set_rail(ui, screen, folders());
        Scaffold::set_bar(ui, screen, 0, BarPart::Center, SearchField::new("Buscar nas mensagens"));
        let tools = Scaffold::set_bar(ui, screen, 1, BarPart::End, Flex::row().gap(4));
        ui.add(tools, IconButton::new(Icon::Reply, "Responder").command(REPLY));
        ui.add(tools, IconButton::new(Icon::Trash, "Excluir").command(DELETE));
        Scaffold::set_back(ui, screen);

        let list = List::new(rows(&mails)).named("Mensagens").selected(open);
        let list = Scaffold::set_pane(ui, screen, 0, if material { list.segmented() } else { list.frameless() });
        let page = Scaffold::set_pane(ui, screen, 1, Scroll::new());
        let thread = ui.add(page, Flex::column().gap(16).pad(4));
        let mut app = App { frame, screen, list, page, thread, mails, open };
        app.read(ui, open);
        app
    }

    /// Shows a mail in the pane at the side, or in its place where only one fits.
    pub fn read(&mut self, ui: &mut Ui, i: usize) {
        self.open = i;
        ui.clear(self.thread);
        ui.get_mut::<Scroll>(self.page).unwrap().bar.scroll_to(0);
        let Some(mail) = self.mails.get(i) else { return };
        let head = ui.add(self.thread, Flex::column().gap(2));
        ui.add(head, Label::new(mail.subject).role(TextRole::Title).heading().wrap());
        ui.add(head, Label::new(mail.to).role(TextRole::Small).color(ColorRole::TextDim));
        for m in mail.thread {
            let one = ui.add(self.thread, Flex::column().gap(8));
            let who = ui.add(one, Flex::row().gap(12).align(Align::Centre));
            ui.add(who, Avatar::new(m.from));
            let names = ui.add(who, Flex::column());
            ui.add(names, Label::new(m.from).role(TextRole::Strong));
            ui.add(names, Label::new(m.time).role(TextRole::Small).color(ColorRole::TextDim));
            ui.add(one, Label::new(m.text).wrap());
        }
        let answers = ui.add(self.thread, Flex::row().gap(8));
        ui.add(answers, Button::new("Responder").icon(Icon::Reply).kind(ButtonKind::Outlined).command(REPLY));
        ui.add(answers, Button::new("Responder a todos").icon(Icon::ReplyAll).kind(ButtonKind::Tonal).command(REPLY));
    }

    /// Answers an event. What it does not know comes back: a theme, and the end.
    pub fn event(&mut self, ui: &mut Ui, event: UiEvent) -> Option<u32> {
        match event.action {
            Action::Select(i) if event.source == self.list => {
                self.read(ui, i);
                ui.get_mut::<Scaffold>(self.screen).unwrap().set_active(1);
            }
            Action::Command(Scaffold::BACK) => ui.get_mut::<Scaffold>(self.screen).unwrap().set_active(0),
            Action::Command(Scaffold::TOGGLE) => _ = Scaffold::toggle_rail(ui, self.screen),
            Action::Command(DELETE) if self.open < self.mails.len() => {
                let gone = self.mails.remove(self.open);
                let i = self.open.min(self.mails.len().saturating_sub(1));
                let items = rows(&self.mails);
                let list = ui.get_mut::<List>(self.list).unwrap();
                list.set_items(items);
                list.select(if self.mails.is_empty() { &[] } else { core::slice::from_ref(&i) });
                self.read(ui, i);
                Snackbar::new(&alloc::format!("\u{201C}{}\u{201D} foi excluída.", gone.subject)).show(ui);
            }
            Action::Command(REPLY) => _ = Snackbar::new("Aqui abriria a resposta.").show(ui),
            Action::Command(c) if c == QUIT || c >= THEME && c < THEME + THEMES.len() as u32 => return Some(c),
            _ => {}
        }
        None
    }
}

fn rows(mails: &[Mail]) -> Vec<ListItem> {
    mails
        .iter()
        .map(|m| {
            let first = &m.thread[0];
            let text: String = first.text.replace('\n', " ");
            ListItem::new(first.from).person(first.from).strong().trailing(first.time).secondary(m.subject).tertiary(m.starred.then_some(Icon::Star), &text)
        })
        .collect()
}
