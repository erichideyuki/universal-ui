//! POC: um runtime mínimo de signals (valor reativo, valor derivado, efeito) e quanto ele custa em tempo e memória
//! numa carga do tamanho de uma tela pesada. A pergunta é se reatividade fina cabe em hardware dos anos 90.
//!
//! O runtime é o desenho usual: grafo de dependências descoberto em tempo de execução (quem lê um signal dentro de
//! um efeito passa a depender dele), derivados preguiçosos e efeitos enfileirados e rodados em lote.
//!
//!   cargo run --release
//!   cargo run --release --target i686-pc-windows-msvc     (ponteiros de 32 bits, como no 9x)

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

// ------------------------------------------------------------------------------------------- contagem de memória

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        LIVE.fetch_add(new_size, Ordering::Relaxed);
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

use uui_poc_signals::build;

fn bench(name: &str, iterations: u32, mut f: impl FnMut(u32)) {
    let start = Instant::now();
    for i in 0..iterations {
        f(i);
    }
    let ns = start.elapsed().as_nanos() as f64 / iterations as f64;
    println!("{name:<58} {:>10.0} ns  ({:>8.3} µs)", ns, ns / 1000.0);
}

fn main() {
    println!("ponteiro de {} bits; nó do grafo: {} bytes", usize::BITS, std::mem::size_of::<uui_poc_signals::Node>());

    let before = LIVE.load(Ordering::Relaxed);
    let allocs = ALLOCS.load(Ordering::Relaxed);
    let start = Instant::now();
    let mut screen = build();
    let build_us = start.elapsed().as_micros();
    let bytes = LIVE.load(Ordering::Relaxed) - before;
    let nodes = screen.rt.nodes.len();
    println!(
        "montar a tela: {} nós (1.002 signals, 300 derivados, 2.040 bindings) em {} µs, {} KB, {} alocações ({} bytes por nó)",
        nodes,
        build_us,
        bytes / 1024,
        ALLOCS.load(Ordering::Relaxed) - allocs,
        bytes / nodes,
    );

    // Custo de um build repetido (inclui liberar).
    bench("montar e desmontar a tela inteira", 200, |_| {
        black_box(build());
    });

    let s = &mut screen;
    let runs = s.rt.effect_runs;
    bench("1 signal -> 1 binding (digitar num campo)", 2_000_000, |i| {
        s.rt.set(s.state[950], i as i64 + 7);
        s.rt.flush();
    });
    bench("1 signal -> 1 derivado -> 3 bindings", 2_000_000, |i| {
        s.rt.set(s.state[10], i as i64 + 7);
        s.rt.flush();
    });
    bench("1 signal -> 100 bindings (trocar o tema)", 200_000, |i| {
        s.rt.set(s.theme, i as i64 + 1);
        s.rt.flush();
    });
    bench("1 signal -> 40 bindings (selecionar tudo na tabela)", 500_000, |i| {
        s.rt.set(s.select_all, (i & 1) as i64 ^ 1);
        s.rt.flush();
    });
    bench("1.000 signals mudando no mesmo frame (pior caso)", 5_000, |i| {
        for (k, &id) in s.state.iter().enumerate() {
            s.rt.set(id, (i as i64 + 1) * 1000 + k as i64);
        }
        s.rt.flush();
    });
    bench("ler um signal fora de efeito", 20_000_000, |i| {
        black_box(s.rt.get(s.state[(i % 1000) as usize]));
    });
    println!("efeitos executados nas medidas: {}", s.rt.effect_runs - runs);
    black_box(&s.rt.props);

    // No Linux (a VM i586 de teste): o pico de memória residente do processo inteiro, com a tela montada.
    #[cfg(target_os = "linux")]
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines().filter(|l| l.starts_with("VmHWM") || l.starts_with("VmRSS")) {
            println!("{line}");
        }
    }
}
