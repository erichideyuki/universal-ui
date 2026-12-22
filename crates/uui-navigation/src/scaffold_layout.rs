// SPDX-License-Identifier: MPL-2.0

//! The scaffold of `docs/scaffold.md` as a pure function: from the declaration
//! (panes, appbars, rail, title bar, menus) and the size of the window it gives
//! the rectangle of everything. It draws nothing. Every space is measured in
//! `scaffold-spacing` (S).
//!
//! Port of our own engines `poc/scaffold/scaffold.js` and
//! `poc/janela/src/layout.rs`. The rules cited (P3, C2, A10...) are the
//! document's; where it does not decide, the guess is marked with the open
//! question (Q...).

use alloc::vec;
use alloc::vec::Vec;

use uui_core::{CaptionShape, Rect, Rgb};

use crate::{CaptionButtons, caption_room};

/// Smallest height of the first row of a unified title bar (T2).
pub const UNIFIED_MIN: i32 = 56;

/// How the window title bar shares the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleBar {
    /// The panes go up to the top of the window and the title disappears.
    #[default]
    Unified,
    /// The frame's title bar, a row above everything.
    Separate,
    /// A row as tall as the title bar, with the window buttons only (C8).
    Reserved,
    /// The title bar is drawn outside the scaffold's rectangle (by
    /// [`crate::WindowFrame`]), or there is none.
    Outside,
}

/// The rail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RailMode {
    /// No rail.
    #[default]
    None,
    /// Icon above label.
    Normal,
    /// Open side bar.
    Expanded,
    /// Closed; opens over the screen. In a small window every rail is this.
    Modal,
}

/// Background of a pane (P1), with tokens and semantic colours already
/// resolved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bg {
    /// The window shows through.
    #[default]
    Transparent,
    /// A card around the pane and its appbars (C1).
    Card,
    /// A colour.
    Color(Rgb),
}

/// A pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaneDecl {
    /// Background.
    pub background: Bg,
    /// Share of the width, like the `fr` of a CSS grid.
    pub fr: i32,
}

impl Default for PaneDecl {
    fn default() -> PaneDecl {
        PaneDecl { background: Bg::Transparent, fr: 1 }
    }
}

impl PaneDecl {
    /// A transparent pane of one share.
    pub fn new() -> PaneDecl {
        PaneDecl::default()
    }

    /// A pane in a card.
    pub fn card() -> PaneDecl {
        PaneDecl { background: Bg::Card, fr: 1 }
    }

    /// Sets the background.
    pub fn background(mut self, bg: Bg) -> PaneDecl {
        self.background = bg;
        self
    }

    /// Sets the share of the width.
    pub fn fr(mut self, fr: i32) -> PaneDecl {
        self.fr = fr;
        self
    }
}

/// An appbar (A1 to A3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarDecl {
    /// Columns it takes; 0 is 1.
    pub colspan: usize,
    /// First column.
    pub colskip: Option<usize>,
    /// First row.
    pub rowskip: Option<usize>,
    /// Height; 0 is the appbar height of the theme.
    pub height: i32,
    /// Background colour (A10); transparent without.
    pub color: Option<Rgb>,
}

impl BarDecl {
    /// An appbar in the next free place.
    pub const fn new() -> BarDecl {
        BarDecl { colspan: 0, colskip: None, rowskip: None, height: 0, color: None }
    }

    /// Takes several columns.
    pub const fn colspan(mut self, n: usize) -> BarDecl {
        self.colspan = n;
        self
    }

    /// Starts at a column.
    pub const fn colskip(mut self, n: usize) -> BarDecl {
        self.colskip = Some(n);
        self
    }

    /// Starts at a row.
    pub const fn rowskip(mut self, n: usize) -> BarDecl {
        self.rowskip = Some(n);
        self
    }

    /// Own height.
    pub const fn height(mut self, h: i32) -> BarDecl {
        self.height = h;
        self
    }

    /// Background colour.
    pub const fn color(mut self, color: Rgb) -> BarDecl {
        self.color = Some(color);
        self
    }
}

/// The declaration and the measures that depend on the theme.
#[derive(Clone, Copy, Debug)]
pub struct Config<'a> {
    /// Title bar.
    pub titlebar: TitleBar,
    /// A menu bar in the window.
    pub menus: bool,
    /// Rail.
    pub rail: RailMode,
    /// Colour of the rail (P7): transparent is the window's.
    pub rail_bg: Bg,
    /// The theme draws the rail as a side bar of its own (R2).
    pub own_side_bar: bool,
    /// `scaffold-spacing`.
    pub spacing: i32,
    /// Default height of an appbar.
    pub bar_h: i32,
    /// Height of the separate or reserved title bar.
    pub title_h: i32,
    /// Height of a menu bar outside the unified row.
    pub menu_h: i32,
    /// Width of the normal and of the expanded rail.
    pub rail_w: [i32; 2],
    /// Side of the rail toggle.
    pub toggle: i32,
    /// Shape of the window buttons.
    pub caption: CaptionShape,
    /// Which buttons the window offers.
    pub buttons: CaptionButtons,
    /// Panes; none declared is one (P4).
    pub panes: &'a [PaneDecl],
    /// Appbars.
    pub bars: &'a [BarDecl],
    /// The pane a small window shows.
    pub active: usize,
    /// Below this width the window is small: one pane at a time (C5).
    pub compact_below: i32,
}

impl Config<'_> {
    /// A starting point with no panes or bars declared.
    pub const BASE: Config<'static> = Config {
        titlebar: TitleBar::Unified,
        menus: false,
        rail: RailMode::None,
        rail_bg: Bg::Transparent,
        own_side_bar: false,
        spacing: 16,
        bar_h: 48,
        title_h: 32,
        menu_h: 30,
        rail_w: [80, 220],
        toggle: 40,
        caption: CaptionShape::BASE,
        buttons: CaptionButtons { minimize: true, maximize: true, maximized: false },
        panes: &[],
        bars: &[],
        active: 0,
        compact_below: 600,
    };
}

/// A row of the chrome, above the appbars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chrome {
    /// Separate title bar.
    Title,
    /// Reserved title bar.
    Reserved,
    /// Menu bar.
    Menu,
}

/// How a pane is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Nothing behind.
    Transparent,
    /// A colour.
    Fill,
    /// A card.
    Card,
    /// Declared as a card in a small window: the card goes away (C5).
    Plain,
}

/// Where the rail toggle is (R1, R2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    /// No rail.
    None,
    /// In the open rail.
    Rail,
    /// At the end of the side bar's strip of the first appbar row (R2).
    Slot,
    /// At the start of the first appbar, the rail being closed.
    Bar,
}

/// A pane in the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pane {
    /// Index in the declaration.
    pub index: usize,
    /// How it is painted.
    pub kind: Kind,
    /// Declared background.
    pub bg: Bg,
    /// What the colour or the card covers.
    pub rect: Rect,
    /// The body, without its padding.
    pub content: Rect,
}

/// An appbar in the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    /// Index in the declaration; `None` for the one made for the toggle (R1).
    pub decl: Option<usize>,
    /// Row.
    pub row: usize,
    /// First column.
    pub col: usize,
    /// Columns.
    pub span: usize,
    /// Where the content goes, clear of the window buttons (A4).
    pub rect: Rect,
    /// Padding on the left and on the right (A11).
    pub pad: [i32; 2],
    /// The background: the whole column, also under the window buttons.
    pub back: Rect,
    /// Inside a card.
    pub in_card: bool,
    /// Has the rail toggle at its start.
    pub toggle: bool,
    /// Background colour.
    pub color: Option<Rgb>,
}

/// The screen.
#[derive(Clone, Debug)]
pub struct Layout {
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
    /// One pane at a time.
    pub compact: bool,
    /// The rail as it is in this window.
    pub rail: RailMode,
    /// The open rail, or empty.
    pub rail_rect: Rect,
    /// Where the rail toggle is.
    pub toggle: Toggle,
    /// The toggle, or empty.
    pub toggle_rect: Rect,
    /// Chrome rows from the top: kind, top and height.
    pub chrome: Vec<(Chrome, i32, i32)>,
    /// The menu bar, clear of the window buttons, or empty.
    pub menu_rect: Rect,
    /// Heights of the appbar rows.
    pub row_h: Vec<i32>,
    /// Where the appbar rows, the rail and the pane colours start.
    pub app_top: i32,
    /// Height of the first row, the one of the window buttons.
    pub h0: i32,
    /// What the window buttons take on the left and on the right of it.
    pub caption: (i32, i32),
    /// Panes shown.
    pub panes: Vec<Pane>,
    /// Appbars shown.
    pub bars: Vec<Bar>,
    /// Colour bands of the appbars outside cards: the whole row (A10).
    pub bands: Vec<(Rect, Rgb)>,
}

impl Layout {
    /// The pane with this index of the declaration, when shown.
    pub fn pane(&self, index: usize) -> Option<&Pane> {
        self.panes.iter().find(|p| p.index == index)
    }

    /// The appbar of this index of the declaration, when shown.
    pub fn bar(&self, decl: usize) -> Option<&Bar> {
        self.bars.iter().find(|b| b.decl == Some(decl))
    }
}

/// Place of the appbars in the grid of `n` panes (A1, A3, C4): row, column and
/// number of columns of each.
pub fn place(bars: &[BarDecl], n: usize, is_card: impl Fn(usize) -> bool) -> Vec<(usize, usize, usize)> {
    let n = n.max(1);
    let mut taken: Vec<(usize, usize)> = Vec::new();
    // a bar does not cross a card
    let span_at = |c: usize, want: usize| if (c..n.min(c + want)).any(&is_card) { 1 } else { want.min(n - c) };
    let fits = |taken: &Vec<(usize, usize)>, r: usize, c: usize, s: usize| c + s <= n && (c..c + s).all(|j| !taken.contains(&(r, j)));
    let mut out = Vec::with_capacity(bars.len());
    let mut next = (0, 0);
    for b in bars {
        let want = b.colspan.max(1);
        let (mut r, mut c);
        if b.colskip.is_some() || b.rowskip.is_some() {
            c = b.colskip.unwrap_or(0).min(n - 1);
            r = b.rowskip.unwrap_or(0);
            while !fits(&taken, r, c, span_at(c, want)) {
                r += 1;
            }
        } else {
            // auto flow, as in a grid
            (r, c) = next;
            if c >= n {
                (r, c) = (r + 1, 0);
            }
            while !fits(&taken, r, c, span_at(c, want)) {
                c += 1;
                if c >= n {
                    (r, c) = (r + 1, 0);
                }
            }
        }
        let span = span_at(c, want);
        taken.extend((c..c + span).map(|j| (r, j)));
        out.push((r, c, span));
        next = (r, c + span);
    }
    out
}

/// Lays the scaffold out in a window of `w` by `h`.
pub fn layout(cfg: &Config<'_>, w: i32, h: i32) -> Layout {
    let (s, def, unified) = (cfg.spacing, cfg.bar_h, cfg.titlebar == TitleBar::Unified);
    let total = cfg.panes.len().max(1); // P4
    let decl = |i: usize| cfg.panes.get(i).copied().unwrap_or_default();
    let compact = w < cfg.compact_below;
    let active = cfg.active.min(total - 1);
    let vis: Vec<usize> = if compact { vec![active] } else { (0..total).collect() };
    let bg_of = |i: usize| decl(i).background;
    let is_card = |i: usize| !compact && bg_of(i) == Bg::Card;

    // R2: with a side bar of its own there is no normal rail; in a small
    // window the rail is modal (a guess)
    let mut rail = cfg.rail;
    if cfg.own_side_bar && rail == RailMode::Normal {
        rail = RailMode::Expanded;
    }
    if compact && rail != RailMode::None {
        rail = RailMode::Modal;
    }
    let rail_w = match rail {
        RailMode::Normal => cfg.rail_w[0],
        RailMode::Expanded => cfg.rail_w[1],
        _ => 0,
    };

    let mut bars: Vec<Bar> = place(cfg.bars, total, is_card)
        .into_iter()
        .enumerate()
        .map(|(i, (row, col, span))| Bar { decl: Some(i), row, col, span, rect: [0; 4], pad: [s, s], back: [0; 4], in_card: false, toggle: false, color: cfg.bars[i].color })
        .collect();
    if compact {
        // only the bars of the shown pane stay (a guess, Q13)
        bars.retain(|b| b.col <= active && active < b.col + b.span);
        let last = bars.iter().map(|b| b.row).max().unwrap_or(0);
        let used: Vec<usize> = (0..=last).filter(|r| bars.iter().any(|b| b.row == *r)).collect();
        for b in &mut bars {
            b.row = used.iter().position(|r| *r == b.row).unwrap_or(0);
            (b.col, b.span) = (0, 1);
        }
    }

    // R1, R2
    let toggle = match rail {
        RailMode::None => Toggle::None,
        RailMode::Modal => Toggle::Bar,
        _ if cfg.own_side_bar => Toggle::Slot,
        _ => Toggle::Rail,
    };
    if toggle == Toggle::Bar {
        match bars.iter_mut().find(|b| b.row == 0 && b.col == 0) {
            Some(b) => b.toggle = true,
            None => bars.push(Bar { decl: None, row: 0, col: 0, span: 1, rect: [0; 4], pad: [s, s], back: [0; 4], in_card: false, toggle: true, color: None }),
        }
    }

    let mut chrome: Vec<(Chrome, i32, i32)> = Vec::new();
    match cfg.titlebar {
        TitleBar::Separate => chrome.push((Chrome::Title, 0, cfg.title_h)),
        TitleBar::Reserved => chrome.push((Chrome::Reserved, 0, cfg.title_h)),
        TitleBar::Unified | TitleBar::Outside => {}
    }
    if cfg.menus {
        // the unified row does not change with the menus in it (T2)
        chrome.push((Chrome::Menu, 0, if unified { UNIFIED_MIN.max(def) } else { cfg.menu_h }));
    }

    let mut rows = bars.iter().map(|b| b.row + 1).max().unwrap_or(0);
    if toggle == Toggle::Slot {
        rows = rows.max(1);
    }
    let mut row_h = vec![0; rows];
    for b in &bars {
        let own = b.decl.map_or(0, |i| cfg.bars[i].height);
        row_h[b.row] = row_h[b.row].max(if own > 0 { own } else { def });
    }
    for (i, rh) in row_h.iter_mut().enumerate() {
        if *rh == 0 {
            *rh = if i == 0 && chrome.is_empty() && toggle != Toggle::Slot { cfg.title_h } else { def };
        }
    }
    if unified && chrome.is_empty() && rows > 0 {
        row_h[0] = row_h[0].max(UNIFIED_MIN); // T2
    }
    let mut y = 0;
    for r in &mut chrome {
        r.1 = y;
        y += r.2;
    }
    let (app_top, sum_h) = (y, row_h.iter().sum::<i32>());
    let h0 = match (chrome.first(), row_h.first()) {
        (Some(c), _) => c.2,
        (None, Some(r)) => *r,
        (None, None) if unified => UNIFIED_MIN,
        (None, None) => cfg.title_h,
    };
    // the buttons are on the scaffold only in a unified bar
    let caption = if unified { caption_room(&cfg.caption, w, h0, cfg.buttons) } else { (0, 0) };
    let menu_rect = chrome.iter().find(|c| c.0 == Chrome::Menu).map_or([0; 4], |&(_, top, height)| {
        let first = unified && top == 0;
        let (left, right) = if first { caption } else { (0, 0) };
        let mh = cfg.menu_h.min(height);
        let my = top + (height - mh) / 2;
        [left, my, w - right, my + mh]
    });

    // columns (P3, P6, C2, C3): no gap; S beside a card; -S between equal
    // backgrounds without a card
    let n = vis.len();
    let gaps: Vec<i32> = (0..n - 1)
        .map(|k| {
            let (i, j) = (vis[k], vis[k + 1]);
            if is_card(i) || is_card(j) {
                s
            } else if bg_of(i) == bg_of(j) {
                -s
            } else {
                0
            }
        })
        .collect();
    // P7: the first pane of the rail's colour goes S under it
    let rail_gap = if rail_w > 0 && !is_card(vis[0]) && bg_of(vis[0]) == cfg.rail_bg { -s } else { 0 };
    let inset_l = if is_card(vis[0]) && rail_w == 0 { s } else { rail_gap };
    let inset_r = if is_card(vis[n - 1]) { s } else { 0 };
    let frs: Vec<i32> = vis.iter().map(|i| decl(*i).fr.max(1)).collect();
    let tot: i32 = frs.iter().sum();
    let free = (w - rail_w - inset_l - inset_r - gaps.iter().sum::<i32>()).max(0);
    let mut x = rail_w + inset_l;
    let mut cols: Vec<(i32, i32)> = Vec::with_capacity(n);
    for (k, f) in frs.iter().enumerate() {
        let cw = (2 * free * f + tot) / (2 * tot);
        cols.push((x, x + cw));
        x += cw + gaps.get(k).copied().unwrap_or(0);
    }
    cols[n - 1].1 = w - inset_r;

    // C6; the card sits S below the top of the pane area (Q24)
    let card_top = app_top + s;
    let above = |r: usize| row_h[..r].iter().sum::<i32>();
    let rows_in = |k: usize| bars.iter().filter(|b| b.col == k).map(|b| b.row + 1).max().unwrap_or(0);
    // P3: a pane under an appbar of outside a card gets S on top
    let bar_over = |k: usize| bars.iter().any(|b| b.col <= k && k < b.col + b.span);

    let panes: Vec<Pane> = vis
        .iter()
        .enumerate()
        .map(|(k, &index)| {
            let ((x0, x1), bg) = (cols[k], bg_of(index));
            if is_card(index) {
                let ct = card_top + above(rows_in(k)) + s;
                return Pane { index, kind: Kind::Card, bg, rect: [x0, card_top, x1, h - s], content: [x0 + s, ct, x1 - s, h - 2 * s] };
            }
            let plain = bg == Bg::Card;
            let ct = app_top + sum_h + if plain || bar_over(k) { s } else { 0 };
            let kind = match bg {
                Bg::Card => Kind::Plain,
                Bg::Transparent => Kind::Transparent,
                Bg::Color(_) => Kind::Fill,
            };
            // P5: the colour goes up behind the appbars
            Pane { index, kind, bg, rect: [x0, app_top, x1, h], content: [x0 + s, ct, x1 - s, h - s] }
        })
        .collect();

    let mut bands: Vec<(Rect, Rgb)> = Vec::new();
    for b in &mut bars {
        let (p0, p1) = (panes[b.col], panes[b.col + b.span - 1]);
        b.in_card = p0.kind == Kind::Card;
        let (left, right) = (p0.rect[0], p1.rect[2]);
        let by = if b.in_card { card_top } else { app_top } + above(b.row);
        let bh = row_h[b.row];
        let (mut x1, mut x2) = (left, right);
        // A4: the window buttons push the content, not the background
        if chrome.is_empty() && by < h0 {
            if caption.0 > 0 && x1 < caption.0 + 4 {
                x1 = caption.0 + 4;
                b.pad[0] = 8;
            }
            if caption.1 > 0 && x2 > w - caption.1 {
                x2 = w - caption.1;
                b.pad[1] = 8;
            }
        }
        b.rect = [x1, by, x2.max(x1), by + bh];
        b.back = [left, by, right, by + bh];
        if let Some(color) = b.color
            && !b.in_card
            && !bands.iter().any(|(r, _)| r[1] == by)
        {
            bands.push(([0, by, w, by + bh], color));
        }
    }

    let rail_rect = if rail_w > 0 { [0, app_top, rail_w, h] } else { [0; 4] };
    let first = row_h.first().copied().unwrap_or(h0);
    let t = cfg.toggle;
    let centred = |x: i32, top: i32, height: i32| {
        let y = top + (height - t).max(0) / 2;
        [x, y, x + t, y + t]
    };
    let toggle_rect = match toggle {
        Toggle::None => [0; 4],
        // where it is in the narrow rail, over the icons; beside window buttons
        // on that side (A4), or under their row in a rail with no room for both
        Toggle::Rail => {
            let x = (cfg.rail_w[0].min(rail_w) - t) / 2;
            let clear = if chrome.is_empty() && caption.0 > 0 { x.max(caption.0 + 4) } else { x };
            if clear + t <= rail_w { centred(clear, app_top, first) } else { centred(x, app_top + first, t) }
        }
        Toggle::Slot => centred(rail_w - 8 - t, app_top, first),
        Toggle::Bar => bars.iter().find(|b| b.toggle).map_or([0; 4], |b| centred(b.rect[0] + b.pad[0] / 2, b.rect[1], b.rect[3] - b.rect[1])),
    };

    Layout { width: w, height: h, compact, rail, rail_rect, toggle, toggle_rect, chrome, menu_rect, row_h, app_top, h0, caption, panes, bars, bands }
}
