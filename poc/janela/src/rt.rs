//! O que um executável sem `std` e sem CRT precisa ter uma vez: o alocador, o que fazer num pânico e os símbolos
//! que neste alvo viriam da CRT da Microsoft. Fica na biblioteca para os executáveis da POC não repetirem.
use crate::win32::{self, ProcessHeap};
use alloc::string::String;
use alloc::vec::Vec;

#[global_allocator]
static HEAP: ProcessHeap = ProcessHeap;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    win32::exit(3)
}

// As divisões de 64 bits só são citadas por código do `compiler_builtins` que a POC não chama (divisão de 128
// bits); se alguém chamar, o programa para.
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

/// Uma imagem BMP de 32 bits (as linhas vão de baixo para cima, como no formato).
pub fn bmp(pixels: &[u32], w: i32, h: i32) -> Vec<u8> {
    let size = 54 + pixels.len() * 4;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0]);
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&[1, 0, 32, 0]);
    out.extend_from_slice(&[0; 24]);
    for y in (0..h).rev() {
        for p in &pixels[(y * w) as usize..((y + 1) * w) as usize] {
            out.extend_from_slice(&p.to_le_bytes());
        }
    }
    out
}

/// Acrescenta um número em decimal (sem `core::fmt`, que neste alvo puxaria divisão de 64 bits).
pub fn number(out: &mut String, mut n: u32) {
    let mut digits = [0u8; 10];
    let mut i = digits.len();
    loop {
        i -= 1;
        digits[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    out.push_str(core::str::from_utf8(&digits[i..]).unwrap_or(""));
}
