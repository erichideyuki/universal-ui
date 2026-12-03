//! O executável da POC: Win32, sem a biblioteca padrão e sem a CRT, só com instruções de Pentium (ver `build.sh`).
//!
//!   janela.exe [311|9x|10|nativo]      abre a janela com o visual pedido (padrão: nativo)
//!   janela.exe /test                   teste do laço de mensagens com a janela fora da tela (TESTE.TXT, TESTE.BMP)
//!   janela.exe /shot [VEZES] [VISUAL]  sem janela: grava JAN-311.BMP, JAN-9X.BMP, JAN-10.BMP e JAN-NAT.BMP (a tela
//!                                      em cada visual) e JANELA.TXT (quanto leva montar as fontes e pintar)
#![no_std]
#![no_main]
extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use uui_poc_janela::app::Host;
use uui_poc_janela::demo::Demo;
use uui_poc_janela::visual::Visual;
use uui_poc_janela::rt::{bmp, number};
use uui_poc_janela::win32::{self, Win32};

const SIZE: [i32; 2] = [540, 372];

/// Sem janela: a tela em cada visual, gravada como imagem, e os tempos.
fn shots(times: u32, only: Option<Visual>) {
    let mut report = String::new();
    let mut pixels = Vec::new();
    for (visual, file) in [(Visual::W311, &b"JAN-311.BMP\0"[..]), (Visual::W9x, b"JAN-9X.BMP\0"), (Visual::W10, b"JAN-10.BMP\0"), (Visual::Native, b"JAN-NAT.BMP\0")] {
        if only.is_some_and(|v| v != visual) {
            continue;
        }
        let start = win32::ticks();
        let mut demo = Demo::new(&mut Win32, visual);
        let fonts_ms = win32::ticks().wrapping_sub(start);
        let start = win32::ticks();
        for _ in 0..times {
            win32::render(&mut demo, &mut pixels, SIZE[0], SIZE[1], false);
        }
        let paint_ms = win32::ticks().wrapping_sub(start);
        win32::write_file(file, &bmp(&pixels, SIZE[0], SIZE[1]));
        report.push_str(visual.name());
        report.push_str(": fontes ");
        number(&mut report, fonts_ms);
        report.push_str(" ms; pintar a janela inteira ");
        number(&mut report, paint_ms * 1000 / times);
        report.push_str(" us\r\n");
    }
    win32::write_file(b"JANELA.TXT\0", report.as_bytes());
}

/// O laço de mensagens de verdade, sem aparecer na tela: a janela (visual 9x) responde ao teste de partes da
/// moldura, um clique em "Trocar visual" passa para o 10/11 e um clique no botão de fechar encerra o programa.
/// Grava TESTE.TXT e TESTE.BMP (a janela depois da troca).
fn test() {
    let mut demo = Demo::new(&mut Win32, Visual::W9x);
    let mut report = String::new();
    let mut script = |win: &mut win32::Scripted| {
        for (name, x, y) in [("titulo", 100, 12), ("cliente", 270, 200), ("canto de baixo a direita", SIZE[0] - 2, SIZE[1] - 2), ("borda esquerda", 1, 200), ("botao de fechar", SIZE[0] - 12, 12)] {
            report.push_str(name);
            report.push_str(": ");
            number(&mut report, win.hit(x, y) as u32);
            report.push_str("\r\n");
        }
        // "Trocar visual", na moldura do 9x: o cliente começa em (4, 23)
        win.click(4 + 210, 23 + 320);
        let (pixels, w, h) = win.picture();
        win32::write_file(b"TESTE.BMP\0", &bmp(&pixels, w, h));
        // o botão de fechar da moldura do 10/11
        win.click(SIZE[0] - 24, 15);
    };
    win32::run(&mut demo, SIZE[0], SIZE[1], Some(&mut script));
    report.push_str("visual depois do clique: ");
    report.push_str(demo.visual().name());
    report.push_str("\r\no laco de mensagens terminou\r\n");
    win32::write_file(b"TESTE.TXT\0", report.as_bytes());
}

fn visual_named(name: &str) -> Option<Visual> {
    Some(match name {
        "311" => Visual::W311,
        "9x" => Visual::W9x,
        "10" => Visual::W10,
        "material" => Visual::Material,
        "nativo" => Visual::Native,
        _ => return None,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn entry() -> ! {
    let args = win32::arguments();
    if args.contains("/shot") {
        let times = args.split(' ').filter_map(|a| a.parse().ok()).next().unwrap_or(2000u32).max(1);
        shots(times, args.split(' ').find_map(visual_named));
        win32::exit(0);
    }
    if args.contains("/test") {
        test();
        win32::exit(0);
    }
    let visual = visual_named(args.trim()).unwrap_or(Visual::Native);
    let mut host = Win32;
    let _ = host.system_colors();
    let mut demo = Demo::new(&mut host, visual);
    win32::run(&mut demo, SIZE[0], SIZE[1], None);
    win32::exit(0)
}
