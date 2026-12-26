// SPDX-License-Identifier: MPL-2.0

//! The checks of memory (`docs/workflows.md`, workflow M).
//!
//! [`Counting`] is an allocator that counts what the thread of now has alive. A test installs it for its whole program:
//!
//! ```
//! #[global_allocator]
//! static MEMORY: uui_memory::Counting = uui_memory::Counting;
//!
//! // nothing is left of what was made
//! uui_memory::nothing_left("a list", || vec![1, 2, 3]);
//! // a long use does not grow
//! let mut last = Vec::new();
//! uui_memory::does_not_grow("the last ten", 20, || last = vec![0; 10]);
//! ```
//!
//! It counts by thread, so tests may run side by side. What another thread allocates or frees is not seen.

#![warn(missing_docs)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// The allocator of the system, with what each thread asked of it counted.
pub struct Counting;

thread_local! {
    // no destructor and nothing to start: safe to touch inside the allocator
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static PIECES: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(0) };
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

fn count(bytes: isize, pieces: isize) {
    // while a thread ends they may be gone, and then nobody asks either
    let _ = LIVE.try_with(|l| {
        l.set(l.get() + bytes);
        PIECES.with(|p| p.set(p.get() + pieces));
        PEAK.with(|p| p.set(p.get().max(l.get())));
        if bytes > 0 {
            ASKED.with(|a| a.set(a.get() + 1));
        }
    });
}

// SAFETY: every call goes to `System` as it came; the counting allocates nothing.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            count(layout.size() as isize, 1);
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            count(layout.size() as isize, 1);
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) };
        count(-(layout.size() as isize), -1);
    }

    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, layout, size) };
        if !q.is_null() {
            count(size as isize - layout.size() as isize, 0);
        }
        q
    }
}

/// What this thread has alive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Live {
    /// In bytes.
    pub bytes: isize,
    /// How many pieces.
    pub pieces: isize,
}

/// What this thread has alive now.
pub fn live() -> Live {
    Live { bytes: LIVE.get(), pieces: PIECES.get() }
}

/// The most bytes `f` had alive at once, above what there was before it.
pub fn peak<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let from = LIVE.get();
    PEAK.set(from);
    let r = f();
    (r, (PEAK.get() - from) as usize)
}

/// # Panics
/// Without [`Counting`] as the allocator of the program every check would pass.
fn sure() {
    let before = ASKED.get();
    drop(std::hint::black_box(Box::new(0u8)));
    assert!(ASKED.get() > before, "the program has no `#[global_allocator] static: uui_memory::Counting`");
}

/// Nothing is alive of what `make` made once its answer is dropped. It runs twice, and the second time counts: the first may fill what is kept for the
/// whole program, as a table that is worked out once. Answers the peak.
///
/// # Panics
/// When something is left.
pub fn nothing_left<R>(what: &str, mut make: impl FnMut() -> R) -> usize {
    sure();
    drop(make());
    let before = live();
    let (made, most) = peak(&mut make);
    drop(made);
    let after = live();
    assert!(before == after, "{what}: {} bytes in {} pieces are left", after.bytes - before.bytes, after.pieces - before.pieces);
    most
}

/// `step`, over and over, does not make what is alive grow: the most of the last third of `rounds` is no more than that of the third before. What grows
/// up to a size and stays there passes.
///
/// # Panics
/// When it grows.
pub fn does_not_grow(what: &str, rounds: usize, mut step: impl FnMut()) {
    sure();
    let third = rounds.div_ceil(3).max(1);
    let mut most = [Live { bytes: isize::MIN, pieces: isize::MIN }; 3];
    for m in &mut most {
        for _ in 0..third {
            step();
            let now = live();
            *m = Live { bytes: m.bytes.max(now.bytes), pieces: m.pieces.max(now.pieces) };
        }
    }
    let [_, middle, last] = most;
    assert!(last.bytes <= middle.bytes && last.pieces <= middle.pieces, "{what} grows: {middle:?}, and later {last:?}");
}
