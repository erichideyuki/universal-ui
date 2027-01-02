// SPDX-License-Identifier: MPL-2.0

//! A glass in a window from right to left: the letters over it are not turned over, whether they are seen through or not.

use uui_glass::{Below, Glazed, Pane};
use uui_render_soft::{Argb, Pixels};
use uui_scene::{Mask, MaskDepth, Mirror, Rect, Rgb, Target, upright};

const SIZE: (i32, i32) = (150, 70);
const PLACE: Rect = [20, 10, 80, 60];
const GLASS: Rgb = 0x00F0_F4F8;

fn paint(f: impl FnOnce(&mut dyn Target)) -> Vec<u32> {
    let mut data = vec![Argb::default(); (SIZE.0 * SIZE.1) as usize];
    f(&mut Pixels::new(&mut data, SIZE.0, SIZE.1));
    data.into_iter().map(|p| p.0).collect()
}

#[test]
fn a_letter_over_a_glass_is_upright() {
    // wider than the pieces in which the glass takes it, and not the same from both sides
    let bits: Vec<u8> = (0..20 * 9).map(|i| if i % 20 <= i / 20 * 2 { 255 } else { (i % 20 * 4) as u8 }).collect();
    let letter = Mask { width: 20, height: 9, stride: 20, depth: MaskDepth::A8, bits: &bits };
    let panes = [Pane { solid: GLASS, tint: GLASS, alpha: 150 }];
    for color in [0x0012_3456, GLASS] {
        let turned = paint(|t| {
            let mirror = &mut Mirror { target: t, sum: SIZE.0 };
            upright(&mut Glazed::new(mirror, Below::Clear, &panes, None), PLACE, |t| t.mask(24, 14, &letter, color));
        });
        let x = SIZE.0 - PLACE[2] + 24 - PLACE[0];
        let plain = paint(|t| Glazed::new(t, Below::Clear, &panes, None).mask(x, 14, &letter, color));
        assert!(plain.iter().any(|p| *p != 0));
        assert_eq!(turned, plain, "{color:06X}");
    }
}
