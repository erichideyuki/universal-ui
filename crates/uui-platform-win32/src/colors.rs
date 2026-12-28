// SPDX-License-Identifier: MPL-2.0

//! Screens of few colours. The themes are told how many there are, and on one of
//! 256 the colours of a theme that are not of the system are asked for in a palette.
//!
//! The copy to the window looks for the nearest colour in the palette of the DC and
//! not in that of the system, so the twenty of the system are in it too.

use std::cell::Cell;

use uui_core::{Rgb, ScreenColors};

use crate::win::*;

/// The colours that the system keeps on such a screen (`GetStockObject`, `DEFAULT_PALETTE`).
const STATIC: [Rgb; 20] = [
    0x000000, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xC0C0C0, 0xC0DCC0, 0xA6CAF0, 0xFFFBF0, 0xA0A0A4, 0x808080, 0xFF0000,
    0x00FF00, 0xFFFF00, 0x0000FF, 0xFF00FF, 0x00FFFF, 0xFFFFFF,
];

/// How many colours a DC has.
pub fn colors_of(dc: Handle) -> ScreenColors {
    // SAFETY: only asks; `BITSPIXEL` and `PLANES`.
    match unsafe { GetDeviceCaps(dc, 12) * GetDeviceCaps(dc, 14) } {
        1..=4 => ScreenColors::C16,
        5..=8 => ScreenColors::C256,
        _ => ScreenColors::Many,
    }
}

/// `LOGPALETTE`: the version and how many, and then each colour as red, green, blue and no flags.
fn entries(own: &[Rgb]) -> Vec<u32> {
    let all = STATIC.iter().chain(own).map(|c| (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 & 0xFF);
    let count = (STATIC.len() + own.len()) as u32;
    [count << 16 | 0x300].into_iter().chain(all).collect()
}

thread_local! {
    /// The last palette, and of which colours: a window has one theme, and nearly always all have the same.
    static LAST: Cell<(&'static [Rgb], Handle)> = const { Cell::new((&[], 0)) };
}

/// The palette of a theme in a DC, until it is dropped.
pub struct Palette {
    dc: Handle,
    before: Handle,
}

impl Palette {
    /// Nothing where the screen has more colours, or the theme asks for none.
    pub fn select(dc: Handle, own: &'static [Rgb]) -> Option<Palette> {
        if own.is_empty() || colors_of(dc) != ScreenColors::C256 {
            return None;
        }
        let (of, mut palette) = LAST.get();
        if of != own || palette == 0 {
            // SAFETY: the structure has as many colours as it says. The one before is in no DC: each one is
            // taken out where it was put in.
            unsafe {
                if palette != 0 {
                    DeleteObject(palette);
                }
                palette = CreatePalette(entries(own).as_ptr());
            }
            LAST.set((own, palette));
        }
        // SAFETY: a palette of ours in a DC that is being painted on. In the window of the user it comes
        // first, and in the others it takes what is left.
        let before = unsafe { SelectPalette(dc, palette, 0) };
        (before != 0).then(|| {
            // SAFETY: as above.
            unsafe { RealizePalette(dc) };
            Palette { dc, before }
        })
    }
}

impl Drop for Palette {
    fn drop(&mut self) {
        // SAFETY: the one that was there.
        unsafe { SelectPalette(self.dc, self.before, 1) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_palette_has_the_colours_of_the_system_and_those_of_the_theme() {
        let all = entries(&[0xECECEC, 0x000048]);
        assert_eq!((all.len(), all[0]), (23, 22 << 16 | 0x300));
        // red first
        assert_eq!(all[2], 0x000080);
        assert_eq!(all[22], 0x480000);
    }

    #[test]
    fn a_screen_of_many_colours_needs_none() {
        // SAFETY: a DC in memory, given back.
        unsafe {
            let dc = CreateCompatibleDC(0);
            assert!(colors_of(dc) == ScreenColors::Many || GetDeviceCaps(dc, 12) <= 8);
            if colors_of(dc) == ScreenColors::Many {
                assert!(Palette::select(dc, &[0xECECEC]).is_none());
            }
            DeleteDC(dc);
        }
    }
}
