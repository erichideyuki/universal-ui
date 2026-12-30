// SPDX-License-Identifier: MPL-2.0

//! The formats of a pixel, and the loops over a row of them. The loops are
//! here, and not in what calls them, because they are most of the time of a
//! paint: each format writes its own.

use uui_scene::{Image, ImageAlpha, Rgb};

/// A pixel of a buffer, in the format of the screen it goes to, so that the
/// copy converts nothing.
pub trait Pixel: Copy + Default + PartialEq + core::fmt::Debug + 'static {
    /// The format has so few colours that a gradient or an image mixes near ones, by the
    /// place of each pixel in a block of this side; 1 where it does not. For
    /// `uui_core::Ui::take_slides`.
    const TILE: i32 = 1;

    /// The nearest to a colour.
    fn new(color: Rgb) -> Self;

    /// The colour, as near as the format keeps it.
    fn rgb(self) -> Rgb;

    /// Each colour component becomes the largest minus it.
    fn invert(self) -> Self;

    /// `color` over a row, as much as `cover` says of each pixel.
    fn cover(row: &mut [Self], cover: &[u8], color: Rgb);

    /// `color` over a row with the same opacity everywhere.
    /// The pixels are those of [`Pixel::cover`]: a shape is painted with both.
    fn veil(row: &mut [Self], color: Rgb, alpha: u8);

    /// Puts back a row that was painted over, as much as `alpha` leaves of it:
    /// 0 is all of `old`, 255 is what is there.
    fn unveil(row: &mut [Self], old: &[Self], alpha: u8);

    /// A row of one colour of a gradient; `x` and `y` are where it starts in
    /// the window. A format of few colours mixes two near ones.
    fn shade(row: &mut [Self], x: i32, y: i32, color: Rgb);

    /// A row of an image over a row.
    fn image(row: &mut [Self], from: &[u32], alpha: ImageAlpha, x: i32, y: i32);
}

/// A pixel in the byte order of the canvas of a browser: red, green, blue and
/// 255 in memory of a little-endian machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rgba(pub u32);

/// A pixel with an opacity of its own, `0xAARRGGBB` and premultiplied: what a program draws apart, over nothing, to show it later
/// as an [`Image`] with [`ImageAlpha::Premultiplied`]. The default is nothing. [`Pixel::rgb`] is its colour over black.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Argb(pub u32);

/// A pixel of 16 bits: 5 of red, 6 of green, 5 of blue, from the highest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rgb565(pub u16);

/// 32 bits with four components of 8, in any order: mixing is the same in all.
trait Word: Pixel {
    fn word(self) -> u32;
    fn of(word: u32) -> Self;
}

const PAIR: u32 = 0x00FF_00FF;

/// Mixes two pixels as [`uui_scene::shape::mix`] does, two components at a
/// time. `a * (255 - t) + b * t` is `a * 255 + (b - a) * t`; the whole sum of a
/// pair is right even when one difference is negative, because no component of
/// the result is.
#[inline(always)]
fn mix(a: u32, b: u32, t: u32) -> u32 {
    #[inline(always)]
    fn pair(a: u32, b: u32, t: u32) -> u32 {
        let v = ((a << 8) - a).wrapping_add(b.wrapping_sub(a).wrapping_mul(t)).wrapping_add(0x007F_007F);
        // the division by 255 of a number of up to 16 bits
        ((v + 0x0001_0001 + (v >> 8 & PAIR)) >> 8) & PAIR
    }
    pair(a & PAIR, b & PAIR, t) | pair(a >> 8 & PAIR, b >> 8 & PAIR, t) << 8
}

/// A row of one colour. In parts of eight, because the compiler does not do it by
/// itself for a processor without vectors, and most of what is painted is this.
#[inline]
pub(crate) fn fill<P: Copy>(row: &mut [P], color: P) {
    let (parts, rest) = row.as_chunks_mut::<8>();
    parts.iter_mut().for_each(|part| *part = [color; 8]);
    rest.iter_mut().for_each(|p| *p = color);
}

fn cover32<W: Word>(row: &mut [W], cover: &[u8], ink: W) {
    // most of a glyph is empty and a good part is full: four at a time
    let ((row, row_end), (cover, cover_end)) = (row.as_chunks_mut::<4>(), cover.as_chunks::<4>());
    let one = |d: &mut W, a: u8| match a {
        0 => {}
        255 => *d = ink,
        a => *d = W::of(mix(d.word(), ink.word(), a.into())),
    };
    for (d, a) in row.iter_mut().zip(cover) {
        match u32::from_ne_bytes(*a) {
            0 => {}
            u32::MAX => d.fill(ink),
            _ => d.iter_mut().zip(a).for_each(|(d, a)| one(d, *a)),
        }
    }
    row_end.iter_mut().zip(cover_end).for_each(|(d, a)| one(d, *a));
}

fn veil32<W: Word>(row: &mut [W], ink: W, alpha: u8) {
    // what is below is mostly one colour: the last one, and what it became
    let ink = ink.word();
    let mut last = W::default().word();
    let mut mixed = W::of(mix(last, ink, alpha.into()));
    let (parts, rest) = row.as_chunks_mut::<4>();
    for part in parts {
        // four like the one before, without a jump for each
        let [a, b, c, d] = part.map(W::word);
        if (a ^ last) | (b ^ last) | (c ^ last) | (d ^ last) == 0 {
            *part = [mixed; 4];
        } else {
            part.iter_mut().for_each(|d| (last, mixed) = veiled(d, last, mixed, ink, alpha));
        }
    }
    rest.iter_mut().for_each(|d| (last, mixed) = veiled(d, last, mixed, ink, alpha));
}

/// One pixel of a veil, given the one before and what it became.
#[inline(always)]
fn veiled<W: Word>(d: &mut W, last: u32, mixed: W, ink: u32, alpha: u8) -> (u32, W) {
    let now = d.word();
    *d = if now == last { mixed } else { W::of(mix(now, ink, alpha.into())) };
    (now, *d)
}

fn unveil32<W: Word>(row: &mut [W], old: &[W], alpha: u8) {
    // most of a layer is one colour over another, or did not change
    let mut last = (W::default(), W::default());
    let mut mixed = last.0;
    for (d, old) in row.iter_mut().zip(old) {
        if d == old {
            continue;
        }
        if (*d, *old) != last {
            last = (*d, *old);
            mixed = W::of(mix(old.word(), d.word(), alpha.into()));
        }
        *d = mixed;
    }
}

/// A premultiplied pixel over a colour.
fn over(below: Rgb, s: u32) -> Rgb {
    let keep = 255 - (s >> 24);
    let one = |shift: u32| ((s >> shift & 0xFF) + ((below >> shift & 0xFF) * keep + 127) / 255).min(255) << shift;
    one(16) | one(8) | one(0)
}

fn image<P: Pixel>(row: &mut [P], from: &[u32], alpha: ImageAlpha, one: impl Fn(usize, Rgb) -> P) {
    for (i, (d, s)) in row.iter_mut().zip(from).enumerate() {
        match (alpha, s >> 24) {
            (ImageAlpha::Opaque, _) | (_, 255) => *d = one(i, s & 0x00FF_FFFF),
            (_, 0) if *s == 0 => {}
            _ => *d = one(i, over(d.rgb(), *s)),
        }
    }
}

macro_rules! word {
    ($name:ty, $wrap:expr, $word:expr) => {
        impl Word for $name {
            #[inline(always)]
            fn word(self) -> u32 {
                $word(self)
            }
            #[inline(always)]
            fn of(word: u32) -> $name {
                $wrap(word)
            }
        }
    };
}

word!(u32, |w| w, |p| p);
word!(Rgba, Rgba, |p: Rgba| p.0);
// with an opaque ink over it, the opacity is mixed as a fourth colour
word!(Argb, Argb, |p: Argb| p.0);

/// `0x00RRGGBB`, the order of a 32-bit bitmap of Windows and of X11.
impl Pixel for u32 {
    #[inline]
    fn new(color: Rgb) -> u32 {
        color
    }

    #[inline]
    fn rgb(self) -> Rgb {
        self & 0x00FF_FFFF
    }

    #[inline]
    fn invert(self) -> u32 {
        self ^ 0x00FF_FFFF
    }

    fn cover(row: &mut [u32], cover: &[u8], color: Rgb) {
        cover32(row, cover, color);
    }

    fn veil(row: &mut [u32], color: Rgb, alpha: u8) {
        veil32(row, color, alpha);
    }

    fn unveil(row: &mut [u32], old: &[u32], alpha: u8) {
        unveil32(row, old, alpha);
    }

    fn shade(row: &mut [u32], _: i32, _: i32, color: Rgb) {
        fill(row, color);
    }

    fn image(row: &mut [u32], from: &[u32], alpha: ImageAlpha, _: i32, _: i32) {
        image(row, from, alpha, |_, c| c);
    }
}

impl Pixel for Rgba {
    #[inline]
    fn new(color: Rgb) -> Rgba {
        Rgba(0xFF00_0000 | (color & 0xFF) << 16 | (color & 0xFF00) | (color >> 16 & 0xFF))
    }

    #[inline]
    fn rgb(self) -> Rgb {
        (self.0 & 0xFF) << 16 | (self.0 & 0xFF00) | (self.0 >> 16 & 0xFF)
    }

    #[inline]
    fn invert(self) -> Rgba {
        Rgba(self.0 ^ 0x00FF_FFFF)
    }

    fn cover(row: &mut [Rgba], cover: &[u8], color: Rgb) {
        cover32(row, cover, Rgba::new(color));
    }

    fn veil(row: &mut [Rgba], color: Rgb, alpha: u8) {
        veil32(row, Rgba::new(color), alpha);
    }

    fn unveil(row: &mut [Rgba], old: &[Rgba], alpha: u8) {
        unveil32(row, old, alpha);
    }

    fn shade(row: &mut [Rgba], _: i32, _: i32, color: Rgb) {
        fill(row, Rgba::new(color));
    }

    fn image(row: &mut [Rgba], from: &[u32], alpha: ImageAlpha, _: i32, _: i32) {
        image(row, from, alpha, |_, c| Rgba::new(c));
    }
}

impl Pixel for Argb {
    #[inline]
    fn new(color: Rgb) -> Argb {
        Argb(0xFF00_0000 | color)
    }

    #[inline]
    fn rgb(self) -> Rgb {
        self.0 & 0x00FF_FFFF
    }

    #[inline]
    fn invert(self) -> Argb {
        // of a colour multiplied by the opacity, the largest there is
        Argb(((self.0 >> 24) * 0x01_0101 - (self.0 & 0x00FF_FFFF)) | (self.0 & 0xFF00_0000))
    }

    fn cover(row: &mut [Argb], cover: &[u8], color: Rgb) {
        cover32(row, cover, Argb::new(color));
    }

    fn veil(row: &mut [Argb], color: Rgb, alpha: u8) {
        veil32(row, Argb::new(color), alpha);
    }

    fn unveil(row: &mut [Argb], old: &[Argb], alpha: u8) {
        unveil32(row, old, alpha);
    }

    fn shade(row: &mut [Argb], _: i32, _: i32, color: Rgb) {
        fill(row, Argb::new(color));
    }

    fn image(row: &mut [Argb], from: &[u32], alpha: ImageAlpha, _: i32, _: i32) {
        for (d, s) in row.iter_mut().zip(from) {
            let keep = 255 - (s >> 24);
            if alpha == ImageAlpha::Opaque || keep == 0 {
                *d = Argb(s | 0xFF00_0000);
            } else if *s != 0 {
                let below = ((d.0 >> 24) * keep + 127) / 255;
                *d = Argb(over(d.rgb(), *s) | ((s >> 24) + below) << 24);
            }
        }
    }
}

/// Order in which the pixels of a 4 × 4 block take the higher of two colours
/// (the matrix of Bayer).
const ORDER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

impl Rgb565 {
    /// A colour of the format, the one below or the one above, by the place.
    #[inline]
    fn dithered(color: Rgb, x: i32, y: i32) -> Rgb565 {
        let step = u32::from(ORDER[(y & 3) as usize][(x & 3) as usize]) * 16 + 8;
        let part = |shift: u32, most: u32| (((color >> shift & 0xFF) * most + step) / 255) as u16;
        Rgb565(part(16, 31) << 11 | part(8, 63) << 5 | part(0, 31))
    }

    /// The three components apart.
    #[inline(always)]
    fn spread(self) -> u32 {
        (u32::from(self.0) | u32::from(self.0) << 16) & SPREAD
    }

    /// Itself with `ink`, whose components are apart, over it in `a` of 32 steps.
    #[inline(always)]
    fn mix(self, ink: u32, a: u32) -> Rgb565 {
        let v = ((self.spread() * (32 - a) + ink * a) >> 5) & SPREAD;
        Rgb565((v | v >> 16) as u16)
    }
}

/// Coverage in 32 steps, as many as there are of red and blue.
#[inline(always)]
fn steps(cover: u8) -> u32 {
    (u32::from(cover) + 4) >> 3
}

/// The three components apart, with room above each for a product by up to 32.
const SPREAD: u32 = 0x07E0_F81F;

impl Pixel for Rgb565 {
    const TILE: i32 = 4;

    #[inline]
    fn new(color: Rgb) -> Rgb565 {
        let part = |shift: u32, most: u32| (((color >> shift & 0xFF) * most * 2 + 255) / 510) as u16;
        Rgb565(part(16, 31) << 11 | part(8, 63) << 5 | part(0, 31))
    }

    #[inline]
    fn rgb(self) -> Rgb {
        let (r, g, b) = (u32::from(self.0) >> 11, u32::from(self.0) >> 5 & 63, u32::from(self.0) & 31);
        (r << 3 | r >> 2) << 16 | (g << 2 | g >> 4) << 8 | (b << 3 | b >> 2)
    }

    #[inline]
    fn invert(self) -> Rgb565 {
        Rgb565(!self.0)
    }

    fn cover(row: &mut [Rgb565], cover: &[u8], color: Rgb) {
        let ink = Rgb565::new(color);
        let wide = ink.spread();
        for (d, a) in row.iter_mut().zip(cover) {
            match steps(*a) {
                0 => {}
                32 => *d = ink,
                a => *d = d.mix(wide, a),
            }
        }
    }

    fn veil(row: &mut [Rgb565], color: Rgb, alpha: u8) {
        let (wide, a) = (Rgb565::new(color).spread(), steps(alpha));
        row.iter_mut().for_each(|d| *d = d.mix(wide, a));
    }

    fn unveil(row: &mut [Rgb565], old: &[Rgb565], alpha: u8) {
        let a = steps(alpha);
        row.iter_mut().zip(old).filter(|(d, old)| d != old).for_each(|(d, old)| *d = old.mix(d.spread(), a));
    }

    fn shade(row: &mut [Rgb565], x: i32, y: i32, color: Rgb) {
        let four = [0, 1, 2, 3].map(|i| Rgb565::dithered(color, x + i, y));
        if four == [four[0]; 4] {
            return row.fill(four[0]);
        }
        row.chunks_mut(4).for_each(|part| part.copy_from_slice(&four[..part.len()]));
    }

    fn image(row: &mut [Rgb565], from: &[u32], alpha: ImageAlpha, x: i32, y: i32) {
        image(row, from, alpha, |i, c| Rgb565::dithered(c, x + i as i32, y));
    }
}

/// The part of an image row a target shows.
pub(crate) fn part<'a>(image: &Image<'a>, row: i32, from: i32, len: usize) -> &'a [u32] {
    let at = row as usize * image.stride + from as usize;
    &image.pixels[at..at + len]
}

#[cfg(test)]
mod tests {
    use super::*;
    use uui_scene::shape;

    #[test]
    fn mixing_in_pairs_is_the_same_as_one_by_one() {
        // each component alone, every value
        for a in 0..=255u32 {
            for b in (0..=255).step_by(3).chain([255]) {
                for t in 0..=255u32 {
                    let want = (a * (255 - t) + b * t + 127) / 255;
                    // neighbours at the other end, to catch a carry
                    let (x, y) = (a << 24 | (255 - a) << 16 | a << 8 | (255 - a), b << 24 | (255 - b) << 16 | b << 8 | (255 - b));
                    let other = ((255 - a) * (255 - t) + (255 - b) * t + 127) / 255;
                    assert_eq!(mix(x, y, t), want << 24 | other << 16 | want << 8 | other, "{a} {b} {t}");
                }
            }
        }
        assert_eq!(mix(0x12_3456, 0xFE_DCBA, 77), shape::mix(0x12_3456, 0xFE_DCBA, 77));
    }

    #[test]
    fn a_colour_goes_to_16_bits_and_back() {
        for v in 0..=255u32 {
            let p = Rgb565::new(v * 0x01_0101);
            let back = p.rgb();
            assert!((back >> 16).abs_diff(v) <= 4 && (back >> 8 & 0xFF).abs_diff(v) <= 2, "{v} became {back:06x}");
            assert_eq!(Rgb565::new(back), p, "{v}");
        }
        // a gradient keeps its pure ends, and in the middle it has two colours
        for (x, y) in (0..4).flat_map(|y| (0..4).map(move |x| (x, y))) {
            assert_eq!((Rgb565::dithered(0, x, y).0, Rgb565::dithered(0xFF_FFFF, x, y).0), (0, 0xFFFF));
        }
        let mut row = [Rgb565(0); 6];
        Rgb565::shade(&mut row, 1, 0, 0x80_8080);
        assert!(row[0] != row[1] && row[0] == row[4]);
    }
}
