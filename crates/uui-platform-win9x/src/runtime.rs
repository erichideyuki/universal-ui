// SPDX-License-Identifier: MPL-2.0

//! What a program without `std` and without the C runtime has to bring: the
//! allocator, the end of the program in a panic, and the divisions of 64 bits
//! that the compiler calls by the names of the C runtime of Microsoft.

use core::alloc::{GlobalAlloc, Layout};
use core::arch::{asm, global_asm};
use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use crate::sys;

/// The heap of the process, which aligns to 8 bytes, and what is in use of it.
struct Heap;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn took(bytes: usize) {
    PEAK.fetch_max(LIVE.fetch_add(bytes, Relaxed) + bytes, Relaxed);
}

/// Bytes in use, and the most there were.
pub fn memory() -> (usize, usize) {
    (LIVE.load(Relaxed), PEAK.load(Relaxed))
}

// SAFETY: every call goes to the heap of the system as it came.
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        took(layout.size());
        // SAFETY: as asked.
        unsafe { sys::HeapAlloc(sys::GetProcessHeap(), 0, layout.size()) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        // SAFETY: as asked.
        unsafe { sys::HeapFree(sys::GetProcessHeap(), 0, p) };
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        LIVE.fetch_sub(layout.size(), Relaxed);
        took(size);
        // SAFETY: as asked.
        unsafe { sys::HeapReAlloc(sys::GetProcessHeap(), 0, p, size) }
    }
}

#[global_allocator]
static HEAP: Heap = Heap;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    crate::write_file("PANIC.TXT", alloc::format!("{info}\r\n").as_bytes());
    // SAFETY: ends the program.
    unsafe { sys::ExitProcess(3) }
}

#[unsafe(no_mangle)]
pub static _fltused: i32 = 0;

/// Quotient and rest of 64 by 32 bits; the quotient has to fit in 32.
#[inline(always)]
fn narrow(high: u32, low: u32, by: u32) -> (u32, u32) {
    let (q, r);
    // SAFETY: `high < by`, so the division does not overflow.
    unsafe { asm!("div {}", in(reg) by, inlateout("eax") low => q, inlateout("edx") high => r, options(pure, nomem, nostack)) };
    (q, r)
}

/// Quotient and rest, by the long division of the schools with digits of 32
/// bits.
fn divide(a: u64, b: u64) -> (u64, u64) {
    let (ah, al, bh, bl) = ((a >> 32) as u32, a as u32, (b >> 32) as u32, b as u32);
    if bh == 0 {
        assert!(bl != 0);
        let (qh, r) = if ah < bl { (0, ah) } else { narrow(0, ah, bl) };
        let (ql, r) = narrow(r, al, bl);
        return ((qh as u64) << 32 | ql as u64, r.into());
    }
    if a < b {
        return (0, a);
    }
    // the quotient has one digit: guessed with the highest 32 bits of the
    // divisor, it is at most one too large
    let s = bh.leading_zeros();
    let top = (b << s >> 32) as u32;
    let half = a >> 1;
    let (q, _) = narrow((half >> 32) as u32, half as u32, top);
    let mut q = ((u64::from(q) << s) >> 31).saturating_sub(1);
    let mut r = a.wrapping_sub(q.wrapping_mul(b));
    while r >= b {
        q += 1;
        r -= b;
    }
    (q, r)
}

extern "stdcall" fn unsigned(a: u64, b: u64) -> u64 {
    divide(a, b).0
}
extern "stdcall" fn unsigned_rest(a: u64, b: u64) -> u64 {
    divide(a, b).1
}
extern "stdcall" fn signed(a: i64, b: i64) -> i64 {
    let q = divide(a.unsigned_abs(), b.unsigned_abs()).0 as i64;
    if (a < 0) != (b < 0) { q.wrapping_neg() } else { q }
}
extern "stdcall" fn signed_rest(a: i64, b: i64) -> i64 {
    let r = divide(a.unsigned_abs(), b.unsigned_abs()).1 as i64;
    if a < 0 { r.wrapping_neg() } else { r }
}

// The callee takes the arguments off the stack, as in `stdcall`, but the name
// has no count of bytes: a jump under the right name.
global_asm!(
    ".globl __aulldiv", "__aulldiv: jmp {0}",
    ".globl __aullrem", "__aullrem: jmp {1}",
    ".globl __alldiv", "__alldiv: jmp {2}",
    ".globl __allrem", "__allrem: jmp {3}",
    sym unsigned, sym unsigned_rest, sym signed, sym signed_rest,
);

// A function with more than a page of variables calls this before it takes the
// room (`eax` bytes): the pages of a stack are given one by one, in order. The
// contract is the one of the documentation of `/Gs`; it also moves the stack.
global_asm!(
    ".globl __chkstk",
    "__chkstk:",
    "push ecx",
    "lea ecx, [esp + 8]",
    "2: cmp eax, 0x1000",
    "jb 3f",
    "sub ecx, 0x1000",
    "test dword ptr [ecx], ecx",
    "sub eax, 0x1000",
    "jmp 2b",
    "3: sub ecx, eax",
    "test dword ptr [ecx], ecx",
    "mov eax, esp",
    "mov esp, ecx",
    "mov ecx, dword ptr [eax]",
    "push dword ptr [eax + 4]",
    "ret",
);
