// SPDX-License-Identifier: MPL-2.0

//! Measures, colours and chrome of the Windows 10/11 window frame.
//!
//! Every number here comes from the bridge spec **w11/01** ("Moldura padrão de
//! janela do Windows 11", `universal-box/docs/plataformas/w11/01-moldura-de-janela.md`),
//! measured on Windows 11 26200 at 96, 120, 144, 168 and 192 DPI, light and
//! dark, with "show accent colour on title bar" off and on. The section of the
//! spec is cited next to each value. Where the spec marks a point \[H\] (not
//! measured), this module either uses the approximation the spec gives or
//! makes it the caller's choice, and `ORIGEM.md` lists it as a gap.
//!
//! The frame is a separate choice from the controls, like the 3.11 one
//! ([`paint_311`](crate::paint_311)). [`Frame10Layout`] gives the rectangles in
//! **window coordinates** (the spec's convention: the window rectangle includes
//! the invisible resize bands on the sides and the bottom), the drawn caption
//! button boxes, which are also the click zones, and a hit-test. [`paint_10`]
//! paints the visible border, the title bar and the three caption buttons;
//! the icon and the title text are the caller's, at the places the returned
//! [`Frame10Text`] gives.
//!
//! The visible border is translucent and the shape has rounded corners, so the
//! caller fills the canvas with what is behind the window first; the invisible
//! bands and the pixels outside the rounded corners are left untouched. The
//! drop shadow is not painted ([`Frame10Shadow`] carries the measured opacity of
//! its first pixel only).

use crate::canvas::{Canvas, Rect};

/// The five DPIs the spec measured (w11/01 §1.1): 100 % to 200 %.
pub const FRAME10_DPIS: [u32; 5] = [96, 120, 144, 168, 192];

/// The hover fade-in duration, ≈ 100 ms (w11/01 §5, "Animação do hover").
pub const HOVER_FADE_IN_MS: u32 = 100;

/// The hover fade-out duration. The spec measured ≈ 150 to 200 ms (w11/01 §5);
/// this is the middle of that range, our choice.
pub const HOVER_FADE_OUT_MS: u32 = 175;

/// The red of the close button under the pointer, the same in both themes,
/// active or inactive, accent on or off (w11/01 §4.0 and §4.1): RGB 196, 43, 28.
pub const CLOSE_HOVER: u32 = rgb(196, 43, 28);

/// The default accent colour the spec measured with (w11/01 §4.1): RGB 0, 120, 212.
pub const DEFAULT_ACCENT: u32 = rgb(0, 120, 212);

/// Packs RGB into a COLORREF (`0x00BBGGRR`), the crate's colour encoding.
#[must_use]
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (b as u32) << 16 | (g as u32) << 8 | r as u32
}

const WHITE: u32 = rgb(255, 255, 255);
const BLACK: u32 = rgb(0, 0, 0);

/// The frame measures at one DPI. All values are pixels at that DPI.
///
/// [`Frame10Metrics::for_dpi`] gives the five measured sets. The fields are
/// public so that a caller at another DPI can build its own set; the spec has no
/// rule for other DPIs except the caption-button width
/// ([`caption_button_width_for_dpi`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame10Metrics {
    /// The DPI (96 = 100 %).
    pub dpi: u32,
    /// The whole frame on the sides and the bottom, invisible band plus visible
    /// border: `SM_CXFRAME` + `SM_CXPADDEDBORDER` (w11/01 §1.1, "lados e baixo").
    /// It is also the side and bottom resize band (§1.5) and what a maximized
    /// window pushes off the screen on each side (§3).
    pub frame: i32,
    /// The visible border, on the sides, the bottom and the top: 1 px up to
    /// 125 %, 2 px from 150 % on (w11/01 §1.2).
    pub border: i32,
    /// The title bar of a normal window, from the visible top to the client
    /// area, including the top border (w11/01 §1.1 "topo", §1.2 "barra").
    pub caption: i32,
    /// The title bar of a maximized window: `SM_CYCAPTION` (w11/01 §3).
    pub caption_maximized: i32,
    /// The corner radius, ≈ 8 × scale (w11/01 §1.2: 8, 9 to 10, 12, 14, 16).
    pub corner_radius: i32,
    /// The widths of the minimize, maximize and close boxes (w11/01 §1.3; at
    /// 200 % the middle one is 1 px narrower).
    pub button_widths: [i32; 3],
    /// The title-bar gap between two boxes (w11/01 §1.3: 1 px at every DPI).
    pub button_gap: i32,
    /// The glyph size: 10, 12, 15, 15, 20 (w11/01 §1.3 and §2).
    pub glyph: i32,
    /// The glyph stroke: 1 up to 175 %, 2 at 200 % (w11/01 §1.3).
    pub stroke: i32,
    /// The original smooths the 1 px stroke to ≈ 1.5 at 150 % and 175 %
    /// (w11/01 §1.3). The canvas has no anti-aliasing: the stroke is drawn
    /// solid, and this flag records the difference.
    pub stroke_smoothed: bool,
    /// The icon size, `SM_CXSMICON` (w11/01 §1.1 and §1.4).
    pub icon: i32,
    /// The left edge of the icon cell, from the left visible border (x = 0 is
    /// its first pixel): where the spec measured the default icon's drawing to
    /// start (w11/01 §1.4). With it the text starts 6 px after the icon at
    /// 100 %, as §1.4 says (9 + 16 + 6 = 31).
    pub icon_left: i32,
    /// Where the title text starts, from the left visible border (w11/01 §1.4).
    pub title_left: i32,
    /// The icon cell of a maximized window, from the left edge of the visible
    /// area: where the icon drawing was measured to start (w11/01 §3 table).
    pub icon_left_maximized: i32,
    /// Where the title starts in a maximized window, from the left edge of the
    /// visible area (w11/01 §3 table).
    pub title_left_maximized: i32,
    /// The top row of a capital letter of the title, from the visible top
    /// (w11/01 §1.4, "maiúscula S em y").
    pub title_cap_top: i32,
    /// The title baseline: the row below the capital's last row. The rows of
    /// the capital are w11/01 §1.4; "baseline = the row below" is our
    /// convention for the text engine (`ORIGEM.md`).
    pub title_baseline: i32,
    /// The title font height in pixels, `-lfHeight` (w11/01 §1.1), weight 400.
    pub title_font_px: i32,
    /// The top resize band, inside the visible bar: 9 at every DPI (w11/01 §1.5).
    pub resize_top: i32,
    /// The width of the two top resize corners: 19 at every DPI (w11/01 §1.5).
    pub resize_top_corner: i32,
    /// The width of the two bottom resize corners (w11/01 §1.5).
    pub resize_bottom_corner: i32,
}

// One row of the spec tables; the arguments mirror the columns.
#[allow(clippy::too_many_arguments)]
const fn metrics(
    dpi: u32,
    frame: i32,
    border: i32,
    caption: i32,
    caption_maximized: i32,
    corner_radius: i32,
    button_widths: [i32; 3],
    glyph_stroke: (i32, i32, bool),
    icon: (i32, i32, i32),
    title: (i32, i32, i32, i32, i32),
    resize_bottom_corner: i32,
) -> Frame10Metrics {
    Frame10Metrics {
        dpi,
        frame,
        border,
        caption,
        caption_maximized,
        corner_radius,
        button_widths,
        button_gap: 1,
        glyph: glyph_stroke.0,
        stroke: glyph_stroke.1,
        stroke_smoothed: glyph_stroke.2,
        icon: icon.0,
        icon_left: icon.1,
        title_left: title.0,
        icon_left_maximized: icon.2,
        title_left_maximized: title.4,
        title_cap_top: title.1,
        title_baseline: title.2,
        title_font_px: title.3,
        resize_top: 9,
        resize_top_corner: 19,
        resize_bottom_corner,
    }
}

/// The five measured sets, w11/01 §1.1 to §1.5 and §3. Icon: (size, drawing
/// start x §1.4, drawing start x maximized §3); title: (start x §1.4, "S" top,
/// "S" bottom + 1, `-lfHeight`, start x maximized §3). The x values are from
/// the left visible border (normal) or the visible area (maximized).
const METRICS: [Frame10Metrics; 5] = [
    metrics(
        96,
        8,
        1,
        31,
        23,
        8,
        [45, 45, 45],
        (10, 1, false),
        (16, 9, 2),
        (31, 11, 20, 12, 24),
        18,
    ),
    metrics(
        120,
        9,
        1,
        38,
        29,
        10,
        [58, 58, 58],
        (12, 1, false),
        (20, 10, 2),
        (38, 14, 25, 15, 30),
        22,
    ),
    metrics(
        144,
        11,
        2,
        45,
        34,
        12,
        [69, 69, 69],
        (15, 1, true),
        (24, 13, 2),
        (46, 15, 29, 18, 35),
        27,
    ),
    metrics(
        168,
        12,
        2,
        52,
        40,
        14,
        [80, 80, 80],
        (15, 1, true),
        (28, 15, 3),
        (52, 19, 35, 21, 40),
        31,
    ),
    metrics(
        192,
        13,
        2,
        58,
        45,
        16,
        [92, 91, 92],
        (20, 2, false),
        (32, 16, 3),
        (58, 22, 39, 24, 45),
        35,
    ),
];

impl Frame10Metrics {
    /// The measured set for `dpi`, or `None` outside the five measured DPIs
    /// ([`FRAME10_DPIS`]). The spec gives no rule for the other DPIs; the caller
    /// builds its own set and owns that choice.
    #[must_use]
    pub fn for_dpi(dpi: u32) -> Option<Self> {
        METRICS.iter().copied().find(|m| m.dpi == dpi)
    }

    /// The invisible band on the sides and the bottom (w11/01 §1.2): the frame
    /// minus the visible border. There is none at the top.
    #[must_use]
    pub const fn invisible(&self) -> i32 {
        self.frame - self.border
    }

    /// The height of a caption button box of a normal window: bar − top border
    /// − 1 (w11/01 §1.3 and §2).
    #[must_use]
    pub const fn button_height(&self) -> i32 {
        self.caption - self.border - 1
    }

    /// The step from the start of one box to the start of the next one.
    #[must_use]
    pub const fn button_pitch(&self, index: usize) -> i32 {
        self.button_widths[index] + self.button_gap
    }
}

/// The caption-button box width at `dpi`: the measured close-box width at the
/// five DPIs (w11/01 §1.3), and ≈ 46 × scale, rounded, elsewhere — the
/// approximation the spec gives, marked \[H\] (w11/01 §2).
#[must_use]
pub fn caption_button_width_for_dpi(dpi: u32) -> i32 {
    match Frame10Metrics::for_dpi(dpi) {
        Some(m) => m.button_widths[2],
        None => ((46 * u64::from(dpi) + 48) / 96).min(i32::MAX as u64) as i32,
    }
}

/// The window state that changes the frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frame10WindowState {
    /// A normal (restored) window.
    #[default]
    Normal,
    /// A maximized window: the whole frame lies off the screen, there is no
    /// border and no rounded corner, and the bar is `SM_CYCAPTION` (w11/01 §3).
    Maximized,
}

/// A caption button of the 10/11 frame, in the order they appear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame10Button {
    /// Minimize (index 0).
    Minimize = 0,
    /// Maximize, or restore when maximized (index 1).
    Maximize = 1,
    /// Close (index 2).
    Close = 2,
}

/// What a point of the window is, for the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame10Part {
    /// Outside the window rectangle, or off the screen part of a maximized one.
    Nowhere,
    /// The client area.
    Client,
    /// The title bar (drag to move).
    Caption,
    /// The icon (system menu).
    SystemMenu,
    /// A caption button.
    Button(Frame10Button),
    /// The left resize band.
    Left,
    /// The right resize band.
    Right,
    /// The top resize band.
    Top,
    /// The bottom resize band.
    Bottom,
    /// The top-left resize corner.
    TopLeft,
    /// The top-right resize corner.
    TopRight,
    /// The bottom-left resize corner.
    BottomLeft,
    /// The bottom-right resize corner.
    BottomRight,
}

/// The rectangles of a 10/11 frame, in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame10Layout {
    /// Width of the window rectangle.
    pub width: i32,
    /// Height of the window rectangle.
    pub height: i32,
    /// The measures used.
    pub metrics: Frame10Metrics,
    /// The window state.
    pub window: Frame10WindowState,
    /// The visible window: the window rectangle without the invisible bands
    /// (normal), or without the whole frame on every side (maximized; this is
    /// the maximize area, w11/01 §3).
    pub visible: Rect,
    /// The visible border in effect (zero when maximized).
    pub border: i32,
    /// The corner radius in effect (zero when maximized).
    pub corner_radius: i32,
    /// The title-bar fill: inside the border, from below the top border to the
    /// client area.
    pub caption: Rect,
    /// The drawn caption-button boxes (minimize, maximize, close), which are
    /// also the click zones (w11/01 §1.3: "as zonas de clique são as caixas
    /// desenhadas"). Maximized, they start at the visible top (§3).
    pub buttons: [Rect; 3],
    /// Whether each box fits inside the bar. In a window too narrow for the
    /// three boxes (the spec has no minimum size), the boxes that would cross
    /// the left border are neither drawn nor hit, from minimize on (our choice).
    pub shown: [bool; 3],
    /// The glyph squares, `glyph` by `glyph`, centred in the normal-window
    /// box; they do not move when maximized (w11/01 §3).
    pub glyphs: [Rect; 3],
    /// The icon cell, when the style shows an icon (w11/01 §1.4).
    pub icon: Option<Rect>,
    /// The system-menu click zone, when there is an icon: the bar below the
    /// top resize band, from window x 8 to 26 at 100 % (w11/01 §1.5,
    /// `HTSYSMENU`), i.e. from the frame for 19 px. At the other DPIs and when
    /// maximized the zone is the frame plus 19 × scale, our approximation \[H\].
    pub system_menu: Option<Rect>,
    /// The title text rectangle: from the measured text start to the first
    /// button (w11/01 §1.4). The gap before the buttons and the long-title cut
    /// are not measured \[H\]; the caller clips to this rectangle.
    pub title: Rect,
    /// The title baseline row, in window coordinates.
    pub title_baseline: i32,
    /// The client area.
    pub client: Rect,
}

impl Frame10Layout {
    /// Lays out a frame for a `width` by `height` window rectangle.
    ///
    /// `icon` says whether the frame shows the icon; without it the title does
    /// not move (w11/01 §1.4). When the window is maximized the buttons and
    /// glyphs keep their window coordinates and only the frame leaves the
    /// screen; the icon and the title keep their window rows but move to the
    /// measured x of the w11/01 §3 table.
    #[must_use]
    pub fn new(
        width: i32,
        height: i32,
        metrics: Frame10Metrics,
        window: Frame10WindowState,
        icon: bool,
    ) -> Self {
        let m = metrics;
        let maximized = window == Frame10WindowState::Maximized;
        let (visible, border, corner_radius) = if maximized {
            ([m.frame, m.frame, width - m.frame, height - m.frame], 0, 0)
        } else {
            let inv = m.invisible();
            (
                [inv, 0, width - inv, height - inv],
                m.border,
                m.corner_radius,
            )
        };
        // The client top is the same in both states: frame + SM_CYCAPTION =
        // the normal bar (w11/01 §1.1 and §3).
        let client_top = if maximized {
            visible[1] + m.caption_maximized
        } else {
            visible[1] + m.caption
        };
        let caption = [
            visible[0] + border,
            visible[1] + border,
            visible[2] - border,
            client_top,
        ];
        // The close box touches the inside of the right border; maximized, the
        // right edge of the visible area, which is the same x (w11/01 §1.3, §3).
        let normal_top = m.border;
        let box_bottom = client_top - 1;
        let box_top = if maximized { visible[1] } else { normal_top };
        let mut right = width - m.frame;
        let mut buttons = [[0; 4]; 3];
        let mut glyphs = [[0; 4]; 3];
        for index in (0..3).rev() {
            let w = m.button_widths[index];
            let left = right - w;
            buttons[index] = [left, box_top, right, box_bottom];
            let gx = left + (w - m.glyph) / 2;
            let gy = normal_top + (m.button_height() - m.glyph) / 2;
            glyphs[index] = [gx, gy, gx + m.glyph, gy + m.glyph];
            right = left - m.button_gap;
        }
        // Icon: vertically centred in the normal bar below the top border
        // (w11/01 §1.4: "aproximadamente centrados").
        let icon_top = normal_top + (m.caption - m.border - m.icon) / 2;
        // Horizontal places: from the left visible border (§1.4) or from the
        // visible area when maximized (§3). Vertically both keep the window
        // rows: maximized, they rise exactly the frame (§3).
        let (icon_x, title_x) = if maximized {
            (
                visible[0] + m.icon_left_maximized,
                visible[0] + m.title_left_maximized,
            )
        } else {
            (visible[0] + m.icon_left, visible[0] + m.title_left)
        };
        let icon = icon.then(|| [icon_x, icon_top, icon_x + m.icon, icon_top + m.icon]);
        let shown = buttons.map(|b| b[0] >= caption[0]);
        let first = (0..3)
            .find(|&i| shown[i])
            .map_or(caption[2], |i| buttons[i][0]);
        let title = [title_x, caption[1], first.max(title_x), client_top];
        let dpi = i32::try_from(m.dpi).unwrap_or(i32::MAX / 2).min(96 * 64);
        let system_menu = icon.map(|_| {
            let top = if maximized { visible[1] } else { m.resize_top };
            [m.frame, top, m.frame + (19 * dpi + 48) / 96, client_top]
        });
        Self {
            width,
            height,
            metrics,
            window,
            visible,
            border,
            corner_radius,
            caption,
            buttons,
            shown,
            glyphs,
            icon,
            system_menu,
            title,
            title_baseline: m.title_baseline,
            client: [caption[0], client_top, caption[2], visible[3] - border],
        }
    }

    /// The visible span `[x0, x1)` of row `y` once the rounded corners are cut,
    /// or `None` when the row is not visible. A compositor can use it to mask
    /// the client area at the bottom corners.
    #[must_use]
    pub fn visible_span(&self, y: i32) -> Option<(i32, i32)> {
        let [l, t, r, b] = self.visible;
        if y < t || y >= b || l >= r {
            return None;
        }
        let inset = rounded_inset(y - t, b - t, self.corner_radius);
        (l + inset < r - inset).then_some((l + inset, r - inset))
    }

    /// The span inside the border of row `y` (the bar or the client), with the
    /// inner corner cut, or `None` when the row is border only or not visible.
    fn inner_span(&self, y: i32) -> Option<(i32, i32)> {
        let [l, t, r, b] = self.visible;
        let bw = self.border;
        let (it, ib) = (t + bw, b - bw);
        if y < it || y >= ib {
            return None;
        }
        let radius = (self.corner_radius - bw).max(0);
        let inset = rounded_inset(y - it, ib - it, radius);
        let (x0, x1) = (l + bw + inset, r - bw - inset);
        (x0 < x1).then_some((x0, x1))
    }

    /// What the point `(x, y)` (window coordinates) is.
    ///
    /// Normal window: the side and bottom bands are the whole frame, the top band
    /// is 9 px inside the bar, with 19 px corners on top and the measured
    /// corners at the bottom (w11/01 §1.5). Over the caption buttons the top band
    /// keeps rows 0 to 7, as measured at 100 % (§1.5); applying that to every DPI
    /// is our choice \[H\]. Below the band, the boxes win over the 19 px top
    /// corner: row 8 at the close box is close (§1.5). The bottom corners are only as tall as the
    /// bottom band; their height is not in the spec (our choice). Maximized: no
    /// resize band (§3).
    #[must_use]
    pub fn hit(&self, x: i32, y: i32) -> Frame10Part {
        let (w, h) = (self.width, self.height);
        let m = &self.metrics;
        if x < 0 || y < 0 || x >= w || y >= h {
            return Frame10Part::Nowhere;
        }
        if self.window == Frame10WindowState::Maximized {
            let [l, t, r, b] = self.visible;
            if x < l || y < t || x >= r || y >= b {
                return Frame10Part::Nowhere;
            }
        } else {
            let over_buttons = x >= self.buttons[0][0] && x < self.buttons[2][2];
            let top_band = if over_buttons {
                m.resize_top - 1
            } else {
                m.resize_top
            };
            if y < top_band {
                return if x < m.resize_top_corner {
                    Frame10Part::TopLeft
                } else if x >= w - m.resize_top_corner {
                    Frame10Part::TopRight
                } else {
                    Frame10Part::Top
                };
            }
            if y >= h - m.frame {
                return if x < m.resize_bottom_corner {
                    Frame10Part::BottomLeft
                } else if x >= w - m.resize_bottom_corner {
                    Frame10Part::BottomRight
                } else {
                    Frame10Part::Bottom
                };
            }
            if x < m.frame {
                return Frame10Part::Left;
            }
            if x >= w - m.frame {
                return Frame10Part::Right;
            }
        }
        let inside = |r: Rect| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        for (index, button) in [
            Frame10Button::Minimize,
            Frame10Button::Maximize,
            Frame10Button::Close,
        ]
        .into_iter()
        .enumerate()
        {
            if self.shown[index] && inside(self.buttons[index]) {
                return Frame10Part::Button(button);
            }
        }
        if self.system_menu.is_some_and(inside) {
            return Frame10Part::SystemMenu;
        }
        if y < self.client[1] {
            Frame10Part::Caption
        } else {
            Frame10Part::Client
        }
    }
}

/// How many pixels a rounded corner of `radius` cuts from row `row` of a shape
/// `height` rows tall. A pixel is kept when its centre lies inside the circle;
/// no anti-aliasing (the corner shape is not specified beyond the radius,
/// w11/01 §1.2).
fn rounded_inset(row: i32, height: i32, radius: i32) -> i32 {
    // The cap keeps the arithmetic far from overflow with odd caller metrics.
    let radius = radius.min(height / 2).clamp(0, 4096);
    let from_edge = if row < radius {
        row
    } else if row >= height - radius {
        height - 1 - row
    } else {
        return 0;
    };
    let r2 = 4 * i64::from(radius) * i64::from(radius);
    let dy = i64::from(2 * (radius - from_edge) - 1);
    let mut x = 0;
    while x < radius {
        let dx = i64::from(2 * (radius - x) - 1);
        if dx * dx + dy * dy <= r2 {
            break;
        }
        x += 1;
    }
    x
}

/// Mixes two COLORREFs: `level` 0 gives `from`, 255 gives `to`.
fn mix(from: u32, to: u32, level: u8) -> u32 {
    let t = u32::from(level);
    let mut out = 0;
    for shift in [0, 8, 16] {
        let a = (from >> shift) & 0xFF;
        let b = (to >> shift) & 0xFF;
        out |= ((a * (255 - t) + b * t + 127) / 255) << shift;
    }
    out
}

/// Moves each channel towards white by `per_mille` of the distance, rounded.
fn lighten(color: u32, per_mille: u32) -> u32 {
    let mut out = 0;
    for shift in [0, 8, 16] {
        let c = (color >> shift) & 0xFF;
        out |= (c + ((255 - c) * per_mille + 500) / 1000) << shift;
    }
    out
}

/// Moves each channel towards black by `per_mille`, rounded.
fn darken(color: u32, per_mille: u32) -> u32 {
    let mut out = 0;
    for shift in [0, 8, 16] {
        let c = (color >> shift) & 0xFF;
        out |= (c - (c * per_mille + 500) / 1000) << shift;
    }
    out
}

/// Which frame look to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame10Style {
    /// The dark frame (`DWMWA_USE_IMMERSIVE_DARK_MODE` = 1 in the original; it is
    /// per window, w11/01 §4.0 and §5).
    pub dark: bool,
    /// "Show accent colour on title bar": `Some(accent)` (a COLORREF) turns it
    /// on for the active window (w11/01 §4.1). Only [`DEFAULT_ACCENT`] was
    /// measured; with another colour the hover and press follow the measured
    /// ratios, and the white text and glyphs are an assumption \[H\].
    pub accent: Option<u32>,
    /// The active title bar with the accent off. The original tints it from the
    /// wallpaper, which is not available here; the spec recommends the plain
    /// grey of the inactive bar (w11/01 §4.0), which is what `None` gives. A
    /// caller that samples a tone passes it here; hover and press then follow
    /// the measured ratios.
    pub active_bar: Option<u32>,
    /// Show the window icon (w11/01 §1.4).
    pub icon: bool,
}

impl Default for Frame10Style {
    fn default() -> Self {
        Self {
            dark: false,
            accent: None,
            active_bar: None,
            icon: true,
        }
    }
}

/// The opacity, in thousandths, of the first shadow pixel outside the visible
/// border (w11/01 §4.0). The shadow profile beyond that pixel is not measured,
/// so the frame does not paint it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame10Shadow {
    /// On the sides.
    pub side: u16,
    /// Below the window.
    pub bottom: u16,
    /// Above the window.
    pub top: u16,
}

impl Frame10Shadow {
    /// The measured opacities; the accent does not change them (w11/01 §4.1).
    #[must_use]
    pub const fn new(dark: bool, active: bool) -> Self {
        let [side, bottom, top] = match (dark, active) {
            (false, true) => [160, 300, 100],
            (false, false) => [100, 210, 50],
            (true, true) => [350, 580, 240],
            (true, false) => [240, 430, 140],
        };
        Self { side, bottom, top }
    }
}

/// Every colour of one frame state (active or inactive), as COLORREFs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame10Colors {
    /// The title-bar fill.
    pub bar: u32,
    /// The title text.
    pub title: u32,
    /// The glyphs at rest.
    pub glyph: u32,
    /// Minimize and maximize under the pointer.
    pub hover: u32,
    /// Their glyph under the pointer (full colour also on an inactive window).
    pub hover_glyph: u32,
    /// Minimize and maximize held down.
    pub pressed: u32,
    /// Close under the pointer.
    pub close_hover: u32,
    /// Close held down.
    pub close_pressed: u32,
    /// The close glyph under the pointer or held down.
    pub close_glyph: u32,
    /// The close glyph when close is disabled.
    pub close_disabled: u32,
    /// The visible border colour.
    pub border: u32,
    /// The border opacity (255 = opaque).
    pub border_alpha: u8,
}

impl Frame10Colors {
    /// The colours of `style` for an active or inactive window.
    ///
    /// Base values: w11/01 §4.0 (accent off) and §4.1 (accent on); the inactive
    /// window always has the accent-off colours (§4.1). Hover and press are the
    /// spec's ratios over the bar (§4.0: hover ≈ 4 % black on light, ≈ 6 % white
    /// on dark; press ≈ 2.5 % black and ≈ 5 % white; §4.1: ≈ 6 % and ≈ 4.5 %
    /// white over the accent), which give the measured 233, 45, (15, 128, 215)
    /// and (11, 126, 214) exactly. The disabled close glyph is the measured
    /// value on the plain bars (§5) and, elsewhere, the glyph moved 82 % of the
    /// way towards the bar, the ratio those four measures share.
    #[must_use]
    pub fn new(style: &Frame10Style, active: bool) -> Self {
        // The translucent grey border: ≈ 115 at ≈ 41 % (w11/01 §4.0).
        let (grey_border, grey_alpha) = (rgb(115, 115, 115), 105);
        if active && let Some(accent) = style.accent {
            return Self {
                bar: accent,
                title: WHITE,
                glyph: WHITE,
                hover: lighten(accent, 60),
                hover_glyph: WHITE,
                pressed: lighten(accent, 45),
                close_hover: CLOSE_HOVER,
                close_pressed: rgb(175, 51, 46),
                close_glyph: WHITE,
                close_disabled: mix(WHITE, accent, 209),
                border: accent,
                border_alpha: 255,
            };
        }
        let plain = if style.dark {
            rgb(32, 32, 32)
        } else {
            rgb(243, 243, 243)
        };
        let bar = if active {
            style.active_bar.unwrap_or(plain)
        } else {
            plain
        };
        let (title, glyph, full) = match (style.dark, active) {
            (false, true) => (BLACK, BLACK, BLACK),
            (false, false) => (rgb(145, 145, 145), rgb(146, 146, 146), BLACK),
            (true, true) => (WHITE, WHITE, WHITE),
            (true, false) => (rgb(121, 121, 121), rgb(121, 121, 121), WHITE),
        };
        let (hover, pressed) = if style.dark {
            (lighten(bar, 60), lighten(bar, 50))
        } else {
            (darken(bar, 40), darken(bar, 25))
        };
        let close_pressed = match (style.dark, active) {
            (false, true) => rgb(199, 64, 49),
            (true, true) => rgb(178, 42, 28),
            // Pressing an inactive window's button activates it (w11/01 §4.0):
            // the state does not exist; the hover red stands in.
            _ => CLOSE_HOVER,
        };
        let close_disabled = if bar == plain {
            match (style.dark, active) {
                (false, true) => rgb(199, 199, 199),
                (false, false) => rgb(225, 225, 225),
                (true, true) => rgb(72, 72, 72),
                (true, false) => rgb(48, 48, 48),
            }
        } else {
            mix(glyph, bar, 209)
        };
        Self {
            bar,
            title,
            glyph,
            hover,
            hover_glyph: full,
            pressed: if active { pressed } else { hover },
            close_hover: CLOSE_HOVER,
            close_pressed,
            close_glyph: WHITE,
            close_disabled,
            border: grey_border,
            border_alpha: grey_alpha,
        }
    }
}

/// The pointer state of one caption button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Frame10ButtonState {
    /// How far the hover fade has gone: 0 at rest, 255 fully hovered. See
    /// [`hover_level`].
    pub hover: u8,
    /// The button is held down. It shows at once, without a fade (w11/01 §5).
    pub pressed: bool,
}

/// What the frame painting needs to know about the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame10State {
    /// The window is active.
    pub active: bool,
    /// Minimize, maximize and close.
    pub buttons: [Frame10ButtonState; 3],
    /// Close is disabled: greyed, in the same place (w11/01 §5). Its hover is
    /// not measured \[H\]; a disabled close shows no hover and no press.
    pub close_disabled: bool,
}

impl Default for Frame10State {
    fn default() -> Self {
        Self {
            active: true,
            buttons: [Frame10ButtonState::default(); 3],
            close_disabled: false,
        }
    }
}

/// The hover level `elapsed_ms` after the pointer entered (`entering`) or left
/// a button whose level was `from`. Linear: the spec gives the durations
/// (≈ 100 ms in, ≈ 150 to 200 ms out, w11/01 §5) but not the curve \[H\].
#[must_use]
pub fn hover_level(from: u8, entering: bool, elapsed_ms: u32) -> u8 {
    let from = u64::from(from);
    if entering {
        let step = 255 * u64::from(elapsed_ms) / u64::from(HOVER_FADE_IN_MS);
        (from + step).min(255) as u8
    } else {
        let step = 255 * u64::from(elapsed_ms) / u64::from(HOVER_FADE_OUT_MS);
        from.saturating_sub(step) as u8
    }
}

/// Where and how the caller draws what the frame does not draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame10Text {
    /// The icon cell, when the style shows an icon.
    pub icon: Option<Rect>,
    /// The title rectangle; clip the text to it.
    pub title: Rect,
    /// The title baseline row.
    pub baseline: i32,
    /// The title font height in pixels; weight 400 (w11/01 §1.1).
    pub font_px: i32,
    /// The title colour, a COLORREF.
    pub color: u32,
    /// The window shadow's first-pixel opacity, for a compositor that draws it.
    pub shadow: Frame10Shadow,
}

/// Paints the 10/11 frame chrome: the visible border (blended over what the
/// canvas holds), the title bar and the three caption buttons with their
/// glyphs. The canvas and the layout must describe the same window rectangle.
///
/// The icon and the title are not drawn; use the returned [`Frame10Text`]. The
/// client area, the invisible bands and the pixels outside the rounded corners
/// are not touched.
pub fn paint_10(
    canvas: &mut Canvas<'_>,
    layout: &Frame10Layout,
    style: &Frame10Style,
    state: &Frame10State,
) -> Frame10Text {
    debug_assert_eq!(
        canvas.width(),
        layout.width,
        "canvas and layout widths differ"
    );
    debug_assert_eq!(
        canvas.height(),
        layout.height,
        "canvas and layout heights differ"
    );
    let colors = Frame10Colors::new(style, state.active);
    let [_, t, _, b] = layout.visible;

    // Border and bar, row by row, so the corners are cut.
    for y in t..b {
        let Some((x0, x1)) = layout.visible_span(y) else {
            continue;
        };
        match layout.inner_span(y) {
            None => canvas.blend([x0, y, x1, y + 1], colors.border, colors.border_alpha),
            Some((i0, i1)) => {
                if layout.border > 0 {
                    canvas.blend([x0, y, i0, y + 1], colors.border, colors.border_alpha);
                    canvas.blend([i1, y, x1, y + 1], colors.border, colors.border_alpha);
                }
                if y < layout.caption[3] {
                    canvas.fill([i0, y, i1, y + 1], colors.bar);
                }
            }
        }
    }

    let maximized = layout.window == Frame10WindowState::Maximized;
    for (index, button) in [
        Frame10Button::Minimize,
        Frame10Button::Maximize,
        Frame10Button::Close,
    ]
    .into_iter()
    .enumerate()
    {
        let pointer = state.buttons[index];
        let close = button == Frame10Button::Close;
        let (background, glyph) = if close && state.close_disabled {
            (colors.bar, colors.close_disabled)
        } else if pointer.pressed {
            if close {
                (colors.close_pressed, colors.close_glyph)
            } else {
                (colors.pressed, colors.hover_glyph)
            }
        } else if close {
            (
                mix(colors.bar, colors.close_hover, pointer.hover),
                mix(colors.glyph, colors.close_glyph, pointer.hover),
            )
        } else {
            (
                mix(colors.bar, colors.hover, pointer.hover),
                mix(colors.glyph, colors.hover_glyph, pointer.hover),
            )
        };
        if !layout.shown[index] {
            continue;
        }
        let rect = layout.buttons[index];
        if background != colors.bar {
            for y in rect[1]..rect[3] {
                if let Some((i0, i1)) = layout.inner_span(y) {
                    canvas.fill([rect[0].max(i0), y, rect[2].min(i1), y + 1], background);
                }
            }
        }
        let kind = match button {
            Frame10Button::Minimize => Glyph::Minimize,
            Frame10Button::Maximize if maximized => Glyph::Restore,
            Frame10Button::Maximize => Glyph::Maximize,
            Frame10Button::Close => Glyph::Close,
        };
        // The minimize stroke is centred in the normal-window box (w11/01 §1.3
        // and §2: y = 15 in the 1 to 29 box at 100 %), not in the glyph square.
        let m = &layout.metrics;
        let line_y = m.border + (m.button_height() - m.stroke) / 2;
        paint_glyph(canvas, layout.glyphs[index], m.stroke, kind, glyph, line_y);
    }

    Frame10Text {
        icon: layout.icon,
        title: layout.title,
        baseline: layout.title_baseline,
        font_px: layout.metrics.title_font_px,
        color: colors.title,
        shadow: Frame10Shadow::new(style.dark, state.active),
    }
}

#[derive(Clone, Copy)]
enum Glyph {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// Draws a glyph in its square (w11/01 §1.3: a horizontal stroke the width of
/// the glyph, a hollow square, the restore in the same square, an X in the same
/// square). The restore shape inside the square is not specified; ours is two
/// overlapping squares, the back one shifted by a fifth of the glyph (≥ 2).
fn paint_glyph(
    canvas: &mut Canvas<'_>,
    square: Rect,
    stroke: i32,
    glyph: Glyph,
    color: u32,
    line_y: i32,
) {
    let [x0, y0, x1, y1] = square;
    let size = x1 - x0;
    let s = stroke.max(1);
    let hollow = |canvas: &mut Canvas<'_>, [a, b, c, d]: Rect| {
        canvas.fill([a, b, c, b + s], color);
        canvas.fill([a, d - s, c, d], color);
        canvas.fill([a, b, a + s, d], color);
        canvas.fill([c - s, b, c, d], color);
    };
    match glyph {
        Glyph::Minimize => canvas.fill([x0, line_y, x1, line_y + s], color),
        Glyph::Maximize => hollow(canvas, square),
        Glyph::Restore => {
            let o = (size / 5).max(2);
            hollow(canvas, [x0, y0 + o, x1 - o, y1]);
            // The back square: its top and right edges, and the two short
            // pieces that reach the front one.
            canvas.fill([x0 + o, y0, x1, y0 + s], color);
            canvas.fill([x1 - s, y0, x1, y1 - o], color);
            canvas.fill([x0 + o, y0, x0 + o + s, y0 + o], color);
            canvas.fill([x1 - o, y1 - o - s, x1, y1 - o], color);
        }
        Glyph::Close => {
            for i in 0..size {
                let y = y0 + i;
                let a = (x0 + i).min(x1 - s);
                let b = (x1 - s - i).max(x0);
                canvas.fill([a, y, a + s, y + 1], color);
                canvas.fill([b, y, b + s, y + 1], color);
            }
        }
    }
}
