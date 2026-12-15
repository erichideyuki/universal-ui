// SPDX-License-Identifier: MPL-2.0

//! Off-screen scenes and the reference-image codec shared by the artefact tests.
//!
//! The scenes are grids of control states without labels: text and fonts are
//! the text engine's, so the reference images test the chrome and the colours
//! only. Every scene is rendered from the same public API a consumer uses.

use ubox_ui_era::{
    Canvas, CheckState, ColorIndex, EraVisual, Frame311Border, Frame311Button, Frame311Layout,
    Frame311State, Frame311Style, Frame311WindowState, Painter, Palette, PushState, Theme,
    paint_311,
};

/// The COLORREF behind the push buttons, chosen to show through the rounded
/// corners instead of blending with the face.
pub const FIXTURE_BACKGROUND: u32 = 0x00FFC080;

const PAD: i32 = 4;
const GAP: i32 = 4;

/// A rendered image held in memory, `0x00RRGGBB`, row by row.
pub struct Scene {
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// The pixels.
    pub pixels: Vec<u32>,
}

impl Scene {
    /// A scene filled with one COLORREF.
    #[must_use]
    pub fn new(width: i32, height: i32, fill: u32) -> Self {
        let mut pixels = vec![0; (width * height) as usize];
        let mut canvas = Canvas::new(&mut pixels, width, height);
        canvas.fill([0, 0, width, height], fill);
        Self {
            width,
            height,
            pixels,
        }
    }

    /// A canvas over the scene.
    pub fn canvas(&mut self) -> Canvas<'_> {
        Canvas::new(&mut self.pixels, self.width, self.height)
    }
}

/// A named scene that has (or should have) a reference image.
pub struct Reference {
    /// File name under `tests/reference/`.
    pub name: String,
    /// The rendered scene.
    pub scene: Scene,
}

fn theme(visual: EraVisual) -> Theme {
    // The host palette is irrelevant for the three version visuals, but a
    // real value keeps the helper usable for a future native scene.
    Theme::new(visual, Palette::W311)
}

fn key(visual: EraVisual) -> &'static str {
    match visual {
        EraVisual::W311 => "w311",
        EraVisual::W9x => "w9x",
        EraVisual::W10 => "w10",
        other => panic!("no reference images for {other:?}"),
    }
}

fn reference(name: String, scene: Scene) -> Reference {
    Reference { name, scene }
}

fn push(visual: EraVisual) -> Reference {
    const CELL_W: i32 = 48;
    const CELL_H: i32 = 20;
    const COLS: i32 = 4;
    const ROWS: i32 = 2;
    #[rustfmt::skip]
    let states = [
        PushState { pushed: false, is_default: false, focused: false },
        PushState { pushed: false, is_default: true, focused: false },
        PushState { pushed: false, is_default: false, focused: true },
        PushState { pushed: true, is_default: false, focused: false },
        PushState { pushed: true, is_default: true, focused: false },
        PushState { pushed: true, is_default: false, focused: true },
        PushState { pushed: false, is_default: true, focused: true },
        PushState { pushed: true, is_default: true, focused: true },
    ];
    let width = PAD * 2 + COLS * CELL_W + (COLS - 1) * GAP;
    let height = PAD * 2 + ROWS * CELL_H + (ROWS - 1) * GAP;
    let mut scene = Scene::new(width, height, FIXTURE_BACKGROUND);
    let theme = theme(visual);
    let mut canvas = scene.canvas();
    for (index, state) in states.iter().enumerate() {
        let col = index as i32 % COLS;
        let row = index as i32 / COLS;
        let cell_x = PAD + col * (CELL_W + GAP);
        let cell_y = PAD + row * (CELL_H + GAP);
        let rect = [cell_x + 4, cell_y + 3, cell_x + 44, cell_y + 17];
        let offset = theme.push(&mut canvas, rect, *state, FIXTURE_BACKGROUND);
        let expected = i32::from(state.pushed && visual.painter() != Painter::W10);
        assert_eq!(offset, expected, "push text offset for {visual:?}");
    }
    reference(format!("push-{}.ppm", key(visual)), scene)
}

fn checkbox(visual: EraVisual) -> Reference {
    const CELL: i32 = 20;
    const COLS: i32 = 3;
    const ROWS: i32 = 2;
    let states = [
        (CheckState::Unchecked, false),
        (CheckState::Checked, false),
        (CheckState::Indeterminate, false),
        (CheckState::Unchecked, true),
        (CheckState::Checked, true),
        (CheckState::Indeterminate, true),
    ];
    let width = PAD * 2 + COLS * CELL + (COLS - 1) * GAP;
    let height = PAD * 2 + ROWS * CELL + (ROWS - 1) * GAP;
    let theme = theme(visual);
    let mut scene = Scene::new(width, height, theme.face());
    let mut canvas = scene.canvas();
    for (index, (state, pushed)) in states.iter().enumerate() {
        let col = index as i32 % COLS;
        let row = index as i32 / COLS;
        let cell_x = PAD + col * (CELL + GAP);
        let cell_y = PAD + row * (CELL + GAP);
        theme.checkbox(
            &mut canvas,
            [cell_x + 3, cell_y + 3, cell_x + 16, cell_y + 16],
            *state,
            *pushed,
        );
    }
    reference(format!("checkbox-{}.ppm", key(visual)), scene)
}

fn radio(visual: EraVisual) -> Reference {
    const CELL: i32 = 18;
    const COLS: i32 = 4;
    let states = [(false, false), (true, false), (false, true), (true, true)];
    let width = PAD * 2 + COLS * CELL + (COLS - 1) * GAP;
    let height = PAD * 2 + CELL;
    let theme = theme(visual);
    let mut scene = Scene::new(width, height, theme.face());
    let mut canvas = scene.canvas();
    for (index, (checked, pushed)) in states.iter().enumerate() {
        let cell_x = PAD + index as i32 * (CELL + GAP);
        let rect = [cell_x + 1, PAD + 1, cell_x + 17, PAD + 17];
        theme.radio(&mut canvas, rect, *checked, *pushed);
    }
    reference(format!("radio-{}.ppm", key(visual)), scene)
}

fn group(visual: EraVisual) -> Reference {
    let width = 88;
    let height = 48;
    let theme = theme(visual);
    let mut scene = Scene::new(width, height, theme.face());
    let mut canvas = scene.canvas();
    theme.group(
        &mut canvas,
        [PAD + 2, PAD + 2, width - PAD - 2, height - PAD - 2],
    );
    reference(format!("group-{}.ppm", key(visual)), scene)
}

fn field(visual: EraVisual) -> Reference {
    const CELL_W: i32 = 64;
    const CELL_H: i32 = 18;
    const COLS: i32 = 2;
    let states = [false, true];
    let width = PAD * 2 + COLS * CELL_W + (COLS - 1) * GAP;
    let height = PAD * 2 + CELL_H;
    let theme = theme(visual);
    let window = theme.color(ColorIndex::Window);
    let mut scene = Scene::new(width, height, theme.face());
    let mut canvas = scene.canvas();
    for (index, focused) in states.iter().enumerate() {
        let cell_x = PAD + index as i32 * (CELL_W + GAP);
        let rect = [cell_x, PAD, cell_x + CELL_W, PAD + CELL_H];
        canvas.fill(rect, window);
        theme.field_frame(&mut canvas, rect, *focused);
    }
    reference(format!("field-{}.ppm", key(visual)), scene)
}

fn drop_button(visual: EraVisual) -> Reference {
    const CELL_W: i32 = 22;
    const CELL_H: i32 = 20;
    const COLS: i32 = 2;
    let states = [false, true];
    let width = PAD * 2 + COLS * CELL_W + (COLS - 1) * GAP;
    let height = PAD * 2 + CELL_H;
    let theme = theme(visual);
    let mut scene = Scene::new(width, height, theme.face());
    let mut canvas = scene.canvas();
    for (index, pressed) in states.iter().enumerate() {
        let cell_x = PAD + index as i32 * (CELL_W + GAP);
        theme.drop_button(
            &mut canvas,
            [cell_x, PAD, cell_x + CELL_W, PAD + CELL_H],
            *pressed,
        );
    }
    reference(format!("drop-{}.ppm", key(visual)), scene)
}

/// The six control-family scenes for one version visual.
#[must_use]
pub fn controls(visual: EraVisual) -> Vec<Reference> {
    vec![
        push(visual),
        checkbox(visual),
        radio(visual),
        group(visual),
        field(visual),
        drop_button(visual),
    ]
}

fn frame_scene(
    name: &str,
    style: Frame311Style,
    window: Frame311WindowState,
    state: Frame311State,
) -> Reference {
    let layout = Frame311Layout::new(220, 160, style, window);
    let mut scene = Scene::new(220, 160, Palette::W311.get(ColorIndex::Window));
    let mut canvas = scene.canvas();
    let text = paint_311(&Palette::W311, &mut canvas, &layout, state);
    assert_eq!(text.caption, layout.caption_text, "{name}");
    assert_eq!(text.menu_bar, layout.menu_bar, "{name}");
    reference(name.to_string(), scene)
}

/// The 3.11 frame scenes: the visual states and border/caption variants of the
/// reference.
#[must_use]
pub fn frame() -> Vec<Reference> {
    let active = Frame311State {
        active: true,
        pressed: None,
        system_menu_selected: false,
        menu_selected: None,
    };
    let inactive = Frame311State {
        active: false,
        ..active
    };
    let dialog = Frame311Style {
        border: Frame311Border::Dialog,
        ..Frame311Style::default()
    };
    let fixed = Frame311Style {
        border: Frame311Border::Fixed,
        ..Frame311Style::default()
    };
    let thin = Frame311Style {
        border: Frame311Border::Thin,
        ..Frame311Style::default()
    };
    let no_caption = Frame311Style {
        border: Frame311Border::Fixed,
        caption: false,
        ..Frame311Style::default()
    };
    vec![
        frame_scene(
            "frame-w311-active.ppm",
            Frame311Style::default(),
            Frame311WindowState::Normal,
            active,
        ),
        frame_scene(
            "frame-w311-inactive.ppm",
            Frame311Style::default(),
            Frame311WindowState::Normal,
            inactive,
        ),
        frame_scene(
            "frame-w311-active-maximized.ppm",
            Frame311Style::default(),
            Frame311WindowState::Maximized,
            active,
        ),
        frame_scene(
            "frame-w311-active-minimized.ppm",
            Frame311Style::default(),
            Frame311WindowState::Minimized,
            active,
        ),
        frame_scene(
            "frame-w311-active-min-pressed.ppm",
            Frame311Style::default(),
            Frame311WindowState::Normal,
            Frame311State {
                pressed: Some(Frame311Button::Minimize),
                ..active
            },
        ),
        frame_scene(
            "frame-w311-active-max-pressed.ppm",
            Frame311Style::default(),
            Frame311WindowState::Normal,
            Frame311State {
                pressed: Some(Frame311Button::Maximize),
                ..active
            },
        ),
        frame_scene(
            "frame-w311-active-system-menu.ppm",
            Frame311Style::default(),
            Frame311WindowState::Normal,
            Frame311State {
                system_menu_selected: true,
                ..active
            },
        ),
        frame_scene(
            "frame-w311-active-menu-selected.ppm",
            Frame311Style::default(),
            Frame311WindowState::Normal,
            Frame311State {
                menu_selected: Some([4, 23, 60, 41]),
                ..active
            },
        ),
        frame_scene(
            "frame-w311-active-dialog.ppm",
            dialog,
            Frame311WindowState::Normal,
            active,
        ),
        frame_scene(
            "frame-w311-inactive-dialog.ppm",
            dialog,
            Frame311WindowState::Normal,
            inactive,
        ),
        frame_scene(
            "frame-w311-active-fixed.ppm",
            fixed,
            Frame311WindowState::Normal,
            active,
        ),
        frame_scene(
            "frame-w311-active-thin.ppm",
            thin,
            Frame311WindowState::Normal,
            active,
        ),
        frame_scene(
            "frame-w311-active-no-caption.ppm",
            no_caption,
            Frame311WindowState::Normal,
            active,
        ),
    ]
}

/// Every reference image of the crate, in a stable order.
#[must_use]
pub fn all() -> Vec<Reference> {
    let mut references = Vec::new();
    for visual in [EraVisual::W311, EraVisual::W9x, EraVisual::W10] {
        references.extend(controls(visual));
    }
    references.extend(frame());
    references
}

/// Encodes a scene as a binary PPM (`P6`, 24-bit RGB).
#[must_use]
pub fn encode_ppm(scene: &Scene) -> Vec<u8> {
    let mut bytes = format!("P6\n{} {}\n255\n", scene.width, scene.height).into_bytes();
    bytes.reserve(scene.pixels.len() * 3);
    for &pixel in &scene.pixels {
        bytes.push((pixel >> 16 & 0xFF) as u8);
        bytes.push((pixel >> 8 & 0xFF) as u8);
        bytes.push((pixel & 0xFF) as u8);
    }
    bytes
}

/// Decodes the binary PPM files this crate writes.
pub fn decode_ppm(bytes: &[u8]) -> Result<(i32, i32, Vec<u32>), String> {
    let mut at = 0;
    let magic = token(bytes, &mut at)?;
    if magic != b"P6" {
        return Err("not a binary PPM (P6)".into());
    }
    let width = number(token(bytes, &mut at)?, "width")?;
    let height = number(token(bytes, &mut at)?, "height")?;
    let max = number(token(bytes, &mut at)?, "maximum value")?;
    if max != 255 {
        return Err(format!("unsupported PPM maximum value {max}"));
    }
    if at >= bytes.len() {
        return Err("missing PPM pixel data".into());
    }
    if bytes[at] == b'\r' {
        at += 1;
        if at < bytes.len() && bytes[at] == b'\n' {
            at += 1;
        }
    } else if bytes[at].is_ascii_whitespace() {
        at += 1;
    } else {
        return Err("missing separator after the PPM header".into());
    }
    let count = (width as usize) * (height as usize);
    let data = &bytes[at..];
    if data.len() != count * 3 {
        return Err(format!(
            "PPM has {} pixel bytes, expected {}",
            data.len(),
            count * 3
        ));
    }
    let mut pixels = Vec::with_capacity(count);
    for rgb in data.as_chunks::<3>().0 {
        pixels.push(u32::from(rgb[0]) << 16 | u32::from(rgb[1]) << 8 | u32::from(rgb[2]));
    }
    Ok((width, height, pixels))
}

fn token<'a>(bytes: &'a [u8], at: &mut usize) -> Result<&'a [u8], String> {
    loop {
        while *at < bytes.len() && bytes[*at].is_ascii_whitespace() {
            *at += 1;
        }
        if *at < bytes.len() && bytes[*at] == b'#' {
            while *at < bytes.len() && bytes[*at] != b'\n' {
                *at += 1;
            }
            continue;
        }
        break;
    }
    let start = *at;
    while *at < bytes.len() && !bytes[*at].is_ascii_whitespace() {
        *at += 1;
    }
    if start == *at {
        return Err("unexpected end of the PPM header".into());
    }
    Ok(&bytes[start..*at])
}

fn number(token: &[u8], what: &str) -> Result<i32, String> {
    let text = core::str::from_utf8(token).map_err(|_| format!("{what} is not ASCII"))?;
    text.parse()
        .map_err(|_| format!("invalid {what} in the PPM header"))
}
