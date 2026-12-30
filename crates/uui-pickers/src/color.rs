// SPDX-License-Identifier: MPL-2.0

//! Colours in whole numbers: hue, saturation and brightness, lighter and darker ones, and those of the palette.

use alloc::format;
use alloc::string::String;

use uui_core::Rgb;
use uui_core::shape::mix;

/// Whole of a saturation or a brightness.
pub(crate) const WHOLE: i32 = 1000;
/// Last hue, in degrees: it is the first one again.
pub(crate) const TURN: i32 = 360;

/// A colour of a [`Palette`](crate::Palette), with the name its tip shows and a screen reader says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swatch {
    /// The colour, `0x00RRGGBB`.
    pub color: Rgb,
    /// Its name; without one it is told as `#RRGGBB`.
    pub name: String,
}

impl From<Rgb> for Swatch {
    fn from(color: Rgb) -> Swatch {
        Swatch { color, name: String::new() }
    }
}

impl From<(&str, Rgb)> for Swatch {
    fn from((name, color): (&str, Rgb)) -> Swatch {
        Swatch { color, name: name.into() }
    }
}

/// Ten colours for the last row of a palette, of our own choice. The names are in English: an app in another language gives its
/// own.
pub const STANDARD_COLORS: [(&str, Rgb); 10] = [
    ("Red", 0xD13B3B),
    ("Orange", 0xE8833A),
    ("Yellow", 0xF2C744),
    ("Lime", 0x9CC63F),
    ("Green", 0x3E9B57),
    ("Teal", 0x2A9D9B),
    ("Blue", 0x3A7BD5),
    ("Indigo", 0x4B4FBF),
    ("Purple", 0x8C4FB8),
    ("Pink", 0xD4568F),
];

/// Five colours made of one, from the lightest to the darkest: three lighter and two darker, or all darker than one that is
/// almost white, and all lighter than one that is almost black.
pub fn shades(color: Rgb) -> [Rgb; 5] {
    const WHITE: Rgb = 0xFF_FFFF;
    let [r, g, b] = parts(color);
    let steps = match () {
        () if r.min(g).min(b) > 0xE0 => [(0, 13), (0, 38), (0, 64), (0, 115), (0, 166)],
        () if r.max(g).max(b) < 0x20 => [(WHITE, 179), (WHITE, 128), (WHITE, 89), (WHITE, 51), (WHITE, 26)],
        () => [(WHITE, 192), (WHITE, 128), (WHITE, 64), (0, 64), (0, 128)],
    };
    steps.map(|(to, share)| mix(color, to, share))
}

fn parts(color: Rgb) -> [i32; 3] {
    [16, 8, 0].map(|s| (color >> s & 0xFF) as i32)
}

/// As it is written and read: `#RRGGBB`.
pub(crate) fn hex(color: Rgb) -> String {
    format!("#{:06X}", color & 0xFF_FFFF)
}

/// Six digits, with or without the mark before them.
pub(crate) fn read_hex(text: &str) -> Option<Rgb> {
    let digits = text.trim();
    let digits = digits.strip_prefix('#').unwrap_or(digits);
    let all = digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit());
    all.then(|| Rgb::from_str_radix(digits, 16).ok()).flatten()
}

/// Black or white, the one that is seen better over a colour.
pub(crate) fn ink_over(color: Rgb) -> Rgb {
    let [r, g, b] = parts(color).map(|v| v * v);
    // the luminance of WCAG with a gamma of 2, where the contrast with black and with white is the same
    if (2126 * r / 100 + 7152 * g / 100 + 722 * b / 100) * 10 > 65025 * 179 { 0 } else { 0xFF_FFFF }
}

/// Hue in degrees up to [`TURN`]; saturation and brightness up to [`WHOLE`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hsv {
    pub hue: i32,
    pub sat: i32,
    pub val: i32,
}

impl Hsv {
    /// Of a colour. A grey has no hue and black no saturation: those stay as they are in `before`.
    pub fn of(color: Rgb, before: Hsv) -> Hsv {
        let [r, g, b] = parts(color);
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        let span = most - least;
        let val = (most * WHOLE + 127) / 255;
        if span == 0 {
            return Hsv { hue: before.hue, sat: if most == 0 { before.sat } else { 0 }, val };
        }
        let (from, by) = match most {
            m if m == r => (0, g - b),
            m if m == g => (120, b - r),
            _ => (240, r - g),
        };
        let hue = (from + (by * 120 + span).div_euclid(2 * span)).rem_euclid(TURN);
        // it may be on the last hue, which is the same
        let hue = if hue == 0 && before.hue == TURN { TURN } else { hue };
        Hsv { hue, sat: (span * WHOLE + most / 2) / most, val }
    }

    pub fn rgb(self) -> Rgb {
        let (sixth, along) = (self.hue.rem_euclid(TURN) / 60, self.hue.rem_euclid(60));
        // of 60 parts of the saturation, how many are taken from a component
        let part = |taken: i32| {
            let whole = i64::from(WHOLE * 60) - i64::from(self.sat * taken);
            let all = i64::from(WHOLE) * i64::from(WHOLE * 60);
            ((255 * i64::from(self.val) * whole + all / 2) / all) as Rgb
        };
        let (high, low, falls, grows) = (part(0), part(60), part(along), part(60 - along));
        let [r, g, b] = match sixth {
            0 => [high, grows, low],
            1 => [falls, high, low],
            2 => [low, high, grows],
            3 => [low, falls, high],
            4 => [grows, low, high],
            _ => [high, low, falls],
        };
        r << 16 | g << 8 | b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Hsv = Hsv { hue: 0, sat: 0, val: 0 };

    /// Colours all over the cube.
    fn many() -> impl Iterator<Item = Rgb> {
        (0..4096u32).map(|i| ((i & 0xF) << 16 | (i >> 4 & 0xF) << 8 | i >> 8) * 0x11)
    }

    #[test]
    fn the_corners_and_the_way_back() {
        for (color, hue) in [(0xFF0000, 0), (0xFFFF00, 60), (0x00FF00, 120), (0x00FFFF, 180), (0x0000FF, 240), (0xFF00FF, 300)] {
            let hsv = Hsv::of(color, NONE);
            assert_eq!((hsv, hsv.rgb()), (Hsv { hue, sat: WHOLE, val: WHOLE }, color));
        }
        assert_eq!(Hsv { hue: TURN, sat: WHOLE, val: WHOLE }.rgb(), 0xFF0000);
        // to the degree, no component goes far
        for color in many() {
            let back = Hsv::of(color, NONE).rgb();
            assert!(parts(color).iter().zip(parts(back)).all(|(a, b)| (a - b).abs() <= 3), "{color:06X} {back:06X}");
        }
    }

    #[test]
    fn a_grey_keeps_the_hue() {
        let before = Hsv { hue: 210, sat: 700, val: 500 };
        assert_eq!(Hsv::of(0x808080, before), Hsv { hue: 210, sat: 0, val: 502 });
        assert_eq!(Hsv::of(0, before), Hsv { val: 0, ..before });
    }

    #[test]
    fn hexadecimal() {
        assert_eq!((read_hex(" #3a7bD5 "), read_hex("3A7BD5"), hex(0x3A7BD5).as_str()), (Some(0x3A7BD5), Some(0x3A7BD5), "#3A7BD5"));
        assert_eq!(["", "#", "#12345", "#1234567", "+12345", "#GG0000", "é1234"].map(read_hex), [None; 7]);
    }

    #[test]
    fn shades_are_all_different_and_get_darker() {
        for color in STANDARD_COLORS.map(|c| c.1).into_iter().chain([0, 0xFFFFFF, 0xE7E6E6, 0x101820, 0xFFFF00]) {
            let sum = |c: Rgb| parts(c).iter().sum::<i32>();
            let all = shades(color);
            assert!(all.windows(2).all(|w| sum(w[0]) > sum(w[1])) && !all.contains(&color), "{color:06X}: {all:06X?}");
        }
    }

    #[test]
    fn the_mark_is_seen_over_any_colour() {
        let light = |c: Rgb| {
            let [r, g, b] = parts(c).map(|v| {
                let v = f64::from(v) / 255.0;
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
        };
        for color in many() {
            let (a, b) = (light(color), light(ink_over(color)));
            assert!(a.max(b) / a.min(b) > 4.0, "{color:06X}");
        }
    }
}
