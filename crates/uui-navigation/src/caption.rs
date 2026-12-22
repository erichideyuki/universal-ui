// SPDX-License-Identifier: MPL-2.0

//! Where the caption buttons go, from the shape the frame theme declares. The
//! window frame paints them there and the scaffold keeps its appbars clear of
//! them (`docs/scaffold.md` A4, A9, T1).

use alloc::vec::Vec;

use uui_core::{CaptionAlign, CaptionButton, CaptionShape, Place, Rect, Side};

/// Which buttons the window offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptionButtons {
    /// Minimize.
    pub minimize: bool,
    /// Maximize, or restore.
    pub maximize: bool,
    /// Restore is shown in place of maximize.
    pub maximized: bool,
}

impl Default for CaptionButtons {
    fn default() -> CaptionButtons {
        CaptionButtons { minimize: true, maximize: true, maximized: false }
    }
}

/// The buttons in a first row of height `row` at the top of `inner` (the
/// window without its border), from left to right.
pub fn caption_buttons(shape: &CaptionShape, inner: Rect, row: i32, unified: bool, offer: CaptionButtons) -> Vec<(CaptionButton, Place, Rect)> {
    let (h, scale) = match shape.align {
        CaptionAlign::Stretch { most } if unified => {
            let h = row.min(most).max(0);
            (h, (h, shape.button_height.max(1)))
        }
        _ => (shape.button_height.min(row).max(0), (1, 1)),
    };
    let y = inner[1]
        + match shape.align {
            CaptionAlign::Centre => (row - h) / 2,
            // where they are in the separate bar, however tall the row
            CaptionAlign::Top => (shape.height.min(row) - h).max(0) / 2,
            CaptionAlign::Stretch { .. } => 0,
        };
    let wide = |b: CaptionButton| {
        let w = if b == CaptionButton::Close { shape.close_width } else { shape.width };
        (w * scale.0 + scale.1 / 2) / scale.1
    };
    let buttons: Vec<CaptionButton> = shape
        .order
        .iter()
        .filter_map(|&b| match b {
            CaptionButton::Minimize => offer.minimize.then_some(b),
            CaptionButton::Maximize => offer.maximize.then_some(if offer.maximized { CaptionButton::Restore } else { b }),
            _ => Some(b),
        })
        .collect();
    let margin = if unified { shape.unified_margin } else { shape.margin };
    // a negative margin puts the last button over the border, which a maximized window does not have
    let margin = if offer.maximized { margin.max(0) } else { margin };
    let total: i32 = buttons.iter().map(|b| wide(*b)).sum::<i32>() + shape.gap * (buttons.len() as i32 - 1).max(0);
    let mut x = match shape.side {
        Side::Left => inner[0] + margin,
        Side::Right => inner[2] - margin - total,
    };
    let n = buttons.len();
    let mut out: Vec<(CaptionButton, Place, Rect)> = Vec::new();
    if shape.system_box {
        out.push((CaptionButton::SystemMenu, Place::Only, [inner[0], y, inner[0] + wide(CaptionButton::SystemMenu), y + h]));
    }
    for (i, b) in buttons.into_iter().enumerate() {
        let w = wide(b);
        out.push((b, Place::of(i, n), [x, y, x + w, y + h]));
        x += w + shape.gap;
    }
    out
}

/// How much the buttons take from the left and from the right of that row, in a
/// unified title bar.
pub fn caption_room(shape: &CaptionShape, width: i32, row: i32, offer: CaptionButtons) -> (i32, i32) {
    let (mut left, mut right) = (0, 0);
    for (button, _, r) in caption_buttons(shape, [0, 0, width, row], row, true, offer) {
        if button == CaptionButton::SystemMenu || shape.side == Side::Left {
            left = left.max(r[2]);
        } else {
            right = right.max(width - r[0]);
        }
    }
    (left, right)
}
