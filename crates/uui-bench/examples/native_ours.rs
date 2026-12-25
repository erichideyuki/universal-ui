// SPDX-License-Identifier: MPL-2.0

//! Side B of `native.rs`: any theme of ours.

#[cfg(windows)]
#[path = "native_common/mod.rs"]
mod common;
#[cfg(windows)]
#[path = "native_common/ours.rs"]
mod ours;

#[cfg(windows)]
fn main() {
    use uui_docs::{Choice, THEMES, make};
    ours::main(|name| {
        let style = THEMES.iter().position(|t| t.id == name).unwrap_or_else(|| panic!("no theme {name}"));
        make(&Choice { style, frame: style, ..Choice::default() })
    });
}

#[cfg(not(windows))]
fn main() {}
