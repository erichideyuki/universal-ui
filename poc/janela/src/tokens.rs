// SPDX-License-Identifier: MPL-2.0
//! The dimensions of the three styles (Material 3 reference, Lite, Lite superdense) and the colour mix, moved out of
//! `lite.rs` so that the components and the themes can use them without importing an app. Mechanical move: no value
//! changed. The colour scheme type (`Scheme`) already lives in `lite_colors.rs`.
//! Destination: `uui-theme-material` (core tokens).

pub(crate) const FULL: i32 = 999;

pub struct Radii {
    pub(crate) card: i32,
    pub(crate) btn: i32,
    pub(crate) ibtn: i32,
    pub(crate) search: i32,
    pub(crate) rail_open: i32,
    pub(crate) rail_item: i32,
    pub(crate) menu: i32,
    pub(crate) menu_item: i32,
    pub(crate) fab: i32,
    pub(crate) field: i32,
    pub(crate) chip: i32,
    pub(crate) avatar: i32,
    pub(crate) bar: i32,
    pub(crate) sw: i32,
    pub(crate) list: i32,
}

/// As dimensões de um estilo: as mesmas do mockup.
pub struct Tokens {
    pub(crate) btn: i32,
    pub(crate) bpad: i32,
    pub(crate) field: i32,
    pub(crate) search: i32,
    pub(crate) item: i32,
    pub(crate) list: i32,
    pub(crate) chip: i32,
    pub(crate) icon: i32,
    pub(crate) sicon: i32,
    pub(crate) cb: i32,
    pub(crate) row: i32,
    pub(crate) bar: i32,
    pub(crate) tab: i32,
    pub(crate) pad: i32,
    pub(crate) margin: i32,
    pub(crate) gap: i32,
    pub(crate) lgap: i32,
    pub(crate) ui: i32,
    pub(crate) body: i32,
    pub(crate) small: i32,
    pub(crate) title: i32,
    pub(crate) av: i32,
    pub(crate) rail: i32,
    pub(crate) rail_open: i32,
    pub(crate) nav_open: i32,
    pub(crate) sw: [i32; 2],
    pub(crate) shadow: bool,
    pub(crate) r: Radii,
}

pub(crate) static STYLES: [Tokens; 3] = [
    Tokens {
        btn: 40, bpad: 24, field: 56, search: 56, item: 48, list: 56, chip: 32, icon: 24, sicon: 18, cb: 18, row: 36, bar: 36, tab: 48,
        pad: 16, margin: 24, gap: 16, lgap: 8, ui: 14, body: 14, small: 12, title: 22, av: 40, rail: 80, rail_open: 240, nav_open: 56, sw: [52, 32], shadow: true,
        r: Radii { card: 12, btn: FULL, ibtn: FULL, search: FULL, rail_open: FULL, rail_item: FULL, menu: 4, menu_item: 0, fab: 16, field: 4, chip: 8, avatar: FULL, bar: 4, sw: FULL, list: 0 },
    },
    Tokens {
        btn: 32, bpad: 16, field: 40, search: 40, item: 32, list: 36, chip: 28, icon: 20, sicon: 16, cb: 16, row: 28, bar: 32, tab: 40,
        pad: 16, margin: 16, gap: 12, lgap: 8, ui: 13, body: 14, small: 12, title: 20, av: 36, rail: 76, rail_open: 216, nav_open: 40, sw: [40, 22], shadow: false,
        r: Radii { card: 12, btn: 12, ibtn: 8, search: 12, rail_open: 12, rail_item: 8, menu: 8, menu_item: 8, fab: 8, field: 4, chip: 8, avatar: 8, bar: 4, sw: 8, list: 8 },
    },
    Tokens {
        btn: 24, bpad: 12, field: 30, search: 30, item: 24, list: 26, chip: 22, icon: 16, sicon: 13, cb: 13, row: 22, bar: 24, tab: 30,
        pad: 12, margin: 12, gap: 8, lgap: 6, ui: 12, body: 13, small: 11, title: 17, av: 28, rail: 64, rail_open: 176, nav_open: 30, sw: [30, 16], shadow: false,
        r: Radii { card: 9, btn: 9, ibtn: 6, search: 9, rail_open: 9, rail_item: 6, menu: 6, menu_item: 6, fab: 6, field: 3, chip: 6, avatar: 6, bar: 3, sw: 6, list: 6 },
    },
];

pub(crate) fn mix(a: u32, b: u32, pct: u32) -> u32 {
    let ch = |shift: u32| {
        let (p, q) = ((a >> shift & 0xFF) as i32, (b >> shift & 0xFF) as i32);
        ((p + (q - p) * pct as i32 / 100) as u32) << shift
    };
    ch(0) | ch(8) | ch(16)
}
