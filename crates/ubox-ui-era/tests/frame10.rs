// SPDX-License-Identifier: MPL-2.0

//! The 10/11 frame against the bridge spec w11/01 ("Moldura padrão de janela do
//! Windows 11", `universal-box/docs/plataformas/w11/01-moldura-de-janela.md`).
//!
//! Every expected value carries its origin in a comment: `w11/01 §n` is a
//! number read from that section of the spec; `nosso` marks a value that is our
//! own choice, declared in `ORIGEM.md`. Everything is drawn off-screen.

use ubox_ui_era::{
    CLOSE_HOVER, Canvas, FRAME10_DPIS, Frame10Button, Frame10ButtonState, Frame10Colors,
    Frame10Layout, Frame10Metrics, Frame10Part, Frame10State, Frame10Style, Frame10WindowState,
    HOVER_FADE_IN_MS, HOVER_FADE_OUT_MS, caption_button_width_for_dpi, hover_level, paint_10, rgb,
};

const NORMAL: Frame10WindowState = Frame10WindowState::Normal;
const MAXIMIZED: Frame10WindowState = Frame10WindowState::Maximized;

fn m(dpi: u32) -> Frame10Metrics {
    Frame10Metrics::for_dpi(dpi).expect("measured DPI")
}

fn grey(v: u8) -> u32 {
    rgb(v, v, v)
}

/// A COLORREF from a canvas pixel (`0x00RRGGBB`).
fn colorref(pixel: u32) -> u32 {
    rgb((pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8)
}

fn channels(c: u32) -> [i32; 3] {
    [
        (c & 0xFF) as i32,
        ((c >> 8) & 0xFF) as i32,
        ((c >> 16) & 0xFF) as i32,
    ]
}

fn assert_near(actual: u32, expected: [i32; 3], tolerance: i32, what: &str) {
    let a = channels(actual);
    for i in 0..3 {
        assert!(
            (a[i] - expected[i]).abs() <= tolerance,
            "{what}: {a:?} vs {expected:?} (±{tolerance})"
        );
    }
}

struct Scene {
    pixels: Vec<u32>,
    width: i32,
}

impl Scene {
    fn at(&self, x: i32, y: i32) -> u32 {
        colorref(self.pixels[(y * self.width + x) as usize])
    }
}

/// Paints a frame over a canvas filled with `behind` (a COLORREF).
fn paint(layout: &Frame10Layout, style: &Frame10Style, state: &Frame10State, behind: u32) -> Scene {
    let (w, h) = (layout.width, layout.height);
    let fill = channels(behind);
    let px = (fill[0] as u32) << 16 | (fill[1] as u32) << 8 | fill[2] as u32;
    let mut pixels = vec![px; (w * h) as usize];
    let mut canvas = Canvas::new(&mut pixels, w, h);
    paint_10(&mut canvas, layout, style, state);
    Scene { pixels, width: w }
}

// ---------------------------------------------------------------- geometry

#[test]
fn only_the_five_measured_dpis_have_metrics() {
    // w11/01 §1.1: 96, 120, 144, 168, 192.
    assert_eq!(FRAME10_DPIS, [96, 120, 144, 168, 192]);
    for dpi in FRAME10_DPIS {
        assert!(Frame10Metrics::for_dpi(dpi).is_some());
    }
    // Outside them the spec has no rule: the caller builds the set.
    for dpi in [72, 100, 108, 216, 240, 288] {
        assert_eq!(Frame10Metrics::for_dpi(dpi), None);
    }
}

#[test]
fn frame_bar_and_border_follow_the_tables() {
    // (dpi, side frame, top = bar, SM_CYCAPTION, visible border, invisible band)
    // w11/01 §1.1 (lados e baixo, topo, SM_CYCAPTION) and §1.2 (borda, faixa).
    let table = [
        (96, 8, 31, 23, 1, 7),
        (120, 9, 38, 29, 1, 8),
        (144, 11, 45, 34, 2, 9),
        (168, 12, 52, 40, 2, 10),
        (192, 13, 58, 45, 2, 11),
    ];
    for (dpi, frame, bar, cycaption, border, invisible) in table {
        let m = m(dpi);
        assert_eq!(m.frame, frame, "{dpi}: frame");
        assert_eq!(m.caption, bar, "{dpi}: bar");
        assert_eq!(m.caption_maximized, cycaption, "{dpi}: SM_CYCAPTION");
        assert_eq!(m.border, border, "{dpi}: border");
        assert_eq!(m.invisible(), invisible, "{dpi}: invisible band");
        // w11/01 §1.1: top = SM_CYCAPTION + SM_CYFRAME + SM_CXPADDEDBORDER = SM_CYCAPTION + side.
        assert_eq!(m.caption, m.caption_maximized + m.frame, "{dpi}: top rule");
    }
}

#[test]
fn corner_radius_is_about_eight_times_the_scale() {
    // w11/01 §1.2: 8, 9 to 10, 12, 14, 16 (≈ 8 × scale).
    let ranges = [
        (96, 8, 8),
        (120, 9, 10),
        (144, 12, 12),
        (168, 14, 14),
        (192, 16, 16),
    ];
    for (dpi, lo, hi) in ranges {
        let r = m(dpi).corner_radius;
        assert!((lo..=hi).contains(&r), "{dpi}: radius {r}");
    }
}

#[test]
fn caption_buttons_follow_the_table() {
    // (dpi, box widths min/max/close, height, pitch, starts at y, glyph, stroke)
    // w11/01 §1.3 and §2.
    let table = [
        (96, [45, 45, 45], 29, 46, 1, 10, 1),
        (120, [58, 58, 58], 36, 59, 1, 12, 1),
        (144, [69, 69, 69], 42, 70, 2, 15, 1),
        (168, [80, 80, 80], 49, 81, 2, 15, 1),
        (192, [92, 91, 92], 55, 93, 2, 20, 2),
    ];
    for (dpi, widths, height, pitch, top, glyph, stroke) in table {
        let m = m(dpi);
        assert_eq!(m.button_widths, widths, "{dpi}: widths");
        assert_eq!(m.button_height(), height, "{dpi}: height");
        // w11/01 §2: height = bar − top border − 1.
        assert_eq!(m.button_height(), m.caption - m.border - 1);
        assert_eq!(m.button_pitch(0), pitch, "{dpi}: pitch");
        assert_eq!(m.button_gap, 1, "{dpi}: 1 px between boxes");
        assert_eq!(m.glyph, glyph, "{dpi}: glyph");
        assert_eq!(m.stroke, stroke, "{dpi}: stroke");
        // w11/01 §1.3: smoothed stroke at 150 % and 175 % only.
        assert_eq!(m.stroke_smoothed, dpi == 144 || dpi == 168);

        let width = 600;
        let layout = Frame10Layout::new(width, 400, m, NORMAL, true);
        let [min, max, close] = layout.buttons;
        // The close box touches the inside of the right visible border.
        assert_eq!(
            close[2],
            width - m.invisible() - m.border,
            "{dpi}: close right"
        );
        for (i, b) in layout.buttons.iter().enumerate() {
            assert_eq!(b[2] - b[0], widths[i], "{dpi}: box {i} width");
            assert_eq!(b[1], top, "{dpi}: box {i} top");
            assert_eq!(b[3] - b[1], height, "{dpi}: box {i} height");
            // One bar row between the box and the client area.
            assert_eq!(b[3], layout.client[1] - 1, "{dpi}: box {i} bottom");
        }
        assert_eq!(max[0] - min[2], 1, "{dpi}: gap min/max");
        assert_eq!(close[0] - max[2], 1, "{dpi}: gap max/close");
    }
}

#[test]
fn boxes_of_a_500_px_window_at_100_percent() {
    // w11/01 §1.3: boxes at x 355–399, 401–445, 447–491 (inclusive) for the
    // probe window whose close ends at 491.
    let layout = Frame10Layout::new(500, 300, m(96), NORMAL, true);
    assert_eq!(layout.buttons[0], [355, 1, 400, 30]);
    assert_eq!(layout.buttons[1], [401, 1, 446, 30]);
    assert_eq!(layout.buttons[2], [447, 1, 492, 30]);
    // w11/01 §1.1: client 8 from the sides and the bottom, 31 from the top.
    assert_eq!(layout.client, [8, 31, 492, 292]);
    assert_eq!(layout.visible, [7, 0, 493, 293]);
}

#[test]
fn button_width_off_the_table_is_46_times_the_scale() {
    // Table values, w11/01 §1.3; elsewhere ≈ 46 × scale, w11/01 §2 [H].
    assert_eq!(
        FRAME10_DPIS.map(caption_button_width_for_dpi),
        [45, 58, 69, 80, 92]
    );
    assert_eq!(caption_button_width_for_dpi(240), 115);
    assert_eq!(caption_button_width_for_dpi(108), 52);
}

#[test]
fn glyphs_are_centred_in_the_box_at_100_percent() {
    // w11/01 §2 (barra estendida, same place as the normal window): minimize at
    // y = 15; maximize and close from y 10 to 19; 10 × 1 and 10 × 10 (§1.3).
    let layout = Frame10Layout::new(500, 300, m(96), NORMAL, true);
    let style = Frame10Style::default();
    let scene = paint(&layout, &style, &Frame10State::default(), grey(255));
    let bar = grey(243);
    let ink = grey(0);
    let [min, max, close] = layout.glyphs;
    // Minimize: one row of 10 at y = 15.
    for x in min[0]..min[2] {
        assert_eq!(scene.at(x, 15), ink, "minimize stroke x {x}");
        assert_eq!(scene.at(x, 14), bar);
        assert_eq!(scene.at(x, 16), bar);
    }
    assert_eq!(scene.at(min[0] - 1, 15), bar);
    assert_eq!(scene.at(min[2], 15), bar);
    assert_eq!(min[2] - min[0], 10);
    // Maximize: hollow square from y 10 to 19.
    assert_eq!([max[1], max[3]], [10, 20]);
    for y in 10..20 {
        assert_eq!(scene.at(max[0], y), ink);
        assert_eq!(scene.at(max[2] - 1, y), ink);
    }
    assert_eq!(scene.at(max[0] + 4, 14), bar, "hollow");
    assert_eq!(scene.at(max[0], 9), bar);
    assert_eq!(scene.at(max[0], 20), bar);
    // Close: an X in the same square.
    assert_eq!([close[1], close[3]], [10, 20]);
    assert_eq!(scene.at(close[0], 10), ink);
    assert_eq!(scene.at(close[2] - 1, 10), ink);
    assert_eq!(scene.at(close[0], 19), ink);
    assert_eq!(scene.at(close[2] - 1, 19), ink);
    assert_eq!(scene.at(close[0] + 4, 10), bar);
    // Centred horizontally in each box (w11/01 §1.3).
    for i in 0..3 {
        let b = layout.buttons[i];
        let g = layout.glyphs[i];
        let left = g[0] - b[0];
        let right = b[2] - g[2];
        assert!((left - right).abs() <= 1, "glyph {i}: {left} / {right}");
    }
}

#[test]
fn glyph_squares_are_centred_at_every_dpi() {
    for dpi in FRAME10_DPIS {
        let m = m(dpi);
        let layout = Frame10Layout::new(800, 500, m, NORMAL, true);
        for i in 0..3 {
            let b = layout.buttons[i];
            let g = layout.glyphs[i];
            assert_eq!(g[2] - g[0], m.glyph);
            assert_eq!(g[3] - g[1], m.glyph);
            assert!(((g[0] - b[0]) - (b[2] - g[2])).abs() <= 1, "{dpi}: x");
            assert!(((g[1] - b[1]) - (b[3] - g[3])).abs() <= 1, "{dpi}: y");
        }
    }
}

#[test]
fn icon_and_title_positions() {
    // (dpi, icon size, icon drawing start x, text start x, "S" top, "S" bottom)
    // w11/01 §1.4: x from the left visible border (x = 0 is its first pixel;
    // window x 16 = 7 + 9 for the icon at 100 %), y from the visible top.
    let table = [
        (96, 16, 9, 31, 11, 19, 12),
        (120, 20, 10, 38, 14, 24, 15),
        (144, 24, 13, 46, 15, 28, 18),
        (168, 28, 15, 52, 19, 34, 21),
        (192, 32, 16, 58, 22, 38, 24),
    ];
    for (dpi, icon, drawn, text, cap_top, cap_bottom, font) in table {
        let m = m(dpi);
        assert_eq!(m.icon, icon);
        // The cell starts where the drawing was measured to start.
        assert_eq!(m.icon_left, drawn);
        assert_eq!(m.title_left, text);
        assert_eq!(m.title_cap_top, cap_top);
        // nosso: baseline = the row below the capital (rows from §1.4).
        assert_eq!(m.title_baseline, cap_bottom + 1);
        // w11/01 §1.1: lfHeight −12, −15, −18, −21, −24.
        assert_eq!(m.title_font_px, font);
        let with = Frame10Layout::new(600, 400, m, NORMAL, true);
        let without = Frame10Layout::new(600, 400, m, NORMAL, false);
        let cell = with.icon.expect("icon");
        let border_x = with.visible[0];
        assert_eq!(
            [cell[0] - border_x, cell[2] - cell[0], cell[3] - cell[1]],
            [drawn, icon, icon]
        );
        if dpi == 96 {
            // w11/01 §1.4 example: the icon drawing starts at window x 16.
            assert_eq!(cell[0], 16);
            // w11/01 §1.4: the text starts 6 px after the icon at 100 %.
            assert_eq!(with.title[0] - cell[2], 6);
        }
        // w11/01 §1.4: without the icon the title does not move.
        assert_eq!(without.icon, None);
        assert_eq!(with.title, without.title);
        assert_eq!(with.title[0] - border_x, text);
        assert_eq!(with.title[2], with.buttons[0][0]);
    }
}

#[test]
fn maximized_layout() {
    // w11/01 §3, per DPI: bar = SM_CYCAPTION; boxes start at the visible top
    // and end 1 px above the client: 45 × 22, 58 × 28, 69 × 33, 80 × 39, 92 × 44.
    let boxes = [
        (96, 45, 22),
        (120, 58, 28),
        (144, 69, 33),
        (168, 80, 39),
        (192, 92, 44),
    ];
    for (dpi, width, height) in boxes {
        let m = m(dpi);
        let (w, h) = (900 + 2 * m.frame, 500 + 2 * m.frame);
        let max = Frame10Layout::new(w, h, m, MAXIMIZED, true);
        let normal = Frame10Layout::new(w, h, m, NORMAL, true);
        // The visible part is the maximize area: the whole frame off each side.
        assert_eq!(max.visible, [m.frame, m.frame, w - m.frame, h - m.frame]);
        assert_eq!(max.border, 0, "{dpi}: no border");
        assert_eq!(max.corner_radius, 0, "{dpi}: square corners");
        assert_eq!(
            max.client[1] - max.visible[1],
            m.caption_maximized,
            "{dpi}: bar"
        );
        // The client touches the sides and the bottom.
        assert_eq!(
            max.client,
            [
                m.frame,
                m.frame + m.caption_maximized,
                w - m.frame,
                h - m.frame
            ]
        );
        let close = max.buttons[2];
        assert_eq!(
            close[1], max.visible[1],
            "{dpi}: box starts at the visible top"
        );
        assert_eq!(
            close[2], max.visible[2],
            "{dpi}: close touches the right edge"
        );
        assert_eq!(
            [close[2] - close[0], close[3] - close[1]],
            [width, height],
            "{dpi}"
        );
        // The buttons and glyphs keep their window coordinates (w11/01 §3).
        // These compare the code with itself; the §3 icon and title table is
        // checked in `maximized_icon_and_title`.
        assert_eq!(max.glyphs, normal.glyphs, "{dpi}: glyphs");
        for i in 0..3 {
            assert_eq!(
                [max.buttons[i][0], max.buttons[i][2]],
                [normal.buttons[i][0], normal.buttons[i][2]]
            );
        }
        // So the glyphs rise by the frame thickness relative to the visible top.
        assert_eq!(
            max.glyphs[2][1] - max.visible[1],
            normal.glyphs[2][1] - m.frame
        );
    }
    // w11/01 §3 at 100 %: minimize at visible y = 7, maximize and close 2 to 11.
    let m = m(96);
    let max = Frame10Layout::new(916, 516, m, MAXIMIZED, true);
    let top = max.visible[1];
    assert_eq!(max.glyphs[1][1] - top, 2);
    assert_eq!(max.glyphs[1][3] - 1 - top, 11);
    let scene = paint(
        &max,
        &Frame10Style::default(),
        &Frame10State::default(),
        grey(255),
    );
    let g = max.glyphs[0];
    assert_eq!(scene.at(g[0], top + 7), grey(0));
    assert_eq!(scene.at(g[0], top + 6), grey(243));
}

#[test]
fn maximized_has_square_corners_and_no_border() {
    let m = m(96);
    let max = Frame10Layout::new(916, 516, m, MAXIMIZED, true);
    let scene = paint(
        &max,
        &Frame10Style::default(),
        &Frame10State::default(),
        grey(0),
    );
    let [l, t, r, _] = max.visible;
    // w11/01 §3: the bar reaches the visible corners; no border colour.
    assert_eq!(scene.at(l, t), grey(243));
    assert_eq!(scene.at(r - 100, t), grey(243));
    // The frame off the screen is not painted.
    assert_eq!(scene.at(l - 1, t), grey(0));
}

// ---------------------------------------------------------------- hit-test

#[test]
fn resize_bands() {
    // (dpi, sides and bottom, bottom corner width) — w11/01 §1.5; top 9 and top
    // corners 19 at every DPI.
    let table = [
        (96, 8, 18),
        (120, 9, 22),
        (144, 11, 27),
        (168, 12, 31),
        (192, 13, 35),
    ];
    for (dpi, side, bottom_corner) in table {
        let m = m(dpi);
        assert_eq!(
            (m.resize_top, m.resize_top_corner, m.resize_bottom_corner),
            (9, 19, bottom_corner)
        );
        let (w, h) = (700, 500);
        let l = Frame10Layout::new(w, h, m, NORMAL, true);
        let mid = 200;
        assert_eq!(l.hit(side - 1, mid), Frame10Part::Left, "{dpi}");
        assert_eq!(l.hit(side, mid), Frame10Part::Client, "{dpi}");
        assert_eq!(l.hit(w - side, mid), Frame10Part::Right, "{dpi}");
        assert_eq!(l.hit(w - side - 1, mid), Frame10Part::Client, "{dpi}");
        assert_eq!(l.hit(300, h - side), Frame10Part::Bottom, "{dpi}");
        assert_eq!(l.hit(300, h - side - 1), Frame10Part::Client, "{dpi}");
        assert_eq!(
            l.hit(bottom_corner - 1, h - 1),
            Frame10Part::BottomLeft,
            "{dpi}"
        );
        assert_eq!(l.hit(bottom_corner, h - 1), Frame10Part::Bottom, "{dpi}");
        assert_eq!(
            l.hit(w - bottom_corner, h - 1),
            Frame10Part::BottomRight,
            "{dpi}"
        );
        // Top: 9 px inside the visible bar.
        assert_eq!(l.hit(200, 8), Frame10Part::Top, "{dpi}");
        assert_eq!(l.hit(200, 9), Frame10Part::Caption, "{dpi}");
        assert_eq!(l.hit(18, 0), Frame10Part::TopLeft, "{dpi}");
        assert_eq!(l.hit(19, 0), Frame10Part::Top, "{dpi}");
        // Over the caption buttons the band keeps rows 0 to 7: w11/01 §1.5 at
        // 100 %; at the other DPIs it is our choice [H].
        assert_eq!(l.hit(w - 19, 7), Frame10Part::TopRight, "{dpi}");
        assert_eq!(l.hit(w - 1, 8), Frame10Part::TopRight, "{dpi}");
        assert_eq!(l.hit(-1, 0), Frame10Part::Nowhere);
        assert_eq!(l.hit(w, 0), Frame10Part::Nowhere);
    }
}

#[test]
fn click_zones_are_the_drawn_boxes() {
    // w11/01 §1.3: the click zones are the drawn boxes (355–399, 401–445,
    // 447–491 at 100 %), with the 1 px gaps being the bar.
    let l = Frame10Layout::new(500, 300, m(96), NORMAL, true);
    let y = 20;
    assert_eq!(l.hit(354, y), Frame10Part::Caption);
    assert_eq!(l.hit(355, y), Frame10Part::Button(Frame10Button::Minimize));
    assert_eq!(l.hit(399, y), Frame10Part::Button(Frame10Button::Minimize));
    assert_eq!(l.hit(400, y), Frame10Part::Caption);
    assert_eq!(l.hit(401, y), Frame10Part::Button(Frame10Button::Maximize));
    assert_eq!(l.hit(446, y), Frame10Part::Caption);
    assert_eq!(l.hit(447, y), Frame10Part::Button(Frame10Button::Close));
    assert_eq!(l.hit(491, y), Frame10Part::Button(Frame10Button::Close));
    assert_eq!(l.hit(492, y), Frame10Part::Right);
    // The row between the boxes and the client is the bar.
    assert_eq!(l.hit(450, 30), Frame10Part::Caption);
    // w11/01 §1.5 at 100 %: the top band covers rows 0 to 7 over the buttons.
    assert_eq!(l.hit(420, 7), Frame10Part::Top);
    assert_eq!(l.hit(420, 8), Frame10Part::Button(Frame10Button::Maximize));
    // w11/01 §1.5: over the buttons the band has 8 rows, also where the top-right
    // corner lies over close; row 8 is already close.
    assert_eq!(l.hit(485, 7), Frame10Part::TopRight);
    assert_eq!(l.hit(485, 8), Frame10Part::Button(Frame10Button::Close));
    // w11/01 §1.5: HTSYSMENU from x 8 to 26, below the top band, at 100 %.
    for y in [9, 15, 30] {
        assert_eq!(l.hit(8, y), Frame10Part::SystemMenu, "y {y}");
        assert_eq!(l.hit(26, y), Frame10Part::SystemMenu, "y {y}");
        assert_eq!(l.hit(27, y), Frame10Part::Caption, "y {y}");
    }
    assert_eq!(l.hit(15, 8), Frame10Part::TopLeft);
}

#[test]
fn maximized_has_no_resize_band() {
    // w11/01 §3: the top of the visible rectangle over close is close.
    let m = m(96);
    let l = Frame10Layout::new(916, 516, m, MAXIMIZED, true);
    let close = l.buttons[2];
    assert_eq!(
        l.hit(close[0] + 5, l.visible[1]),
        Frame10Part::Button(Frame10Button::Close)
    );
    assert_eq!(l.hit(l.visible[0], 200), Frame10Part::Client);
    assert_eq!(l.hit(l.visible[0] - 1, 200), Frame10Part::Nowhere);
    assert_eq!(l.hit(300, l.visible[1]), Frame10Part::Caption);
}

// ---------------------------------------------------------------- colours

fn style(dark: bool, accent: bool) -> Frame10Style {
    Frame10Style {
        dark,
        accent: accent.then_some(rgb(0, 120, 212)),
        ..Frame10Style::default()
    }
}

#[test]
fn colours_with_the_accent_off() {
    // w11/01 §4.0 (bar of the active window: the plain grey the spec recommends).
    // (dark, active, bar, title, glyph, hover, hover glyph, close pressed, disabled close)
    let table = [
        (false, true, 243, 0, 0, 233, 0, rgb(199, 64, 49), 199),
        (false, false, 243, 145, 146, 233, 0, CLOSE_HOVER, 225),
        (true, true, 32, 255, 255, 45, 255, rgb(178, 42, 28), 72),
        (true, false, 32, 121, 121, 45, 255, CLOSE_HOVER, 48),
    ];
    for (dark, active, bar, title, glyph, hover, hover_glyph, close_pressed, disabled) in table {
        let c = Frame10Colors::new(&style(dark, false), active);
        let what = format!("dark {dark} active {active}");
        assert_eq!(c.bar, grey(bar), "{what}: bar");
        assert_eq!(c.title, grey(title), "{what}: title");
        assert_eq!(c.glyph, grey(glyph), "{what}: glyph");
        assert_eq!(c.hover, grey(hover), "{what}: hover");
        assert_eq!(c.hover_glyph, grey(hover_glyph), "{what}: hover glyph");
        assert_eq!(c.close_hover, rgb(196, 43, 28), "{what}: close hover");
        assert_eq!(c.close_glyph, grey(255), "{what}: close glyph");
        // Inactive pressed does not exist (pressing activates, §4.0): nosso.
        assert_eq!(c.close_pressed, close_pressed, "{what}: close pressed");
        // w11/01 §5, fechar desabilitado.
        assert_eq!(c.close_disabled, grey(disabled), "{what}: disabled close");
        // Translucent grey border, ≈ 115 at ≈ 41 % (§4.0).
        assert_eq!((c.border, c.border_alpha), (grey(115), 105));
    }
    // Pressed minimize/maximize over the plain bar: not measured. nosso
    // (derived): the §4.0 ratios, ≈ 2.5 % black (light) and ≈ 5 % white (dark).
    assert_eq!(
        Frame10Colors::new(&style(false, false), true).pressed,
        grey(237)
    );
    assert_eq!(
        Frame10Colors::new(&style(true, false), true).pressed,
        grey(43)
    );
}

#[test]
fn colours_with_the_accent_on() {
    // w11/01 §4.1, light and dark alike for the active window.
    for dark in [false, true] {
        let c = Frame10Colors::new(&style(dark, true), true);
        assert_eq!(c.bar, rgb(0, 120, 212));
        assert_eq!(c.title, grey(255));
        assert_eq!(c.glyph, grey(255));
        assert_eq!(c.hover, rgb(15, 128, 215));
        assert_eq!(c.hover_glyph, grey(255));
        assert_eq!(c.pressed, rgb(11, 126, 214));
        assert_eq!(c.close_hover, rgb(196, 43, 28));
        assert_eq!(c.close_pressed, rgb(175, 51, 46));
        assert_eq!(c.close_glyph, grey(255));
        assert_eq!((c.border, c.border_alpha), (rgb(0, 120, 212), 255));
        // The inactive window has exactly the accent-off colours.
        assert_eq!(
            Frame10Colors::new(&style(dark, true), false),
            Frame10Colors::new(&style(dark, false), false)
        );
    }
}

#[test]
fn hover_and_press_over_a_tinted_bar() {
    // w11/01 §4.0: "sobre a barra com tom, a conta é a mesma". Measured bars and
    // results (the bar varies by 1 along the strip, so ±1).
    let light = Frame10Style {
        active_bar: Some(rgb(238, 244, 249)),
        ..Frame10Style::default()
    };
    let c = Frame10Colors::new(&light, true);
    assert_near(c.hover, [229, 235, 239], 1, "light hover");
    assert_near(c.pressed, [232, 239, 243], 1, "light pressed");
    let dark = Frame10Style {
        dark: true,
        active_bar: Some(rgb(28, 33, 35)),
        ..Frame10Style::default()
    };
    let c = Frame10Colors::new(&dark, true);
    assert_near(c.hover, [43, 46, 47], 1, "dark hover");
    assert_near(c.pressed, [40, 43, 44], 2, "dark pressed");
    // Inactive goes back to the plain grey (§4.0).
    assert_eq!(Frame10Colors::new(&light, false).bar, grey(243));
}

#[test]
fn border_is_translucent_over_what_is_behind() {
    // w11/01 §4.0: over black the border reads 47; over pure white ≈ 197.
    let l = Frame10Layout::new(400, 300, m(96), NORMAL, true);
    let s = Frame10Style::default();
    let st = Frame10State::default();
    let x = l.visible[0];
    let black = paint(&l, &s, &st, grey(0));
    let white = paint(&l, &s, &st, grey(255));
    assert_eq!(black.at(x, 150), grey(47));
    assert_eq!(white.at(x, 150), grey(197));
    // Bottom and top borders too (the top equals the sides).
    assert_eq!(black.at(200, l.visible[3] - 1), grey(47));
    assert_eq!(black.at(200, 0), grey(47));
    // The invisible band and the client are not touched.
    assert_eq!(black.at(x - 1, 150), grey(0));
    assert_eq!(black.at(200, 150), grey(0));
    // The accent border is opaque (w11/01 §4.1).
    let accent = paint(&l, &style(false, true), &st, grey(255));
    assert_eq!(accent.at(x, 150), rgb(0, 120, 212));
}

#[test]
fn border_is_two_pixels_from_150_percent() {
    // w11/01 §1.2.
    for dpi in FRAME10_DPIS {
        let m = m(dpi);
        let l = Frame10Layout::new(600, 400, m, NORMAL, true);
        let scene = paint(
            &l,
            &Frame10Style::default(),
            &Frame10State::default(),
            grey(0),
        );
        let x = l.visible[0];
        for i in 0..m.border {
            assert_eq!(scene.at(x + i, 200), grey(47), "{dpi}: border px {i}");
        }
        assert_eq!(scene.at(x + m.border, 200), grey(0), "{dpi}: client");
        assert_eq!(
            scene.at(300, m.border),
            grey(243),
            "{dpi}: bar below top border"
        );
    }
}

#[test]
fn rounded_corners_are_cut() {
    // w11/01 §1.2: rounded corners, radius ≈ 8 × scale; the pixels outside are
    // left to what is behind.
    for dpi in FRAME10_DPIS {
        let m = m(dpi);
        let l = Frame10Layout::new(600, 400, m, NORMAL, true);
        let scene = paint(
            &l,
            &Frame10Style::default(),
            &Frame10State::default(),
            rgb(255, 0, 255),
        );
        let [x0, y0, x1, y1] = l.visible;
        for (x, y) in [(x0, y0), (x1 - 1, y0), (x0, y1 - 1), (x1 - 1, y1 - 1)] {
            assert_eq!(scene.at(x, y), rgb(255, 0, 255), "{dpi}: corner {x},{y}");
            assert!(l.visible_span(y).is_some());
        }
        // Past the radius the edge is straight.
        let (a, b) = l.visible_span(y0 + m.corner_radius).expect("row");
        assert_eq!((a, b), (x0, x1), "{dpi}");
        let (a, _) = l.visible_span(y0).expect("row");
        assert!(
            a > x0 && a - x0 < m.corner_radius,
            "{dpi}: top-row inset {}",
            a - x0
        );
        // The close box is cut by the corner (w11/01 §1.3).
        let close = l.buttons[2];
        let hovered = Frame10State {
            buttons: [
                Default::default(),
                Default::default(),
                Frame10ButtonState {
                    hover: 255,
                    pressed: false,
                },
            ],
            ..Frame10State::default()
        };
        let s = paint(&l, &Frame10Style::default(), &hovered, rgb(255, 0, 255));
        assert_ne!(
            s.at(close[2] - 1, close[1]),
            CLOSE_HOVER,
            "{dpi}: corner cut"
        );
        assert_eq!(
            s.at(close[0], close[1] + 10),
            CLOSE_HOVER,
            "{dpi}: box filled"
        );
    }
}

// ---------------------------------------------------------------- states

fn hovered(index: usize, active: bool) -> Frame10State {
    let mut st = Frame10State {
        active,
        ..Frame10State::default()
    };
    st.buttons[index].hover = 255;
    st
}

#[test]
fn painted_states() {
    let l = Frame10Layout::new(500, 300, m(96), NORMAL, true);
    let probe = |scene: &Scene, i: usize| {
        let b = l.buttons[i];
        (
            scene.at(b[0] + 2, b[1] + 2),
            scene.at(l.glyphs[i][0], l.glyphs[i][1] + 5),
        )
    };
    // Inactive light: the glyph is grey at rest and full black under the
    // pointer (w11/01 §4.0, §5).
    let s = Frame10Style::default();
    let rest = paint(
        &l,
        &s,
        &Frame10State {
            active: false,
            ..Frame10State::default()
        },
        grey(255),
    );
    assert_eq!(probe(&rest, 1), (grey(243), grey(146)));
    let hover = paint(&l, &s, &hovered(1, false), grey(255));
    assert_eq!(probe(&hover, 1), (grey(233), grey(0)));
    // Dark inactive: 121 at rest, 255 under the pointer.
    let d = style(true, false);
    let rest = paint(
        &l,
        &d,
        &Frame10State {
            active: false,
            ..Frame10State::default()
        },
        grey(0),
    );
    assert_eq!(probe(&rest, 1).1, grey(121));
    let hover = paint(&l, &d, &hovered(1, false), grey(0));
    assert_eq!(probe(&hover, 1), (grey(45), grey(255)));
    // Close under the pointer: red with a white X, active or inactive.
    for active in [true, false] {
        let scene = paint(&l, &s, &hovered(2, active), grey(255));
        let g = l.glyphs[2];
        assert_eq!(scene.at(l.buttons[2][0] + 2, 20), CLOSE_HOVER);
        assert_eq!(scene.at(g[0], g[1]), grey(255));
    }
    // Close pressed, light active: 199, 64, 49 (§4.0).
    let mut st = Frame10State::default();
    st.buttons[2].pressed = true;
    let scene = paint(&l, &s, &st, grey(255));
    assert_eq!(scene.at(l.buttons[2][0] + 2, 20), rgb(199, 64, 49));
    // Disabled close: greyed glyph, no hover (§5; hover not measured [H]).
    let mut st = hovered(2, true);
    st.close_disabled = true;
    let scene = paint(&l, &s, &st, grey(255));
    let g = l.glyphs[2];
    assert_eq!(scene.at(g[0], g[1]), grey(199));
    assert_eq!(scene.at(l.buttons[2][0] + 2, 20), grey(243));
    // Accent on, active: white glyph on the accent; hover 15, 128, 215 (§4.1).
    let a = style(false, true);
    let scene = paint(&l, &a, &hovered(0, true), grey(255));
    assert_eq!(probe(&scene, 0).0, rgb(15, 128, 215));
    assert_eq!(scene.at(l.glyphs[0][0], 15), grey(255));
    assert_eq!(scene.at(200, 15), rgb(0, 120, 212));
}

#[test]
fn restore_glyph_replaces_maximize_when_maximized() {
    // w11/01 §3: the maximize glyph becomes restore, same size.
    let m = m(96);
    let normal = Frame10Layout::new(916, 516, m, NORMAL, true);
    let max = Frame10Layout::new(916, 516, m, MAXIMIZED, true);
    let a = paint(
        &normal,
        &Frame10Style::default(),
        &Frame10State::default(),
        grey(255),
    );
    let b = paint(
        &max,
        &Frame10Style::default(),
        &Frame10State::default(),
        grey(255),
    );
    let g = max.glyphs[1];
    let ink = |s: &Scene| {
        let mut out = Vec::new();
        for y in g[1]..g[3] {
            for x in g[0]..g[2] {
                out.push(s.at(x, y) == grey(0));
            }
        }
        out
    };
    assert_ne!(ink(&a), ink(&b), "restore differs from maximize");
    // Same square: something is drawn on its top row and its bottom row.
    assert!((g[0]..g[2]).any(|x| b.at(x, g[1]) == grey(0)));
    assert!((g[0]..g[2]).any(|x| b.at(x, g[3] - 1) == grey(0)));
}

#[test]
fn hover_fade_durations() {
    // w11/01 §5: in ≈ 100 ms, out ≈ 150 to 200 ms; linear is ours.
    assert_eq!(HOVER_FADE_IN_MS, 100);
    assert!((150..=200).contains(&HOVER_FADE_OUT_MS));
    assert_eq!(hover_level(0, true, 0), 0);
    assert_eq!(hover_level(0, true, 50), 127);
    assert_eq!(hover_level(0, true, 100), 255);
    assert_eq!(hover_level(0, true, 1000), 255);
    assert_eq!(hover_level(255, false, HOVER_FADE_OUT_MS), 0);
    assert!(hover_level(255, false, 100) > 0);
    // A half-faded close shows a colour between the bar and the red.
    let l = Frame10Layout::new(500, 300, m(96), NORMAL, true);
    let mut st = Frame10State::default();
    st.buttons[2].hover = 128;
    let scene = paint(&l, &Frame10Style::default(), &st, grey(255));
    let c = channels(scene.at(l.buttons[2][0] + 2, 20));
    assert!(c[0] < 243 && c[0] > 196 && c[1] < 243 && c[1] > 43, "{c:?}");
}

#[test]
fn title_colour_and_shadow() {
    let l = Frame10Layout::new(500, 300, m(96), NORMAL, true);
    let mut canvas_px = vec![0_u32; 500 * 300];
    let mut canvas = Canvas::new(&mut canvas_px, 500, 300);
    let text = paint_10(
        &mut canvas,
        &l,
        &style(true, false),
        &Frame10State {
            active: false,
            ..Frame10State::default()
        },
    );
    // w11/01 §4.0: dark inactive title 121; shadow first pixel 0.24 / 0.43 / 0.14.
    assert_eq!(text.color, grey(121));
    assert_eq!(
        (text.shadow.side, text.shadow.bottom, text.shadow.top),
        (240, 430, 140)
    );
    assert_eq!(text.font_px, 12);
    assert_eq!(text.baseline, 20);
    // w11/01 §1.4: 31 from the left visible border (window x 7 at 100 %).
    assert_eq!(text.title[0], 7 + 31);
}

#[test]
fn narrow_window_drops_boxes_that_do_not_fit() {
    // nosso: the spec has no minimum size. Boxes that would cross the left
    // border are neither drawn nor hit; the title rectangle never inverts.
    let m = m(96);
    let l = Frame10Layout::new(110, 80, m, NORMAL, true);
    assert_eq!(l.shown, [false, true, true]);
    assert!(l.title[2] >= l.title[0]);
    let x = l.buttons[0][0].max(0) + 1;
    assert_ne!(l.hit(x, 20), Frame10Part::Button(Frame10Button::Minimize));
    let scene = paint(
        &l,
        &Frame10Style::default(),
        &Frame10State::default(),
        rgb(255, 0, 255),
    );
    // Nothing is drawn in the invisible band.
    for y in 0..80 {
        assert_eq!(scene.at(0, y), rgb(255, 0, 255));
    }
    let tiny = Frame10Layout::new(20, 20, m, NORMAL, true);
    assert_eq!(tiny.shown, [false, false, false]);
    let _ = paint(
        &tiny,
        &Frame10Style::default(),
        &Frame10State::default(),
        grey(0),
    );
}

#[test]
fn maximized_icon_and_title() {
    // w11/01 §3 table: x from the left edge of the visible area; y of the icon
    // drawing and of the "S" from the visible top. (dpi, icon x, icon y top,
    // text x, "S" top, "S" bottom)
    let table = [
        (96, 2, 1, 24, 3, 11),
        (120, 2, 2, 30, 5, 15),
        (144, 2, 2, 35, 4, 17),
        (168, 3, 3, 40, 7, 22),
        (192, 3, 4, 45, 9, 25),
    ];
    for (dpi, icon_x, icon_y, text_x, cap_top, cap_bottom) in table {
        let m = m(dpi);
        let (w, h) = (900 + 2 * m.frame, 500 + 2 * m.frame);
        let max = Frame10Layout::new(w, h, m, MAXIMIZED, true);
        let normal = Frame10Layout::new(w, h, m, NORMAL, true);
        let [left, top, _, _] = max.visible;
        let cell = max.icon.expect("icon");
        assert_eq!(cell[0] - left, icon_x, "{dpi}: icon x");
        assert_eq!(max.title[0] - left, text_x, "{dpi}: text x");
        // Vertically they rise exactly the frame (§3): same window rows, so the
        // "S" rows of §1.4 minus the frame are the §3 rows.
        assert_eq!(m.title_cap_top - m.frame, cap_top, "{dpi}: S top");
        assert_eq!(
            m.title_baseline - 1 - m.frame,
            cap_bottom,
            "{dpi}: S bottom"
        );
        assert_eq!(max.title_baseline, normal.title_baseline);
        assert_eq!(cell[1], normal.icon.expect("icon")[1], "{dpi}: icon row");
        // nosso: the icon cell is centred in the bar; the §3 drawing rows fall
        // inside it.
        assert!(cell[1] - top <= icon_y, "{dpi}: icon y");
        assert!(cell[3] - top > icon_y, "{dpi}: icon y");
        // The shift from §1.4 (x; y): 7; 8 at 100 %, 13; 13 at 200 %.
        let normal_cell = normal.icon.expect("icon");
        let shift_x = (normal_cell[0] - normal.visible[0]) - (cell[0] - left);
        let expected = match dpi {
            96 => 7,
            120 => 8,
            _ => m.frame,
        };
        assert_eq!(shift_x, expected, "{dpi}: x shift");
        assert_eq!(cell[1] - top, normal_cell[1] - m.frame, "{dpi}: y shift");
    }
}
