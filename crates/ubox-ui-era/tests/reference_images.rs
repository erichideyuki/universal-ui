// SPDX-License-Identifier: MPL-2.0

//! Exact pixel comparison against the reference images in `tests/reference/`.
//!
//! Every scene is drawn off-screen. The images are ours, generated from the
//! same public drawing API by the ignored `regenerate_references` test; no
//! font, bitmap or theme of another vendor enters.

mod common;

use std::fs;
use std::path::PathBuf;

use common::{Reference, all, controls, decode_ppm, encode_ppm, frame};
use ubox_ui_era::EraVisual;

fn reference_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("reference")
}

fn check(reference: &Reference) {
    let path = reference_dir().join(&reference.name);
    let bytes = fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read {}: {error}; run `cargo test --test reference_images -- --ignored` \
             to regenerate the reference images",
            path.display()
        )
    });
    let (width, height, pixels) =
        decode_ppm(&bytes).unwrap_or_else(|error| panic!("{}: {error}", reference.name));
    assert_eq!(
        (width, height),
        (reference.scene.width, reference.scene.height),
        "{}: image size",
        reference.name
    );
    assert_eq!(
        pixels.len(),
        reference.scene.pixels.len(),
        "{}: pixel count",
        reference.name
    );
    let differing = pixels
        .iter()
        .zip(&reference.scene.pixels)
        .enumerate()
        .find(|(_, (expected, actual))| expected != actual);
    if let Some((index, (&expected, &actual))) = differing {
        let x = index as i32 % reference.scene.width;
        let y = index as i32 / reference.scene.width;
        panic!(
            "{}: first differing pixel at ({x}, {y}): reference #{expected:06X}, \
             rendered #{actual:06X}; regenerate only after an intentional drawing change",
            reference.name
        );
    }
}

#[test]
fn controls_w311() {
    for reference in controls(EraVisual::W311) {
        check(&reference);
    }
}

#[test]
fn controls_w9x() {
    for reference in controls(EraVisual::W9x) {
        check(&reference);
    }
}

#[test]
fn frame_311() {
    for reference in frame() {
        check(&reference);
    }
}

#[test]
fn references_are_complete() {
    let names: Vec<String> = all().into_iter().map(|reference| reference.name).collect();
    assert_eq!(
        names.len(),
        31,
        "six families times three visuals plus thirteen frame variants and states"
    );
    for name in names {
        let path = reference_dir().join(&name);
        assert!(path.is_file(), "missing reference image {}", path.display());
    }
}

#[test]
#[ignore = "writes tests/reference; run after an intentional drawing change"]
fn regenerate_references() {
    let dir = reference_dir();
    fs::create_dir_all(&dir).expect("create the reference directory");
    for reference in all() {
        let path = dir.join(&reference.name);
        fs::write(&path, encode_ppm(&reference.scene)).expect("write a reference image");
        println!("wrote {}", path.display());
    }
}
