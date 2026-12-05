//! O "Material para desktop" como aplicação: a mesma tela do mockup em HTML (`poc\material-desktop\index.html`),
//! desenhada no `Canvas` e compilada para executável. Três estilos (Material 3 de referência, Lite e Lite
//! superdenso), esquema claro ou escuro, a cor do tema e a qualidade dos cantos, escolhidos na tela de ajustes.
//!
//! Como no mockup, o desenho é imediato: `paint` descreve a janela inteira e anota as regiões de clique; `mouse`
//! procura a região sob o ponto nas anotadas pela última pintura. Passar o mouse só repinta a região que perdeu e a
//! que ganhou o destaque; um clique repinta a janela (menos nos controles que só mudam a si mesmos).
//!
//! A tela é montada pelo scaffold de `docs\scaffold.md` (`layout.rs`): barra de título separada, unificada ou
//! reservada, menus na janela ou não, o rail na cor do fundo da janela, o pane da lista e o do detalhe (em card ou
//! não), as appbars na grade dos panes e o toggle do rail na primeira appbar quando o rail fecha. Tudo isso se
//! escolhe em Ajustes.
//!
//! O que o mockup tem e aqui não há: digitar nos campos de texto, o painel do canto ampliado e a sombra borrada (a
//! do Material 3 de referência é aproximada por faixas escurecidas).
use crate::app::{App, Command, Host, Key, Mouse, Reply, Window};
use crate::canvas::{Canvas, Font, Image, Rect, inside, over_colorref};
use crate::frame::Part;
use crate::layout::{self, Bar, BarDecl, Bg, Chrome, Config, Kind, Layout, PaneDecl, RailMode, TitleBar};
use crate::lite_colors::{SCHEMES, SEEDS, Scheme};
use crate::lite_icons::{self as icons, Ic};
use alloc::string::String;
use alloc::vec::Vec;

const FULL: i32 = 999;
/// A barra de título da moldura (separada ou reservada).
const TITLE_H: i32 = 32;
/// Abaixo desta largura a tela é pequena (C5): um pane por vez, e o rail abre como modal.
const NARROW: i32 = 620;

pub struct Radii {
    card: i32,
    btn: i32,
    ibtn: i32,
    search: i32,
    rail_open: i32,
    rail_item: i32,
    menu: i32,
    menu_item: i32,
    fab: i32,
    field: i32,
    chip: i32,
    avatar: i32,
    bar: i32,
    sw: i32,
    list: i32,
}

/// As dimensões de um estilo: as mesmas do mockup.
pub struct Tokens {
    btn: i32,
    bpad: i32,
    field: i32,
    search: i32,
    item: i32,
    list: i32,
    chip: i32,
    icon: i32,
    sicon: i32,
    cb: i32,
    row: i32,
    bar: i32,
    tab: i32,
    pad: i32,
    margin: i32,
    gap: i32,
    lgap: i32,
    ui: i32,
    body: i32,
    small: i32,
    title: i32,
    av: i32,
    rail: i32,
    rail_open: i32,
    nav_open: i32,
    sw: [i32; 2],
    shadow: bool,
    r: Radii,
}

pub const STYLE_NAMES: [&str; 3] = ["Material 3 (referência)", "Lite", "Lite superdenso"];

static STYLES: [Tokens; 3] = [
    Tokens {
        btn: 40, bpad: 24, field: 56, search: 56, item: 48, list: 56, chip: 32, icon: 24, sicon: 18, cb: 18, row: 36, bar: 36, tab: 48,
        pad: 16, margin: 24, gap: 16, lgap: 8, ui: 14, body: 14, small: 12, title: 22, av: 40, rail: 80, rail_open: 240, nav_open: 56, sw: [52, 32], shadow: true,
        r: Radii { card: 12, btn: FULL, ibtn: FULL, search: FULL, rail_open: FULL, rail_item: FULL, menu: 4, menu_item: 0, fab: 16, field: 4, chip: 8, avatar: FULL, bar: 4, sw: FULL, list: 0 },
    },
    Tokens {
        btn: 32, bpad: 16, field: 40, search: 40, item: 32, list: 36, chip: 28, icon: 20, sicon: 16, cb: 16, row: 28, bar: 32, tab: 40,
        pad: 16, margin: 16, gap: 12, lgap: 8, ui: 13, body: 14, small: 12, title: 20, av: 36, rail: 76, rail_open: 216, nav_open: 40, sw: [40, 22], shadow: false,
        r: Radii { card: 12, btn: 12, ibtn: 8, search: 12, rail_open: 12, rail_item: 8, menu: 8, menu_item: 8, fab: 8, field: 4, chip: 8, avatar: 8, bar: 4, sw: 8, list: 8 },
    },
    Tokens {
        btn: 24, bpad: 12, field: 30, search: 30, item: 24, list: 26, chip: 22, icon: 16, sicon: 13, cb: 13, row: 22, bar: 24, tab: 30,
        pad: 12, margin: 12, gap: 8, lgap: 6, ui: 12, body: 13, small: 11, title: 17, av: 28, rail: 64, rail_open: 176, nav_open: 30, sw: [30, 16], shadow: false,
        r: Radii { card: 9, btn: 9, ibtn: 6, search: 9, rail_open: 9, rail_item: 6, menu: 6, menu_item: 6, fab: 6, field: 3, chip: 6, avatar: 6, bar: 3, sw: 6, list: 6 },
    },
];

// COLORREF (0x00BBGGRR)
const AVATAR: [u32; 6] = [0x85458E, 0x5C7A3D, 0x2A5AA6, 0xA56E3A, 0x1F6A7A, 0xA45067];
const WHITE: u32 = 0xFFFFFF;
const CLOSE_RED: u32 = 0x1C2BC4;

struct Mail {
    from: &'static str,
    ini: &'static str,
    time: &'static str,
    subject: &'static str,
    to: &'static str,
    /// remetente, iniciais, quando, texto
    msgs: &'static [(&'static str, &'static str, &'static str, &'static str)],
}

static MAILS: [Mail; 6] = [
    Mail { from: "Dona Marta", ini: "DM", time: "há 10 min", subject: "Feijoada de sábado", to: "Para mim, Zeca e Lia", msgs: &[
        ("Dona Marta", "DM", "há 10 min", "Tudo bem por aí? Ontem passei naquele restaurante de que você gosta e pedi a feijoada completa. Comendo, lembrei de você. Sábado eu faço uma aqui em casa: traga a farinha e a fome.")] },
    Mail { from: "Sofia Duarte", ini: "SD", time: "há 20 min", subject: "Clube do jantar", to: "Para mim, Zeca e Lia", msgs: &[
        ("Sofia Duarte", "SD", "há 20 min", "Acho que chegou a hora de a gente experimentar aquela casa de massas nova do centro, a que não tem cardápio. Alguém tem outra sugestão para o clube do jantar desta semana? Estou muito curiosa com a ideia de um restaurante em que ninguém escolhe o próprio prato: pode ser divertido, pode ser um desastre, pode ser os dois :)\n\nSofia"),
        ("Eu", "EK", "há 4 min", "Boa! Eu tinha esquecido desse lugar. Topo arriscar nesta semana e deixar o controle na mão da cozinha. Se der errado, a sobremesa é por minha conta.\n\nAlguém consegue reservar para as oito? Somos cinco, seis se o Zeca levar a irmã."),
        ("Lia Macedo", "LM", "há 2 min", "Reservo eu. Mesa para seis, às oito, em nome do clube.")] },
    Mail { from: "Lia Macedo", ini: "LM", time: "há 2 horas", subject: "Este programa de culinária é a sua cara", to: "Para mim", msgs: &[
        ("Lia Macedo", "LM", "há 2 horas", "Você ia adorar o programa de culinária que comecei a ver. Quem produz é um baterista que largou a banda para cozinhar, e cada episódio é numa cozinha de rua diferente. O terceiro é todo sobre caldos, e eu pensei em você do começo ao fim.")] },
    Mail { from: "Oficina do Raul", ini: "OR", time: "há 3 horas", subject: "Orçamento do conserto", to: "Para mim", msgs: &[
        ("Oficina do Raul", "OR", "há 3 horas", "Bom dia. Segue o orçamento do conserto: troca das pastilhas, alinhamento e uma lâmpada da lanterna traseira. Fica pronto na quinta, até o meio-dia. Se quiser que eu veja também o barulho na porta, me avise até amanhã.")] },
    Mail { from: "Bia Nogueira", ini: "BN", time: "ontem", subject: "Fotos da trilha", to: "Para mim, Bia e Tom", msgs: &[
        ("Bia Nogueira", "BN", "ontem", "Subi as fotos da trilha para a pasta de sempre. As do mirante ficaram ótimas, apesar da neblina. A do Tom escorregando na lama é a melhor de todas, e ele já pediu para ninguém publicar, então é claro que vai para o grupo."),
        ("Tom Reis", "TR", "ontem", "Eu vi essa ameaça. Lembrem que eu também tenho fotos de vocês na subida.")] },
    Mail { from: "Síndico", ini: "SI", time: "ontem", subject: "Reunião de condomínio", to: "Para os moradores", msgs: &[
        ("Síndico", "SI", "ontem", "Prezados, a reunião de condomínio fica para a terça que vem, às 19h30, no salão. Na pauta: a pintura da fachada, o portão da garagem e o horário da obra do 302. Quem não puder ir pode mandar o voto por escrito.")] },
];
const FOLDERS: [&str; 4] = ["Entrada", "Clube do jantar", "Família", "Contas"];

// ---------- regiões de clique ----------
type Id = u16;
const WMIN: Id = 1;
const WMAX: Id = 2;
const WCLOSE: Id = 3;
const POPUP: Id = 4;
const SCRIM: Id = 5;
const RAIL_MENU: Id = 6;
const COMPOSE: Id = 7;
const RAIL_CFG: Id = 8;
const SEARCH: Id = 9;
const BACK: Id = 10;
const TOP_MENU: Id = 11;
const TRASH: Id = 12;
const MORE: Id = 13;
const REPLY: Id = 14;
const REPLY_ALL: Id = 15;
const NAME: Id = 16;
const FOLDER: Id = 17;
const SUBJ: Id = 18;
const FOLDER2: Id = 19;
const MENU_BTN: Id = 20;
const SLIDER: Id = 21;
const HCT: Id = 22;
const MENUS_SW: Id = 23;
const NATIVE_SW: Id = 24;
const BAR: Id = 30;
const RAIL: Id = 40;
const MAIL: Id = 50;
const STAR: Id = 60;
const MSTAR: Id = 70;
const BTN: Id = 80;
const IBTN: Id = 95;
const SEG: Id = 100;
const CHECK: Id = 105;
const RADIO: Id = 110;
const SW: Id = 115;
const CHIP: Id = 120;
const TAB: Id = 125;
const LI: Id = 130;
const SCHEME: Id = 135;
const STYLE: Id = 140;
const SEED: Id = 145;
const CORNERS: Id = 155;
const TBAR: Id = 160;
const DETAIL: Id = 165;
const ITEM: Id = 200;

struct Region {
    id: Id,
    r: Rect,
    clip: Rect,
    layer: u8,
    /// É um título da barra de menu (continua valendo com um menu aberto).
    bar: bool,
}

#[derive(Clone, Copy, Default)]
struct St {
    hover: bool,
    pressed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Mail,
    Controls,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    None,
    Reading,
    Rail,
    Dark,
    Unified,
    Show(View),
    Star,
    Folder(usize),
    Quit,
}

#[derive(Clone, Copy)]
struct Item {
    label: &'static str,
    shortcut: &'static str,
    icon: Option<Ic>,
    check: Option<bool>,
    sep: bool,
    disabled: bool,
    act: Act,
}

const SEP: Item = Item { label: "", shortcut: "", icon: None, check: None, sep: true, disabled: false, act: Act::None };

const fn it(label: &'static str, shortcut: &'static str, icon: Ic) -> Item {
    Item { label, shortcut, icon: Some(icon), check: None, sep: false, disabled: false, act: Act::None }
}

const fn off(mut item: Item) -> Item {
    item.disabled = true;
    item
}

const fn chk(label: &'static str, on: bool, act: Act) -> Item {
    Item { label, shortcut: "", icon: None, check: Some(on), sep: false, disabled: false, act }
}

struct Popup {
    x: i32,
    y: i32,
    /// 0: a largura que os itens pedem.
    w: i32,
    items: Vec<Item>,
    bar: Option<usize>,
    /// Quem abriu (0: a barra de menu).
    owner: Id,
    selected: Option<usize>,
}

const MENUS: [&str; 5] = ["Arquivo", "Editar", "Exibir", "Mensagem", "Ajuda"];

fn message_menu(shortcuts: bool) -> Vec<Item> {
    let mut items = alloc::vec![
        it("Responder", "Ctrl+R", Ic::Reply),
        it("Responder a todos", "Ctrl+Shift+R", Ic::ReplyAll),
        it("Encaminhar", "Ctrl+F", Ic::Forward),
        SEP,
        Item { act: Act::Star, ..it("Marcar com estrela", "", Ic::Star) },
        it("Mover para...", "", Ic::Folder),
        off(it("Silenciar a conversa", "", Ic::Mute)),
        it("Imprimir...", "Ctrl+P", Ic::Print),
        SEP,
        it("Apagar", "Del", Ic::Trash),
    ];
    if !shortcuts {
        for item in &mut items {
            item.shortcut = "";
        }
    }
    items
}

/// O que se escolhe na tela de ajustes e o estado dos controles da tela.
pub struct State {
    /// 0: Material 3 de referência; 1: Lite; 2: Lite superdenso.
    pub style: usize,
    pub dark: bool,
    /// Qual das cores de teste (`lite_colors::SEEDS`).
    pub seed: usize,
    /// A cor do tema passa pelo cálculo de cor do Material.
    pub hct: bool,
    /// Cantos em baixa resolução: linhas inteiras, sem suavização.
    pub low: bool,
    pub view: View,
    pub rail_open: bool,
    pub modal: bool,
    /// O scaffold: a barra de título, os menus na janela e o pane do detalhe em card.
    pub titlebar: TitleBar,
    pub menus: bool,
    pub detail_card: bool,
    /// O pane do correio que aparece em tela pequena: 0 a lista, 1 o detalhe.
    pub active: usize,
    /// Os controles comuns desenhados pelo sistema (o WinUI 3 no Windows 11), se o host tiver como.
    pub native: bool,
    sel: usize,
    stars: [bool; 6],
    scroll: i32,
    scroll2: i32,
    reading: bool,
    check: [bool; 2],
    radio: usize,
    sw: [bool; 2],
    chips: [bool; 3],
    tab: usize,
    folder: usize,
    list_sel: usize,
    /// De 0 a 1000.
    slider: i32,
    seg: usize,
    focus: Option<Id>,
    popup: Option<Popup>,
}

struct Fonts {
    tiny: Font,
    tiny_b: Font,
    small: Font,
    small_b: Font,
    ui: Font,
    ui_b: Font,
    ui1: Font,
    ui1_b: Font,
    subj: Font,
    body: Font,
    title: Font,
}

fn fonts(host: &mut dyn Host, k: &Tokens) -> Fonts {
    // altura negativa: o tamanho da letra (o "px" do CSS), não o da linha
    let mut f = |size: i32, bold: bool| host.font("Segoe UI", -size, bold);
    Fonts {
        tiny: f(k.small - 1, false),
        tiny_b: f(k.small - 1, true),
        small: f(k.small, false),
        small_b: f(k.small, true),
        ui: f(k.ui, false),
        ui_b: f(k.ui, true),
        ui1: f(k.ui + 1, false),
        ui1_b: f(k.ui + 1, true),
        subj: f(k.ui + 2, true),
        body: f(k.body, false),
        title: f(k.title, true),
    }
}

/// O que a pintura mede e a entrada usa depois.
#[derive(Clone, Copy, Default)]
struct Geo {
    scroll_max: i32,
    scroll2_max: i32,
    /// A área das telas (sem moldura e sem rail).
    content: Rect,
    /// O controle deslizante: onde começa, a largura do trilho e o que redesenhar quando ele anda.
    slider: (i32, i32, Rect),
    /// A faixa dos botões da janela: a altura dela e onde os botões começam (o resto dela arrasta a janela).
    caption: [i32; 2],
    compact: bool,
}

pub struct LiteApp {
    pub s: State,
    fonts: Fonts,
    font_style: usize,
    regions: Vec<Region>,
    hover: Option<Id>,
    down: Option<Id>,
    dragging: bool,
    geo: Geo,
    /// As imagens do sistema para o estilo e o esquema em uso (ficam guardadas com o modo desligado).
    skin: Option<Skin>,
    /// O host não conseguiu desenhar os controles.
    native_missing: bool,
}

fn mix(a: u32, b: u32, pct: u32) -> u32 {
    let ch = |shift: u32| {
        let (p, q) = ((a >> shift & 0xFF) as i32, (b >> shift & 0xFF) as i32);
        ((p + (q - p) * pct as i32 / 100) as u32) << shift
    };
    ch(0) | ch(8) | ch(16)
}

fn cut(r: Rect, by: Rect) -> Rect {
    [r[0].max(by[0]), r[1].max(by[1]), r[2].min(by[2]), r[3].min(by[3])]
}

fn isqrt(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Quanto a linha `i` de um canto de raio `r` recua da borda, sem suavização.
fn inset(r: i32, i: i32) -> i32 {
    if i >= r {
        return 0;
    }
    let d2 = 2 * r - 2 * i - 1;
    r - (isqrt(4 * r * r - d2 * d2) + 1) / 2
}

const fn all(r: i32) -> [i32; 4] {
    [r, r, r, r]
}

fn number(mut n: u32) -> String {
    let mut digits = [0u8; 10];
    let mut len = 0;
    loop {
        digits[len] = b'0' + (n % 10) as u8;
        len += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    digits[..len].iter().rev().map(|d| *d as char).collect()
}

/// "#RRGGBB" de um COLORREF.
fn hex(c: u32) -> String {
    let mut out = String::from("#");
    for shift in [4, 0, 12, 8, 20, 16] {
        out.push(b"0123456789ABCDEF"[(c >> shift & 15) as usize] as char);
    }
    out
}

// ---------------------------------------------------------------------------------------------------- o pintor do sistema

/// Os controles desenhados pelo sistema, para o modo host (`docs\temas.md` §6.1): no Windows 11, o WinUI 3. Cada
/// grupo é um controle em vários estados; o texto, o foco e o lugar de cada coisa continuam nossos.
struct Skin {
    /// Para que estilo e esquema as imagens foram feitas.
    key: (usize, bool),
    g: Vec<Vec<Image>>,
    /// As cores de texto do tema do sistema, pré-multiplicadas (ver `TEXT`).
    text: [u32; 5],
}

// os grupos
const G_BTN: usize = 0;
const G_ACC: usize = 1;
const G_TXT: usize = 2;
const G_CB: usize = 3; // + 1 marcado
const G_RB: usize = 5;
const G_TS: usize = 7;
const G_TB: usize = 9;
const G_CMB: usize = 10;
const G_TG: usize = 11;
const G_SL: usize = 13; // + 1 no máximo
const G_THUMB: usize = 15;

// as cores de texto
const T1: usize = 0;
const T2: usize = 1;
const TDIS: usize = 2;
const TACC: usize = 3;
const TACC_DIS: usize = 4;
const TEXT: [&str; 5] = [
    "TextFillColorPrimaryBrush",
    "TextFillColorSecondaryBrush",
    "TextFillColorDisabledBrush",
    "TextOnAccentFillColorPrimaryBrush",
    "TextOnAccentFillColorDisabledBrush",
];

/// Estado de um controle de botão: desativado, pressionado, com o mouse em cima ou normal.
fn state_of(st: St, disabled: bool) -> usize {
    if disabled {
        3
    } else if st.pressed {
        2
    } else if st.hover {
        1
    } else {
        0
    }
}

/// Pede ao host os controles no tamanho do estilo e no esquema. Os de caixa (checkbox, radio, switch, slider) saem
/// na escala do nosso checkbox e são recortados ao que tem desenho; os de largura variável saem na nossa altura e
/// são esticados pelo miolo na hora de desenhar.
fn build_skin(host: &mut dyn Host, style: usize, dark: bool) -> Option<Skin> {
    let k = &STYLES[style];
    let glyph = (k.cb * 1000 / 16) as u32;
    let size = |w: i32, h: i32| {
        let mut s = String::from(" Width='");
        s.push_str(&number(w as u32));
        s.push_str("' Height='");
        s.push_str(&number(h as u32));
        s.push_str("' MinWidth='0' MinHeight='0'");
        s
    };
    let (btn, field, chip) = (size(k.btn * 4, k.btn), size(k.field * 4, k.field), size(k.chip * 4, k.chip));
    // (XAML sem a tag de fechar, estados com "-" para desativado, se é de caixa)
    let groups: [(String, &[&str], bool); 15] = [
        (["<Button Padding='0'", &btn].concat(), &["", "PointerOver", "Pressed", "-"], false),
        (["<Button Padding='0' Style='{StaticResource AccentButtonStyle}'", &btn].concat(), &["", "PointerOver", "Pressed", "-"], false),
        (["<Button Padding='0' Background='Transparent' BorderBrush='Transparent'", &btn].concat(), &["", "PointerOver", "Pressed", "-"], false),
        ("<CheckBox MinWidth='0' Width='40' Padding='0'".into(), &["", "UncheckedPointerOver", "UncheckedPressed", "-"], true),
        ("<CheckBox MinWidth='0' Width='40' Padding='0' IsChecked='True'".into(), &["", "CheckedPointerOver", "CheckedPressed", "-"], true),
        ("<RadioButton MinWidth='0' Width='40' Padding='0'".into(), &["", "PointerOver", "Pressed"], true),
        ("<RadioButton MinWidth='0' Width='40' Padding='0' IsChecked='True'".into(), &["", "PointerOver", "Pressed"], true),
        ("<ToggleSwitch MinWidth='0' Width='64' OnContent='' OffContent=''".into(), &["", "PointerOver", "Pressed"], true),
        ("<ToggleSwitch MinWidth='0' Width='64' OnContent='' OffContent='' IsOn='True'".into(), &["", "PointerOver", "Pressed"], true),
        (["<TextBox", &field].concat(), &["", "PointerOver", "Focused"], false),
        (["<ComboBox", &field].concat(), &["", "PointerOver", "Pressed"], false),
        (["<ToggleButton Padding='0'", &chip].concat(), &["", "PointerOver", "Pressed"], false),
        (["<ToggleButton Padding='0' IsChecked='True'", &chip].concat(), &["", "CheckedPointerOver", "CheckedPressed"], false),
        ("<Slider Width='200' Maximum='100' Value='0'".into(), &["", "PointerOver", "Pressed"], true),
        ("<Slider Width='200' Maximum='100' Value='100'".into(), &[""], true),
    ];
    let mut xaml = String::from(concat!(
        "<Canvas xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' ",
        "xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' Width='1560' Height='1100' RequestedTheme='"
    ));
    xaml.push_str(if dark { "Dark'>" } else { "Light'>" });
    let mut names: Vec<String> = Vec::new();
    let mut parts: Vec<(usize, &str, u32)> = Vec::new();
    let place = |xaml: &mut String, n: usize| {
        xaml.push_str(" Canvas.Left='");
        xaml.push_str(&number((n % 6) as u32 * 250 + 8));
        xaml.push_str("' Canvas.Top='");
        xaml.push_str(&number((n / 6) as u32 * 72 + 8));
        xaml.push('\'');
    };
    for (gi, (tag, states, boxed)) in groups.iter().enumerate() {
        for state in states.iter() {
            let n = names.len();
            let mut name = String::from("p");
            name.push_str(&number(n as u32));
            xaml.push_str(tag);
            xaml.push_str(" x:Name='");
            xaml.push_str(&name);
            xaml.push('\'');
            place(&mut xaml, n);
            if *state == "-" {
                xaml.push_str(" IsEnabled='False'");
            }
            xaml.push_str("/>");
            names.push(name);
            parts.push((gi, if *state == "-" { "" } else { state }, if *boxed { glyph } else { 1000 }));
        }
    }
    for brush in TEXT {
        let n = names.len();
        let mut name = String::from("p");
        name.push_str(&number(n as u32));
        xaml.push_str("<Rectangle Width='4' Height='4' x:Name='");
        xaml.push_str(&name);
        xaml.push_str("' Fill='{ThemeResource ");
        xaml.push_str(brush);
        xaml.push_str("}'");
        place(&mut xaml, n);
        xaml.push_str("/>");
        names.push(name);
        parts.push((usize::MAX, "", 1000));
    }
    xaml.push_str("</Canvas>");
    let request: Vec<(&str, &str, u32)> = names.iter().zip(&parts).map(|(n, p)| (n.as_str(), p.1, p.2)).collect();
    let images = host.native(&xaml, &request)?;
    if images.len() != parts.len() {
        return None;
    }
    let mut g: Vec<Vec<Image>> = (0..=G_THUMB).map(|_| Vec::new()).collect();
    let mut text = [0u32; 5];
    let mut ti = 0;
    for (img, p) in images.into_iter().zip(&parts) {
        if p.0 == usize::MAX {
            text[ti] = img.px.get((img.w * (img.h / 2) + img.w / 2) as usize).copied().unwrap_or(0);
            ti += 1;
        } else {
            g[p.0].push(img);
        }
    }
    // os de caixa: recortados ao que tem desenho, com o mesmo retângulo em todos os estados do controle
    for (gi, (_, _, boxed)) in groups.iter().enumerate() {
        if !boxed {
            continue;
        }
        let mut u = [i32::MAX, i32::MAX, 0, 0];
        for img in &g[gi] {
            let b = img.bounds();
            u = [u[0].min(b[0]), u[1].min(b[1]), u[2].max(b[2]), u[3].max(b[3])];
        }
        for img in &mut g[gi] {
            *img = img.crop(u);
        }
    }
    // a alça do slider: o começo da imagem com o valor no mínimo, um quadrado da altura dela
    g[G_THUMB] = g[G_SL].iter().map(|img| img.crop([0, 0, img.h, img.h])).collect();
    Some(Skin { key: (style, dark), g, text })
}

impl Skin {
    /// A cor de texto `i` do sistema por cima de `under`.
    fn color(&self, i: usize, under: u32) -> u32 {
        over_colorref(self.text[i], under)
    }
}

impl Skin {
    /// O que fica embaixo do texto: o meio da imagem por cima de `under`.
    fn under(img: &Image, under: u32) -> u32 {
        over_colorref(img.px.get((img.w * (img.h / 2) + img.w / 2) as usize).copied().unwrap_or(0), under)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    Filled,
    Tonal,
    Outlined,
    Text,
    Standard,
}

/// As colunas de painéis das telas de controles e de ajustes.
struct Cols {
    x: i32,
    cw: i32,
    n: usize,
    ys: [i32; 2],
}

/// Uma pintura: o canvas, o estilo, as cores e o estado, mais as regiões que vão sendo anotadas.
struct P<'a, 'b> {
    cv: &'a mut Canvas<'b>,
    k: &'static Tokens,
    c: Scheme,
    f: &'a Fonts,
    s: &'a State,
    regions: &'a mut Vec<Region>,
    hover: Option<Id>,
    down: Option<Id>,
    layer: u8,
    clip: Rect,
    w: i32,
    h: i32,
    /// Os retângulos do scaffold.
    lay: &'a Layout,
    /// O fundo embaixo dos destinos do rail.
    rail_bg: u32,
    m3: bool,
    geo: Geo,
    /// Os controles desenhados pelo sistema, se o modo está ligado.
    skin: Option<&'a Skin>,
    native_missing: bool,
}

impl P<'_, '_> {
    // ---------- desenho ----------
    fn hit(&mut self, id: Id, x: i32, y: i32, w: i32, h: i32) -> St {
        self.regions.push(Region { id, r: [x, y, x + w, y + h], clip: self.clip, layer: self.layer, bar: (BAR..BAR + 5).contains(&id) });
        let hover = self.hover == Some(id);
        St { hover, pressed: hover && self.down == Some(id) }
    }

    fn clip_begin(&mut self, r: Rect) -> (Rect, Rect) {
        let saved = (self.cv.clip, self.clip);
        self.cv.clip = cut(self.cv.clip, r);
        self.clip = cut(self.clip, r);
        saved
    }

    fn clip_end(&mut self, saved: (Rect, Rect)) {
        (self.cv.clip, self.clip) = saved;
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.cv.fill([x, y, x + w, y + h], color);
    }

    /// Retângulo de cantos arredondados; `r` é [cima-esq, cima-dir, baixo-dir, baixo-esq]. Em baixa resolução é
    /// preenchido em linhas inteiras, sem suavização; senão, só os cantos passam pela amostragem.
    fn rr4(&mut self, x: i32, y: i32, w: i32, h: i32, r: [i32; 4], color: u32) {
        if w <= 0 || h <= 0 || !self.cv.visible([x, y, x + w, y + h]) {
            return;
        }
        let m = w.min(h) / 2;
        let [tl, tr, br, bl] = r.map(|v| v.clamp(0, m));
        let (top, bot) = (tl.max(tr), bl.max(br));
        if self.s.low {
            for i in 0..top {
                self.cv.fill([x + inset(tl, i), y + i, x + w - inset(tr, i), y + i + 1], color);
            }
            for i in 0..bot {
                self.cv.fill([x + inset(bl, i), y + h - 1 - i, x + w - inset(br, i), y + h - i], color);
            }
        } else {
            self.cv.fill([x + tl, y, x + w - tr, y + top], color);
            self.cv.fill([x, y + tl, x + tl, y + top], color);
            self.cv.fill([x + w - tr, y + tr, x + w, y + top], color);
            self.cv.fill([x + bl, y + h - bot, x + w - br, y + h], color);
            self.cv.fill([x, y + h - bot, x + bl, y + h - bl], color);
            self.cv.fill([x + w - br, y + h - bot, x + w, y + h - br], color);
            for (bx, by, cx, cy, rad) in [(x, y, x + tl, y + tl, tl), (x + w - tr, y, x + w - tr, y + tr, tr), (x + w - br, y + h - br, x + w - br, y + h - br, br), (x, y + h - bl, x + bl, y + h - bl, bl)] {
                if rad > 0 {
                    self.cv.disc_in([bx, by, bx + rad, by + rad], cx * 16, cy * 16, rad * 16, color);
                }
            }
        }
        self.cv.fill([x, y + top, x + w, y + h - bot], color);
    }

    fn rr(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        self.rr4(x, y, w, h, all(r), color);
    }

    /// Com contorno: a forma inteira na cor do contorno e, por dentro, a do preenchimento.
    fn rrs(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, fill: u32, stroke: Option<u32>, sw: i32) {
        let Some(stroke) = stroke else { return self.rr(x, y, w, h, r, fill) };
        let r = r.min(w.min(h) / 2);
        self.rr(x, y, w, h, r, stroke);
        self.rr(x + sw, y + sw, w - 2 * sw, h - 2 * sw, (r - sw).max(0), fill);
    }

    /// Escurece o que já está desenhado na forma (`alpha` de 256). Sem suavização: é para sombra e véu.
    fn shade(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, alpha: u32) {
        let r = r.min(w.min(h) / 2).max(0);
        let keep = 256 - alpha;
        let clip = self.cv.clip;
        for i in 0..h {
            let py = y + i;
            if py < clip[1] || py >= clip[3] {
                continue;
            }
            let ins = if i < r { inset(r, i) } else if i >= h - r { inset(r, h - 1 - i) } else { 0 };
            let (x0, x1) = ((x + ins).max(clip[0]), (x + w - ins).min(clip[2]));
            if x0 >= x1 {
                continue;
            }
            let row = (py * self.cv.w) as usize;
            for p in &mut self.cv.pixels[row + x0 as usize..row + x1 as usize] {
                *p = ((*p & 0xFF00FF) * keep >> 8 & 0xFF00FF) | ((*p & 0xFF00) * keep >> 8 & 0xFF00);
            }
        }
    }

    /// A sombra do Material 3 de referência (o Lite não tem: usa contorno), em faixas.
    fn shadow(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, level: i32) {
        if !self.k.shadow {
            return;
        }
        let r = r.min(w.min(h) / 2);
        for g in [level * 2, level * 3 / 2, level, level / 2] {
            self.shade(x - g, y - g + level, w + 2 * g, h + 2 * g, r + g, 14);
        }
    }

    /// Texto centrado na vertical em `cy`; `align` 0 começa em `x`, 1 é centrado em `x`, 2 acaba em `x`.
    fn t(&mut self, font: &Font, x: i32, cy: i32, text: &str, color: u32, align: u8) {
        let x = match align {
            0 => x,
            1 => x - font.width(text) / 2,
            _ => x - font.width(text),
        };
        self.cv.text(font, x, cy - (font.height + 1) / 2, text, color);
    }

    fn tf(&mut self, font: &Font, x: i32, cy: i32, width: i32, text: &str, color: u32) {
        self.cv.text_fit(font, x, cy - (font.height + 1) / 2, width, text, color);
    }

    /// Ícone de `size` pixels centrado na caixa.
    fn icon(&mut self, ic: Ic, x: i32, y: i32, w: i32, h: i32, color: u32, size: i32) {
        icons::draw(self.cv, ic, (2 * x + w) * 8, (2 * y + h) * 8, size, color, false);
    }

    // ---------- componentes ----------
    fn button_w(&self, label: &str, icon: bool) -> i32 {
        let k = self.k;
        self.f.ui_b.width(label) + if icon { k.bpad * 67 / 100 + k.sicon + 8 } else { k.bpad } + k.bpad
    }

    #[allow(clippy::too_many_arguments)]
    fn button(&mut self, id: Id, x: i32, y: i32, label: &str, v: Variant, icon: Option<Ic>, disabled: bool) -> i32 {
        let (k, c, f) = (self.k, self.c, self.f);
        let (h, w, under) = (k.btn, self.button_w(label, icon.is_some()), c.surface);
        let st = if disabled { St::default() } else { self.hit(id, x, y, w, h) };
        let fg = if let Some(sk) = self.skin {
            // o sistema desenha o botão (o preenchido é o de destaque); o texto é nosso, na cor de texto dele
            let g = match v {
                Variant::Filled => G_ACC,
                Variant::Text => G_TXT,
                _ => G_BTN,
            };
            let img = &sk.g[g][state_of(st, disabled)];
            self.cv.image3(img, x, y, w, [6, 6]);
            let t = match (v == Variant::Filled, disabled) {
                (true, true) => TACC_DIS,
                (true, false) => TACC,
                (false, true) => TDIS,
                _ if st.pressed => T2,
                _ => T1,
            };
            sk.color(t, Skin::under(img, under))
        } else {
            let (mut bg, mut fg, mut stroke) = (under, c.primary, None);
            match v {
                Variant::Filled => (bg, fg) = (c.primary, c.on_primary),
                Variant::Tonal => (bg, fg) = (c.secondary_container, c.on_secondary_container),
                Variant::Outlined => stroke = Some(c.outline),
                _ => {}
            }
            if disabled {
                fg = mix(under, c.on_surface, 38);
                if matches!(v, Variant::Filled | Variant::Tonal) {
                    bg = mix(under, c.on_surface, 12);
                }
                stroke = stroke.map(|_| mix(under, c.on_surface, 12));
            }
            if st.pressed {
                bg = mix(bg, fg, 16);
            } else if st.hover {
                bg = mix(bg, fg, 8);
            }
            if v != Variant::Text || st.hover {
                self.rrs(x, y, w, h, k.r.btn, bg, stroke, 1);
            }
            fg
        };
        let mut tx = x + if icon.is_some() { k.bpad * 67 / 100 } else { k.bpad };
        if let Some(ic) = icon {
            self.icon(ic, tx, y, k.sicon, h, fg, k.sicon);
            tx += k.sicon + 8;
        }
        self.t(&f.ui_b, tx, y + h / 2, label, fg, 0);
        w
    }

    /// Botão de ícone. O padrão (`Standard`) só tem fundo com o mouse em cima, apertado ou ativo.
    #[allow(clippy::too_many_arguments)]
    fn icon_button(&mut self, id: Id, x: i32, y: i32, ic: Ic, v: Variant, size: i32, under: u32, color: u32, active: bool, fill: bool) -> i32 {
        let (k, c) = (self.k, self.c);
        let h = if size > 0 { size } else { k.btn };
        let st = self.hit(id, x, y, h, h);
        let (mut bg, mut fg, mut stroke) = (under, color, None);
        match v {
            Variant::Filled => (bg, fg) = (c.primary, c.on_primary),
            Variant::Tonal => (bg, fg) = (c.secondary_container, c.on_secondary_container),
            Variant::Outlined => stroke = Some(c.outline),
            _ => {}
        }
        if st.pressed || active {
            bg = mix(bg, fg, 16);
        } else if st.hover {
            bg = mix(bg, fg, 8);
        }
        if v != Variant::Standard || st.hover || active {
            self.rrs(x, y, h, h, k.r.ibtn, bg, stroke, 1);
        }
        icons::draw(self.cv, ic, (2 * x + h) * 8, (2 * y + h) * 8, k.icon.min(h - 8), fg, fill);
        h
    }

    /// Campo de texto contornado ou preenchido, com rótulo e seta de lista suspensa opcionais.
    #[allow(clippy::too_many_arguments)]
    fn field(&mut self, id: Id, x: i32, y: i32, w: i32, label: &str, value: &str, filled: bool, chevron: bool, open: bool) {
        let (k, c, f) = (self.k, self.c, self.f);
        let (h, under) = (k.field, c.surface);
        let focus = self.s.focus == Some(id) || open;
        let r = k.r.field.min(h / 2);
        let st = self.hit(id, x, y, w, h);
        let tx = x + if h >= 40 { 14 } else { 10 };
        if let Some(sk) = self.skin {
            // a caixa de texto do sistema (a lista suspensa traz a seta dela); o rótulo vira o texto de exemplo
            let (g, caps) = if chevron { (G_CMB, [6, 40]) } else { (G_TB, [6, 6]) };
            let img = &sk.g[g][if focus { 2 } else if st.hover { 1 } else { 0 }];
            self.cv.image3(img, x, y, w, caps);
            let (text, t) = if value.is_empty() { (label, T2) } else { (value, T1) };
            let color = sk.color(t, Skin::under(img, under));
            self.tf(&f.ui1, x + 11, y + h / 2, w - 11 - caps[1], text, color);
            return;
        }
        let mut ty = y + h / 2;
        let accent = if focus { c.primary } else { c.on_surface_variant };
        if filled {
            // preenchido: a linha de baixo marca o foco
            let fill = mix(c.surface_highest, c.on_surface, if st.hover { 8 } else { 0 });
            let lw = if focus { 2 } else { 1 };
            if self.m3 {
                // referência: só os cantos de cima são arredondados
                self.rr4(x, y, w, h, [r, r, 0, 0], fill);
                self.fill(x, y + h - lw, w, lw, accent);
            } else {
                // lite: os quatro cantos, e a linha de baixo acompanha a curva
                self.rr(x, y, w, h, r, accent);
                self.rr(x, y, w, h - lw, r, fill);
            }
            if h >= 40 {
                let big = h >= 56;
                self.t(if big { &f.small } else { &f.tiny }, tx, y + if big { 16 } else { 11 }, label, accent, 0);
                ty = y + if big { 36 } else { 26 };
            }
        } else {
            let line = if focus { c.primary } else if st.hover { c.on_surface } else { c.outline };
            self.rrs(x, y, w, h, r, under, Some(line), if focus { 2 } else { 1 });
            self.fill(tx - 4, y - 1, f.small.width(label) + 8, 3, under);
            self.t(&f.small, tx, y, label, accent, 0);
        }
        self.tf(&f.ui1, tx, ty, x + w - tx - if chevron { 30 } else { 10 }, value, c.on_surface);
        if chevron {
            self.icon(Ic::Chevron, x + w - 18 - k.sicon / 2, y, k.sicon, h, c.on_surface_variant, k.sicon);
        }
    }

    fn avatar(&mut self, x: i32, y: i32, size: i32, ini: &str, n: usize) {
        let f = self.f;
        self.rr(x, y, size, size, self.k.r.avatar, AVATAR[n % AVATAR.len()]);
        self.t(if size >= 34 { &f.small_b } else { &f.tiny_b }, x + size / 2, y + size / 2, ini, WHITE, 1);
    }

    /// Barra de busca: componente próprio (não é o campo de texto contornado). Recipiente preenchido, sem contorno,
    /// com o avatar da conta no fim. Na janela estreita leva o botão que abre o rail como modal.
    fn search_bar(&mut self, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f) = (self.k, self.c, self.f);
        let h = k.search;
        let st = self.hit(SEARCH, x, y, w, h);
        let bg = mix(c.surface_high, c.on_surface, if st.hover { 6 } else { 0 });
        let av = (h - 10).min(30);
        self.rr(x, y, w, h, k.r.search, bg);
        let mut tx = x + h * 3 / 10;
        self.icon(Ic::Search, tx, y, k.icon, h, c.on_surface_variant, k.icon);
        tx += k.icon + h / 4;
        let ex = x + w - (h - av) / 2 - av;
        self.avatar(ex, y + (h - av) / 2, av, "EK", 3);
        self.tf(&f.ui1, tx, y + h / 2, ex - 8 - tx, "Buscar nas mensagens", c.on_surface_variant);
        h
    }

    /// A camada de estado em volta de checkbox e radio.
    fn state_dot(&mut self, x: i32, y: i32, size: i32, st: St) {
        if st.hover {
            let s = size * 22 / 10;
            let r = if self.m3 { FULL } else { self.k.r.menu_item };
            let color = mix(self.c.surface, self.c.primary, if st.pressed { 16 } else { 8 });
            self.rr(x + size / 2 - s / 2, y + size / 2 - s / 2, s, s, r, color);
        }
    }

    fn checkbox(&mut self, id: Id, x: i32, y: i32, label: &str, on: bool, disabled: bool) {
        let (k, c, f) = (self.k, self.c, self.f);
        let s = k.cb;
        let st = if disabled { St::default() } else { self.hit(id, x - 6, y - 6, s + 20 + f.ui.width(label), s + 12) };
        if let Some(sk) = self.skin {
            let img = &sk.g[G_CB + on as usize][state_of(st, disabled)];
            self.cv.image(img, x + (s - img.w) / 2, y + (s - img.h) / 2);
            self.t(&f.ui, x + s + 10, y + s / 2, label, sk.color(if disabled { TDIS } else { T1 }, c.surface), 0);
            return;
        }
        let dim = mix(c.surface, c.on_surface, 38);
        self.state_dot(x, y, s, st);
        if on {
            self.rr(x, y, s, s, 2, if disabled { dim } else { c.primary });
            self.icon(Ic::Check, x, y, s, s, if disabled { c.surface } else { c.on_primary }, s);
        } else {
            let bg = if st.hover { mix(c.surface, c.primary, 8) } else { c.surface };
            self.rrs(x, y, s, s, 2, bg, Some(if disabled { dim } else { c.on_surface_variant }), 2);
        }
        self.t(&f.ui, x + s + 10, y + s / 2, label, if disabled { dim } else { c.on_surface }, 0);
    }

    fn radio(&mut self, id: Id, x: i32, y: i32, label: &str, on: bool) {
        let (k, c, f) = (self.k, self.c, self.f);
        let s = k.cb + 2;
        let st = self.hit(id, x - 6, y - 6, s + 20 + f.ui.width(label), s + 12);
        if let Some(sk) = self.skin {
            let img = &sk.g[G_RB + on as usize][state_of(st, false)];
            self.cv.image(img, x + (s - img.w) / 2, y + (s - img.h) / 2);
            self.t(&f.ui, x + s + 10, y + s / 2, label, sk.color(T1, c.surface), 0);
            return;
        }
        let d = s / 2;
        self.state_dot(x, y, s, st);
        let bg = if st.hover { mix(c.surface, c.primary, 8) } else { c.surface };
        self.rrs(x, y, s, s, FULL, bg, Some(if on { c.primary } else { c.on_surface_variant }), 2);
        if on {
            self.rr(x + (s - d) / 2, y + (s - d) / 2, d, d, FULL, c.primary);
        }
        self.t(&f.ui, x + s + 10, y + s / 2, label, c.on_surface, 0);
    }

    fn toggle(&mut self, id: Id, x: i32, y: i32, label: &str, on: bool) {
        let (k, c, f) = (self.k, self.c, self.f);
        let [w, h] = k.sw;
        let st = self.hit(id, x, y - 4, w + 12 + f.ui.width(label), h + 8);
        if let Some(sk) = self.skin {
            let img = &sk.g[G_TS + on as usize][state_of(st, false)];
            self.cv.image(img, x, y + (h - img.h) / 2);
            self.t(&f.ui, x + w.max(img.w) + 12, y + h / 2, label, sk.color(T1, c.surface), 0);
            return;
        }
        let r = k.r.sw.min(h / 2);
        let track = if st.hover { mix(c.primary, c.on_primary, 8) } else { c.primary };
        let knob = if st.hover { c.on_surface_variant } else { c.outline };
        if self.m3 {
            // trilho 52 x 32, alça de 24 ligado e 16 desligado
            if on {
                self.rr(x, y, w, h, r, track);
                self.rr(x + w - 28, y + 4, 24, 24, FULL, c.on_primary);
            } else {
                self.rrs(x, y, w, h, r, c.surface_highest, Some(c.outline), 2);
                self.rr(x + 8, y + 8, 16, 16, FULL, knob);
            }
        } else if on {
            self.rr(x, y, w, h, r, track);
            self.rr(x + w - h + 3, y + 3, h - 6, h - 6, (r - 3).max(0), c.on_primary);
        } else {
            self.rrs(x, y, w, h, r, c.surface_highest, Some(c.outline), 2);
            self.rr(x + 5, y + 5, h - 10, h - 10, (r - 5).max(0), knob);
        }
        self.t(&f.ui, x + w + 12, y + h / 2, label, c.on_surface, 0);
    }

    /// Chip de filtro, nas proporções dos tokens do Material: altura 32, ícone 18, 8 antes do ícone, 8 até o
    /// rótulo, 16 depois.
    fn chip(&mut self, id: Id, x: i32, y: i32, label: &str, on: bool) -> i32 {
        let (k, c, f) = (self.k, self.c, self.f);
        let (h, p, ic) = (k.chip, k.chip / 2, k.sicon);
        if let Some(sk) = self.skin {
            // o botão de alternar do sistema, sem o tique do Material
            let w = f.ui_b.width(label) + 2 * p;
            let st = self.hit(id, x, y, w, h);
            let img = &sk.g[G_TG + on as usize][state_of(st, false)];
            self.cv.image3(img, x, y, w, [6, 6]);
            let color = sk.color(if on { TACC } else { T1 }, Skin::under(img, c.surface));
            self.t(&f.ui_b, x + p, y + h / 2, label, color, 0);
            return w;
        }
        let lead = if on { p / 2 + ic + p / 2 } else { p };
        let w = f.ui_b.width(label) + lead + p;
        let st = self.hit(id, x, y, w, h);
        let fg = if on { c.on_secondary_container } else { c.on_surface_variant };
        let mut bg = if on { c.secondary_container } else { c.surface };
        if st.hover {
            bg = mix(bg, fg, if st.pressed { 16 } else { 8 });
        }
        self.rrs(x, y, w, h, k.r.chip, bg, if on { None } else { Some(c.outline) }, 1);
        if on {
            self.icon(Ic::Check, x + p / 2, y, ic, h, fg, ic);
        }
        self.t(&f.ui_b, x + lead, y + h / 2, label, fg, 0);
        w
    }

    fn popup(&mut self) {
        let Some(p) = &self.s.popup else { return };
        let (k, c, f, m3) = (self.k, self.c, self.f, self.m3);
        self.layer = 1;
        let ih = k.item;
        let (vp, ins, lead) = if m3 { (8, 0, 12) } else { (4, 4, 10) };
        let icons = p.selected.is_some() || p.items.iter().any(|it| it.icon.is_some() || it.check.is_some());
        let mut w = p.w;
        if w == 0 {
            for it in p.items.iter().filter(|it| !it.sep) {
                w = w.max(f.ui1.width(it.label) + if it.shortcut.is_empty() { 0 } else { f.small.width(it.shortcut) + 32 });
            }
            w += ins * 2 + lead * 2 + if icons { k.sicon + 12 } else { 0 };
        }
        let h = p.items.iter().map(|it| if it.sep { 9 } else { ih }).sum::<i32>() + vp * 2;
        let (x, y) = (p.x.min(self.w - w - 4).max(4), p.y.min(self.h - h - 4).max(4));
        let r = k.r.menu;
        self.hit(POPUP, x, y, w, h);
        // referência: elevação 2. Lite: sem sombra, o contorno separa o menu do que está embaixo
        self.shadow(x, y, w, h, r, 2);
        let base = if m3 { c.surface_low } else { c.surface };
        self.rrs(x, y, w, h, r, base, if m3 { None } else { Some(c.outline) }, 1);
        let mut iy = y + vp;
        for (i, it) in p.items.iter().enumerate() {
            if it.sep {
                let e = if m3 { 0 } else { 1 };
                self.fill(x + e, iy + 4, w - 2 * e, 1, c.outline_variant);
                iy += 9;
                continue;
            }
            let st = if it.disabled { St::default() } else { self.hit(ITEM + i as Id, x + ins, iy, w - ins * 2, ih) };
            let sel = p.selected == Some(i);
            if sel || st.hover {
                let bg = if sel { mix(c.secondary_container, c.on_secondary_container, if st.hover { 8 } else { 0 }) } else { mix(base, c.on_surface, if st.pressed { 14 } else { 8 }) };
                self.rr(x + ins, iy, w - ins * 2, ih, k.r.menu_item, bg);
            }
            let fg = if it.disabled { mix(base, c.on_surface, 38) } else if sel { c.on_secondary_container } else { c.on_surface };
            let mut tx = x + ins + lead;
            if icons {
                // o item escolhido de uma lista suspensa, e os itens marcados, levam o indicador de marcado
                if sel || it.check == Some(true) {
                    self.icon(Ic::Check, tx, iy, k.sicon, ih, fg, k.sicon);
                } else if let Some(ic) = it.icon {
                    self.icon(ic, tx, iy, k.sicon, ih, if it.disabled || sel { fg } else { c.on_surface_variant }, k.sicon);
                }
                tx += k.sicon + 12;
            }
            self.t(&f.ui1, tx, iy + ih / 2, it.label, fg, 0);
            if !it.shortcut.is_empty() {
                self.t(&f.small, x + w - ins - lead, iy + ih / 2, it.shortcut, if it.disabled { fg } else { c.on_surface_variant }, 2);
            }
            iy += ih;
        }
        self.layer = 0;
    }

    // ---------- a janela ----------
    /// As faixas do cromo (docs\scaffold.md T1, T2): a barra de título separada, a reservada (só os botões da janela)
    /// e a barra de menus. A moldura não muda com os menus na janela: mesmo fundo, nenhuma divisória.
    fn chrome(&mut self) {
        let (k, c, f, lay) = (self.k, self.c, self.f, self.lay);
        for &(kind, y, h) in &lay.chrome {
            match kind {
                Chrome::Title => {
                    self.rr(9, y + (h - 14) / 2, 14, 14, 4, c.primary);
                    self.tf(&f.small, 32, y + h / 2, lay.cap_x - 32 - 8, "Correio - Universal UI", c.on_surface);
                }
                Chrome::Reserved => {}
                Chrome::Menu => {
                    // o Material não tem este componente; o destaque usa o canto extrapequeno
                    let (ih, pad) = (k.bar - 6, k.bar * 38 / 100);
                    let (iy, under) = (y + (h - ih) / 2, c.surface_container);
                    let mut x = 6;
                    for (i, label) in MENUS.iter().enumerate() {
                        let bw = f.ui1.width(label) + pad * 2;
                        let open = self.s.popup.as_ref().is_some_and(|p| p.bar == Some(i));
                        let st = self.hit(BAR + i as Id, x, iy, bw, ih);
                        if open || st.hover {
                            self.rr(x, iy, bw, ih, k.r.bar, if open { c.secondary_container } else { mix(under, c.on_surface, 8) });
                        }
                        self.t(&f.ui1, x + bw / 2, iy + ih / 2, label, if open { c.on_secondary_container } else { c.on_surface }, 1);
                        x += bw + 2;
                    }
                }
            }
        }
    }

    /// Os botões da janela, na primeira faixa (T1, A9): até 48 de altura, encostados no topo. Ficam por cima do rail
    /// modal e continuam valendo com um menu aberto.
    fn caption(&mut self) {
        let (c, lay) = (self.c, self.lay);
        let (bw, ch) = (lay.bw, lay.cap_h);
        self.layer = 1;
        for (i, (id, ic)) in [(WMIN, Ic::Min), (WMAX, Ic::Max), (WCLOSE, Ic::Close)].into_iter().enumerate() {
            let x = lay.cap_x + bw * i as i32;
            let st = self.hit(id, x, 0, bw, ch);
            if st.hover {
                self.fill(x, 0, bw, ch, if id == WCLOSE { CLOSE_RED } else { mix(c.surface_container, c.on_surface, 10) });
            }
            self.icon(ic, x, 0, bw, ch, if st.hover && id == WCLOSE { WHITE } else { c.on_surface }, 14);
        }
        self.layer = 0;
    }

    /// O começo de uma appbar: o toggle do rail fechado (R1) e o botão de voltar. Devolve onde vai o resto: x inicial,
    /// y, x final (já sem o padding de S, A11) e a altura.
    fn bar_items(&mut self, b: &Bar, back: bool) -> (i32, i32, i32, i32) {
        let (k, c) = (self.k, self.c);
        let (y, bh) = (b.rect[1], b.rect[3] - b.rect[1]);
        let under = if b.in_card { c.surface } else { c.surface_container };
        // o desenho do ícone, e não a caixa do botão, se alinha ao padding
        let (mut x, by) = (b.rect[0] + b.pad[0] - (k.btn - k.icon) / 2, y + (bh - k.btn) / 2);
        let start = x;
        if b.toggle {
            self.icon_button(TOP_MENU, x, by, Ic::Menu, Variant::Standard, 0, under, c.on_surface, false, false);
            x += k.btn;
        }
        if back {
            self.icon_button(BACK, x, by, Ic::Back, Variant::Standard, 0, under, c.on_surface, false, false);
            x += k.btn;
        }
        (if x == start { b.rect[0] + b.pad[0] } else { x + 8 }, y, b.rect[2] - b.pad[1], bh)
    }

    /// Um destino do rail. Devolve quanto ele ocupa na vertical.
    #[allow(clippy::too_many_arguments)]
    fn rail_item(&mut self, id: Id, label: &str, ic: Ic, badge: u32, on: bool, iy: i32, w: i32, open: bool) -> i32 {
        let (k, c, f, m3) = (self.k, self.c, self.f, self.m3);
        let (bg, mg) = (self.rail_bg, if !open { 0 } else if m3 { 12 } else { 8 });
        let fg = if on { c.on_secondary_container } else { c.on_surface_variant };
        let fill = |st: St| if on { mix(c.secondary_container, c.on_secondary_container, if st.hover { 8 } else { 0 }) } else { mix(bg, c.on_surface, if st.pressed { 14 } else { 8 }) };
        let count = number(badge);
        if open {
            // expandido: ícone e rótulo na mesma linha
            let ih = k.nav_open;
            let st = self.hit(id, mg, iy, w - mg * 2, ih);
            if on || st.hover {
                self.rr(mg, iy, w - mg * 2, ih, k.r.rail_open, fill(st));
            }
            self.icon(ic, mg + 16, iy, k.icon, ih, fg, k.icon);
            self.t(if on { &f.ui_b } else { &f.ui }, mg + 16 + k.icon + 12, iy + ih / 2, label, fg, 0);
            if badge > 0 {
                self.t(&f.small_b, w - mg - 16, iy + ih / 2, &count, fg, 2);
            }
            return ih + if m3 { 0 } else { 2 };
        }
        if m3 {
            // referência: indicador de 56 x 32 só em volta do ícone
            let st = self.hit(id, 12, iy, 56, 56);
            if on || st.hover {
                self.rr(12, iy, 56, 32, FULL, fill(st));
            }
            self.icon(ic, 12, iy, 56, 32, fg, 24);
            self.t(if on { &f.small_b } else { &f.small }, 40, iy + 44, label, if on { c.on_surface } else { fg }, 1);
            if badge > 0 {
                self.rr(44, iy + 2, 16, 16, FULL, c.error);
                self.t(&f.tiny_b, 52, iy + 10, &count, c.on_error, 1);
            }
            return 60;
        }
        // lite: o destino escolhido é o bloco inteiro pintado, sem borda sólida
        let (iw, ih) = (w - 12, k.rail * 68 / 100);
        let st = self.hit(id, 6, iy, iw, ih);
        if on || st.hover {
            self.rr(6, iy, iw, ih, k.r.rail_item, fill(st));
        }
        self.icon(ic, 0, iy + ih * 36 / 100 - k.icon / 2, w, k.icon, fg, k.icon);
        self.t(if on { &f.tiny_b } else { &f.tiny }, w / 2, iy + ih * 76 / 100, label, fg, 1);
        if badge > 0 {
            let bs = k.small + 3;
            self.rr(w / 2 + 4, iy + 3, bs + 2, bs, FULL, c.error);
            self.t(&f.tiny_b, w / 2 + 5 + bs / 2, iy + 3 + bs / 2, &count, c.on_error, 1);
        }
        ih + 4
    }

    /// O rail: normal, expandido (o toggle) ou, em tela pequena, aberto como modal por cima da tela. Ele começa na
    /// primeira linha de appbar (R3) e tem a cor do fundo da janela (P7); só o modal tem fundo próprio.
    fn rail(&mut self, y: i32, h: i32, modal: bool) -> i32 {
        let (k, c, f, m3) = (self.k, self.c, self.f, self.m3);
        let open = self.s.rail_open || modal;
        let (w, bg, mg) = (if open { k.rail_open } else { k.rail }, if modal { c.surface_low } else { c.surface_container }, if !open { 0 } else if m3 { 12 } else { 8 });
        self.rail_bg = bg;
        if modal {
            self.shadow(0, y, w, h, 0, 3);
            self.fill(0, y, w, h, bg);
            if !m3 {
                self.fill(w, y, 1, h, c.outline);
            }
        }
        let saved = self.clip_begin([0, y, w + 1, y + h]);
        // o toggle se centra na primeira linha de appbar (R1)
        let r0 = self.lay.first_row().max(k.btn + 16);
        self.icon_button(RAIL_MENU, if open { mg + 4 } else { (w - k.btn) / 2 }, y + (r0 - k.btn) / 2, Ic::Menu, Variant::Standard, 0, bg, c.on_surface, false, false);
        let mut cy = y + r0;
        // escrever (o FAB)
        let fab = |st: St, a: u32, b: u32| mix(a, b, if st.pressed { 16 } else if st.hover { 8 } else { 0 });
        if m3 {
            let fw = if open { f.ui_b.width("Escrever") + 16 + 24 + 12 + 20 } else { 56 };
            let fx = if open { mg + 4 } else { (w - 56) / 2 };
            let st = self.hit(COMPOSE, fx, cy, fw, 56);
            self.shadow(fx, cy, fw, 56, 16, 3);
            self.rr(fx, cy, fw, 56, k.r.fab, fab(st, c.primary_container, c.on_primary_container));
            self.icon(Ic::Edit, fx + if open { 16 } else { 16 }, cy, 24, 56, c.on_primary_container, 24);
            if open {
                self.t(&f.ui_b, fx + 16 + 24 + 12, cy + 28, "Escrever", c.on_primary_container, 0);
            }
            cy += 56 + 20;
        } else if open {
            let fh = k.btn + 8;
            let st = self.hit(COMPOSE, mg, cy, w - mg * 2, fh);
            self.rr(mg, cy, w - mg * 2, fh, k.r.fab, fab(st, c.primary, c.on_primary));
            self.icon(Ic::Edit, mg + 14, cy, k.icon, fh, c.on_primary, k.icon);
            self.t(&f.ui_b, mg + 14 + k.icon + 12, cy + fh / 2, "Escrever", c.on_primary, 0);
            cy += fh + 12;
        } else {
            let (fw, fh) = (w - 16, k.rail * 66 / 100);
            let st = self.hit(COMPOSE, 8, cy, fw, fh);
            self.rr(8, cy, fw, fh, k.r.fab, fab(st, c.primary, c.on_primary));
            self.icon(Ic::Edit, 0, cy + fh * 36 / 100 - k.icon / 2, w, k.icon, c.on_primary, k.icon);
            self.t(&f.tiny_b, w / 2, cy + fh * 76 / 100, "Escrever", c.on_primary, 1);
            cy += fh + 10;
        }
        let view = self.s.view;
        for (i, (label, ic, badge, on)) in [("Entrada", Ic::Inbox, 4, view == View::Mail), ("Controles", Ic::Grid, 0, view == View::Controls), ("Conversas", Ic::Chat, 0, false), ("Vídeo", Ic::Video, 0, false)].into_iter().enumerate() {
            cy += self.rail_item(RAIL + i as Id, label, ic, badge, on, cy, w, open);
        }
        let bh = if open { k.nav_open } else if m3 { 56 } else { k.rail * 68 / 100 };
        if y + h - bh - 8 >= cy {
            // só se couber
            self.rail_item(RAIL_CFG, "Ajustes", Ic::Gear, 0, view == View::Settings, y + h - bh - 8, w, open);
        }
        self.clip_end(saved);
        w
    }

    /// O correio: o pane da lista (transparente, com a busca na appbar) e o do detalhe (em card ou não). Em tela
    /// pequena, um dos dois.
    fn mail_view(&mut self) {
        let (k, c, f, lay) = (self.k, self.c, self.f, self.lay);
        let (pad, av) = (k.pad, k.av);
        if let Some(p) = lay.pane_of(0) {
            if let Some(b) = lay.bar_of(0) {
                let (x0, y, x1, bh) = self.bar_items(b, false);
                self.search_bar(x0, y + (bh - k.search) / 2, x1 - x0);
            }
            let [lx, top, rx, bottom] = p.content;
            let lw = rx - lx;
            let mut cy = top;
            // cartão: linha do remetente (avatar), assunto e duas linhas do começo do texto
            let (subj_h, snip_h) = (k.ui + 8, k.ui + 6);
            let ch = pad + av + pad * 6 / 10 + subj_h + snip_h * 2 + pad - 3;
            for (i, mail) in MAILS.iter().enumerate() {
                if cy + ch > bottom {
                    break;
                }
                let on = i == self.s.sel;
                let st = self.hit(MAIL + i as Id, lx, cy, lw, ch);
                let fg = if on { c.on_secondary_container } else { c.on_surface };
                let dim = if on { fg } else { c.on_surface_variant };
                let cbg = if on { mix(c.secondary_container, fg, if st.hover { 6 } else { 0 }) } else { mix(c.surface, c.on_surface, if st.pressed { 10 } else if st.hover { 5 } else { 0 }) };
                self.rr(lx, cy, lw, ch, k.r.card, cbg);
                if self.cv.visible([lx, cy, lx + lw, cy + ch]) {
                    self.avatar(lx + pad, cy + pad, av, mail.ini, i);
                    let sb = k.btn.min(32);
                    let (tx, tw) = (lx + pad + av + pad * 3 / 4, lw - pad * 2);
                    self.tf(&f.ui1_b, tx, cy + pad + av / 2 - (k.ui + 3) / 2, lx + lw - pad - sb - tx, mail.from, fg);
                    self.t(&f.small, tx, cy + pad + av / 2 + (k.small + 4) / 2, mail.time, dim, 0);
                    let star = self.s.stars[i];
                    self.icon_button(STAR + i as Id, lx + lw - pad - sb + (sb - k.icon) / 2 - 2, cy + pad + av / 2 - sb / 2, Ic::Star, Variant::Standard, sb, cbg, if star { c.primary } else { dim }, false, star);
                    let ty = cy + pad + av + pad * 6 / 10;
                    self.tf(&f.subj, lx + pad, ty + subj_h / 2, tw, mail.subject, fg);
                    let text = mail.msgs[0].3.split('\n').next().unwrap_or("");
                    let lines = f.ui.wrap(text, tw);
                    self.t(&f.ui, lx + pad, ty + subj_h + snip_h / 2, lines[0], dim, 0);
                    if lines.len() > 1 {
                        // a segunda linha leva o resto do texto, cortado
                        let rest = &text[lines[1].as_ptr() as usize - text.as_ptr() as usize..];
                        self.tf(&f.ui, lx + pad, ty + subj_h + snip_h * 3 / 2, tw, rest, dim);
                    }
                } else {
                    // fora da área repintada: só a região da estrela
                    let sb = k.btn.min(32);
                    self.hit(STAR + i as Id, lx + lw - pad - sb + (sb - k.icon) / 2 - 2, cy + pad + av / 2 - sb / 2, sb, sb);
                }
                cy += ch + k.lgap;
            }
        }
        let Some(p) = lay.pane_of(1) else { return };
        // detalhe: no card, as mensagens se separam por uma divisória; sem card, cada uma é um cartão
        let in_card = p.kind == Kind::Card;
        let under = if in_card { c.surface } else { c.surface_container };
        let (mail, bs) = (&MAILS[self.s.sel], k.btn);
        if let Some(b) = lay.bar_of(1) {
            let (x0, y, x1, bh) = self.bar_items(b, lay.compact);
            let top = y + (bh - (k.title + 4 + k.small)) / 2;
            self.tf(&f.title, x0, top + k.title / 2, x1 - x0 - 2 * bs - 12, mail.subject, c.on_surface);
            let mut count = number(mail.msgs.len() as u32);
            count.push_str(if mail.msgs.len() == 1 { " mensagem" } else { " mensagens" });
            self.t(&f.small, x0, top + k.title + 4 + k.small / 2, &count, c.on_surface_variant, 0);
            // botões de ícone padrão: só têm fundo com o mouse em cima
            let (e, by) = (x1 + (bs - k.icon) / 2, y + (bh - bs) / 2);
            self.icon_button(TRASH, e - 2 * bs - 4, by, Ic::Trash, Variant::Standard, 0, under, c.on_surface_variant, false, false);
            let more = self.s.popup.as_ref().is_some_and(|p| p.owner == MORE);
            self.icon_button(MORE, e - bs, by, Ic::More, Variant::Standard, 0, under, c.on_surface_variant, more, false);
        }
        let [dx, top, dr, bottom] = p.content;
        let dw = dr - dx;
        // a rolagem passa por baixo do padding de cima, até a appbar
        let saved = self.clip_begin([dx, top - lay.s, dr, if in_card { bottom } else { self.h }]);
        let (ip, gap) = if in_card { (0, pad * 2) } else { (pad, k.lgap) };
        let mut my = top - self.s.scroll;
        for (n, (from, ini, time, body)) in mail.msgs.iter().enumerate() {
            let (lh, sb) = (k.body + 7, bs.min(32));
            let lines = f.body.wrap(body, dw - 2 * ip);
            let mh = ip + av + pad + k.small + pad * 3 / 4 + lines.len() as i32 * lh + if n == 0 { bs + pad } else { 0 } + ip;
            if !in_card {
                self.rr(dx, my, dw, mh, k.r.card, c.surface);
            } else if n > 0 {
                self.fill(dx, my - gap / 2, dw, 1, c.outline_variant);
            }
            self.avatar(dx + ip, my + ip, av, ini, if *ini == "EK" { 3 } else { MAILS.iter().position(|q| q.ini == *ini).unwrap_or(0) });
            let tx = dx + ip + av + pad * 3 / 4;
            self.t(&f.ui1_b, tx, my + ip + av / 2 - (k.ui + 3) / 2, from, c.on_surface, 0);
            self.t(&f.small, tx, my + ip + av / 2 + (k.small + 4) / 2, time, c.on_surface_variant, 0);
            self.icon_button(MSTAR + n as Id, dx + dw - ip - sb + (sb - k.icon) / 2 - 2, my + ip + av / 2 - sb / 2, Ic::Star, Variant::Standard, sb, c.surface, c.on_surface_variant, false, false);
            self.t(&f.small, dx + ip, my + ip + av + pad + k.small / 2, mail.to, c.on_surface_variant, 0);
            let mut ly = my + ip + av + pad + k.small + pad * 3 / 4 + lh / 2;
            for line in &lines {
                self.t(&f.body, dx + ip, ly, line, c.on_surface, 0);
                ly += lh;
            }
            if n == 0 {
                let by = ly - lh / 2 + pad / 2;
                let (w1, w2) = (self.button_w("Responder", true), self.button_w("Responder a todos", true));
                self.button(REPLY_ALL, dx + dw - ip - w2, by, "Responder a todos", Variant::Tonal, Some(Ic::ReplyAll), false);
                self.button(REPLY, dx + dw - ip - w2 - 8 - w1, by, "Responder", Variant::Outlined, Some(Ic::Reply), false);
            }
            my += mh + gap;
        }
        self.geo.scroll_max = (my - gap + self.s.scroll - bottom).max(0);
        self.clip_end(saved);
    }

    /// A appbar com o título da tela. Devolve o corpo do pane, onde vão os painéis.
    fn page(&mut self, title: &str) -> Rect {
        let (c, f, lay) = (self.c, self.f, self.lay);
        if let Some(b) = lay.bar_of(0) {
            let (x0, y, x1, bh) = self.bar_items(b, false);
            self.tf(&f.title, x0, y + bh / 2, x1 - x0, title, c.on_surface);
        }
        lay.panes[0].content
    }

    /// As colunas de painéis no corpo do pane (o padding de S já está fora).
    fn cols(&self, ct: Rect) -> Cols {
        let (w, gap) = (ct[2] - ct[0], self.k.gap);
        let n = if w >= 820 { 2 } else { 1 };
        let top = ct[1] - self.s.scroll2;
        Cols { x: ct[0], cw: (w - gap * (n as i32 - 1)) / n as i32, n, ys: [top, top] }
    }

    /// Um painel de altura útil `hh` na coluna mais curta. Devolve onde o conteúdo começa e a largura dele.
    fn panel(&mut self, cols: &mut Cols, title: &str, hh: i32) -> (i32, i32, i32) {
        let (k, c, f) = (self.k, self.c, self.f);
        let (pad, head) = (k.pad, k.small + k.pad);
        let col = if cols.n == 2 && cols.ys[1] < cols.ys[0] { 1 } else { 0 };
        let (px, py, ph) = (cols.x + col as i32 * (cols.cw + k.gap), cols.ys[col], pad + head + hh + pad);
        self.rr(px, py, cols.cw, ph, k.r.card, c.surface);
        self.tf(&f.small_b, px + pad, py + pad + k.small / 2, cols.cw - 2 * pad, title, c.on_surface_variant);
        cols.ys[col] += ph + k.gap;
        (px + pad, py + pad + head, cols.cw - 2 * pad)
    }

    /// `bottom`: onde o corpo termina (o padding de baixo já está fora).
    fn end_cols(&mut self, cols: &Cols, bottom: i32) {
        let lowest = if cols.n == 2 { cols.ys[0].max(cols.ys[1]) } else { cols.ys[0] };
        self.geo.scroll2_max = (lowest + self.s.scroll2 - self.k.gap - bottom).max(0);
    }

    fn controls_view(&mut self) {
        let (k, c, f, s, m3) = (self.k, self.c, self.f, self.s, self.m3);
        let ct = self.page("Controles");
        let saved = self.clip_begin([ct[0], ct[1] - self.lay.s, ct[2], self.h]);
        let mut cols = self.cols(ct);
        let (row, wide) = (k.btn + 12, cols.cw >= 500);

        let (px, py, _) = self.panel(&mut cols, "Botões (os mesmos em todos os temas; variantes do Material 3)", row * if wide { 4 } else { 5 } - 12);
        let mut bx = px;
        for (i, (label, v)) in [("Preenchido", Variant::Filled), ("Tonal", Variant::Tonal), ("Contornado", Variant::Outlined), ("Texto", Variant::Text)].into_iter().enumerate() {
            bx += self.button(BTN + i as Id, bx, py, label, v, None, false) + 8;
        }
        bx = px;
        for (i, (label, v, ic)) in [("Escrever", Variant::Filled, Ic::Edit), ("Responder", Variant::Tonal, Ic::Reply), ("Imprimir", Variant::Outlined, Ic::Print)].into_iter().enumerate() {
            bx += self.button(BTN + 4 + i as Id, bx, py + row, label, v, Some(ic), false) + 8;
        }
        bx = px;
        for v in [Variant::Filled, Variant::Outlined, Variant::Text] {
            bx += self.button(0, bx, py + row * 2, "Desativado", v, None, true) + 8;
        }
        bx = px;
        for (i, (ic, v)) in [(Ic::Star, Variant::Standard), (Ic::Edit, Variant::Filled), (Ic::Trash, Variant::Tonal), (Ic::More, Variant::Outlined)].into_iter().enumerate() {
            bx += self.icon_button(IBTN + i as Id, bx, py + row * 3, ic, v, 0, c.surface, c.on_surface_variant, false, false) + 8;
        }
        bx += 12;
        // botão segmentado: só as pontas são arredondadas, e o destaque do item escolhido acompanha
        let (sw, sh) = (f.ui_b.width("Semana") + k.sicon + 4 + k.bpad, k.btn);
        let (r, sy) = (k.r.btn.min(sh / 2), py + row * if wide { 3 } else { 4 });
        if !wide {
            bx = px;
        }
        self.rrs(bx, sy, sw * 3, sh, r, c.surface, Some(c.outline), 1);
        for (i, label) in ["Dia", "Semana", "Mês"].into_iter().enumerate() {
            let sx = bx + i as i32 * sw;
            let st = self.hit(SEG + i as Id, sx, sy, sw, sh);
            let (on, last, ri) = (s.seg == i, i == 2, (r - 1).max(0));
            let shape = if i == 0 { [ri, 0, 0, ri] } else if last { [0, ri, ri, 0] } else { [0; 4] };
            if on || st.hover {
                self.rr4(sx + 1, sy + 1, sw - if last { 2 } else { 1 }, sh - 2, shape, if on { c.secondary_container } else { mix(c.surface, c.on_surface, 8) });
            }
            if i > 0 {
                self.fill(sx, sy + 1, 1, sh - 2, c.outline);
            }
            let tx = sx + sw / 2 - f.ui_b.width(label) / 2 + if on { (k.sicon + 4) / 2 } else { 0 };
            if on {
                self.icon(Ic::Check, tx - 4 - k.sicon, sy, k.sicon, sh, c.on_secondary_container, k.sicon);
            }
            self.t(&f.ui_b, tx, sy + sh / 2, label, if on { c.on_secondary_container } else { c.on_surface }, 0);
        }

        // painel estreito: os três grupos ficam um embaixo do outro
        let rh = k.row;
        let (px, py, pw) = self.panel(&mut cols, "Seleção", rh * if wide { 3 } else { 8 } - (rh - k.cb - 2) + if wide { 0 } else { 10 });
        let (c2, c3, y2, y3) = if wide { (px + pw / 3, px + pw * 2 / 3, py, py) } else { (px, px, py + rh * 3, py + rh * 6) };
        self.checkbox(CHECK, px, py, "Pedir confirmação", s.check[0], false);
        self.checkbox(CHECK + 1, px, py + rh, "Baixar imagens", s.check[1], false);
        self.checkbox(0, px, py + rh * 2, "Desativado", true, true);
        for (i, label) in ["Sempre", "Só no Wi-Fi", "Nunca"].into_iter().enumerate() {
            self.radio(RADIO + i as Id, c2, y2 + rh * i as i32, label, s.radio == i);
        }
        let sg = rh.max(k.sw[1] + 8);
        self.toggle(SW, c3, y3, "Notificações", s.sw[0]);
        self.toggle(SW + 1, c3, y3 + sg, "Som", s.sw[1]);

        let (fh, fgp) = (k.field, (k.field / 2).max(28));
        let (px, py, pw) = self.panel(&mut cols, "Campos de texto e lista suspensa", 20 + fh * 2 + fgp + 14 + k.btn);
        let fw = (pw - 12) / 2;
        let x2 = px + fw + 12;
        let open = |id: Id| s.popup.as_ref().is_some_and(|p| p.owner == id);
        self.t(&f.tiny, px, py, "Contornado", c.on_surface_variant, 0);
        self.field(NAME, px, py + 20, fw, "Nome", "Sofia Duarte", false, false, false);
        self.field(FOLDER, x2, py + 20, fw, "Pasta", FOLDERS[s.folder], false, true, open(FOLDER));
        let y2 = py + 20 + fh + fgp;
        self.t(&f.tiny, px, y2 - 12, "Preenchido", c.on_surface_variant, 0);
        self.field(SUBJ, px, y2, fw, "Assunto", "Clube do jantar", true, false, false);
        self.field(FOLDER2, x2, y2, fw, "Pasta", FOLDERS[s.folder], true, true, open(FOLDER2));
        self.button(MENU_BTN, px, y2 + fh + 14, "Abrir menu", Variant::Outlined, None, false);

        let (px, py, pw) = self.panel(&mut cols, "Controle deslizante, progresso e chips", 54 + if wide { k.chip } else { k.chip * 2 + 8 });
        let tw = pw - 60;
        let (vx, hh, cy) = (px + tw * s.slider / 1000, if m3 { 44 } else { k.cb + 6 }, py + 12);
        let st = self.hit(SLIDER, px - 6, cy - 22, tw + 12, 44);
        self.geo.slider = (px, tw, [px - 8, cy - 24, px + pw + 2, py + 42]);
        if let Some(sk) = self.skin {
            // o trilho do sistema (a coluna do meio das imagens com o valor no mínimo e no máximo) e a alça dele
            let (lo, hi) = (&sk.g[G_SL][0], &sk.g[G_SL + 1][0]);
            let thumb = &sk.g[G_THUMB][state_of(st, false)];
            self.cv.image3(lo, px, cy - lo.h / 2, tw, [0, 0]);
            self.cv.image3(hi, px, cy - hi.h / 2, vx - px, [0, 0]);
            self.cv.image(thumb, vx - thumb.w / 2, cy - thumb.h / 2);
        } else if m3 {
            // referência: trilho de 16 e alça de 4 x 44, com um vão em volta da alça
            self.rr4(px, cy - 8, vx - 6 - px, 16, [8, 2, 2, 8], c.primary);
            self.rr4(vx + 6, cy - 8, px + tw - vx - 6, 16, [2, 8, 8, 2], c.secondary_container);
            self.rr(vx - 2, cy - 22, 4, hh, 2, c.primary);
        } else {
            self.rr(px, cy - 2, tw, 4, 2, c.secondary_container);
            self.rr(px, cy - 2, vx - px, 4, 2, c.primary);
            self.rr(vx - 3, cy - hh / 2, 6, hh, 2, if st.hover { mix(c.primary, c.on_primary, 12) } else { c.primary });
        }
        let mut pct = number((s.slider as u32 + 5) / 10);
        pct.push('%');
        self.t(&f.ui, px + pw, cy, &pct, c.on_surface, 2);
        self.rr(px, py + 36, pw, 4, 2, c.secondary_container);
        self.rr(px, py + 36, pw * s.slider / 1000, 4, 2, c.primary);
        let (mut bx, mut by) = (px, py + 54);
        for (i, label) in ["Não lidos", "Com anexo", "Com estrela"].into_iter().enumerate() {
            if !wide && i == 2 {
                (bx, by) = (px, by + k.chip + 8);
            }
            bx += self.chip(CHIP + i as Id, bx, by, label, s.chips[i]) + 8;
        }

        let (ih, th) = (k.list, k.tab);
        let (px, py, pw) = self.panel(&mut cols, "Abas e lista", th + 6 + ih * 3);
        let mut bx = px;
        for (i, label) in ["Todos", "Não lidos", "Com estrela"].into_iter().enumerate() {
            let tw = f.ui_b.width(label) + k.bpad * 3 / 2;
            let st = self.hit(TAB + i as Id, bx, py, tw, th);
            if st.hover {
                self.fill(bx, py, tw, th, mix(c.surface, c.primary, 8));
            }
            self.t(&f.ui_b, bx + tw / 2, py + th / 2, label, if s.tab == i { c.primary } else { c.on_surface_variant }, 1);
            if s.tab == i {
                self.rr4(bx + 8, py + th - 3, tw - 16, 3, if m3 { [3, 3, 0, 0] } else { [0; 4] }, c.primary);
            }
            bx += tw;
        }
        self.fill(px, py + th, pw, 1, c.outline_variant);
        for (i, mail) in MAILS[s.tab..s.tab + 3].iter().enumerate() {
            let (iy, on) = (py + th + 6 + i as i32 * ih, s.list_sel == i);
            let st = self.hit(LI + i as Id, px, iy, pw, ih);
            let fg = if on { c.on_secondary_container } else { c.on_surface };
            let dim = if on { fg } else { c.on_surface_variant };
            if on || st.hover {
                self.rr(px, iy, pw, ih, k.r.list, if on { c.secondary_container } else { mix(c.surface, c.on_surface, 8) });
            }
            self.icon(Ic::Article, px + 12, iy, k.icon, ih, dim, k.icon);
            self.tf(&f.ui1, px + 24 + k.icon, iy + ih / 2, pw - 110 - k.icon, mail.subject, fg);
            self.t(&f.small, px + pw - 12, iy + ih / 2, mail.time, dim, 2);
        }

        let per = if wide { 5 } else { 2 };
        let roles = [
            ("primary", c.primary, c.on_primary),
            ("primaryContainer", c.primary_container, c.on_primary_container),
            ("secondaryContainer", c.secondary_container, c.on_secondary_container),
            ("surface", c.surface, c.on_surface),
            ("surfaceLow", c.surface_low, c.on_surface),
            ("surfaceContainer", c.surface_container, c.on_surface),
            ("surfaceHigh", c.surface_high, c.on_surface),
            ("surfaceHighest", c.surface_highest, c.on_surface_variant),
            ("outline", c.outline, c.surface),
            ("error", c.error, c.on_error),
        ];
        let rows = (roles.len() as i32 + per - 1) / per;
        let (px, py, pw) = self.panel(&mut cols, "Cores do tema (papéis do Material)", 52 * rows + 2 * (k.small + 6));
        let sw = (pw - (per - 1) * 6) / per;
        for (i, (name, bg, fg)) in roles.into_iter().enumerate() {
            let (sx, sy) = (px + (i as i32 % per) * (sw + 6), py + (i as i32 / per) * 52);
            self.rrs(sx, sy, sw, 46, k.r.chip, bg, Some(c.outline_variant), 1);
            self.tf(&f.tiny, sx + 6, sy + 14, sw - 12, name, fg);
            self.tf(&f.tiny_b, sx + 6, sy + 31, sw - 12, &hex(bg), fg);
        }
        let ty = py + 52 * rows + 4;
        let (name, seed) = SEEDS[s.seed];
        self.rr(px, ty, k.small + 4, k.small + 4, 3, seed);
        let mut chosen = String::from("cor escolhida: ");
        chosen.push_str(name);
        chosen.push(' ');
        chosen.push_str(&hex(seed));
        self.t(&f.small, px + k.small + 12, ty + (k.small + 4) / 2, &chosen, c.on_surface, 0);
        let how = if s.hct { "cálculo do Material: a primária tem a matiz da cor, com croma e tom fixos" } else { "direto: a primária é a própria cor escolhida" };
        self.tf(&f.small, px, ty + k.small + 6 + (k.small + 4) / 2, pw, how, c.on_surface_variant);

        self.end_cols(&cols, ct[3]);
        self.clip_end(saved);
    }

    /// A tela de ajustes: esquema, estilo, cor do tema, qualidade dos cantos e o scaffold da janela.
    fn settings_view(&mut self) {
        let (k, c, f, s) = (self.k, self.c, self.f, self.s);
        let ct = self.page("Ajustes");
        let saved = self.clip_begin([ct[0], ct[1] - self.lay.s, ct[2], self.h]);
        let mut cols = self.cols(ct);
        let rh = k.row;
        let rows = |n: i32| rh * n - (rh - k.cb - 2);

        let (px, py, _) = self.panel(&mut cols, "Esquema", rows(2));
        for (i, label) in ["Claro", "Escuro"].into_iter().enumerate() {
            self.radio(SCHEME + i as Id, px, py + rh * i as i32, label, s.dark == (i == 1));
        }

        let note = k.small + 8;
        let (px, py, pw) = self.panel(&mut cols, "Estilo dos controles", rows(3) + 12 + k.sw[1] + note);
        for (i, label) in STYLE_NAMES.into_iter().enumerate() {
            self.radio(STYLE + i as Id, px, py + rh * i as i32, label, s.style == i);
        }
        // o modo host (docs\temas.md §6.1): os controles comuns desenhados pelo sistema
        let ty = py + rows(3) + 12;
        self.toggle(NATIVE_SW, px, ty, "Desenhados pelo Windows (WinUI 3)", s.native);
        let note = if self.native_missing {
            "O WinUI 3 não está disponível neste sistema."
        } else {
            "No Windows 11 com o Windows App Runtime: o sistema desenha, o resto é nosso."
        };
        self.tf(&f.small, px, ty + k.sw[1] + 6 + k.small / 2, pw, note, c.on_surface_variant);

        // cor do tema: as cores de teste, e se a escolhida passa pelo cálculo de cor do Material
        let sz = k.btn + 8;
        let cell = sz.max(f.small.width("Vermelho") + 4) + 8;
        let per = ((cols.cw - 2 * k.pad) / cell).clamp(1, SEEDS.len() as i32);
        let lines = (SEEDS.len() as i32 + per - 1) / per;
        let ch = sz + 6 + k.small + 12;
        let (px, py, pw) = self.panel(&mut cols, "Cor do tema", lines * ch + 4 + k.sw[1] + 10 + k.small + 4);
        for (i, (name, seed)) in SEEDS.into_iter().enumerate() {
            let (sx, sy) = (px + (i as i32 % per) * cell, py + 4 + (i as i32 / per) * ch);
            let (on, bx) = (s.seed == i, sx + (cell - 8 - sz) / 2);
            let st = self.hit(SEED + i as Id, sx, sy - 4, cell - 8, ch - 4);
            if on || st.hover {
                // o anel em volta da cor escolhida
                self.rrs(bx - 4, sy - 4, sz + 8, sz + 8, k.r.chip + 4, c.surface, Some(if on { c.primary } else { c.outline_variant }), 2);
            }
            self.rr(bx, sy, sz, sz, k.r.chip, seed);
            if on {
                self.icon(Ic::Check, bx, sy, sz, sz, WHITE, k.icon);
            }
            self.t(if on { &f.small_b } else { &f.small }, sx + (cell - 8) / 2, sy + sz + 8 + k.small / 2, name, if on { c.on_surface } else { c.on_surface_variant }, 1);
        }
        let ty = py + lines * ch + 8;
        self.toggle(HCT, px, ty, "Cálculo de cor do Material", s.hct);
        let note = if s.hct { "A primária fica com a matiz da cor, e o croma e o tom são os do Material." } else { "A primária é a própria cor escolhida." };
        self.tf(&f.small, px, ty + k.sw[1] + 10 + k.small / 2, pw, note, c.on_surface_variant);

        let (px, py, _) = self.panel(&mut cols, "Cantos", rows(2));
        for (i, label) in ["Suaves", "Baixa resolução (linhas inteiras, sem suavização)"].into_iter().enumerate() {
            self.radio(CORNERS + i as Id, px, py + rh * i as i32, label, s.low == (i == 1));
        }

        // o scaffold (docs\scaffold.md): a barra de título, os menus na janela e o detalhe do correio em card ou não
        let head = k.small + 8;
        let (px, py, pw) = self.panel(&mut cols, "Janela", head + rows(3));
        let x2 = px + pw / 2;
        self.t(&f.tiny, px, py + k.small / 2, "Barra de título", c.on_surface_variant, 0);
        for (i, (label, tb)) in [("Separada", TitleBar::Separate), ("Unificada", TitleBar::Unified), ("Reservada", TitleBar::Reserved)].into_iter().enumerate() {
            self.radio(TBAR + i as Id, px, py + head + rh * i as i32, label, s.titlebar == tb);
        }
        self.t(&f.tiny, x2, py + k.small / 2, "Detalhe do correio", c.on_surface_variant, 0);
        for (i, label) in ["Em card", "Sem card"].into_iter().enumerate() {
            self.radio(DETAIL + i as Id, x2, py + head + rh * i as i32, label, s.detail_card == (i == 0));
        }
        self.toggle(MENUS_SW, x2, py + head + rh * 2, "Menus na janela", s.menus);

        let (px, py, _) = self.panel(&mut cols, "Amostra", k.btn + 12 + k.chip);
        let mut bx = px;
        for (i, (label, v)) in [("Preenchido", Variant::Filled), ("Tonal", Variant::Tonal), ("Contornado", Variant::Outlined), ("Texto", Variant::Text)].into_iter().enumerate() {
            bx += self.button(BTN + i as Id, bx, py, label, v, None, false) + 8;
        }
        bx = px;
        for (i, label) in ["Não lidos", "Com anexo"].into_iter().enumerate() {
            bx += self.chip(CHIP + i as Id, bx, py + k.btn + 12, label, s.chips[i]) + 8;
        }
        self.toggle(SW, bx + 8, py + k.btn + 12 + (k.chip - k.sw[1]) / 2, "Notificações", s.sw[0]);

        self.end_cols(&cols, ct[3]);
        self.clip_end(saved);
    }

    fn draw(&mut self, maximized: bool) {
        let (k, c, w, h, lay) = (self.k, self.c, self.w, self.h, self.lay);
        self.fill(0, 0, w, h, c.surface_container);
        // a cor dos panes sobe por trás das appbars (P5); o card envolve o pane e as appbars dele (C1)
        for p in &lay.panes {
            let r = p.rect;
            match (p.kind, p.bg) {
                (Kind::Card, _) => self.rr(r[0], r[1], r[2] - r[0], r[3] - r[1], k.r.card + 4, c.surface),
                (Kind::Fill, Bg::Color(color)) => self.fill(r[0], r[1], r[2] - r[0], r[3] - r[1], color),
                _ => {}
            }
        }
        // a appbar fora de card com cor pinta a linha inteira (A10)
        for &(r, color) in &lay.bands {
            self.fill(r[0], r[1], r[2] - r[0], r[3] - r[1], color);
        }
        self.chrome();
        self.rail_bg = c.surface_container;
        if lay.rail_w > 0 {
            self.rail(lay.app_top, h - lay.app_top, false);
        }
        (self.geo.content, self.geo.caption, self.geo.compact) = ([lay.rail_w, lay.app_top, w, h], [lay.h0, lay.cap_x], lay.compact);
        let saved = self.clip_begin([lay.rail_w, 0, w, h]);
        match self.s.view {
            View::Mail => self.mail_view(),
            View::Controls => self.controls_view(),
            View::Settings => self.settings_view(),
        }
        // a appbar que o scaffold cria só para o toggle (R1)
        if let Some(b) = lay.implicit_bar() {
            self.bar_items(b, false);
        }
        self.clip_end(saved);
        if self.s.modal && lay.rail == RailMode::Modal {
            // o rail como modal: véu sobre a tela, e um clique fora fecha
            let top = lay.app_top;
            self.layer = 1;
            self.hit(SCRIM, 0, top, w, h - top);
            self.shade(0, top, w, h - top, 0, 82);
            self.rail(top, h - top, true);
            self.layer = 0;
        }
        self.caption();
        self.popup();
        if !maximized {
            self.cv.outline([0, 0, w, h], c.outline);
        }
    }
}

/// A tela declarada no scaffold: os panes e as appbars de cada vista, com as medidas do estilo. O S é a margem do
/// estilo (24 no Material 3 de referência, 16 no Lite, 12 no superdenso).
fn scaffold(s: &State, k: &Tokens, w: i32, h: i32) -> Layout {
    let detail = if s.detail_card { Bg::Card } else { Bg::Transparent };
    let mail_panes = [PaneDecl { background: Bg::Transparent, fr: 2 }, PaneDecl { background: detail, fr: 3 }];
    // a busca é mais alta que a appbar padrão; a linha fica com a altura dela (A9)
    let mail_bars = [BarDecl { h: k.search + k.pad, ..BarDecl::default() }, BarDecl::default()];
    let (page, title) = ([PaneDecl { background: Bg::Transparent, fr: 1 }], [BarDecl::default()]);
    let (panes, bars): (&[PaneDecl], &[BarDecl]) = match s.view {
        View::Mail if s.reading => (&mail_panes, &mail_bars),
        View::Mail => (&mail_panes[..1], &mail_bars[..1]),
        _ => (&page, &title),
    };
    let cfg = Config {
        titlebar: s.titlebar,
        menus: s.menus,
        rail: if s.rail_open { RailMode::Expanded } else { RailMode::Normal },
        rail_bg: Bg::Transparent,
        spacing: k.margin,
        bar_h: k.btn + 16,
        title_h: TITLE_H,
        menu_h: k.bar,
        rail_w: [k.rail, k.rail_open],
        panes,
        bars,
        active: if s.view == View::Mail && s.reading { s.active } else { 0 },
        compact_below: NARROW,
    };
    layout::layout(&cfg, w, h)
}

impl LiteApp {
    pub fn new(host: &mut dyn Host, style: usize) -> LiteApp {
        let style = style.min(2);
        let s = State {
            style,
            dark: false,
            seed: 0,
            hct: true,
            low: false,
            view: View::Mail,
            rail_open: false,
            modal: false,
            titlebar: TitleBar::Separate,
            menus: true,
            detail_card: true,
            active: 0,
            native: false,
            sel: 1,
            stars: [false, false, false, false, true, false],
            scroll: 0,
            scroll2: 0,
            reading: true,
            check: [true, false],
            radio: 0,
            sw: [true, false],
            chips: [true, false, true],
            tab: 0,
            folder: 1,
            list_sel: 0,
            slider: 600,
            seg: 1,
            focus: None,
            popup: None,
        };
        LiteApp {
            s,
            fonts: fonts(host, &STYLES[style]),
            font_style: style,
            regions: Vec::new(),
            hover: None,
            down: None,
            dragging: false,
            geo: Geo::default(),
            skin: None,
            native_missing: false,
        }
    }

    /// Troca o estilo (as fontes têm o tamanho do estilo).
    pub fn set_style(&mut self, host: &mut dyn Host, style: usize) {
        self.s.style = style.min(2);
        self.sync(host);
    }

    fn sync(&mut self, host: &mut dyn Host) {
        if self.font_style != self.s.style {
            self.fonts = fonts(host, &STYLES[self.s.style]);
            self.font_style = self.s.style;
        }
        // os controles do sistema: refeitos quando o estilo (as medidas) ou o esquema mudam
        let key = (self.s.style, self.s.dark);
        if self.s.native && self.skin.as_ref().map(|sk| sk.key) != Some(key) {
            self.skin = build_skin(host, key.0, key.1);
            if self.skin.is_none() {
                (self.s.native, self.native_missing) = (false, true);
            }
        }
    }

    /// Abre um menu da barra, como um clique no título dele (para as capturas).
    pub fn open_menu(&mut self, bar: usize) {
        let (x, y) = self.rect_of(BAR + bar as Id).map_or((6, TITLE_H + STYLES[self.s.style].bar), |r| (r[0], r[3] + 3));
        self.s.popup = Some(Popup { x, y, w: 0, items: self.menu(bar), bar: Some(bar), owner: 0, selected: None });
    }

    fn menu(&self, bar: usize) -> Vec<Item> {
        let s = &self.s;
        match bar {
            0 => alloc::vec![
                it("Nova mensagem", "Ctrl+N", Ic::Edit),
                it("Abrir...", "Ctrl+O", Ic::Open),
                SEP,
                it("Salvar como...", "Ctrl+S", Ic::Save),
                it("Imprimir...", "Ctrl+P", Ic::Print),
                SEP,
                Item { act: Act::Quit, ..it("Sair", "Alt+F4", Ic::Exit) },
            ],
            1 => alloc::vec![
                it("Desfazer", "Ctrl+Z", Ic::Undo),
                off(it("Refazer", "Ctrl+Y", Ic::Redo)),
                SEP,
                it("Recortar", "Ctrl+X", Ic::Cut),
                it("Copiar", "Ctrl+C", Ic::Copy),
                it("Colar", "Ctrl+V", Ic::Paste),
            ],
            2 => alloc::vec![
                chk("Painel de leitura", s.reading, Act::Reading),
                chk("Rail expandido", s.rail_open, Act::Rail),
                chk("Barra de título unificada", s.titlebar == TitleBar::Unified, Act::Unified),
                SEP,
                chk("Esquema escuro", s.dark, Act::Dark),
                SEP,
                chk("Correio", s.view == View::Mail, Act::Show(View::Mail)),
                chk("Controles", s.view == View::Controls, Act::Show(View::Controls)),
                chk("Ajustes", s.view == View::Settings, Act::Show(View::Settings)),
            ],
            3 => message_menu(true),
            _ => alloc::vec![it("Atalhos do teclado", "", Ic::Keyboard), it("Sobre o Universal UI", "", Ic::Info)],
        }
    }

    fn over(&self) -> bool {
        self.s.popup.is_some() || self.s.modal
    }

    fn region_at(&self, x: i32, y: i32) -> Option<&Region> {
        let over = self.over();
        self.regions.iter().rev().find(|r| inside(r.r, x, y) && inside(r.clip, x, y) && !(over && r.layer == 0 && (!r.bar || self.s.modal)))
    }

    fn rect_of(&self, id: Id) -> Option<Rect> {
        self.regions.iter().rev().find(|r| r.id == id).map(|r| r.r)
    }

    /// O que redesenhar quando a região muda de estado: ela, com folga para a camada de estado.
    fn area_of(&self, id: Option<Id>) -> Option<Rect> {
        let r = self.regions.iter().rev().find(|r| Some(r.id) == id)?;
        let a = cut([r.r[0] - 10, r.r[1] - 10, r.r[2] + 10, r.r[3] + 10], r.clip);
        (a[0] < a[2] && a[1] < a[3]).then_some(a)
    }

    fn show(&mut self, view: View) {
        if self.s.view != view {
            self.s.scroll2 = 0;
        }
        self.s.view = view;
        self.s.modal = false;
    }

    fn act(&mut self, act: Act) -> Command {
        let s = &mut self.s;
        match act {
            Act::None => {}
            Act::Reading => s.reading = !s.reading,
            Act::Rail => s.rail_open = !s.rail_open,
            Act::Dark => s.dark = !s.dark,
            Act::Unified => s.titlebar = if s.titlebar == TitleBar::Unified { TitleBar::Separate } else { TitleBar::Unified },
            Act::Show(view) => self.show(view),
            Act::Star => s.stars[s.sel] = !s.stars[s.sel],
            Act::Folder(i) => s.folder = i,
            Act::Quit => return Command::Close,
        }
        Command::None
    }

    /// Um clique na região. Devolve o comando para o host e se só a própria região mudou.
    fn click(&mut self, id: Id) -> (Command, bool) {
        let rect = self.rect_of(id).unwrap_or_default();
        let n = |base: Id| (id - base) as usize;
        let mut local = false;
        match id {
            WMIN => return (Command::Minimize, true),
            WMAX => return (Command::ToggleMaximize, true),
            WCLOSE => return (Command::Close, true),
            RAIL_MENU => {
                if self.s.modal {
                    self.s.modal = false;
                } else {
                    self.s.rail_open = !self.s.rail_open;
                }
            }
            SCRIM => self.s.modal = false,
            TOP_MENU => self.s.modal = true,
            BACK => self.s.active = 0,
            MENUS_SW => self.s.menus = !self.s.menus,
            NATIVE_SW => self.s.native = !self.s.native,
            RAIL_CFG => self.show(View::Settings),
            MORE => self.s.popup = Some(Popup { x: rect[2] - 240, y: rect[3] + 4, w: 0, items: message_menu(false), bar: None, owner: MORE, selected: None }),
            MENU_BTN => self.s.popup = Some(Popup { x: rect[0], y: rect[3] + 2, w: 0, items: message_menu(true), bar: None, owner: MENU_BTN, selected: None }),
            FOLDER | FOLDER2 => {
                let items = FOLDERS.iter().enumerate().map(|(i, label)| Item { label, shortcut: "", icon: None, check: None, sep: false, disabled: false, act: Act::Folder(i) }).collect();
                self.s.popup = Some(Popup { x: rect[0], y: rect[3] + 2, w: rect[2] - rect[0], items, bar: None, owner: id, selected: Some(self.s.folder) });
            }
            HCT => self.s.hct = !self.s.hct,
            _ if (BAR..BAR + 5).contains(&id) => {
                if self.s.popup.as_ref().is_some_and(|p| p.bar == Some(n(BAR))) {
                    self.s.popup = None;
                } else {
                    self.open_menu(n(BAR));
                }
            }
            _ if (RAIL..RAIL + 2).contains(&id) => self.show(if id == RAIL { View::Mail } else { View::Controls }),
            _ if (MAIL..MAIL + 6).contains(&id) => {
                (self.s.sel, self.s.scroll) = (n(MAIL), 0);
                // em tela pequena, abrir o email mostra o pane do detalhe
                if self.geo.compact {
                    self.s.active = 1;
                }
            }
            _ if (STAR..STAR + 6).contains(&id) => (self.s.stars[n(STAR)], local) = (!self.s.stars[n(STAR)], true),
            _ if (SEG..SEG + 3).contains(&id) => self.s.seg = n(SEG),
            _ if (CHECK..CHECK + 2).contains(&id) => (self.s.check[n(CHECK)], local) = (!self.s.check[n(CHECK)], true),
            _ if (RADIO..RADIO + 3).contains(&id) => self.s.radio = n(RADIO),
            _ if (SW..SW + 2).contains(&id) => (self.s.sw[n(SW)], local) = (!self.s.sw[n(SW)], true),
            _ if (CHIP..CHIP + 3).contains(&id) => self.s.chips[n(CHIP)] = !self.s.chips[n(CHIP)],
            _ if (TAB..TAB + 3).contains(&id) => self.s.tab = n(TAB),
            _ if (LI..LI + 3).contains(&id) => self.s.list_sel = n(LI),
            _ if (SCHEME..SCHEME + 2).contains(&id) => self.s.dark = id == SCHEME + 1,
            _ if (STYLE..STYLE + 3).contains(&id) => (self.s.style, self.s.scroll, self.s.scroll2) = (n(STYLE), 0, 0),
            _ if (SEED..SEED + SEEDS.len() as Id).contains(&id) => self.s.seed = n(SEED),
            _ if (CORNERS..CORNERS + 2).contains(&id) => self.s.low = id == CORNERS + 1,
            _ if (TBAR..TBAR + 3).contains(&id) => self.s.titlebar = [TitleBar::Separate, TitleBar::Unified, TitleBar::Reserved][n(TBAR)],
            _ if (DETAIL..DETAIL + 2).contains(&id) => self.s.detail_card = id == DETAIL,
            _ if id >= ITEM => {
                if let Some(p) = self.s.popup.take()
                    && let Some(item) = p.items.get(n(ITEM))
                {
                    return (self.act(item.act), false);
                }
            }
            // sem ação: só o estado de apertado mudou
            _ => local = true,
        }
        (Command::None, local)
    }

    fn drag_to(&mut self, x: i32) -> Reply {
        let (px, tw, area) = self.geo.slider;
        self.s.slider = ((x - px) * 1000 / tw.max(1)).clamp(0, 1000);
        Reply { repaint: true, areas: alloc::vec![area], ..Reply::default() }
    }

    fn whole() -> Reply {
        Reply { repaint: true, ..Reply::default() }
    }

    fn areas(list: [Option<Rect>; 2]) -> Reply {
        let areas: Vec<Rect> = list.into_iter().flatten().collect();
        Reply { repaint: !areas.is_empty(), areas, ..Reply::default() }
    }
}

impl App for LiteApp {
    fn title(&self) -> &str {
        "Correio - Universal UI"
    }

    fn part(&mut self, win: Window, x: i32, y: i32) -> Part {
        if !win.maximized {
            const B: i32 = 5;
            let (l, r, t, b) = (x < B, x >= win.w - B, y < B, y >= win.h - B);
            match (l, r, t, b) {
                (true, _, true, _) => return Part::TopLeft,
                (_, true, true, _) => return Part::TopRight,
                (true, _, _, true) => return Part::BottomLeft,
                (_, true, _, true) => return Part::BottomRight,
                (true, ..) => return Part::Left,
                (_, true, ..) => return Part::Right,
                (_, _, true, _) => return Part::Top,
                (_, _, _, true) => return Part::Bottom,
                _ => {}
            }
        }
        // a faixa dos botões da janela arrasta onde não há controle: também a appbar na barra unificada
        let [h0, cap_x] = self.geo.caption;
        if y < h0 && x < cap_x && !self.over() && self.region_at(x, y).is_none() { Part::Caption } else { Part::Client }
    }

    fn mouse(&mut self, host: &mut dyn Host, _win: Window, kind: Mouse, x: i32, y: i32) -> Reply {
        match kind {
            Mouse::Move => {
                if self.dragging {
                    return self.drag_to(x);
                }
                let (id, bar) = self.region_at(x, y).map_or((None, false), |r| (Some(r.id), r.bar));
                // com um menu da barra aberto, passar por outro título troca de menu
                if let (Some(id), true, Some(open)) = (id, bar, self.s.popup.as_ref().and_then(|p| p.bar))
                    && (id - BAR) as usize != open
                {
                    self.hover = Some(id);
                    self.open_menu((id - BAR) as usize);
                    return Self::whole();
                }
                if id == self.hover {
                    return Reply::default();
                }
                let reply = Self::areas([self.area_of(id), self.area_of(self.hover)]);
                self.hover = id;
                reply
            }
            Mouse::Leave => {
                if self.down.is_some() {
                    return Reply::default();
                }
                let reply = Self::areas([self.area_of(self.hover), None]);
                self.hover = None;
                reply
            }
            Mouse::Down | Mouse::DoubleClick => {
                let id = self.region_at(x, y).map(|r| r.id);
                let focus = id.filter(|id| *id == NAME || *id == SUBJ);
                let refocus = focus != self.s.focus;
                self.s.focus = focus;
                if id.is_none() && self.over() {
                    self.s.popup = None;
                    self.s.modal = false;
                    return Self::whole();
                }
                let old = self.hover;
                (self.down, self.hover) = (id, id);
                if id == Some(SLIDER) {
                    self.dragging = true;
                    return self.drag_to(x);
                }
                if refocus { Self::whole() } else { Self::areas([self.area_of(id), self.area_of(old).filter(|_| old != id)]) }
            }
            Mouse::Up => {
                self.dragging = false;
                let id = self.region_at(x, y).map(|r| r.id);
                let was = self.down.take();
                self.hover = id;
                if was.is_none() || id != was {
                    return Self::areas([self.area_of(was), self.area_of(id)]);
                }
                let area = self.area_of(id);
                let (command, local) = self.click(id.unwrap_or(0));
                self.sync(host);
                let mut reply = if local { Self::areas([area, None]) } else { Self::whole() };
                reply.command = command;
                reply
            }
        }
    }

    fn wheel(&mut self, _win: Window, _x: i32, _y: i32, notches: i32) -> Reply {
        if self.over() {
            return Reply::default();
        }
        let (at, max) = if self.s.view == View::Mail { (&mut self.s.scroll, self.geo.scroll_max) } else { (&mut self.s.scroll2, self.geo.scroll2_max) };
        let to = (*at - notches * 48).clamp(0, max);
        if to == *at {
            return Reply::default();
        }
        *at = to;
        Reply { repaint: true, areas: alloc::vec![self.geo.content], ..Reply::default() }
    }

    fn key(&mut self, _win: Window, key: Key) -> Reply {
        if self.s.view != View::Mail || self.over() {
            return Reply::default();
        }
        let to = match key {
            Key::Up => self.s.sel.saturating_sub(1),
            Key::Down => (self.s.sel + 1).min(MAILS.len() - 1),
        };
        if to == self.s.sel {
            return Reply::default();
        }
        // primeiro o email que ganhou a seleção, depois o que perdeu, depois o detalhe
        let cards = [self.area_of(Some(MAIL + to as Id)), self.area_of(Some(MAIL + self.s.sel as Id))];
        (self.s.sel, self.s.scroll) = (to, 0);
        let mut reply = Self::areas(cards);
        if reply.areas.len() < 2 {
            return Self::whole();
        }
        let c = self.geo.content;
        reply.areas.push([reply.areas[0][2], c[1], c[2], c[3]]);
        reply
    }

    fn activate(&mut self, _win: Window, _active: bool) -> Reply {
        Reply::default()
    }

    fn paint(&mut self, cv: &mut Canvas, win: Window) {
        self.regions.clear();
        if win.w >= NARROW {
            self.s.modal = false;
        }
        let s = &self.s;
        let lay = scaffold(s, &STYLES[s.style], win.w, win.h);
        let mut p = P {
            cv,
            k: &STYLES[s.style],
            c: SCHEMES[s.seed][s.hct as usize][s.dark as usize],
            f: &self.fonts,
            s,
            regions: &mut self.regions,
            hover: self.hover,
            down: self.down,
            layer: 0,
            clip: [0, 0, win.w, win.h],
            w: win.w,
            h: win.h,
            lay: &lay,
            rail_bg: 0,
            m3: s.style == 0,
            geo: self.geo,
            skin: if s.native { self.skin.as_ref() } else { None },
            native_missing: self.native_missing,
        };
        p.draw(win.maximized);
        self.geo = p.geo;
    }
}
