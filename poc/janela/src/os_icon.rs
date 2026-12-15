//! The avatar of a box or platform: one icon per operating system, drawn here, with the bits of the system in the
//! top-left corner and the version in the bottom-right one.
//!
//! Origin: the `SO` table and the `avatar` function of the HTML prototype of the configurator
//! (`universal-box\docs\configurador\prototipo\index.html`). Coordinates and colours are copied from there as they
//! are, in the 48-unit design of the prototype, scaled to the rectangle that is asked for. The icons are our own
//! drawing (decision [D] of 2026-12-09, `universal-box\docs\configurador\README.md` section 4; research in
//! `universal-box\docs\projeto\fontes-publicas.md`): they recall the system without being anybody's logo. Nothing
//! here comes from a bitmap, an icon or a font of another vendor, and the `winJanela` variant of the prototype (put
//! aside there) is not ported.
//!
//! Pure drawing on a `Canvas`: no state, no data of the application. Only `draw` is public.
use crate::canvas::{Canvas, Font, Rect};
use crate::m3::rgb;
use crate::rt::number;
use alloc::string::String;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Windows,
    Linux,
    MacOs,
    Other,
}

const WHITE: u32 = 0xFFFFFF;
/// The ink of the badges and the penguin (`#10213d` and `#1b1b1b` of the prototype), already as COLORREF.
const BADGE_INK: u32 = rgb(0x10213d);
const PENGUIN_INK: u32 = rgb(0x1b1b1b);
const ORANGE: u32 = rgb(0xe07b00);

/// Draws the avatar in the square `rect`. With `small` there are no badges at all, whatever `bits` and `version` are;
/// otherwise each badge is drawn only if its value is `Some`. `font` is the small bold font of the badges.
pub fn draw(cv: &mut Canvas, font: &Font, os: Os, bits: Option<u8>, version: Option<&str>, rect: Rect, small: bool) {
    let size = (rect[2] - rect[0]).min(rect[3] - rect[1]);
    if size <= 0 || !cv.visible(rect) {
        return;
    }
    let g = Grid { x: rect[0], y: rect[1], size };
    let (background, ink) = match os {
        Os::Windows => (rgb(0x1f6fd1), WHITE),
        Os::Linux => (rgb(0xf6d55c), PENGUIN_INK),
        Os::MacOs => (rgb(0xe3e6ea), rgb(0x5b6270)),
        Os::Other => (rgb(0x6b7280), WHITE),
    };
    // rect x=3 y=3 width=42 height=42 rx=10
    cv.round(g.rect(300, 300, 4500, 4500), g.len(1000), background);
    match os {
        Os::Windows => {
            // four plates laid flat, a 2x2 rhombus
            for plate in [
                [(2400, 1300), (3145, 1730), (2400, 2160), (1655, 1730)],
                [(1508, 1815), (2253, 2245), (1508, 2675), (763, 2245)],
                [(3292, 1815), (4037, 2245), (3292, 2675), (2547, 2245)],
                [(2400, 2330), (3145, 2760), (2400, 3190), (1655, 2760)],
            ] {
                cv.polygon16(&plate.map(|(x, y)| g.p16(x, y)), ink);
            }
        }
        Os::Linux => {
            g.ellipse(cv, (2400, 2650), (900, 1150), ink);
            g.ellipse(cv, (2400, 3000), (560, 760), WHITE);
            for cx in [2140, 2660] {
                let [x, y] = g.p16(cx, 1960);
                cv.disc16(x, y, g.len16(190), WHITE);
            }
            for cx in [2170, 2630] {
                let [x, y] = g.p16(cx, 1990);
                cv.disc16(x, y, g.len16(90), PENGUIN_INK);
            }
            g.ellipse(cv, (2400, 2340), (270, 140), ORANGE);
            g.ellipse(cv, (1940, 3840), (360, 170), ORANGE);
            g.ellipse(cv, (2860, 3840), (360, 170), ORANGE);
        }
        Os::MacOs => {
            // a tall thin X of two round-capped strokes, stroke-width 2.8
            let w = g.len16(280);
            for ((x0, y0), (x1, y1)) in [((1700, 1400), (3100, 3400)), ((3100, 1400), (1700, 3400))] {
                let (a, b) = (g.p16(x0, y0), g.p16(x1, y1));
                cv.line16(a[0], a[1], b[0], b[1], w, ink);
            }
        }
        Os::Other => {
            // an outline square, rect x=13 y=13 width=22 height=22 rx=3, stroke-width 2.4 (the stroke is centred)
            cv.round(g.rect(1180, 1180, 2440, 2440), g.len(420), ink);
            cv.round(g.rect(1420, 1420, 1960, 1960), g.len(180), background);
        }
    }
    if small {
        return;
    }
    if let Some(bits) = bits {
        let mut text = String::new();
        number(&mut text, bits as u32);
        // the badge is 5 + 5.4 units per character wide, 12 high, at (1, 1)
        let w = badge_width(&text);
        g.badge(cv, font, (100, 100), w, &text, false);
    }
    if let Some(version) = version {
        let w = badge_width(version);
        g.badge(cv, font, (4700 - w, 3500), w, version, true);
    }
}

/// Width in hundredths of a unit: `larg(t) = 5 + t.length * 5.4` of the prototype.
fn badge_width(text: &str) -> i32 {
    500 + text.chars().count() as i32 * 540
}

/// The 48-unit design of the prototype placed on a square of `size` pixels. Design values are in hundredths of a unit.
struct Grid {
    x: i32,
    y: i32,
    size: i32,
}

impl Grid {
    /// A length in pixels, rounded, at least one pixel.
    fn len(&self, v100: i32) -> i32 {
        ((v100 * self.size + 2400) / 4800).max(1)
    }

    /// A length in 1/16 of a pixel.
    fn len16(&self, v100: i32) -> i32 {
        v100 * self.size / 300
    }

    /// A point in 1/16 of a pixel.
    fn p16(&self, x100: i32, y100: i32) -> [i32; 2] {
        [self.x * 16 + x100 * self.size / 300, self.y * 16 + y100 * self.size / 300]
    }

    /// A rectangle in pixels from its design corner and size.
    fn rect(&self, x100: i32, y100: i32, w100: i32, h100: i32) -> Rect {
        let px = |v: i32| (v * self.size + 2400) / 4800;
        [self.x + px(x100), self.y + px(y100), self.x + px(x100 + w100), self.y + px(y100 + h100)]
    }

    /// A filled ellipse: `c` is the centre and `r` the two radii, in hundredths of a unit.
    fn ellipse(&self, cv: &mut Canvas, c: (i32, i32), r: (i32, i32), color: u32) {
        let [cx, cy] = self.p16(c.0, c.1);
        let (rx, ry) = (self.len16(r.0).max(1) as i64, self.len16(r.1).max(1) as i64);
        let bbox = [(cx - rx as i32) >> 4, (cy - ry as i32) >> 4, ((cx + rx as i32) >> 4) + 1, ((cy + ry as i32) >> 4) + 1];
        let inside = move |x: i32, y: i32| {
            let (dx, dy) = ((x - cx) as i64, (y - cy) as i64);
            (dx * ry) * (dx * ry) + (dy * rx) * (dy * rx) <= (rx * ry) * (rx * ry)
        };
        cv.shape(bbox, color, |_, _| None, inside);
    }

    /// A pill with a stroke of one unit, 12 units high, rx 3; the text in its centre.
    fn badge(&self, cv: &mut Canvas, font: &Font, at: (i32, i32), w100: i32, text: &str, light: bool) {
        let r = self.rect(at.0, at.1, w100, 1200);
        let (fill, text_color) = if light { (WHITE, BADGE_INK) } else { (BADGE_INK, WHITE) };
        // the SVG stroke (width 1) is centred on the edge of the rect: half a unit outside and half inside
        let outer = self.rect(at.0 - 50, at.1 - 50, w100 + 100, 1300);
        let inner = self.rect(at.0 + 50, at.1 + 50, w100 - 100, 1100);
        cv.round(outer, self.len(350), BADGE_INK);
        cv.round(inner, self.len(250), fill);
        cv.text_in(font, r, 1, text, text_color);
    }
}
