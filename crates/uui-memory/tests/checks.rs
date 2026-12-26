// SPDX-License-Identifier: MPL-2.0

//! The checks find what they are for.

use std::panic::catch_unwind;

#[global_allocator]
static MEMORY: uui_memory::Counting = uui_memory::Counting;

#[test]
fn what_is_left_is_found() {
    assert_eq!(uui_memory::nothing_left("fine", || std::hint::black_box(Vec::<u8>::with_capacity(100))), 100);
    assert!(catch_unwind(|| uui_memory::nothing_left("lost", || std::mem::forget(std::hint::black_box(Box::new(7u64))))).is_err());
}

#[test]
fn what_grows_is_found() {
    let mut last = Vec::new();
    uui_memory::does_not_grow("the same", 30, || last = vec![0u8; 10]);
    let mut kept = std::collections::VecDeque::new();
    uui_memory::does_not_grow("up to five", 30, || {
        kept.push_back(Box::new(1));
        kept.truncate(5);
    });
    let mut all = Vec::with_capacity(1000);
    assert!(catch_unwind(std::panic::AssertUnwindSafe(|| uui_memory::does_not_grow("all", 30, || all.push(Box::new(1))))).is_err());
}
