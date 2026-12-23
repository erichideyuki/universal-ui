// SPDX-License-Identifier: MPL-2.0

//! The icons at the scales every theme is tested at.

use uui_controls::{Icon, draw_icon};
use uui_core::{Scale, Scaled};
use uui_testkit::marks::{SCALES, extent};
use uui_testkit::{Shot, check, shot};

const BACK: u32 = 0xFF_FF_FF;

/// Sides of the icons of the themes, in logical pixels.
const SIDES: [i32; 4] = [16, 18, 20, 24];

/// `side` and `room` are in display pixels.
fn icon(scale: Scale, icon: Icon, side: i32, room: i32) -> Shot {
    shot(room, room, BACK, |t| draw_icon(&mut Scaled { target: t, scale }, icon, [0, 0, room, room], side, 0, false))
}

/// Every icon side with every side of the button around it.
fn sizes() -> impl Iterator<Item = (Scale, i32, i32)> {
    SCALES.into_iter().flat_map(|s| SIDES.into_iter().flat_map(move |side| [side, 22, 28, 40].map(|room| (s, s.px(side), s.px(room.max(side))))))
}

#[test]
fn symmetric_icons_are_exactly_in_the_middle() {
    for (scale, side, room) in sizes() {
        for i in [Icon::Plus, Icon::Close, Icon::Min, Icon::Max, Icon::Menu, Icon::Grid, Icon::More, Icon::UpDown, Icon::App, Icon::Code, Icon::Gear] {
            let s = icon(scale, i, side, room);
            // a stroke through the middle: half a pixel off when it has to be
            let stroke = extent(&icon(scale, Icon::Min, side, room), |c| c != BACK).unwrap();
            let odd = (stroke[1] + stroke[3] - room).abs();
            assert!(odd <= 1, "{side} in {room}");
            let across = matches!(i, Icon::Plus | Icon::Gear) as i32 * odd;
            let down = matches!(i, Icon::Plus | Icon::Gear | Icon::Min | Icon::Menu) as i32 * odd;
            for y in 0..room - down {
                for x in 0..room - across {
                    let (mx, my) = (room - 1 - across - x, room - 1 - down - y);
                    let mirror = if matches!(i, Icon::App) { s.at(mx, y) } else { s.at(mx, my) };
                    assert_eq!(s.at(x, y), mirror, "{i:?} of {side} in {room}");
                }
            }
        }
    }
}

#[test]
fn straight_strokes_are_never_grey() {
    for (scale, side, room) in sizes() {
        // away from the round ends, a column through the lines and a row through the sides
        let mid = room / 2;
        for i in [Icon::Menu, Icon::Min, Icon::Max, Icon::Plus, Icon::SideBar] {
            let s = icon(scale, i, side, room);
            let near = mid - side / 6;
            for k in 0..room {
                for p in [s.at(near, k), s.at(k, near)] {
                    let ends = matches!(i, Icon::Menu | Icon::Min) && p == s.at(k, near);
                    assert!(p == 0 || p == BACK || ends, "{i:?} of {side} in {room}: {p:06X}");
                }
            }
        }
    }
}

#[test]
fn an_icon_has_one_weight_in_any_room() {
    for scale in SCALES {
        for side in SIDES.map(|s| scale.px(s)) {
            let ink = |i: Icon, room: i32| {
                let s = icon(scale, i, side, room);
                s.pixels.iter().map(|c| 255 - (c & 0xFF)).sum::<u32>() as f32 / 255.0
            };
            for i in Icon::ALL {
                let (even, odd) = (ink(i, side + 10), ink(i, side + 11));
                // the lines move by at most a pixel, with the same thickness
                assert!((even - odd).abs() <= even.max(odd) * 0.16 + 2.0, "{i:?} of {side}: {even} and {odd}");
            }
            // a line on its own: the same rows of ink
            let rows = |room: i32| extent(&icon(scale, Icon::Min, side, room), |c| c != BACK).map(|r| r[3] - r[1]);
            assert_eq!(rows(side + 10), rows(side + 11));
        }
    }
}

#[test]
fn up_is_down_upside_down() {
    for (scale, side, room) in sizes() {
        let (up, down) = (icon(scale, Icon::Up, side, room), icon(scale, Icon::Chevron, side, room));
        for y in 0..room {
            for x in 0..room {
                assert_eq!(up.at(x, y), down.at(x, room - 1 - y), "{side} in {room}");
            }
        }
    }
}

#[test]
fn no_icon_leaves_its_square() {
    for (scale, side, _) in sizes() {
        for i in Icon::ALL {
            let room = side + 20;
            let r = extent(&icon(scale, i, side, room), |c| c != BACK).unwrap();
            assert!(r[0] >= 9 && r[1] >= 9 && r[2] <= room - 9 && r[3] <= room - 9, "{i:?} of {side}: {r:?}");
        }
    }
}

/// Rows of ink of a lone horizontal stroke.
fn weight(scale: Scale, side: i32) -> i32 {
    let r = extent(&icon(scale, Icon::Min, side, side + 10), |c| c != BACK).unwrap();
    r[3] - r[1]
}

#[test]
fn icons_side_by_side_have_one_weight() {
    for scale in SCALES {
        // an icon, one cut by a low row, one as high as a small line, a fold mark
        for step in [&[12, 13, 14, 16][..], &[18, 20, 24]] {
            let found: Vec<i32> = step.iter().map(|side| weight(scale, scale.px(*side))).collect();
            assert!(found.iter().all(|w| *w == found[0]), "{step:?} at {scale:?}: {found:?}");
        }
        assert!(weight(scale, scale.px(16)) < weight(scale, scale.px(24)));
    }
}

#[test]
fn small_icons_keep_the_room_between_their_strokes() {
    for scale in SCALES {
        for side in 12..=24 {
            let side = scale.px(side);
            let s = icon(scale, Icon::Trash, side, side);
            // half way down the body: its sides, and room between each two lines
            let y = side * 11 / 18;
            let empty: Vec<bool> = (0..side).map(|x| s.at(x, y) == BACK).collect();
            let rooms = empty.chunk_by(|a, b| a == b).filter(|c| c[0]).count();
            assert_eq!(rooms, 4, "{side} at {scale:?}: {empty:?}");
            // and the four squares of the grid are apart
            assert_eq!(icon(scale, Icon::Grid, side, side).at(side / 2, side / 2), BACK, "{side} at {scale:?}");
        }
    }
}

#[test]
fn reference_sheet() {
    let sides = [12, 13, 14, 16, 18, 20, 24];
    let half = Icon::ALL.len() / 2;
    let rows = || [100, 125, 150].into_iter().map(|p| Scale::ratio(p, 100)).flat_map(move |s| sides.map(|side| (s, s.px(side))));
    let height: i32 = rows().map(|(_, side)| 2 * (side + 4)).sum();
    let sheet = shot(half as i32 * 40, height, BACK, |t| {
        let mut y = 2;
        for (scale, side) in rows() {
            for icons in Icon::ALL.chunks(half) {
                for (i, icon) in icons.iter().enumerate() {
                    let x = 2 + i as i32 * 40;
                    draw_icon(&mut Scaled { target: &mut *t, scale }, *icon, [x, y, x + side, y + side], side, 0x20_20_20, false);
                }
                y += side + 4;
            }
        }
    });
    check(env!("CARGO_MANIFEST_DIR"), "icons", &sheet);
}
