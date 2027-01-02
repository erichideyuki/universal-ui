// SPDX-License-Identifier: MPL-2.0

//! The line around a window of round corners. In the systems that have such windows it is translucent, and a window of this one cannot be: so what is right
//! outside of it on the screen is read, and the line is that, a little nearer to grey.

use alloc::vec;
use alloc::vec::Vec;
use core::ptr::null_mut;

use uui_core::shape::{Corners, Smoothing, intersect, stroke_round};
use uui_core::{Rect, Rgb, Target};

use crate::sys::*;

/// The pixels right outside each side: from left to right, or from the top down.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Around {
    top: Vec<Rgb>,
    bottom: Vec<Rgb>,
    left: Vec<Rgb>,
    right: Vec<Rgb>,
}

/// What a line of `0x757575`, as that of Windows 11, makes of what is behind it.
fn line(behind: Rgb) -> Rgb {
    let part = |shift: u32| ((behind >> shift & 0xFF) * 7 + 0x75 * 3) / 10;
    part(16) << 16 | part(8) << 8 | part(0)
}

/// What is behind all the windows, as the system draws it: its picture or its colour, and its size, which is that of the screen.
pub fn wallpaper() -> (Vec<Rgb>, (i32, i32)) {
    // SAFETY: an image of ours of that size, filled with the colour of the desktop, for the system to draw over; all is given back.
    unsafe {
        let (w, h) = (GetSystemMetrics(0).max(1), GetSystemMetrics(1).max(1));
        // `COLOR_BACKGROUND`, which has the blue first
        let c = GetSysColor(1);
        let mut out = vec![(c & 0xFF) << 16 | c & 0xFF00 | c >> 16 & 0xFF; (w * h) as usize];
        let (screen, mut bits) = (GetDC(0), null_mut::<u32>());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateDIBSection(dc, &BitmapInfo::new(w, h, 32), 0, &mut bits, 0, 0);
        if !bits.is_null() {
            let old = SelectObject(dc, bitmap);
            core::ptr::copy_nonoverlapping(out.as_ptr(), bits, out.len());
            if PaintDesktop(dc) != 0 {
                GdiFlush();
                out.iter_mut().zip(core::slice::from_raw_parts(bits, (w * h) as usize)).for_each(|(o, b)| *o = b & 0x00FF_FFFF);
            }
            SelectObject(dc, old);
            DeleteObject(bitmap);
        }
        DeleteDC(dc);
        ReleaseDC(0, screen);
        (out, (w, h))
    }
}

/// The pixels of a part of the screen, row by row.
pub fn read(r: Rect) -> Vec<Rgb> {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    let (mut bits, len) = (null_mut::<u32>(), (w.max(0) * h.max(0)) as usize);
    if len == 0 {
        return Vec::new();
    }
    // SAFETY: an image of ours of that size, read after the system is done with it, and all given back. What is out of the screen stays as it is.
    unsafe {
        let screen = GetDC(0);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateDIBSection(dc, &BitmapInfo::new(w, h, 32), 0, &mut bits, 0, 0);
        let mut out = vec![0; len];
        if !bits.is_null() {
            let old = SelectObject(dc, bitmap);
            BitBlt(dc, 0, 0, w, h, screen, r[0], r[1], 0x00CC_0020);
            GdiFlush();
            out.iter_mut().zip(core::slice::from_raw_parts(bits, len)).for_each(|(o, b)| *o = b & 0x00FF_FFFF);
            SelectObject(dc, old);
            DeleteObject(bitmap);
        }
        DeleteDC(dc);
        ReleaseDC(0, screen);
        out
    }
}

impl Around {
    /// Reads them from the screen, for a window at `r` on it.
    pub fn read(r: Rect) -> Around {
        Around { top: read([r[0], r[1] - 1, r[2], r[1]]), bottom: read([r[0], r[3], r[2], r[3] + 1]), left: read([r[0] - 1, r[1], r[0], r[3]]), right: read([r[2], r[1], r[2] + 1, r[3]]) }
    }

    /// The parts of a window of this size where the line is.
    pub fn parts((w, h): (i32, i32), c: Corners) -> [Rect; 4] {
        let (top, bottom) = (c.tl.max(c.tr).max(1), c.bl.max(c.br).max(1));
        [[0, 0, w, top], [0, h - bottom, w, h], [0, top, 1, h - bottom], [w - 1, top, w, h - bottom]]
    }

    /// Draws it over what was painted in the window.
    pub fn draw(&self, t: &mut dyn Target, (w, h): (i32, i32), c: Corners, thick: i32) {
        if self.top.len() != w as usize || self.left.len() != h as usize {
            // it was read for another size: the next one is on its way
            return;
        }
        // the straight sides, each run of one colour at once
        let mut runs = |pixels: &[Rgb], from: i32, to: i32, place: &dyn Fn(i32, i32) -> Rect| {
            let mut i = from;
            while i < to {
                let color = pixels[i as usize];
                let end = (i + 1..to).find(|n| pixels[*n as usize] != color).unwrap_or(to);
                t.fill(place(i, end), line(color));
                i = end;
            }
        };
        runs(&self.top, c.tl, w - c.tr, &|a, b| [a, 0, b, thick]);
        runs(&self.bottom, c.bl, w - c.br, &|a, b| [a, h - thick, b, h]);
        runs(&self.left, c.tl, h - c.bl, &|a, b| [0, a, thick, b]);
        runs(&self.right, c.tr, h - c.br, &|a, b| [w - thick, a, w, b]);
        // the corners, each softened into what is beside it
        let all = [
            ([0, 0, c.tl, c.tl], self.top[0], true, true),
            ([w - c.tr, 0, w, c.tr], self.top[w as usize - 1], false, true),
            ([0, h - c.bl, c.bl, h], self.bottom[0], true, false),
            ([w - c.br, h - c.br, w, h], self.bottom[w as usize - 1], false, false),
        ];
        let clip = t.clip();
        for (q, behind, left, top) in all {
            let n = q[2] - q[0];
            t.set_clip(intersect(clip, q));
            for i in 0..n {
                let out = crate::out_of_corner(n, i);
                let y = if top { q[1] + i } else { q[3] - 1 - i };
                t.fill(if left { [q[0], y, q[0] + out, y + 1] } else { [q[2] - out, y, q[2], y + 1] }, behind);
            }
            stroke_round(t, [0, 0, w, h], c, thick, line(behind), Smoothing::Smooth);
        }
        t.set_clip(clip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_near_what_is_behind_it() {
        assert_eq!(line(0xFF_FFFF), 0xD5_D5D5);
        assert_eq!(line(0x00_8080), 0x23_7C7C);
        assert_eq!(line(0), 0x23_2323);
    }
}
