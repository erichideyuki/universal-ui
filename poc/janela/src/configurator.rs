//! The UniversalBox configurator made on this engine: the desktop version of the HTML prototype
//! (`universal-box\docs\configurador\prototipo\index.html`, host "Windows 11", style "Nativo do host" mapped to the
//! Lite style, light and dark), to see what universal-ui already sustains in its first consumer.
//!
//! - **Boxes:** the storage model. A working-folder selector, the use of the disk (a segmented bar, a legend and, for
//!   "all", three numbers), the items header with the order, and one row per box with its avatar, details and
//!   exclusive size.
//! - **Box:** a header (avatar, platform, state, folder, sizes) and a grouped card with six sections; each opens a
//!   page: apps, permissions, space, layers, appearance and advanced.
//! - **Appearance** (a box, a platform or all boxes): the cascade of section 5.8 of the configurator spec. The
//!   preview is a sample window drawn by the frames and buttons of the eras of the POC (`frame.rs`, `visual.rs`),
//!   and the colour count is really applied to its pixels. Changes apply at once: there is no draft.
//! - **Settings:** the appearance for all boxes, the working folders and one entry per platform.
//!
//! Underneath: the scaffold (`layout.rs`) places the rail, the title appbar and the pane; the tokens, the fonts and
//! the colours are the Lite ones (`lite.rs`, `lite_colors.rs`). The components (button, drop-down, overflow menu,
//! grouped card, breadcrumb, usage bar) are copied and adapted here from `lite.rs`, because there they are tied to the
//! state of that screen; they sit in one marked block, each with the package of `docs\packages.md` it goes to.
//!
//! The data are the ones of the prototype: boxes w311, ubuntu and linux-test are real numbers of Eric's machine of
//! 2026-12-02; the others, the working folders and the volumes are invented there. Nothing is written to disk.
use crate::app::{App, Command, Host, Key, Mouse, Reply, Window};
use crate::canvas::{Canvas, Font, Rect, inside};
use crate::components::menu::{self, At, Item, Menu};
use crate::components::select;
use crate::frame::{self, Part};
use crate::layout::{self, Bar, BarDecl, Bg, Chrome, Config, Layout, PaneDecl, RailMode, TitleBar};
use crate::lite::{Fonts, NARROW, TITLE_H, fonts};
use crate::lite_colors::{SCHEMES, Scheme};
use crate::lite_icons::{self as icons, Ic};
use crate::m3::rgb;
use crate::os_icon::{self, Os};
use crate::paint::{self, CENTER, LEFT, RIGHT, cut, inset};
use crate::rt::number;
use crate::theme::PartPainter;
use crate::theme_choice::{Measures, ThemeChoice, resolve, resolve_without_host};
use crate::tokens::{FULL, STYLES, Tokens, mix};
use crate::visual::{COLOR_BTNTEXT, COLOR_WINDOWTEXT, Theme, Visual};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

const WHITE: u32 = 0xFFFFFF;
/// The "···" of the overflow buttons: three middle dots (U+00B7, Latin-1).
const DOTS: &str = "\u{b7}\u{b7}\u{b7}";

/// The red of the close button on hover (COLORREF): prior knowledge (the red of the close button of Windows 11), copied
/// from `CLOSE_RED` of `lite.rs`.
const CLOSE_RED: u32 = 0x1C2BC4;

/// How the file manager of the host is called (host convention: Explorer, Finder, Files).
const FILE_MANAGER: &str = "Explorer";

/// A number in decimal: the one formatter of the crate (`rt::number`).
fn num(n: u32) -> String {
    let mut s = String::new();
    number(&mut s, n);
    s
}

fn upper(s: &str) -> String {
    s.chars().flat_map(char::to_uppercase).collect()
}

fn cat(parts: &[&str]) -> String {
    let mut s = String::new();
    for p in parts {
        s.push_str(p);
    }
    s
}

/// Sizes are in kB (1000 bytes).
type Kb = u32;
const MB: Kb = 1000;
const GB: Kb = 1_000_000;

/// "122,1 MB", "210,4 GB", "42 kB", "0 B": the `fmt` of the prototype. Only 32-bit arithmetic: the runtime of the POC
/// has no 64-bit division.
fn fmt(kb: Kb) -> String {
    let dec = |tenths: Kb, suffix: &str| cat(&[&num(tenths / 10), ",", &num(tenths % 10), suffix]);
    if kb >= GB {
        dec((kb + 50_000) / 100_000, " GB")
    } else if kb >= MB {
        dec((kb + 50) / 100, " MB")
    } else if kb > 0 {
        cat(&[&num(kb), " kB"])
    } else {
        String::from("0 B")
    }
}

/// The widths, in pixels, of the segments of a usage bar of width `w`: `v * w / total` without a wide intermediate
/// (both scaled down until the product fits in 32 bits), each at least 3 px (`min-width: 3px` of `.barra-uso i`) and
/// the last cut at the end of the bar.
fn bar_spans(segs: &[(Option<u32>, Kb)], w: i32, total: Kb) -> Vec<(Option<u32>, i32)> {
    let (mut at, mut out) = (0, Vec::new());
    for (color, v) in segs {
        let (mut v, mut tot) = (*v, total);
        while tot > 1 << 20 {
            tot >>= 1;
            v >>= 1;
        }
        let len = ((v * w as u32 / tot.max(1)) as i32).max(3).min(w - at);
        out.push((*color, len));
        at += len;
    }
    out
}

// ------------------------------------------------------------------------------------------------------------ data

struct Volume {
    name: &'static str,
    total: Kb,
    free: Kb,
}

/// The volumes of the prototype (host Windows): invented, as the free space.
static VOLUMES: [Volume; 2] = [Volume { name: "Dados (D:)", total: 931_500_000, free: 210_400_000 }, Volume { name: "Sistema (C:)", total: 476_300_000, free: 88_200_000 }];

struct Folder {
    name: &'static str,
    vol: usize,
    path: &'static str,
}

/// The working folders (`PASTAS`), with the Windows paths; "..." stands for the ellipsis of the prototype, which is
/// outside Latin-1.
static FOLDERS: [Folder; 3] = [
    Folder { name: "Boxes do projeto", vol: 0, path: "D:\\...\\universal-box\\boxes" },
    Folder { name: "Jogos antigos", vol: 0, path: "D:\\Jogos\\boxes" },
    Folder { name: "Armaz\u{e9}m do UniversalBox", vol: 1, path: "%LOCALAPPDATA%\\UniversalBox" },
];
/// The folder that keeps the layers (`armazem`).
const STORE: usize = 2;
/// In the store: the shared layers and the ones no box uses (`ARMAZEM`).
const STORE_SHARED: Kb = 48 * MB;
const STORE_UNUSED: Kb = 12_400;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Running,
    Stopped,
    NoApps,
    Pending,
    Error,
}

impl Status {
    fn name(self) -> &'static str {
        match self {
            Status::Running => "rodando",
            Status::Stopped => "parada",
            Status::NoApps => "sem apps",
            Status::Pending => "permiss\u{e3}o pendente",
            Status::Error => "com erro",
        }
    }

    /// The pill (`.selo`): background and text, light and dark.
    fn pill(self, dark: bool) -> (u32, u32) {
        let (bg, fg) = match (self, dark) {
            (Status::Running, false) => (0xd8f5dd, 0x106b21),
            (Status::Running, true) => (0x1f4a2a, 0x9be3ab),
            (Status::NoApps, false) => (0xfff1c9, 0x7a5600),
            (Status::NoApps, true) => (0x4a3c10, 0xf3d77a),
            (Status::Pending, false) => (0xffe4cc, 0x8a3d00),
            (Status::Pending, true) => (0x55300f, 0xffc08a),
            (Status::Error, false) => (0xfddcdc, 0xa01010),
            (Status::Error, true) => (0x5a1c1c, 0xffb0b0),
            // `.selo.parada`: the neutral one is mixed from the scheme where it is drawn
            (Status::Stopped, _) => (0, 0),
        };
        (rgb(bg), rgb(fg))
    }
}

struct App_ {
    name: &'static str,
    on_host: bool,
    exe: &'static str,
}

struct BoxInfo {
    id: &'static str,
    name: &'static str,
    /// The platform as it is written on the box ("Linux (Ubuntu)").
    plat_name: &'static str,
    /// The id of the platform of the cascade.
    plat: &'static str,
    os: Os,
    version: Option<&'static str>,
    bits: u8,
    status: Status,
    folder: usize,
    last_use: &'static str,
    last_n: u32,
    apps: &'static [App_],
    excl: Kb,
    shared: Kb,
    layers: &'static [&'static str],
    origin: &'static str,
    /// What the box wrote, per folder, in hundredths of MB (only the w311 has it).
    dirs: &'static [(&'static str, u32)],
}

static BOXES: [BoxInfo; 7] = [
    BoxInfo {
        id: "w311",
        name: "w311",
        plat_name: "Windows 3.11",
        plat: "w311",
        os: Os::Windows,
        version: Some("3.1"),
        bits: 16,
        status: Status::Running,
        folder: 0,
        last_use: "hoje, 00:26",
        last_n: 1,
        apps: &[App_ { name: "Notepad", on_host: true, exe: "C:\\WINDOWS\\NOTEPAD.EXE" }],
        excl: 122_070,
        shared: 0,
        layers: &[],
        origin: "adotada (pasta boxes\\w311, sem Boxfile at\u{e9} agora)",
        dirs: &[("out-linux", 6344), ("out311", 837), ("outfo", 836), ("out9x311", 834), ("out", 798), ("out10", 797), ("out9x", 796), ("outnativo", 795), ("c (o drive C:)", 105), ("outros", 65)],
    },
    BoxInfo {
        id: "ubuntu",
        name: "ubuntu",
        plat_name: "Linux (Ubuntu)",
        plat: "linux",
        os: Os::Linux,
        version: None,
        bits: 64,
        status: Status::Stopped,
        folder: 0,
        last_use: "ontem",
        last_n: 2,
        apps: &[App_ { name: "Terminal (bash)", on_host: true, exe: "/bin/bash" }],
        excl: 71_250,
        shared: 0,
        layers: &[],
        origin: "adotada (boxes\\ubuntu)",
        dirs: &[],
    },
    BoxInfo {
        id: "linux-test",
        name: "linux-test",
        plat_name: "Linux (BusyBox)",
        plat: "linux",
        os: Os::Linux,
        version: None,
        bits: 64,
        status: Status::NoApps,
        folder: 0,
        last_use: "h\u{e1} 6 dias",
        last_n: 5,
        apps: &[App_ { name: "Shell (sh)", on_host: false, exe: "/bin/sh" }],
        excl: 1_140,
        shared: 0,
        layers: &[],
        origin: "adotada (boxes\\linux-test)",
        dirs: &[],
    },
    BoxInfo {
        id: "office",
        name: "office-97",
        plat_name: "Windows 98",
        plat: "w98",
        os: Os::Windows,
        version: Some("98"),
        bits: 32,
        status: Status::Pending,
        folder: 2,
        last_use: "h\u{e1} 2 dias",
        last_n: 3,
        apps: &[App_ { name: "Word", on_host: true, exe: "C:\\MSOFFICE\\WINWORD\\WINWORD.EXE" }, App_ { name: "Excel", on_host: true, exe: "C:\\MSOFFICE\\EXCEL\\EXCEL.EXE" }],
        excl: 212_000,
        shared: 48_000,
        layers: &["base/win32-98se"],
        origin: "criada aqui",
        dirs: &[],
    },
    BoxInfo {
        id: "jogos",
        name: "jogos-98",
        plat_name: "Windows 98",
        plat: "w98",
        os: Os::Windows,
        version: Some("98"),
        bits: 32,
        status: Status::Stopped,
        folder: 1,
        last_use: "h\u{e1} 3 meses",
        last_n: 9,
        apps: &[App_ { name: "Card game", on_host: true, exe: "C:\\GAMES\\CARDS.EXE" }],
        excl: 35_000,
        shared: 48_000,
        layers: &["base/win32-98se"],
        origin: "importada (jogos.ubox)",
        dirs: &[],
    },
    BoxInfo {
        id: "mac",
        name: "utilitarios-mac",
        plat_name: "macOS 15",
        plat: "mac",
        os: Os::MacOs,
        version: Some("15"),
        bits: 64,
        status: Status::Stopped,
        folder: 2,
        last_use: "h\u{e1} 1 semana",
        last_n: 6,
        apps: &[App_ { name: "Terminal (zsh)", on_host: true, exe: "/bin/zsh" }],
        excl: 18_400,
        shared: 0,
        layers: &[],
        origin: "criada aqui",
        dirs: &[],
    },
    BoxInfo {
        id: "planilhas",
        name: "planilhas-antigas",
        plat_name: "Windows 3.11",
        plat: "w311",
        os: Os::Windows,
        version: Some("3.1"),
        bits: 16,
        status: Status::Error,
        folder: 2,
        last_use: "h\u{e1} 3 dias",
        last_n: 4,
        apps: &[App_ { name: "Spreadsheet", on_host: true, exe: "C:\\SHEET\\SHEET.EXE" }],
        excl: 4_200,
        shared: 0,
        layers: &["runtime/vbrun300"],
        origin: "receita (planilhas.boxfile)",
        dirs: &[],
    },
];

struct Plat {
    id: &'static str,
    name: &'static str,
    os: Os,
    /// The Windows look of the platform (value of "moldura" and "controles").
    visual: Option<&'static str>,
}

static PLATS: [Plat; 4] = [
    Plat { id: "w311", name: "Windows 3.11", os: Os::Windows, visual: Some("311") },
    Plat { id: "w98", name: "Windows 98", os: Os::Windows, visual: Some("9x") },
    Plat { id: "mac", name: "macOS", os: Os::MacOs, visual: None },
    Plat { id: "linux", name: "Linux", os: Os::Linux, visual: None },
];

fn plat_of(id: &str) -> &'static Plat {
    PLATS.iter().find(|p| p.id == id).unwrap_or(&PLATS[0])
}

fn plat_index(id: &str) -> usize {
    PLATS.iter().position(|p| p.id == id).unwrap_or(0)
}

/// Apps of these platforms draw their own controls, fonts and colours (`soMoldura`).
fn frame_only(plat: &str) -> bool {
    plat == "linux" || plat == "mac"
}

fn box_index(id: &str) -> usize {
    BOXES.iter().position(|b| b.id == id).unwrap_or(0)
}

/// What a working folder holds: its boxes, its layers and the sum.
fn folder_parts(f: Option<usize>) -> (Vec<usize>, Kb, Kb) {
    let boxes: Vec<usize> = (0..BOXES.len()).filter(|i| f.is_none_or(|f| BOXES[*i].folder == f)).collect();
    let sum: Kb = boxes.iter().map(|i| BOXES[*i].excl).sum();
    let layers = if f.is_none() || f == Some(STORE) { STORE_SHARED + STORE_UNUSED } else { 0 };
    (boxes, sum, layers)
}

struct Setting {
    k: &'static str,
    ic: Ic,
    name: &'static str,
    hint: &'static str,
    op: &'static [(&'static str, &'static str)],
    /// Does not apply to Linux and macOS apps, which draw their own controls, fonts and colours.
    windows_only: bool,
}

const VISUALS: &[(&str, &str)] = &[("host", "Host"), ("plataforma", "Da plataforma do app"), ("311", "Windows 3.11"), ("9x", "Windows 9x"), ("xp", "Windows XP"), ("7", "Windows 7"), ("10", "Windows 10/11")];

static SETTINGS: [Setting; 6] = [
    Setting { k: "tema", ic: Ic::Theme, name: "Tema", hint: "Claro ou escuro. \"Host\" acompanha o sistema.", op: &[("host", "Host"), ("claro", "Claro"), ("escuro", "Escuro")], windows_only: false },
    Setting { k: "escala", ic: Ic::Scale, name: "Escala", hint: "O tamanho das janelas dos apps em telas de alta densidade.", op: &[("host", "Host"), ("100", "100%"), ("150", "150%"), ("200", "200%")], windows_only: false },
    Setting { k: "moldura", ic: Ic::Win, name: "Moldura das janelas", hint: "Barra de t\u{ed}tulo, bordas e bot\u{f5}es de fechar e minimizar.", op: VISUALS, windows_only: false },
    Setting { k: "controles", ic: Ic::Button, name: "Visual dos controles", hint: "Bot\u{f5}es, listas e barras de rolagem dentro da janela.", op: VISUALS, windows_only: true },
    Setting { k: "fontes", ic: Ic::Font, name: "Fontes", hint: "As do host, suavizadas, ou as fontes de bitmap que o app traz.", op: &[("host", "Host"), ("original", "As originais do app")], windows_only: true },
    Setting { k: "cores", ic: Ic::Palette, name: "Quantidade de cores", hint: "Limitar a 256 ou 16 cores, como numa placa de v\u{ed}deo da \u{e9}poca.", op: &[("host", "Host"), ("256", "256 cores"), ("16", "16 cores")], windows_only: true },
];

fn setting_index(k: &str) -> usize {
    SETTINGS.iter().position(|a| a.k == k).unwrap_or(0)
}

/// The name of an option; with "Da plataforma do app" resolved to the Windows look when the platform is known:
/// `rotuloOp` of the prototype.
fn label(k: &str, v: &str, plat: Option<&str>) -> String {
    if v == "plataforma"
        && let Some(x) = plat.map(plat_of).and_then(|p| p.visual)
    {
        return cat(&["Da plataforma (", &short(k, x, None), ")"]);
    }
    short(k, v, plat)
}

/// `curto`: the same without the "Da plataforma (...)" wrapper.
fn short(k: &str, v: &str, plat: Option<&str>) -> String {
    let v = match (v, plat.map(plat_of).and_then(|p| p.visual)) {
        ("plataforma", Some(x)) => x,
        _ => v,
    };
    String::from(SETTINGS[setting_index(k)].op.iter().find(|x| x.0 == v).map_or(v, |x| x.1))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    General,
    Platform,
    Box,
}

/// The saved settings: (level, id of the platform or box, item, value). Inheriting is the absent key.
type Conf = Vec<(Level, &'static str, &'static str, &'static str)>;

fn conf_get(c: &Conf, level: Level, id: &str, k: &str) -> Option<&'static str> {
    c.iter().find(|e| e.0 == level && e.1 == id && e.2 == k).map(|e| e.3)
}

fn conf_set(c: &mut Conf, level: Level, id: &'static str, k: &'static str, v: &'static str) {
    if v == "herdar" {
        c.retain(|e| !(e.0 == level && e.1 == id && e.2 == k));
    } else if let Some(e) = c.iter_mut().find(|e| e.0 == level && e.1 == id && e.2 == k) {
        e.3 = v;
    } else {
        c.push((level, id, k, v));
    }
}

fn own(c: &Conf, level: Level, id: &str) -> usize {
    c.iter().filter(|e| e.0 == level && e.1 == id).count()
}

/// The level above: the platform of the box, or all the boxes.
fn parent(level: Level, id: &str) -> Option<(Level, &'static str)> {
    match level {
        Level::Box => Some((Level::Platform, BOXES[box_index(id)].plat)),
        Level::Platform => Some((Level::General, "")),
        Level::General => None,
    }
}

/// The platform of a level, if it has one.
fn level_plat(level: Level, id: &str) -> Option<&'static str> {
    match level {
        Level::General => None,
        Level::Platform => Some(plat_of(id).id),
        Level::Box => Some(BOXES[box_index(id)].plat),
    }
}

/// The value that holds at the level and the level it comes from.
fn effective(c: &Conf, level: Level, id: &str, k: &str) -> (&'static str, Level) {
    if let Some(v) = conf_get(c, level, id, k) {
        return (v, level);
    }
    match parent(level, id) {
        Some((l, pid)) => effective(c, l, pid, k),
        None => ("host", Level::General),
    }
}

/// "Herdar (...)": the value the item would inherit from the level above, with "Da plataforma" resolved.
fn inherited_label(c: &Conf, level: Level, id: &str, k: &str) -> String {
    let Some((pl, pid)) = parent(level, id) else { return String::new() };
    let (pv, _) = effective(c, pl, pid, k);
    short(k, pv, level_plat(level, id))
}

/// The `key = "value"` lines of a level, one per own setting.
fn toml_lines(c: &Conf, level: Level, id: &str) -> String {
    let mut lines = String::new();
    for e in c.iter().filter(|e| e.0 == level && e.1 == id) {
        if !lines.is_empty() {
            lines.push('\n');
        }
        lines.push_str(&cat(&[e.2, " = \"", e.3, "\""]));
    }
    lines
}

/// "1 ajuste próprio", "2 ajustes próprios".
fn own_text(n: usize) -> String {
    cat(&[&num(n as u32), if n == 1 { " ajuste pr\u{f3}prio" } else { " ajustes pr\u{f3}prios" }])
}

/// The frame and, when the platform has them, the controls of a level, as short names.
fn frames(c: &Conf, level: Level, id: &str) -> (String, Option<String>) {
    let plat = level_plat(level, id);
    let m = short("moldura", effective(c, level, id, "moldura").0, plat);
    let ct = (!plat.is_some_and(frame_only)).then(|| short("controles", effective(c, level, id, "controles").0, plat));
    (m, ct)
}

/// The file of a level and its TOML (`arquivoDoNivel`, host Windows).
fn level_file(c: &Conf, level: Level, id: &str) -> (String, String) {
    let base = "%APPDATA%\\UniversalBox";
    let mut lines = toml_lines(c, level, id);
    if lines.is_empty() {
        lines.push_str("# nada pr\u{f3}prio: tudo herdado");
    }
    match level {
        Level::General => (cat(&[base, "\\aparencia.toml"]), cat(&["[aparencia]\n", &lines])),
        Level::Platform => (cat(&[base, "\\plataformas\\", id, ".toml"]), cat(&["# s\u{f3} o que muda em rela\u{e7}\u{e3}o a todas as boxes\n[aparencia]\n", &lines])),
        Level::Box => (String::from("no Boxfile da box (se\u{e7}\u{e3}o [aparencia])"), cat(&["[aparencia]\n", &lines])),
    }
}

/// The Boxfile text of a box (the `avancado` page).
fn boxfile(b: &BoxInfo, c: &Conf) -> String {
    let personality = match (b.os, b.plat_name) {
        (Os::Linux, _) => "linux",
        (Os::MacOs, _) => "osx",
        (_, "Windows 98") => "win32",
        _ => "win16",
    };
    let origin = b.origin.split(' ').next().unwrap_or("");
    let mut layers = String::new();
    for l in b.layers {
        layers.push_str(&cat(&["\n[[layer]]\nnome = \"", l, "\""]));
    }
    let apps: Vec<String> = b.apps.iter().map(|a| cat(&["\n[[app]]\nnome = \"", a.name, "\"\nexecutavel = '", a.exe, "'"])).collect();
    let mut look = String::new();
    if own(c, Level::Box, b.id) > 0 {
        look.push_str("\n[aparencia]\n");
        look.push_str(&toml_lines(c, Level::Box, b.id));
    }
    let mut apps_text = String::new();
    for (i, a) in apps.iter().enumerate() {
        if i > 0 {
            apps_text.push('\n');
        }
        apps_text.push_str(a);
    }
    cat(&["formato = 1\n\n[box]\nnome = \"", b.name, "\"\npersonalidade = \"", personality, "\"\norigem = \"", origin, "\"\n", &layers, "\n", &apps_text, "\n", &look])
}

// -------------------------------------------------------------------------------------------------- click regions

type Id = u16;
const WMIN: Id = 1;
const WMAX: Id = 2;
const WCLOSE: Id = 3;
const POPUP: Id = 4;
const SCRIM: Id = 5;
const RAIL_MENU: Id = 6;
const TOP_MENU: Id = 7;
const FOLDER: Id = 8;
const ORDER: Id = 9;
const USAGE_MORE: Id = 10;
const TITLE_MORE: Id = 11;
const CREATE: Id = 12;
const INHERIT_ALL: Id = 13;
const CRUMB: Id = 14;
const NAV_BOX: Id = 15;
const NAV_CFG: Id = 16;
const ADD: Id = 17;
const ALL_ROW: Id = 18;
/// The root entries of Settings: 0 appearance, 1 working folders.
const CFG_ROW: Id = 140;
/// The enabled buttons of a row of buttons (Advanced), one id each.
const BUTTON: Id = 150;
const NAV: Id = 20;
const EXPANDER: Id = 30;
const SECTION: Id = 40;
const SET: Id = 50;
const INHERIT: Id = 60;
/// One entry per platform (Settings, and "Aparência das boxes do ..." of a box).
const PLAT_ROW: Id = 70;
const BOX_ROW: Id = 100;
const BOX_MORE: Id = 120;
const ITEM: Id = 1000;

struct Region {
    id: Id,
    r: Rect,
    clip: Rect,
    layer: u8,
}

#[derive(Clone, Copy, Default)]
struct St {
    hover: bool,
    pressed: bool,
    disabled: bool,
}

/// A place on the screen, for the tests and the shots to find where to click without fixed coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    NavSettings,
    /// The Boxes entry of the rail.
    NavBoxes,
    RailToggle,
    /// The working-folder selector.
    Folder,
    UsageMore,
    TitleMore,
    /// The row of a box (index in the table of boxes).
    BoxRow(usize),
    BoxMore(usize),
    /// The first part of the breadcrumb.
    Crumb,
    /// A section of the box page.
    Section(usize),
    Expander(usize),
    /// The drop-down of a setting (index in the table of settings).
    Select(usize),
    InheritAll,
    /// An entry of Settings.
    CfgRow(usize),
    /// An item of the open menu.
    Item(usize),
    /// A button of a row of buttons.
    Button(usize),
    /// The middle of the content area.
    Content,
}

// -------------------------------------------------------------------------------------------------------- the state

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub {
    Apps,
    Perm,
    Space,
    Layers,
    Look,
    Advanced,
}

impl Sub {
    const ALL: [Sub; 6] = [Sub::Apps, Sub::Perm, Sub::Space, Sub::Layers, Sub::Look, Sub::Advanced];

    fn name(self) -> &'static str {
        match self {
            Sub::Apps => "Apps mapeados",
            Sub::Perm => "Permiss\u{f5}es",
            Sub::Space => "Espa\u{e7}o",
            Sub::Layers => "Layers",
            Sub::Look => "Apar\u{ea}ncia",
            Sub::Advanced => "Avan\u{e7}ado",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cfg {
    General,
    Platform(usize),
    Folders,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Boxes,
    /// A box (index in the table), and its section if one is open.
    Box(usize, Option<Sub>),
    Config(Option<Cfg>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Space,
    Name,
    Use,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    None,
    Folder(Option<usize>),
    Order(Order),
    /// Item (index) and value; "herdar" removes the key.
    Set(usize, &'static str),
}

/// A menu entry: the item of `components::menu` (which carries an opaque `u32`: here the position in `Popup::acts`) and
/// what the app does when it is chosen.
type Entry = (Item, Act);

/// Where a menu opens and how wide it is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Under the owner, at least `min` wide (0: what the items ask for).
    Under(i32),
    /// Under the owner, as wide as it.
    Same,
    /// An overflow menu: under the owner, with the right edges together, at least 300 wide (`.menu`).
    Menu,
}

/// The open menu: the component's menu, who opened it and what each item does (the item's value is an index in `acts`).
struct Popup {
    menu: Menu,
    owner: Id,
    acts: Vec<Act>,
}

pub struct State {
    /// 0: Material 3 reference; 1: Lite; 2: Lite superdense (`lite::STYLES`).
    pub style: usize,
    pub dark: bool,
    pub titlebar: TitleBar,
    pub rail_open: bool,
    pub page: Page,
    /// The working folder shown; `None` is all of them.
    pub folder: Option<usize>,
    pub order: Order,
    conf: Conf,
    pub scroll: i32,
    /// The open expanders, by id: 0 the frames and controls, 1 where it is saved.
    open: [bool; 2],
    popup: Option<Popup>,
    modal: bool,
}

impl State {
    /// The level and the id of the appearance page that is open.
    fn look(&self) -> Option<(Level, &'static str)> {
        match self.page {
            Page::Box(i, Some(Sub::Look)) => Some((Level::Box, BOXES[i].id)),
            Page::Config(Some(Cfg::General)) => Some((Level::General, "")),
            Page::Config(Some(Cfg::Platform(k))) => Some((Level::Platform, PLATS[k].id)),
            _ => None,
        }
    }
}

/// The fonts besides the Lite ones: the tiny initials, the era windows of the preview and the monospaced text.
struct Extra {
    micro: Font,
    sys: Font,
    ms: Font,
    ms_b: Font,
    seg: Font,
    mono: Font,
}

fn extra(host: &mut dyn Host, k: &Tokens) -> Extra {
    Extra {
        micro: host.font("Segoe UI", -(k.small - 3).max(8), true),
        sys: host.font("System", 16, true),
        ms: host.font("MS Sans Serif", 13, false),
        ms_b: host.font("MS Sans Serif", 13, true),
        seg: host.font("Segoe UI", 15, false),
        mono: host.font("Courier New", -k.small, false),
    }
}

/// What the painting measures and the input uses afterwards.
#[derive(Clone, Copy, Default)]
struct Geo {
    content: Rect,
    scroll_max: i32,
    /// The scroll the painting used (the asked one, limited to what exists).
    scroll: i32,
    caption: [i32; 2],
    compact: bool,
}

pub struct ConfigApp {
    pub s: State,
    fonts: Fonts,
    x: Extra,
    host_colors: [u32; 21],
    regions: Vec<Region>,
    hover: Option<Id>,
    down: Option<Id>,
    geo: Geo,
    /// With this on, a full paint keeps the texts it drew, for `shows` (the tests).
    pub logging: bool,
    texts: Vec<String>,
    /// What paints the drop-downs and the menus (`theme_choice`), the choice it came from and the (style, dark) it was
    /// made for.
    theme: Box<dyn PartPainter>,
    choice: ThemeChoice,
    theme_key: (usize, bool),
}

// ------------------------------------------------------------------------------------------------------ painting

/// A painting: the canvas, the style, the colours and the state, plus the regions noted along the way.
struct P<'a, 'b> {
    cv: &'a mut Canvas<'b>,
    k: &'static Tokens,
    c: Scheme,
    f: &'a Fonts,
    x: &'a Extra,
    theme: &'a dyn PartPainter,
    s: &'a State,
    regions: &'a mut Vec<Region>,
    hover: Option<Id>,
    down: Option<Id>,
    layer: u8,
    clip: Rect,
    w: i32,
    h: i32,
    lay: &'a Layout,
    rail_bg: u32,
    m3: bool,
    /// Only measuring: nothing is drawn or noted.
    measuring: bool,
    geo: Geo,
    host_colors: [u32; 21],
    card: Card,
    texts: Option<&'a mut Vec<String>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    Filled,
    /// A plain button: the surface, the text colour and a thin outline (`.btn`).
    Neutral,
}

/// The metrics of the filled cards, computed once per painting from the tokens of the style and the colours of the
/// scheme (the prototype: `--cartao`, `--cartao-hover`, `--divisor`, `.wcard`, `.wsub`).
#[derive(Clone, Copy)]
struct Card {
    /// The text colour at 5 % over the page; the hover is 9 % more over it; the divider 11 %.
    fill: u32,
    hover: u32,
    divider: u32,
    /// The text colour at 6 % over the page (`--sel`): the track of a bar, a hovered list item, a code block.
    tint: u32,
    /// Where the text of a row starts, from the card's left edge: padding + icon + gap.
    inset: i32,
    pad: i32,
    pad_v: i32,
    row_min: i32,
    corner: i32,
    /// The gap between the parts of a row (`.wcard gap: 16px`): the padding of the style.
    gutter: i32,
    /// The drop-down of a row: `.sel` is 210-260 wide in the prototype; the numbers are scaled by `pad / 16` for the
    /// denser styles, and the 150 floor (narrow windows) and the 38 % of the row are our choice this round.
    sel_min: i32,
    sel_max: i32,
    /// The mark of a changed value (`.aqui::before`: 14 px from the top and the bottom with a padding of 16).
    accent_inset: i32,
    /// The line heights of a row: title and description, from the tokens of the style.
    title_lh: i32,
    desc_lh: i32,
    /// The box of the lead of a row (`.wcard > svg.ic` is 20 and the small avatar 24: icon + 4).
    lead_box: i32,
    /// The rows of the box list (`.ibox`: padding 8, avatar 52, gap 14, a 40 wide menu button, 13 px meta icons) from the
    /// tokens: Lite gives exactly those numbers.
    item_pad: i32,
    item_av: i32,
    item_gap: i32,
    item_more: i32,
    meta_icon: i32,
    /// Least width of the text of a row (our choice this round, for narrow windows), the gap before the secondary text
    /// of a title (8, our choice), and a permission tag (`.tag`: padding 1 6, radius 4).
    min_text: i32,
    aside_gap: i32,
    tag_pad: i32,
    tag_r: i32,
    /// The accent mark: `.aqui::before` is 3 wide with radius 2.
    accent_w: i32,
    accent_r: i32,
    /// The meta line of a box (`.ibox .meta`: 5 px between icon and text, 4 px between lines) and the legend of the
    /// usage bar (`.leg`: 4 px and 14 px between items, an 8 px dot and 5 px after it).
    meta_gap: i32,
    line_gap: i32,
    leg_gx: i32,
    leg_gy: i32,
    leg_dot: i32,
    leg_dot_gap: i32,
    /// The room of a breadcrumb separator: the arrow and its gaps (our choice this round).
    crumb_w: i32,
}

impl Card {
    /// The width of the drop-down of a row in a card of width `w`.
    fn sel_w(&self, w: i32) -> i32 {
        (w * 38 / 100).clamp(self.sel_min, self.sel_max)
    }
}

fn card_metrics(k: &Tokens, c: &Scheme) -> Card {
    let (page, text) = (c.surface_container, c.on_surface);
    let fill = mix(page, text, 5);
    Card {
        fill,
        hover: mix(fill, text, 9),
        divider: mix(fill, text, 11),
        tint: mix(page, text, 6),
        inset: k.pad + k.icon + k.gap,
        pad: k.pad,
        pad_v: k.pad * 5 / 8,
        row_min: k.btn + 2 * k.pad + 2,
        corner: k.r.card,
        gutter: k.pad,
        sel_min: 150 * k.pad / 16,
        sel_max: 260 * k.pad / 16,
        accent_inset: k.pad - 2,
        title_lh: k.ui + 7,
        desc_lh: k.small + 5,
        lead_box: k.icon + 4,
        item_pad: k.pad / 2,
        item_av: k.av + 16,
        item_gap: k.gap + 2,
        item_more: k.btn + 8,
        meta_icon: k.sicon - 3,
        min_text: 60,
        aside_gap: 8,
        tag_pad: 12,
        tag_r: 4,
        accent_w: 3,
        accent_r: 2,
        meta_gap: 5,
        line_gap: 4,
        leg_gx: 14,
        leg_gy: 4,
        leg_dot: 8,
        leg_dot_gap: 5,
        crumb_w: 22,
    }
}

/// The 16 default colours of Windows, in 0x00RRGGBB: prior knowledge, declared as such in the README (no claim about
/// video hardware).
const VGA16: [u32; 16] = [
    0x000000, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xC0C0C0, 0x808080, 0xFF0000, 0x00FF00, 0xFFFF00, 0x0000FF, 0xFF00FF, 0x00FFFF, 0xFFFFFF,
];

/// The system colours (COLORREF, indexes COLOR_0..20) of the dark sample window, taken from the dark Lite scheme
/// (`lite_colors`). Our choice this round: scrollbar, borders and the 3D face take the surface steps, text the
/// text colours, and the highlight (13, 14) the primary container, since the primary of the dark scheme is too pale
/// for white text; the desktop (1) is the darkest surface.
fn dark_colors(c: &Scheme) -> [u32; 21] {
    [
        c.surface_highest, c.surface_container, c.surface, c.surface, c.surface, c.surface_low, c.outline_variant, c.on_surface, c.on_surface, c.on_surface, c.surface_highest, c.surface_highest,
        c.surface_high, c.primary_container, c.on_primary_container, c.surface_high, c.outline_variant, c.outline, c.on_surface, c.on_surface_variant, c.outline,
    ]
}

/// What stands at the start of a row.
#[derive(Clone, Copy)]
enum Lead {
    Icon(Ic),
    Os(Os),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Chev {
    None,
    Right,
    Down,
    Up,
}

/// What a row has at its right.
#[derive(Clone, Copy)]
enum Right<'a> {
    None,
    /// A short value in the secondary colour.
    Value(&'a str),
    /// A disabled button.
    Button(&'a str),
    /// A disabled drop-down.
    Select(&'a str),
}

/// The tag of a permission: blocked by the system or by the UniversalBox (`.tag.sis`, `.tag.nosso`).
#[derive(Clone, Copy)]
enum TagKind {
    System,
    Ours,
}

/// The colours of a tag (background, text), light and dark.
fn tag_colors(kind: TagKind, dark: bool) -> (u32, u32) {
    let (bg, fg) = match (kind, dark) {
        (TagKind::System, false) => (0xd8f5dd, 0x106b21),
        (TagKind::System, true) => (0x1f4a2a, 0x9be3ab),
        (TagKind::Ours, false) => (0xfff1c9, 0x7a5600),
        (TagKind::Ours, true) => (0x4a3c10, 0xf3d77a),
    };
    (rgb(bg), rgb(fg))
}

struct RowSpec<'a> {
    id: Option<Id>,
    lead: Lead,
    title: &'a str,
    /// Secondary text after the title.
    aside: &'a str,
    desc: &'a str,
    /// A tag in place of the description: text, background and text colours.
    tag: Option<(&'a str, u32, u32)>,
    right: Right<'a>,
    chev: Chev,
}

impl<'a> RowSpec<'a> {
    fn new(lead: Lead, title: &'a str, desc: &'a str) -> RowSpec<'a> {
        RowSpec { id: None, lead, title, aside: "", desc, tag: None, right: Right::None, chev: Chev::None }
    }
}

/// The place of a row in its card: the first and the last have the corners of the card.
#[derive(Clone, Copy)]
struct Pos {
    first: bool,
    last: bool,
}


/// What the components call before they draw a text: it is kept for `shows` (the tests), as `P::note` does, when the
/// painting keeps texts, is not only measuring, and the text is on a part of the canvas that is being painted.
fn noter<'t>(measuring: bool, texts: &'t mut Option<&mut Vec<String>>, clip: Rect, origin: [i32; 2]) -> impl FnMut(&Font, i32, i32, i32, &str) + 't {
    move |font: &Font, x: i32, cy: i32, w: i32, text: &str| {
        if measuring {
            return;
        }
        let Some(texts) = texts.as_mut() else { return };
        let r = [x + origin[0], cy - font.height / 2 + origin[1], x + w + origin[0], cy + font.height / 2 + 1 + origin[1]];
        if r[0].max(clip[0]) < r[2].min(clip[2]) && r[1].max(clip[1]) < r[3].min(clip[3]) {
            texts.push(String::from(text));
        }
    }
}

impl P<'_, '_> {
    // ---------- drawing ----------
    fn hit(&mut self, id: Id, x: i32, y: i32, w: i32, h: i32) -> St {
        if self.measuring {
            return St::default();
        }
        self.regions.push(Region { id, r: [x, y, x + w, y + h], clip: self.clip, layer: self.layer });
        let hover = self.hover == Some(id);
        St { hover, pressed: hover && self.down == Some(id), disabled: false }
    }

    /// Measures what `f` would draw (the height it returns), without drawing or noting anything.
    fn measure(&mut self, f: impl FnOnce(&mut Self) -> i32) -> i32 {
        let saved = (self.cv.clip, self.measuring);
        (self.cv.clip, self.measuring) = ([0; 4], true);
        let h = f(self);
        (self.cv.clip, self.measuring) = saved;
        h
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
        paint::fill(self.cv, x, y, w, h, color);
    }

    /// A rounded rectangle; `r` is [top-left, top-right, bottom-right, bottom-left] (as in `lite.rs`).
    fn rr4(&mut self, x: i32, y: i32, w: i32, h: i32, r: [i32; 4], color: u32) {
        paint::rr4(self.cv, x, y, w, h, r, color);
    }

    fn rr(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        paint::rr(self.cv, x, y, w, h, r, color);
    }

    /// With an outline: the whole shape in the outline colour and, inside, the fill.
    #[allow(clippy::too_many_arguments)]
    fn rrs(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, fill: u32, stroke: Option<u32>, sw: i32) {
        paint::rrs(self.cv, x, y, w, h, r, fill, stroke, sw);
    }

    /// Darkens what is already drawn in the shape (`alpha` of 256): shadow and scrim.
    fn shade(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, alpha: u32) {
        paint::shade(self.cv, x, y, w, h, r, alpha);
    }

    /// The shadow of the Material 3 reference (the Lite has none: it uses an outline).
    fn shadow(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, level: i32) {
        paint::shadow(self.cv, self.k.shadow, x, y, w, h, r, level);
    }


    fn note(&mut self, x: i32, cy: i32, w: i32, text: &str, font: &Font) {
        if self.measuring || self.texts.is_none() {
            return;
        }
        let r = [x, cy - font.height / 2, x + w, cy + font.height / 2 + 1];
        if self.cv.visible(r)
            && let Some(texts) = self.texts.as_mut()
        {
            texts.push(String::from(text));
        }
    }

    /// Text centred vertically on `cy`; `align` `LEFT` starts at `x`, `CENTER` is centred on `x`, `RIGHT` ends at `x`.
    fn t(&mut self, font: &Font, x: i32, cy: i32, text: &str, color: u32, align: u8) -> i32 {
        let w = font.width(text);
        let at = match align {
            LEFT => x,
            CENTER => x - w / 2,
            _ => x - w,
        };
        self.note(at, cy, w, text, font);
        paint::text(self.cv, font, x, cy, text, color, align)
    }

    fn tf(&mut self, font: &Font, x: i32, cy: i32, width: i32, text: &str, color: u32) {
        self.note(x, cy, width, text, font);
        paint::text_fit(self.cv, font, x, cy, width, text, color);
    }

    /// An icon of `size` pixels centred in the box.
    #[allow(clippy::too_many_arguments)]
    fn icon(&mut self, ic: Ic, x: i32, y: i32, w: i32, h: i32, color: u32, size: i32) {
        paint::icon(self.cv, ic, x, y, w, h, color, size);
    }

    /// The lead of a row or of a rail item, centred in the box.
    #[allow(clippy::too_many_arguments)]
    fn lead(&mut self, lead: Lead, x: i32, y: i32, w: i32, h: i32, color: u32, size: i32) {
        match lead {
            Lead::Icon(ic) => self.icon(ic, x, y, w, h, color, size),
            Lead::Os(os) => {
                let (ox, oy) = (x + (w - size) / 2, y + (h - size) / 2);
                os_icon::draw(self.cv, &self.x.micro, os, None, None, [ox, oy, ox + size, oy + size], true);
            }
        }
    }

    /// The avatar of a box or platform (`os_icon.rs`) with its badges, `size` pixels at (`x`, `y`).
    #[allow(clippy::too_many_arguments)]
    fn avatar(&mut self, os: Os, bits: Option<u8>, version: Option<&str>, x: i32, y: i32, size: i32, small: bool) {
        os_icon::draw(self.cv, &self.x.micro, os, bits, version, [x, y, x + size, y + size], small);
    }

    /// The UniversalBox icon: a cube in three faces (the drawing of the iced prototype, ours).
    fn logo(&mut self, x: i32, y: i32, size: i32) {
        let p = |px: i32, py: i32| [(x * 32 + px * size) / 2, (y * 32 + py * size) / 2];
        let faces: [([[i32; 2]; 4], u32); 3] = [
            ([p(16, 3), p(28, 9), p(16, 16), p(4, 9)], rgb(0x8b84ff)),
            ([p(4, 9), p(16, 16), p(16, 29), p(4, 22)], rgb(0x4f46e5)),
            ([p(28, 9), p(16, 16), p(16, 29), p(28, 22)], rgb(0x312e81)),
        ];
        for (pts, color) in faces {
            self.cv.polygon16(&pts, color);
        }
    }

    // ================ components: to be moved ================
    // Everything between this marker and the one at the end of the block takes rectangles, `St`, labels and tokens,
    // never the state of the screen, the data of a box or a table. Destination packages (`docs\packages.md` section 3):
    // grouped card, divider, row and expander head -> `uui-surfaces`; breadcrumb -> `uui-navigation`; button, ghost
    // button -> `uui-actions`; drop-down -> `uui-inputs`; overflow menu and popup -> `uui-overlays`; the segmented
    // usage bar with its legend -> `uui-controls`, a new component outside the table of that section.
    // Debt: `list_row` knows `Lead::Os`, so it depends on `os_icon`; a lead drawn by the caller would remove that.

    fn button_w(&self, label: &str) -> i32 {
        self.f.ui_b.width(label) + 2 * self.k.bpad
    }

    /// A button in the rectangle (the plain one is `.btn`, the filled one `.btn.pri`).
    fn button_at(&mut self, id: Id, r: Rect, label: &str, v: Variant, disabled: bool) {
        let (k, c, f) = (self.k, self.c, self.f);
        let (x, y, w, h) = (r[0], r[1], r[2] - r[0], r[3] - r[1]);
        let mut st = if disabled { St::default() } else { self.hit(id, x, y, w, h) };
        st.disabled = disabled;
        let under = c.surface_container;
        let (mut bg, mut fg, mut stroke) = (c.surface, c.on_surface, Some(c.outline_variant));
        if v == Variant::Filled {
            (bg, fg, stroke) = (c.primary, c.on_primary, None);
        }
        if st.disabled {
            fg = mix(under, fg, 45);
            bg = mix(under, bg, 45);
            stroke = stroke.map(|_| mix(under, c.outline_variant, 45));
        }
        if st.pressed {
            bg = mix(bg, fg, 16);
        } else if st.hover {
            bg = mix(bg, fg, 8);
        }
        self.rrs(x, y, w, h, k.r.btn, bg, stroke, 1);
        self.t(&f.ui_b, x + w / 2, y + h / 2, label, fg, CENTER);
    }

    /// A button at (`x`, `y`) as wide as its label asks. Returns the width.
    fn button(&mut self, id: Id, x: i32, y: i32, label: &str, v: Variant, disabled: bool) -> i32 {
        let w = self.button_w(label);
        self.button_at(id, [x, y, x + w, y + self.k.btn], label, v, disabled);
        w
    }

    /// The "···" button without a border (`.btn-ic`): hover shows a tint.
    fn ghost_more(&mut self, id: Id, r: Rect) {
        let (k, c, f, cd) = (self.k, self.c, self.f, self.card);
        let st = self.hit(id, r[0], r[1], r[2] - r[0], r[3] - r[1]);
        if st.hover {
            self.rr(r[0], r[1], r[2] - r[0], r[3] - r[1], k.r.field, if st.pressed { mix(cd.tint, c.on_surface, 8) } else { cd.tint });
        }
        self.t(&f.ui_b, (r[0] + r[2]) / 2, (r[1] + r[3]) / 2, DOTS, c.on_surface_variant, CENTER);
    }

    /// A link: text in the accent colour, underlined on hover. Returns the width.
    fn link(&mut self, id: Id, x: i32, cy: i32, label: &str, font: &Font) -> i32 {
        let c = self.c;
        let w = font.width(label);
        let st = self.hit(id, x - 2, cy - font.height / 2 - 2, w + 4, font.height + 4);
        let color = if st.pressed { mix(c.primary, c.on_surface, 30) } else { c.primary };
        self.t(font, x, cy, label, color, LEFT);
        if st.hover {
            self.fill(x, cy + font.height / 2 - 1, w, 1, color);
        }
        w
    }

    /// A closed drop-down: the value and the arrow, drawn by the theme (`components::select`). Open, the theme shows it
    /// focused.
    #[allow(clippy::too_many_arguments)]
    fn select(&mut self, id: Id, x: i32, y: i32, w: i32, h: i32, value: &str, open: bool, disabled: bool) {
        let st = if disabled { St { disabled: true, ..St::default() } } else { self.hit(id, x, y, w, h) };
        let state = select::state(st.hover, st.pressed, st.disabled, open);
        let mut note = noter(self.measuring, &mut self.texts, self.cv.clip, self.cv.origin);
        select::field(self.cv, self.theme, [x, y, x + w, y + h], value, &self.f.ui1, state, Some(self.c.surface), &mut note);
    }

    /// The width of `drop_text` for a text.
    fn drop_text_w(&self, font: &Font, text: &str) -> i32 {
        select::borderless_width(self.theme, font, text)
    }

    /// A borderless drop-down (`.vol select`, `.ordem`): the text and the arrow, a band on hover or when open (the
    /// theme's). At most `max_w` wide. Returns the width.
    #[allow(clippy::too_many_arguments)]
    fn drop_text(&mut self, id: Id, x: i32, y: i32, h: i32, max_w: i32, text: &str, font: &Font, open: bool) -> i32 {
        let w = self.drop_text_w(font, text).min(max_w);
        let band = select::borderless_band(x, y, w, h);
        let st = self.hit(id, band[0], band[1], band[2] - band[0], band[3] - band[1]);
        let state = select::state(st.hover, st.pressed, false, open);
        let mut note = noter(self.measuring, &mut self.texts, self.cv.clip, self.cv.origin);
        select::borderless(self.cv, self.theme, x, y, w, h, text, font, state, self.c.on_surface, Some(self.c.surface_container), &mut note);
        w
    }

    /// The filled card behind a group of rows (`.wlista`): no border.
    fn card_fill(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let cd = self.card;
        self.rr(x, y, w, h, cd.corner, cd.fill);
    }

    /// A divider inset like the text of the rows (`.wlista > * + *::after`).
    fn divider(&mut self, x: i32, y: i32, w: i32) {
        let cd = self.card;
        self.fill(x + cd.inset, y, w - cd.inset - cd.pad, 1, cd.divider);
    }

    /// The frame of a row of a grouped card: hover (with the corners of the card on the first and the last row), the
    /// divider above (but on the first row) and, with `accent`, the mark at the left edge (`.aqui::before`).
    #[allow(clippy::too_many_arguments)]
    fn row_frame(&mut self, id: Option<Id>, x: i32, y: i32, w: i32, h: i32, pos: Pos, accent: bool) -> St {
        let (c, cd) = (self.c, self.card);
        let st = match id {
            Some(id) => self.hit(id, x, y, w, h),
            None => St::default(),
        };
        if st.hover {
            let (top, bottom) = (if pos.first { cd.corner } else { 0 }, if pos.last { cd.corner } else { 0 });
            self.rr4(x, y, w, h, [top, top, bottom, bottom], if st.pressed { mix(cd.hover, c.on_surface, 5) } else { cd.hover });
        }
        if !pos.first {
            self.divider(x, y, w);
        }
        if accent {
            let m = cd.accent_inset;
            self.rr(x, y + m, cd.accent_w, h - 2 * m, cd.accent_r, c.primary);
        }
        st
    }

    /// A row of a grouped card: lead, title, description (or tag), a value, button or drop-down at the right and a
    /// chevron. Returns the height.
    fn list_row(&mut self, x: i32, y: i32, w: i32, pos: Pos, r: &RowSpec) -> i32 {
        let (k, c, f, cd) = (self.k, self.c, self.f, self.card);
        let tx = x + cd.inset;
        let chev_w = if r.chev == Chev::None { 0 } else { k.sicon + cd.gutter };
        let sel_w = cd.sel_w(w);
        let right_w = match r.right {
            Right::None => 0,
            Right::Value(t) => f.ui.width(t),
            Right::Button(t) => self.button_w(t),
            Right::Select(_) => sel_w,
        };
        let right_gap = if right_w > 0 { cd.gutter } else { 0 };
        let text_w = (w - cd.inset - cd.pad - right_w - right_gap - chev_w).max(cd.min_text);
        let (tl, dl) = (cd.title_lh, cd.desc_lh);
        let desc = f.small.wrap(r.desc, text_w);
        let tag_h = k.small + 6;
        let body = tl + if r.tag.is_some() { tag_h + 2 } else if desc.is_empty() { 0 } else { desc.len() as i32 * dl + 2 };
        let h = (body + 2 * cd.pad_v).max(cd.row_min);
        if self.measuring {
            return h;
        }
        self.row_frame(r.id, x, y, w, h, pos, false);
        let cy = y + h / 2;
        let size = if matches!(r.lead, Lead::Os(_)) { cd.lead_box } else { k.icon };
        self.lead(r.lead, x + cd.pad, cy - cd.lead_box / 2, cd.lead_box, cd.lead_box, c.on_surface, size);
        let mut ty = cy - body / 2;
        let tw = self.t(&f.ui1, tx, ty + tl / 2, r.title, c.on_surface, LEFT);
        if !r.aside.is_empty() {
            self.tf(&f.small, tx + tw + cd.aside_gap, ty + tl / 2, text_w - tw - cd.aside_gap, r.aside, c.on_surface_variant);
        }
        ty += tl + 2;
        if let Some((text, bg, fg)) = r.tag {
            let tw = f.tiny.width(text) + cd.tag_pad;
            self.rr(tx, ty, tw, tag_h - 2, cd.tag_r, bg);
            self.t(&f.tiny, tx + tw / 2, ty + (tag_h - 2) / 2, text, fg, CENTER);
        } else {
            for (n, line) in desc.iter().enumerate() {
                self.t(&f.small, tx, ty + n as i32 * dl + dl / 2, line, c.on_surface_variant, LEFT);
            }
        }
        let rx = x + w - cd.pad - chev_w;
        match r.right {
            Right::None => {}
            Right::Value(t) => {
                self.t(&f.ui, rx, cy, t, c.on_surface_variant, RIGHT);
            }
            Right::Button(t) => {
                self.button(0, rx - right_w, cy - k.btn / 2, t, Variant::Neutral, true);
            }
            Right::Select(t) => self.select(0, rx - right_w, cy - k.btn / 2, right_w, k.btn, t, false, true),
        }
        let ic = match r.chev {
            Chev::None => None,
            Chev::Right => Some(Ic::Right),
            Chev::Down => Some(Ic::Chevron),
            Chev::Up => Some(Ic::Up),
        };
        if let Some(ic) = ic {
            self.icon(ic, x + w - cd.pad - k.sicon, cy - k.sicon / 2, k.sicon, k.sicon, c.on_surface_variant, k.sicon);
        }
        h
    }

    /// The expander head (`.wexp > .wcard`): icon, name, description, the summary when closed, and the chevron.
    #[allow(clippy::too_many_arguments)]
    fn expander_head(&mut self, id: Id, open: bool, ic: Ic, title: &str, desc: &str, summary: &str, x: i32, y: i32, w: i32, pos: Pos) -> i32 {
        let mut spec = RowSpec::new(Lead::Icon(ic), title, desc);
        spec.id = Some(id);
        spec.chev = if open { Chev::Up } else { Chev::Down };
        if !open && !summary.is_empty() {
            spec.right = Right::Value(summary);
        }
        self.list_row(x, y, w, pos, &spec)
    }

    /// A group of `n` rows on one filled card. `row` draws the row `i` at `y` and returns its height; it is first
    /// called to measure.
    fn group(&mut self, x: i32, y: i32, w: i32, n: usize, mut row: impl FnMut(&mut Self, usize, i32, Pos) -> i32) -> i32 {
        let pos = |i: usize| Pos { first: i == 0, last: i + 1 == n };
        let mut hs: Vec<i32> = Vec::new();
        for i in 0..n {
            hs.push(self.measure(|p| row(p, i, 0, pos(i))));
        }
        let total: i32 = hs.iter().sum();
        // cut by the scroll area (`self.clip`), not by what is being repainted (`cv.clip`): in a partial repaint the
        // click regions of the whole screen are noted again
        let r = cut([x, y, x + w, y + total], self.clip);
        if r[0] < r[2] && r[1] < r[3] {
            self.card_fill(x, y, w, total);
            let mut ry = y;
            for (i, h) in hs.iter().enumerate() {
                row(self, i, ry, pos(i));
                ry += h;
            }
        }
        total
    }

    /// The breadcrumb: the parts that have an id are links, the last one is the page. Returns the width.
    fn breadcrumb(&mut self, x: i32, cy: i32, crumbs: &[(&str, Option<Id>)], font: &Font) -> i32 {
        let (c, cd) = (self.c, self.card);
        let mut cx = x;
        for (i, (text, id)) in crumbs.iter().enumerate() {
            if i > 0 {
                let side = self.k.sicon;
                self.icon(Ic::Right, cx, cy - side / 2, cd.crumb_w, side, c.on_surface_variant, side);
                cx += cd.crumb_w;
            }
            let w = font.width(text);
            match id {
                Some(id) => {
                    let st = self.hit(*id, cx - 2, cy - font.height / 2 - 2, w + 4, font.height + 4);
                    self.t(font, cx, cy, text, if st.hover { c.on_surface } else { c.on_surface_variant }, LEFT);
                }
                None => {
                    self.t(font, cx, cy, text, c.on_surface, LEFT);
                }
            }
            cx += w;
        }
        cx - x
    }

    /// The segmented usage bar (`.barra-uso`): `spans` are (colour, width in pixels), already computed by the caller;
    /// a colour of `None` is the free space (the track shows).
    fn usage_bar(&mut self, x: i32, y: i32, w: i32, h: i32, spans: &[(Option<u32>, i32)]) {
        let cd = self.card;
        let r = h / 2;
        let mut at = 0;
        let mut painted: Vec<(i32, i32, u32)> = Vec::new();
        for (color, len) in spans {
            if let Some(color) = color {
                painted.push((at, at + len, *color));
            }
            at += len;
        }
        for i in 0..h {
            let ins = if i < r { inset(r, i) } else { inset(r, h - 1 - i) };
            let (lo, hi) = (ins, w - ins);
            self.fill(x + lo, y + i, hi - lo, 1, cd.tint);
            for (a, b, color) in &painted {
                let (a, b) = ((*a).max(lo), (*b).min(hi));
                if a < b {
                    self.fill(x + a, y + i, b - a, 1, *color);
                }
            }
        }
    }

    /// The legend of the usage bar (`.leg`): a dot, the name in bold and the value; wraps. `entries` are (colour, name,
    /// value); a colour of `None` is the free space, a ring. Returns the height.
    fn legend(&mut self, x: i32, y: i32, w: i32, entries: &[(Option<u32>, String, String)]) -> i32 {
        let (k, c, f, cd) = (self.k, self.c, self.f, self.card);
        let (gx, gy, row) = (cd.leg_gx, cd.leg_gy, k.small + 5);
        let (mut cx, mut cy) = (x, y);
        for (color, name, value) in entries {
            let w_item = cd.leg_dot + cd.leg_dot_gap + f.tiny_b.width(name) + 4 + f.tiny.width(value);
            if cx > x && cx + w_item > x + w {
                (cx, cy) = (x, cy + row + gy);
            }
            let mid = cy + row / 2;
            match color {
                Some(col) => self.rr(cx, mid - cd.leg_dot / 2, cd.leg_dot, cd.leg_dot, FULL, *col),
                None => {
                    self.rr(cx, mid - cd.leg_dot / 2, cd.leg_dot, cd.leg_dot, FULL, c.outline_variant);
                    self.rr(cx + 1, mid - cd.leg_dot / 2 + 1, cd.leg_dot - 2, cd.leg_dot - 2, FULL, cd.tint);
                }
            }
            let nw = self.t(&f.tiny_b, cx + cd.leg_dot + cd.leg_dot_gap, mid, name, c.on_surface, LEFT);
            self.t(&f.tiny, cx + cd.leg_dot + cd.leg_dot_gap + nw + 4, mid, value, c.on_surface_variant, LEFT);
            cx += w_item + gx;
        }
        cy + row - y
    }

    /// The popup of a drop-down or an overflow menu: the component places and draws it, the theme paints its parts; the
    /// regions are noted here (the component returns the rectangles).
    fn draw_popup(&mut self, p: &Popup) {
        let f = self.f;
        self.layer = 1;
        let fonts = menu::Fonts { label: &f.ui1, small: &f.small };
        let geo = p.menu.geometry(self.theme, fonts, (self.w, self.h));
        let r = geo.rect;
        self.hit(POPUP, r[0], r[1], r[2] - r[0], r[3] - r[1]);
        let mut pointer = Vec::new();
        for (i, it) in p.menu.items.iter().enumerate() {
            let ir = geo.items[i];
            pointer.push(if it.selectable() {
                let st = self.hit(ITEM + i as Id, ir[0], ir[1], ir[2] - ir[0], ir[3] - ir[1]);
                (st.hover, st.pressed)
            } else {
                (false, false)
            });
        }
        let mut note = noter(self.measuring, &mut self.texts, self.cv.clip, self.cv.origin);
        p.menu.draw(self.cv, self.theme, fonts, &geo, &|i| pointer[i], &mut note);
        self.layer = 0;
    }
    // ================ end of the components block ================

    // ---------- the window ----------
    fn chrome(&mut self) {
        let (c, f, lay) = (self.c, self.f, self.lay);
        for &(kind, y, h) in &lay.chrome {
            if kind == Chrome::Title {
                self.logo(9, y + (h - 18) / 2, 18);
                self.tf(&f.small_b, 34, y + h / 2, lay.cap_x - 34 - 8, "UniversalBox", c.on_surface);
            }
        }
    }

    /// The window buttons, in the first strip: up to 48 high, against the top (scaffold T1, A9).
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

    /// The start of an appbar: the toggle of the closed rail (R1). Returns where the rest goes: start x, y, end x and
    /// the height.
    fn bar_start(&mut self, b: &Bar) -> (i32, i32, i32, i32) {
        let (k, c) = (self.k, self.c);
        let (y, bh) = (b.rect[1], b.rect[3] - b.rect[1]);
        let mut x = b.rect[0] + b.pad[0];
        if b.toggle {
            let bx = x - (k.btn - k.icon) / 2;
            self.icon_button(TOP_MENU, bx, y + (bh - k.btn) / 2, Ic::Menu, c.surface_container);
            x = bx + k.btn + 8;
        }
        (x, y, b.rect[2] - b.pad[1], bh)
    }

    fn icon_button(&mut self, id: Id, x: i32, y: i32, ic: Ic, under: u32) {
        let (k, c) = (self.k, self.c);
        let h = k.btn;
        let st = self.hit(id, x, y, h, h);
        if st.hover {
            self.rr(x, y, h, h, k.r.ibtn, mix(under, c.on_surface, if st.pressed { 16 } else { 8 }));
        }
        icons::draw(self.cv, ic, (2 * x + h) * 8, (2 * y + h) * 8, k.icon.min(h - 8), c.on_surface, false);
    }

    /// A destination of the rail (copied from `lite.rs`, with disabled ones). Returns how much it takes vertically.
    #[allow(clippy::too_many_arguments)]
    fn rail_item(&mut self, id: Id, label: &str, lead: Lead, on: bool, disabled: bool, iy: i32, w: i32, open: bool) -> i32 {
        let (k, c, f, m3) = (self.k, self.c, self.f, self.m3);
        let (bg, mg) = (self.rail_bg, if !open { 0 } else if m3 { 12 } else { 8 });
        let fg = if on { c.on_secondary_container } else if disabled { mix(bg, c.on_surface_variant, 60) } else { c.on_surface_variant };
        let fill = |st: St| if on { mix(c.secondary_container, c.on_secondary_container, if st.hover { 8 } else { 0 }) } else { mix(bg, c.on_surface, if st.pressed { 14 } else { 8 }) };
        if open {
            let ih = k.nav_open;
            let st = if disabled { St::default() } else { self.hit(id, mg, iy, w - mg * 2, ih) };
            if on || st.hover {
                self.rr(mg, iy, w - mg * 2, ih, k.r.rail_open, fill(st));
            }
            self.lead(lead, mg + 16, iy, k.icon, ih, fg, k.icon);
            self.tf(if on { &f.ui_b } else { &f.ui }, mg + 16 + k.icon + 12, iy + ih / 2, w - mg * 2 - 16 - k.icon - 12 - 8, label, fg);
            return ih + if m3 { 0 } else { 2 };
        }
        if m3 {
            let st = if disabled { St::default() } else { self.hit(id, 12, iy, 56, 56) };
            if on || st.hover {
                self.rr(12, iy, 56, 32, FULL, fill(st));
            }
            self.lead(lead, 12, iy, 56, 32, fg, 24);
            let font = if on { &f.small_b } else { &f.small };
            let color = if on { c.on_surface } else { fg };
            if font.width(label) <= w - 4 {
                self.t(font, w / 2, iy + 44, label, color, CENTER);
            } else {
                self.tf(font, 2, iy + 44, w - 4, label, color);
            }
            return 60;
        }
        let (iw, ih) = (w - 12, k.rail * 68 / 100);
        let st = if disabled { St::default() } else { self.hit(id, 6, iy, iw, ih) };
        if on || st.hover {
            self.rr(6, iy, iw, ih, k.r.rail_item, fill(st));
        }
        self.lead(lead, 0, iy + ih * 36 / 100 - k.icon / 2, w, k.icon, fg, k.icon);
        let font = if on { &f.tiny_b } else { &f.tiny };
        if font.width(label) <= w - 4 {
            self.t(font, w / 2, iy + ih * 76 / 100, label, fg, CENTER);
        } else {
            self.tf(font, 2, iy + ih * 76 / 100, w - 4, label, fg);
        }
        ih + 4
    }

    /// The rail: normal, expanded or, on a small screen, a modal over the screen. Starts at the first appbar row and has
    /// the colour of the window background; only the modal has a background of its own.
    fn rail(&mut self, y: i32, h: i32, modal: bool) {
        let (k, c, f, m3) = (self.k, self.c, self.f, self.m3);
        let open = self.s.rail_open || modal;
        let (w, bg) = (if open { k.rail_open } else { k.rail }, if modal { c.surface_low } else { c.surface_container });
        let mg = if !open { 0 } else if m3 { 12 } else { 8 };
        self.rail_bg = bg;
        if modal {
            self.shadow(0, y, w, h, 0, 3);
            self.fill(0, y, w, h, bg);
            if !m3 {
                self.fill(w, y, 1, h, c.outline);
            }
        }
        let saved = self.clip_begin([0, y, w + 1, y + h]);
        let r0 = self.lay.first_row().max(k.btn + 16);
        let tx = if open { mg + 4 } else { (w - k.btn) / 2 };
        self.icon_button(RAIL_MENU, tx, y + (r0 - k.btn) / 2, Ic::Menu, bg);
        // without the title bar of the frame, the name of the app goes beside the toggle
        if open && self.lay.chrome.iter().all(|ch| ch.0 != Chrome::Title) {
            let lx = tx + k.btn + 6;
            self.logo(lx, y + r0 / 2 - 10, 20);
            self.tf(&f.ui_b, lx + 26, y + r0 / 2, w - lx - 26 - 4, "UniversalBox", c.on_surface);
        }
        let mut cy = y + r0;
        let page = self.s.page;
        let nav: [(&str, Ic, bool); 5] = [("Boxes", Ic::Grid, true), ("Layers", Ic::Layers, false), ("Em execu\u{e7}\u{e3}o", Ic::Play, false), ("Avisos", Ic::Bell, false), ("Diagn\u{f3}stico", Ic::Diag, false)];
        for (i, (label, ic, works)) in nav.into_iter().enumerate() {
            let on = works && matches!(page, Page::Boxes | Page::Box(..));
            // the box section of the prototype: "Boxes" stays marked, and the open box is listed below it
            cy += self.rail_item(NAV + i as Id, label, Lead::Icon(ic), on && !matches!(page, Page::Box(..)), !works, cy, w, open);
        }
        if let Page::Box(bi, _) = page {
            let b = &BOXES[bi];
            if open {
                self.tf(&f.small_b, mg + 16, cy + 14, w - mg * 2 - 16, "Box", c.on_surface_variant);
                cy += 26;
            }
            cy += self.rail_item(NAV_BOX, b.name, Lead::Os(b.os), true, false, cy, w, open);
        }
        let bh = if open { k.nav_open } else if m3 { 56 } else { k.rail * 68 / 100 };
        if y + h - bh - 8 >= cy {
            self.rail_item(NAV_CFG, "Configura\u{e7}\u{f5}es", Lead::Icon(Ic::Gear), matches!(page, Page::Config(_)), false, y + h - bh - 8, w, open);
        }
        self.clip_end(saved);
    }

    // ---------- the title row ----------
    /// The title row, the pane's appbar: the breadcrumb and, at the end, "Criar box", "Adicionar" or "···".
    fn title_row(&mut self, b: &Bar) {
        let (k, f, s) = (self.k, self.f, self.s);
        let (x0, y, x1, bh) = self.bar_start(b);
        let cy = y + bh / 2;
        let (btn_y, more_w) = (y + (bh - k.btn) / 2, k.btn + 8);
        match s.page {
            Page::Boxes => {
                self.breadcrumb(x0, cy, &[("Boxes", None)], &f.title);
                let w = self.button_w("Criar box");
                self.button(CREATE, x1 - w, btn_y, "Criar box", Variant::Filled, true);
            }
            Page::Box(bi, None) => {
                self.breadcrumb(x0, cy, &[("Boxes", Some(CRUMB)), (BOXES[bi].name, None)], &f.title);
                self.ghost_more(TITLE_MORE, [x1 - more_w, btn_y, x1, btn_y + k.btn]);
            }
            Page::Box(bi, Some(sub)) => {
                self.breadcrumb(x0, cy, &[(BOXES[bi].name, Some(CRUMB)), (sub.name(), None)], &f.title);
                if sub == Sub::Apps {
                    let w = self.button_w("Adicionar");
                    self.button(ADD, x1 - w, btn_y, "Adicionar", Variant::Filled, true);
                }
            }
            Page::Config(None) => {
                self.breadcrumb(x0, cy, &[("Configura\u{e7}\u{f5}es", None)], &f.title);
            }
            Page::Config(Some(cfg)) => {
                let name = match cfg {
                    Cfg::General => "Apar\u{ea}ncia",
                    Cfg::Platform(i) => PLATS[i].name,
                    Cfg::Folders => "Pastas de trabalho",
                };
                self.breadcrumb(x0, cy, &[("Configura\u{e7}\u{f5}es", Some(CRUMB)), (name, None)], &f.title);
            }
        }
    }

    // ---------- shared pieces of the pages ----------
    /// A small paragraph in the secondary colour (`.dica`). Returns the height.
    fn dica(&mut self, x: i32, y: i32, w: i32, text: &str) -> i32 {
        let (k, c, f) = (self.k, self.c, self.f);
        let lh = k.small + 5;
        let lines = f.small.wrap(text, w.max(60));
        for (n, line) in lines.iter().enumerate() {
            self.t(&f.small, x, y + n as i32 * lh + lh / 2, line, c.on_surface_variant, LEFT);
        }
        lines.len() as i32 * lh
    }

    /// A group title (`.wgrupo`): 24 above, 8 below.
    fn group_title(&mut self, x: i32, y: i32, text: &str) -> i32 {
        let (k, c, f) = (self.k, self.c, self.f);
        let lh = k.ui + 7;
        self.t(&f.ui1_b, x, y + 24 + lh / 2, text, c.on_surface, LEFT);
        24 + lh + 8
    }

    /// A card with a message (`.card`). Returns the height.
    fn message_card(&mut self, x: i32, y: i32, w: i32, text: &str) -> i32 {
        let (k, c, f, cd) = (self.k, self.c, self.f, self.card);
        let lh = k.ui + 7;
        let lines = f.ui1.wrap(text, w - 2 * cd.pad - 4);
        let h = lines.len() as i32 * lh + 2 * (cd.pad - 2);
        self.card_fill(x, y, w, h);
        for (n, line) in lines.iter().enumerate() {
            self.t(&f.ui1, x + cd.pad, y + cd.pad - 2 + n as i32 * lh + lh / 2, line, c.on_surface, LEFT);
        }
        h
    }

    /// A row of buttons (`.linha`). Returns the height.
    fn button_row(&mut self, x: i32, y: i32, items: &[(&str, bool)], first_id: Id) -> i32 {
        let k = self.k;
        let mut bx = x;
        for (n, (label, disabled)) in items.iter().enumerate() {
            bx += self.button(first_id + n as Id, bx, y, label, Variant::Neutral, *disabled) + 10;
        }
        k.btn
    }

    // ---------- Boxes ----------
    fn visible_boxes(&self) -> Vec<usize> {
        let mut list = folder_parts(self.s.folder).0;
        let before = |a: usize, b: usize| match self.s.order {
            Order::Space => BOXES[a].excl > BOXES[b].excl,
            Order::Name => BOXES[a].name < BOXES[b].name,
            Order::Use => BOXES[a].last_n < BOXES[b].last_n,
        };
        // insertion, stable (without `sort`, as in layout.rs)
        for i in 1..list.len() {
            let mut j = i;
            while j > 0 && before(list[j], list[j - 1]) {
                list.swap(j, j - 1);
                j -= 1;
            }
        }
        list
    }

    /// The working-folder bar (`.vol`): the icon, the selector and, at the right, the free space or the box count.
    fn folder_bar(&mut self, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f, s) = (self.k, self.c, self.f, self.s);
        let h = k.field;
        self.rrs(x, y, w, h, k.r.card, c.surface, Some(c.outline_variant), 1);
        let ic = k.icon;
        self.icon(if s.folder.is_some() { Ic::Disk } else { Ic::Rows }, x + 14, y, ic, h, c.on_surface_variant, ic);
        let text = match s.folder {
            Some(i) => cat(&[FOLDERS[i].name, " \u{b7} ", VOLUMES[FOLDERS[i].vol].name]),
            None => String::from("Todas as pastas de trabalho"),
        };
        let right = match s.folder {
            Some(i) => {
                let v = &VOLUMES[FOLDERS[i].vol];
                upper(&cat(&[&fmt(v.free), " de ", &fmt(v.total), " livres"]))
            }
            None => upper(&cat(&[&num(BOXES.len() as u32), " boxes"])),
        };
        let rw = f.tiny.width(&right);
        let sx = x + 14 + ic + 12;
        let open = s.popup.as_ref().is_some_and(|p| p.owner == FOLDER);
        self.drop_text(FOLDER, sx, y, h, (x + w - 14 - rw - 16 - sx).max(40), &text, &f.ui1_b, open);
        self.t(&f.tiny, x + w - 14, y + h / 2, &right, c.on_surface_variant, RIGHT);
        h
    }

    /// The use of the disk: path or count, the bar with the "···" menu, the legend and, for all, the three numbers.
    fn usage(&mut self, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f, s) = (self.k, self.c, self.f, self.s);
        let (x, w) = (x + 4, w - 8);
        let folder = s.folder;
        let (_, boxes_sum, layers) = folder_parts(folder);
        let ours = boxes_sum + layers;
        let dark = s.dark;
        let pick = |light: u32, night: u32| rgb(if dark { night } else { light });
        let (shared_c, near_c, other_c) = (pick(0x8fb8e0, 0x2f6f8f), pick(0x6aa5e0, 0x3f78b5), pick(0xe3a008, 0xd4a20b));
        // the colour of the boxes is the accent of the scheme (`--exclusivo` is `--acento` in the prototype)
        let mut segs: Vec<(Option<u32>, &str, Kb)> = Vec::new();
        let total;
        if let Some(fi) = folder {
            // the whole volume: first what is of this folder, then the other working folders of the same volume, the
            // rest of the disk and the free space
            let v = &VOLUMES[FOLDERS[fi].vol];
            total = v.total;
            let near: Kb = (0..FOLDERS.len()).filter(|j| *j != fi && FOLDERS[*j].vol == FOLDERS[fi].vol).map(|j| {
                let (_, b, l) = folder_parts(Some(j));
                b + l
            }).sum();
            let others = v.total.saturating_sub(v.free + ours + near);
            segs.extend([(Some(c.primary), "Boxes", boxes_sum), (Some(shared_c), "Layers", layers), (Some(near_c), "Demais boxes", near), (Some(other_c), "Outros arquivos", others), (None, "Livre", v.free)]);
        } else {
            // all: only what is of the UniversalBox, added across the folders
            total = ours;
            segs.extend([(Some(c.primary), "Boxes", boxes_sum), (Some(shared_c), "Layers", layers)]);
        }
        segs.retain(|g| g.2 > 0);
        let volumes: Vec<usize> = {
            let mut v: Vec<usize> = Vec::new();
            for f in &FOLDERS {
                if !v.contains(&f.vol) {
                    v.push(f.vol);
                }
            }
            v
        };
        let caption = match folder {
            Some(i) => String::from(FOLDERS[i].path),
            None => cat(&[&num(FOLDERS.len() as u32), " pastas de trabalho em ", &num(volumes.len() as u32), if volumes.len() == 1 { " unidade" } else { " unidades" }]),
        };
        let mut cy = y;
        let cl = k.small + 2;
        self.tf(&f.tiny, x, cy + cl / 2, w, &upper(&caption), c.on_surface_variant);
        cy += cl + 6;
        // the bar and the "···" button
        let mw = f.ui_b.width(DOTS) + 18;
        let bh = k.btn;
        self.usage_bar(x, cy + (bh - 8) / 2, w - mw - 12, 8, &bar_spans(&segs.iter().map(|g| (g.0, g.2)).collect::<Vec<_>>(), w - mw - 12, total));
        self.button_at(USAGE_MORE, [x + w - mw, cy, x + w, cy + bh], DOTS, Variant::Neutral, false);
        cy += bh + 3;
        let entries: Vec<(Option<u32>, String, String)> = segs.iter().map(|g| (g.0, upper(g.1), fmt(g.2))).collect();
        cy += self.legend(x, cy, w, &entries);
        if folder.is_none() {
            let free: Vec<String> = volumes.iter().map(|v| cat(&[VOLUMES[*v].name, " ", &fmt(VOLUMES[*v].free)])).collect();
            let mut text = String::from("Livre: ");
            for (i, t) in free.iter().enumerate() {
                if i > 0 {
                    text.push_str(" \u{b7} ");
                }
                text.push_str(t);
            }
            cy += 6;
            cy += self.dica(x, cy, w, &text);
            // three numbers
            let all_shared: Kb = BOXES.iter().map(|b| b.shared).sum();
            let numbers = [("Total no disco", fmt(ours)), ("Economia do compartilhamento", fmt(all_shared - STORE_SHARED)), ("Recuper\u{e1}vel", fmt(STORE_UNUSED))];
            cy += 10;
            let mut nx = x;
            for (label, value) in &numbers {
                let lw = f.small.width(label).max(f.ui_b.width(value));
                self.t(&f.small, nx, cy + (k.small + 5) / 2, label, c.on_surface_variant, LEFT);
                self.t(&f.ui_b, nx, cy + k.small + 5 + (k.ui + 6) / 2, value, c.on_surface, LEFT);
                nx += lw + 22;
            }
            cy += k.small + 5 + k.ui + 6;
        }
        cy - y
    }

    /// One row of the box list (`.ibox`). Returns the height.
    fn box_item(&mut self, bi: usize, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f, s, cd) = (self.k, self.c, self.f, self.s, self.card);
        let b = &BOXES[bi];
        let (pad, av, gap, more_w) = (cd.item_pad, cd.item_av, cd.item_gap, cd.item_more);
        let size = fmt(b.excl);
        let extra = if b.shared > 0 { cat(&["+", &fmt(b.shared), " compart."]) } else { String::new() };
        let size_w = f.ui_b.width(&size).max(f.tiny.width(&extra));
        let text_w = w - 2 * pad - av - gap - size_w - gap - gap - more_w;
        // the meta items: icon + text, wrapped
        let icon = cd.meta_icon;
        let mut meta: Vec<(Ic, String)> = Vec::new();
        meta.push((Ic::Win, String::from(b.plat_name)));
        if b.shared > 0 {
            meta.push((Ic::Layers, cat(&["layers compartilhados ", &fmt(b.shared)])));
        }
        meta.push((Ic::Clock, cat(&["\u{fa}ltimo uso ", b.last_use])));
        if s.folder.is_none() {
            meta.push((Ic::Dir, String::from(FOLDERS[b.folder].name)));
        }
        let (name_h, mrow, mgap) = (cd.title_lh, cd.desc_lh, cd.gutter);
        let mut lines = 1;
        let mut mx = 0;
        for (_, t) in &meta {
            let iw = icon + cd.meta_gap + f.small.width(t);
            if mx > 0 && mx + iw > text_w {
                (mx, lines) = (0, lines + 1);
            }
            mx += iw + mgap;
        }
        let body = name_h + cd.line_gap + lines * mrow + (lines - 1) * cd.line_gap;
        let h = body.max(av) + 2 * pad;
        if self.measuring {
            return h;
        }
        let st = self.hit(BOX_ROW + bi as Id, x, y, w, h);
        if st.hover {
            self.rr(x, y, w, h, k.r.field, if st.pressed { mix(cd.tint, c.on_surface, 6) } else { cd.tint });
        }
        self.avatar(b.os, Some(b.bits), b.version, x + pad, y + (h - av) / 2, av, false);
        let tx = x + pad + av + gap;
        let mut ty = y + (h - body) / 2;
        self.tf(&f.ui1_b, tx, ty + name_h / 2, text_w, b.name, c.on_surface);
        ty += name_h + cd.line_gap;
        let (mut mx, mut my) = (0, ty);
        for (ic, t) in &meta {
            let iw = icon + cd.meta_gap + f.small.width(t);
            if mx > 0 && mx + iw > text_w {
                (mx, my) = (0, my + mrow + cd.line_gap);
            }
            self.icon(*ic, tx + mx, my, icon, mrow, c.on_surface_variant, icon);
            self.t(&f.small, tx + mx + icon + cd.meta_gap, my + mrow / 2, t, c.on_surface_variant, LEFT);
            mx += iw + mgap;
        }
        let sx = x + w - pad - more_w - gap;
        let cy = y + h / 2;
        if extra.is_empty() {
            self.t(&f.ui_b, sx, cy, &size, c.on_surface, RIGHT);
        } else {
            self.t(&f.ui_b, sx, cy - (k.small + 4) / 2 - 1, &size, c.on_surface, RIGHT);
            self.t(&f.tiny, sx, cy + (k.ui + 6) / 2 - 1, &extra, c.on_surface_variant, RIGHT);
        }
        let mh = k.btn;
        self.ghost_more(BOX_MORE + bi as Id, [x + w - pad - more_w, cy - mh / 2, x + w - pad, cy + mh / 2]);
        h
    }

    fn boxes_body(&mut self, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f, s) = (self.k, self.c, self.f, self.s);
        let mut cy = y;
        cy += self.folder_bar(x, cy, w);
        cy += 14;
        cy += self.usage(x, cy, w);
        // the header of the items: "Itens", the count, a rule and the order
        cy += 22;
        let list = self.visible_boxes();
        let hh = k.btn;
        let mid = cy + hh / 2;
        let tw = self.t(&f.subj, x + 4, mid, "Itens", c.on_surface, LEFT);
        let nw = self.t(&f.ui1, x + 4 + tw + 10, mid, &num(list.len() as u32), c.on_surface_variant, LEFT);
        let order = match s.order {
            Order::Space => "Espa\u{e7}o em disco",
            Order::Name => "Nome",
            Order::Use => "\u{da}ltimo uso",
        };
        let ow = self.drop_text_w(&f.ui1, order);
        let ox = x + w - 4 - ow - 8;
        self.fill(x + 4 + tw + 10 + nw + 16, mid, (ox - 6) - (x + 4 + tw + 10 + nw + 16), 1, c.outline_variant);
        let open = s.popup.as_ref().is_some_and(|p| p.owner == ORDER);
        self.drop_text(ORDER, ox, cy, hh, ow, order, &f.ui1, open);
        cy += hh + 4;
        for bi in list {
            cy += self.box_item(bi, x, cy, w);
        }
        cy - y
    }

    // ---------- a box ----------
    fn box_body(&mut self, bi: usize, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f, s, cd) = (self.k, self.c, self.f, self.s, self.card);
        let b = &BOXES[bi];
        let mut cy = y;
        // the header: avatar, platform and state, folder and use; at the right, the sizes
        let av = 60;
        let hh = av + 8;
        let ax = x;
        self.avatar(b.os, Some(b.bits), b.version, ax, cy + 4, av, false);
        let tx = ax + av + 16;
        let right_w = f.title.width(&fmt(b.excl)).max(f.small.width(if b.shared > 0 { "" } else { "sem layers compartilhados" })).max(f.small.width(&cat(&["+", &fmt(b.shared), " compartilhado"])));
        let line1 = cy + hh / 2 - (k.small + 5) / 2 - 3;
        let pw = self.t(&f.subj, tx, line1, b.plat_name, c.on_surface, LEFT);
        let (pill_bg, pill_fg) = if b.status == Status::Stopped { (cd.tint, c.on_surface_variant) } else { b.status.pill(s.dark) };
        let (ph, pt) = (k.small + 6, f.small_b.width(b.status.name()) + 16);
        self.rr(tx + pw + 8, line1 - ph / 2, pt, ph, FULL, pill_bg);
        self.t(&f.small_b, tx + pw + 8 + pt / 2, line1, b.status.name(), pill_fg, CENTER);
        let folder = &FOLDERS[b.folder];
        let line2 = cat(&[folder.name, " \u{b7} ", VOLUMES[folder.vol].name, " \u{b7} \u{fa}ltimo uso ", b.last_use]);
        self.tf(&f.small, tx, cy + hh / 2 + (k.small + 5) / 2 + 2, w - av - 16 - right_w - 16, &line2, c.on_surface_variant);
        self.t(&f.title, x + w, cy + hh / 2 - (k.small + 5) / 2 - 3, &fmt(b.excl), c.on_surface, RIGHT);
        let second = if b.shared > 0 { cat(&["+", &fmt(b.shared), " compartilhado"]) } else { String::from("sem layers compartilhados") };
        self.t(&f.small, x + w, cy + hh / 2 + (k.small + 5) / 2 + 2, &second, c.on_surface_variant, RIGHT);
        cy += hh + 20;
        // the six sections
        let mapped = b.apps.iter().filter(|a| a.on_host).count();
        let own_n = own(&s.conf, Level::Box, b.id);
        let plural = |n: usize, one: &str, many: &str| cat(&[&num(n as u32), " ", if n == 1 { one } else { many }]);
        let values: [String; 6] = [
            if mapped > 0 { plural(mapped, "app", "apps") } else { String::from("nenhum") },
            String::new(),
            fmt(b.excl),
            if b.layers.is_empty() { String::from("nenhum") } else { plural(b.layers.len(), "layer", "layers") },
            if own_n > 0 { own_text(own_n) } else { String::from("tudo herdado") },
            String::new(),
        ];
        let descs: [String; 6] = [
            String::from("Os apps da box que aparecem no menu Iniciar do host"),
            String::from("O que a box pode acessar no host"),
            String::from("Quanto a box ocupa e o que volta ao apag\u{e1}-la"),
            String::from("As camadas que formam o disco da box"),
            String::from("Como as janelas dos apps aparecem no host"),
            String::from("O Boxfile da box e o log do agente"),
        ];
        let leads = [Ic::App, Ic::Shield, Ic::Pie, Ic::Layers, Ic::Brush, Ic::Code];
        cy += self.group(x, cy, w, 6, |p, i, ry, pos| {
            let mut spec = RowSpec::new(Lead::Icon(leads[i]), Sub::ALL[i].name(), &descs[i]);
            spec.id = Some(SECTION + i as Id);
            spec.chev = Chev::Right;
            if !values[i].is_empty() {
                spec.right = Right::Value(&values[i]);
            }
            p.list_row(x, ry, w, pos, &spec)
        });
        cy - y
    }

    fn apps_body(&mut self, bi: usize, x: i32, y: i32, w: i32) -> i32 {
        let b = &BOXES[bi];
        let mut cy = y;
        cy += self.dica(x, cy, w, &cat(&["Um app mapeado ganha uma entrada no menu Iniciar do host, com nome e \u{ed}cone pr\u{f3}prios, e abre por ali como os apps do host. Remover apaga s\u{f3} a entrada: o app continua na box."]));
        cy += 12;
        let mapped: Vec<&App_> = b.apps.iter().filter(|a| a.on_host).collect();
        if mapped.is_empty() {
            cy += self.message_card(x, cy, w, "Nenhum app desta box est\u{e1} mapeado.");
        } else {
            cy += self.group(x, cy, w, mapped.len(), |p, i, ry, pos| {
                let mut spec = RowSpec::new(Lead::Os(b.os), mapped[i].name, mapped[i].exe);
                spec.right = Right::Button("Remover");
                p.list_row(x, ry, w, pos, &spec)
            });
        }
        cy - y
    }

    fn perm_body(&mut self, x: i32, y: i32, w: i32) -> i32 {
        let dark = self.s.dark;
        let mut cy = y;
        cy += self.dica(x, cy, w, "Ainda s\u{f3} leitura: as permiss\u{f5}es por box dependem do agente e das Q-19 a Q-21.");
        cy += 10;
        let rows = [
            (Ic::Dir, "Arquivos", "S\u{f3} a box", TagKind::System),
            (Ic::Rows, "Rede", "Nenhuma", TagKind::System),
            (Ic::File, "\u{c1}rea de transfer\u{ea}ncia", "Compartilhada", TagKind::Ours),
            (Ic::App, "Arrastar e soltar", "Sim", TagKind::Ours),
            (Ic::Disk, "Dispositivos", "Perguntar", TagKind::System),
            (Ic::Grid, "Presen\u{e7}a no host", "Entradas no menu", TagKind::Ours),
        ];
        cy += self.group(x, cy, w, rows.len(), |p, i, ry, pos| {
            let (ic, name, value, kind) = rows[i];
            let tag = if matches!(kind, TagKind::System) { "bloqueado pelo sistema" } else { "bloqueado pelo UniversalBox" };
            let (bg, fg) = tag_colors(kind, dark);
            let mut spec = RowSpec::new(Lead::Icon(ic), name, "");
            spec.tag = Some((tag, bg, fg));
            spec.right = Right::Select(value);
            p.list_row(x, ry, w, pos, &spec)
        });
        cy - y
    }

    fn space_body(&mut self, bi: usize, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f, cd) = (self.k, self.c, self.f, self.card);
        let b = &BOXES[bi];
        let mut cy = y;
        // three numbers
        let gap = 12;
        let cw = (w - 2 * gap) / 3;
        let shared_note = if b.shared > 0 { cat(&[&b.layers.join(", "), ", usado por 2 boxes"]) } else { String::from("nenhum layer compartilhado") };
        let cards = [
            ("Espa\u{e7}o exclusivo", fmt(b.excl), String::from("o que volta ao apagar a box")),
            ("Compartilhado", fmt(b.shared), shared_note),
            ("Total visto pela box", fmt(b.excl + b.shared), String::from("o que o app enxerga")),
        ];
        let ch = 2 * (cd.pad - 2) + k.ui + 7 + k.title + 6 + k.small + 5;
        for (i, (label, value, note)) in cards.iter().enumerate() {
            let cx = x + i as i32 * (cw + gap);
            self.rr(cx, cy, cw, ch, cd.corner, cd.fill);
            let ix = cx + cd.pad;
            let mut ty = cy + cd.pad - 2;
            self.tf(&f.ui1, ix, ty + (k.ui + 7) / 2, cw - 2 * cd.pad, label, c.on_surface_variant);
            ty += k.ui + 7;
            self.tf(&f.title, ix, ty + (k.title + 6) / 2, cw - 2 * cd.pad, value, c.on_surface);
            ty += k.title + 6;
            self.tf(&f.small, ix, ty + (k.small + 5) / 2, cw - 2 * cd.pad, note, c.on_surface_variant);
        }
        cy += ch;
        if !b.dirs.is_empty() {
            cy += self.group_title(x, cy, "O que a box gravou, por pasta (as maiores primeiro)");
            let total: u32 = b.dirs.iter().map(|d| d.1).sum();
            let rh = k.row;
            let h = 2 * (cd.pad - 2) + b.dirs.len() as i32 * rh;
            self.card_fill(x, cy, w, h);
            let name_w = 150.min(w / 3);
            let size_w = 70;
            let bar_x = x + cd.pad + name_w + 10;
            let bar_w = (w - 2 * cd.pad - name_w - size_w - 20).max(20);
            let mut ry = cy + cd.pad - 2;
            for (name, m) in b.dirs {
                let mid = ry + rh / 2;
                self.tf(&f.ui1, x + cd.pad, mid, name_w, name, c.on_surface);
                self.usage_bar(bar_x, mid - 7, bar_w, 14, &bar_spans(&[(Some(c.primary), *m as Kb)], bar_w, total as Kb));
                self.t(&f.ui1, x + w - cd.pad, mid, &fmt(*m as Kb * 10), c.on_surface, RIGHT);
                ry += rh;
            }
            cy += h;
        }
        cy += 14;
        cy += self.button_row(x, cy, &[("Limpar o que a box gravou", true)], BUTTON);
        cy - y
    }

    fn layers_body(&mut self, bi: usize, x: i32, y: i32, w: i32) -> i32 {
        let b = &BOXES[bi];
        if b.layers.is_empty() {
            return self.message_card(x, y, w, "Esta box n\u{e3}o usa layers: \u{e9} uma pasta adotada, e tudo o que ela tem est\u{e1} nela mesma.");
        }
        self.group(x, y, w, b.layers.len(), |p, i, ry, pos| {
            let l = b.layers[i];
            let mut spec = RowSpec::new(Lead::Icon(Ic::Layers), l, if l.starts_with("base") { "base \u{b7} compartilhado com 2 boxes" } else { "runtime \u{b7} falta no armaz\u{e9}m" });
            spec.right = Right::Button("Tornar pr\u{f3}prio");
            p.list_row(x, ry, w, pos, &spec)
        })
    }

    /// A block of preformatted text (`pre`). Returns the height.
    fn pre(&mut self, x: i32, y: i32, w: i32, text: &str) -> i32 {
        let (k, c, cd) = (self.k, self.c, self.card);
        let mono = &self.x.mono;
        let lh = mono.height + 2;
        let lines: Vec<&str> = text.split('\n').collect();
        let h = lines.len() as i32 * lh + 24;
        self.rr(x, y, w, h, k.r.field, cd.tint);
        for (n, line) in lines.iter().enumerate() {
            if !line.is_empty() {
                self.t(mono, x + 12, y + 12 + n as i32 * lh + lh / 2, line, c.on_surface, LEFT);
            }
        }
        h
    }

    fn advanced_body(&mut self, bi: usize, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f, s) = (self.k, self.c, self.f, self.s);
        let b = &BOXES[bi];
        let mut cy = y;
        let lh = k.ui + 7;
        self.t(&f.ui1_b, x, cy + lh / 2, "Boxfile (a fonte da verdade)", c.on_surface, LEFT);
        cy += lh + 8;
        cy += self.pre(x, cy, w, &boxfile(b, &s.conf));
        cy += 12;
        let open = cat(&["Mostrar no ", FILE_MANAGER]);
        cy += self.button_row(x, cy, &[("Abrir no editor", false), ("Mostrar o log", false), (&open, false)], BUTTON);
        cy - y
    }

    // ---------- appearance ----------
    /// One setting of the cascade: icon (not in a sub row), name, description, origin and the drop-down. Returns the
    /// height.
    #[allow(clippy::too_many_arguments)]
    fn setting_row(&mut self, i: usize, level: Level, id: &'static str, x: i32, y: i32, w: i32, pos: Pos, sub: bool) -> i32 {
        let (k, c, f, s, cd) = (self.k, self.c, self.f, self.s, self.card);
        let a = &SETTINGS[i];
        let plat = level_plat(level, id);
        let na = a.windows_only && plat.is_some_and(frame_only);
        let (v, from) = effective(&s.conf, level, id, a.k);
        let here = level != Level::General && from == level;
        let fw = cd.sel_w(w);
        let tx = x + cd.inset;
        let tw = (w - cd.inset - cd.pad - fw - cd.gutter).max(60);
        let (tl, dl, ol) = (cd.title_lh, cd.desc_lh, cd.desc_lh);
        let hint = f.small.wrap(a.hint, tw);
        let na_text = cat(&["N\u{e3}o se aplica: apps ", if plat == Some("mac") { "do macOS" } else { "Linux" }, " desenham os pr\u{f3}prios controles, fontes e cores."]);
        let origin_lines = if level == Level::General { 0 } else if na { f.small.wrap(&na_text, tw).len() as i32 } else { 1 };
        let body = tl + hint.len() as i32 * dl + 2 + if origin_lines > 0 { 3 + origin_lines * ol } else { 0 };
        let pad_v = if sub { cd.pad_v + 2 } else { cd.pad_v };
        let h = (body + 2 * pad_v).max(if sub { 0 } else { cd.row_min });
        if self.measuring {
            return h;
        }
        self.row_frame(None, x, y, w, h, pos, here);
        let cy = y + h / 2;
        if !sub {
            self.icon(a.ic, x + cd.pad, cy - cd.lead_box / 2, cd.lead_box, cd.lead_box, c.on_surface, k.icon);
        }
        let mut ty = cy - body / 2;
        self.t(&f.ui1, tx, ty + tl / 2, a.name, c.on_surface, LEFT);
        ty += tl;
        for line in &hint {
            self.t(&f.small, tx, ty + dl / 2, line, c.on_surface_variant, LEFT);
            ty += dl;
        }
        ty += 2 + 3;
        if level != Level::General {
            let oy = ty + ol / 2;
            if na {
                for (n, line) in f.small.wrap(&na_text, tw).iter().enumerate() {
                    self.t(&f.small, tx, oy + n as i32 * ol, line, c.on_surface_variant, LEFT);
                }
            } else if here {
                let w1 = self.t(&f.small_b, tx, oy, if level == Level::Box { "Mudado nesta box" } else { "Mudado nesta plataforma" }, c.primary, LEFT);
                let w2 = self.t(&f.small, tx + w1 + 6, oy, "\u{b7}", c.on_surface_variant, LEFT);
                self.link(INHERIT + i as Id, tx + w1 + 12 + w2, oy, "Voltar a herdar", &f.small);
            } else if let Some((pl, pid)) = parent(level, id) {
                let (_, pfrom) = effective(&s.conf, pl, pid, a.k);
                let text = cat(&["Herdado de ", if pfrom == Level::General { "todas as boxes" } else { plat_of(plat.unwrap_or("")).name }]);
                self.t(&f.small, tx, oy, &text, c.on_surface_variant, LEFT);
            }
        }
        // the drop-down: "Herdar (effective value)" when the value comes from above
        let value = if na {
            String::from("N\u{e3}o se aplica")
        } else if level != Level::General && !here {
            cat(&["Herdar (", &inherited_label(&s.conf, level, id, a.k), ")"])
        } else {
            label(a.k, v, plat)
        };
        let open = s.popup.as_ref().is_some_and(|p| p.owner == SET + i as Id);
        self.select(SET + i as Id, x + w - cd.pad - fw, cy - k.btn / 2, fw, k.btn, &value, open, na);
        h
    }

    /// The preview panel: a filled panel 220 high with the era window in the middle.
    fn preview_panel(&mut self, level: Level, id: &'static str, x: i32, y: i32, w: i32) -> i32 {
        let (cd, s) = (self.card, self.s);
        let h = 220;
        if self.measuring {
            return h;
        }
        self.rr(x, y, w, h, cd.corner, cd.fill);
        // for all boxes, the sample is a Windows 3.11 platform
        let (level, id) = if level == Level::General { (Level::Platform, "w311") } else { (level, id) };
        let plat = level_plat(level, id).unwrap_or("w311");
        let pv = plat_of(plat).visual;
        let ef = |key: &str| {
            let v = effective(&s.conf, level, id, key).0;
            if v == "plataforma" { pv.unwrap_or("10") } else { v }
        };
        let dark = match ef("tema") {
            "escuro" => true,
            "claro" => false,
            _ => s.dark,
        };
        let frame_v = ef("moldura");
        let frame_only = frame_only(plat);
        let ctl_v = if frame_only { "host" } else { ef("controles") };
        let colors = if frame_only { "host" } else { ef("cores") };
        let original = !frame_only && ef("fontes") == "original";
        let (ww, wh) = (300.min(w - 32), 124);
        let (wx, wy) = (x + (w - ww) / 2, y + (h - wh) / 2);
        let saved = self.clip_begin([x, y, x + w, y + h]);
        // the title: Terminal on Linux and macOS, the first app of the box at the box level, a sample app otherwise
        let title = if frame_only {
            "Terminal"
        } else if level == Level::Box {
            BOXES[box_index(id)].apps[0].name
        } else {
            "Notepad"
        };
        self.mini_window(wx, wy, ww, wh, frame_v, ctl_v, dark, original, plat, title);
        if colors != "host" {
            self.quantize([wx, wy, wx + ww, wy + wh], colors == "16");
        }
        self.clip_end(saved);
        h
    }

    /// The sample window (the sizes of its text and buttons are our choice, carried over from the previous round), with `frame_v` and `controls` being values of "moldura" and "controles".
    #[allow(clippy::too_many_arguments)]
    fn mini_window(&mut self, x: i32, y: i32, w: i32, h: i32, frame_v: &str, controls: &str, dark: bool, original: bool, plat: &str, title: &str) {
        let x_fonts = self.x;
        let host = self.host_colors;
        let dark10 = dark_colors(&SCHEMES[0][1][1]);
        let theme = |v: &str| -> Theme {
            match v {
                "311" => Theme::new(Visual::W311, &host),
                "9x" => Theme::new(Visual::W9x, &host),
                _ if dark => Theme::new(Visual::Native, &dark10),
                "host" => Theme::new(Visual::Native, &host),
                _ => Theme::new(Visual::W10, &host),
            }
        };
        let (ft, ct) = (theme(frame_v), theme(controls));
        let saved = self.cv.enter([x, y, x + w, y + h]);
        let l = frame::layout(ft.visual, w, h, false);
        let title_font = match ft.painter() {
            Visual::W311 => &x_fonts.sys,
            Visual::W9x => &x_fonts.ms_b,
            _ => &x_fonts.seg,
        };
        frame::paint(&ft, self.cv, title_font, &l, &frame::State { title, active: true, maximized: false, hot: Part::None, pressed: Part::None });
        let face = ct.face();
        self.cv.fill(l.client, face);
        let font = match (original, plat) {
            (true, "w311") => &x_fonts.sys,
            (true, _) => &x_fonts.ms,
            _ => &x_fonts.seg,
        };
        let [cx0, cy0, _, cy1] = l.client;
        self.cv.text(font, cx0 + 12, cy0 + 12, "Texto de exemplo, como o app o veria.", ct.c(COLOR_WINDOWTEXT));
        let bh = if ct.painter() == Visual::W10 { 26 } else { 23 };
        let (mut bx, by) = (cx0 + 12, cy1 - 12 - bh);
        for (i, label) in ["OK", "Cancelar"].into_iter().enumerate() {
            let r = [bx, by, bx + 75, by + bh];
            let off = ct.push(self.cv, r, false, i == 0, false, false, face);
            self.cv.text_in(font, [r[0] + off, r[1] + off, r[2] + off, r[3] + off], 1, label, ct.c(COLOR_BTNTEXT));
            bx += 75 + 8;
        }
        self.cv.leave(saved);
    }

    /// Reduces the pixels of `r` to the colours of a card of the era: the 16-colour VGA palette, or the cube of 6 levels
    /// per channel (216 colours).
    fn quantize(&mut self, r: Rect, sixteen: bool) {
        let [ox, oy] = self.cv.origin;
        let clip = self.cv.clip;
        let r = cut([r[0] + ox, r[1] + oy, r[2] + ox, r[3] + oy], clip);
        let w = self.cv.w;
        for py in r[1]..r[3] {
            for px in r[0]..r[2] {
                let p = &mut self.cv.pixels[(py * w + px) as usize];
                let (red, green, blue) = ((*p >> 16 & 0xFF) as i32, (*p >> 8 & 0xFF) as i32, (*p & 0xFF) as i32);
                *p = if sixteen {
                    let mut best = (i32::MAX, 0);
                    for q in VGA16 {
                        let d = |a: i32, shift: u32| {
                            let e = a - (q >> shift & 0xFF) as i32;
                            e * e
                        };
                        let dist = d(red, 16) + d(green, 8) + d(blue, 0);
                        if dist < best.0 {
                            best = (dist, q);
                        }
                    }
                    best.1
                } else {
                    let q = |v: i32| ((v + 25) / 51 * 51) as u32;
                    q(red) << 16 | q(green) << 8 | q(blue)
                };
            }
        }
    }

    /// The summary of the appearance of a level (`resumoAparencia`).
    fn look_summary(&self, level: Level, id: &str) -> String {
        let c = &self.s.conf;
        let (m, ct) = frames(c, level, id);
        let base = match ct {
            Some(ct) => cat(&["Moldura: ", &m, " \u{b7} controles: ", &ct]),
            None => cat(&["Moldura: ", &m]),
        };
        if level == Level::General {
            return base;
        }
        let n = own(c, level, id);
        cat(&[&base, " \u{b7} ", &if n == 0 { String::from("tudo herdado") } else { own_text(n) }])
    }

    fn look_body(&mut self, level: Level, id: &'static str, x: i32, y: i32, w: i32) -> i32 {
        let (k, c, f, s) = (self.k, self.c, self.f, self.s);
        let mut cy = y;
        let n_own = own(&s.conf, level, id);
        let plat = level_plat(level, id);
        // the top: the preview and, under it, the text and "Herdar tudo"
        cy += self.preview_panel(level, id, x, cy, w);
        cy += 12;
        let sample = if level == Level::General { "w311" } else { plat.unwrap_or("w311") };
        let sample_name = match sample {
            "linux" => "um app Linux",
            "mac" => "um app do macOS",
            "w98" => "um app do Windows 98",
            _ => "um app do Windows 3.11",
        };
        let n_text = own_text(n_own);
        let explain = match level {
            Level::General => String::from("Estes valores valem para todas as boxes. Cada plataforma e cada box pode mudar s\u{f3} o que quiser."),
            Level::Platform => cat(&["O que estiver em Herdar segue as configura\u{e7}\u{f5}es de todas as boxes. ", &n_text, " nesta plataforma."]),
            Level::Box => cat(&["O que estiver em Herdar segue ", plat_of(plat.unwrap_or("")).name, " e, acima dela, todas as boxes. ", &n_text, " nesta box."]),
        };
        let btn_w = if level == Level::General { 0 } else { self.button_w("Herdar tudo") + 16 };
        let tw = w - btn_w;
        let (dl, el) = (k.small + 5, k.ui + 7);
        let lines = f.ui1.wrap(&explain, tw.max(60));
        let th = dl + 4 + lines.len() as i32 * el;
        self.t(&f.small, x, cy + dl / 2, &cat(&["Pr\u{e9}-visualiza\u{e7}\u{e3}o: ", sample_name, " com estes ajustes."]), c.on_surface_variant, LEFT);
        for (n, line) in lines.iter().enumerate() {
            self.t(&f.ui1, x, cy + dl + 4 + n as i32 * el + el / 2, line, c.on_surface, LEFT);
        }
        let hh = th.max(k.btn);
        if level != Level::General {
            self.button(INHERIT_ALL, x + w - btn_w + 16, cy + (hh - k.btn) / 2, "Herdar tudo", Variant::Neutral, n_own == 0);
        }
        cy += hh + 20;
        // Tema, Escala and the frames expander
        let summary = match frames(&s.conf, level, id) {
            (m, Some(ct)) => cat(&[&m, " \u{b7} ", &ct]),
            (m, None) => m,
        };
        let open0 = s.open[0];
        let n1 = 3 + if open0 { 2 } else { 0 };
        cy += self.group(x, cy, w, n1, |p, i, ry, pos| match i {
            0 | 1 => p.setting_row(i, level, id, x, ry, w, pos, false),
            2 => p.expander_head(EXPANDER, open0, Ic::Win, "Molduras e controles", "A moldura e os controles das janelas dos apps, cada um de uma \u{e9}poca.", &summary, x, ry, w, pos),
            _ => p.setting_row(i - 1, level, id, x, ry, w, pos, true),
        });
        cy += self.group_title(x, cy, "Texto e cores");
        cy += self.group(x, cy, w, 2, |p, i, ry, pos| p.setting_row(4 + i, level, id, x, ry, w, pos, false));
        cy += self.group_title(x, cy, "Configura\u{e7}\u{f5}es relacionadas");
        // the levels above (or the platforms) and where it is saved
        let mut related: Vec<(Option<Id>, Lead, String, String)> = Vec::new();
        if level == Level::Box {
            let pi = plat_index(plat.unwrap_or(""));
            related.push((Some(PLAT_ROW + pi as Id), Lead::Os(PLATS[pi].os), cat(&["Apar\u{ea}ncia das boxes do ", PLATS[pi].name]), String::from("O n\u{ed}vel de cima: vale para todas as boxes desta plataforma.")));
        }
        if level != Level::General {
            related.push((Some(ALL_ROW), Lead::Icon(Ic::Grid), String::from("Apar\u{ea}ncia de todas as boxes"), String::from("O n\u{ed}vel mais geral da cascata.")));
        } else {
            for (i, p) in PLATS.iter().enumerate() {
                related.push((Some(PLAT_ROW + i as Id), Lead::Os(p.os), cat(&["Apar\u{ea}ncia das boxes do ", p.name]), self.look_summary(Level::Platform, p.id)));
            }
        }
        let (file, toml) = level_file(&s.conf, level, id);
        let open1 = s.open[1];
        let n3 = related.len() + 1 + open1 as usize;
        let saved_desc = cat(&["Nada de configura\u{e7}\u{e3}o escondida: ", &file, ", s\u{f3} com o que muda neste n\u{ed}vel."]);
        cy += self.group(x, cy, w, n3, |p, i, ry, pos| {
            if i < related.len() {
                let (rid, lead, title, desc) = &related[i];
                let mut spec = RowSpec::new(*lead, title, desc);
                spec.id = *rid;
                spec.chev = Chev::Right;
                return p.list_row(x, ry, w, pos, &spec);
            }
            if i == related.len() {
                return p.expander_head(EXPANDER + 1, open1, Ic::File, "Onde fica gravado", &saved_desc, "", x, ry, w, pos);
            }
            // the body of the expander: the TOML of the level
            let lh = p.x.mono.height + 2;
            let lines = toml.split('\n').count() as i32;
            let h = lines * lh + 24 + 24;
            if !p.measuring {
                p.divider(x, ry, w);
                p.pre(x + p.card.inset - p.card.pad, ry + 12, w - (p.card.inset - p.card.pad) - p.card.pad, &toml);
            }
            h
        });
        cy - y
    }

    // ---------- Settings ----------
    fn config_body(&mut self, x: i32, y: i32, w: i32) -> i32 {
        let mut cy = y;
        let folders: Vec<&str> = FOLDERS.iter().map(|f| f.name).collect();
        let mut folder_names = String::new();
        for (i, n) in folders.iter().enumerate() {
            if i > 0 {
                folder_names.push_str(", ");
            }
            folder_names.push_str(n);
        }
        let looks = cat(&["Para todas as boxes: ", &self.look_summary(Level::General, "")]);
        let folders_desc = cat(&[&num(FOLDERS.len() as u32), " pastas: ", &folder_names]);
        cy += self.group(x, cy, w, 2, |p, i, ry, pos| {
            let mut spec = if i == 0 { RowSpec::new(Lead::Icon(Ic::Brush), "Apar\u{ea}ncia", &looks) } else { RowSpec::new(Lead::Icon(Ic::Dir), "Pastas de trabalho", &folders_desc) };
            spec.id = Some(CFG_ROW + i as Id);
            spec.chev = Chev::Right;
            p.list_row(x, ry, w, pos, &spec)
        });
        cy += self.group_title(x, cy, "Plataformas");
        let descs: Vec<String> = PLATS.iter().map(|pl| self.look_summary(Level::Platform, pl.id)).collect();
        cy += self.group(x, cy, w, PLATS.len(), |p, i, ry, pos| {
            let mut spec = RowSpec::new(Lead::Os(PLATS[i].os), PLATS[i].name, &descs[i]);
            spec.id = Some(PLAT_ROW + i as Id);
            spec.chev = Chev::Right;
            p.list_row(x, ry, w, pos, &spec)
        });
        cy - y
    }

    fn folders_body(&mut self, x: i32, y: i32, w: i32) -> i32 {
        let mut cy = y;
        cy += self.dica(x, cy, w, "As pastas onde ficam as boxes. A tela de boxes mostra uma por vez, ou todas.");
        cy += 12;
        let descs: Vec<String> = (0..FOLDERS.len())
            .map(|i| {
                let (boxes, sum, layers) = folder_parts(Some(i));
                let mut d = cat(&[FOLDERS[i].path, " \u{b7} ", &num(boxes.len() as u32), " boxes \u{b7} ", &fmt(sum + layers)]);
                if i == STORE {
                    d.push_str(" \u{b7} guarda os layers compartilhados");
                }
                d
            })
            .collect();
        cy += self.group(x, cy, w, FOLDERS.len(), |p, i, ry, pos| {
            let mut spec = RowSpec::new(Lead::Icon(if i == STORE { Ic::Disk } else { Ic::Dir }), FOLDERS[i].name, &descs[i]);
            spec.aside = VOLUMES[FOLDERS[i].vol].name;
            spec.right = if i == STORE { Right::Value("padr\u{e3}o") } else { Right::Button("Remover") };
            p.list_row(x, ry, w, pos, &spec)
        });
        cy += 12;
        cy += self.button_row(x, cy, &[("Acrescentar uma pasta de trabalho...", true)], BUTTON);
        cy - y
    }

    // ---------- the page ----------
    fn body(&mut self, x: i32, y: i32, w: i32) -> i32 {
        match self.s.page {
            Page::Boxes => self.boxes_body(x, y, w),
            Page::Box(bi, None) => self.box_body(bi, x, y, w),
            Page::Box(bi, Some(sub)) => match sub {
                Sub::Apps => self.apps_body(bi, x, y, w),
                Sub::Perm => self.perm_body(x, y, w),
                Sub::Space => self.space_body(bi, x, y, w),
                Sub::Layers => self.layers_body(bi, x, y, w),
                Sub::Advanced => self.advanced_body(bi, x, y, w),
                Sub::Look => self.look_body(Level::Box, BOXES[bi].id, x, y, w),
            },
            Page::Config(None) => self.config_body(x, y, w),
            Page::Config(Some(Cfg::General)) => self.look_body(Level::General, "", x, y, w),
            Page::Config(Some(Cfg::Platform(i))) => self.look_body(Level::Platform, PLATS[i].id, x, y, w),
            Page::Config(Some(Cfg::Folders)) => self.folders_body(x, y, w),
        }
    }

    fn page(&mut self) {
        let (k, lay) = (self.k, self.lay);
        let Some(p) = lay.pane_of(0) else { return };
        if let Some(b) = lay.bar_of(0) {
            self.title_row(b);
        }
        let [lx, top, rx, bottom] = p.content;
        let w = rx - lx;
        let view = [lx, top - lay.s, rx, lay.h];
        let total = self.measure(|p| p.body(lx, 0, w)) + k.margin;
        let max = (total - (bottom - top)).max(0);
        let scroll = self.s.scroll.min(max);
        (self.geo.scroll_max, self.geo.scroll) = (max, scroll);
        let saved = self.clip_begin(view);
        self.body(lx, top - scroll, w);
        self.clip_end(saved);
    }

    fn popup(&mut self) {
        let s = self.s;
        if let Some(p) = &s.popup {
            self.draw_popup(p);
        }
    }

    fn draw(&mut self, maximized: bool) {
        let (c, w, h, lay) = (self.c, self.w, self.h, self.lay);
        self.fill(0, 0, w, h, c.surface_container);
        self.chrome();
        self.rail_bg = c.surface_container;
        if lay.rail_w > 0 {
            self.rail(lay.app_top, lay.h - lay.app_top, false);
        }
        (self.geo.content, self.geo.caption, self.geo.compact) = ([lay.rail_w, lay.app_top, w, lay.h], [lay.h0, lay.cap_x], lay.compact);
        let saved = self.clip_begin([lay.rail_w, 0, w, lay.h]);
        self.page();
        if let Some(b) = lay.implicit_bar() {
            self.bar_start(b);
        }
        self.clip_end(saved);
        if self.s.modal && lay.rail == RailMode::Modal {
            let top = lay.app_top;
            self.layer = 1;
            self.hit(SCRIM, 0, top, w, lay.h - top);
            self.shade(0, top, w, lay.h - top, 0, 82);
            self.rail(top, lay.h - top, true);
            self.layer = 0;
        }
        self.caption();
        self.popup();
        if !maximized {
            self.cv.outline([0, 0, w, h], c.outline);
        }
    }
}

/// The screen declared in the scaffold: one pane and the title appbar (breadcrumb and the actions of the page).
fn scaffold(s: &State, k: &Tokens, w: i32, h: i32) -> Layout {
    let panes = [PaneDecl { background: Bg::Transparent, fr: 1 }];
    let head = BarDecl { h: k.field.max(k.title + 4 + k.small) + k.pad, ..BarDecl::default() };
    let bars = [head];
    let cfg = Config {
        titlebar: s.titlebar,
        menus: false,
        rail: if s.rail_open { RailMode::Expanded } else { RailMode::Normal },
        rail_bg: Bg::Transparent,
        spacing: k.margin,
        bar_h: k.btn + 16,
        title_h: TITLE_H,
        menu_h: k.bar,
        rail_w: [k.rail, k.rail_open],
        panes: &panes,
        bars: &bars,
        active: 0,
        compact_below: NARROW,
    };
    layout::layout(&cfg, w, h)
}

impl ConfigApp {
    pub fn new(host: &mut dyn Host, style: usize) -> ConfigApp {
        ConfigApp::with_theme(host, style, ThemeChoice::Material)
    }

    /// With the drop-downs and the menus drawn by the theme of `choice`.
    pub fn with_theme(host: &mut dyn Host, style: usize, choice: ThemeChoice) -> ConfigApp {
        let style = style.min(2);
        let mut conf = Conf::new();
        for (k, v) in [("tema", "host"), ("moldura", "host"), ("controles", "plataforma"), ("fontes", "host"), ("cores", "host"), ("escala", "host")] {
            conf.push((Level::General, "", k, v));
        }
        conf.push((Level::Platform, "w311", "fontes", "original"));
        conf.push((Level::Box, "w311", "moldura", "311"));
        conf.push((Level::Box, "jogos", "cores", "256"));
        conf.push((Level::Box, "jogos", "tema", "claro"));
        let s = State {
            style,
            dark: false,
            titlebar: TitleBar::Separate,
            rail_open: true,
            page: Page::Boxes,
            folder: None,
            order: Order::Space,
            conf,
            scroll: 0,
            open: [true, false],
            popup: None,
            modal: false,
        };
        let (fonts, host_colors) = (fonts(host, &STYLES[style]), host.system_colors());
        let m = Measures { style, dark: false, scheme: SCHEMES[0][1][0], host_colors, label_h: fonts.ui1.height, small_h: fonts.small.height };
        let theme = resolve(choice, host, &m);
        ConfigApp {
            s,
            fonts,
            x: extra(host, &STYLES[style]),
            host_colors,
            regions: Vec::new(),
            hover: None,
            down: None,
            geo: Geo::default(),
            logging: false,
            texts: Vec::new(),
            theme,
            choice,
            theme_key: (style, false),
        }
    }

    fn measures(&self) -> Measures {
        let s = &self.s;
        Measures { style: s.style, dark: s.dark, scheme: SCHEMES[0][1][s.dark as usize], host_colors: self.host_colors, label_h: self.fonts.ui1.height, small_h: self.fonts.small.height }
    }

    /// Builds the theme again if the style or the light/dark mode changed since it was made (the host theme's images
    /// are made for one scheme). The shots call it after changing `s.dark`; `mouse` calls it too.
    pub fn sync(&mut self, host: &mut dyn Host) {
        if self.theme_key != (self.s.style, self.s.dark) {
            self.theme = resolve(self.choice, host, &self.measures());
            self.theme_key = (self.s.style, self.s.dark);
        }
    }

    /// Which theme paints the drop-downs and the menus now ("material", "winui", "classico").
    pub fn theme_name(&self) -> &'static str {
        self.theme.name()
    }

    /// Changes a setting of the appearance page that is open, as its drop-down would (for the shots).
    pub fn set(&mut self, k: &'static str, v: &'static str) {
        if let Some((l, id)) = self.s.look() {
            conf_set(&mut self.s.conf, l, id, k, v);
        }
    }

    /// Goes to a page (for the shots).
    pub fn goto(&mut self, page: Page) {
        self.s.page = page;
        self.s.scroll = 0;
        self.s.popup = None;
        self.s.modal = false;
    }

    /// Opens a box, by its id, at a section.
    pub fn goto_box(&mut self, id: &str, sub: Option<Sub>) {
        self.goto(Page::Box(box_index(id), sub));
    }

    /// Did the last full painting draw this text (the parts of it that are visible)? Needs `logging`.
    pub fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|t| t.contains(text))
    }

    /// A line that tells the state, for the report of the tests.
    pub fn describe(&self) -> String {
        let s = &self.s;
        let mut t = match s.page {
            Page::Boxes => String::from("boxes"),
            Page::Box(i, sub) => cat(&["box ", BOXES[i].id, sub.map_or("", |_| " (secao aberta)")]),
            Page::Config(c) => cat(&["configuracoes", if c.is_some() { " (pagina aberta)" } else { "" }]),
        };
        t.push_str(&cat(&[", pasta ", &s.folder.map_or(String::from("todas"), |f| num(f as u32)), ", menu ", if s.popup.is_some() { "aberto" } else { "fechado" }, ", tema da box w311 "]));
        t.push_str(effective(&s.conf, Level::Box, "w311", "tema").0);
        t
    }

    /// Where a spot of the screen is, by the last painting (the middle of the region).
    pub fn spot(&self, spot: Spot) -> Option<(i32, i32)> {
        let id = match spot {
            Spot::NavSettings => NAV_CFG,
            Spot::NavBoxes => NAV,
            Spot::RailToggle => {
                if self.regions.iter().any(|r| r.id == RAIL_MENU) {
                    RAIL_MENU
                } else {
                    TOP_MENU
                }
            }
            Spot::Folder => FOLDER,
            Spot::UsageMore => USAGE_MORE,
            Spot::TitleMore => TITLE_MORE,
            Spot::BoxRow(i) => BOX_ROW + i as Id,
            Spot::BoxMore(i) => BOX_MORE + i as Id,
            Spot::Crumb => CRUMB,
            Spot::Section(i) => SECTION + i as Id,
            Spot::Expander(i) => EXPANDER + i as Id,
            Spot::Select(i) => SET + i as Id,
            Spot::InheritAll => INHERIT_ALL,
            Spot::CfgRow(i) => CFG_ROW + i as Id,
            Spot::Item(i) => ITEM + i as Id,
            Spot::Button(i) => BUTTON + i as Id,
            Spot::Content => {
                let c = self.geo.content;
                return Some(((c[0] + c[2]) / 2, (c[1] + c[3]) / 2));
            }
        };
        let r = self.regions.iter().rev().find(|r| r.id == id)?;
        // the middle of the visible part
        let v = cut(r.r, r.clip);
        (v[0] < v[2] && v[1] < v[3]).then_some(((v[0] + v[2]) / 2, (v[1] + v[3]) / 2))
    }

    fn over(&self) -> bool {
        self.s.popup.is_some() || self.s.modal
    }

    fn region_at(&self, x: i32, y: i32) -> Option<&Region> {
        let over = self.over();
        self.regions.iter().rev().find(|r| inside(r.r, x, y) && inside(r.clip, x, y) && !(over && r.layer == 0))
    }

    fn rect_of(&self, id: Id) -> Option<Rect> {
        self.regions.iter().rev().find(|r| r.id == id).map(|r| r.r)
    }

    /// What to repaint when the region changes state: it, with room for the state layer.
    fn area_of(&self, id: Option<Id>) -> Option<Rect> {
        let r = self.regions.iter().rev().find(|r| Some(r.id) == id)?;
        let a = cut([r.r[0] - 10, r.r[1] - 10, r.r[2] + 10, r.r[3] + 10], r.clip);
        (a[0] < a[2] && a[1] < a[3]).then_some(a)
    }

    /// Opens the menu of the owner under its region. `current` is the chosen option, drawn with the check.
    fn open_list(&mut self, owner: Id, entries: Vec<Entry>, current: Option<usize>, place: Place) {
        let r = self.rect_of(owner).unwrap_or_default();
        let (x, right, w, min_w) = match place {
            Place::Under(min) => (r[0], false, 0, min),
            Place::Same => (r[0], false, r[2] - r[0], 0),
            Place::Menu => (r[2], true, 0, 300),
        };
        let (mut items, mut acts) = (Vec::new(), Vec::new());
        for (i, (mut it, act)) in entries.into_iter().enumerate() {
            it.value = i as u32;
            items.push(it);
            acts.push(act);
        }
        self.s.popup = Some(Popup { menu: Menu::new(At { x, y: r[3] + 2, right, w, min_w }, items, current), owner, acts });
    }

    fn item(label: &str, act: Act) -> Entry {
        (Item::new(label, 0), act)
    }

    fn disabled(label: &str) -> Entry {
        (Item::disabled(label), Act::None)
    }

    fn separator() -> Entry {
        (Item::separator(), Act::None)
    }

    fn caption(label: &str) -> Entry {
        (Item::caption(label), Act::None)
    }

    fn open_setting(&mut self, i: usize) {
        let Some((level, id)) = self.s.look() else { return };
        let a = &SETTINGS[i];
        let plat = level_plat(level, id);
        let (v, from) = effective(&self.s.conf, level, id, a.k);
        let here = level != Level::General && from == level;
        let mut items = Vec::new();
        let mut selected = None;
        if level != Level::General {
            items.push(Self::item(&cat(&["Herdar (", &inherited_label(&self.s.conf, level, id, a.k), ")"]), Act::Set(i, "herdar")));
            if !here {
                selected = Some(0);
            }
        }
        for (ov, _) in a.op {
            if (here || level == Level::General) && *ov == v {
                selected = Some(items.len());
            }
            items.push(Self::item(&label(a.k, ov, plat), Act::Set(i, ov)));
        }
        self.open_list(SET + i as Id, items, selected, Place::Same);
    }

    /// The menu of a box (the row "···" and the one of the box title).
    fn box_menu(&mut self, owner: Id, bi: usize) {
        let mut items = alloc::vec![Self::item(&cat(&["Mostrar no ", FILE_MANAGER]), Act::None), Self::separator(), Self::disabled("Exportar (.ubox)..."), Self::disabled("Duplicar"), Self::separator(), Self::caption("Mover para")];
        for (i, f) in FOLDERS.iter().enumerate() {
            if i != BOXES[bi].folder {
                let mut e = Self::disabled(f.name);
                e.0.sub = String::from(VOLUMES[f.vol].name);
                items.push(e);
            }
        }
        self.open_list(owner, items, None, Place::Menu);
    }

    fn usage_menu(&mut self) {
        let mut items = alloc::vec![Self::item(&cat(&["Recolher layers sem uso (volta ", &fmt(STORE_UNUSED), ")"]), Act::None), Self::separator()];
        if self.s.folder.is_some() {
            items.push(Self::item(&cat(&["Mostrar a pasta no ", FILE_MANAGER]), Act::None));
        }
        items.push(Self::disabled("Acrescentar uma pasta de trabalho..."));
        self.open_list(USAGE_MORE, items, None, Place::Menu);
    }

    fn act(&mut self, act: Act) {
        let s = &mut self.s;
        match act {
            Act::None => {}
            Act::Folder(f) => (s.folder, s.scroll) = (f, 0),
            Act::Order(o) => (s.order, s.scroll) = (o, 0),
            Act::Set(i, v) => {
                if let Some((l, id)) = s.look() {
                    conf_set(&mut s.conf, l, id, SETTINGS[i].k, v);
                }
            }
        }
    }

    /// A click on the region. Returns the command for the host and whether only the region itself changed.
    fn click(&mut self, id: Id) -> (Command, bool) {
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
            NAV => self.goto(Page::Boxes),
            NAV_BOX => {
                if let Page::Box(i, _) = self.s.page {
                    self.goto(Page::Box(i, None));
                }
            }
            NAV_CFG => self.goto(Page::Config(None)),
            FOLDER => {
                let mut items = alloc::vec![Self::item("Todas as pastas de trabalho", Act::Folder(None))];
                for (i, f) in FOLDERS.iter().enumerate() {
                    items.push(Self::item(&cat(&[f.name, " \u{b7} ", VOLUMES[f.vol].name]), Act::Folder(Some(i))));
                }
                let sel = self.s.folder.map_or(0, |f| f + 1);
                self.open_list(FOLDER, items, Some(sel), Place::Under(320));
            }
            ORDER => {
                let items = alloc::vec![Self::item("Espa\u{e7}o em disco", Act::Order(Order::Space)), Self::item("Nome", Act::Order(Order::Name)), Self::item("\u{da}ltimo uso", Act::Order(Order::Use))];
                let sel = self.s.order as usize;
                self.open_list(ORDER, items, Some(sel), Place::Under(200));
            }
            USAGE_MORE => self.usage_menu(),
            TITLE_MORE => {
                if let Page::Box(i, _) = self.s.page {
                    self.box_menu(TITLE_MORE, i);
                }
            }
            CRUMB => {
                let back = match self.s.page {
                    Page::Box(i, Some(_)) => Page::Box(i, None),
                    Page::Config(Some(_)) => Page::Config(None),
                    _ => Page::Boxes,
                };
                self.goto(back);
            }
            INHERIT_ALL => {
                if let Some((l, i)) = self.s.look() {
                    self.s.conf.retain(|e| !(e.0 == l && e.1 == i));
                }
            }
            ALL_ROW => self.goto(Page::Config(Some(Cfg::General))),
            CFG_ROW => self.goto(Page::Config(Some(Cfg::General))),
            _ if id == CFG_ROW + 1 => self.goto(Page::Config(Some(Cfg::Folders))),
            _ if (EXPANDER..EXPANDER + 2).contains(&id) => self.s.open[n(EXPANDER)] = !self.s.open[n(EXPANDER)],
            _ if (SECTION..SECTION + 6).contains(&id) => {
                if let Page::Box(i, None) = self.s.page {
                    self.goto(Page::Box(i, Some(Sub::ALL[n(SECTION)])));
                }
            }
            _ if (SET..SET + 6).contains(&id) => self.open_setting(n(SET)),
            _ if (INHERIT..INHERIT + 6).contains(&id) => {
                if let Some((l, i)) = self.s.look() {
                    conf_set(&mut self.s.conf, l, i, SETTINGS[n(INHERIT)].k, "herdar");
                }
            }
            _ if (PLAT_ROW..PLAT_ROW + 4).contains(&id) => self.goto(Page::Config(Some(Cfg::Platform(n(PLAT_ROW))))),
            _ if (BOX_ROW..BOX_ROW + 20).contains(&id) => self.goto(Page::Box(n(BOX_ROW), None)),
            _ if (BOX_MORE..BOX_MORE + 20).contains(&id) => self.box_menu(id, n(BOX_MORE)),
            _ if id >= ITEM => {
                if let Some(p) = self.s.popup.take()
                    && let Some(v) = p.menu.value(n(ITEM))
                    && let Some(act) = p.acts.get(v as usize)
                {
                    self.act(*act);
                }
            }
            // no action in the prototype (create, add, disabled buttons): only the pressed state changed
            _ => local = true,
        }
        (Command::None, local)
    }

    fn whole() -> Reply {
        Reply { repaint: true, ..Reply::default() }
    }

    fn areas(list: [Option<Rect>; 2]) -> Reply {
        let areas: Vec<Rect> = list.into_iter().flatten().collect();
        Reply { repaint: !areas.is_empty(), areas, ..Reply::default() }
    }

    fn scroll_by(&mut self, notches: i32) -> Reply {
        let to = (self.geo.scroll - notches * 48).clamp(0, self.geo.scroll_max);
        if to == self.geo.scroll {
            return Reply::default();
        }
        self.s.scroll = to;
        Reply { repaint: true, areas: alloc::vec![self.geo.content], ..Reply::default() }
    }
}

impl App for ConfigApp {
    fn title(&self) -> &str {
        "UniversalBox"
    }

    fn part(&mut self, win: Window, x: i32, y: i32) -> Part {
        if !win.maximized {
            // the width of the resize border: our choice this round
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
        let [h0, cap_x] = self.geo.caption;
        if y < h0 && x < cap_x && !self.over() && self.region_at(x, y).is_none() { Part::Caption } else { Part::Client }
    }

    fn mouse(&mut self, host: &mut dyn Host, _win: Window, kind: Mouse, x: i32, y: i32) -> Reply {
        self.sync(host);
        match kind {
            Mouse::Move => {
                let id = self.region_at(x, y).map(|r| r.id);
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
                if id.is_none() && self.over() {
                    self.s.popup = None;
                    self.s.modal = false;
                    return Self::whole();
                }
                let old = self.hover;
                (self.down, self.hover) = (id, id);
                Self::areas([self.area_of(id), self.area_of(old).filter(|_| old != id)])
            }
            Mouse::Up => {
                let id = self.region_at(x, y).map(|r| r.id);
                let was = self.down.take();
                self.hover = id;
                if was.is_none() || id != was {
                    return Self::areas([self.area_of(was), self.area_of(id)]);
                }
                let area = self.area_of(id);
                let (command, local) = self.click(id.unwrap_or(0));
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
        self.scroll_by(notches)
    }

    fn key(&mut self, _win: Window, key: Key) -> Reply {
        // open menu: the arrows go through the items that can be chosen, Enter chooses, Esc closes
        if let Some(p) = &mut self.s.popup {
            match p.menu.key(key) {
                menu::Outcome::Moved => {}
                menu::Outcome::Picked(value) => {
                    let act = value.and_then(|v| p.acts.get(v as usize)).copied();
                    self.s.popup = None;
                    if let Some(act) = act {
                        self.act(act);
                    }
                }
                menu::Outcome::Closed => self.s.popup = None,
            }
            return Self::whole();
        }
        match key {
            Key::Up => self.scroll_by(1),
            Key::Down => self.scroll_by(-1),
            Key::Escape if self.s.modal => {
                self.s.modal = false;
                Self::whole()
            }
            _ => Reply::default(),
        }
    }

    fn activate(&mut self, _win: Window, _active: bool) -> Reply {
        Reply::default()
    }

    fn paint(&mut self, cv: &mut Canvas, win: Window) {
        self.regions.clear();
        if self.theme_key != (self.s.style, self.s.dark)
            && let Some(t) = resolve_without_host(self.choice, &self.measures())
        {
            // a theme that needs no host is rebuilt here; the host theme waits for `sync`
            (self.theme, self.theme_key) = (t, (self.s.style, self.s.dark));
        }
        if win.w >= NARROW {
            self.s.modal = false;
        }
        // only a painting of the whole window keeps the texts it drew
        let full = cv.clip == [0, 0, win.w, win.h];
        if full {
            self.texts.clear();
        }
        let s = &self.s;
        let k = &STYLES[s.style];
        let lay = scaffold(s, k, win.w, win.h);
        let c = SCHEMES[0][1][s.dark as usize];
        let mut p = P {
            cv,
            k,
            // the blue test colour, by the colour calculation of Material (`lite_colors`)
            c,
            f: &self.fonts,
            x: &self.x,
            theme: &*self.theme,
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
            measuring: false,
            geo: self.geo,
            host_colors: self.host_colors,
            card: card_metrics(k, &c),
            texts: if self.logging && full { Some(&mut self.texts) } else { None },
        };
        p.draw(win.maximized);
        self.geo = p.geo;
        // a scroll asked beyond what exists stays at what the painting used (the painting was done with it)
        self.s.scroll = self.geo.scroll;
    }
}
