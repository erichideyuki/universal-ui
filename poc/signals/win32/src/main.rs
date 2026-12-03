//! A mesma medida de `../src/main.rs`, como executável Win32 de console sem a biblioteca padrão: importa só o
//! `kernel32` e só instruções de Pentium, para rodar no Windows 9x (aqui, no Windows embutido do emulador Rust-DOS,
//! com a velocidade da CPU fixada). Ver `../rust-dos.sh`.
#![no_std]
#![no_main]
extern crate alloc;

use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
use core::hint::black_box;
use core::sync::atomic::{AtomicUsize, Ordering};
use uui_poc_signals::{Node, build};

#[link(name = "kernel32", kind = "raw-dylib", import_name_type = "undecorated")]
unsafe extern "system" {
    fn GetTickCount() -> u32;
    fn GetCommandLineA() -> *const u8;
    fn GetStdHandle(which: u32) -> *mut c_void;
    fn WriteFile(file: *mut c_void, buffer: *const u8, len: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
    fn ExitProcess(code: u32) -> !;
}

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

// Alocador próprio, dentro do programa: listas de blocos livres por tamanho (potências de 2) sobre uma área fixa
// do próprio executável. Assim o custo de alocar e liberar roda na CPU emulada e entra na medida (o heap do Windows
// embutido do Rust-DOS roda fora dela).
const ARENA: usize = 4 << 20;
#[repr(align(8))]
struct Arena(#[allow(dead_code)] [u8; ARENA]);
static mut MEMORY: Arena = Arena([0; ARENA]);
static mut BASE: usize = 0;
static mut NEXT: usize = 0;
static mut FREE: [usize; 32] = [0; 32];

fn class(size: usize) -> usize {
    (size.max(8).next_power_of_two().trailing_zeros()) as usize
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe {
            let c = class(layout.size());
            let head = FREE[c];
            if head != 0 {
                FREE[c] = *(head as *const usize);
                return head as *mut u8;
            }
            if BASE == 0 {
                BASE = &raw mut MEMORY as usize;
                NEXT = BASE;
            }
            let p = NEXT;
            NEXT += 1 << c;
            if BASE == 0 || NEXT > BASE + ARENA {
                return core::ptr::null_mut();
            }
            p as *mut u8
        }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe {
            let c = class(layout.size());
            *(ptr as *mut usize) = FREE[c];
            FREE[c] = ptr as usize;
        }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    print("PANICO\r\n");
    unsafe { ExitProcess(3) }
}

fn print(text: &str) {
    let mut written = 0u32;
    unsafe { WriteFile(GetStdHandle(-11i32 as u32), text.as_ptr(), text.len() as u32, &mut written, core::ptr::null_mut()) };
}

/// Número em decimal, sem `core::fmt` (que puxaria divisão de 64 bits, que neste alvo vem da CRT).
fn num(mut n: u32) {
    let mut buf = [0u8; 10];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    print(unsafe { core::str::from_utf8_unchecked(&buf[i..]) });
}

/// Qual medida rodar (0 = todas) e por quantos milissegundos, da linha de comando: SIGNALS.EXE [medida] [ms].
static mut ONLY: u32 = 0;
static mut LIMIT_MS: u32 = 1000;
static mut INDEX: u32 = 0;

/// Os números da linha de comando, depois do nome do programa.
fn arguments() {
    let mut p = unsafe { GetCommandLineA() };
    let mut values = [0u32; 2];
    let mut count = 0;
    unsafe {
        while *p != 0 && *p != b' ' {
            p = p.add(1);
        }
        while *p != 0 && count < 2 {
            if (*p).is_ascii_digit() {
                while (*p).is_ascii_digit() {
                    values[count] = values[count] * 10 + (*p - b'0') as u32;
                    p = p.add(1);
                }
                count += 1;
            } else {
                p = p.add(1);
            }
        }
        if count > 0 {
            ONLY = values[0];
        }
        if count > 1 {
            LIMIT_MS = values[1];
        }
    }
}

/// Repete em lotes que dobram até passar do limite de tempo e imprime o total: o relógio só tem resolução de 1 ms.
fn bench(name: &str, mut f: impl FnMut(u32)) {
    let (only, limit) = unsafe {
        INDEX += 1;
        (ONLY, LIMIT_MS)
    };
    if only != 0 && only != unsafe { INDEX } {
        return;
    }
    let (mut done, mut batch) = (0u32, 1u32);
    let start = unsafe { GetTickCount() };
    let ms = loop {
        for i in 0..batch {
            f(done + i);
        }
        done += batch;
        let ms = unsafe { GetTickCount() }.wrapping_sub(start);
        if ms >= limit {
            break ms;
        }
        batch *= 2;
    };
    print(name);
    print(": ");
    num(done);
    print(" vezes em ");
    num(ms);
    print(" ms = ");
    if done >= 1000 {
        num(ms * 1000 / (done / 1000));
        print(" ns\r\n");
    } else {
        num(ms * 1000 / done);
        print(" us\r\n");
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn entry() -> ! {
    arguments();
    print("no do grafo: ");
    num(core::mem::size_of::<Node>() as u32);
    print(" bytes\r\n");

    let before = LIVE.load(Ordering::Relaxed);
    let start = unsafe { GetTickCount() };
    let mut screen = build();
    let ms = unsafe { GetTickCount() }.wrapping_sub(start);
    print("montar a tela, a primeira vez: ");
    num(ms);
    print(" ms, ");
    num(((LIVE.load(Ordering::Relaxed) - before) / 1024) as u32);
    print(" KB, ");
    num(ALLOCS.load(Ordering::Relaxed) as u32);
    print(" alocacoes\r\n");

    bench("montar e desmontar a tela inteira", |_| {
        black_box(build());
    });
    let s = &mut screen;
    bench("1 signal -> 1 binding (digitar num campo)", |i| {
        s.rt.set(s.state[950], i as i64 + 7);
        s.rt.flush();
    });
    bench("1 signal -> 1 derivado -> 3 bindings", |i| {
        s.rt.set(s.state[10], i as i64 + 7);
        s.rt.flush();
    });
    bench("1 signal -> 100 bindings (trocar o tema)", |i| {
        s.rt.set(s.theme, i as i64 + 1);
        s.rt.flush();
    });
    bench("1 signal -> 40 bindings (selecionar tudo)", |i| {
        s.rt.set(s.select_all, (i & 1) as i64 ^ 1);
        s.rt.flush();
    });
    bench("1.000 signals no mesmo frame (pior caso)", |i| {
        for (k, &id) in s.state.iter().enumerate() {
            s.rt.set(id, (i as i64 + 1) * 1000 + k as i64);
        }
        s.rt.flush();
    });
    bench("ler um signal fora de efeito", |i| {
        black_box(s.rt.get(s.state[(i % 1000) as usize]));
    });
    black_box(&s.rt.props);
    unsafe { ExitProcess(0) }
}

// Símbolos que neste alvo viriam da CRT da Microsoft, que não ligamos. As divisões de 64 bits só são citadas por
// código do `compiler_builtins` que a POC não chama (divisão de 128 bits); se alguém chamar, o programa para.
#[unsafe(no_mangle)]
pub static _fltused: i32 = 0;
#[unsafe(no_mangle)]
pub extern "C" fn _aulldiv() -> ! {
    panic!()
}
#[unsafe(no_mangle)]
pub extern "C" fn _aullrem() -> ! {
    panic!()
}
