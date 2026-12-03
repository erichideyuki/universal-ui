//! O executável da POC de email (ver `mail.rs`): Win32, sem a biblioteca padrão, só com instruções de Pentium.
//!
//!   email.exe [material|311|9x|10|nativo]   abre a janela (padrão: material); o botão de menu troca o tema
//!   email.exe VISUAL /drag                  o mesmo, com mover e redimensionar feitos por nós e não pelo sistema
//!   email.exe /shot                         sem janela: E-<tema>-<n>.BMP, a tela em cada tema nas quatro classes de
//!                                           tamanho (1 compacta, 2 média, 3 expandida, 4 grande; 5 é a compacta com
//!                                           o detalhe aberto), e EMAIL.TXT com os tempos
//!   email.exe /test                         o laço de mensagens com a janela fora da tela: EMAIL-T.TXT, EMAIL-T.BMP
//!   email.exe /time VISUAL L A              sem janela: EMAIL-P.TXT com o tempo de montar as fontes e o de pintar uma
//!                                           vez a janela de L por A (para medir num emulador com relógio contado
//!                                           em instruções)
#![no_std]
#![no_main]
extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use uui_poc_janela::app::{App, Key, Mouse, Window};
use uui_poc_janela::mail::MailApp;
use uui_poc_janela::rt::{bmp, number};
use uui_poc_janela::visual::Visual;
use uui_poc_janela::win32::{self, Win32};

const SIZE: [i32; 2] = [1040, 720];

fn shots() {
    let mut report = String::new();
    let mut pixels = Vec::new();
    for (visual, tag) in [(Visual::Material, "MAT"), (Visual::W9x, "9X"), (Visual::W10, "10"), (Visual::W311, "311")] {
        let start = win32::ticks();
        let mut app = MailApp::new(&mut Win32, visual);
        let fonts_ms = win32::ticks().wrapping_sub(start);
        for (n, w, h, open) in [(1, 400, 700, false), (2, 720, 640, false), (3, 1040, 720, false), (4, 1320, 780, false), (5, 400, 700, true)] {
            app.show_detail(open);
            win32::render(&mut app, &mut pixels, w, h, false);
            let mut name = String::from("E-");
            name.push_str(tag);
            name.push('-');
            number(&mut name, n);
            name.push_str(".BMP\0");
            win32::write_file(name.as_bytes(), &bmp(&pixels, w, h));
        }
        app.show_detail(false);
        const TIMES: u32 = 100;
        let start = win32::ticks();
        for _ in 0..TIMES {
            win32::render(&mut app, &mut pixels, SIZE[0], SIZE[1], false);
        }
        let paint_ms = win32::ticks().wrapping_sub(start);
        report.push_str(visual.name());
        report.push_str(": fontes ");
        number(&mut report, fonts_ms);
        report.push_str(" ms; pintar a janela inteira (1040 x 720) ");
        number(&mut report, paint_ms * 1000 / TIMES);
        report.push_str(" us\r\n");
    }
    win32::write_file(b"EMAIL.TXT\0", report.as_bytes());
}

fn visual_named(name: &str) -> Option<Visual> {
    Some(match name {
        "material" => Visual::Material,
        "311" => Visual::W311,
        "9x" => Visual::W9x,
        "10" => Visual::W10,
        "nativo" => Visual::Native,
        _ => return None,
    })
}

fn time(args: &str) {
    let visual = args.split(' ').find_map(visual_named).unwrap_or(Visual::Material);
    let mut sizes = args.split(' ').filter_map(|a| a.parse::<i32>().ok()).filter(|n| *n >= 320); // 10 e 311 são nomes de visual
    let (w, h) = (sizes.next().unwrap_or(SIZE[0]), sizes.next().unwrap_or(SIZE[1]));
    let mut pixels = Vec::new();
    pixels.resize((w * h) as usize, 0);
    let t0 = win32::ticks();
    let mut app = MailApp::new(&mut Win32, visual);
    let t1 = win32::ticks();
    win32::render(&mut app, &mut pixels, w, h, false);
    let t2 = win32::ticks();
    // o mouse indo e voltando entre dois emails da lista: cada passo redesenha os dois
    let win = Window { w, h, maximized: false };
    let x = if w < 600 { 200 } else { 261 };
    const HOVERS: u32 = 20;
    for i in 0..HOVERS {
        let reply = app.mouse(&mut Win32, win, Mouse::Move, x, if i % 2 == 0 { 200 } else { 527 });
        win32::render_areas(&mut app, &mut pixels, w, h, false, &reply);
    }
    let t3 = win32::ticks();
    // a roda sobre a lista, um dente para baixo e um para cima: cada passo redesenha a lista
    const SCROLLS: u32 = 4;
    for i in 0..SCROLLS {
        let reply = app.wheel(win, x, 400, if i % 2 == 0 { -1 } else { 1 });
        win32::render_areas(&mut app, &mut pixels, w, h, false, &reply);
    }
    let t4 = win32::ticks();
    // quanto custa só percorrer a tela, sem desenhar nada: a parte fixa de toda repintura parcial
    let mut nothing = uui_poc_janela::app::Reply::default();
    nothing.areas.push([0, 0, 1, 1]);
    for _ in 0..HOVERS {
        win32::render_areas(&mut app, &mut pixels, w, h, false, &nothing);
    }
    let t5 = win32::ticks();
    let mut report = String::new();
    report.push_str(visual.name());
    for (label, n) in [(" ", w as u32), ("x", h as u32), (": abrir ", t1.wrapping_sub(t0)), (" ms; pintar tudo ", t2.wrapping_sub(t1)), (" ms; 20 passos do mouse ", t3.wrapping_sub(t2)), (" ms; 4 rolagens da lista ", t4.wrapping_sub(t3)), (" ms; 20 percursos sem desenhar ", t5.wrapping_sub(t4))] {
        report.push_str(label);
        number(&mut report, n);
    }
    report.push_str(" ms\r\n");
    win32::write_file(b"EMAIL-P.TXT\0", report.as_bytes());
}

/// O laço de mensagens de verdade, sem aparecer na tela: abre no Material, clica no terceiro email da lista, rola o
/// detalhe, troca o tema pelo botão de menu e fecha pelo botão da moldura.
fn test() {
    let mut app = MailApp::new(&mut Win32, Visual::Material);
    let mut report = String::new();
    let mut size = [0; 2];
    let mut wrong = [0u32; 2];
    // quantos pixels do que o host mostra (com as repinturas parciais) diferem da janela pintada inteira
    let differ = |win: &mut win32::Scripted| {
        let shown = win.shown();
        let (whole, _, _) = win.picture();
        shown.iter().zip(&whole).filter(|(a, b)| a != b).count() as u32 + shown.len().abs_diff(whole.len()) as u32
    };
    let mut script = |win: &mut win32::Scripted| {
        // a primeira pintura monta as regiões de clique
        let (_, w, h) = win.picture();
        size = [w, h];
        // repinturas parciais: o mouse passa por emails, pelo menu, pelo botão de escrever, pelo detalhe e pelo botão
        // de fechar; a estrela do primeiro email é ligada; a lista e o detalhe rolam
        win.shown();
        for (x, y) in [(261, 200), (261, 527), (41, 63), (41, 125), (700, 400), (1020, 14), (990, 75), (261, 200)] {
            win.mouse(Mouse::Move, x, y);
        }
        win.click(405, 143);
        win.wheel(261, 400, -2);
        win.wheel(261, 400, 1);
        win.wheel(700, 400, -3);
        win.wheel(700, 400, 1);
        win.wheel(700, 400, -9);
        win.mouse(Mouse::Move, 600, 500);
        // o teclado troca de email: só os dois itens e o detalhe são redesenhados; descendo até o fim, a lista rola
        for key in [Key::Down, Key::Down, Key::Up, Key::Down, Key::Down, Key::Down, Key::Down, Key::Down, Key::Down, Key::Up] {
            win.key(key);
        }
        wrong[0] = differ(win);
        for _ in 0..8 {
            win.key(Key::Up);
        }
        win.wheel(261, 400, 9);
        // o terceiro cartão da lista (o cliente começa em (1, 31); a lista, depois do rail de 80 e da busca)
        win.click(261, 500);
        win.picture();
        win.wheel(700, 400, -2);
        // o botão de menu do rail
        win.click(1 + 40, 31 + 32);
        // depois de trocar de email e de tema (janela inteira), mais parciais no tema novo
        for (x, y) in [(261, 200), (40, 150), (700, 300), (1020, 14)] {
            win.mouse(Mouse::Move, x, y);
        }
        win.wheel(261, 400, 1);
        win.wheel(261, 400, -3);
        win.wheel(261, 400, 2);
        wrong[1] = differ(win);
        let (pixels, w, h) = (win.shown(), size[0], size[1]);
        win32::write_file(b"EMAIL-T.BMP\0", &bmp(&pixels, w, h));
        // o botão de fechar: o tema seguinte ao Material é o 3.11, que fecha com dois cliques na caixa de sistema
        win.mouse(Mouse::DoubleClick, 12, 12);
    };
    win32::run(&mut app, SIZE[0], SIZE[1], Some(&mut script));
    report.push_str("cliente (deve ser a janela inteira, 1040 x 720): ");
    number(&mut report, size[0] as u32);
    report.push_str(" x ");
    number(&mut report, size[1] as u32);
    report.push_str("
");
    report.push_str("pixels errados depois das repinturas parciais (deve ser 0 e 0): ");
    number(&mut report, wrong[0]);
    report.push_str(" e ");
    number(&mut report, wrong[1]);
    report.push_str("\r\n");
    report.push_str("email selecionado depois do clique: ");
    report.push_str(app.selected_subject());
    report.push_str("\r\ntema depois do botao de menu: ");
    report.push_str(app.visual().name());
    report.push_str("\r\no laco de mensagens terminou\r\n");
    win32::write_file(b"EMAIL-T.TXT\0", report.as_bytes());
}

#[unsafe(no_mangle)]
pub extern "C" fn entry() -> ! {
    let args = win32::arguments();
    if args.contains("/shot") {
        shots();
        win32::exit(0);
    }
    if args.contains("/time") {
        time(args);
        win32::exit(0);
    }
    if args.contains("/test") {
        test();
        win32::exit(0);
    }
    // /drag: mover e redimensionar feitos por nós (para o Windows embutido do Rust-DOS, que não arrasta pela moldura)
    win32::own_drag(args.contains("/drag"));
    let visual = args.split(' ').find_map(visual_named).unwrap_or(Visual::Material);
    let mut app = MailApp::new(&mut Win32, visual);
    win32::run(&mut app, SIZE[0], SIZE[1], None);
    win32::exit(0)
}
