// SPDX-License-Identifier: MPL-2.0

//! Side B of `native.rs` with one theme only, as a program that chooses one: for the size of the
//! file, the start and the memory.

#[cfg(windows)]
#[path = "native_common/mod.rs"]
mod common;
#[cfg(windows)]
#[path = "native_common/ours.rs"]
mod ours;

#[cfg(windows)]
fn main() {
    use uui_theme_era::Classic;
    ours::main(|_| (Box::new(Classic::w9x()), Box::new(Classic::w9x())));
}

#[cfg(not(windows))]
fn main() {}
