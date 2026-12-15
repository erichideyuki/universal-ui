// SPDX-License-Identifier: MPL-2.0

//! The flat 10/11 control drawing: the declared shape rules and the exact
//! comparison against the regenerated 10/11 reference images.
//!
//! The bridge has no 10/11 control-drawing specification, so every rule below
//! is our own choice, taken only from the palette the theme receives. Each
//! `choice_` test pins one rule from `ORIGEM-reescrita.md`; the palette used
//! here is deliberately made of 21 distinct colours, so a hard-coded colour
//! would show up as a pixel outside it.

#[allow(dead_code)] // the shared scene module also serves the other artefact test
mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use common::{controls, decode_ppm};
use ubox_ui_era::{Canvas, CheckState, ColorIndex, EraVisual, Palette, PushState, Theme};

/// A palette whose 21 colours are all different, generated from the index
/// alone (COLORREF `0x00NNNN`, index + 1 in the red and green bytes).
fn distinct_palette() -> Palette {
    let mut colors = [0_u32; 21];
    for (index, color) in colors.iter_mut().enumerate() {
        *color = 0x0101 * (index as u32 + 1);
    }
    Palette::from_colorrefs(colors)
}

/// The 10/11 painter with a caller-supplied palette.
///
/// `EraVisual::W10` always uses the built-in `Palette::W10`; `Native` resolves
/// to the same `Painter::W10` and is the only selection that lets the host
/// palette in, which is what makes the distinct palette reach the drawing.
fn flat_theme() -> Theme {
    Theme::new(EraVisual::Native, distinct_palette())
}

/// A COLORREF converted to a canvas pixel (`0x00RRGGBB`), the same
/// conversion the canvas does.
fn rgb(colorref: u32) -> u32 {
    (colorref & 0xFF) << 16 | (colorref & 0xFF00) | ((colorref >> 16) & 0xFF)
}

/// A surface filled with `background` (a COLORREF).
fn surface(width: i32, height: i32, background: u32) -> Vec<u32> {
    let mut pixels = vec![0_u32; (width * height) as usize];
    let mut canvas = Canvas::new(&mut pixels, width, height);
    canvas.fill([0, 0, width, height], background);
    pixels
}

fn pixel(pixels: &[u32], width: i32, x: i32, y: i32) -> u32 {
    pixels[(y * width + x) as usize]
}

#[test]
fn choice_w10_push_edge_follows_focus_and_default_and_pressed_face_is_shadow() {
    let theme = flat_theme();
    let palette = theme.colors();
    let face = rgb(palette.get(ColorIndex::ButtonFace));
    let shadow = rgb(palette.get(ColorIndex::ButtonShadow));
    let highlight = rgb(palette.get(ColorIndex::Highlight));
    let rect = [4, 4, 24, 16];

    let mut plain = surface(32, 24, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut plain, 32, 24);
    let offset = theme.push(
        &mut canvas,
        rect,
        PushState {
            pushed: false,
            is_default: false,
            focused: false,
        },
        palette.get(ColorIndex::Window),
    );
    assert_eq!(offset, 0, "the 10/11 label never moves");
    assert_eq!(pixel(&plain, 32, 4, 4), shadow, "plain edge");
    assert_eq!(pixel(&plain, 32, 10, 6), face, "plain face");

    for state in [
        PushState {
            pushed: false,
            is_default: true,
            focused: false,
        },
        PushState {
            pushed: false,
            is_default: false,
            focused: true,
        },
    ] {
        let mut pixels = surface(32, 24, palette.get(ColorIndex::Window));
        let mut canvas = Canvas::new(&mut pixels, 32, 24);
        theme.push(&mut canvas, rect, state, palette.get(ColorIndex::Window));
        assert_eq!(pixel(&pixels, 32, 4, 4), highlight, "accent edge for {state:?}");
    }

    let mut held = surface(32, 24, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut held, 32, 24);
    let offset = theme.push(
        &mut canvas,
        rect,
        PushState {
            pushed: true,
            is_default: false,
            focused: false,
        },
        palette.get(ColorIndex::Window),
    );
    assert_eq!(offset, 0, "the 10/11 label never moves");
    assert_eq!(pixel(&held, 32, 4, 4), shadow, "held edge");
    assert_eq!(pixel(&held, 32, 10, 6), shadow, "held face takes the shadow tone");
}

#[test]
fn choice_w10_checkbox_is_a_shadow_box_with_ink_marks() {
    let theme = flat_theme();
    let palette = theme.colors();
    let window = rgb(palette.get(ColorIndex::Window));
    let face = rgb(palette.get(ColorIndex::ButtonFace));
    let shadow = rgb(palette.get(ColorIndex::ButtonShadow));
    let text = rgb(palette.get(ColorIndex::WindowText));
    let gray = rgb(palette.get(ColorIndex::GrayText));
    let rect = [0, 0, 13, 13];

    let mut unchecked = surface(13, 13, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut unchecked, 13, 13);
    theme.checkbox(&mut canvas, rect, CheckState::Unchecked, false);
    assert_eq!(pixel(&unchecked, 13, 0, 0), shadow, "box edge");
    assert_eq!(pixel(&unchecked, 13, 5, 5), window, "box well");
    assert!(!unchecked.contains(&text), "no tick when unchecked");
    assert!(!unchecked.contains(&gray), "no dash when unchecked");

    let mut pushed = surface(13, 13, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut pushed, 13, 13);
    theme.checkbox(&mut canvas, rect, CheckState::Unchecked, true);
    assert_eq!(pixel(&pushed, 13, 5, 5), face, "held box well is the face");

    let mut checked = surface(13, 13, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut checked, 13, 13);
    theme.checkbox(&mut canvas, rect, CheckState::Checked, false);
    assert!(checked.contains(&text), "the tick uses the text colour");
    assert!(!checked.contains(&gray), "the tick is not grey");

    let mut indeterminate = surface(13, 13, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut indeterminate, 13, 13);
    theme.checkbox(&mut canvas, rect, CheckState::Indeterminate, false);
    assert_eq!(pixel(&indeterminate, 13, 5, 6), gray, "the dash is grey");
    assert!(!indeterminate.contains(&text), "no tick when indeterminate");
}

#[test]
fn choice_w10_radio_ring_and_dot_follow_the_checked_state() {
    let theme = flat_theme();
    let palette = theme.colors();
    let window = rgb(palette.get(ColorIndex::Window));
    let face = rgb(palette.get(ColorIndex::ButtonFace));
    let shadow = rgb(palette.get(ColorIndex::ButtonShadow));
    let highlight = rgb(palette.get(ColorIndex::Highlight));
    let rect = [0, 0, 12, 12];

    let mut unchecked = surface(12, 12, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut unchecked, 12, 12);
    theme.radio(&mut canvas, rect, false, false);
    assert_eq!(pixel(&unchecked, 12, 4, 0), shadow, "unchecked ring");
    assert_eq!(pixel(&unchecked, 12, 5, 5), window, "unchecked well");

    let mut checked = surface(12, 12, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut checked, 12, 12);
    theme.radio(&mut canvas, rect, true, false);
    assert_eq!(pixel(&checked, 12, 4, 0), highlight, "checked ring");
    assert_eq!(pixel(&checked, 12, 5, 5), highlight, "checked dot");

    let mut pushed = surface(12, 12, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut pushed, 12, 12);
    theme.radio(&mut canvas, rect, false, true);
    assert_eq!(pixel(&pushed, 12, 5, 5), face, "held well is the face");
}

#[test]
fn choice_w10_group_is_one_shadow_line() {
    let theme = flat_theme();
    let palette = theme.colors();
    let shadow = rgb(palette.get(ColorIndex::ButtonShadow));
    let background = palette.get(ColorIndex::Window);

    let mut pixels = surface(20, 20, background);
    let mut canvas = Canvas::new(&mut pixels, 20, 20);
    theme.group(&mut canvas, [2, 2, 18, 18]);
    assert_eq!(pixel(&pixels, 20, 2, 2), shadow, "group corner");
    assert_eq!(pixel(&pixels, 20, 10, 2), shadow, "group top");
    assert_eq!(pixel(&pixels, 20, 10, 10), rgb(background), "group interior is the caller's");
}

#[test]
fn choice_w10_field_edge_follows_focus() {
    let theme = flat_theme();
    let palette = theme.colors();
    let shadow = rgb(palette.get(ColorIndex::ButtonShadow));
    let highlight = rgb(palette.get(ColorIndex::Highlight));
    let background = palette.get(ColorIndex::Window);
    let rect = [0, 0, 20, 10];

    let mut normal = surface(20, 10, background);
    let mut canvas = Canvas::new(&mut normal, 20, 10);
    theme.field_frame(&mut canvas, rect, false);
    assert_eq!(pixel(&normal, 20, 0, 0), shadow);
    assert_eq!(pixel(&normal, 20, 10, 5), rgb(background), "field interior is the caller's");

    let mut focused = surface(20, 10, background);
    let mut canvas = Canvas::new(&mut focused, 20, 10);
    theme.field_frame(&mut canvas, rect, true);
    assert_eq!(pixel(&focused, 20, 0, 0), highlight);
}

#[test]
fn choice_w10_drop_button_face_and_pressed_tone() {
    let theme = flat_theme();
    let palette = theme.colors();
    let face = rgb(palette.get(ColorIndex::ButtonFace));
    let shadow = rgb(palette.get(ColorIndex::ButtonShadow));
    let text = rgb(palette.get(ColorIndex::ButtonText));
    let rect = [0, 0, 20, 20];

    let mut released = surface(20, 20, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut released, 20, 20);
    theme.drop_button(&mut canvas, rect, false);
    assert_eq!(pixel(&released, 20, 0, 0), shadow, "edge");
    assert_eq!(pixel(&released, 20, 2, 2), face, "released face");
    assert_eq!(pixel(&released, 20, 10, 9), text, "arrow");

    let mut pressed = surface(20, 20, palette.get(ColorIndex::Window));
    let mut canvas = Canvas::new(&mut pressed, 20, 20);
    theme.drop_button(&mut canvas, rect, true);
    assert_eq!(pixel(&pressed, 20, 2, 2), shadow, "pressed face takes the shadow tone");
}

#[test]
fn choice_w10_paints_only_palette_colours() {
    let theme = flat_theme();
    let palette = theme.colors();
    let sentinel = 0x00FF_00FF;
    let untouched = rgb(sentinel);
    let allowed: BTreeSet<u32> = palette.colors().iter().map(|&color| rgb(color)).collect();

    let mut pixels = surface(80, 60, sentinel);
    let mut canvas = Canvas::new(&mut pixels, 80, 60);
    theme.push(
        &mut canvas,
        [4, 4, 44, 18],
        PushState {
            pushed: true,
            is_default: true,
            focused: true,
        },
        sentinel,
    );
    theme.checkbox(&mut canvas, [50, 4, 63, 17], CheckState::Checked, false);
    theme.checkbox(&mut canvas, [66, 4, 79, 17], CheckState::Indeterminate, true);
    theme.radio(&mut canvas, [4, 24, 20, 40], true, false);
    theme.radio(&mut canvas, [24, 24, 40, 40], false, true);
    theme.group(&mut canvas, [44, 24, 78, 40]);
    theme.field_frame(&mut canvas, [4, 44, 44, 56], true);
    theme.drop_button(&mut canvas, [50, 44, 72, 56], true);

    for &value in &pixels {
        assert!(
            value == untouched || allowed.contains(&value),
            "painted #{value:06X} is not a palette colour"
        );
    }
}

fn reference_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("reference")
}

#[test]
fn w10_reference_images_match_the_drawing() {
    for reference in controls(EraVisual::W10) {
        let path = reference_dir().join(&reference.name);
        let bytes = fs::read(&path).unwrap_or_else(|error| {
            panic!(
                "cannot read {}: {error}; run `cargo test --test reference_images -- --ignored \
                 regenerate_references` to regenerate the reference images",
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
}
