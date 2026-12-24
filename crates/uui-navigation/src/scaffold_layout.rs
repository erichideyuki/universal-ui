// SPDX-License-Identifier: MPL-2.0

//! The scaffold of `docs/scaffold.md` as a pure function: from the declaration
//! (panes, appbars, rail, title bar, menus) and the size of the window it gives
//! the rectangle of everything. It draws nothing. Every space is measured in
//! `scaffold-spacing` (S).
//!
//! What the app declares is in logical pixels, and is converted here once; the
//! measures of the theme, the window and the result are in display pixels.
//!
//! Port of our own engines `poc/scaffold/scaffold.js` and
//! `poc/janela/src/layout.rs`. The rules cited (P3, C2, A10...) are the
//! document's; where it does not decide, the guess is marked with the open
//! question (Q...).

use alloc::vec;
use alloc::vec::Vec;

use uui_core::{CaptionShape, ColorRole, Rect, Rgb, Scale, Side, between, mid, part_of, shape};

use crate::{CaptionButtons, caption_buttons, caption_room};

/// Smallest height of the first row of a unified title bar (T2), in logical
/// pixels.
pub const UNIFIED_MIN: i32 = 56;

/// How the window title bar shares the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleBar {
    /// Unified, except when the window buttons would be over a card; then the
    /// frame has a title bar of its own (T3).
    #[default]
    Auto,
    /// The panes go up to the top of the window and the title disappears.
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

/// Where the toggle is in the open side bar of a theme that has its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleAt {
    /// At the end of its strip (R2).
    #[default]
    End,
    /// At its start, after the window buttons.
    Start,
}

/// Background of a pane (P1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bg {
    /// The window shows through.
    #[default]
    Transparent,
    /// A card around the pane and its appbars (C1).
    Card,
    /// A colour.
    Color(Rgb),
    /// A colour of the theme in use. [`layout`] knows no theme: the scaffold
    /// gives it the colour.
    Role(ColorRole),
}

/// Width of a pane (P10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneWidth {
    /// Share of what the panes with a width leave, like the `fr` of a CSS grid.
    Fr(i32),
    /// Logical pixels.
    Px(i32),
}

/// A pane. Its measures are in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaneDecl {
    /// Background.
    pub background: Bg,
    /// Width. The last pane also takes what the others leave.
    pub width: PaneWidth,
    /// Smallest width; 0 is no limit.
    pub min: i32,
    /// Largest width; 0 is no limit.
    pub max: i32,
    /// The body has no padding (P8).
    pub flush: bool,
    /// A line separates it from the pane or the rail before it (P9).
    pub divider: bool,
    /// Out of the screen, with its appbars (P11).
    pub hidden: bool,
}

impl Default for PaneDecl {
    fn default() -> PaneDecl {
        PaneDecl::new()
    }
}

impl PaneDecl {
    /// A transparent pane of one share.
    pub const fn new() -> PaneDecl {
        PaneDecl { background: Bg::Transparent, width: PaneWidth::Fr(1), min: 0, max: 0, flush: false, divider: false, hidden: false }
    }

    /// A pane in a card.
    pub const fn card() -> PaneDecl {
        PaneDecl::new().background(Bg::Card)
    }

    /// A pane over the background of contents of the theme.
    pub const fn view() -> PaneDecl {
        PaneDecl::new().background(Bg::Role(ColorRole::View))
    }

    /// Sets the background.
    pub const fn background(self, background: Bg) -> PaneDecl {
        PaneDecl { background, ..self }
    }

    /// Sets the share of the width.
    pub const fn fr(self, fr: i32) -> PaneDecl {
        PaneDecl { width: PaneWidth::Fr(fr), ..self }
    }

    /// Sets the width in logical pixels.
    pub const fn width(self, px: i32) -> PaneDecl {
        PaneDecl { width: PaneWidth::Px(px), ..self }
    }

    /// Smallest and largest width; 0 is no limit.
    pub const fn limits(self, min: i32, max: i32) -> PaneDecl {
        PaneDecl { min, max, ..self }
    }

    /// The body goes to the edges of the pane, without padding (P8).
    pub const fn flush(self) -> PaneDecl {
        PaneDecl { flush: true, ..self }
    }

    /// A line on its start edge, up to the top (P9). Beside a card there is a
    /// gap already, and no line.
    pub const fn divider(self) -> PaneDecl {
        PaneDecl { divider: true, ..self }
    }

    /// Starts out of the screen; see [`crate::Scaffold::set_pane_visible`].
    pub const fn hidden(self) -> PaneDecl {
        PaneDecl { hidden: true, ..self }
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
    /// Height in logical pixels; 0 is the appbar height of the theme.
    pub height: i32,
    /// Background colour (A10); transparent without.
    pub color: Option<Rgb>,
    /// A line along its bottom.
    pub line: bool,
    /// Over the cards, and not inside one (C1).
    pub above: bool,
}

impl BarDecl {
    /// An appbar in the next free place.
    pub const fn new() -> BarDecl {
        BarDecl { colspan: 0, colskip: None, rowskip: None, height: 0, color: None, line: false, above: false }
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

    /// Own height, in logical pixels. In a card only this bar has it (A12); in
    /// the first row it is in line with window buttons that are centred in a row
    /// of `height + 2 * spacing`, which is never less than 56.
    pub const fn height(mut self, h: i32) -> BarDecl {
        self.height = h;
        self
    }

    /// Over the cards: out of the card of its pane, on the window, with the
    /// cards starting below it. It may take several columns of cards.
    pub const fn above(mut self) -> BarDecl {
        self.above = true;
        self
    }

    /// Background colour.
    pub const fn color(mut self, color: Rgb) -> BarDecl {
        self.color = Some(color);
        self
    }

    /// A line along the bottom of the bar, as wide as its columns.
    pub const fn line(mut self) -> BarDecl {
        self.line = true;
        self
    }
}

/// The declaration, in logical pixels, and the measures that depend on the
/// theme, in display pixels.
#[derive(Clone, Copy, Debug)]
pub struct Config<'a> {
    /// Display pixels per logical pixel.
    pub scale: Scale,
    /// Title bar.
    pub titlebar: TitleBar,
    /// A menu bar in the window.
    pub menus: bool,
    /// Rail.
    pub rail: RailMode,
    /// Colour of the rail (P7): transparent is the window's, and `None` is a
    /// side bar the theme draws with a surface of its own.
    pub rail_bg: Option<Bg>,
    /// The theme draws the rail as a side bar of its own (R2).
    pub own_side_bar: bool,
    /// `scaffold-spacing`.
    pub spacing: i32,
    /// Thickness of the border of a card, which a flush body leaves uncovered.
    pub card_edge: i32,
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
    /// Its place in the open side bar of a theme that has its own.
    pub toggle_at: ToggleAt,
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
    /// There is a button to go back from it to the first one (C10).
    pub back: bool,
    /// Below this width, in logical pixels, the window is small: one pane at a
    /// time (C5).
    pub compact_below: i32,
}

impl Config<'_> {
    /// A starting point with no panes or bars declared.
    pub const BASE: Config<'static> = Config {
        scale: Scale::ONE,
        titlebar: TitleBar::Unified,
        menus: false,
        rail: RailMode::None,
        rail_bg: Some(Bg::Transparent),
        own_side_bar: false,
        spacing: 16,
        card_edge: 1,
        bar_h: 48,
        title_h: 32,
        menu_h: 30,
        rail_w: [80, 220],
        toggle: 40,
        toggle_at: ToggleAt::End,
        caption: CaptionShape::BASE,
        buttons: CaptionButtons { minimize: true, maximize: true, maximized: false },
        panes: &[],
        bars: &[],
        active: 0,
        back: false,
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

/// Where the rail toggle is (R1, R2), or what is in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    /// No rail.
    None,
    /// In the open rail.
    Rail,
    /// In the side bar's strip of the first appbar row (R2).
    Slot,
    /// At the start of the first appbar, the rail being closed.
    Bar,
    /// The button to go back is there: a small window shows a pane that is not
    /// the first one (C10).
    Back,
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
    /// First column, among the panes shown.
    pub col: usize,
    /// Columns, among those shown.
    pub span: usize,
    /// Where the content goes, clear of the window buttons (A4).
    pub rect: Rect,
    /// Padding on the left and on the right (A11).
    pub pad: [i32; 2],
    /// The background: the whole column, also under the window buttons.
    pub back: Rect,
    /// Inside a card.
    pub in_card: bool,
    /// Space its contents keep above and below (A13).
    pub margin: i32,
    /// Has the rail toggle, or the button to go back, at its start.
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
    /// The strip of the open rail: what the window buttons and the toggle leave
    /// of its first row, or empty (R4).
    pub rail_bar: Rect,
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
    /// Lines between panes and under appbars.
    pub lines: Vec<Rect>,
}

impl Layout {
    /// This screen `share` of the way from `closed`, the same without its rail: every pane and
    /// appbar between its two places. What is painted is that of this one. The appbar that takes the
    /// toggle makes room for it on the way, `gap` past it.
    /// `None` when they do not have the same things.
    pub fn opening(&self, closed: &Layout, share: i32, gap: i32) -> Option<Layout> {
        let same = self.panes.len() == closed.panes.len()
            && self.panes.iter().zip(&closed.panes).all(|(a, b)| a.index == b.index && a.kind == b.kind)
            && self.compact == closed.compact
            && !shape::is_empty(self.rail_rect);
        if !same {
            return None;
        }
        let way = |a: Rect, b: Rect| -> Rect { core::array::from_fn(|i| between(a[i], b[i], share)) };
        let mut l = self.clone();
        for (p, q) in l.panes.iter_mut().zip(&closed.panes) {
            (p.rect, p.content) = (way(q.rect, p.rect), way(q.content, p.content));
        }
        for bar in &mut l.bars {
            let Some(q) = closed.bars.iter().find(|q| q.decl == bar.decl) else { continue };
            let start = if q.toggle && !bar.toggle { closed.toggle_rect[2] + gap - q.rect[0] } else { q.pad[0] };
            let pads = [start, q.pad[1]];
            (bar.rect, bar.back) = (way(q.rect, bar.rect), way(q.back, bar.back));
            bar.pad = core::array::from_fn(|i| between(pads[i], bar.pad[i], share));
        }
        if l.lines.len() == closed.lines.len() {
            l.lines.iter_mut().zip(&closed.lines).for_each(|(a, b)| *a = way(*b, *a));
        }
        if !shape::is_empty(l.menu_rect) && !shape::is_empty(closed.menu_rect) {
            l.menu_rect = way(closed.menu_rect, l.menu_rect);
        }
        if !shape::is_empty(l.toggle_rect) && !shape::is_empty(closed.toggle_rect) {
            l.toggle_rect = way(closed.toggle_rect, l.toggle_rect);
        }
        // the rail comes from the side, whole
        let by = part_of(l.rail_rect[2] - l.rail_rect[0], share) - (l.rail_rect[2] - l.rail_rect[0]);
        for r in [&mut l.rail_rect, &mut l.rail_bar] {
            if !shape::is_empty(*r) {
                (r[0], r[2]) = (r[0] + by, r[2] + by);
            }
        }
        Some(l)
    }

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
    // a bar in a card does not cross it
    let span = |above: bool, c: usize, want: usize| if !above && (c..n.min(c + want)).any(&is_card) { 1 } else { want.min(n - c) };
    let fits = |taken: &Vec<(usize, usize)>, r: usize, c: usize, s: usize| c + s <= n && (c..c + s).all(|j| !taken.contains(&(r, j)));
    let mut out = Vec::with_capacity(bars.len());
    let mut next = (0, 0);
    for b in bars {
        let want = b.colspan.max(1);
        let span_at = |c, want| span(b.above, c, want);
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

/// Widths of the panes in `free` (P10): those with a width of their own first,
/// the shares after, all inside their limits. In no room, the ones with a width
/// give up to their smallest, the last one first; then everything shrinks alike.
fn widths(panes: &[PaneDecl], free: i32, s: Scale) -> Vec<i32> {
    let limit = |p: &PaneDecl, w: i32| {
        let w = if p.max > 0 { w.min(s.px(p.max)) } else { w };
        w.max(s.px(p.min))
    };
    let mut out: Vec<Option<i32>> = panes
        .iter()
        .map(|p| match p.width {
            PaneWidth::Px(w) => Some(limit(p, s.px(w))),
            PaneWidth::Fr(_) => None,
        })
        .collect();
    let share = |p: &PaneDecl| if let PaneWidth::Fr(n) = p.width { i64::from(n.max(1)) } else { 0 };
    // each round fixes at least one: those on the side of the limits that
    // counts the most, as a CSS flex container does
    while out.iter().any(Option::is_none) {
        let rest = i64::from((free - out.iter().flatten().sum::<i32>()).max(0));
        let open: Vec<usize> = (0..panes.len()).filter(|i| out[*i].is_none()).collect();
        let total: i64 = open.iter().map(|i| share(&panes[*i])).sum();
        let tried: Vec<(usize, i32, i32)> = open
            .iter()
            .map(|&i| {
                let w = ((2 * rest * share(&panes[i]) + total) / (2 * total)) as i32;
                (i, w, limit(&panes[i], w))
            })
            .collect();
        let off: i32 = tried.iter().map(|(_, w, l)| l - w).sum();
        for (i, w, l) in tried {
            if off == 0 || (off > 0 && l > w) || (off < 0 && l < w) {
                out[i] = Some(l);
            }
        }
    }
    let mut out: Vec<i32> = out.into_iter().flatten().collect();
    let mut over = out.iter().sum::<i32>() - free;
    for (w, p) in out.iter_mut().zip(panes).rev() {
        if over > 0 && matches!(p.width, PaneWidth::Px(_)) {
            let less = (*w - s.px(p.min)).clamp(0, over);
            *w -= less;
            over -= less;
        }
    }
    if over > 0 {
        let sum = i64::from(free + over);
        out.iter_mut().for_each(|w| *w = (i64::from(*w) * i64::from(free) / sum) as i32);
    }
    out
}

/// Whether the window buttons can be over the first row of this scaffold: no
/// card is under them there (T3). It is about what is declared, and not about
/// the width or what is hidden now, so that a window does not change its title
/// bar while it is used.
pub fn joins(cfg: &Config<'_>) -> bool {
    // T4
    if !cfg.caption.joins {
        return false;
    }
    // the menus, or a bar over the cards, have that row for themselves
    if cfg.menus || cfg.bars.iter().any(|b| b.above) {
        return true;
    }
    let under = match cfg.caption.side {
        Side::Left if matches!(cfg.rail, RailMode::Normal | RailMode::Expanded) => None,
        Side::Left => cfg.panes.first(),
        Side::Right => cfg.panes.last(),
    };
    under.is_none_or(|p| p.background != Bg::Card)
}

/// Lays the scaffold out in a window of `w` by `h` display pixels.
pub fn layout(cfg: &Config<'_>, w: i32, h: i32) -> Layout {
    let titlebar = match cfg.titlebar {
        TitleBar::Auto if joins(cfg) => TitleBar::Unified,
        TitleBar::Auto => TitleBar::Outside,
        bar => bar,
    };
    let (s, def, unified) = (cfg.spacing, cfg.bar_h, titlebar == TitleBar::Unified);
    let (scale, stroke) = (cfg.scale, cfg.scale.stroke(1));
    let total = cfg.panes.len().max(1); // P4
    let decl = |i: usize| cfg.panes.get(i).copied().unwrap_or_default();
    let compact = w < scale.px(cfg.compact_below);
    // P11, and P4 when every pane is hidden
    let mut vis: Vec<usize> = (0..total).filter(|i| !decl(*i).hidden).collect();
    if vis.is_empty() {
        vis.push(0);
    }
    let first_pane = vis[0];
    if compact {
        let active = cfg.active.min(total - 1);
        vis = vec![if vis.contains(&active) { active } else { vis[0] }];
    }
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

    let new_bar = |decl: Option<usize>, row, col, span, color| Bar { decl, row, col, span, rect: [0; 4], pad: [s, s], back: [0; 4], in_card: false, margin: 0, toggle: false, color };
    // the grid is the same in every width: a small window only leaves panes out
    let mut bars: Vec<Bar> = place(cfg.bars, total, |i| bg_of(i) == Bg::Card).into_iter().enumerate().map(|(i, (row, col, span))| new_bar(Some(i), row, col, span, cfg.bars[i].color)).collect();
    if compact || vis.len() < total {
        // the bars of the panes out of the screen go with them (a guess in a
        // small window, Q13), and the columns are those shown from here on
        let filled: Vec<usize> = bars.iter().map(|b| b.row).collect();
        bars.retain_mut(|b| {
            let mut shown = (0..vis.len()).filter(|k| (b.col..b.col + b.span).contains(&vis[*k]));
            let Some(first) = shown.next() else { return false };
            (b.col, b.span) = (first, 1 + shown.count());
            true
        });
        // a row that lost all its bars goes too; one declared empty stays,
        // except in a small window
        let last = filled.iter().max().copied().unwrap_or(0);
        let rows: Vec<usize> = (0..=last).filter(|r| bars.iter().any(|b| b.row == *r) || (!compact && !filled.contains(r))).collect();
        for b in &mut bars {
            b.row = rows.iter().position(|r| *r == b.row).unwrap_or(0);
        }
    }

    // R1, R2
    let toggle = match rail {
        _ if compact && cfg.back && vis[0] != first_pane => Toggle::Back,
        RailMode::None => Toggle::None,
        RailMode::Modal => Toggle::Bar,
        _ if cfg.own_side_bar => Toggle::Slot,
        _ => Toggle::Rail,
    };
    let in_bar = matches!(toggle, Toggle::Bar | Toggle::Back);
    if in_bar && !bars.iter().any(|b| b.row == 0 && b.col == 0) {
        bars.push(new_bar(None, 0, 0, 1, None));
    }
    for b in &mut bars {
        b.toggle = in_bar && b.row == 0 && b.col == 0;
        b.in_card = is_card(vis[b.col]) && !b.decl.is_some_and(|i| cfg.bars[i].above);
        b.margin = if b.in_card { s / 2 } else { 0 };
    }

    let mut chrome: Vec<(Chrome, i32, i32)> = Vec::new();
    match titlebar {
        TitleBar::Separate => chrome.push((Chrome::Title, 0, cfg.title_h)),
        TitleBar::Reserved => chrome.push((Chrome::Reserved, 0, cfg.title_h)),
        TitleBar::Auto | TitleBar::Unified | TitleBar::Outside => {}
    }
    let first_min = scale.px(UNIFIED_MIN);
    if cfg.menus {
        // the unified row does not change with the menus in it (T2)
        chrome.push((Chrome::Menu, 0, if unified { first_min.max(def) } else { cfg.menu_h }));
    }

    let mut rows = bars.iter().map(|b| b.row + 1).max().unwrap_or(0);
    if toggle == Toggle::Slot || (unified && chrome.is_empty()) {
        // the window buttons have their row also with no bar in the screen
        rows = rows.max(1);
    }
    let own_height = |b: &Bar| b.decl.map_or(0, |i| scale.px(cfg.bars[i].height));
    let mut row_h = vec![0; rows];
    // A12: a bar in a card with a height of its own is out of the shared row
    for b in bars.iter().filter(|b| !b.in_card || own_height(b) == 0) {
        let own = own_height(b);
        row_h[b.row] = row_h[b.row].max(if own > 0 { own } else { def });
    }
    for (i, rh) in row_h.iter_mut().enumerate() {
        if *rh == 0 {
            *rh = if i == 0 && chrome.is_empty() && toggle != Toggle::Slot { cfg.title_h } else { def };
        }
    }
    if unified && chrome.is_empty() && rows > 0 {
        // T2; A12: with S above and below a bar of a card, so that the window
        // buttons and the toggle have its centre; the frame has one height for
        // every width, so a small window keeps it
        let cards = bars.iter().filter(|b| bg_of(vis[b.col]) == Bg::Card && b.row == 0 && !b.decl.is_some_and(|i| cfg.bars[i].above)).map(own_height).max().unwrap_or(0);
        row_h[0] = row_h[0].max(first_min).max(if cards > 0 { cards + 2 * s } else { 0 });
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
        (None, None) if unified => first_min,
        (None, None) => cfg.title_h,
    };
    // the buttons are on the scaffold only in a unified bar
    let caption = if unified { caption_room(&cfg.caption, w, h0, cfg.buttons) } else { (0, 0) };
    // where they end, when they are in the first appbar row
    let in_first_row = if unified && chrome.is_empty() { caption_buttons(&cfg.caption, [0, 0, w, h], h0, true, cfg.buttons) } else { Vec::new() };
    let caption_end = in_first_row.iter().map(|b| b.2[3]).max().unwrap_or(0);
    // C9: buttons at the start of the window go inside the bar of the first
    // card when nothing else is under them; this is the corner a card needs to
    // have them whole
    let corner = match cfg.caption.side {
        Side::Left => in_first_row.iter().map(|b| b.2).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), 0, 0]).map(|r| (r[0], r[1])),
        Side::Right => None,
    };
    let least = |space: i32, start: i32| if space > start { (start - scale.px(4)).max(0) } else { space };
    let menu_rect = chrome.iter().find(|c| c.0 == Chrome::Menu).map_or([0; 4], |&(_, top, height)| {
        let first = unified && top == 0;
        let (left, right) = if first { caption } else { (0, 0) };
        let mh = cfg.menu_h.min(height);
        let my = mid(top, top + height, mh);
        [left, my, w - right, my + mh]
    });

    // columns (P3, P6, P9, C2, C3): no gap; S beside a card; a line where one
    // is declared; -S between equal backgrounds without a card, when both have
    // the padding that would add up
    let n = vis.len();
    let gaps: Vec<i32> = vis
        .windows(2)
        .map(|k| {
            let (a, b) = (decl(k[0]), decl(k[1]));
            if is_card(k[0]) || is_card(k[1]) {
                s
            } else if b.divider {
                stroke
            } else if a.background == b.background && !a.flush && !b.flush {
                -s
            } else {
                0
            }
        })
        .collect();
    let first = decl(vis[0]);
    let inset_l = match (is_card(vis[0]), rail_w > 0) {
        (true, false) => corner.map_or(s, |c| least(s, c.0)),
        (false, true) if first.divider => stroke,
        // P7: the first pane of the rail's colour goes S under it
        (false, true) if cfg.rail_bg == Some(first.background) && !first.flush => -s,
        _ => 0,
    };
    let inset_r = if is_card(vis[n - 1]) { s } else { 0 };
    let free = (w - rail_w - inset_l - inset_r - gaps.iter().sum::<i32>()).max(0);
    let shown: Vec<PaneDecl> = vis.iter().map(|i| decl(*i)).collect();
    let mut x = rail_w + inset_l;
    let mut cols: Vec<(i32, i32)> = Vec::with_capacity(n);
    for (k, cw) in widths(&shown, free, scale).into_iter().enumerate() {
        cols.push((x, x + cw));
        x += cw + gaps.get(k).copied().unwrap_or(0);
    }
    cols[n - 1].1 = w - inset_r;

    let above = |r: usize| row_h[..r].iter().sum::<i32>();
    // C6; the cards sit S below the top of the pane area (Q24), or ½ S below the
    // bars over them, which have their own space
    let over = bars.iter().filter(|b| !b.in_card && (b.col..b.col + b.span).any(|k| is_card(vis[k]))).map(|b| b.row + 1).max().unwrap_or(0);
    let mut card_top = app_top + if over > 0 { above(over) + s / 2 } else { s };
    if let Some(c) = corner.filter(|_| over == 0) {
        // in every state of the rail, so that closing it moves no card
        card_top = least(card_top, c.1);
    }
    // C9: a card is never half under the window buttons. It goes down only
    // when it has no bar to take them, or they are not at the start
    let takes = |k: usize| k == 0 && corner.is_some() && bars.iter().any(|b| {
        let own = own_height(b);
        b.in_card && b.col == 0 && b.row == 0 && card_top + if own > 0 { own } else { row_h[0] } >= caption_end
    });
    let meets = |k: usize| is_card(vis[k]) && !takes(k) && (cols[k].0 < caption.0 || cols[k].1 > w - caption.1);
    if (0..n).any(meets) {
        card_top = card_top.max(caption_end + s / 2);
    }
    // A12: heights of the rows of the card of column `k`
    let card_row = |k: usize, r: usize| bars.iter().find(|b| b.in_card && b.col == k && b.row == r).map(own_height).filter(|own| *own > 0).unwrap_or(row_h[r]);
    // rows before the last bar over the cards count only where the card has a bar
    let has_row = |k: usize, r: usize| bars.iter().any(|b| b.in_card && b.col == k && b.row == r);
    let card_above = |k: usize, r: usize| (0..r).filter(|r| *r >= over || has_row(k, *r)).map(|r| card_row(k, r)).sum::<i32>();
    let rows_in = |k: usize| bars.iter().filter(|b| b.in_card && b.col == k).map(|b| b.row + 1).max().unwrap_or(0);
    // P3: a pane under an appbar of outside a card gets S on top
    let bar_over = |k: usize| bars.iter().any(|b| b.col <= k && k < b.col + b.span);

    let panes: Vec<Pane> = vis
        .iter()
        .enumerate()
        .map(|(k, &index)| {
            let ((x0, x1), bg) = (cols[k], bg_of(index));
            let pad = if decl(index).flush { 0 } else { s }; // P8
            if is_card(index) {
                let pad = pad.max(cfg.card_edge);
                let ct = card_top + card_above(k, rows_in(k)) + if rows_in(k) > 0 && decl(index).flush { 0 } else { pad };
                return Pane { index, kind: Kind::Card, bg, rect: [x0, card_top, x1, h - s], content: [x0 + pad, ct, x1 - pad, h - s - pad] };
            }
            let ct = app_top + sum_h + if bg == Bg::Card || bar_over(k) { pad } else { 0 };
            let kind = match bg {
                Bg::Card => Kind::Plain,
                Bg::Transparent => Kind::Transparent,
                Bg::Color(_) | Bg::Role(_) => Kind::Fill,
            };
            // P5: the colour goes up behind the appbars
            Pane { index, kind, bg, rect: [x0, app_top, x1, h], content: [x0 + pad, ct, x1 - pad, h - pad] }
        })
        .collect();

    // P9: up to the top, over the appbars
    let mut lines: Vec<Rect> = (0..n)
        .filter(|&k| shown[k].divider && !is_card(vis[k]) && if k == 0 { rail_w > 0 } else { !is_card(vis[k - 1]) })
        .map(|k| [cols[k].0 - stroke, app_top, cols[k].0, h])
        .collect();

    let mut bands: Vec<(Rect, Rgb)> = Vec::new();
    let places: Vec<(i32, i32)> = bars
        .iter()
        .map(|b| if b.in_card { (card_top + card_above(b.col, b.row), card_row(b.col, b.row)) } else { (app_top + above(b.row), row_h[b.row]) })
        .collect();
    for (b, (by, bh)) in bars.iter_mut().zip(places) {
        let (left, right) = (panes[b.col].rect[0], panes[b.col + b.span - 1].rect[2]);
        let (mut x1, mut x2) = (left, right);
        // A4: the window buttons push the content, not the background
        if by < caption_end {
            let clear = caption.0 + scale.px(4);
            if caption.0 > 0 && x1 < clear {
                x1 = clear;
                b.pad[0] = scale.px(8);
            }
            if caption.1 > 0 && x2 > w - caption.1 {
                x2 = w - caption.1;
                b.pad[1] = scale.px(8);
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
        if b.decl.is_some_and(|i| cfg.bars[i].line) {
            lines.push([left, by + bh - stroke, right, by + bh]);
        }
    }

    let rail_rect = if rail_w > 0 { [0, app_top, rail_w, h] } else { [0; 4] };
    // the unified row has the S above and below the bars of the cards; in the
    // others the row of the rail gets it here, for the toggle to be in line
    let beside = bars.iter().filter(|b| b.in_card && b.row == 0 && over == 0 && !unified).map(|b| b.rect[1] + b.rect[3] - 2 * app_top).max();
    let first_row = row_h.first().copied().unwrap_or(h0).max(beside.unwrap_or(0));
    let t = cfg.toggle;
    let centred = |x: i32, top: i32, height: i32| {
        let y = mid(top, top + height, t);
        [x, y, x + t, y + t]
    };
    // the start of the rail's first row, after the window buttons on that side
    let lights = chrome.is_empty() && caption.0 > 0;
    let clear = |x: i32| if lights { x.max(caption.0 + scale.px(4)) } else { x };
    let edge = scale.px(8);
    let toggle_rect = match toggle {
        Toggle::None => [0; 4],
        // where it is in the narrow rail, over the icons; beside window buttons
        // on that side (A4), or under their row in a rail with no room for both
        Toggle::Rail => {
            let x = mid(0, cfg.rail_w[0].min(rail_w), t);
            if clear(x) + t <= rail_w { centred(clear(x), app_top, first_row) } else { centred(x, app_top + first_row, t) }
        }
        Toggle::Slot if cfg.toggle_at == ToggleAt::Start => centred(clear(edge), app_top, first_row),
        Toggle::Slot => centred(rail_w - edge - t, app_top, first_row),
        Toggle::Bar | Toggle::Back => bars.iter().find(|b| b.toggle).map_or([0; 4], |b| {
            let (x, room) = (b.rect[0] + b.pad[0] / 2, b.rect[3] - b.rect[1]);
            let t = t.min(room - 2 * b.margin).max(0);
            let y = mid(b.rect[1], b.rect[3], t);
            [x, y, x + t, y + t]
        }),
    };
    // R4: what is left of that row
    let rail_bar = if rail == RailMode::Expanded {
        let at_end = toggle == Toggle::Slot && cfg.toggle_at == ToggleAt::End;
        let (from, to) = match () {
            () if at_end => (clear(s), toggle_rect[0] - edge),
            () if toggle_rect[1] >= app_top + first_row => (clear(s), rail_w - edge),
            () => (toggle_rect[2] + edge, rail_w - edge),
        };
        if from < to { [from, app_top, to, app_top + first_row] } else { [0; 4] }
    } else {
        [0; 4]
    };

    Layout { width: w, height: h, compact, rail, rail_rect, toggle, toggle_rect, rail_bar, chrome, menu_rect, row_h, app_top, h0, caption, panes, bars, bands, lines }
}
