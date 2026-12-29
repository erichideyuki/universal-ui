// SPDX-License-Identifier: MPL-2.0

//! Test support: no window, no host font.
//!
//! [`BlockText`] draws every character as a block of fixed width, so geometry
//! and images are the same on every machine. [`check`] compares a painting
//! with the image versioned in `tests/reference/`; set `UUI_BLESS=1` to write
//! it. On a difference the new image goes to `target` and its path is in the
//! message.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod access;
mod calls;
pub mod every;
mod lively;
pub mod marks;
mod plain;
mod recorder;
pub mod tools;
mod twins;
pub use access::{access_problems, assert_accessible};
pub use calls::{Call, Calls};
pub use lively::Lively;
pub use plain::Plain;
pub use recorder::Recorder;
pub use twins::{Twins, check_turned};

use std::path::Path;

use uui_core::{Button, Env, Mods, NodeId, Rgb, Style, Target, Ui, Widget};
use uui_render_soft::Pixels;
use uui_text::{FontId, FontMetrics, FontSpec, Text, TextEngine};

/// A text engine with synthetic glyphs: each character is a block half as wide
/// as the font size and 7/10 as high (a space is empty); a Hebrew or Arabic one and its
/// marks are one block, as in every engine. Everything is in whole
/// pixels, so an advance never depends on what comes before. For the order of the characters there is [`Calls`].
#[derive(Default)]
pub struct BlockText {
    fonts: Vec<(i32, u16)>,
}

impl BlockText {
    fn advance(&self, font: FontId) -> i32 {
        let (size, weight) = self.fonts[font.0 as usize];
        size / 2 + i32::from(weight >= 600)
    }
}

impl TextEngine for BlockText {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        self.fonts.push(((spec.height64.abs() + 32) >> 6, spec.weight));
        FontId(self.fonts.len() as u32 - 1)
    }

    fn close(&mut self, _: FontId) {}

    fn metrics(&self, font: FontId) -> FontMetrics {
        let size = self.fonts[font.0 as usize].0;
        let (ascent, descent) = (size, size / 4);
        FontMetrics { height: ascent + descent, ascent, descent, cap64: size * 7 / 10 * 64, average_width: self.advance(font), max_width: self.advance(font), ..FontMetrics::default() }
    }

    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]) {
        let w = self.advance(font) * 64;
        out.fill(0);
        text.each(|r, _, _| out[r.start] = w);
    }

    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, _: Option<&[i32]>, color: Rgb) {
        let (w, size) = (self.advance(font), self.fonts[font.0 as usize].0);
        let mut x = x;
        text.each(|_, c, _| {
            if c != ' ' {
                t.fill([x, baseline - size * 7 / 10, x + w - 1, baseline], color);
            }
            x += w;
        });
    }
}

/// A tree over one theme for controls and frame, with [`BlockText`], laid out.
pub fn ui(style: Box<dyn Style>, frame: Box<dyn Style>, size: (i32, i32), root: impl Widget) -> Ui {
    let mut ui = Ui::new(Env::new(style, frame, Box::<BlockText>::default()), root);
    ui.resize(size.0, size.1);
    ui
}

/// A painted image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shot {
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
    /// Pixels, `0x00RRGGBB`.
    pub pixels: Vec<u32>,
}

impl Shot {
    /// Pixel at a point.
    pub fn at(&self, x: i32, y: i32) -> Rgb {
        self.pixels[(y * self.width + x) as usize]
    }

    /// The same turned over, left for right.
    pub fn turned(&self) -> Shot {
        let rows = self.pixels.chunks(self.width.max(1) as usize);
        Shot { pixels: rows.flat_map(|row| row.iter().rev().copied()).collect(), ..*self }
    }
}

/// Paints with `f` over a background.
pub fn shot(width: i32, height: i32, back: Rgb, f: impl FnOnce(&mut dyn Target)) -> Shot {
    let mut pixels = vec![back; (width * height) as usize];
    f(&mut Pixels::new(&mut pixels, width, height));
    Shot { width, height, pixels }
}

/// Paints a whole tree.
pub fn shot_ui(ui: &mut Ui, size: (i32, i32)) -> Shot {
    ui.resize(size.0, size.1);
    shot(size.0, size.1, 0x00FF_00FF, |t| ui.paint(t))
}

/// Clicks the middle of a component.
pub fn click(ui: &mut Ui, id: NodeId) {
    ui.layout();
    let r = ui.rect(id);
    let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
}

/// Presses a key without modifiers.
pub fn press(ui: &mut Ui, key: uui_core::Key) -> bool {
    ui.key(key, Mods::default())
}

/// Paints the window whole and in clipped tiles and asserts that both are the
/// same: the partial-repaint contract.
pub fn assert_partial_repaint(ui: &mut Ui, size: (i32, i32)) {
    let whole = shot_ui(ui, size);
    let parts = shot(size.0, size.1, 0x00FF_00FF, |t| {
        for y in (0..size.1).step_by(37) {
            for x in (0..size.0).step_by(53) {
                t.set_clip([x, y, x + 53, y + 37]);
                ui.paint(t);
            }
        }
    });
    let differing = whole.pixels.iter().zip(&parts.pixels).filter(|(a, b)| a != b).count();
    assert_eq!(differing, 0, "pixels that differ between whole and partial painting");
}

/// Compares with `tests/reference/<name>.png` of the crate being tested; pass
/// `env!("CARGO_MANIFEST_DIR")`.
///
/// # Panics
/// When the image is different or missing.
pub fn check(manifest_dir: &str, name: &str, shot: &Shot) {
    let png = png(shot);
    let path = Path::new(manifest_dir).join("tests/reference").join(format!("{name}.png"));
    if std::env::var_os("UUI_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().expect("folder")).expect("create folder");
        std::fs::write(&path, &png).expect("write reference");
        return;
    }
    if std::fs::read(&path).is_ok_and(|old| old == png) {
        return;
    }
    let new = std::env::temp_dir().join(format!("uui-{name}.new.png"));
    std::fs::write(&new, &png).expect("write new image");
    panic!("{} differs from the painting; new image in {}", path.display(), new.display());
}

/// Encodes a PNG (RGB, 8 bits). Deterministic, so files can be compared byte
/// by byte. Matches only the previous pixel and the previous row.
pub fn png(shot: &Shot) -> Vec<u8> {
    let row = shot.width as usize * 3 + 1;
    let mut raw = Vec::with_capacity(row * shot.height as usize);
    for line in shot.pixels.chunks(shot.width.max(1) as usize) {
        raw.push(0);
        for p in line {
            raw.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = Vec::new();
    head.extend_from_slice(&(shot.width as u32).to_be_bytes());
    head.extend_from_slice(&(shot.height as u32).to_be_bytes());
    head.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    let mut z = vec![0x78, 0x01];
    z.extend(deflate(&raw, row));
    let (mut a, mut b) = (1u32, 0u32);
    for v in &raw {
        a = (a + u32::from(*v)) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&(b << 16 | a).to_be_bytes());
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = !0u32;
    for v in &out[start..] {
        crc ^= u32::from(*v);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { crc >> 1 ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

/// One block with the fixed codes of RFC 1951.
fn deflate(raw: &[u8], row: usize) -> Vec<u8> {
    struct Bits(Vec<u8>, u32, u32);
    impl Bits {
        fn put(&mut self, v: u32, n: u32) {
            self.1 |= v << self.2;
            self.2 += n;
            while self.2 >= 8 {
                self.0.push(self.1 as u8);
                self.1 >>= 8;
                self.2 -= 8;
            }
        }
        /// Huffman codes go most significant bit first.
        fn code(&mut self, v: u32, n: u32) {
            self.put(v.reverse_bits() >> (32 - n), n);
        }
        fn symbol(&mut self, s: u32) {
            match s {
                0..=143 => self.code(0x30 + s, 8),
                144..=255 => self.code(0x190 + s - 144, 9),
                256..=279 => self.code(s - 256, 7),
                _ => self.code(0xC0 + s - 280, 8),
            }
        }
        /// Splits a length or distance in base code, extra bits and their value.
        fn split(v: u32, per_step: u32) -> (u32, u32, u32) {
            let group = 1 << per_step;
            if v < group * 2 {
                return (v, 0, 0);
            }
            let extra = v.ilog2() - per_step;
            ((extra + 1) * group + (v >> extra) - group, extra, v & ((1 << extra) - 1))
        }
    }
    let mut out = Bits(Vec::new(), 0, 0);
    out.put(0b011, 3);
    let mut i = 0;
    while i < raw.len() {
        let run = |d: usize| if d > i { 0 } else { (0..258.min(raw.len() - i)).take_while(|k| raw[i + k] == raw[i + k - d]).count() };
        let (near, above) = (run(3), run(row));
        let (len, distance) = if above >= near { (above, row) } else { (near, 3) };
        if len < 4 || distance > 32768 {
            out.symbol(u32::from(raw[i]));
            i += 1;
            continue;
        }
        if len == 258 {
            out.symbol(285);
        } else {
            let (code, extra, value) = Bits::split(len as u32 - 3, 2);
            out.symbol(257 + code);
            out.put(value, extra);
        }
        let (code, extra, value) = Bits::split(distance as u32 - 1, 1);
        out.code(code, 5);
        out.put(value, extra);
        i += len;
    }
    out.symbol(256);
    out.put(0, 7);
    out.0
}
