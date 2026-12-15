//! The executable of the UniversalBox configurator made in universal-ui (see `configurator.rs`).
//!
//!   configurator.exe [m3|lite|denso] [escuro] [unificada] [nativo[:classico]] [/drag]   opens the window (default:
//!                                       lite, light, separate title bar, Material drop-downs and menus; `nativo`: the host's)
//!   configurator.exe /shot              no window: CFG-<n>.BMP, the screens in several states, and CFG.TXT with the times
//!   configurator.exe /shot N            only screen N and no timing: the embedded 9x of Rust-DOS stops a program that
//!                                       runs too long without going back to the message loop, so it runs one at a time
//!   configurator.exe /test [nativo[:classico]]   the message loop with the window off screen: CFG-T.TXT and CFG-T<n>.BMP
//!   configurator.exe /probe             no window: CFG-P.TXT and CFG-P<n>.BMP, what the host paints for the menu parts
//!
//! The steps of the tests and the shots say where to click by a `Spot` (a region of the screen), not by
//! coordinates: the position comes from the last painting.
#![no_std]
#![no_main]
extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use uui_poc_janela::app::{App, Key, Key as K, Mouse, Reply, Window};
use uui_poc_janela::configurator::{Cfg, ConfigApp, Page, Spot, Sub};
use uui_poc_janela::layout::TitleBar;
use uui_poc_janela::rt::{bmp, number};
use uui_poc_janela::theme_choice::ThemeChoice;
use uui_poc_janela::win32::{self, Win32};

const SIZE: [i32; 2] = [1180, 760];

#[derive(Clone, Copy)]
enum Step {
    Click(Spot),
    Move(Spot),
    Key(Key),
    Wheel(Spot, i32),
    /// Compares what the host shows with the window painted whole (only in /test).
    Check(usize),
    /// The last painting must have drawn this text (only in /test, on the rehearsed copy).
    Expect(&'static str),
    /// The last painting must not have drawn this text.
    Gone(&'static str),
}

/// A step with its coordinates already.
enum Ev {
    Mouse(Mouse, i32, i32),
    Key(Key),
    Wheel(i32, i32, i32),
    /// The comparison, with the image of the rehearsed copy at that point.
    Check(usize, Vec<u32>),
}

fn redraw(app: &mut ConfigApp, pixels: &mut Vec<u32>, w: i32, h: i32, reply: &Reply) {
    if reply.repaint {
        win32::render(app, pixels, w, h, false);
    }
}

/// Does the steps straight on the application (no window), painting after each, and returns the events with the
/// coordinates each step used. `missing` gets the places that were not on the screen; `notes` the result of the
/// expected texts.
fn rehearse(app: &mut ConfigApp, pixels: &mut Vec<u32>, w: i32, h: i32, steps: &[Step], missing: &mut String, notes: &mut String) -> Vec<Ev> {
    let win = Window { w, h, maximized: false };
    let mut out = Vec::new();
    win32::render(app, pixels, w, h, false);
    for (n, step) in steps.iter().enumerate() {
        let at = |app: &ConfigApp, spot: Spot, missing: &mut String| {
            let p = app.spot(spot);
            if p.is_none() {
                missing.push_str("sem lugar na tela: o passo ");
                number(missing, n as u32);
                missing.push_str(" (contando do 0)\r\n");
            }
            p
        };
        match *step {
            Step::Click(spot) => {
                let Some((x, y)) = at(app, spot, missing) else { continue };
                for kind in [Mouse::Move, Mouse::Down, Mouse::Up] {
                    let reply = app.mouse(&mut Win32, win, kind, x, y);
                    redraw(app, pixels, w, h, &reply);
                    out.push(Ev::Mouse(kind, x, y));
                }
            }
            Step::Move(spot) => {
                let Some((x, y)) = at(app, spot, missing) else { continue };
                let reply = app.mouse(&mut Win32, win, Mouse::Move, x, y);
                redraw(app, pixels, w, h, &reply);
                out.push(Ev::Mouse(Mouse::Move, x, y));
            }
            Step::Key(key) => {
                let reply = app.key(win, key);
                redraw(app, pixels, w, h, &reply);
                out.push(Ev::Key(key));
            }
            Step::Wheel(spot, n) => {
                let Some((x, y)) = at(app, spot, missing) else { continue };
                let reply = app.wheel(win, x, y, n);
                redraw(app, pixels, w, h, &reply);
                out.push(Ev::Wheel(x, y, n));
            }
            Step::Check(i) => {
                // the rehearsed copy, to compare with the window at the same point
                win32::render(app, pixels, w, h, false);
                out.push(Ev::Check(i, pixels.clone()));
            }
            Step::Expect(text) | Step::Gone(text) => {
                win32::render(app, pixels, w, h, false);
                let want = matches!(step, Step::Expect(_));
                let ok = app.shows(text) == want;
                notes.push_str("passo ");
                number(notes, n as u32);
                notes.push_str(if want { ": mostra \"" } else { ": nao mostra \"" });
                notes.push_str(text);
                notes.push_str(if ok { "\": ok\r\n" } else { "\": FALHOU\r\n" });
            }
        }
    }
    out
}

struct Shots {
    pixels: Vec<u32>,
    n: u32,
    missing: String,
    /// `/shot N`: write only screen N
    only: Option<u32>,
}

impl Shots {
    fn take(&mut self, app: &mut ConfigApp, w: i32, h: i32, steps: &[Step]) {
        let mut notes = String::new();
        rehearse(app, &mut self.pixels, w, h, steps, &mut self.missing, &mut notes);
        self.n += 1;
        if self.only.is_some_and(|only| only != self.n) {
            return;
        }
        win32::render(app, &mut self.pixels, w, h, false);
        let mut name = String::from("CFG-");
        number(&mut name, self.n);
        name.push_str(".BMP\0");
        win32::write_file(name.as_bytes(), &bmp(&self.pixels, w, h));
    }

    /// A screen of its own: `build` makes its app and `steps` are taken on it, only if it is the one asked for (a screen
    /// that is not does not even build its app, which for the host theme is the slow part).
    fn screen(&mut self, w: i32, h: i32, steps: &[Step], build: impl FnOnce() -> Box<ConfigApp>) {
        self.n += 1;
        if self.only.is_some_and(|only| only != self.n) {
            return;
        }
        let mut app = build();
        let mut notes = String::new();
        rehearse(&mut app, &mut self.pixels, w, h, steps, &mut self.missing, &mut notes);
        win32::render(&mut *app, &mut self.pixels, w, h, false);
        let mut name = String::from("CFG-");
        number(&mut name, self.n);
        name.push_str(".BMP\0");
        win32::write_file(name.as_bytes(), &bmp(&self.pixels, w, h));
    }
}

/// A configurator for a self-contained screen: its own theme (and scheme), built here, on the boxes page or on the
/// appearance page of a box.
fn config(choice: ThemeChoice, style: usize, dark: bool, look: bool) -> Box<ConfigApp> {
    let mut app = Box::new(ConfigApp::with_theme(&mut Win32, style, choice));
    app.s.dark = dark;
    app.sync(&mut Win32);
    if look {
        app.goto_box("w311", Some(Sub::Look));
    }
    app
}

/// The screens 26 onwards: the drop-down and the menu in each theme. Each has its own app and its own steps, so
/// `/shot N` runs only screen N (the embedded 9x of Rust-DOS reaches any of them cheaply).
fn shots_new(sh: &mut Shots) {
    use Step::*;
    let (w, h) = (SIZE[0], SIZE[1]);
    let winui = ThemeChoice::Host { force_classic: false };
    let classic = ThemeChoice::Host { force_classic: true };
    let material = ThemeChoice::Material;
    let folder = [Click(Spot::Folder), Move(Spot::Item(1))];
    let row = [Click(Spot::BoxMore(0)), Move(Spot::Item(0))];
    let field = [Move(Spot::Select(1))];
    // 26-27: Material (the Lite style), light: the folder drop-down and the menu of a row
    sh.screen(w, h, &folder, || config(material, 1, false, false));
    sh.screen(w, h, &row, || config(material, 1, false, false));
    // 28-29: Material, dark
    sh.screen(w, h, &folder, || config(material, 1, true, false));
    sh.screen(w, h, &row, || config(material, 1, true, false));
    // 30: the Material 3 reference (the numbers of u-menu / u-select): the folder drop-down
    sh.screen(w, h, &folder, || config(material, 0, false, false));
    // 31-32: the host theme, WinUI 3 (falls back to the classic one when the host cannot paint it)
    sh.screen(w, h, &folder, || config(winui, 1, false, false));
    sh.screen(w, h, &row, || config(winui, 1, false, false));
    // 33-34: the host theme, classic (forced)
    sh.screen(w, h, &folder, || config(classic, 1, false, false));
    sh.screen(w, h, &row, || config(classic, 1, false, false));
    // 35-36: the closed drop-down of the appearance page, with the mouse over one: WinUI and classic
    sh.screen(w, h, &field, || config(winui, 1, false, true));
    sh.screen(w, h, &field, || config(classic, 1, false, true));
    // 37: WinUI, dark: the folder drop-down
    sh.screen(w, h, &folder, || config(winui, 1, true, false));
}

/// The number after `/shot`, if any.
fn shot_only(args: &str) -> Option<u32> {
    let rest = &args[args.find("/shot")? + 5..];
    let digits: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// The screens 1 to 25.
fn shots_old(sh: &mut Shots, report: &mut String, only: Option<u32>) {
    use Step::*;
    let (w, h) = (SIZE[0], SIZE[1]);
    // the times: build the fonts and paint each screen whole
    let start = win32::ticks();
    let mut app = Box::new(ConfigApp::new(&mut Win32, 1));
    report.push_str("lite: fontes ");
    number(report, win32::ticks().wrapping_sub(start));
    // skipped by `/shot N`: too long for the embedded 9x of Rust-DOS
    if only.is_none() {
        for (page, label) in [(Page::Boxes, " ms; pintar a janela inteira (1180 x 760): boxes "), (Page::Box(0, Some(Sub::Look)), " us, aparencia da box ")] {
            app.goto(page);
            win32::render(&mut *app, &mut sh.pixels, w, h, false);
            report.push_str(label);
            const TIMES: u32 = 40;
            let start = win32::ticks();
            for _ in 0..TIMES {
                win32::render(&mut *app, &mut sh.pixels, w, h, false);
            }
            number(report, win32::ticks().wrapping_sub(start) * 1000 / TIMES);
        }
        report.push_str(" us\r\n");
    }

    // 1-2: the boxes, all the working folders, light and dark
    *app = ConfigApp::new(&mut Win32, 1);
    sh.take(&mut app, w, h, &[Move(Spot::BoxRow(3))]);
    app.s.dark = true;
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 3: the folder "Boxes do projeto" (shows "Demais boxes"), light
    app.s.dark = false;
    sh.take(&mut app, w, h, &[Click(Spot::Folder), Click(Spot::Item(1)), Move(Spot::Content)]);
    // 4: the menu of the usage bar
    sh.take(&mut app, w, h, &[Click(Spot::UsageMore), Move(Spot::Item(0))]);
    // 5: the menu of a row
    sh.take(&mut app, w, h, &[Key(K::Escape), Click(Spot::BoxMore(0)), Move(Spot::Item(0))]);
    // 6-7: the box page office-97, and the menu of its title
    *app = ConfigApp::new(&mut Win32, 1);
    app.goto_box("office", None);
    sh.take(&mut app, w, h, &[Move(Spot::Section(4))]);
    sh.take(&mut app, w, h, &[Click(Spot::TitleMore), Move(Spot::Item(0))]);
    // 8: the mapped apps of office-97
    app.goto_box("office", Some(Sub::Apps));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 9-11: space (w311), layers (w311), advanced (office-97)
    app.goto_box("w311", Some(Sub::Space));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    app.goto_box("w311", Some(Sub::Layers));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    app.goto_box("office", Some(Sub::Advanced));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 12: the appearance of the box w311, the frames expander open, a drop-down open
    app.goto_box("w311", Some(Sub::Look));
    sh.take(&mut app, w, h, &[Click(Spot::Select(2)), Move(Spot::Item(3))]);
    // 13: the appearance of all the boxes
    app.goto(Page::Config(Some(Cfg::General)));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 14: utilitarios-mac: "Nao se aplica"
    app.goto_box("mac", Some(Sub::Look));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 15: jogos-98: 256 colours, the preview reduced to the cube of 6 levels
    app.goto_box("jogos", Some(Sub::Look));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 16: office-97 in 16 colours: the preview reduced to the VGA palette
    app.goto_box("office", Some(Sub::Look));
    app.set("cores", "16");
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 17-18: the permissions of office-97, and the empty list of apps of linux-test
    app.goto_box("office", Some(Sub::Perm));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    app.goto_box("linux-test", Some(Sub::Apps));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 19-20: Settings, and the working folders
    app.goto(Page::Config(None));
    sh.take(&mut app, w, h, &[Move(Spot::CfgRow(0))]);
    app.goto(Page::Config(Some(Cfg::Folders)));
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 21-22: Material 3 reference and superdense
    *app = ConfigApp::new(&mut Win32, 0);
    app.goto_box("w311", None);
    sh.take(&mut app, w, h, &[Move(Spot::Section(0))]);
    *app = ConfigApp::new(&mut Win32, 2);
    sh.take(&mut app, w, h, &[Move(Spot::Content)]);
    // 23-24: a narrow window: the rail becomes a modal and the toggle goes to the appbar
    *app = ConfigApp::new(&mut Win32, 1);
    sh.take(&mut app, 560, 720, &[]);
    sh.take(&mut app, 560, 720, &[Click(Spot::RailToggle)]);
    // 25: the unified title bar, dark, the appearance of a box
    *app = ConfigApp::new(&mut Win32, 1);
    (app.s.titlebar, app.s.dark) = (TitleBar::Unified, true);
    app.goto_box("office", Some(Sub::Look));
    sh.take(&mut app, w, h, &[Click(Spot::Select(0)), Click(Spot::Item(3)), Move(Spot::Content)]);
}

fn shots(only: Option<u32>) {
    let mut sh = Shots { pixels: Vec::new(), n: 0, missing: String::new(), only };
    let mut report = String::new();
    // the 25 screens of the first rounds: untouched, and skipped when `/shot N` asks for a later one
    if only.is_none_or(|o| o <= 25) {
        shots_old(&mut sh, &mut report, only);
    } else {
        sh.n = 25;
    }
    shots_new(&mut sh);
    report.push_str(if sh.missing.is_empty() { "todos os lugares dos passos estavam na tela\r\n" } else { &sh.missing });
    win32::write_file(b"CFG.TXT\0", report.as_bytes());
}

/// The script of /test. Each `Check` compares what the partial repaints left in the window with the window painted
/// whole, and the window with the rehearsed copy.
const TEST_STEPS: &[Step] = {
    use Step::*;
    &[
        // boxes: the mouse over rows, the working folder chosen in the drop-down
        Move(Spot::BoxRow(3)),
        Move(Spot::BoxMore(3)),
        Wheel(Spot::Content, -3),
        Move(Spot::BoxRow(6)),
        Wheel(Spot::Content, 3),
        Check(0),
        Click(Spot::Folder),
        Move(Spot::Item(1)),
        Click(Spot::Item(1)),
        Expect("DEMAIS BOXES"),
        Expect("Boxes do projeto"),
        Move(Spot::Content),
        Check(1),
        // the usage-bar menu, opened and closed
        Click(Spot::UsageMore),
        Expect("Recolher layers sem uso"),
        Expect("Mostrar a pasta no Explorer"),
        Check(2),
        Key(K::Escape),
        Gone("Recolher layers sem uso"),
        Check(3),
        // the menu of a row, opened and closed
        Click(Spot::BoxMore(0)),
        Expect("Mover para"),
        Key(K::Down),
        Key(K::Down),
        Check(4),
        Key(K::Escape),
        Gone("Mover para"),
        Check(5),
        // a box opened by its row, its title menu
        Click(Spot::BoxRow(0)),
        Expect("Apps mapeados"),
        Expect("Permiss\u{f5}es"),
        Move(Spot::Section(2)),
        Check(6),
        Click(Spot::TitleMore),
        Expect("Mover para"),
        Key(K::Escape),
        Check(7),
        // the Advanced page: each button has its own hover
        Click(Spot::Section(5)),
        Expect("Boxfile"),
        Move(Spot::Button(0)),
        Check(15),
        Move(Spot::Button(1)),
        Check(16),
        Move(Spot::Button(2)),
        Check(17),
        Click(Spot::Crumb),
        // the appearance: the frames expander collapsed and expanded, the theme changed, "Herdar tudo"
        Click(Spot::Section(4)),
        Expect("Molduras e controles"),
        Expect("Moldura das janelas"),
        Expect("Herdado de todas as boxes"),
        Move(Spot::Select(0)),
        Check(8),
        Click(Spot::Expander(0)),
        Gone("Moldura das janelas"),
        Check(9),
        Click(Spot::Expander(0)),
        Expect("Moldura das janelas"),
        Check(10),
        Click(Spot::Select(0)),
        Move(Spot::Item(3)),
        Click(Spot::Item(3)),
        Expect("Mudado nesta box"),
        Move(Spot::Content),
        Check(11),
        Click(Spot::InheritAll),
        Gone("Mudado nesta box"),
        Expect("Herdado de"),
        Check(12),
        // back by the breadcrumb: the box, then the boxes
        Click(Spot::Crumb),
        Expect("Apar"),
        Click(Spot::Crumb),
        Expect("Criar box"),
        Check(13),
        // Settings, the working folders
        Click(Spot::NavSettings),
        Click(Spot::CfgRow(1)),
        Expect("Acrescentar uma pasta de trabalho..."),
        Expect("padr"),
        Move(Spot::Content),
        Check(14),
        // back to the boxes; the keyboard in a menu: Down skips the separator and the disabled item, Enter chooses,
        // Escape closes; and in a drop-down, Enter chooses the next option
        Click(Spot::NavBoxes),
        Expect("Criar box"),
        Click(Spot::UsageMore),
        Key(K::Down),
        Key(K::Down),
        Key(K::Down),
        Check(18),
        Key(K::Enter),
        Gone("Recolher layers sem uso"),
        Check(19),
        Click(Spot::Folder),
        Key(K::Down),
        Key(K::Enter),
        Expect("Jogos antigos"),
        Check(20),
        Click(Spot::UsageMore),
        Key(K::Escape),
        Gone("Recolher layers sem uso"),
        Check(21),
    ]
};

/// The real message loop, with the window off screen: the steps are rehearsed on a copy of the application (to know
/// where each place is) and repeated in the window; at the check points, what the partial repaints left in the window
/// has to equal the window painted whole.
fn test(choice: ThemeChoice) {
    let steps = TEST_STEPS;
    let (w, h) = (SIZE[0], SIZE[1]);
    let n_checks = steps.iter().filter_map(|s| if let Step::Check(i) = s { Some(*i + 1) } else { None }).max().unwrap_or(0);
    let mut missing = String::new();
    let mut notes = String::new();
    let mut twin = Box::new(ConfigApp::with_theme(&mut Win32, 1, choice));
    twin.logging = true;
    let mut scratch = Vec::new();
    let events = rehearse(&mut twin, &mut scratch, w, h, steps, &mut missing, &mut notes);

    let mut app = Box::new(ConfigApp::with_theme(&mut Win32, 1, choice));
    let (mut wrong, mut apart) = (alloc::vec![u32::MAX; n_checks], alloc::vec![u32::MAX; n_checks]);
    let differ = |win: &mut win32::Scripted| {
        let shown = win.shown();
        let (whole, _, _) = win.picture();
        shown.iter().zip(&whole).filter(|(a, b)| a != b).count() as u32 + shown.len().abs_diff(whole.len()) as u32
    };
    let mut script = |win: &mut win32::Scripted| {
        win.picture();
        win.shown();
        for ev in &events {
            match ev {
                Ev::Mouse(kind, x, y) => win.mouse(*kind, *x, *y),
                Ev::Key(key) => win.key(*key),
                Ev::Wheel(x, y, n) => win.wheel(*x, *y, *n),
                Ev::Check(i, copy) => {
                    wrong[*i] = differ(win);
                    let (pixels, w, h) = win.picture();
                    apart[*i] = pixels.iter().zip(copy).filter(|(a, b)| a != b).count() as u32 + pixels.len().abs_diff(copy.len()) as u32;
                    let mut name = String::from("CFG-T");
                    number(&mut name, *i as u32);
                    name.push_str(".BMP\0");
                    win32::write_file(name.as_bytes(), &bmp(&pixels, w, h));
                }
            }
        }
        let (pixels, w, h) = win.picture();
        win32::write_file(b"CFG-T.BMP\0", &bmp(&pixels, w, h));
        let (x, y) = (w - 10, 10);
        win.click(x, y);
    };
    win32::run(&mut *app, w, h, Some(&mut script));
    let mut report = String::new();
    report.push_str("tema do menu e da lista suspensa: ");
    report.push_str(app.theme_name());
    report.push_str("\r\n");
    for (label, list) in [("pixels errados depois das repinturas parciais (deve ser 0 em todas):", &wrong), ("pixels diferentes entre a janela e a copia ensaiada (deve ser 0 em todas):", &apart)] {
        report.push_str(label);
        for n in list {
            report.push(' ');
            number(&mut report, *n);
        }
        report.push_str("\r\n");
    }
    report.push_str(&notes);
    report.push_str(&missing);
    // the state at the end, equal to the one of the rehearsed copy
    for (label, a) in [("janela: ", &*app), ("copia:  ", &*twin)] {
        report.push_str(label);
        report.push_str(&a.describe());
        report.push_str("\r\n");
    }
    report.push_str("o laco de mensagens terminou\r\n");
    win32::write_file(b"CFG-T.TXT\0", report.as_bytes());
}


/// `/probe`: asks the host's native painter for the candidate menu elements and writes what it paints (CFG-P<n>.BMP,
/// over magenta so the transparent parts show) and CFG-P.TXT (size, centre pixel, the log of the painter). It is the
/// test that says which elements the host theme may use.
fn probe() {
    use uui_poc_janela::app::Host;
    // (XAML of the element without the closing tag, visual state, scale)
    const CANDIDATES: &[(&str, &str)] = &[
        ("<MenuFlyoutPresenter Width='200' Height='120'", ""),
        ("<Border Width='200' Height='120' Background='{ThemeResource SolidBackgroundFillColorQuarternaryBrush}' BorderBrush='{ThemeResource SurfaceStrokeColorFlyoutBrush}' BorderThickness='1' CornerRadius='{ThemeResource OverlayCornerRadius}'", ""),
        ("<MenuFlyoutItem Text='' Width='200'", ""),
        ("<MenuFlyoutItem Text='' Width='200'", "PointerOver"),
        ("<MenuFlyoutItem Text='' Width='200'", "Pressed"),
        ("<MenuFlyoutItem Text='' Width='200'", "Disabled"),
        ("<MenuFlyoutItem Text='' Width='200' IsEnabled='False'", ""),
        ("<ToggleMenuFlyoutItem Text='' Width='200' IsChecked='True'", ""),
        ("<MenuFlyoutSeparator Width='200'", ""),
        ("<ComboBoxItem Width='200'", ""),
        ("<ComboBoxItem Width='200'", "PointerOver"),
        ("<ComboBoxItem Width='200' IsSelected='True'", ""),
    ];
    let mut xaml = String::from("<Canvas xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' Width='900' Height='700' RequestedTheme='Light'>");
    let mut names: Vec<String> = Vec::new();
    for (i, (tag, _)) in CANDIDATES.iter().enumerate() {
        let mut name = String::from("p");
        number(&mut name, i as u32);
        xaml.push_str(tag);
        xaml.push_str(" x:Name='");
        xaml.push_str(&name);
        xaml.push_str("' Canvas.Left='");
        number(&mut xaml, (i % 3) as u32 * 280 + 8);
        xaml.push_str("' Canvas.Top='");
        number(&mut xaml, (i / 3) as u32 * 150 + 8);
        xaml.push_str("'/>");
        names.push(name);
    }
    xaml.push_str("</Canvas>");
    let request: Vec<(&str, &str, u32)> = names.iter().zip(CANDIDATES).map(|(n, c)| (n.as_str(), c.1, 1000)).collect();
    let mut report = String::new();
    let images = Win32.native(&xaml, &request);
    match images {
        None => report.push_str("native: None\r\n"),
        Some(images) => {
            for (i, img) in images.iter().enumerate() {
                report.push_str(CANDIDATES[i].0);
                report.push_str(" [");
                report.push_str(CANDIDATES[i].1);
                report.push_str("] -> ");
                number(&mut report, img.w as u32);
                report.push('x');
                number(&mut report, img.h as u32);
                report.push_str(" centre 0x");
                let c = img.px.get((img.w * (img.h / 2) + img.w / 2) as usize).copied().unwrap_or(0);
                for sh in (0..8).rev() {
                    report.push(b"0123456789ABCDEF"[(c >> (sh * 4) & 15) as usize] as char);
                }
                report.push_str(" corner 0x");
                let c = img.px.first().copied().unwrap_or(0);
                for sh in (0..8).rev() {
                    report.push(b"0123456789ABCDEF"[(c >> (sh * 4) & 15) as usize] as char);
                }
                report.push_str("\r\n");
                let px: Vec<u32> = img.px.iter().map(|&p| {
                    let a = p >> 24;
                    let over = |sh: u32| ((p >> sh & 255) + (if sh == 16 { 255 } else if sh == 8 { 0 } else { 255 }) * (255 - a) / 255).min(255) << sh;
                    over(0) | over(8) | over(16)
                }).collect();
                let mut name = String::from("CFG-P");
                number(&mut name, i as u32);
                name.push_str(".BMP\0");
                win32::write_file(name.as_bytes(), &bmp(&px, img.w, img.h));
            }
        }
    }
    report.push_str(win32::native_log());
    win32::write_file(b"CFG-P.TXT\0", report.as_bytes());
}

#[unsafe(no_mangle)]
pub extern "C" fn entry() -> ! {
    let args = win32::arguments();
    if args.contains("/shot") {
        shots(shot_only(args));
        win32::exit(0);
    }
    if args.contains("/probe") {
        probe();
        win32::exit(0);
    }
    // `nativo`: the drop-downs and the menus drawn by the host (WinUI 3, or the classic look if the host cannot);
    // `nativo:classico` forces the classic look
    let choice = if args.contains("nativo:classico") {
        ThemeChoice::Host { force_classic: true }
    } else if args.contains("nativo") {
        ThemeChoice::Host { force_classic: false }
    } else {
        ThemeChoice::Material
    };
    if args.contains("/test") {
        test(choice);
        win32::exit(0);
    }
    let style = if args.contains("m3") { 0 } else if args.contains("denso") { 2 } else { 1 };
    win32::own_drag(args.contains("/drag"));
    let mut app = ConfigApp::with_theme(&mut Win32, style, choice);
    app.s.dark = args.contains("escuro");
    app.sync(&mut Win32);
    if args.contains("unificada") {
        app.s.titlebar = TitleBar::Unified;
    }
    win32::run(&mut app, SIZE[0], SIZE[1], None);
    win32::exit(0)
}
