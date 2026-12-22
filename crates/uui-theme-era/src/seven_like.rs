// SPDX-License-Identifier: MPL-2.0

//! The 7-like theme (`docs/tema-7-like.md`): our own design with a light
//! sky-blue "glass" frame and two-tone gloss buttons. Origin of every table is
//! in `ORIGEM-seven-like.md`.
//!
//! [`Glass::Plain`] is also the "no effect" mode of the whole theme (§2): flat
//! frame and title buttons, one gradient where the gloss would be, 4 px bands
//! elsewhere and one-bit corners. All levels share the geometry.

use uui_scene::shape::{Brush, Corners, Smoothing, arc16, blend, blend_round, disc16, fill_round, inset, intersect, is_empty, ring16, square, stroke_round};
use uui_scene::{Rect, Rgb, Target};
use uui_theme::{
    BorderKind, ButtonKind, CaptionAlign, CaptionButton, CaptionShape, ColorRef, ColorRole, Common, Drawn, FieldKind, IconButtonKind, Label, Metric, Part, Place,
    ScrollPart, Side, Size, State, Style, TextRole, TextStyle, Theme, rgb,
};

use crate::pixel::{CHECK_MARK, DOWN, HELP, LEFT, MENU_CHECK, RESTORE, RIGHT, UP, glyph, outline};

/// Declares the palette once: a constant per colour and the named table.
macro_rules! palette {
    ($($id:ident $name:literal $value:literal)*) => {
        $(const $id: Rgb = $value;)*
        /// The palette of `docs/tema-7-like.md` §3, by the names of the document.
        pub const SEVEN_LIKE_PALETTE: &[(&str, Rgb)] = &[$(($name, $id)),*];
    };
}

palette! {
    GLASS_EDGE "vidro-borda" 0x6A88AC
    GLASS_LINE "vidro-linha" 0x8BA6C6
    GLASS_LIGHT "vidro-luz" 0xE6F0FA
    GLASS_100 "vidro-100" 0xD2E3F5
    GLASS_200 "vidro-200" 0xBDD4EE
    GLASS_300 "vidro-300" 0xA8C5E7
    GLASS_400 "vidro-400" 0x95B6DE
    FROST_TOP "fosco-alto" 0xE6EBF1
    FROST_MID "fosco-meio" 0xDAE1E9
    FROST_LOW "fosco-baixo" 0xCFD7E1
    FROST_EDGE "fosco-borda" 0xA2AFBF
    TITLE_OFF "titulo-inativo" 0x6E7A8A
    SKY_800 "ceu-800" 0x174A8A
    SKY_700 "ceu-700" 0x1F5FAF
    SKY_600 "ceu-600" 0x2A74CC
    SKY_500 "ceu-500" 0x4A90DE
    SKY_400 "ceu-400" 0x74ABE8
    SKY_300 "ceu-300" 0x9CC4EF
    SKY_200 "ceu-200" 0xC6DDF7
    SKY_100 "ceu-100" 0xDFECFB
    SKY_50 "ceu-50" 0xF0F6FD
    MIST_900 "nevoa-900" 0x1A2330
    MIST_700 "nevoa-700" 0x4A5667
    MIST_500 "nevoa-500" 0x8692A3
    MIST_400 "nevoa-400" 0xA8B3C1
    MIST_300 "nevoa-300" 0xC5CED9
    MIST_200 "nevoa-200" 0xDCE2E9
    MIST_100 "nevoa-100" 0xEBEFF4
    MIST_50 "nevoa-50" 0xF6F8FA
    WHITE "branco" 0xFFFFFF
    GREY_TEXT "cinza-texto" 0x9AA3AF
    GREEN_SHINE "verde-brilho" 0x97DE9C
    GREEN_HIGH "verde-alto" 0x6CCB74
    GREEN_MID "verde-medio" 0x44AD4F
    GREEN_LOW "verde-baixo" 0x33943E
    RED_SHINE "vermelho-brilho" 0xF0A39A
    RED_LIGHT "vermelho-claro" 0xE66F66
    RED_HIGH "vermelho-alto" 0xD4483F
    RED_LOW "vermelho-baixo" 0xB0322B
    RED_EDGE "vermelho-borda" 0x7E221D
}

// Public `COLOR_*` indices used here.
const COLOR_ACTIVECAPTION: usize = 2;
const COLOR_INACTIVECAPTION: usize = 3;
const COLOR_WINDOW: usize = 5;
const COLOR_MENUTEXT: usize = 7;
const COLOR_WINDOWTEXT: usize = 8;
const COLOR_CAPTIONTEXT: usize = 9;
const COLOR_HIGHLIGHT: usize = 13;
const COLOR_HIGHLIGHTTEXT: usize = 14;
const COLOR_BTNFACE: usize = 15;
const COLOR_GRAYTEXT: usize = 17;
const COLOR_BTNTEXT: usize = 18;
const COLOR_INACTIVECAPTIONTEXT: usize = 19;
const COLOR_GRADIENTACTIVECAPTION: usize = 27;
const COLOR_GRADIENTINACTIVECAPTION: usize = 28;

/// Default colour table, in `COLOR_*` order, as `COLORREF`.
const COLORS: [ColorRef; 31] = {
    let table = [
        MIST_100, SKY_700, GLASS_200, FROST_TOP, WHITE, WHITE, GLASS_EDGE, MIST_900, MIST_900, MIST_900, GLASS_300, FROST_MID, MIST_300, SKY_600, WHITE, MIST_50,
        MIST_400, GREY_TEXT, MIST_900, TITLE_OFF, WHITE, MIST_700, MIST_200, MIST_900, WHITE, WHITE, SKY_700, GLASS_400, FROST_LOW, SKY_100, MIST_50,
    ];
    let mut out = [0; 31];
    let mut i = 0;
    while i < table.len() {
        // the swap of red and blue is its own inverse
        out[i] = rgb(table[i]);
        i += 1;
    }
    out
};

// Measures of `docs/tema-7-like.md` §4, in pixels.
const TITLE: i32 = 30;
const CAPTION_WIDTH: i32 = 28;
const CLOSE_WIDTH: i32 = 40;
const CAPTION_BUTTON: i32 = 20;
const CAPTION_RADIUS: i32 = 4;
const SIZING_BORDER: i32 = 6;
const FIXED_BORDER: i32 = 4;
const WINDOW_RADIUS: i32 = 6;
const RADIUS: i32 = 3;
const MENU_BAR: i32 = 22;
const SCROLL: i32 = 16;
const CHECK: i32 = 14;
const FIELD: i32 = 23;
const FIELD_INSET: i32 = 2;
/// Segment of the combo arrow (§5).
const DROP_BUTTON: i32 = 16;
const PROGRESS: i32 = 16;
const TAB: i32 = 22;
const TAB_RISE: i32 = 3;
const GROUP_RADIUS: i32 = 4;
const ICON_COLUMN: i32 = 30;
/// Our choice: from the line of the icon column to the label.
const MENU_LABEL_GAP: i32 = 6;
/// The shine of the frame ends here, from the top of the window (§5.1).
const SHINE: i32 = 15;
/// Band of the no-effect gradient (§2).
const BAND: i32 = 4;

// Alpha of level 1 (§2): 0.66 shine, 0.58 body, 0.80 inactive.
const ALPHA_SHINE: u8 = 168;
const ALPHA_BODY: u8 = 148;
const ALPHA_INACTIVE: u8 = 204;
/// Our choice: opacity of the scrim.
const ALPHA_SCRIM: u8 = 64;

// Pixel glyphs, our own (`docs/mockups/7-like.html`); the ones shared with the
// XP-like are in `pixel.rs`.
const MINIMIZE: &[&str] = &[".........", ".........", ".........", ".........", ".........", ".........", ".........", "XXXXXXXXX", "XXXXXXXXX"];
const MAXIMIZE: &[&str] = &["XXXXXXXXX", "XXXXXXXXX", "X.......X", "X.......X", "X.......X", "X.......X", "X.......X", "X.......X", "XXXXXXXXX"];
const CLOSE: &[&str] = &["XX.....XX", "XXX...XXX", ".XXX.XXX.", "..XXXXX..", "...XXX...", "..XXXXX..", ".XXX.XXX.", "XXX...XXX", "XX.....XX"];
const CHEVRON_DOWN: &[&str] = &["X.....X", ".X...X.", "..X.X..", "...X..."];
const CHEVRON_RIGHT: &[&str] = &["X...", ".X..", "..X.", "...X", "..X.", ".X..", "X..."];

/// Runs `f` with the clip narrowed to `r`.
fn clipped(t: &mut dyn Target, r: Rect, f: impl FnOnce(&mut dyn Target)) {
    let old = t.clip();
    let new = intersect(old, r);
    if is_empty(new) {
        return;
    }
    t.set_clip(new);
    f(t);
    t.set_clip(old);
}

fn color(colors: &[ColorRef], index: usize) -> Rgb {
    rgb(colors.get(index).copied().unwrap_or(COLORS[index]))
}

/// How much of the window behind the frame shows through (§2). Level 2, the
/// blurred glass, needs a GPU renderer and is not here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Glass {
    /// Level 1: the frame gradient with per-pixel alpha over what is already
    /// painted behind the window. The consumer repaints the backdrop first.
    Translucent,
    /// Level 0: the same gradient, opaque.
    #[default]
    Opaque,
    /// No effect: flat colours, for the old-hardware floor.
    Plain,
}

/// The 7-like theme.
#[derive(Clone, Copy, Debug, Default)]
pub struct SevenLike {
    glass: Glass,
}

impl SevenLike {
    /// The theme at a glass level.
    pub const fn new(glass: Glass) -> SevenLike {
        SevenLike { glass }
    }

    /// The glass level.
    pub const fn glass(&self) -> Glass {
        self.glass
    }

    fn plain(&self) -> bool {
        self.glass == Glass::Plain
    }

    fn smooth(&self) -> Smoothing {
        if self.plain() { Smoothing::Hard } else { Smoothing::Smooth }
    }

    /// The two-tone gloss; one gradient without effect.
    fn gloss(&self, [a, b, c, d]: [Rgb; 4]) -> Brush {
        if self.plain() { Brush::Vertical(a, d) } else { Brush::Gloss(a, b, c, d) }
    }

    /// The ordinary vertical gradient; 4 px bands without effect.
    fn ramp(&self, a: Rgb, b: Rgb) -> Brush {
        if self.plain() { Brush::Banded(a, b, BAND) } else { Brush::Vertical(a, b) }
    }

    fn fill(&self, t: &mut dyn Target, r: Rect, radius: i32, brush: Brush) {
        fill_round(t, r, Corners::all(radius), brush, self.smooth());
    }

    fn stroke(&self, t: &mut dyn Target, r: Rect, radius: i32, width: i32, color: Rgb) {
        stroke_round(t, r, Corners::all(radius), width, color, self.smooth());
    }

    /// A one-pixel border with `brush` inside it.
    fn boxed(&self, t: &mut dyn Target, r: Rect, corners: Corners, edge: Rgb, brush: Brush) {
        fill_round(t, r, corners, Brush::Solid(edge), self.smooth());
        fill_round(t, inset(r, 1), corners.inner(1), brush, self.smooth());
    }

    fn soft_box(&self, t: &mut dyn Target, r: Rect, radius: i32, edge: Rgb, brush: Brush) {
        self.boxed(t, r, Corners::all(radius), edge, brush);
    }

    /// The solid focus outline: 2 px, 1 px inside the border.
    fn focus(&self, t: &mut dyn Target, r: Rect) {
        self.stroke(t, inset(r, 2), 2, 2, SKY_500);
    }

    /// A member of a joined group: the left edge of a member that is not the
    /// first is the divider; the right edge of one that is not the last is left
    /// to its neighbour.
    fn joined(&self, t: &mut dyn Target, r: Rect, place: Place, radius: i32, edge: Rgb, brush: Brush) {
        let corners = place.corners(radius);
        let over = i32::from(matches!(place, Place::First | Place::Middle));
        clipped(t, r, |t| self.boxed(t, [r[0], r[1], r[2] + over, r[3]], corners, edge, brush));
    }

    fn button(&self, t: &mut dyn Target, r: Rect, radius: i32, s: State) {
        if s.has(State::DISABLED) {
            self.soft_box(t, r, radius, MIST_300, Brush::Solid(MIST_50));
            return;
        }
        let (edge, tones) = button_look(s);
        self.soft_box(t, r, radius, edge, self.gloss(tones));
        if s.has(State::FOCUSED) {
            self.focus(t, r);
        }
    }

    /// Tool and command buttons: nothing at rest.
    fn tool(&self, t: &mut dyn Target, r: Rect, s: State) {
        let on = s.has(State::SELECTED) || s.has(State::CHECKED) || s.has(State::OPEN);
        if !s.has(State::DISABLED) {
            if s.has(State::PUSHED) {
                self.soft_box(t, r, RADIUS, SKY_600, self.ramp(SKY_200, SKY_100));
            } else if s.has(State::HOT) {
                self.soft_box(t, r, RADIUS, SKY_300, self.ramp(WHITE, SKY_200));
            } else if on {
                self.soft_box(t, r, RADIUS, SKY_300, Brush::Solid(SKY_100));
            }
        }
        if s.has(State::FOCUSED) {
            self.focus(t, r);
        }
    }

    /// Check box and radio button.
    fn check(&self, t: &mut dyn Target, r: Rect, radio: bool, s: State) {
        let r = square(r, CHECK);
        let on = s.has(State::CHECKED) || s.has(State::MIXED);
        let (mut edge, a, b) = if s.has(State::DISABLED) {
            let face = if on { MIST_300 } else { MIST_50 };
            (MIST_300, face, face)
        } else if s.has(State::PUSHED) {
            (SKY_600, SKY_200, SKY_100)
        } else if on && s.has(State::HOT) {
            (SKY_700, SKY_500, SKY_600)
        } else if on {
            (SKY_800, SKY_600, SKY_700)
        } else if s.has(State::HOT) {
            (SKY_500, SKY_50, SKY_100)
        } else {
            (MIST_500, WHITE, MIST_50)
        };
        let focused = s.has(State::FOCUSED) && !s.has(State::DISABLED);
        if focused {
            edge = SKY_600;
        }
        let radius = if radio { CHECK } else { 2 };
        self.soft_box(t, r, radius, edge, self.ramp(a, b));
        // the focus on the box itself is the second line of a focused field
        if focused {
            self.stroke(t, inset(r, 1), if radio { CHECK } else { 1 }, 1, SKY_300);
        }
        // a pushed box has a light face: the mark turns dark to stay visible
        let mark = if s.has(State::PUSHED) && !s.has(State::DISABLED) { SKY_800 } else { WHITE };
        if !on {
        } else if radio {
            disc16(t, (r[0] + r[2]) * 8, (r[1] + r[3]) * 8, 48, mark, self.smooth());
        } else if s.has(State::MIXED) {
            t.fill([r[0] + 3, r[1] + 6, r[0] + 11, r[1] + 8], mark);
        } else {
            glyph(t, CHECK_MARK, r, mark);
        }
    }

    /// Border of a field and, for the common component, its interior.
    fn field(&self, t: &mut dyn Target, r: Rect, kind: FieldKind, s: State, interior: Option<Rgb>) {
        let search = kind == FieldKind::Search;
        let edge = match () {
            () if s.has(State::DISABLED) => MIST_300,
            () if s.has(State::ERROR) => RED_HIGH,
            () if s.has(State::FOCUSED) => SKY_600,
            () if s.has(State::HOT) => SKY_400,
            () if search => GLASS_EDGE,
            () => MIST_400,
        };
        if let Some(face) = interior {
            let face = if s.has(State::DISABLED) { MIST_50 } else { face };
            self.fill(t, inset(r, 1), RADIUS - 1, Brush::Solid(face));
        }
        self.stroke(t, r, RADIUS, 1, edge);
        if s.has(State::FOCUSED) && !s.has(State::DISABLED) {
            let inner = if s.has(State::ERROR) { RED_SHINE } else { SKY_200 };
            self.stroke(t, inset(r, 1), RADIUS - 1, 1, inner);
        }
    }

    /// The frame: everything outside the client area (§5.1). `caption` is the
    /// title band below the border.
    fn frame(&self, t: &mut dyn Target, r: Rect, caption: i32, border: i32, active: bool, colors: &[ColorRef]) {
        let corners = Corners::all(if border > 0 { WINDOW_RADIUS } else { 0 });
        let height = r[3] - r[1];
        let (shine, body, light) = if active {
            (
                Brush::Vertical(GLASS_100, color(colors, COLOR_ACTIVECAPTION)),
                Brush::Vertical(GLASS_300, color(colors, COLOR_GRADIENTACTIVECAPTION)),
                GLASS_LIGHT,
            )
        } else {
            (
                Brush::Solid(color(colors, COLOR_INACTIVECAPTION)),
                Brush::Vertical(FROST_MID, color(colors, COLOR_GRADIENTINACTIVECAPTION)),
                WHITE,
            )
        };
        let clip = intersect(r, t.clip());
        for y in clip[1]..clip[3] {
            let row = y - r[1];
            let mut c = match () {
                () if self.plain() => if active { GLASS_300 } else { FROST_MID },
                () if row < SHINE => shine.row(row, SHINE),
                () => body.row(row - SHINE, height - SHINE),
            };
            if row == 1 && border > 0 && !self.plain() {
                c = light;
            }
            let alpha = match (active, row < SHINE) {
                (false, _) => ALPHA_INACTIVE,
                (true, true) => ALPHA_SHINE,
                (true, false) => ALPHA_BODY,
            };
            let full = y < r[1] + border + caption || y >= r[3] - border;
            let spans = if full { [(r[0], r[2]), (0, 0)] } else { [(r[0], r[0] + border), (r[2] - border, r[2])] };
            for (from, to) in spans {
                clipped(t, [from, y, to, y + 1], |t| {
                    if self.glass == Glass::Translucent {
                        blend_round(t, r, corners, c, alpha, Smoothing::Smooth);
                    } else {
                        fill_round(t, r, corners, Brush::Solid(c), self.smooth());
                    }
                });
            }
        }
        let (edge, line) = if active { (GLASS_EDGE, GLASS_LINE) } else { (FROST_EDGE, FROST_EDGE) };
        let inner = [r[0] + border, r[1] + border + caption, r[2] - border, r[3] - border];
        if border > 0 {
            stroke_round(t, r, corners, 1, edge, self.smooth());
            if !is_empty(inner) {
                outline(t, inset(inner, -1), line);
            }
        } else if caption > 0 {
            t.fill([r[0], inner[1] - 1, r[2], inner[1]], line);
        }
    }

    fn caption_button(&self, t: &mut dyn Target, r: Rect, button: CaptionButton, place: Place, s: State) {
        if button == CaptionButton::SystemMenu {
            return;
        }
        let close = button == CaptionButton::Close;
        let (pushed, hot) = (s.has(State::PUSHED), s.has(State::HOT));
        let active = s.has(State::ACTIVE);
        // hover and push light an inactive window's buttons like an active one's
        let lit = !s.has(State::DISABLED) && (active || pushed || hot);
        let tones = match () {
            () if !lit => [WHITE, MIST_50, MIST_100, MIST_200],
            () if close && pushed => [RED_HIGH, RED_LOW, RED_LOW, RED_EDGE],
            () if close && hot => [RED_SHINE, RED_SHINE, RED_LIGHT, RED_HIGH],
            () if close => [RED_SHINE, RED_LIGHT, RED_HIGH, RED_LOW],
            () if pushed => [SKY_200, SKY_300, SKY_400, SKY_500],
            () if hot => [WHITE, SKY_50, SKY_300, SKY_400],
            () => [WHITE, SKY_50, SKY_200, SKY_300],
        };
        let brush = if !self.plain() {
            self.gloss(tones)
        } else {
            Brush::Solid(match () {
                () if !lit => MIST_100,
                () if close && pushed => RED_LOW,
                () if close && hot => RED_LIGHT,
                () if close => RED_HIGH,
                () if pushed => SKY_400,
                () if hot => SKY_300,
                () => SKY_200,
            })
        };
        let edge = if active { GLASS_EDGE } else { FROST_EDGE };
        self.joined(t, r, place, CAPTION_RADIUS, edge, brush);
        let rows = match button {
            CaptionButton::Minimize => MINIMIZE,
            CaptionButton::Maximize => MAXIMIZE,
            CaptionButton::Restore => RESTORE,
            CaptionButton::Help => HELP,
            _ => CLOSE,
        };
        glyph(t, rows, r, glyph_color(close, s));
        if s.has(State::FOCUSED) {
            self.focus(t, r);
        }
    }

    fn scroll(&self, t: &mut dyn Target, part: ScrollPart, vertical: bool, r: Rect, s: State) {
        // the track with its inner line, and the 15 px beside it
        let line = if vertical { [r[0], r[1], r[0] + 1, r[3]] } else { [r[0], r[1], r[2], r[1] + 1] };
        let body = if vertical { [r[0] + 1, r[1], r[2], r[3]] } else { [r[0], r[1] + 1, r[2], r[3]] };
        let disabled = s.has(State::DISABLED);
        let pushed = s.has(State::PUSHED) && !disabled;
        let hot = s.has(State::HOT) && !disabled;
        let paint_box = pushed || hot;
        let (edge, a, b) = match () {
            () if pushed => (SKY_600, SKY_200, SKY_100),
            () if hot => (SKY_400, SKY_50, SKY_200),
            () => (MIST_400, MIST_50, MIST_200),
        };
        if part != ScrollPart::Thumb {
            t.fill(r, MIST_100);
            t.fill(line, MIST_200);
        }
        match part {
            ScrollPart::Track => {}
            ScrollPart::Thumb => {
                if disabled {
                    return;
                }
                self.soft_box(t, body, RADIUS, edge, self.ramp(a, b));
                let (cx, cy) = ((body[0] + body[2]) / 2, (body[1] + body[3]) / 2);
                let long = if vertical { body[3] - body[1] } else { body[2] - body[0] };
                if long >= 11 {
                    for k in [-2, 0, 2] {
                        let stroke = if vertical { [cx - 3, cy + k, cx + 4, cy + k + 1] } else { [cx + k, cy - 3, cx + k + 1, cy + 4] };
                        t.fill(stroke, MIST_400);
                    }
                }
            }
            ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
                if paint_box {
                    self.soft_box(t, body, RADIUS, edge, self.ramp(a, b));
                }
                let rows = match (part == ScrollPart::ArrowStart, vertical) {
                    (true, true) => UP,
                    (false, true) => DOWN,
                    (true, false) => LEFT,
                    (false, false) => RIGHT,
                };
                let ink = match () {
                    () if disabled => MIST_300,
                    () if pushed => SKY_800,
                    () if hot => SKY_700,
                    () => MIST_700,
                };
                glyph(t, rows, body, ink);
            }
        }
    }

    /// The green trough and its continuous fill; `from`/`to` in pixels of the
    /// inside, `None` when nothing is filled.
    fn progress(&self, t: &mut dyn Target, r: Rect, fill: Option<(i32, i32)>) {
        self.soft_box(t, r, RADIUS, MIST_400, Brush::Solid(MIST_100));
        if let Some((from, to)) = fill
            && to > from
        {
            let inner = inset(r, 2);
            let part = [inner[0] + from, inner[1], inner[0] + to, inner[3]];
            self.fill(t, part, 2, self.gloss([GREEN_SHINE, GREEN_HIGH, GREEN_MID, GREEN_LOW]));
        }
    }

    fn ring(&self, t: &mut dyn Target, r: Rect, from: i32, sweep: i32) {
        let d = (r[2] - r[0]).min(r[3] - r[1]);
        let width = (d / 8).max(2);
        let centre = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let radius = (d - width) * 8;
        ring16(t, centre.0, centre.1, radius, width * 16, MIST_200, self.smooth());
        if sweep > 0 {
            arc16(t, centre, radius, width * 16, from, sweep, GREEN_MID, self.smooth());
        }
    }

    /// Selected and hot items of panes and views (§5.3).
    fn pane_item(&self, t: &mut dyn Target, r: Rect, s: State) {
        if s.has(State::SELECTED) {
            let (edge, face) = if s.has(State::DISABLED) { (MIST_300, MIST_100) } else { (SKY_300, SKY_100) };
            self.soft_box(t, r, RADIUS, edge, Brush::Solid(face));
        } else if !s.has(State::DISABLED) && (s.has(State::HOT) || s.has(State::PUSHED)) {
            self.soft_box(t, r, RADIUS, SKY_200, Brush::Solid(SKY_50));
        }
        if s.has(State::FOCUSED) {
            self.focus(t, r);
        }
    }

    /// A band with a gradient and a line at one side: command and details bars.
    fn band(&self, t: &mut dyn Target, r: Rect, line_on_top: bool) {
        fill_round(t, r, Corners::NONE, self.ramp(SKY_50, SKY_100), self.smooth());
        let y = if line_on_top { r[1] } else { r[3] - 1 };
        t.fill([r[0], y, r[2], y + 1], SKY_200);
    }

    fn common(&self, t: &mut dyn Target, part: Common, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
        let disabled = s.has(State::DISABLED);
        let (pushed, hot) = (s.has(State::PUSHED) && !disabled, s.has(State::HOT) && !disabled);
        match part {
            Common::Button(ButtonKind::Text) => self.tool(t, r, s),
            Common::Button(ButtonKind::Filled) => self.button(t, r, RADIUS, s.with(State::DEFAULT)),
            Common::Button(_) => self.button(t, r, RADIUS, s),
            Common::Fab => self.button(t, r, WINDOW_RADIUS, s.with(State::DEFAULT)),
            Common::IconButton(IconButtonKind::Standard) => self.tool(t, r, s),
            Common::IconButton(IconButtonKind::Filled) if !disabled => {
                self.nav_face(t, r, RADIUS, s);
            }
            Common::IconButton(IconButtonKind::Tonal) if !disabled && !pushed && !hot => {
                self.soft_box(t, r, RADIUS, SKY_300, Brush::Solid(SKY_100));
                if s.has(State::FOCUSED) {
                    self.focus(t, r);
                }
            }
            Common::IconButton(_) => self.button(t, r, RADIUS, s),
            Common::ToolGroup => {}
            Common::Switch { position } => {
                let on = position >= 500;
                let (edge, a, b) = match () {
                    () if disabled => (MIST_300, if on { MIST_300 } else { MIST_50 }, if on { MIST_300 } else { MIST_50 }),
                    () if on && hot => (SKY_700, SKY_500, SKY_600),
                    () if on => (SKY_800, SKY_600, SKY_700),
                    () if hot => (SKY_500, SKY_50, SKY_100),
                    () => (MIST_500, WHITE, MIST_50),
                };
                let h = r[3] - r[1];
                self.soft_box(t, r, h, edge, self.ramp(a, b));
                let x = r[0] + (r[2] - r[0] - h).max(0) * i32::from(position.min(1000)) / 1000;
                let thumb = [x, r[1], x + h, r[3]];
                let (edge, tones) = if disabled { (MIST_300, [MIST_50; 4]) } else { button_look(s.without(State::DEFAULT)) };
                self.soft_box(t, thumb, h, edge, self.gloss(tones));
                if s.has(State::FOCUSED) {
                    self.stroke(t, r, h, 2, SKY_500);
                }
            }
            Common::SliderTrack { value } => {
                let mid = (r[1] + r[3]) / 2;
                let groove = [r[0], mid - 2, r[2], mid + 2];
                self.soft_box(t, groove, 2, if disabled { MIST_300 } else { MIST_400 }, Brush::Solid(MIST_100));
                let w = (r[2] - r[0]) * i32::from(value.min(1000)) / 1000;
                if w > 0 {
                    let brush = if disabled { Brush::Solid(MIST_300) } else { self.ramp(SKY_600, SKY_700) };
                    self.fill(t, [r[0], mid - 2, r[0] + w, mid + 2], 2, brush);
                }
            }
            Common::SliderThumb => self.button(t, r, RADIUS, s),
            Common::Progress { value } => {
                let room = r[2] - r[0] - 4;
                self.progress(t, r, Some((0, room * i32::from(value.min(1000)) / 1000)));
            }
            Common::ProgressBusy { phase } => {
                let room = (r[2] - r[0] - 4).max(0);
                let len = room / 4;
                let start = (room + len) * i32::from(phase) / 256 - len;
                self.progress(t, r, Some((start.max(0), (start + len).min(room))));
            }
            Common::ProgressRing { value } => self.ring(t, r, 0, i32::from(value.min(1000)) * 256 / 1000),
            Common::ProgressRingBusy { phase } => self.ring(t, r, i32::from(phase), 64),
            Common::Field { kind, .. } => self.field(t, r, kind, s, Some(color(colors, COLOR_WINDOW))),
            Common::WindowBack { caption, border } => self.frame(t, r, caption, border, s.has(State::ACTIVE), colors),
            Common::CaptionGroup => {
                let edge = if s.has(State::ACTIVE) { GLASS_EDGE } else { FROST_EDGE };
                self.stroke(t, r, CAPTION_RADIUS, 1, edge);
            }
            Common::CaptionButton(button, place) => self.caption_button(t, r, button, place, s),
            // the strip owns the top line of the panel, so that the selected tab can open it
            Common::TabStrip => t.fill([r[0], r[3] - 1, r[2], r[3]], MIST_400),
            Common::Tab => {
                let top = Corners::top(RADIUS);
                if s.has(State::SELECTED) {
                    let edge = MIST_400;
                    // one row past the rectangle, clipped away: no bottom border
                    clipped(t, r, |t| self.boxed(t, [r[0], r[1], r[2], r[3] + 1], top, edge, Brush::Solid(WHITE)));
                } else {
                    let low = [r[0], r[1] + TAB_RISE, r[2], r[3]];
                    let (edge, a, b) = if hot || pushed { (SKY_400, SKY_50, SKY_100) } else { (MIST_400, MIST_50, MIST_100) };
                    self.boxed(t, low, top, edge, self.ramp(a, b));
                    t.fill([r[0], r[3] - 1, r[2], r[3]], MIST_400);
                }
                if s.has(State::FOCUSED) {
                    let low = if s.has(State::SELECTED) { r } else { [r[0], r[1] + TAB_RISE, r[2], r[3]] };
                    self.focus(t, low);
                }
            }
            Common::TabPanel => {
                t.fill(r, WHITE);
                t.fill([r[0], r[1], r[0] + 1, r[3]], MIST_400);
                t.fill([r[2] - 1, r[1], r[2], r[3]], MIST_400);
                t.fill([r[0], r[3] - 1, r[2], r[3]], MIST_400);
            }
            Common::SegmentTrack => {}
            Common::Segment(place) => {
                let chosen = s.has(State::SELECTED) || s.has(State::CHECKED);
                let (edge, tones) = if disabled {
                    (MIST_300, [if chosen { MIST_200 } else { MIST_50 }; 4])
                } else {
                    button_look(s.without(State::DEFAULT).when(chosen, State::PUSHED))
                };
                self.joined(t, r, place, RADIUS, edge, self.gloss(tones));
                if s.has(State::FOCUSED) {
                    self.focus(t, r);
                }
            }
            Common::Chip => {
                if (s.has(State::CHECKED) || s.has(State::SELECTED)) && !pushed && !hot {
                    let (edge, face) = if disabled { (MIST_300, MIST_100) } else { (SKY_300, SKY_100) };
                    self.soft_box(t, r, RADIUS, edge, Brush::Solid(face));
                    if s.has(State::FOCUSED) {
                        self.focus(t, r);
                    }
                } else {
                    self.button(t, r, RADIUS, s);
                }
            }
            Common::Badge => self.fill(t, r, r[3] - r[1], Brush::Solid(if disabled { MIST_400 } else { RED_HIGH })),
            Common::Card(kind) => {
                use uui_theme::CardKind;
                let (mut edge, mut face) = match kind {
                    CardKind::Filled => (MIST_200, MIST_50),
                    CardKind::Elevated | CardKind::Outlined => (MIST_300, WHITE),
                };
                if s.has(State::SELECTED) {
                    (edge, face) = (SKY_300, SKY_100);
                } else if pushed {
                    (edge, face) = (SKY_400, SKY_100);
                } else if hot {
                    (edge, face) = (SKY_300, SKY_50);
                }
                self.soft_box(t, r, GROUP_RADIUS, edge, Brush::Solid(face));
                // no shadows in this theme: a heavier foot marks the raised card
                if kind == CardKind::Elevated {
                    t.fill([r[0] + GROUP_RADIUS, r[3] - 2, r[2] - GROUP_RADIUS, r[3] - 1], edge);
                }
                if s.has(State::FOCUSED) {
                    self.focus(t, r);
                }
            }
            Common::ListRow | Common::CalendarDay => {
                if s.has(State::SELECTED) {
                    let face = if disabled { MIST_200 } else { color(colors, COLOR_HIGHLIGHT) };
                    self.fill(t, r, 2, Brush::Solid(face));
                } else if hot || pushed {
                    self.soft_box(t, r, 2, SKY_200, Brush::Solid(SKY_50));
                }
                // today
                if part == Common::CalendarDay && s.has(State::DEFAULT) {
                    self.stroke(t, r, 2, 1, if s.has(State::SELECTED) { SKY_800 } else { SKY_600 });
                }
                if s.has(State::FOCUSED) {
                    let ink = if s.has(State::SELECTED) { SKY_200 } else { SKY_500 };
                    self.stroke(t, inset(r, 1), 2, 2, ink);
                }
            }
            Common::ColumnHeader => {
                let (a, b) = match () {
                    () if pushed => (SKY_100, SKY_200),
                    () if hot => (SKY_50, SKY_100),
                    () => (WHITE, MIST_50),
                };
                fill_round(t, r, Corners::NONE, self.ramp(a, b), self.smooth());
                t.fill([r[2] - 1, r[1], r[2], r[3]], MIST_200);
                t.fill([r[0], r[3] - 1, r[2], r[3]], MIST_200);
                if s.has(State::FOCUSED) {
                    self.focus(t, r);
                }
            }
            Common::Divider => {
                if r[2] - r[0] >= r[3] - r[1] {
                    let y = (r[1] + r[3] - 1) / 2;
                    t.fill([r[0], y, r[2], y + 1], MIST_200);
                } else {
                    let x = (r[0] + r[2] - 1) / 2;
                    t.fill([x, r[1], x + 1, r[3]], MIST_200);
                }
            }
            Common::ToolBar | Common::CommandBar => self.band(t, r, false),
            Common::StatusBar | Common::NavigationBar => self.band(t, r, true),
            Common::SideBar | Common::TaskPane => {
                t.fill(r, WHITE);
                t.fill([r[2] - 1, r[1], r[2], r[3]], MIST_200);
            }
            Common::SideItem | Common::RailItem | Common::NavigationItem => self.pane_item(t, r, s),
            Common::PopupList => {
                outline(t, r, MIST_500);
                t.fill(inset(r, 1), WHITE);
            }
            Common::Tooltip => self.soft_box(t, r, RADIUS, MIST_500, Brush::Solid(WHITE)),
            Common::Dialog => self.soft_box(t, r, WINDOW_RADIUS, GLASS_EDGE, Brush::Solid(color(colors, COLOR_BTNFACE))),
            Common::Snackbar => self.soft_box(t, r, GROUP_RADIUS, SKY_300, self.ramp(SKY_50, SKY_100)),
            Common::Scrim => {
                if self.plain() {
                    t.pattern(r, &[0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55], (0, 0), MIST_500, None);
                } else {
                    blend(t, r, MIST_900, ALPHA_SCRIM);
                }
            }
            Common::ExpanderHeader | Common::TaskPaneHeader => {
                t.fill(r, WHITE);
                if hot || pushed {
                    self.soft_box(t, r, RADIUS, SKY_200, Brush::Solid(SKY_50));
                } else {
                    t.fill([r[0], r[3] - 1, r[2], r[3]], MIST_200);
                }
                if s.has(State::FOCUSED) {
                    self.focus(t, r);
                }
            }
            Common::ExpanderBody | Common::TaskPaneBody => t.fill(r, WHITE),
            Common::TreeToggle => {
                let ink = match () {
                    () if disabled => GREY_TEXT,
                    // on the solid selection of its row
                    () if s.has(State::SELECTED) => WHITE,
                    () if hot || pushed => SKY_600,
                    () => MIST_700,
                };
                glyph(t, if s.has(State::OPEN) { CHEVRON_DOWN } else { CHEVRON_RIGHT }, r, ink);
                if s.has(State::FOCUSED) {
                    self.stroke(t, r, 2, 1, SKY_500);
                }
            }
            Common::NavButton => {
                let c = square(r, i32::MAX);
                if disabled {
                    let brush = if self.plain() { Brush::Solid(MIST_100) } else { self.gloss([WHITE, MIST_50, MIST_100, MIST_200]) };
                    self.soft_box(t, c, c[2] - c[0], GLASS_EDGE, brush);
                } else {
                    self.nav_face(t, c, c[2] - c[0], s);
                }
            }
            Common::Breadcrumb => {
                let edge = if s.has(State::FOCUSED) { SKY_600 } else { GLASS_EDGE };
                self.soft_box(t, r, RADIUS, edge, Brush::Solid(WHITE));
            }
            Common::BreadcrumbSegment => {
                if pushed || s.has(State::OPEN) {
                    self.soft_box(t, r, 2, SKY_400, Brush::Solid(SKY_200));
                } else if hot {
                    self.soft_box(t, r, 2, SKY_300, Brush::Solid(SKY_100));
                }
                if s.has(State::FOCUSED) {
                    self.stroke(t, r, 2, 2, SKY_500);
                }
            }
            _ => return Drawn::NotDrawn,
        }
        Drawn::Done
    }

    /// The blue face of the back button, also of the filled icon button.
    fn nav_face(&self, t: &mut dyn Target, r: Rect, radius: i32, s: State) {
        let (pushed, hot) = (s.has(State::PUSHED), s.has(State::HOT));
        let tones = match () {
            () if pushed => [SKY_400, SKY_500, SKY_700, SKY_800],
            () if hot => [SKY_300, SKY_300, SKY_500, SKY_600],
            () => [SKY_300, SKY_400, SKY_600, SKY_700],
        };
        let brush = if !self.plain() {
            self.gloss(tones)
        } else {
            Brush::Solid(if pushed {
                SKY_700
            } else if hot {
                SKY_500
            } else {
                SKY_600
            })
        };
        self.soft_box(t, r, radius, SKY_800, brush);
        if s.has(State::FOCUSED) {
            self.stroke(t, inset(r, 2), radius, 2, SKY_100);
        }
    }

    /// A generic bevel in the colours of this theme.
    fn edge(&self, t: &mut dyn Target, e: uui_theme::Edge, r: Rect, colors: &[ColorRef]) {
        let outer = [(MIST_200, MIST_500), (MIST_500, MIST_200)];
        let inner = [(WHITE, MIST_300), (MIST_300, WHITE)];
        uui_theme::draw_edge(t, r, e, outer, inner, color(colors, COLOR_BTNFACE));
    }
}

/// Border and gloss tones of an enabled push button (§5).
fn button_look(s: State) -> (Rgb, [Rgb; 4]) {
    if s.has(State::PUSHED) {
        (SKY_600, [SKY_100, SKY_200, SKY_200, SKY_300])
    } else {
        let default = s.has(State::DEFAULT);
        if s.has(State::HOT) {
            (if default { SKY_600 } else { SKY_400 }, [WHITE, SKY_50, SKY_100, SKY_200])
        } else {
            (if default { SKY_600 } else { MIST_500 }, [WHITE, MIST_50, MIST_100, MIST_200])
        }
    }
}

/// Colour of a title button glyph.
fn glyph_color(close: bool, s: State) -> Rgb {
    let lit = s.has(State::ACTIVE) || s.has(State::HOT) || s.has(State::PUSHED);
    if s.has(State::DISABLED) || !lit {
        MIST_500
    } else if close {
        WHITE
    } else {
        MIST_900
    }
}

impl Theme for SevenLike {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
        if is_empty(intersect(r, t.clip())) {
            return Drawn::Done;
        }
        let disabled = s.has(State::DISABLED);
        match part {
            Part::DialogFace => t.fill(r, color(colors, COLOR_BTNFACE)),
            Part::PushButton => self.button(t, r, RADIUS, s),
            Part::CheckBox => self.check(t, r, false, s),
            Part::RadioButton => self.check(t, r, true, s),
            Part::GroupBox => self.stroke(t, r, GROUP_RADIUS, 1, MIST_300),
            Part::FieldFrame => self.field(t, r, FieldKind::Outlined, s, None),
            Part::DropButton => {
                let down = s.has(State::PUSHED) || s.has(State::OPEN);
                let line = match () {
                    () if disabled => MIST_200,
                    () if down => {
                        t.fill(r, SKY_100);
                        SKY_300
                    }
                    () if s.has(State::HOT) => {
                        t.fill(r, SKY_50);
                        SKY_300
                    }
                    () => MIST_200,
                };
                t.fill([r[0], r[1], r[0] + 1, r[3]], line);
                glyph(t, DOWN, [r[0] + 1, r[1], r[2], r[3]], if disabled { GREY_TEXT } else { MIST_700 });
            }
            Part::Scroll { part, vertical } => self.scroll(t, part, vertical, r, s),
            Part::SizeGrip => {
                // six dots along the diagonal corner
                for (i, j) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (0, 2)] {
                    let (x, y) = (r[2] - 3 - i * 4, r[3] - 3 - j * 4);
                    clipped(t, r, |t| t.fill([x, y, x + 2, y + 2], MIST_500));
                }
            }
            Part::FocusRect => self.stroke(t, r, 2, 2, SKY_500),
            Part::Edge(e) => self.edge(t, e, r, colors),
            Part::WindowBorder { kind, width } => {
                let active = s.has(State::ACTIVE);
                if kind == BorderKind::Thin {
                    outline(t, r, if active { GLASS_EDGE } else { FROST_EDGE });
                } else {
                    self.frame(t, r, 0, width, active, colors);
                }
            }
            // the title sits on the frame, which `WindowBack` paints
            Part::Caption => {}
            Part::CaptionButton(button) => self.caption_button(t, r, button, Place::Only, s),
            Part::MenuBar => {
                t.fill(r, MIST_50);
                t.fill([r[0], r[3] - 1, r[2], r[3]], MIST_200);
            }
            Part::MenuItem => {
                if s.has(State::SELECTED) || s.has(State::HOT) || s.has(State::OPEN) {
                    let edge = if disabled { MIST_300 } else { SKY_300 };
                    let brush = if disabled { Brush::Solid(MIST_100) } else { self.ramp(SKY_50, SKY_100) };
                    self.soft_box(t, r, RADIUS, edge, brush);
                }
                if s.has(State::FOCUSED) {
                    self.focus(t, r);
                }
            }
            Part::MenuPopup => {
                t.fill(r, WHITE);
                clipped(t, inset(r, 1), |t| {
                    t.fill([r[0] + 1, r[1], r[0] + 1 + ICON_COLUMN, r[3]], MIST_50);
                    t.fill([r[0] + 1 + ICON_COLUMN, r[1], r[0] + 2 + ICON_COLUMN, r[3]], MIST_200);
                });
                outline(t, r, MIST_500);
            }
            Part::MenuSeparator => {
                let y = (r[1] + r[3] - 1) / 2;
                // 4 px after the icon column of an item that starts at the menu padding
                clipped(t, r, |t| t.fill([r[0] + ICON_COLUMN + 5, y, r[2], y + 1], MIST_200));
            }
            Part::MenuCheck => glyph(t, MENU_CHECK, r, if disabled { GREY_TEXT } else { MIST_900 }),
            Part::MenuArrow => glyph(t, RIGHT, r, if disabled { GREY_TEXT } else { MIST_900 }),
            Part::Common(common) => return self.common(t, common, r, s, colors),
            _ => return Drawn::NotDrawn,
        }
        Drawn::Done
    }

    fn content(&self, part: Part, r: Rect, s: State) -> Rect {
        let down = i32::from(s.has(State::PUSHED) && !s.has(State::DISABLED));
        match part {
            Part::PushButton | Part::Common(Common::Button(_) | Common::Fab | Common::Chip) => [r[0], r[1] + down, r[2], r[3] + down],
            Part::FieldFrame | Part::Common(Common::Field { .. } | Common::Breadcrumb) => inset(r, FIELD_INSET),
            Part::Common(Common::Tab) if !s.has(State::SELECTED) => [r[0], r[1] + TAB_RISE, r[2], r[3]],
            Part::WindowBorder { width, .. } => inset(r, width),
            Part::Common(Common::WindowBack { caption, border }) => [r[0] + border, r[1] + border + caption, r[2] - border, r[3] - border],
            _ => r,
        }
    }

    fn label(&self, part: Part, s: State, colors: &[ColorRef]) -> Label {
        let c = |i: usize| color(colors, i);
        let disabled = s.has(State::DISABLED);
        let selected = s.has(State::SELECTED);
        let ink = match part {
            Part::Caption | Part::Common(Common::WindowBack { .. }) => c(if s.has(State::ACTIVE) { COLOR_CAPTIONTEXT } else { COLOR_INACTIVECAPTIONTEXT }),
            Part::CaptionButton(b) | Part::Common(Common::CaptionButton(b, _)) => glyph_color(b == CaptionButton::Close, s),
            Part::Common(Common::NavButton) => if disabled { MIST_400 } else { WHITE },
            _ if disabled => c(COLOR_GRAYTEXT),
            Part::Common(Common::ListRow | Common::CalendarDay) if selected => c(COLOR_HIGHLIGHTTEXT),
            Part::Common(Common::IconButton(IconButtonKind::Filled) | Common::Badge) => WHITE,
            Part::Common(Common::ListRow | Common::Field { .. } | Common::CalendarDay | Common::Card(_) | Common::TabPanel) | Part::FieldFrame => c(COLOR_WINDOWTEXT),
            Part::GroupBox | Part::Common(Common::ExpanderHeader | Common::TaskPaneHeader) => SKY_700,
            Part::MenuItem | Part::MenuPopup | Part::MenuCheck | Part::MenuArrow | Part::MenuBar => c(COLOR_MENUTEXT),
            Part::Scroll { .. } | Part::DropButton | Part::Common(Common::TreeToggle) => MIST_700,
            _ => c(COLOR_BTNTEXT),
        };
        Label { color: rgb(ink), emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let button = |b: CaptionButton| (if b == CaptionButton::Close { CLOSE_WIDTH } else { CAPTION_WIDTH }, CAPTION_BUTTON);
        Some(match part {
            Part::CheckBox | Part::RadioButton => (CHECK, CHECK),
            Part::CaptionButton(b) | Part::Common(Common::CaptionButton(b, _)) => button(b),
            Part::Scroll { part: ScrollPart::ArrowStart | ScrollPart::ArrowEnd, .. } => (SCROLL - 1, SCROLL - 1),
            Part::SizeGrip => (SCROLL, SCROLL),
            Part::DropButton => (DROP_BUTTON, FIELD - 2),
            _ => return None,
        })
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        Some(match metric {
            Metric::CaptionHeight => TITLE,
            Metric::CaptionButtonWidth => CAPTION_WIDTH,
            Metric::SizingBorder => SIZING_BORDER,
            Metric::FixedBorder => FIXED_BORDER,
            Metric::MenuHeight => MENU_BAR,
            Metric::ScrollWidth | Metric::ScrollHeight => SCROLL,
            Metric::FieldInset => FIELD_INSET,
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        &COLORS
    }
}

impl Style for SevenLike {
    fn draws(&self, part: Common) -> bool {
        part != Common::MenuTitle
    }

    // the list of a combo box has no column for marks (`docs/tema-7-like.md` §5)
    fn list_check(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        "7-like"
    }

    fn text(&self, role: TextRole) -> TextStyle {
        let (size, weight) = match role {
            TextRole::Body | TextRole::Button | TextRole::Menu => (12, 400),
            TextRole::Strong => (12, 600),
            TextRole::Small => (11, 400),
            TextRole::Title => (14, 400),
            TextRole::Headline => (18, 400),
            TextRole::Caption => (13, 400),
        };
        TextStyle { faces: &["Segoe UI", "Tahoma"], size, weight, line: size + 4, smooth: true }
    }

    fn size(&self, size: Size) -> i32 {
        match size {
            Size::Button => 24,
            Size::ButtonPad => 10,
            Size::ButtonMin => 84,
            Size::IconButton => 24,
            Size::Icon => 16,
            Size::Fab => 32,
            Size::Field => FIELD,
            Size::FieldPad => 5,
            Size::Check => CHECK,
            Size::SwitchWidth => 2 * CHECK,
            Size::SwitchHeight => CHECK,
            Size::SliderThumb => 11,
            Size::SliderThumbHeight => 20,
            Size::SliderTrack => PROGRESS,
            Size::Progress => PROGRESS,
            // the selected tab fills it; the others sit lower inside it
            Size::Tab => TAB + TAB_RISE,
            Size::TabPad => 12,
            Size::Segment => 24,
            Size::Chip => 22,
            Size::Row => 20,
            Size::ColumnHeader => 22,
            Size::MenuItem => 24,
            Size::MenuSeparator => 7,
            Size::MenuPad => 2,
            // the icon column, its line and the space before the label
            Size::MenuLead => ICON_COLUMN + 1 + MENU_LABEL_GAP,
            Size::MenuBar => MENU_BAR,
            Size::ToolBar => 32,
            Size::StatusBar => 22,
            Size::SideItem => 22,
            Size::RailItem => 48,
            Size::Rail => 64,
            Size::SideBar => 200,
            Size::NavigationBar => 54,
            Size::ScrollBar => SCROLL,
            Size::CardPad => 10,
            Size::Gap => 6,
            Size::Spacing => 12,
            Size::CalendarDay => 24,
            _ => 24,
        }
    }

    fn color(&self, role: ColorRole) -> Rgb {
        match role {
            ColorRole::Window => MIST_50,
            ColorRole::View | ColorRole::SideBar | ColorRole::OnAccent | ColorRole::OnSelection | ColorRole::OnError => WHITE,
            ColorRole::Text => MIST_900,
            ColorRole::TextDim => MIST_700,
            ColorRole::Placeholder | ColorRole::TextDisabled => GREY_TEXT,
            ColorRole::Accent | ColorRole::Selection => SKY_600,
            ColorRole::Link => SKY_700,
            ColorRole::Line => MIST_200,
            ColorRole::Error => RED_HIGH,
            _ => MIST_900,
        }
    }

    fn caption(&self) -> CaptionShape {
        CaptionShape {
            height: TITLE,
            side: Side::Right,
            width: CAPTION_WIDTH,
            close_width: CLOSE_WIDTH,
            button_height: CAPTION_BUTTON,
            // the last button ends on the client line, one pixel into the border
            margin: -1,
            unified_margin: -1,
            align: CaptionAlign::Top,
            radius: WINDOW_RADIUS,
            bottom_radius: WINDOW_RADIUS,
            border: SIZING_BORDER,
            ..CaptionShape::BASE
        }
    }
}
