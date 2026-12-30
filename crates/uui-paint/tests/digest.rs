// SPDX-License-Identifier: MPL-2.0

//! The same bytes on every machine: one digest, asked here of the processor of the test, in x86-64 and i686, and by
//! `tools/paint-digest.mjs` of WebAssembly.

mod scenes;

#[test]
fn the_pixels_are_the_same_on_every_machine() {
    let got = scenes::whole_digest();
    assert_eq!(got, scenes::DIGEST, "{got:#018X}");
}
