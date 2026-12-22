// SPDX-License-Identifier: MPL-2.0

//! The scaffold as a component: it places the app's widgets in the rectangles
//! of [`crate::scaffold_layout`] and paints the backgrounds.

use alloc::vec::Vec;

use uui_controls::{Icon, IconButton};
use uui_core::shape::is_empty;
use uui_core::*;

use crate::scaffold_layout::{Config, Kind, Layout, Toggle, layout};
use crate::{BarDecl, Bg, CaptionButtons, PaneDecl, RailMode, SideBar, TitleBar};

/// The part of an appbar (A6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarPart {
    /// From the start.
    Start,
    /// Takes the width that is left (A8).
    Center,
    /// Up to the end.
    End,
}

/// What a child of the scaffold is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Pane(usize),
    Bar(usize, BarPart),
    Rail,
    Toggle,
    Menu,
}

/// Panes, appbars, rail and menu bar. It emits nothing: the rail toggle is a
/// button that emits `Command(Scaffold::TOGGLE)`; answer it with
/// [`Scaffold::toggle_rail`].
#[derive(Clone, Debug, Default)]
pub struct Scaffold {
    panes: Vec<PaneDecl>,
    bars: Vec<BarDecl>,
    titlebar: TitleBar,
    menus: bool,
    rail: RailMode,
    collapsed: bool,
    active: usize,
    card: CardKind,
    buttons: CaptionButtons,
    slots: Vec<(NodeId, Slot)>,
}

impl Scaffold {
    /// Command of the rail toggle.
    pub const TOGGLE: u32 = 0xFFFF_F010;

    /// A scaffold with a unified title bar and nothing declared.
    pub fn new() -> Scaffold {
        Scaffold::default()
    }

    /// Declares a pane.
    pub fn pane(mut self, pane: PaneDecl) -> Scaffold {
        self.panes.push(pane);
        self
    }

    /// Declares an appbar; its number is the order of declaration.
    pub fn appbar(mut self, bar: BarDecl) -> Scaffold {
        self.bars.push(bar);
        self
    }

    /// The title bar. Inside a [`crate::WindowFrame`] use `Unified` with a
    /// unified frame and `Outside` otherwise.
    pub fn title_bar(mut self, bar: TitleBar) -> Scaffold {
        self.titlebar = bar;
        self
    }

    /// The rail.
    pub fn rail(mut self, rail: RailMode) -> Scaffold {
        self.rail = rail;
        self
    }

    /// Which window buttons a unified bar keeps clear of; all of them by
    /// default.
    pub fn caption_buttons(mut self, offer: CaptionButtons) -> Scaffold {
        self.buttons = offer;
        self
    }

    /// Look of the pane cards.
    pub fn card_kind(mut self, kind: CardKind) -> Scaffold {
        self.card = kind;
        self
    }

    /// The pane a small window shows.
    pub fn set_active(&mut self, pane: usize) {
        self.active = pane;
    }

    /// The rail was closed with the toggle.
    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    fn attach(ui: &mut Ui, scaffold: NodeId, slot: Slot, widget: impl Widget) -> NodeId {
        let id = ui.add(scaffold, widget);
        if let Some(s) = ui.get_mut::<Scaffold>(scaffold) {
            s.slots.push((id, slot));
            s.menus |= slot == Slot::Menu;
        }
        id
    }

    /// Adds content to the body of a pane.
    pub fn set_pane(ui: &mut Ui, scaffold: NodeId, pane: usize, widget: impl Widget) -> NodeId {
        Scaffold::attach(ui, scaffold, Slot::Pane(pane), widget)
    }

    /// Adds content to a part of an appbar.
    pub fn set_bar(ui: &mut Ui, scaffold: NodeId, bar: usize, part: BarPart, widget: impl Widget) -> NodeId {
        Scaffold::attach(ui, scaffold, Slot::Bar(bar, part), widget)
    }

    /// Puts the menu bar in the window.
    pub fn set_menu_bar(ui: &mut Ui, scaffold: NodeId, widget: impl Widget) -> NodeId {
        Scaffold::attach(ui, scaffold, Slot::Menu, widget)
    }

    /// Puts the side bar in the rail, with its toggle.
    pub fn set_rail(ui: &mut Ui, scaffold: NodeId, side: SideBar) -> NodeId {
        let id = Scaffold::attach(ui, scaffold, Slot::Rail, side);
        if let Some(s) = ui.get_mut::<SideBar>(id) {
            s.set_bare(); // the scaffold paints it, up behind the appbar row
        }
        let toggle = IconButton::new(Icon::Menu, "Toggle navigation").command(Scaffold::TOGGLE);
        Scaffold::attach(ui, scaffold, Slot::Toggle, toggle);
        id
    }

    /// Closes or reopens the rail. True when this window has no room for it,
    /// so that the app should open it in a drawer (`uui_overlays::Drawer`).
    pub fn toggle_rail(ui: &mut Ui, scaffold: NodeId) -> bool {
        ui.layout();
        let r = ui.rect(scaffold);
        let Some(s) = ui.get::<Scaffold>(scaffold) else { return false };
        if s.rail == RailMode::Modal || r[2] - r[0] < Config::BASE.compact_below {
            return true;
        }
        if let Some(s) = ui.get_mut::<Scaffold>(scaffold) {
            s.collapsed = !s.collapsed;
        }
        false
    }

    /// The screen this scaffold gives in a window of `w` by `h` with these
    /// themes.
    pub fn layout_in(&self, env: &Env, w: i32, h: i32) -> Layout {
        let style = &env.style;
        let side = style.color(ColorRole::SideBar);
        let cfg = Config {
            titlebar: self.titlebar,
            menus: self.menus,
            rail: if self.collapsed { RailMode::Modal } else { self.rail },
            // P7 is about the colours, whoever draws the rail
            rail_bg: if side == style.color(ColorRole::Window) { Bg::Transparent } else { Bg::Color(side) },
            own_side_bar: style.own_side_bar(),
            spacing: style.size(Size::Spacing),
            bar_h: style.size(Size::ToolBar),
            title_h: env.frame.caption().height,
            menu_h: style.size(Size::MenuBar),
            rail_w: [style.size(Size::Rail), style.size(Size::SideBar)],
            toggle: style.size(Size::IconButton),
            caption: env.frame.caption(),
            buttons: self.buttons,
            panes: &self.panes,
            bars: &self.bars,
            active: self.active,
            compact_below: Config::BASE.compact_below,
        };
        layout(&cfg, w, h)
    }

    /// The layout in a rectangle, in window coordinates.
    fn placed(&self, env: &Env, r: Rect) -> Layout {
        let mut l = self.layout_in(env, r[2] - r[0], r[3] - r[1]);
        let mv = |q: &mut Rect| {
            if !is_empty(*q) {
                *q = [q[0] + r[0], q[1] + r[1], q[2] + r[0], q[3] + r[1]];
            }
        };
        mv(&mut l.rail_rect);
        mv(&mut l.toggle_rect);
        mv(&mut l.menu_rect);
        l.panes.iter_mut().for_each(|p| {
            mv(&mut p.rect);
            mv(&mut p.content);
        });
        l.bars.iter_mut().for_each(|b| {
            mv(&mut b.rect);
            mv(&mut b.back);
        });
        l.bands.iter_mut().for_each(|b| mv(&mut b.0));
        l.app_top += r[1];
        l
    }

    fn arrange_bar(cx: &mut Arrange<'_>, inner: Rect, parts: &[(NodeId, BarPart)]) {
        let gap = cx.size(Size::Gap);
        let height = inner[3] - inner[1];
        let (mut from, mut to) = (inner[0], inner[2]);
        let put = |cx: &mut Arrange<'_>, id, x0: i32, x1: i32, h: i32| {
            let h = h.min(height);
            let y = inner[1] + (height - h) / 2;
            cx.place(id, [x0, y, x1.max(x0), y + h]);
        };
        for &(id, _) in parts.iter().filter(|p| p.1 == BarPart::Start) {
            let (w, h) = cx.child(id, ((to - from).max(0), height));
            put(cx, id, from, (from + w).min(to), h);
            from += w + gap;
        }
        // the last one declared sits at the end
        for &(id, _) in parts.iter().rev().filter(|p| p.1 == BarPart::End) {
            let (w, h) = cx.child(id, ((to - from).max(0), height));
            put(cx, id, (to - w).max(from), to, h);
            to -= w + gap;
        }
        let centre: Vec<NodeId> = parts.iter().filter(|p| p.1 == BarPart::Center).map(|p| p.0).collect();
        let mut left = centre.len() as i32;
        for id in centre {
            let w = ((to - from - gap * (left - 1)) / left).max(0);
            let h = cx.child(id, (w, height)).1;
            put(cx, id, from, from + w, h);
            from += w + gap;
            left -= 1;
        }
    }
}

impl Widget for Scaffold {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let l = self.placed(cx.env, r);
        let children = cx.children();
        let slot = |id: NodeId| self.slots.iter().find(|s| s.0 == id).map(|s| s.1);
        // the rail starts below the first appbar row and below its own toggle
        let first = l.row_h.first().copied().unwrap_or(0);
        let under = if l.toggle == Toggle::Rail { l.toggle_rect[3] } else { 0 };
        for &child in &children {
            let at = match slot(child) {
                Some(Slot::Pane(i)) => l.pane(i).map(|p| p.content),
                Some(Slot::Rail) => {
                    let q = l.rail_rect;
                    (!is_empty(q)).then(|| [q[0], (q[1] + first).max(under).min(q[3]), q[2], q[3]])
                }
                Some(Slot::Toggle) => (l.toggle != Toggle::None).then_some(l.toggle_rect),
                Some(Slot::Menu) => Some(l.menu_rect),
                Some(Slot::Bar(..)) => continue,
                // a child added without a slot covers the scaffold
                None => Some(r),
            };
            cx.place(child, at.unwrap_or([0; 4]));
        }
        let gap = cx.size(Size::Gap);
        for decl in 0..self.bars.len() {
            let parts: Vec<(NodeId, BarPart)> = children
                .iter()
                .filter_map(|&c| match slot(c) {
                    Some(Slot::Bar(i, part)) if i == decl => Some((c, part)),
                    _ => None,
                })
                .collect();
            let Some(bar) = l.bar(decl) else {
                continue;
            };
            let mut inner = [bar.rect[0] + bar.pad[0], bar.rect[1], bar.rect[2] - bar.pad[1], bar.rect[3]];
            if bar.toggle {
                inner[0] = l.toggle_rect[2] + gap;
            }
            Scaffold::arrange_bar(cx, inner, &parts);
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let state = cx.state.only(State::ACTIVE);
        let window = cx.color(ColorRole::Window);
        cx.target.fill(r, window);
        let l = self.placed(cx.env, r);
        for p in &l.panes {
            if let Bg::Color(c) = p.bg {
                cx.target.fill(p.rect, c);
            }
        }
        if !is_empty(l.rail_rect) {
            cx.common(Common::SideBar, l.rail_rect, state);
        }
        for &(q, color) in &l.bands {
            cx.target.fill(q, color);
        }
        for p in l.panes.iter().filter(|p| p.kind == Kind::Card) {
            cx.common(Common::Card(self.card), p.rect, state);
        }
        // inside a card the colour fills the whole card (A10)
        for b in l.bars.iter().filter(|b| b.in_card) {
            if let (Some(color), Some(p)) = (b.color, l.panes.get(b.col)) {
                cx.target.fill(p.rect, color);
            }
        }
    }

    fn clips(&self) -> bool {
        true
    }
}
