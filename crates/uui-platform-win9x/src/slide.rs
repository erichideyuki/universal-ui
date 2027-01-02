// SPDX-License-Identifier: MPL-2.0

//! Moves on the screen what scrolled. As in `uui-platform-win32`, for a window
//! that nobody else paints in.

use alloc::vec::Vec;

use uui_core::{Rect, Slide};

use crate::common;
use crate::sys::*;

fn moved(r: Rect, by: (i32, i32)) -> Rect {
    [r[0] + by.0, r[1] + by.1, r[2] + by.0, r[3] + by.1]
}

/// Moves the pixels of `s`; what could not be moved goes to `damage`, whose places keep what they have: they are painted
/// after.
pub fn slide(hwnd: Handle, dc: Handle, s: &Slide, damage: &mut Vec<Rect>) {
    let by = (s.dx, s.dy);
    let Some(to) = common(s.area, moved(s.area, by)) else { return };
    let painted: Vec<Rect> = damage.iter().filter_map(|d| common(*d, to)).collect();
    let mut add = |r: Rect| {
        if let Some(r) = common(r, to)
            && !damage.iter().any(|d| common(*d, r) == Some(r))
        {
            damage.push(r);
        }
    };
    // nothing is over it
    let shows_whole = || {
        let mut shown = [0; 4];
        // SAFETY: writes one rectangle.
        unsafe { GetClipBox(dc, &mut shown) == 2 && common(shown, s.area) == Some(s.area) }
    };
    let mut lost = [0; 4];
    let moves = if painted.is_empty() {
        // SAFETY: a DC of the window, with rectangles that are there.
        unsafe { ScrollDC(dc, s.dx, s.dy, &s.area, &s.area, 0, &mut lost) != 0 }
    } else {
        shows_whole() && {
            // SAFETY: what is changed in the DC is put back.
            let copied = unsafe {
                let saved = SaveDC(dc);
                for r in painted {
                    ExcludeClipRect(dc, r[0], r[1], r[2], r[3]);
                }
                let copied = BitBlt(dc, to[0], to[1], to[2] - to[0], to[3] - to[1], dc, to[0] - by.0, to[1] - by.1, 0x00CC_0020) != 0;
                RestoreDC(dc, saved);
                copied
            };
            copied && shows_whole()
        }
    };
    if !moves {
        return add(to);
    }
    add(lost);
    // what still waited to be painted went along
    let mut waits = [0; 4];
    // SAFETY: only asks.
    if unsafe { GetUpdateRect(hwnd, &mut waits, 0) } != 0 {
        add(moved(waits, by));
    }
}
