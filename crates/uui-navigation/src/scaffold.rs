// SPDX-License-Identifier: MPL-2.0

//! The scaffold as a component: it places the app's widgets in the rectangles
//! of [`crate::scaffold_layout`] and paints the backgrounds.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::{Icon, IconButton};
use uui_core::shape::{Brush, Corners, Smoothing, fill_round, intersect, is_empty};
use uui_core::*;

use crate::kept::Kept;
use crate::scaffold_layout::{Config, Kind, Layout, Pane, PaneWidth, Toggle, joins, layout};
use crate::split::{Divide, Hold, PaneEdge, Shared, Unit};
use crate::{BarDecl, Bg, CaptionButtons, MenuBar, PaneDecl, RailMode, SideBar, TitleBar, ToggleAt, ToolBar};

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
    RailBar,
    RailFooter,
    Toggle,
    Back,
    Menu,
    Edge(usize),
}

/// The rail toggle. The theme can change at any time, so it takes its icon when
/// it paints.
struct RailToggle {
    menu: IconButton,
    side: IconButton,
    /// The rail shows, as the scaffold last placed it.
    open: Rc<Cell<bool>>,
}

/// A pane with a name.
struct Region(String);

impl Widget for Region {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        cx.children().into_iter().map(|c| cx.child(c, max)).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    }

    fn access(&self) -> Access {
        Access::new(Role::Group, &self.0)
    }
}

impl RailToggle {
    fn new(name: &str, open: Rc<Cell<bool>>) -> RailToggle {
        let button = |icon| IconButton::new(icon, name).command(Scaffold::TOGGLE);
        RailToggle { menu: button(Icon::Menu), side: button(Icon::SideBar), open }
    }

    fn look(&self, env: &Env) -> &IconButton {
        if env.style.own_side_bar() { &self.side } else { &self.menu }
    }
}

impl Widget for RailToggle {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.menu.measure(cx, max)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        self.look(cx.env).paint(cx);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if let Event::Access(None, what @ (AccessAction::Expand | AccessAction::Collapse)) = event {
            return self.open.get() == (what == AccessAction::Expand) || self.menu.event(cx, Event::Item(0));
        }
        self.menu.event(cx, event)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn tip(&self) -> Option<&str> {
        self.menu.tip()
    }

    fn access(&self) -> Access {
        Access { expanded: Some(self.open.get()), ..self.menu.access() }
    }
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
    back: bool,
    card: Option<CardKind>,
    buttons: CaptionButtons,
    spacing: Option<i32>,
    rail_width: Option<i32>,
    rail_background: Option<Bg>,
    toggle_at: ToggleAt,
    slots: Vec<(NodeId, Slot)>,
    /// What the window frame around it did, as of the last layout.
    joined: Cell<Option<JoinedCaption>>,
    kept: Kept<Layout>,
    /// The rail shows; its toggle tells it.
    rail_open: Rc<Cell<bool>>,
    /// The panes that the user makes wider or narrower, each with its edge.
    edges: Vec<(usize, NodeId, Rc<Shared>)>,
}

/// Where the body of a card would be over its round corners: strips of rows, on
/// both sides. `edge` is the border, and a pixel the inner curve crosses is in.
pub(crate) fn corner_strips(r: Rect, radius: i32, edge: i32) -> Vec<Rect> {
    let r = [r[0] + edge, r[1] + edge, r[2] - edge, r[3] - edge];
    let radius = radius.min((r[2] - r[0]).min(r[3] - r[1]) / 2 + edge) - edge;
    // columns out of the curve in the row `k`, from the outside
    let cut = |k: i32| (0..radius).find(|x| (radius - x).pow(2) + (radius - k).pow(2) <= radius.pow(2)).unwrap_or(radius);
    let mut out = Vec::new();
    let mut from = 0;
    while from < radius {
        let x = cut(from);
        let to = (from + 1..radius).find(|k| cut(*k) != x).unwrap_or(radius);
        for (y0, y1) in [(r[1] + from, r[1] + to), (r[3] - to, r[3] - from)] {
            out.extend([[r[0], y0, r[0] + x, y1], [r[2] - x, y0, r[2], y1]]);
        }
        from = to;
    }
    out
}

impl Scaffold {
    /// Command of the rail toggle.
    pub const TOGGLE: u32 = 0xFFFF_F010;
    /// Command of the button of [`Scaffold::set_back`].
    pub const BACK: u32 = 0xFFFF_F011;

    /// A scaffold with nothing declared. It follows the title bar of the
    /// [`crate::WindowFrame`] it is in.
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

    /// The title bar, when the host draws the frame. Inside a
    /// [`crate::WindowFrame`] leave it: the frame says it.
    pub fn title_bar(mut self, bar: TitleBar) -> Scaffold {
        self.titlebar = bar;
        self
    }

    /// The rail.
    pub fn rail(mut self, rail: RailMode) -> Scaffold {
        self.rail = rail;
        self
    }

    /// `scaffold-spacing` of this scaffold, in logical pixels, in place of the
    /// theme's (P2).
    pub fn spacing(mut self, px: i32) -> Scaffold {
        self.spacing = Some(px);
        self
    }

    /// Width of the open rail, in logical pixels, in place of the theme's.
    pub fn rail_width(mut self, px: i32) -> Scaffold {
        self.rail_width = Some(px);
        self
    }

    /// Background of the rail, in place of the theme's (P7). `Transparent` makes
    /// one surface of it and the window; a rail is never a card, so `Card` does
    /// the same.
    pub fn rail_background(mut self, bg: Bg) -> Scaffold {
        self.rail_background = Some(bg);
        self
    }

    /// Where the toggle is in the open side bar of a theme that has its own.
    pub fn toggle_at(mut self, place: ToggleAt) -> Scaffold {
        self.toggle_at = place;
        self
    }

    /// Which window buttons a unified bar keeps clear of; all of them by
    /// default.
    pub fn caption_buttons(mut self, offer: CaptionButtons) -> Scaffold {
        self.buttons = offer;
        self
    }

    /// Look of the pane cards, in place of the theme's ([`CardKind::Pane`]).
    pub fn card_kind(mut self, kind: CardKind) -> Scaffold {
        self.card = Some(kind);
        self
    }

    /// The pane a small window shows.
    pub fn set_active(&mut self, pane: usize) {
        self.active = pane;
    }

    /// The window is small: it shows one pane at a time, and the rail has no room.
    pub fn is_compact(&self) -> bool {
        self.kept.last().is_some_and(|l| l.compact)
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
        // what is over the panes stays over those that come after it
        let edges: Vec<NodeId> = ui.get::<Scaffold>(scaffold).map(|s| s.edges.iter().map(|e| e.1).collect()).unwrap_or_default();
        edges.into_iter().for_each(|edge| ui.raise(edge));
        id
    }

    /// Adds content to the body of a pane.
    pub fn set_pane(ui: &mut Ui, scaffold: NodeId, pane: usize, widget: impl Widget) -> NodeId {
        Scaffold::attach(ui, scaffold, Slot::Pane(pane), widget)
    }

    /// Adds content to the body of a pane that has a name, such as "Messages":
    /// a screen reader tells it when it gets there.
    pub fn set_named_pane(ui: &mut Ui, scaffold: NodeId, pane: usize, name: &str, widget: impl Widget) -> NodeId {
        let region = Scaffold::attach(ui, scaffold, Slot::Pane(pane), Region(name.into()));
        ui.add(region, widget)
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
        let open = ui.get::<Scaffold>(scaffold).map(|s| s.rail_open.clone()).unwrap_or_default();
        let toggle = RailToggle::new(&ui.env.words.toggle_navigation, open);
        Scaffold::attach(ui, scaffold, Slot::Toggle, toggle);
        id
    }

    /// Adds the button that goes back to the first pane. It shows where the rail
    /// toggle would be when a small window has another one (C10), and emits
    /// `Command(Scaffold::BACK)`: answer it with [`Scaffold::set_active`].
    pub fn set_back(ui: &mut Ui, scaffold: NodeId) -> NodeId {
        let button = IconButton::new(Icon::Back, &ui.env.words.back).command(Scaffold::BACK);
        let id = Scaffold::attach(ui, scaffold, Slot::Back, button);
        if let Some(s) = ui.get_mut::<Scaffold>(scaffold) {
            s.back = true;
        }
        id
    }

    /// Adds content to the strip of the open rail, on the first appbar row
    /// between the window buttons and the toggle, from its end (R4). It goes away
    /// with the rail, and a narrow rail has no room for it: what it does must also
    /// be in a menu (R5).
    pub fn set_rail_bar(ui: &mut Ui, scaffold: NodeId, widget: impl Widget) -> NodeId {
        Scaffold::attach(ui, scaffold, Slot::RailBar, widget)
    }

    /// Pins content at the bottom of the open rail, as tall as it measures; the
    /// destinations above it scroll (R6). It goes away with the rail (R5), and the
    /// bottom of a window is often off the screen: nothing important only here.
    pub fn set_rail_footer(ui: &mut Ui, scaffold: NodeId, widget: impl Widget) -> NodeId {
        Scaffold::attach(ui, scaffold, Slot::RailFooter, widget)
    }

    /// Shows or hides a pane, with its appbars; the others share its place
    /// (P11). Keep what brings it back in the appbar of a pane that stays.
    pub fn set_pane_visible(ui: &mut Ui, scaffold: NodeId, pane: usize, on: bool) {
        if let Some(p) = ui.get_mut::<Scaffold>(scaffold).and_then(|s| s.panes.get_mut(pane)) {
            p.hidden = !on;
        }
    }

    /// Whether the app shows a pane; a small window still shows one at a time.
    pub fn is_pane_visible(&self, pane: usize) -> bool {
        self.panes.get(pane).is_some_and(|p| !p.hidden)
    }

    /// Lets the user make a pane wider or narrower, by its edge beside the next pane or, in the last one, beside the one before.
    /// It stays inside the limits of the panes ([`PaneDecl::limits`]), and the space between them is as it was. `name` is what
    /// a screen reader says of the edge, such as "Width of the list".
    ///
    /// The edge, which is given back, emits [`Action::Value`] with the new width in logical pixels, or 0 when two clicks on
    /// it brought back the one declared. A window with one pane at a time has no edges; nor has the last pane, which takes what is
    /// left, while all the others have a width of their own.
    pub fn set_resizable(ui: &mut Ui, scaffold: NodeId, pane: usize, name: &str) -> NodeId {
        let shared = Rc::<Shared>::default();
        let edge = PaneEdge { name: name.into(), shared: shared.clone(), hold: Hold::default() };
        let id = Scaffold::attach(ui, scaffold, Slot::Edge(pane), edge);
        if let Some(s) = ui.get_mut::<Scaffold>(scaffold) {
            s.edges.push((pane, id, shared));
        }
        id
    }

    /// The width the user gave to a pane, in logical pixels; 0 while it has the one declared.
    pub fn pane_width(&self, pane: usize) -> i32 {
        self.edges.iter().find(|e| e.0 == pane).and_then(|e| e.2.width.get()).unwrap_or(0)
    }

    /// Gives a pane of [`Scaffold::set_resizable`] the width that the user left it with; 0 is the one declared.
    pub fn set_pane_width(ui: &mut Ui, scaffold: NodeId, pane: usize, px: i32) {
        if let Some(e) = ui.get_mut::<Scaffold>(scaffold).and_then(|s| s.edges.iter().find(|e| e.0 == pane)) {
            e.2.width.set(Some(px).filter(|px| *px > 0));
        }
    }

    /// The edge of a pane on this screen: where the pointer takes it, and how it is. There is none with one pane at a time.
    fn edge(&self, env: &Env, l: &Layout, pane: usize) -> Option<(Rect, Divide)> {
        let k = l.panes.iter().position(|p| p.index == pane)?;
        let back = k + 1 == l.panes.len();
        let (a, b) = if back { (l.panes.get(k.checked_sub(1)?)?, &l.panes[k]) } else { (&l.panes[k], &l.panes[k + 1]) };
        // panes of the same colour are one over the other by the space between their contents
        let (x0, x1) = (a.rect[2].min(b.rect[0]), a.rect[2].max(b.rect[0]));
        let zone = [x0, a.content[1].min(b.content[1]), x1, a.rect[3].max(b.rect[3])];
        let least = |p: &Pane| self.panes.get(p.index).map_or(0, |d| env.px(d.min));
        let wide = |p: &Pane| p.rect[2] - p.rect[0];
        // what it may take: what the shares can give or, without one, the last pane, which has what is left
        let gives = |p: &&Pane| p.index != pane && self.pane_width(p.index) == 0 && self.panes.get(p.index).is_some_and(|d| matches!(d.width, PaneWidth::Fr(_)));
        let mut room: i32 = l.panes.iter().filter(gives).map(|p| (wide(p) - least(p)).max(0)).sum();
        if !l.panes.iter().any(|p| gives(&p)) {
            if back {
                return None;
            }
            room = l.panes.last().map_or(0, |p| (wide(p) - least(p)).max(0));
        }
        let r = l.panes[k].rect;
        let (now, least) = (wide(&l.panes[k]), least(&l.panes[k]).max(env.px(48)));
        let most = self.panes.get(pane).map_or(0, |d| d.max);
        let most = (now + room).min(if most > 0 { env.px(most) } else { i32::MAX }).max(least);
        let unit = Unit::Px(env.scale());
        let divide = Divide { column: false, from: if back { r[2] } else { r[0] }, back, unit, now: unit.told(now), least: unit.told(least), most: unit.told(most) };
        Some((PaneEdge::place(env, zone), divide))
    }

    /// Closes or reopens the rail. True when this window has no room for it,
    /// so that the app should open it in a drawer (`uui_overlays::Drawer`).
    pub fn toggle_rail(ui: &mut Ui, scaffold: NodeId) -> bool {
        ui.layout();
        let r = ui.rect(scaffold);
        let Some(s) = ui.get::<Scaffold>(scaffold) else { return false };
        if s.rail == RailMode::Modal || r[2] - r[0] < ui.env.px(Config::BASE.compact_below) {
            return true;
        }
        if let Some(s) = ui.get_mut::<Scaffold>(scaffold) {
            s.collapsed = !s.collapsed;
        }
        false
    }

    /// The colour under everything: a window whose panes are cards may have one
    /// of its own, which sets them apart.
    fn ground(style: &dyn Style, cards: bool) -> Rgb {
        style.color(if cards { ColorRole::Backdrop } else { ColorRole::Window })
    }

    /// A background with the colour of the theme in it. The colour of the ground
    /// is the ground itself, for P6 and P7.
    fn resolved(style: &dyn Style, ground: Rgb, bg: Bg) -> Bg {
        match bg {
            Bg::Role(role) if style.color(role) == ground => Bg::Transparent,
            Bg::Role(role) => Bg::Color(style.color(role)),
            other => other,
        }
    }

    /// The screen this scaffold gives in a window of `w` by `h` display pixels
    /// with these themes.
    pub fn layout_in(&self, env: &Env, w: i32, h: i32) -> Layout {
        self.layout_with(env, w, h, self.collapsed)
    }

    fn layout_with(&self, env: &Env, w: i32, h: i32, collapsed: bool) -> Layout {
        let style = &*env.style;
        // a small window has no cards (C5)
        let cards = w >= env.px(Config::BASE.compact_below) && self.panes.iter().any(|p| !p.hidden && p.background == Bg::Card);
        let ground = Scaffold::ground(style, cards);
        let mut panes: Vec<PaneDecl> = self.panes.iter().map(|p| p.background(Scaffold::resolved(style, ground, p.background))).collect();
        for (pane, _, shared) in &self.edges {
            if let (Some(p), Some(px)) = (panes.get_mut(*pane), shared.width.get()) {
                *p = p.width(px);
            }
        }
        // P7 is about the colours, whoever draws the rail
        let rail_bg = match self.rail_background {
            Some(Bg::Card) => Some(Bg::Transparent),
            Some(bg) => Some(Scaffold::resolved(style, ground, bg)),
            // a side bar that the theme sets apart from the window may have an
            // edge too: a pane of the same colour does not go under it
            None => Some(Scaffold::resolved(style, ground, Bg::Role(ColorRole::SideBar))).filter(|bg| *bg == Bg::Transparent),
        };
        let cfg = Config {
            scale: env.scale(),
            // the frame around it knows
            titlebar: match self.joined.get() {
                Some(frame) if frame.joined => TitleBar::Unified,
                Some(_) => TitleBar::Outside,
                None => self.titlebar,
            },
            menus: self.menus,
            rail: if collapsed { RailMode::Modal } else { self.rail },
            rail_bg,
            own_side_bar: style.own_side_bar(),
            spacing: self.spacing.map_or_else(|| env.size(Size::Spacing), |s| env.px(s)),
            card_edge: self.card_line(env),
            bar_h: ToolBar::height(env),
            title_h: env.caption().height,
            menu_h: MenuBar::height(env),
            rail_w: [env.size(Size::Rail), self.rail_width.map_or_else(|| env.size(Size::SideBar), |w| env.px(w))],
            toggle: env.size(Size::IconButton),
            toggle_at: self.toggle_at,
            caption: env.caption(),
            buttons: self.joined.get().map_or(self.buttons, |f| CaptionButtons { minimize: f.minimize, maximize: f.maximize, maximized: f.maximized }),
            panes: &panes,
            bars: &self.bars,
            active: self.active,
            back: self.back,
            compact_below: Config::BASE.compact_below,
        };
        layout(&cfg, w, h)
    }

    /// Thickness of the line around a card.
    fn card_line(&self, env: &Env) -> i32 {
        let line = if self.card.is_none() { env.style.pane_line() } else { 1 };
        if line > 0 { env.stroke(line) } else { 0 }
    }

    /// The layout in a rectangle, in window coordinates. The arrange pass makes
    /// it, and painting finds it done.
    fn placed(&self, env: &Env, r: Rect) -> Rc<Layout> {
        self.placed_at(env, r, None)
    }

    /// The same, `open` of the way to the rail being open.
    fn placed_at(&self, env: &Env, r: Rect, open: Option<i32>) -> Rc<Layout> {
        self.kept.get(r, || {
            let (w, h) = (r[2] - r[0], r[3] - r[1]);
            let way = open.and_then(|share| self.layout_with(env, w, h, false).opening(&self.layout_with(env, w, h, true), share, env.size(Size::Gap)));
            let mut l = way.unwrap_or_else(|| self.layout_in(env, w, h));
            let mv = |q: &mut Rect| {
                if !is_empty(*q) {
                    *q = [q[0] + r[0], q[1] + r[1], q[2] + r[0], q[3] + r[1]];
                }
            };
            [&mut l.rail_rect, &mut l.toggle_rect, &mut l.rail_bar, &mut l.menu_rect].into_iter().for_each(mv);
            l.panes.iter_mut().flat_map(|p| [&mut p.rect, &mut p.content]).for_each(mv);
            l.bars.iter_mut().flat_map(|b| [&mut b.rect, &mut b.back]).for_each(mv);
            l.bands.iter_mut().map(|b| &mut b.0).chain(&mut l.lines).for_each(mv);
            l.app_top += r[1];
            l
        })
    }

    /// The window and what is painted on it before the contents.
    fn backdrop(&self, cx: &mut Paint<'_>, l: &Layout) {
        let state = cx.state.only(State::ACTIVE);
        let ground = Scaffold::ground(&*cx.env.style, l.panes.iter().any(|p| p.kind == Kind::Card));
        cx.target.fill(cx.rect, ground);
        for p in &l.panes {
            if let Bg::Color(c) = p.bg {
                cx.target.fill(p.rect, c);
            }
        }
        if !is_empty(l.rail_rect) {
            match self.rail_background.map(|bg| Scaffold::resolved(&*cx.env.style, ground, bg)) {
                None => cx.common(Common::SideBar, l.rail_rect, state),
                Some(Bg::Color(c)) => cx.target.fill(l.rail_rect, c),
                Some(_) => {}
            }
        }
        for &(q, color) in &l.bands {
            cx.target.fill(q, color);
        }
        for p in l.panes.iter().filter(|p| p.kind == Kind::Card) {
            cx.common(Common::Card(self.card.unwrap_or(CardKind::Pane)), p.rect, state);
        }
        // inside a card the colour fills the whole card (A10), inside its border
        let edge = self.card_line(cx.env);
        let round = Corners::all((cx.px(cx.env.style.corner(Corner::Card)) - edge).max(0));
        for b in l.bars.iter().filter(|b| b.in_card) {
            if let (Some(color), Some(p)) = (b.color, l.panes.get(b.col)) {
                let q = p.rect;
                fill_round(cx.target, [q[0] + edge, q[1] + edge, q[2] - edge, q[3] - edge], round, Brush::Solid(color), Smoothing::Smooth);
            }
        }
        for &q in &l.lines {
            cx.common(Common::Divider, q, state);
        }
    }

    fn arrange_bar(cx: &mut Arrange<'_>, inner: Rect, parts: &[(NodeId, BarPart)]) {
        let gap = cx.size(Size::Gap);
        let height = inner[3] - inner[1];
        let (mut from, mut to) = (inner[0], inner[2]);
        let put = |cx: &mut Arrange<'_>, id, x0: i32, x1: i32, h: i32| {
            let h = h.min(height);
            let y = mid(inner[1], inner[3], h);
            cx.place(id, [x0, y, x1.max(x0), y + h]);
        };
        // the parts at the end keep the room of a button, for the "more" one of
        // a tool bar
        let button = cx.size(Size::IconButtonWidth) + 2 * cx.size(Size::ToolGroupPad);
        let kept: i32 = parts.iter().filter(|p| p.1 == BarPart::End).map(|&(id, _)| cx.child(id, ((to - from).max(0), height)).0.min(button) + gap).sum();
        for &(id, _) in parts.iter().filter(|p| p.1 == BarPart::Start) {
            let (w, h) = cx.child(id, ((to - from - kept).max(0), height));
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

/// How much of the rail there is, for the tree that moves it.
const RAIL: u8 = 0;
const RAIL_OF: Part = Part::Common(Common::SideBar);

impl Widget for Scaffold {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }

    fn joins_caption(&self, env: &Env) -> bool {
        let cfg = Config { menus: self.menus, rail: self.rail, caption: env.caption(), panes: &self.panes, bars: &self.bars, ..Config::BASE };
        matches!(self.titlebar, TitleBar::Auto | TitleBar::Unified) && joins(&cfg)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.kept.clear();
        // the buttons are over this scaffold, and over none inside it
        let frame = cx.env.joined_caption;
        self.joined.set(frame);
        cx.env.joined_caption = frame.map(|f| JoinedCaption { joined: false, ..f });
        let share = cx.share(RAIL, Animation::Expand, RAIL_OF, !self.collapsed).clamp(0, ONE);
        let moves = share != if self.collapsed { 0 } else { ONE } && self.rail != RailMode::Modal;
        let l = self.placed_at(cx.env, r, moves.then_some(share));
        let leaves = moves && self.collapsed && !is_empty(l.rail_rect);
        self.rail_open.set(!is_empty(l.rail_rect) && !leaves);
        let children = cx.children();
        let slot = |id: NodeId| self.slots.iter().find(|s| s.0 == id).map(|s| s.1);
        // the rail starts below the first appbar row and below its own toggle
        let first = l.row_h.first().copied().unwrap_or(0);
        let under = if l.toggle == Toggle::Rail { l.toggle_rect[3] } else { 0 };
        let rail = l.rail_rect;
        let mut rail = [rail[0], (rail[1] + first).max(under).min(rail[3]), rail[2], rail[3]];
        let gap = cx.size(Size::Gap);
        // R6: the footer takes its height from the bottom of the open rail
        for &child in children.iter().filter(|c| slot(**c) == Some(Slot::RailFooter)) {
            let side = self.spacing.map_or_else(|| cx.size(Size::Spacing), |s| cx.px(s));
            let (x0, x1, room) = (rail[0] + side, rail[2] - side, rail[3] - rail[1] - 2 * gap);
            if l.rail != RailMode::Expanded || x0 >= x1 || room <= 0 {
                continue;
            }
            let top = rail[3] - gap - cx.child(child, (x1 - x0, room)).1.min(room);
            cx.place(child, [x0, top, x1, rail[3] - gap]);
            if leaves {
                cx.leaves(child);
            }
            rail[3] = top - gap;
        }
        if !is_empty(l.rail_bar) {
            let parts: Vec<(NodeId, BarPart)> = children.iter().filter(|c| slot(**c) == Some(Slot::RailBar)).map(|c| (*c, BarPart::End)).collect();
            Scaffold::arrange_bar(cx, l.rail_bar, &parts);
            if leaves {
                parts.iter().for_each(|p| cx.leaves(p.0));
            }
        }
        for &child in &children {
            let at = match slot(child) {
                Some(Slot::Pane(i)) => l.pane(i).map(|p| p.content),
                Some(Slot::Rail) => Some(rail),
                Some(Slot::Toggle) => (l.toggle != Toggle::Back).then_some(l.toggle_rect),
                Some(Slot::Back) => (l.toggle == Toggle::Back).then_some(l.toggle_rect),
                Some(Slot::Menu) => Some(l.menu_rect),
                Some(Slot::Edge(pane)) => {
                    let edge = self.edge(cx.env, &l, pane);
                    if let Some(e) = self.edges.iter().find(|e| e.1 == child) {
                        e.2.divide.set(edge.map(|e| e.1));
                    }
                    edge.map(|e| e.0)
                }
                Some(Slot::Bar(..) | Slot::RailBar | Slot::RailFooter) => continue,
                // a child added without a slot covers the scaffold
                None => Some(r),
            };
            cx.place(child, at.unwrap_or([0; 4]));
            if leaves && slot(child) == Some(Slot::Rail) {
                cx.leaves(child);
            }
        }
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
            let mut inner = [bar.rect[0] + bar.pad[0], bar.rect[1] + bar.margin, bar.rect[2] - bar.pad[1], bar.rect[3] - bar.margin];
            if bar.toggle {
                inner[0] = l.toggle_rect[2] + gap;
            }
            Scaffold::arrange_bar(cx, inner, &parts);
        }
        cx.env.joined_caption = frame;
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        // as the rail comes, all of it is somewhere else at each frame
        cx.share(RAIL, Animation::Expand, RAIL_OF, !self.collapsed, cx.rect);
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, cx.rect));
        self.backdrop(cx, &self.placed(cx.env, cx.rect));
        cx.target.set_clip(old);
    }

    /// A flush body reaches the corners of its card: what it painted out of the
    /// curve is given back.
    fn paint_over(&self, cx: &mut Paint<'_>) {
        let l = self.placed(cx.env, cx.rect);
        let radius = cx.px(cx.env.style.corner(Corner::Card));
        let edge = self.card_line(cx.env);
        let old = cx.target.clip();
        let flush = |p: &&Pane| p.kind == Kind::Card && self.panes.get(p.index).is_some_and(|d| d.flush) && !is_empty(intersect(p.rect, old));
        for p in l.panes.iter().filter(flush) {
            for strip in corner_strips(p.rect, radius, edge) {
                let clip = intersect(old, intersect(strip, p.content));
                if !is_empty(clip) {
                    cx.target.set_clip(clip);
                    self.backdrop(cx, &l);
                }
            }
        }
        cx.target.set_clip(old);
    }

    fn card_under(&self, env: &Env, r: Rect, child: NodeId) -> bool {
        let slot = self.slots.iter().find(|s| s.0 == child).map(|s| s.1);
        let l = self.placed(env, r);
        match slot {
            Some(Slot::Pane(i)) => l.pane(i).is_some_and(|p| p.kind == Kind::Card),
            Some(Slot::Bar(i, _)) => l.bars.iter().any(|b| b.decl == Some(i) && b.in_card),
            _ => false,
        }
    }

    // its own pixels do not change with the pointer
    fn repaints_items(&self) -> bool {
        true
    }

    fn clips(&self) -> bool {
        true
    }
}
