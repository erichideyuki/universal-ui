//! O host do Windows, só com funções que existem desde o Windows 95 (as versões ANSI, sem DWM nem temas): uma janela
//! sem moldura do sistema, os pixels do `Canvas` mostrados com `SetDIBitsToDevice`, o mouse, e a resposta ao
//! `WM_NCHITTEST` com a parte da nossa moldura, para o sistema mover e redimensionar a janela do jeito dele.
//!
//! As fontes vêm do host pela técnica do cliente do UniversalBox (`font_data` em `drivers/host/windows/client`): cada
//! caractere é desenhado pelo GDI num bitmap em memória e o que fica é a cobertura de cada pixel; daí em diante quem
//! desenha o texto é o `Canvas`, igual em todo host.
use crate::app::{App, Command, Host, Key, Mouse, Reply, Window};
use crate::canvas::{Canvas, Font, Glyph, Glyphs, Image, Rect};
use crate::winui::Painter;
use alloc::string::String;
use alloc::boxed::Box;
use crate::frame::Part;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
use core::ptr::{null, null_mut};

type Handle = isize;
type WndProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[repr(C)]
struct WndClassA {
    style: u32,
    proc_: WndProc,
    cls_extra: i32,
    wnd_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu: *const u8,
    class: *const u8,
}

#[repr(C)]
struct Msg {
    hwnd: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: [i32; 2],
}

#[repr(C)]
struct PaintStruct {
    hdc: Handle,
    erase: i32,
    rc: [i32; 4],
    restore: i32,
    inc_update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct BitmapInfoHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_ppm: i32,
    y_ppm: i32,
    clr_used: u32,
    clr_important: u32,
}

/// Imagem de 32 bits com a primeira linha em cima (altura negativa).
fn bitmap_info(w: i32, h: i32) -> BitmapInfoHeader {
    BitmapInfoHeader { size: 40, width: w, height: -h, planes: 1, bit_count: 32, compression: 0, size_image: 0, x_ppm: 0, y_ppm: 0, clr_used: 0, clr_important: 0 }
}

#[link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    fn GetModuleHandleA(name: *const u8) -> Handle;
    fn GetProcessHeap() -> Handle;
    fn HeapAlloc(heap: Handle, flags: u32, bytes: usize) -> *mut c_void;
    fn HeapReAlloc(heap: Handle, flags: u32, ptr: *mut c_void, bytes: usize) -> *mut c_void;
    fn HeapFree(heap: Handle, flags: u32, ptr: *mut c_void) -> i32;
    fn GetCommandLineA() -> *const u8;
    fn GetTickCount() -> u32;
    fn CreateFileA(name: *const u8, access: u32, share: u32, security: *const c_void, disposition: u32, flags: u32, template: Handle) -> Handle;
    fn WriteFile(file: Handle, buffer: *const u8, len: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn ExitProcess(code: u32) -> !;
}

#[link(name = "user32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    fn RegisterClassA(class: *const WndClassA) -> u16;
    fn CreateWindowExA(ex: u32, class: *const u8, title: *const u8, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, param: *const c_void) -> Handle;
    fn DefWindowProcA(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize;
    fn SendMessageA(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize;
    fn GetMessageA(msg: *mut Msg, hwnd: Handle, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageA(msg: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn PostMessageA(hwnd: Handle, msg: u32, w: usize, l: isize) -> i32;
    fn ShowWindow(hwnd: Handle, cmd: i32) -> i32;
    fn InvalidateRect(hwnd: Handle, rect: *const [i32; 4], erase: i32) -> i32;
    fn BeginPaint(hwnd: Handle, ps: *mut PaintStruct) -> Handle;
    fn EndPaint(hwnd: Handle, ps: *const PaintStruct) -> i32;
    fn GetClientRect(hwnd: Handle, rect: *mut [i32; 4]) -> i32;
    fn ScreenToClient(hwnd: Handle, point: *mut [i32; 2]) -> i32;
    fn SetCapture(hwnd: Handle) -> Handle;
    fn ReleaseCapture() -> i32;
    fn LoadCursorA(instance: Handle, name: usize) -> Handle;
    fn IsZoomed(hwnd: Handle) -> i32;
    fn GetSysColor(index: i32) -> u32;
    fn SystemParametersInfoA(action: u32, param: u32, out: *mut c_void, flags: u32) -> i32;
    fn GetWindowRect(hwnd: Handle, rect: *mut [i32; 4]) -> i32;
    fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn GetDC(hwnd: Handle) -> Handle;
    fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
}

#[link(name = "gdi32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    fn SetDIBitsToDevice(dc: Handle, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, start: u32, lines: u32, bits: *const c_void, info: *const BitmapInfoHeader, usage: u32) -> i32;
    fn CreateFontA(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, precision: u32, clip: u32, quality: u32, pitch: u32, face: *const u8) -> Handle;
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn CreateDIBSection(dc: Handle, info: *const BitmapInfoHeader, usage: u32, bits: *mut *mut c_void, section: Handle, offset: u32) -> Handle;
    fn SelectObject(dc: Handle, object: Handle) -> Handle;
    fn DeleteObject(object: Handle) -> i32;
    fn DeleteDC(dc: Handle) -> i32;
    fn SetBkMode(dc: Handle, mode: i32) -> i32;
    fn SetTextColor(dc: Handle, color: u32) -> u32;
    fn TextOutA(dc: Handle, x: i32, y: i32, text: *const u8, len: i32) -> i32;
    fn GetTextMetricsA(dc: Handle, metrics: *mut [i32; 16]) -> i32;
    fn GetTextExtentPoint32A(dc: Handle, text: *const u8, len: i32, size: *mut [i32; 2]) -> i32;
}

// ---------------------------------------------------------------------------------------------------- o processo

/// O alocador do programa: o heap do processo (alinha em 8 bytes, o que basta aqui).
pub struct ProcessHeap;

unsafe impl GlobalAlloc for ProcessHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { HeapAlloc(GetProcessHeap(), 0, layout.size()) as *mut u8 }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _: Layout) {
        unsafe { HeapFree(GetProcessHeap(), 0, ptr as *mut c_void) };
    }
    unsafe fn realloc(&self, ptr: *mut u8, _: Layout, new_size: usize) -> *mut u8 {
        unsafe { HeapReAlloc(GetProcessHeap(), 0, ptr as *mut c_void, new_size) as *mut u8 }
    }
}

pub fn exit(code: u32) -> ! {
    unsafe { ExitProcess(code) }
}

pub fn ticks() -> u32 {
    unsafe { GetTickCount() }
}

/// A memória do processo em KB: o conjunto de trabalho e a memória privada. `None` onde a função não existe (ela
/// está no kernel32 desde o Windows 7; antes, no psapi).
pub fn memory_kb() -> Option<(u32, u32)> {
    #[link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated")]
    unsafe extern "system" {
        fn LoadLibraryA(name: *const u8) -> Handle;
        fn GetProcAddress(module: Handle, name: *const u8) -> *const c_void;
    }
    unsafe {
        let k = LoadLibraryA(b"kernel32.dll\0".as_ptr());
        let f = GetProcAddress(k, b"K32GetProcessMemoryInfo\0".as_ptr());
        if f.is_null() {
            return None;
        }
        let f: unsafe extern "system" fn(Handle, *mut [usize; 10], u32) -> i32 = core::mem::transmute(f);
        // PROCESS_MEMORY_COUNTERS: cb, faltas de página, pico e conjunto de trabalho, os pools, a memória privada
        let mut c = [0usize; 10];
        c[0] = core::mem::size_of::<[usize; 10]>();
        if f(-1, &mut c, c[0] as u32) == 0 {
            return None;
        }
        Some(((c[3] / 1024) as u32, (c[8] / 1024) as u32))
    }
}

/// A linha de comando, depois do nome do programa.
pub fn arguments() -> &'static str {
    unsafe {
        let mut p = GetCommandLineA();
        let quoted = *p == b'"';
        if quoted {
            p = p.add(1);
        }
        while *p != 0 && *p != if quoted { b'"' } else { b' ' } {
            p = p.add(1);
        }
        if *p != 0 {
            p = p.add(1);
        }
        while *p == b' ' {
            p = p.add(1);
        }
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        core::str::from_utf8(core::slice::from_raw_parts(p, n)).unwrap_or("")
    }
}

/// Grava um arquivo (nome ASCII terminado em zero).
pub fn write_file(name: &[u8], data: &[u8]) -> bool {
    unsafe {
        let file = CreateFileA(name.as_ptr(), 0x4000_0000, 0, null(), 2, 0x80, 0);
        if file == -1 {
            return false;
        }
        let mut written = 0u32;
        let ok = WriteFile(file, data.as_ptr(), data.len() as u32, &mut written, null_mut()) != 0;
        CloseHandle(file);
        ok && written as usize == data.len()
    }
}

// ------------------------------------------------------------------------------------------------------ as fontes

pub struct Win32;

/// Uma fonte do GDI pronta para desenhar um caractere por vez: a fonte, um DC em memória e o bitmap em que o
/// caractere é desenhado. Vive enquanto a `Font` do canvas viver.
struct GdiFont {
    dc: Handle,
    font: Handle,
    old_font: Handle,
    bitmap: Handle,
    old_bitmap: Handle,
    bits: *mut u32,
    cw: i32,
    ch: i32,
    /// Folga dos dois lados, para o que o caractere desenha fora do seu avanço.
    margin: i32,
}

impl Glyphs for GdiFont {
    fn glyph(&self, code: u8) -> Glyph {
        unsafe {
            let (dc, cw, ch, margin) = (self.dc, self.cw, self.ch, self.margin);
            let byte = [code];
            let mut size = [0i32; 2];
            GetTextExtentPoint32A(dc, byte.as_ptr(), 1, &mut size);
            // só a parte do bitmap que este caractere alcança é limpa e lida
            let uw = (size[0].max(0) + 2 * margin).min(cw);
            let pixels = core::slice::from_raw_parts_mut(self.bits, (cw * ch) as usize);
            let row = |y: i32| (y * cw) as usize..(y * cw + uw) as usize;
            let mut coverage: Vec<u8> = alloc::vec![0; (uw * ch) as usize];
            // a cobertura de cada pixel: quanto o sistema o afastou do fundo, com letra preta sobre branco e com
            // letra branca sobre preto (a suavização do sistema não é igual nos dois sentidos; fica a média)
            for y in 0..ch {
                pixels[row(y)].fill(0x00FF_FFFF);
            }
            SetTextColor(dc, 0);
            TextOutA(dc, margin, 0, byte.as_ptr(), 1);
            for y in 0..ch {
                for (c, p) in coverage[(y * uw) as usize..].iter_mut().zip(&pixels[row(y)]) {
                    *c = (255 - (*p >> 8 & 0xFF)) as u8;
                }
            }
            for y in 0..ch {
                pixels[row(y)].fill(0);
            }
            SetTextColor(dc, 0x00FF_FFFF);
            TextOutA(dc, margin, 0, byte.as_ptr(), 1);
            let (mut x0, mut y0, mut x1, mut y1) = (uw, ch, 0, 0);
            for y in 0..ch {
                for (x, (c, p)) in coverage[(y * uw) as usize..].iter_mut().zip(&pixels[row(y)]).enumerate() {
                    *c = ((*c as u32 + (*p >> 8 & 0xFF)) / 2) as u8;
                    if *c != 0 {
                        let x = x as i32;
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x + 1);
                        y1 = y1.max(y + 1);
                    }
                }
            }
            let mut g = Glyph { advance: size[0], ..Default::default() };
            if x1 > x0 {
                (g.w, g.h, g.dx, g.dy) = (x1 - x0, y1 - y0, x0 - margin, y0);
                g.coverage.reserve((g.w * g.h) as usize);
                for y in y0..y1 {
                    g.coverage.extend_from_slice(&coverage[(y * uw + x0) as usize..(y * uw + x1) as usize]);
                }
            }
            g
        }
    }
}

impl Drop for GdiFont {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old_bitmap);
            DeleteObject(self.bitmap);
            SelectObject(self.dc, self.old_font);
            DeleteObject(self.font);
            DeleteDC(self.dc);
        }
    }
}

impl Host for Win32 {
    fn font(&mut self, face: &str, height: i32, bold: bool) -> Font {
        unsafe {
            let mut name = [0u8; 32];
            for (d, s) in name.iter_mut().take(31).zip(face.bytes()) {
                *d = s;
            }
            // família 22h (sem serifa, largura variável): é o que o sistema usa se não tiver a fonte pedida
            // qualidade 4: suavizado em tons de cinza, onde o sistema tem (no 9x sem suavização, sai preto e branco)
            let font = CreateFontA(height, 0, 0, 0, if bold { 700 } else { 400 }, 0, 0, 0, 0, 0, 0, 4, 0x22, name.as_ptr());
            let screen = GetDC(0);
            let dc = CreateCompatibleDC(screen);
            let old_font = SelectObject(dc, font);
            let mut tm = [0i32; 16];
            GetTextMetricsA(dc, &mut tm);
            let (th, max_w) = (tm[0].max(1), tm[6].max(1));
            let margin = th;
            let (cw, ch) = (max_w + 2 * margin, th);
            let info = bitmap_info(cw, ch);
            let mut bits: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(screen, &info, 0, &mut bits, 0, 0);
            let old_bitmap = SelectObject(dc, bitmap);
            SetBkMode(dc, 1);
            ReleaseDC(0, screen);
            // os caracteres ficam para quando forem usados (GdiFont::glyph)
            Font::new(th, tm[1], Box::new(GdiFont { dc, font, old_font, bitmap, old_bitmap, bits: bits as *mut u32, cw, ch, margin }))
        }
    }

    fn system_colors(&mut self) -> [u32; 21] {
        let mut colors = [0u32; 21];
        for (i, c) in colors.iter_mut().enumerate() {
            *c = unsafe { GetSysColor(i as i32) };
        }
        colors
    }

    /// O WinUI 3 desenha, numa thread própria (`winui.rs`); ela sobe no primeiro pedido e fica.
    fn native(&mut self, markup: &str, parts: &[(&str, &str, u32)]) -> Option<Vec<Image>> {
        unsafe {
            let log = &mut *(&raw mut NATIVE_LOG);
            let painter = &mut *(&raw mut PAINTER);
            if painter.is_none() {
                let start = ticks();
                *painter = Some(Painter::start(log));
                log.push_str("subir o pintor: ");
                crate::rt::number(log, ticks().wrapping_sub(start));
                log.push_str(" ms\r\n");
            }
            let start = ticks();
            let images = painter.as_mut()?.as_mut()?.render(markup, parts, log);
            log.push_str("desenhar ");
            crate::rt::number(log, parts.len() as u32);
            log.push_str(" partes: ");
            crate::rt::number(log, ticks().wrapping_sub(start));
            log.push_str(" ms\r\n");
            images
        }
    }
}

static mut PAINTER: Option<Option<Painter>> = None;
static mut NATIVE_LOG: String = String::new();

/// O que o pintor do sistema fez até agora: o runtime achado, os tempos e os passos que falharam.
pub fn native_log() -> &'static str {
    unsafe { (*(&raw const NATIVE_LOG)).as_str() }
}

// ------------------------------------------------------------------------------------------------------- a janela

struct State<'a> {
    app: &'a mut dyn App,
    pixels: Vec<u32>,
    size: [i32; 2],
    /// `pixels` tem a janela inteira desenhada, como a aplicação está agora, no tamanho `size`. É o que a tela
    /// mostra: expor a janela só copia, e uma mudança pequena redesenha só a sua área.
    valid: bool,
    /// Com `own_drag`: o que está sendo arrastado (a parte da moldura, onde o mouse estava na tela e o retângulo
    /// da janela quando o botão desceu).
    drag: Option<(Part, [i32; 2], [i32; 4])>,
    /// Quanto levou a última pintura (o desenho, sem a cópia para a tela), em milissegundos.
    last_paint_ms: u32,
}

static mut STATE: *mut c_void = null_mut();
static mut OWN_DRAG: bool = false;

/// Mover e redimensionar a janela passam a ser feitos aqui, em vez de pelo sistema. O jeito normal é responder ao
/// WM_NCHITTEST com a parte da moldura e deixar o sistema arrastar (e encaixar nas bordas da tela, no Windows
/// atual). Isto é para um host que não faz esse arrasto, como o Windows embutido do Rust-DOS.
pub fn own_drag(on: bool) {
    unsafe { OWN_DRAG = on };
}

/// O arrasto feito por nós. Devolve se a mensagem do mouse foi consumida.
unsafe fn drag(hwnd: Handle, st: &mut State, msg: u32, lparam: isize) -> bool {
    let (x, y) = point(lparam);
    let mut rect = [0i32; 4];
    unsafe { GetWindowRect(hwnd, &mut rect) };
    // o cliente é a janela inteira: a posição na tela é o canto da janela mais a posição no cliente
    let at = [rect[0] + x, rect[1] + y];
    match (msg, st.drag) {
        (WM_LBUTTONDOWN, None) => {
            let win = window_of(hwnd);
            let part = st.app.part(win, x, y);
            let border = matches!(part, Part::Left | Part::Right | Part::Top | Part::Bottom | Part::TopLeft | Part::TopRight | Part::BottomLeft | Part::BottomRight);
            if win.maximized || !(part == Part::Caption || border) {
                return false;
            }
            st.drag = Some((part, at, rect));
            unsafe { SetCapture(hwnd) };
            true
        }
        (WM_MOUSEMOVE, Some((part, from, start))) => {
            let (dx, dy) = (at[0] - from[0], at[1] - from[1]);
            let mut r = start;
            let (left, right) = (matches!(part, Part::Left | Part::TopLeft | Part::BottomLeft), matches!(part, Part::Right | Part::TopRight | Part::BottomRight));
            let (top, bottom) = (matches!(part, Part::Top | Part::TopLeft | Part::TopRight), matches!(part, Part::Bottom | Part::BottomLeft | Part::BottomRight));
            if part == Part::Caption {
                r = [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy];
            }
            // o mesmo mínimo do WM_GETMINMAXINFO
            if left {
                r[0] = (r[0] + dx).min(r[2] - 300);
            }
            if right {
                r[2] = (r[2] + dx).max(r[0] + 300);
            }
            if top {
                r[1] = (r[1] + dy).min(r[3] - 200);
            }
            if bottom {
                r[3] = (r[3] + dy).max(r[1] + 200);
            }
            if r != rect {
                // SWP_NOZORDER | SWP_NOACTIVATE
                unsafe { SetWindowPos(hwnd, 0, r[0], r[1], r[2] - r[0], r[3] - r[1], 0x0014) };
            }
            true
        }
        (WM_LBUTTONUP, Some(_)) => {
            st.drag = None;
            unsafe { ReleaseCapture() };
            true
        }
        _ => false,
    }
}

fn state() -> Option<&'static mut State<'static>> {
    unsafe { (STATE as *mut State<'static>).as_mut() }
}

const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_ACTIVATE: u32 = 0x0006;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_NCCALCSIZE: u32 = 0x0083;
const WM_NCHITTEST: u32 = 0x0084;
const WM_NCMOUSEMOVE: u32 = 0x00A0;
const WM_KEYDOWN: u32 = 0x0100;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_MOUSEWHEEL: u32 = 0x020A;

fn window_of(hwnd: Handle) -> Window {
    let mut r = [0i32; 4];
    unsafe { GetClientRect(hwnd, &mut r) };
    Window { w: r[2], h: r[3], maximized: unsafe { IsZoomed(hwnd) } != 0 }
}

fn point(l: isize) -> (i32, i32) {
    ((l & 0xFFFF) as i16 as i32, (l >> 16 & 0xFFFF) as i16 as i32)
}

/// Desenha a aplicação num canvas de `w` por `h` (sem janela: para testes e para gravar a imagem).
pub fn render(app: &mut dyn App, pixels: &mut Vec<u32>, w: i32, h: i32, maximized: bool) {
    pixels.resize((w * h) as usize, 0);
    let mut cv = Canvas::new(pixels, w, h);
    app.paint(&mut cv, Window { w, h, maximized });
}

/// Aplica uma resposta parcial sobre o que `pixels` já tem: a rolagem, se houver, e depois só as áreas (em
/// coordenadas da janela) são redesenhadas.
pub fn render_areas(app: &mut dyn App, pixels: &mut [u32], w: i32, h: i32, maximized: bool, reply: &Reply) {
    if let Some((r, dy)) = reply.scroll {
        crate::canvas::scroll(pixels, w, [r[0].max(0), r[1].max(0), r[2].min(w), r[3].min(h)], dy);
    }
    for area in &reply.areas {
        let mut cv = Canvas::damaged(pixels, w, h, *area);
        app.paint(&mut cv, Window { w, h, maximized });
    }
}

/// Deixa `pixels` com a janela inteira desenhada, se não estiver.
fn refresh(st: &mut State, win: Window) {
    if !st.valid || st.size != [win.w, win.h] {
        let start = unsafe { GetTickCount() };
        render(st.app, &mut st.pixels, win.w, win.h, win.maximized);
        st.last_paint_ms = unsafe { GetTickCount() }.wrapping_sub(start);
        st.size = [win.w, win.h];
        st.valid = true;
    }
}

/// Copia a área `r` de `pixels` para a janela. A imagem passada ao sistema é só a faixa de linhas de `r`, para
/// não depender de como cada Windows conta a linha de origem numa imagem de cima para baixo.
unsafe fn show(dc: Handle, st: &State, r: Rect) {
    let [w, h] = st.size;
    let r = [r[0].max(0), r[1].max(0), r[2].min(w), r[3].min(h)];
    if r[0] >= r[2] || r[1] >= r[3] {
        return;
    }
    let (bw, bh) = ((r[2] - r[0]) as u32, (r[3] - r[1]) as u32);
    let info = bitmap_info(w, bh as i32);
    unsafe { SetDIBitsToDevice(dc, r[0], r[1], bw, bh, r[0], 0, 0, bh, st.pixels.as_ptr().add((r[1] * w) as usize) as *const c_void, &info, 0) };
}

/// Aplica o que a aplicação pediu para redesenhar: as áreas, direto na tela; a janela inteira, pelo WM_PAINT.
unsafe fn apply(hwnd: Handle, st: &mut State, reply: &Reply) {
    if !reply.repaint {
        return;
    }
    let win = window_of(hwnd);
    unsafe {
        if !st.valid || st.size != [win.w, win.h] {
            st.valid = false;
            InvalidateRect(hwnd, null(), 0);
            return;
        }
        // sem áreas: a janela inteira, pintada já (e não num WM_PAINT depois): a aplicação que guarda as regiões
        // de clique da última pintura precisa delas em dia antes do próximo evento do mouse
        let whole = [[0, 0, win.w, win.h]];
        let areas: &[Rect] = if reply.areas.is_empty() { &whole } else { &reply.areas };
        // cada área vai para a tela assim que fica pronta, na ordem em que a aplicação as deu: as pequenas primeiro
        // (o item escolhido na lista) dão a resposta imediata, e a grande (o detalhe) chega depois
        let start = GetTickCount();
        let dc = GetDC(hwnd);
        if let Some((r, dy)) = reply.scroll {
            crate::canvas::scroll(&mut st.pixels, win.w, [r[0].max(0), r[1].max(0), r[2].min(win.w), r[3].min(win.h)], dy);
            show(dc, st, r);
        }
        for area in areas {
            let mut cv = Canvas::damaged(&mut st.pixels, win.w, win.h, *area);
            st.app.paint(&mut cv, Window { w: win.w, h: win.h, maximized: win.maximized });
            show(dc, st, *area);
        }
        ReleaseDC(hwnd, dc);
        st.last_paint_ms = GetTickCount().wrapping_sub(start);
    }
}

unsafe extern "system" fn window_proc(hwnd: Handle, msg: u32, wparam: usize, lparam: isize) -> isize {
    // o cliente é a janela inteira: a borda de redimensionar do sistema (WS_THICKFRAME) existe só para ele aceitar
    // redimensionar, e não ocupa nada. Vale desde a criação, antes de haver estado.
    if msg == WM_NCCALCSIZE {
        return 0;
    }
    let Some(st) = state() else { return unsafe { DefWindowProcA(hwnd, msg, wparam, lparam) } };
    unsafe {
        match msg {
            WM_NCHITTEST => {
                let (x, y) = point(lparam);
                let mut p = [x, y];
                ScreenToClient(hwnd, &mut p);
                if OWN_DRAG {
                    return 1;
                }
                return match st.app.part(window_of(hwnd), p[0], p[1]) {
                    Part::Caption => 2,
                    Part::Left => 10,
                    Part::Right => 11,
                    Part::Top => 12,
                    Part::TopLeft => 13,
                    Part::TopRight => 14,
                    Part::Bottom => 15,
                    Part::BottomLeft => 16,
                    Part::BottomRight => 17,
                    _ => 1,
                };
            }
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut ps = core::mem::zeroed::<PaintStruct>();
                let dc = BeginPaint(hwnd, &mut ps);
                let win = window_of(hwnd);
                if win.w > 0 && win.h > 0 {
                    // só desenha se o que está guardado não vale mais; expor a janela é só cópia
                    refresh(st, win);
                    show(dc, st, ps.rc);
                }
                EndPaint(hwnd, &ps);
                return 0;
            }
            WM_SIZE => {
                st.valid = false;
                InvalidateRect(hwnd, null(), 0);
            }
            WM_ACTIVATE => {
                let reply = st.app.activate(window_of(hwnd), wparam & 0xFFFF != 0);
                apply(hwnd, st, &reply);
            }
            WM_GETMINMAXINFO => {
                // maximizada, uma janela sem moldura cobriria a barra de tarefas: fica na área de trabalho
                let mut work = [0i32; 4];
                SystemParametersInfoA(0x0030, 0, work.as_mut_ptr() as *mut c_void, 0);
                let info = lparam as *mut [[i32; 2]; 5];
                (*info)[1] = [work[2] - work[0], work[3] - work[1]];
                (*info)[2] = [work[0], work[1]];
                (*info)[3] = [300, 200];
                return 0;
            }
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_NCMOUSEMOVE => {
                if OWN_DRAG && drag(hwnd, st, msg, lparam) {
                    return 0;
                }
                if OWN_DRAG && msg == WM_LBUTTONDBLCLK && st.app.part(window_of(hwnd), point(lparam).0, point(lparam).1) == Part::Caption {
                    ShowWindow(hwnd, if IsZoomed(hwnd) != 0 { 9 } else { 3 });
                    return 0;
                }
                let kind = match msg {
                    WM_MOUSEMOVE => Mouse::Move,
                    WM_LBUTTONDOWN => Mouse::Down,
                    WM_LBUTTONDBLCLK => Mouse::DoubleClick,
                    WM_LBUTTONUP => Mouse::Up,
                    _ => Mouse::Leave,
                };
                if matches!(kind, Mouse::Down | Mouse::DoubleClick) {
                    SetCapture(hwnd);
                } else if kind == Mouse::Up {
                    ReleaseCapture();
                }
                let (x, y) = if kind == Mouse::Leave { (-1, -1) } else { point(lparam) };
                let reply = st.app.mouse(&mut Win32, window_of(hwnd), kind, x, y);
                apply(hwnd, st, &reply);
                match reply.command {
                    Command::Close => {
                        PostMessageA(hwnd, WM_CLOSE, 0, 0);
                    }
                    Command::Minimize => {
                        ShowWindow(hwnd, 6);
                    }
                    Command::ToggleMaximize => {
                        ShowWindow(hwnd, if IsZoomed(hwnd) != 0 { 9 } else { 3 });
                    }
                    Command::None => {}
                }
                if msg != WM_NCMOUSEMOVE {
                    return 0;
                }
            }
            WM_KEYDOWN => {
                // VK_UP, VK_DOWN, VK_RETURN e VK_ESCAPE
                let key = match wparam {
                    0x26 => Some(Key::Up),
                    0x28 => Some(Key::Down),
                    0x0D => Some(Key::Enter),
                    0x1B => Some(Key::Escape),
                    _ => None,
                };
                if let Some(key) = key {
                    let reply = st.app.key(window_of(hwnd), key);
                    apply(hwnd, st, &reply);
                    return 0;
                }
            }
            WM_MOUSEWHEEL => {
                // a posição vem em coordenadas de tela; cada "dente" da roda vale 120
                let (x, y) = point(lparam);
                let mut p = [x, y];
                ScreenToClient(hwnd, &mut p);
                let notches = ((wparam >> 16) as u16 as i16 as i32) / 120;
                let reply = st.app.wheel(window_of(hwnd), p[0], p[1], notches);
                apply(hwnd, st, &reply);
                return 0;
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                return 0;
            }
            _ => {}
        }
        DefWindowProcA(hwnd, msg, wparam, lparam)
    }
}

/// A janela de um teste: fora da tela e sem ativação, recebendo as mensagens que o teste manda.
pub struct Scripted {
    hwnd: Handle,
    origin: [i32; 2],
}

impl Scripted {
    /// Pergunta à janela que parte dela está no ponto (o código HT* do sistema: 1 cliente, 2 título, 10 a 17 bordas).
    pub fn hit(&mut self, x: i32, y: i32) -> isize {
        let (sx, sy) = (self.origin[0] + x, self.origin[1] + y);
        unsafe { SendMessageA(self.hwnd, WM_NCHITTEST, 0, ((sy as u16 as isize) << 16) | sx as u16 as isize) }
    }

    pub fn mouse(&mut self, kind: Mouse, x: i32, y: i32) {
        let msg = match kind {
            Mouse::Move => WM_MOUSEMOVE,
            Mouse::Down => WM_LBUTTONDOWN,
            Mouse::DoubleClick => WM_LBUTTONDBLCLK,
            Mouse::Up => WM_LBUTTONUP,
            Mouse::Leave => WM_NCMOUSEMOVE,
        };
        unsafe { SendMessageA(self.hwnd, msg, 0, ((y as isize) << 16) | x as isize) };
    }

    pub fn wheel(&mut self, x: i32, y: i32, notches: i32) {
        let (sx, sy) = (self.origin[0] + x, self.origin[1] + y);
        unsafe { SendMessageA(self.hwnd, WM_MOUSEWHEEL, ((notches * 120) as u16 as usize) << 16, ((sy as u16 as isize) << 16) | sx as u16 as isize) };
    }

    pub fn key(&mut self, key: Key) {
        let vk = match key {
            Key::Up => 0x26,
            Key::Down => 0x28,
            Key::Enter => 0x0D,
            Key::Escape => 0x1B,
        };
        unsafe { SendMessageA(self.hwnd, WM_KEYDOWN, vk, 0) };
    }

    pub fn click(&mut self, x: i32, y: i32) {
        self.mouse(Mouse::Move, x, y);
        self.mouse(Mouse::Down, x, y);
        self.mouse(Mouse::Up, x, y);
    }

    /// O que o host está mostrando: o que ele guarda, com as repinturas parciais feitas até aqui. (No teste não há
    /// laço de mensagens para o WM_PAINT; a janela inteira, quando pedida, é desenhada aqui.) Tem de ser igual a
    /// `picture`, que desenha tudo de novo.
    pub fn shown(&mut self) -> Vec<u32> {
        let win = window_of(self.hwnd);
        match state() {
            Some(st) => {
                refresh(st, win);
                st.pixels.clone()
            }
            None => Vec::new(),
        }
    }

    /// A janela como está agora, desenhada num canvas do tamanho dela.
    pub fn picture(&mut self) -> (Vec<u32>, i32, i32) {
        let win = window_of(self.hwnd);
        let mut pixels = Vec::new();
        if let Some(st) = state() {
            render(st.app, &mut pixels, win.w, win.h, win.maximized);
        }
        (pixels, win.w, win.h)
    }
}

/// Cria a janela, de W por H, e fica no laço de mensagens até ela fechar. Com um roteiro, é um teste: a janela
/// fica fora da tela, não é ativada nem aparece na barra de tarefas, e o roteiro manda as mensagens antes do laço.
pub fn run(app: &mut dyn App, w: i32, h: i32, script: Option<&mut dyn FnMut(&mut Scripted)>) {
    unsafe {
        let instance = GetModuleHandleA(null());
        let class = b"UniversalUiPoc\0";
        // CS_DBLCLKS; o cursor é a seta (IDC_ARROW)
        let wc = WndClassA { style: 0x0008, proc_: window_proc, cls_extra: 0, wnd_extra: 0, instance, icon: 0, cursor: LoadCursorA(0, 32512), background: 0, menu: null(), class: class.as_ptr() };
        RegisterClassA(&wc);
        let mut title = [0u8; 64];
        for (d, s) in title.iter_mut().take(63).zip(app.title().bytes()) {
            *d = s;
        }
        let mut st = State { app, pixels: Vec::new(), size: [0, 0], valid: false, drag: None, last_paint_ms: 0 };
        STATE = &mut st as *mut State as *mut c_void;
        // WS_POPUP (sem moldura do sistema) | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX: os dois últimos fazem a
        // barra de tarefas e o duplo clique no título se comportarem como numa janela comum
        // WS_THICKFRAME: sem ele o sistema ignora o HTLEFT e companhia do WM_NCHITTEST e a janela não redimensiona
        let style = 0x8000_0000u32 | 0x0008_0000 | 0x0004_0000 | 0x0002_0000 | 0x0001_0000;
        // CW_USEDEFAULT só vale para janelas com moldura: a posição é fixa. No teste: WS_EX_NOACTIVATE |
        // WS_EX_TOOLWINDOW, fora da tela, mostrada com SW_SHOWNOACTIVATE
        // Na tela, a janela não passa da área de trabalho (numa tela de 640×480 a janela pedida não caberia, e o título
        // e as bordas ficariam fora de alcance): encolhe e fica perto do canto, ou centrada se sobra pouco.
        let mut work = [0i32; 4];
        SystemParametersInfoA(0x0030, 0, work.as_mut_ptr() as *mut c_void, 0);
        let (ww, wh) = (work[2] - work[0], work[3] - work[1]);
        let (w, h) = if script.is_none() && ww > 0 && wh > 0 { (w.min(ww), h.min(wh)) } else { (w, h) };
        let place = [work[0] + ((ww - w) / 2).clamp(0, 120), work[1] + ((wh - h) / 2).clamp(0, 100)];
        let (ex, origin, show) = if script.is_some() { (0x0800_0000u32 | 0x80, [-4000, -4000], 4) } else { (0, place, 1) };
        let hwnd = CreateWindowExA(ex, class.as_ptr(), title.as_ptr(), style, origin[0], origin[1], w, h, 0, 0, instance, null());
        if hwnd != 0 {
            ShowWindow(hwnd, show);
            if let Some(script) = script {
                script(&mut Scripted { hwnd, origin });
            }
            let mut msg = core::mem::zeroed::<Msg>();
            while GetMessageA(&mut msg, 0, 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageA(&msg);
            }
        }
        STATE = null_mut();
    }
}
