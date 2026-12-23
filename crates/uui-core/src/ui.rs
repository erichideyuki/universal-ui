// SPDX-License-Identifier: MPL-2.0

//! The tree, the passes over it and the input routing.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::Any;
use core::cell::{Cell, RefCell};

use crate::corners::Cut;
use crate::shape::{contains, inset, intersect, is_empty};
use crate::env::{LiveInk, Reach};
use crate::env::JoinedCaption;
use crate::{Access, AccessAction, AccessItem, AccessNode, AccessText, Action, Align, Button, Cursor, Drawn, Env, Event, Extent, InkStep, Key, Mods, Part, Rect, Role, Scale, Scaled, Size, State, Style, Target, TextRole, UiEvent, Value, mid};

/// Identifies a node; a removed node's id never becomes valid again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId {
    index: u32,
    generation: u32,
}

/// What a component gives to everything under it while it paints, as the
/// inherited properties of a style sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inherited {
    /// Colour of the text; `None` is that of the theme.
    pub text: Option<crate::Rgb>,
    /// State of the nearest group (`HOT`, `PUSHED`).
    pub group: State,
}

/// A component or a container: behaviour and state, no pixels of its own.
pub trait Widget: Any {
    /// Size it wants, at most `max` (a side may be `UNBOUNDED`).
    ///
    /// The tree keeps the answers and does not ask again until the component or
    /// something under it changes: by [`Ui::get_mut`], or in an event that asks
    /// [`EventCx::relayout`]. So the answer comes only from `max`, from the
    /// component and its children, and from the theme and the text in `cx.env`;
    /// not from the clock or from [`Env::joined_caption`].
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent;

    /// Places the children inside `r` with [`Arrange::place`]. By default each
    /// child takes the whole rectangle.
    ///
    /// It is not called when nothing changed, nor when all of it only moved: the
    /// tree moves what is below. What a component notes here for later is
    /// relative to `r`, or is kept with the `r` it is for.
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for child in cx.kids() {
            cx.place(child, r);
        }
    }

    /// Paints itself; the children come after.
    fn paint(&self, cx: &mut Paint<'_>) {
        let _ = cx;
    }

    /// Paints above the children (scroll bars).
    fn paint_over(&self, cx: &mut Paint<'_>) {
        let _ = cx;
    }

    /// Handles input; true when it used the event.
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let _ = (cx, event);
        false
    }

    /// Takes keyboard focus.
    fn focusable(&self) -> bool {
        false
    }

    /// Lights up under the pointer. When the pointer is over a child that does
    /// not, the nearest ancestor that does is the hot one.
    fn hoverable(&self) -> bool {
        self.focusable()
    }

    /// Shape of the pointer at a point of its rectangle.
    fn cursor(&self, r: Rect, x: i32, y: i32) -> Cursor {
        let _ = (r, x, y);
        Cursor::Arrow
    }

    /// The same in its state, for a component whose shape depends on it; `None`
    /// is the shape its parent gives. It is the one the tree asks.
    fn cursor_in(&self, state: State, r: Rect, x: i32, y: i32) -> Option<Cursor> {
        let _ = state;
        (!self.passes_cursor()).then(|| self.cursor(r, x, y))
    }

    /// Receives the text asked with [`EventCx::request_paste`].
    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        let _ = (cx, text);
    }

    /// Its pixels change all the time (progress with no known end). For a
    /// change that ends, use [`EventCx::wake_at`].
    fn animates(&self) -> bool {
        false
    }

    /// It asks for the paint of every change by itself, with
    /// [`EventCx::redraw_in`]: also of the item that is pressed, activated or
    /// chosen. Otherwise the whole widget is painted again when the pointer
    /// comes, leaves, presses or releases, and when it emits an [`Action`].
    fn repaints_items(&self) -> bool {
        false
    }

    /// Children are cut at its rectangle.
    fn clips(&self) -> bool {
        false
    }

    /// As the content of a window: whether it can have the window buttons over
    /// its first row, and keeps clear of them. Without it the frame has a title
    /// bar of its own.
    fn joins_caption(&self, env: &Env) -> bool {
        let _ = env;
        false
    }

    /// A child stands on a card this component paints: what the child paints
    /// gets [`State::NESTED`]. `r` is the rectangle of the component.
    fn card_under(&self, env: &Env, r: Rect, child: NodeId) -> bool {
        let _ = (env, r, child);
        false
    }

    /// What is under it inherits: what came from above, or something of its own.
    fn inherit(&self, env: &Env, state: State, from: Inherited) -> Inherited {
        let _ = (env, state);
        from
    }

    /// What it gives with [`Widget::inherit`] depends on its state: everything
    /// under it is painted again when that changes, also what is out of its
    /// rectangle.
    fn tints_children(&self) -> bool {
        false
    }

    /// Over it the pointer has the shape its parent gives.
    fn passes_cursor(&self) -> bool {
        false
    }

    /// Without a name of its own, it is told by the texts inside it, which are
    /// not told again.
    fn named_by_content(&self) -> bool {
        false
    }

    /// Text shown when the pointer rests on it.
    fn tip(&self) -> Option<&str> {
        None
    }

    /// Accessibility data.
    fn access(&self) -> Access {
        Access::default()
    }

    /// The same, for a component that says something of its own: the words are
    /// in [`Env::words`]. It is the one the tree asks.
    fn access_in(&self, env: &Env) -> Access {
        let _ = env;
        self.access()
    }

    /// Where it takes a press, when that is not all of `r`: some screen readers
    /// press the middle of it.
    fn access_rect(&self, env: &Env, r: Rect) -> Rect {
        let _ = env;
        r
    }

    /// Items it paints by itself, one level below it: rows, tabs, menu items.
    /// A virtualized component gives only the visible ones, with
    /// [`Access::position`].
    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let _ = (env, r);
        Vec::new()
    }

    /// A field with text: its lines, caret and selection. It is asked of the
    /// component with the focus and of the one a screen reader is reading.
    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        let _ = (env, r);
        None
    }
}

struct Node {
    generation: u32,
    /// Taken out while it handles an event.
    widget: Option<Box<dyn Widget>>,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    grow: u16,
    enabled: bool,
    visible: bool,
    wake: Option<u32>,
    /// How far it paints outside its rectangle; `None` until all of it was
    /// painted once with what it holds.
    reach: Option<Reach>,
    place: Place,
}

/// What the layout worked out for a node, kept while nothing at or below it
/// changes. The passes see the tree shared, so it is all in cells.
#[derive(Default)]
struct Place {
    rect: Cell<Rect>,
    /// Around its rectangle and those of all below that it does not cut; empty
    /// when it is.
    bound: Cell<Rect>,
    /// The last sizes it answered, each with the limit it was asked for.
    sizes: [Cell<Option<(Extent, Extent)>>; Place::SIZES],
    /// Where the next one goes.
    next: Cell<u8>,
    /// Its children are where [`Widget::arrange`] puts them in `rect`.
    arranged: Cell<bool>,
    /// What the window frame around it said then.
    caption: Cell<Option<JoinedCaption>>,
    /// Something below it may have a rectangle.
    spread: Cell<bool>,
    /// The last layout that placed it, and the last that noted its change.
    placed: Cell<u32>,
    noted: Cell<u32>,
    /// The last layout after which it was painted again for its children.
    around: Cell<u32>,
}

impl Place {
    /// How many sizes are kept: a scrolling area asks with and without its bar,
    /// a column asks again with the height left when it places, and a row with
    /// its own height. With one less, each of them takes the place of another.
    const SIZES: usize = 4;

    fn forget(&self) {
        self.sizes.iter().for_each(|s| s.set(None));
        self.arranged.set(false);
    }

    fn size(&self, max: Extent) -> Option<Extent> {
        self.sizes.iter().filter_map(Cell::get).find(|s| s.0 == max).map(|s| s.1)
    }

    fn keep(&self, max: Extent, size: Extent) {
        let at = usize::from(self.next.get());
        self.sizes[at].set(Some((max, size)));
        self.next.set(((at + 1) % Place::SIZES) as u8);
    }
}

/// A rectangle that changed in a layout.
struct Change {
    id: NodeId,
    old: Rect,
    /// It moved, or was hidden, with everything below it: `old` is its bound.
    whole: bool,
}

/// One run of the layout.
struct Pass<'a> {
    nodes: &'a [Node],
    /// Number of this run.
    run: u32,
    changes: &'a RefCell<Vec<Change>>,
    /// Nodes placed that change all the time.
    moving: &'a RefCell<Vec<NodeId>>,
}

impl Pass<'_> {
    fn note(&self, id: NodeId, old: Rect, whole: bool) {
        self.changes.borrow_mut().push(Change { id, old, whole });
    }

    /// Moves everything below a node.
    fn shift(&self, id: NodeId, by: (i32, i32)) {
        for child in &self.nodes[id.index as usize].children {
            let p = &self.nodes[child.index as usize].place;
            // what is hidden has no place to move
            if p.rect.get() != [0; 4] {
                p.rect.set(moved(p.rect.get(), by));
                p.bound.set(moved(p.bound.get(), by));
                self.shift(*child, by);
            }
        }
    }

    /// Its parent did not place it: it has no rectangle, nor has what is below.
    fn hide(&self, id: NodeId) {
        let p = &self.nodes[id.index as usize].place;
        if p.rect.get() == [0; 4] && !p.spread.get() {
            return;
        }
        p.rect.set([0; 4]);
        p.bound.set([0; 4]);
        p.arranged.set(false);
        p.spread.set(false);
        for child in &self.nodes[id.index as usize].children {
            self.hide(*child);
        }
    }
}

/// Where a layer goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// Below the rectangle, aligned to its left; above it when there is no
    /// room. At least as wide as the rectangle when `match_width`.
    Below {
        /// The rectangle.
        r: Rect,
        /// At least as wide as it.
        match_width: bool,
    },
    /// To the right of the rectangle (submenus); to the left without room.
    Beside(Rect),
    /// Centred in the window.
    Centre,
    /// At the bottom centre of the window (snackbar).
    Bottom,
    /// The left edge, whole height (navigation drawer).
    LeftEdge,
    /// At a point (context menu).
    At(i32, i32),
}

/// How a layer behaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    /// Where it goes.
    pub anchor: Anchor,
    /// Blocks what is below and dims it.
    pub modal: bool,
    /// Closes with Escape or a press outside.
    pub light: bool,
    /// Moves the focus into it. Until something in it can have it nothing has,
    /// and the keys go to the root of the layer.
    pub takes_focus: bool,
}

impl Layer {
    /// It keeps the keyboard to itself while it is open.
    fn holds(&self) -> bool {
        self.takes_focus || self.modal
    }

    /// It is only shown (a snackbar): Tab goes to it after the rest.
    fn is_message(&self) -> bool {
        !self.holds() && !self.light
    }
}

/// What must be shown above the window, on a surface of its own (see
/// [`Ui::set_layer_room`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopupLayer {
    /// The root of the layer, which names it in [`Ui::paint_popup`]; `None` is
    /// the tooltip.
    pub root: Option<NodeId>,
    /// All it paints, with the shadow around it, in window coordinates and
    /// inside the room.
    pub rect: Rect,
    /// The same without what is around it, for a host whose windows cannot be
    /// translucent.
    pub body: Rect,
    /// Closes with Escape or a press outside.
    pub light: bool,
    /// It has the focus of the tree while it is open.
    pub takes_focus: bool,
}

struct OpenLayer {
    root: NodeId,
    owner: Option<NodeId>,
    how: Layer,
    /// Who gets the focus back: who had it when the layer opened or, for a
    /// message, when the focus went into it.
    previous_focus: Option<NodeId>,
    /// Waiting for a focusable node: the app may add children after opening.
    pending_focus: bool,
}

enum Request {
    /// The root of the layer, and what is inside it.
    Open(Box<dyn Widget>, Option<Box<dyn Widget>>, Layer),
    CloseLayer,
    CloseOwned,
    TellOwned(Event),
    Focus(NodeId),
    Wake(u32),
    Reveal(Rect),
    Copy(String),
    Paste,
    DropInk,
    NoInk,
}

/// The tree and its state.
pub struct Ui {
    /// Themes and text.
    pub env: Env,
    nodes: Vec<Node>,
    free: Vec<u32>,
    root: NodeId,
    layers: Vec<OpenLayer>,
    size: Extent,
    /// Where layers may go, when that is not the window.
    room: Option<Rect>,
    /// What is being painted: the window, or one popup.
    surface: Rect,
    dirty_layout: bool,
    /// Number of layouts done, not 0 while one runs.
    run: u32,
    /// Nodes that asked to be woken; some may not wait any more.
    waiting: Vec<NodeId>,
    /// Nodes that may be painted again at every tick.
    moving: Vec<NodeId>,
    /// Lists used again, so that a paint or an event asks no memory.
    changes: Vec<Change>,
    spare: Vec<Vec<Rect>>,
    /// What changed since the last paint, in few rectangles.
    damage: Vec<Rect>,
    focus: Option<NodeId>,
    show_focus: bool,
    hot: Option<NodeId>,
    captured: Option<NodeId>,
    pointer: (i32, i32),
    tip: Option<(NodeId, u32)>,
    /// Where the tooltip was painted.
    tip_shown: Rect,
    /// The last press, while its theme still shows it.
    ink: Option<(NodeId, LiveInk)>,
    /// The widget asked not to show the press it is handling.
    no_ink: bool,
    events: VecDeque<UiEvent>,
    copied: Option<String>,
    paste_to: Option<NodeId>,
}

impl Ui {
    /// A tree with its root component.
    pub fn new(env: Env, root: impl Widget) -> Ui {
        let mut ui = Ui {
            env,
            nodes: Vec::new(),
            free: Vec::new(),
            root: NodeId { index: 0, generation: 0 },
            layers: Vec::new(),
            size: (0, 0),
            room: None,
            surface: [0; 4],
            dirty_layout: true,
            run: 0,
            waiting: Vec::new(),
            moving: Vec::new(),
            changes: Vec::new(),
            spare: Vec::new(),
            damage: Vec::new(),
            focus: None,
            show_focus: false,
            hot: None,
            captured: None,
            pointer: (AWAY, AWAY),
            tip: None,
            tip_shown: [0; 4],
            ink: None,
            no_ink: false,
            events: VecDeque::new(),
            copied: None,
            paste_to: None,
        };
        ui.root = ui.insert(None, Box::new(root));
        ui
    }

    /// The root.
    pub fn root(&self) -> NodeId {
        self.root
    }

    fn insert(&mut self, parent: Option<NodeId>, widget: Box<dyn Widget>) -> NodeId {
        let node = Node { generation: 0, widget: Some(widget), parent, children: Vec::new(), grow: 0, enabled: true, visible: true, wake: None, reach: None, place: Place::default() };
        let id = if let Some(index) = self.free.pop() {
            let slot = &mut self.nodes[index as usize];
            let generation = slot.generation;
            *slot = Node { generation, ..node };
            NodeId { index, generation }
        } else {
            self.nodes.push(node);
            NodeId { index: self.nodes.len() as u32 - 1, generation: 0 }
        };
        if let Some(parent) = parent.and_then(|p| self.node_mut(p)) {
            parent.children.push(id);
        }
        self.invalidate(id);
        id
    }

    /// Something that may change the size of a node changed: it and all above
    /// it are measured and placed again.
    fn invalidate(&mut self, id: NodeId) {
        self.dirty_layout = true;
        let mut at = Some(id);
        // to the top always: a node may wait for its layout under others that do not
        while let Some(n) = at.and_then(|id| self.node(id)) {
            n.place.forget();
            at = n.parent;
        }
    }

    /// Adds a component as the last child of `parent`.
    pub fn add(&mut self, parent: NodeId, widget: impl Widget) -> NodeId {
        self.insert(Some(parent), Box::new(widget))
    }

    /// The same, for a component already in a box.
    pub fn add_boxed(&mut self, parent: NodeId, widget: Box<dyn Widget>) -> NodeId {
        self.insert(Some(parent), widget)
    }

    /// Removes a component and everything under it. When the focus was there,
    /// it goes to the next component in Tab order, or to the previous one. The
    /// root of a layer goes with its layer ([`Ui::close_layer`]).
    pub fn remove(&mut self, id: NodeId) {
        if self.layers.iter().any(|l| l.root == id) {
            self.close_layer(id);
        } else {
            self.remove_all(self.node(id).and_then(|n| n.parent), &[id]);
        }
    }

    /// Removes some of the children of a node.
    fn remove_all(&mut self, parent: Option<NodeId>, ids: &[NodeId]) {
        let heir = self.heir(ids);
        for &id in ids {
            self.damage_tree(id);
            self.free_tree(id);
        }
        if let Some(parent) = parent.filter(|_| !ids.is_empty())
            && let Some(p) = self.node_mut(parent)
        {
            let mut children = core::mem::take(&mut p.children);
            children.retain(|c| self.node(*c).is_some());
            self.nodes[parent.index as usize].children = children;
            self.damage_node(parent);
            self.invalidate(parent);
        }
        // popups of a removed component go with it
        while let Some(orphan) = self.layers.iter().find(|l| l.owner.is_some_and(|o| self.node(o).is_none())).map(|l| l.root) {
            self.close_layer(orphan);
        }
        self.dirty_layout = true;
        if heir.is_some() {
            self.focus_on(heir);
        }
    }

    /// Who gets the focus when it is in one of the components to be removed.
    fn heir(&mut self, gone: &[NodeId]) -> Option<NodeId> {
        let focus = self.focus?;
        let mut sorted: Vec<_> = gone.iter().map(|g| (g.index, g.generation)).collect();
        sorted.sort_unstable();
        let inside = |ui: &Ui, id| ui.closest(id, |i, _| sorted.binary_search(&(i.index, i.generation)).is_ok()).is_some();
        if !inside(self, focus) {
            return None;
        }
        self.layout();
        let order = self.focus_order(self.top_of(focus));
        let (before, after) = order.split_at(order.iter().position(|o| *o == focus)?);
        after.iter().chain(before.iter().rev()).copied().find(|id| !inside(self, *id))
    }

    /// Removes the children of a component.
    pub fn clear(&mut self, id: NodeId) {
        let children = self.children(id).to_vec();
        self.remove_all(Some(id), &children);
    }

    fn free_tree(&mut self, id: NodeId) {
        let Some(node) = self.node_mut(id) else { return };
        node.widget = None;
        node.wake = None;
        node.generation += 1;
        let children = core::mem::take(&mut node.children);
        self.free.push(id.index);
        for child in children {
            self.free_tree(child);
        }
        for held in [&mut self.focus, &mut self.hot, &mut self.captured, &mut self.paste_to] {
            if *held == Some(id) {
                *held = None;
            }
        }
    }

    fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.index as usize).filter(|n| n.generation == id.generation)
    }

    fn node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(id.index as usize).filter(|n| n.generation == id.generation)
    }

    /// Children of a node.
    pub fn children(&self, id: NodeId) -> &[NodeId] {
        self.node(id).map_or(&[], |n| &n.children)
    }

    /// The component, when it exists and has this type.
    pub fn get<W: Widget>(&self, id: NodeId) -> Option<&W> {
        let widget: &dyn Any = &**self.node(id)?.widget.as_ref()?;
        widget.downcast_ref()
    }

    /// The component, to be changed; the layout is redone and the component
    /// painted again.
    pub fn get_mut<W: Widget>(&mut self, id: NodeId) -> Option<&mut W> {
        self.invalidate(id);
        self.damage_whole(id);
        // what goes out of it may take something from it, or may be cut now
        if let Some((rect, bound)) = self.node(id).map(|n| (n.place.rect.get(), n.place.bound.get()))
            && bound != rect
        {
            self.damage_seen(id, inset(bound, -self.env.spill()));
        }
        let widget: &mut dyn Any = &mut **self.node_mut(id)?.widget.as_mut()?;
        widget.downcast_mut()
    }

    /// Rectangle of a node after the last layout.
    pub fn rect(&self, id: NodeId) -> Rect {
        self.node(id).map_or([0; 4], |n| n.place.rect.get())
    }

    /// Share of the free space a node takes in a [`crate::Flex`].
    pub fn set_grow(&mut self, id: NodeId, grow: u16) {
        if let Some(n) = self.node_mut(id) {
            n.grow = grow;
        }
        self.invalidate(id);
    }

    /// Enables or disables a node and everything under it.
    pub fn set_enabled(&mut self, id: NodeId, on: bool) {
        if let Some(n) = self.node_mut(id) {
            n.enabled = on;
        }
        self.cancel_dead();
        self.damage_tree(id);
    }

    /// Shows or hides a node; hidden, it takes no space.
    pub fn set_visible(&mut self, id: NodeId, on: bool) {
        if let Some(n) = self.node_mut(id) {
            n.visible = on;
        }
        self.cancel_dead();
        if self.node(id).is_some_and(|n| n.parent.is_none()) {
            // no parent is painted in its place
            self.damage_tree(id);
        }
        self.invalidate(id);
    }

    /// Replaces the themes. Light layers close: their anchors move.
    pub fn set_styles(&mut self, style: Box<dyn Style>, frame: Box<dyn Style>) {
        self.dismiss_light();
        self.env.set_styles(style, frame);
        self.forget_reach();
        self.relayout();
    }

    /// Sets how many display pixels make a logical one. The host gives the size
    /// of the window in display pixels, right after ([`Ui::resize`]).
    pub fn set_scale(&mut self, scale: Scale) {
        if self.env.scale() != scale {
            self.dismiss_light();
            self.env.set_scale(scale);
            self.forget_reach();
            self.relayout();
        }
    }

    /// Changes a token of the themes in use by its name (`uui.size.button`,
    /// `md.sys.color.primary`), or gives the theme's value back with `None`.
    /// False when neither theme has it, or the value is of another kind. A new
    /// theme starts without changes: a host that keeps them sets them again.
    pub fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        let known = self.env.set_token(name, value);
        if known {
            self.dismiss_light();
            self.forget_reach();
            self.relayout();
        }
        known
    }

    /// Asks for a new layout and paint of the whole window. It is needed after a
    /// change of [`Ui::env`] that the tree does not see: the words, or a font
    /// that was still to come.
    pub fn relayout(&mut self) {
        self.dirty_layout = true;
        self.nodes.iter().for_each(|n| n.place.forget());
        self.damage_all();
    }

    // ----- damage -----

    /// Most rectangles kept apart; more are joined.
    const DAMAGE: usize = 4;

    fn damage_all(&mut self) {
        self.damage.clear();
        self.damage.push(self.window());
        for i in 0..self.layers.len() {
            if self.floats(i) {
                self.damage_rect(self.popup_rect(self.rect(self.layers[i].root)));
            }
        }
        if self.room.is_some() && !is_empty(self.tip_shown) {
            self.damage_rect(self.popup_rect(self.tip_shown));
        }
    }

    fn window(&self) -> Rect {
        [0, 0, self.size.0, self.size.1]
    }

    /// Everything that can be painted: the window, and where layers may go.
    fn everywhere(&self) -> Rect {
        self.room.map_or(self.window(), |r| join(r, self.window()))
    }

    /// Marks a rectangle to be painted again.
    fn damage_rect(&mut self, r: Rect) {
        let mut r = intersect(r, self.everywhere());
        if is_empty(r) {
            return;
        }
        let area = |r: Rect| i64::from(r[2] - r[0]) * i64::from(r[3] - r[1]);
        // joins it with those that would be painted again anyway
        while let Some(at) = self.damage.iter().position(|d| area(join(*d, r)) <= area(*d) + area(r)) {
            r = join(r, self.damage.swap_remove(at));
        }
        if self.damage.len() == Ui::DAMAGE {
            let near = (0..Ui::DAMAGE).min_by_key(|i| area(join(self.damage[*i], r)) - area(self.damage[*i])).unwrap_or(0);
            r = join(r, self.damage.swap_remove(near));
        }
        self.damage.push(r);
    }

    /// Marks a node and what it may paint around itself.
    fn damage_node(&mut self, id: NodeId) {
        let r = self.rect(id);
        if !is_empty(r) {
            let r = inset(r, -self.reach(id).out);
            self.damage_seen(id, r);
            if self.node(id).and_then(|n| n.widget.as_ref()).is_some_and(|w| w.tints_children()) {
                self.damage_below(id, r);
            }
        }
    }

    /// The same after a change of the component itself, which may now paint
    /// farther than it ever did: how far is learned again.
    fn damage_whole(&mut self, id: NodeId) {
        if let Some(n) = self.node_mut(id) {
            n.reach = None;
        }
        self.damage_node(id);
    }

    /// Marks what is under a node and not in `done`.
    fn damage_below(&mut self, id: NodeId, done: Rect) {
        // it cuts what is under it at its rectangle
        if self.node(id).and_then(|n| n.widget.as_ref()).is_none_or(|w| w.clips()) {
            return;
        }
        for i in 0..self.children(id).len() {
            let child = self.children(id)[i];
            let r = inset(self.rect(child), -self.reach(child).out);
            if !is_empty(self.rect(child)) && intersect(r, done) != r {
                self.damage_seen(child, r);
            }
            self.damage_below(child, done);
        }
    }

    /// Marks a node and everything below it.
    fn damage_tree(&mut self, id: NodeId) {
        let r = self.node(id).map_or([0; 4], |n| n.place.bound.get());
        if !is_empty(r) {
            self.damage_seen(id, inset(r, -self.env.spill()));
        }
    }

    /// Marks what shows of a rectangle that a node paints in.
    fn damage_seen(&mut self, id: NodeId, r: Rect) {
        let window = intersect(r, self.everywhere());
        if !is_empty(window) && !self.damage.iter().any(|d| intersect(*d, window) == window) {
            self.damage_rect(self.seen_of(id, r));
        }
    }

    /// How far a node paints outside its rectangle, and an item of it outside
    /// its own: what the last paints told, or as far as the theme ever goes.
    fn reach(&self, id: NodeId) -> Reach {
        let most = self.env.spill();
        // letters may leave a tight rectangle by a few pixels
        let limit = |v: i32| v.max(self.env.px(4)).min(most);
        self.node(id).and_then(|n| n.reach).map_or(Reach { out: most, item: most }, |r| Reach { out: limit(r.out), item: limit(r.item) })
    }

    /// Keeps how far a node painted outside its rectangle; `whole` when all of
    /// it was painted.
    fn learn_reach(&mut self, id: NodeId, seen: Reach, whole: bool) {
        let Some(node) = self.node_mut(id) else { return };
        let new = node.reach.map_or(seen, |r| r.join(seen));
        // when all of it was painted nothing was cut
        let farther = !whole && node.reach.is_some_and(|r| r != new);
        if whole || node.reach.is_some() {
            node.reach = Some(new);
        }
        // a new state paints farther than was asked for: the rest comes next,
        // from as far as it can be, since this paint was cut
        if farther {
            self.damage_seen(id, inset(self.rect(id), -self.env.spill()));
        }
    }

    fn forget_reach(&mut self) {
        self.nodes.iter_mut().for_each(|n| n.reach = None);
    }

    /// After a change of the pointer or an action: a widget that repaints its
    /// items has already asked for what it needs.
    fn damage_change(&mut self, id: NodeId) {
        if !self.node(id).and_then(|n| n.widget.as_ref()).is_some_and(|w| w.repaints_items()) {
            self.damage_node(id);
        }
    }

    /// Forgets the tooltip, and what it covered is painted again.
    fn drop_tip(&mut self) {
        self.tip = None;
        let shown = core::mem::take(&mut self.tip_shown);
        if !is_empty(shown) {
            self.damage_rect(inset(shown, -self.env.spill()));
        }
    }

    /// What must be painted again, as few rectangles; empty when nothing
    /// changed. The host paints the window once for each, with it as the clip:
    /// what is outside stays from the last time.
    pub fn take_damage(&mut self) -> Vec<Rect> {
        self.gather_damage();
        core::mem::take(&mut self.damage)
    }

    /// The same in a list of the host, whose memory is used again at every
    /// frame.
    pub fn take_damage_in(&mut self, out: &mut Vec<Rect>) {
        self.gather_damage();
        out.clear();
        out.append(&mut self.damage);
    }

    fn gather_damage(&mut self) {
        self.layout();
        if self.env.motion {
            for i in 0..self.moving.len() {
                let id = self.moving[i];
                if self.moves(id) {
                    let out = self.nodes[id.index as usize].reach.map_or(self.env.spill(), |r| r.out);
                    self.damage_seen(id, inset(self.rect(id), -out));
                }
            }
        }
        self.move_ink();
    }

    /// A node that is painted again at every tick.
    fn moves(&self, id: NodeId) -> bool {
        self.node(id).is_some_and(|n| n.visible && !is_empty(n.place.rect.get()) && n.widget.as_ref().is_some_and(|w| w.animates()))
    }

    // ----- ink -----

    /// Starts to show a press on a node, in place of the one being shown.
    fn start_ink(&mut self, id: NodeId, at: Option<(i32, i32)>) {
        self.drop_ink();
        // with less motion the pressed state is enough
        if self.env.motion && !self.no_ink && self.node(id).is_some() {
            let up = at.is_none().then_some(self.env.clock);
            self.ink = Some((id, LiveInk { at, down: self.env.clock, up, area: None, step: None }));
            self.damage_change(id);
        }
    }

    fn drop_ink(&mut self) {
        if let Some((_, LiveInk { area: Some((_, r)), .. })) = self.ink.take() {
            self.damage_rect(r);
        }
    }

    /// The button went up, or the pointer left what was pressed.
    fn release_ink(&mut self) {
        let clock = self.env.clock;
        if let Some((_, ink)) = &mut self.ink
            && ink.up.is_none()
        {
            ink.up = Some(clock);
            // with no part that took it there is nothing to go away
            if ink.area.is_some() {
                ink.step = ink.step.map(|_| InkStep::Moving);
            }
        }
    }

    /// The part a press moves over is painted again at every tick.
    fn move_ink(&mut self) {
        let Some((id, ink)) = self.ink else { return };
        if !self.shown(id) || !self.env.motion || ink.step == Some(InkStep::Done) {
            self.drop_ink();
        } else if ink.step == Some(InkStep::Moving)
            && let Some((_, r)) = ink.area
        {
            self.damage_rect(r);
        }
    }

    /// After a layout: a press shown in what moved away, or shows no more, ends,
    /// since no paint would come to end it.
    fn check_ink(&mut self, old: Rect) {
        let Some((id, ink)) = &mut self.ink else { return };
        let id = *id;
        let now = self.nodes[id.index as usize].place.rect.get();
        let gone = match ink.area {
            Some(_) if now[..2] != old[..2] => true,
            Some(_) if now != old => {
                // another size: the paint finds the part again
                (ink.area, ink.step) = (None, None);
                false
            }
            Some((_, area)) => is_empty(self.seen_of(id, area)),
            None => false,
        };
        if gone || !self.shown(id) {
            self.drop_ink();
        }
    }

    /// What shows of a rectangle of a node: inside the window and the ancestors
    /// that cut their children.
    fn seen_of(&self, id: NodeId, r: Rect) -> Rect {
        let (mut seen, mut top) = (r, id);
        let mut at = self.node(id).and_then(|n| n.parent);
        while let Some((id, n)) = at.and_then(|id| Some((id, self.node(id)?))) {
            if n.widget.as_ref().is_some_and(|w| w.clips()) {
                seen = intersect(seen, n.place.rect.get());
            }
            (at, top) = (n.parent, id);
        }
        let float = self.room.is_some() && self.layers.iter().position(|l| l.root == top).is_some_and(|at| self.floats(at));
        intersect(seen, if float { self.everywhere() } else { self.window() })
    }

    fn ink_moves(&self) -> bool {
        self.ink.is_some_and(|(_, ink)| ink.step == Some(InkStep::Moving))
    }

    /// Next event of a component.
    pub fn poll(&mut self) -> Option<UiEvent> {
        self.events.pop_front()
    }

    // ----- layers -----

    /// Opens a layer above the screen; what happens in it is told to `owner`
    /// ([`Event::Layer`]), or comes out as events when there is none.
    pub fn open_layer(&mut self, widget: Box<dyn Widget>, how: Layer, owner: Option<NodeId>) -> NodeId {
        self.cancel();
        let root = self.insert(None, widget);
        let previous_focus = self.focus;
        self.layers.push(OpenLayer { root, owner, how, previous_focus, pending_focus: how.takes_focus });
        if how.takes_focus {
            // what is behind hears no more keys, even with nothing to focus here
            self.focus_on(None);
        }
        self.drop_tip();
        if how.modal {
            self.damage_all();
        }
        self.layout();
        root
    }

    /// Closes the layer with this root and those opened from it.
    pub fn close_layer(&mut self, root: NodeId) {
        let Some(at) = self.layers.iter().position(|l| l.root == root) else { return };
        let layer = self.layers.remove(at);
        if layer.how.modal {
            self.damage_all();
        } else {
            self.damage_tree(root);
        }
        while let Some(child) = self.layers.iter().find(|l| l.owner.is_some_and(|o| self.top_of(o) == root)).map(|l| l.root) {
            self.close_layer(child);
        }
        let had_focus = self.focus.map_or(layer.how.takes_focus, |f| self.top_of(f) == root);
        self.free_tree(root);
        if had_focus {
            let back = layer.previous_focus.filter(|f| self.node(*f).is_some());
            self.focus_on(back);
        }
        self.dirty_layout = true;
    }

    /// The root of the tree a node is in.
    fn top_of(&self, mut id: NodeId) -> NodeId {
        while let Some(parent) = self.node(id).and_then(|n| n.parent) {
            id = parent;
        }
        id
    }

    /// Closes the menus and lists that a press outside would close, and tells
    /// their owners. For when the window size changes or the input goes elsewhere.
    pub fn dismiss_light(&mut self) {
        while let Some(at) = self.layers.iter().rposition(|l| l.how.light) {
            self.dismiss(at);
        }
    }

    /// Closes a layer from outside and tells its owner.
    fn dismiss(&mut self, at: usize) {
        let Some(layer) = self.layers.get(at) else { return };
        let (owner, root) = (layer.owner, layer.root);
        self.close_layer(root);
        match owner {
            Some(owner) => {
                self.send(owner, Event::Layer(Action::Dismiss));
            }
            None => self.events.push_back(UiEvent { source: root, action: Action::Dismiss }),
        }
    }

    /// Says where layers may go, in window coordinates: the work area of the
    /// screen seen from the window, so a side may be negative. `None`, the
    /// default, is the window.
    ///
    /// It is for a window too small for its own popups, such as one that is a
    /// single control of another toolkit. With a room, the layers that are not
    /// modal and the tooltip belong each in a surface of its own
    /// ([`Ui::popups`]), which the host opens above everything. The pointer,
    /// the presses and the wheel over one of them come in window coordinates
    /// too, and a press outside of all closes the light ones.
    ///
    /// ```ignore
    /// ui.set_layer_room(Some(work_area));
    /// let changed = ui.take_damage(); // of the window and of the popups
    /// ui.paint_window(&mut target);
    /// for p in ui.popups() {
    ///     ui.paint_popup(p.root, &mut Offset { target: &mut popup, x: p.rect[0], y: p.rect[1] });
    /// }
    /// ```
    pub fn set_layer_room(&mut self, room: Option<Rect>) {
        if self.room != room {
            let other = self.room.is_some() != room.is_some();
            self.room = room;
            if other {
                // the layers go from one surface to another
                self.damage_all();
            }
            self.dirty_layout = true;
        }
    }

    /// A layer that is not in the window but in a surface of its own.
    fn floats(&self, layer: usize) -> bool {
        self.room.is_some() && !self.layers[layer].how.modal
    }

    fn popup_rect(&self, body: Rect) -> Rect {
        let r = intersect(inset(body, -self.env.spill()), self.everywhere());
        if is_empty(body) || is_empty(r) { [0; 4] } else { r }
    }

    /// The surfaces the host shows above the window, the last one on top; empty
    /// without a room. It is right after the damage was taken or something was
    /// painted, which do the pending layout. One that is empty is not listed.
    pub fn popups(&self) -> Vec<PopupLayer> {
        let layers = (0..self.layers.len()).filter(|i| self.floats(*i)).map(|i| {
            let l = &self.layers[i];
            (Some(l.root), self.rect(l.root), l.how.light, l.how.takes_focus)
        });
        let tip = self.room.and(self.tip).map(|_| (None, self.tip_shown, false, false));
        let all = layers.chain(tip).map(|(root, body, light, takes_focus)| PopupLayer { root, rect: self.popup_rect(body), body, light, takes_focus });
        all.filter(|p| !is_empty(p.rect)).collect()
    }

    /// Number of open layers.
    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    // ----- layout -----

    /// Changes the window size, in display pixels; light layers close.
    pub fn resize(&mut self, width: i32, height: i32) {
        if self.size != (width, height) {
            self.dismiss_light();
            self.size = (width, height);
            self.env.window = self.size;
            self.relayout();
        }
    }

    /// Size a component wants, at most `max` (a side may be `UNBOUNDED`), for a
    /// host that sizes its window by what is in it.
    pub fn measure(&mut self, id: NodeId, max: Extent) -> Extent {
        if self.node(id).is_none() {
            return (0, 0);
        }
        let (changes, moving) = (RefCell::default(), RefCell::default());
        let pass = &Pass { nodes: &self.nodes, run: self.run, changes: &changes, moving: &moving };
        let size = Measure { pass, env: &mut self.env, id }.child(id, max);
        // what a component notes while measuring is for the size it has
        self.dirty_layout = true;
        size
    }

    fn run_layout(&mut self) {
        self.dirty_layout = false;
        // 0 is of the nodes never placed
        self.run = self.run.wrapping_add(1).max(1);
        let pressed = self.ink.map_or([0; 4], |(id, _)| self.rect(id));
        let (window, spill) = (self.window(), self.env.spill());
        let changes = RefCell::new(core::mem::take(&mut self.changes));
        let moving = RefCell::new(core::mem::take(&mut self.moving));
        let pass = &Pass { nodes: &self.nodes, run: self.run, changes: &changes, moving: &moving };
        Arrange { m: Measure { pass, env: &mut self.env, id: self.root } }.place(self.root, window);
        for (i, l) in self.layers.iter().enumerate() {
            let area = if self.floats(i) { self.room.unwrap_or(window) } else { window };
            let (w, h) = (area[2] - area[0], area[3] - area[1]);
            let mut natural = |most: i32| {
                let (mw, mh) = Measure { pass, env: &mut self.env, id: l.root }.child(l.root, (w, most));
                (mw.min(w), mh.min(h))
            };
            let (mut mw, mut mh) = natural(h);
            // taller than both sides of what it opens from: it gets the larger
            // one, when it can be that short, so as not to cover it
            if let Anchor::Below { r, .. } = l.how.anchor
                && let room = (area[3] - r[3]).max(r[1] - area[1])
                && (1..mh).contains(&room)
            {
                let short = natural(room);
                if short.1 <= room {
                    (mw, mh) = short;
                }
            }
            let r = place_layer(l.how.anchor, (mw, mh), area, window, self.env.px(16));
            Arrange { m: Measure { pass, env: &mut self.env, id: l.root } }.place(l.root, r);
        }
        let mut moving = moving.into_inner();
        moving.retain(|id| self.node(*id).and_then(|n| n.widget.as_ref()).is_some_and(|w| w.animates()));
        self.moving = moving;
        let mut changes = changes.into_inner();
        // a parent may paint around its children: it is painted again with them
        for Change { id, old, whole } in changes.drain(..) {
            let Some(n) = self.node(id) else { continue };
            let (now, parent) = (if whole { n.place.bound.get() } else { n.place.rect.get() }, n.parent);
            if now != old {
                for r in [old, now] {
                    if !is_empty(r) {
                        self.damage_seen(id, inset(r, -spill));
                    }
                }
                // once for all its children, since it may look at each of them
                if let Some(parent) = parent
                    && self.node(parent).is_some_and(|n| n.place.around.replace(self.run) != self.run)
                {
                    self.damage_node(parent);
                }
            }
        }
        self.changes = changes;
        self.check_ink(pressed);
        self.cancel_dead();
        if self.tip.is_some_and(|(id, _)| !self.shown(id)) {
            self.drop_tip();
        }
        if let Some(focus) = self.focus
            && !self.shown(focus)
        {
            let above = self.closest(focus, |id, n| id != focus && self.shown(id) && n.widget.as_ref().is_some_and(|w| w.focusable()));
            self.focus_on(above);
        }
    }

    /// Visible, with all its ancestors, in the last layout.
    fn shown(&self, id: NodeId) -> bool {
        self.node(id).is_some() && self.closest(id, |_, n| !n.visible || is_empty(n.place.rect.get())).is_none()
    }

    /// Lays out if something changed.
    pub fn layout(&mut self) {
        if self.dirty_layout {
            self.run_layout();
            // what is under a pointer that stands still may be another thing
            let (x, y) = self.pointer;
            let over = if contains(self.everywhere(), x, y) { self.target_at(x, y).0 } else { None };
            if self.hot_for(over) != self.hot {
                self.hover(over);
            }
        }
        if let Some(at) = self.layers.iter().rposition(|l| l.pending_focus)
            && let Some(first) = self.focus_order(self.layers[at].root).first().copied()
        {
            self.layers[at].pending_focus = false;
            self.focus_on(Some(first));
        }
    }

    // ----- paint -----

    /// True when something must be painted again.
    pub fn needs_paint(&self) -> bool {
        self.dirty_layout || !self.damage.is_empty() || self.ink_moves() || (self.env.motion && self.moving.iter().any(|id| self.moves(*id)))
    }

    /// Paints the window, inside the target's clip. Everything counts as
    /// painted after it; a host that keeps the last image paints only the
    /// rectangles of [`Ui::take_damage`].
    pub fn paint(&mut self, t: &mut dyn Target) {
        self.layout();
        // what a part painted before this one found out stays to be painted
        let clip = t.clip();
        self.damage.retain(|d| intersect(*d, clip) != *d);
        self.surface = self.everywhere();
        self.paint_layers(t, |_, _| true);
        self.paint_tip(t);
    }

    /// Paints only what is in the window: the screen and the modal layers. The
    /// rest is painted with [`Ui::paint_popup`]. Nothing counts as painted
    /// after it: the host asks [`Ui::take_damage`] what to paint, of the window
    /// and of the popups at once.
    pub fn paint_window(&mut self, t: &mut dyn Target) {
        self.layout();
        self.surface = self.window();
        self.paint_layers(t, |ui, layer| layer.is_none_or(|i| !ui.floats(i)));
        if self.room.is_none() {
            self.paint_tip(t);
        }
    }

    /// Paints one of [`Ui::popups`], in window coordinates: with
    /// [`uui_scene::Offset`] its corner goes to the corner of its surface.
    /// Nothing is painted where it has nothing (beyond round corners, under a
    /// shadow), and one that has closed paints nothing.
    pub fn paint_popup(&mut self, root: Option<NodeId>, t: &mut dyn Target) {
        self.layout();
        let Some(root) = root else {
            self.surface = self.popup_rect(self.tip_shown);
            return self.paint_tip(t);
        };
        if let Some(at) = self.layers.iter().position(|l| l.root == root) {
            self.surface = self.popup_rect(self.rect(root));
            self.paint_layers(t, |_, layer| layer == Some(at));
        }
    }

    /// Paints the screen (`None`) and the layers that pass the test.
    fn paint_layers(&mut self, t: &mut dyn Target, test: impl Fn(&Ui, Option<usize>) -> bool) {
        let t = &mut Scaled { target: t, scale: self.env.scale() };
        let whole = t.clip();
        if test(self, None) {
            self.paint_node(t, self.root, State::NONE, Inherited::default());
        }
        for i in 0..self.layers.len() {
            if !test(self, Some(i)) {
                continue;
            }
            let layer = &self.layers[i];
            let root = layer.root;
            if layer.how.modal {
                self.env.part(t, Part::Common(crate::Common::Scrim), self.window(), State::NONE);
            }
            self.paint_node(t, root, State::NONE, Inherited::default());
            t.set_clip(whole);
        }
        t.set_clip(whole);
    }

    fn paint_node(&mut self, t: &mut dyn Target, id: NodeId, inherited: State, above: Inherited) {
        let Some(node) = self.nodes.get(id.index as usize) else { return };
        let (rect, outer) = (node.place.rect.get(), t.clip());
        if !node.visible || is_empty(rect) || is_empty(intersect(outer, inset(node.place.bound.get(), -self.env.spill()))) {
            return;
        }
        let Some(widget) = node.widget.as_ref() else { return };
        let mine = !is_empty(intersect(outer, inset(rect, -self.reach(id).out)));
        if !mine && widget.clips() {
            return;
        }
        let state = inherited
            .when(!node.enabled, State::DISABLED)
            .when(self.env.active, State::ACTIVE)
            .when(self.hot == Some(id) && self.captured.is_none_or(|c| c == id), State::HOT)
            .when(self.captured == Some(id) && self.hot == Some(id), State::PUSHED)
            .when(self.focus == Some(id) && self.show_focus, State::FOCUSED);
        let state = if state.has(State::DISABLED) { state.without(State::HOT).without(State::PUSHED) } else { state };
        let clips = widget.clips();
        let mut child_rects = Vec::new();
        if mine {
            child_rects = self.spare.pop().unwrap_or_default();
            child_rects.extend(node.children.iter().map(|c| self.rect(*c)));
        }
        let focused = self.focus == Some(id);
        let all = self.surface;
        let around = intersect(inset(rect, -self.env.spill()), all);
        let whole = intersect(around, outer) == around;
        if mine {
            let ink = self.ink.filter(|(n, k)| *n == id && k.area.is_none_or(|(_, r)| !is_empty(intersect(r, outer))));
            self.env.ink.set(ink.map(|(_, k)| LiveInk { step: None, ..k }));
            self.env.watch(rect);
            widget.paint(&mut Paint { target: t, env: &mut self.env, rect, child_rects: &child_rects, state, focused, inherited: above });
            // what was pressed took no ink, or is not there any more; when only
            // a part of it was painted, it may be in another part
            if let (Some((_, before)), Some(now)) = (ink, self.env.ink.take()) {
                let place = before.area.map_or(rect, |(_, r)| r);
                let over = (intersect(place, all) == intersect(place, outer)).then_some(InkStep::Done);
                // another rectangle of the same frame may have found it over
                self.ink = Some((id, LiveInk { step: now.step.or(over).or(before.step.filter(|s| *s == InkStep::Done)), ..now }));
            }
            let seen = self.env.reach();
            self.learn_reach(id, seen, whole);
        }
        if clips {
            t.set_clip(intersect(outer, rect));
        }
        if !is_empty(t.clip()) {
            let below = self.nodes[id.index as usize].widget.as_ref().map_or(above, |w| w.inherit(&self.env, state, above));
            for i in 0..self.nodes[id.index as usize].children.len() {
                let child = self.nodes[id.index as usize].children[i];
                let nested = self.nodes[id.index as usize].widget.as_ref().is_some_and(|w| w.card_under(&self.env, rect, child));
                self.paint_node(t, child, state.only(State::DISABLED.with(State::NESTED)).when(nested, State::NESTED), below);
            }
        }
        t.set_clip(outer);
        if mine && let Some(widget) = self.nodes[id.index as usize].widget.as_ref() {
            self.env.watch(rect);
            widget.paint_over(&mut Paint { target: t, env: &mut self.env, rect, child_rects: &child_rects, state, focused, inherited: above });
            let seen = self.env.reach();
            self.learn_reach(id, seen, whole);
        }
        self.give_back(child_rects);
    }

    /// Keeps the memory of a list for the next one.
    fn give_back(&mut self, mut list: Vec<Rect>) {
        if list.capacity() > 0 {
            list.clear();
            self.spare.push(list);
        }
    }

    /// Shows the tooltip under the pointer.
    fn show_tip(&mut self) {
        let Some(text) = self.tip.and_then(|(id, _)| self.node(id)).and_then(|n| n.widget.as_ref()).and_then(|w| w.tip()).map(String::from) else { return };
        let (w, h) = (self.env.width(TextRole::Small, &text) + 2 * self.env.px(8), self.env.line(TextRole::Small) + 2 * self.env.px(4));
        let at = Anchor::At(self.pointer.0 + self.env.px(4), self.pointer.1 + self.env.px(20));
        self.tip_shown = place_layer(at, (w, h), self.room.unwrap_or(self.window()), self.window(), 0);
        self.damage_rect(inset(self.tip_shown, -self.env.spill()));
    }

    fn paint_tip(&mut self, t: &mut dyn Target) {
        let t = &mut Scaled { target: t, scale: self.env.scale() };
        let r = self.tip_shown;
        let Some((id, _)) = self.tip.filter(|_| !is_empty(r)) else { return };
        let Some(text) = self.node(id).and_then(|n| n.widget.as_ref()).and_then(|w| w.tip()).map(String::from) else { return };
        let (part, whole) = (Part::Common(crate::Common::Tooltip), t.clip());
        self.env.part(t, part, r, State::NONE);
        let color = self.env.label(part, State::NONE);
        self.env.draw_text(t, TextRole::Small, &text, r, Align::Centre, color);
        t.set_clip(whole);
    }

    // ----- input -----

    /// Advances the clock. Call it before each input event and before painting:
    /// what an event starts (a blinking caret, a repeat, a ripple, the wait for
    /// a tooltip) counts from the last time given here.
    pub fn tick(&mut self, milliseconds: u32) {
        let before = self.env.clock;
        self.env.clock = milliseconds;
        if let Some((_, since)) = self.tip
            && before.wrapping_sub(since) < TIP_DELAY
            && milliseconds.wrapping_sub(since) >= TIP_DELAY
        {
            self.show_tip();
        }
        let mut due = Vec::new();
        self.waiting.retain(|id| {
            let Some(n) = self.nodes.get_mut(id.index as usize).filter(|n| n.generation == id.generation) else { return false };
            let now = n.wake.is_some_and(|w| milliseconds.wrapping_sub(w) < 1 << 31);
            if now {
                n.wake = None;
                due.push(*id);
            }
            n.wake.is_some()
        });
        due.sort_by_key(|id| id.index);
        for id in due {
            self.send(id, Event::Tick);
        }
    }

    /// When the next [`Ui::tick`] matters to a component or a tooltip, so that
    /// the host can sleep until then.
    pub fn next_wake(&self) -> Option<u32> {
        let tip = self.tip.map(|t| t.1.wrapping_add(TIP_DELAY)).filter(|t| t.wrapping_sub(self.env.clock) < 1 << 31);
        let now = self.env.clock;
        self.waiting.iter().filter_map(|id| self.node(*id)?.wake).chain(tip).min_by_key(|t| t.wrapping_sub(now).cast_signed())
    }

    /// The window became active or inactive.
    pub fn activate(&mut self, on: bool) {
        self.env.active = on;
        self.damage_all();
    }

    fn enabled(&self, id: NodeId) -> bool {
        let mut at = Some(id);
        while let Some(n) = at.and_then(|id| self.node(id)) {
            if !n.enabled || !n.visible {
                return false;
            }
            at = n.parent;
        }
        true
    }

    fn hit(&self, id: NodeId, x: i32, y: i32) -> Option<NodeId> {
        let node = self.node(id)?;
        if !contains(node.place.bound.get(), x, y) {
            return None;
        }
        let inside = contains(node.place.rect.get(), x, y);
        if !node.visible || (!inside && node.widget.as_ref().is_some_and(|w| w.clips())) {
            return None;
        }
        node.children.iter().rev().find_map(|c| self.hit(*c, x, y)).or(inside.then_some(id))
    }

    /// The node under a point, looking at the layers first, and the layer it
    /// is in. Nothing below a modal layer answers. Below a light layer, only
    /// other light layers and the widget that opened it do: a menu stays
    /// alive under its submenu, and a menu bar under its menu. What is in the
    /// window answers only there when popups may be beside it.
    fn target_at(&self, x: i32, y: i32) -> (Option<NodeId>, Option<usize>) {
        let mut opener = None;
        let inside = self.room.is_none() || contains(self.window(), x, y);
        for (i, l) in self.layers.iter().enumerate().rev() {
            if let Some(id) = self.hit(l.root, x, y).filter(|_| inside || self.floats(i)) {
                let open = l.how.light || opener.is_none_or(|o| self.is_within(id, o));
                return (open.then_some(id), Some(i));
            }
            if l.how.modal {
                return (None, Some(i));
            }
            if l.how.light {
                opener = Some(l.owner.unwrap_or(l.root));
            }
        }
        (self.hit(self.root, x, y).filter(|id| inside && opener.is_none_or(|o| self.is_within(*id, o))), None)
    }

    fn is_within(&self, id: NodeId, ancestor: NodeId) -> bool {
        self.closest(id, |i, _| i == ancestor).is_some()
    }

    /// The node or its nearest ancestor that passes the test.
    fn closest(&self, id: NodeId, test: impl Fn(NodeId, &Node) -> bool) -> Option<NodeId> {
        let mut at = Some(id);
        while let Some(id) = at {
            let n = self.node(id)?;
            if test(id, n) {
                return Some(id);
            }
            at = n.parent;
        }
        None
    }

    /// Sends an event to one node, without going up to its parents.
    pub fn send(&mut self, id: NodeId, event: Event) -> bool {
        self.with_widget(id, |widget, cx| widget.event(cx, event)).unwrap_or(false)
    }

    fn with_widget<R>(&mut self, id: NodeId, f: impl FnOnce(&mut dyn Widget, &mut EventCx<'_>) -> R) -> Option<R> {
        let (rect, size, reach) = (self.rect(id), self.size, self.reach(id));
        let mut widget = self.node_mut(id).and_then(|n| n.widget.take())?;
        let (mut out, mut requests, mut relayout, mut only) = (Vec::new(), Vec::new(), false, false);
        let (mut redraw, mut child_rects) = (self.spare.pop().unwrap_or_default(), self.spare.pop().unwrap_or_default());
        let children = &self.nodes[id.index as usize].children;
        child_rects.extend(children.iter().map(|c| self.rect(*c)));
        let result = f(
            &mut *widget,
            &mut EventCx {
                env: &mut self.env,
                id,
                rect,
                window: size,
                children,
                child_rects: &child_rects,
                out: &mut out,
                requests: &mut requests,
                redraw: &mut redraw,
                relayout: &mut relayout,
                only: &mut only,
                reach,
            },
        );
        if widget.animates() && !self.moving.contains(&id) {
            self.moving.push(id);
        }
        if let Some(n) = self.node_mut(id) {
            n.widget = Some(widget);
        }
        redraw.drain(..).for_each(|r| self.damage_seen(id, r));
        self.give_back(redraw);
        self.give_back(child_rects);
        if relayout {
            self.damage_whole(id);
            self.invalidate(id);
        } else if !out.is_empty() && !only {
            self.damage_change(id);
        }
        let layer = self.layer_of(id);
        // taken before the requests: one of them may close the layer
        let owner = layer.and_then(|at| self.layers.get(at)).and_then(|l| l.owner);
        for request in requests {
            match request {
                Request::Open(widget, inside, how) => {
                    let root = self.open_layer(widget, how, Some(id));
                    if let Some(inside) = inside {
                        self.insert(Some(root), inside);
                        self.layout();
                    }
                }
                Request::CloseLayer => {
                    if layer.is_some() {
                        self.close_layer(self.top_of(id));
                    }
                }
                Request::CloseOwned => {
                    if let Some(root) = self.layers.iter().find(|l| l.owner == Some(id)).map(|l| l.root) {
                        self.close_layer(root);
                    }
                }
                Request::TellOwned(event) => {
                    if let Some(root) = self.layers.iter().find(|l| l.owner == Some(id)).map(|l| l.root) {
                        self.send(root, event);
                    }
                }
                Request::Focus(id) => self.focus_on(Some(id)),
                Request::Wake(at) => {
                    if let Some(n) = self.node_mut(id)
                        && n.wake.replace(at).is_none()
                    {
                        self.waiting.push(id);
                    }
                }
                Request::Reveal(r) => self.reveal(id, r),
                Request::Copy(text) => self.copied = Some(text),
                Request::Paste => self.paste_to = Some(id),
                Request::DropInk | Request::NoInk => {
                    if self.ink.is_some_and(|(n, _)| n == id) {
                        self.drop_ink();
                    }
                    self.no_ink |= matches!(request, Request::NoInk);
                }
            }
        }
        // what happens in an owned layer is told to the owner
        for action in out {
            match owner {
                Some(owner) => {
                    self.send(owner, Event::Layer(action));
                }
                None => self.events.push_back(UiEvent { source: id, action }),
            }
        }
        Some(result)
    }

    /// Scrolls the ancestors of `id` until `r`, a rectangle inside it, shows.
    fn reveal(&mut self, id: NodeId, r: Rect) {
        let base = self.rect(id);
        let mut at = self.node(id).and_then(|n| n.parent);
        while let Some(parent) = at {
            // each scroll moves the node, so its place is read again
            self.layout();
            let now = self.rect(id);
            let (dx, dy) = (now[0] - base[0], now[1] - base[1]);
            self.send(parent, Event::Reveal([r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy]));
            at = self.node(parent).and_then(|n| n.parent);
        }
    }

    /// Text a component copied since the last call, for the host clipboard.
    pub fn take_copied(&mut self) -> Option<String> {
        self.copied.take()
    }

    /// True when a component asked for the clipboard; answer with [`Ui::paste`].
    pub fn wants_paste(&self) -> bool {
        self.paste_to.is_some()
    }

    /// Gives the clipboard text to the component that asked, or to the focus.
    pub fn paste(&mut self, text: &str) {
        if let Some(id) = self.paste_to.take().or(self.focus) {
            self.with_widget(id, |widget, cx| widget.paste(cx, text));
        }
    }

    /// Shape of the pointer where it is now.
    pub fn cursor(&self) -> Cursor {
        let (x, y) = self.pointer;
        let Some(id) = self.captured.or(self.target_at(x, y).0) else { return Cursor::Arrow };
        let mut at = Some(id);
        while let Some((id, n)) = at.and_then(|id| Some((id, self.node(id)?))) {
            let hot = self.hot == Some(id) && self.captured.is_none_or(|c| c == id);
            let state = if self.enabled(id) {
                State::NONE.when(hot, State::HOT).when(hot && self.captured == Some(id), State::PUSHED).when(self.focus == Some(id) && self.show_focus, State::FOCUSED)
            } else {
                State::DISABLED
            };
            if let Some(cursor) = n.widget.as_ref().and_then(|w| w.cursor_in(state, n.place.rect.get(), x, y)) {
                return cursor;
            }
            at = n.parent;
        }
        Cursor::Arrow
    }

    fn layer_of(&self, id: NodeId) -> Option<usize> {
        let top = self.top_of(id);
        self.layers.iter().position(|l| l.root == top)
    }

    /// Sends to `id` and then to its parents until one uses it.
    fn bubble(&mut self, id: NodeId, event: Event) -> Option<NodeId> {
        let mut at = Some(id);
        while let Some(id) = at {
            let parent = self.node(id)?.parent;
            if self.enabled(id) && self.send(id, event) {
                return Some(id);
            }
            at = parent;
        }
        None
    }

    /// Ends the capture; the node under the pointer, which could not be hot
    /// during it, is painted again too.
    fn release(&mut self) -> Option<NodeId> {
        let held = self.captured.take()?;
        self.damage_change(held);
        if let Some(hot) = self.hot {
            self.damage_change(hot);
        }
        Some(held)
    }

    /// Ends a press that will not see its button go up over it: the widget gets
    /// an [`Event::Up`] far from everything, so that it lets go without acting.
    fn cancel(&mut self) {
        self.release_ink();
        if let Some(id) = self.release() {
            self.send(id, Event::Up { x: AWAY, y: AWAY, inside: false });
        }
    }

    /// Cancels a press on what was disabled or hidden.
    /// Ends the press and the menus and lists of what cannot be used any more.
    fn cancel_dead(&mut self) {
        while let Some(at) = self.layers.iter().rposition(|l| l.how.light && l.owner.is_some_and(|o| !self.enabled(o))) {
            self.dismiss(at);
        }
        if self.captured.is_some_and(|id| !self.enabled(id) || !self.shown(id)) {
            self.cancel();
        }
    }

    fn set_hot(&mut self, hot: Option<NodeId>) {
        if self.hot == hot {
            return;
        }
        if let Some(old) = core::mem::replace(&mut self.hot, hot) {
            self.send(old, Event::Leave);
            self.damage_light(old);
        }
        if let Some(new) = hot {
            self.damage_light(new);
        }
    }

    /// The pointer came to a node or left it. A container does not light up:
    /// painting all of it again would be the slowest part of a hover.
    fn damage_light(&mut self, id: NodeId) {
        if self.node(id).and_then(|n| n.widget.as_ref()).is_some_and(|w| w.hoverable()) {
            self.damage_change(id);
        }
    }

    /// The node that lights up when the pointer is over another.
    fn hot_for(&self, over: Option<NodeId>) -> Option<NodeId> {
        over.map(|id| self.closest(id, |_, n| n.widget.as_ref().is_some_and(|w| w.hoverable())).unwrap_or(id))
    }

    /// Hot node and tooltip for what is under the pointer.
    fn hover(&mut self, over: Option<NodeId>) {
        self.set_hot(self.hot_for(over));
        let tip = over.and_then(|id| self.closest(id, |_, n| n.widget.as_ref().is_some_and(|w| w.tip().is_some())));
        if tip != self.tip.map(|t| t.0) {
            self.drop_tip();
            self.tip = tip.map(|id| (id, self.env.clock));
        }
    }

    /// The pointer moved.
    pub fn pointer_move(&mut self, x: i32, y: i32) {
        self.layout();
        self.pointer = (x, y);
        let over = self.target_at(x, y).0;
        self.hover(over);
        if let Some(id) = self.captured {
            self.send(id, Event::Move { x, y });
        } else if let Some(id) = over {
            self.bubble(id, Event::Move { x, y });
        }
    }

    /// The pointer left the window.
    pub fn pointer_leave(&mut self) {
        self.pointer = (AWAY, AWAY);
        self.hover(None);
    }

    /// A button went down.
    pub fn pointer_down(&mut self, x: i32, y: i32, count: u8, button: Button, mods: Mods) {
        if button == Button::Main {
            // the host did not tell that it went up: it was out of the window
            self.cancel();
        }
        self.pointer_move(x, y);
        self.drop_tip();
        self.set_show_focus(false);
        let (id, layer) = self.target_at(x, y);
        let opener = self.go_to(id, layer);
        let Some(id) = id.filter(|id| self.node(*id).is_some()) else { return };
        let layers = self.layers.len();
        self.no_ink = false;
        let used = self.bubble(id, Event::Down { x, y, count, button, mods });
        if button == Button::Main
            && let Some(used) = used
        {
            self.start_ink(used, Some((x, y)));
        }
        // only the main button drags: the host does not tell when another goes up
        if button == Button::Main && self.layers.len() <= layers {
            self.captured = used.filter(|u| self.node(*u).is_some());
            if let Some(id) = self.captured {
                self.damage_change(id);
                // during the capture nothing else is hot
                if let Some(hot) = self.hot.filter(|h| *h != id) {
                    self.damage_change(hot);
                }
            }
        }
        if opener && used.is_none() {
            self.dismiss(self.layers.len().wrapping_sub(1));
        }
    }

    /// What comes before pressing a node of a layer: closes the light layers
    /// above it, except that the widget that opened them decides by itself
    /// (answers true), and gives it the focus, since the press may open a layer
    /// that takes it.
    fn go_to(&mut self, id: Option<NodeId>, layer: Option<usize>) -> bool {
        let opener = id.is_some_and(|id| self.layers.last().is_some_and(|l| l.how.light && l.owner.is_some_and(|o| self.is_within(id, o))));
        while !opener && self.layers.last().is_some_and(|l| l.how.light) && (id.is_none() || layer.is_none_or(|l| self.layers.len() - 1 > l)) {
            self.dismiss(self.layers.len() - 1);
        }
        let focus = id.and_then(|id| self.closest(id, |_, n| n.widget.as_ref().is_some_and(|w| w.focusable())));
        if focus.is_some_and(|f| self.enabled(f)) {
            self.focus_on(focus);
        }
        opener
    }

    /// Main button up.
    pub fn pointer_up(&mut self, x: i32, y: i32) {
        self.pointer = (x, y);
        self.release_ink();
        if let Some(id) = self.release() {
            let inside = contains(self.rect(id), x, y);
            self.send(id, Event::Up { x, y, inside });
        }
        self.layout();
        let over = self.target_at(x, y).0;
        self.hover(over);
    }

    /// Wheel over a point; true when something used it, so that the host may
    /// scroll what is outside when nothing did.
    pub fn wheel(&mut self, x: i32, y: i32, dy: i32) -> bool {
        self.layout();
        let Some(used) = self.target_at(x, y).0.and_then(|id| self.bubble(id, Event::Wheel(dy))) else { return false };
        // the rows went from under the press it was showing
        if self.ink.is_some_and(|(n, _)| n == used) {
            self.drop_ink();
        }
        // something else is under the pointer
        self.pointer_move(x, y);
        true
    }

    /// Key down; true when something used it.
    pub fn key(&mut self, key: Key, mods: Mods) -> bool {
        self.key_down(key, mods, true)
    }

    /// Tab, for a host with other things to focus around this window: past the
    /// last component, or before the first, nothing has the focus and it
    /// answers false. [`Ui::key`] goes round instead.
    pub fn tab(&mut self, back: bool) -> bool {
        self.key_down(Key::Tab, Mods { shift: back, ..Mods::default() }, false)
    }

    fn key_down(&mut self, key: Key, mods: Mods, round: bool) -> bool {
        self.layout();
        self.set_show_focus(true);
        let top = self.layers.iter().rposition(|l| !l.how.is_message());
        let from = self.focus.unwrap_or(top.map_or(self.root, |at| self.layers[at].root));
        self.no_ink = false;
        if let Some(used) = self.bubble(from, Event::Key(key, mods)) {
            if matches!(key, Key::Enter | Key::Space) {
                self.start_ink(used, None);
            }
            return true;
        }
        match key {
            Key::Tab => self.move_focus(mods.shift, round) || round,
            Key::Escape => {
                let top = self.layers.iter().rposition(|l| !l.how.is_message()).filter(|at| self.layers[*at].how.light);
                top.into_iter().for_each(|at| self.dismiss(at));
                top.is_some()
            }
            _ => false,
        }
    }

    /// A typed character.
    pub fn type_char(&mut self, c: char) -> bool {
        self.focus.is_some_and(|id| self.bubble(id, Event::Text(c)).is_some())
    }

    /// The node with the focus.
    pub fn focus(&self) -> Option<NodeId> {
        self.focus
    }

    /// Moves the focus to a node, or away from all.
    pub fn focus_on(&mut self, id: Option<NodeId>) {
        if self.focus == id {
            return;
        }
        if let Some(at) = id.and_then(|id| self.layer_of(id))
            && self.layers[at].how.is_message()
            && self.focus.and_then(|f| self.layer_of(f)) != Some(at)
        {
            self.layers[at].previous_focus = self.focus;
        }
        if let Some(old) = core::mem::replace(&mut self.focus, id) {
            self.send(old, Event::Focus(false));
            self.damage_node(old);
        }
        if let Some(new) = id {
            self.send(new, Event::Focus(true));
            self.damage_node(new);
        }
    }

    /// The focus is marked only after the keyboard was used.
    fn set_show_focus(&mut self, on: bool) {
        if self.show_focus != on {
            self.show_focus = on;
            if let Some(id) = self.focus {
                self.damage_node(id);
            }
        }
    }

    /// Focusable nodes under a root, in Tab order.
    fn focus_order(&self, root: NodeId) -> Vec<NodeId> {
        let mut order = Vec::new();
        self.collect(root, &mut |ui, id| {
            if ui.node(id).and_then(|n| n.widget.as_ref()).is_some_and(|w| w.focusable()) {
                order.push(id);
            }
        });
        order
    }

    /// To the next or the previous component. At the end it goes round in a
    /// layer that holds the focus, or when `round`; otherwise it takes the focus
    /// away and answers false.
    fn move_focus(&mut self, back: bool, round: bool) -> bool {
        self.layout();
        let layer = self.layers.iter().rposition(|l| l.how.holds());
        let mut order = self.focus_order(layer.map_or(self.root, |at| self.layers[at].root));
        // then the messages that are not behind the layer that holds it
        for l in self.layers[layer.map_or(0, |at| at + 1)..].iter().filter(|l| l.how.is_message()) {
            order.append(&mut self.focus_order(l.root));
        }
        let at = self.focus.and_then(|f| order.iter().position(|o| *o == f));
        let end = at == if back { Some(0) } else { order.len().checked_sub(1) };
        if order.is_empty() || (end && !round && layer.is_none()) {
            self.focus_on(None);
            return false;
        }
        let next = match (at, back) {
            (None, false) => 0,
            (None, true) => order.len() - 1,
            (Some(i), false) => (i + 1) % order.len(),
            (Some(i), true) => (i + order.len() - 1) % order.len(),
        };
        self.focus_on(Some(order[next]));
        let r = self.rect(order[next]);
        self.reveal(order[next], r);
        true
    }

    /// Visits the visible and enabled nodes in order.
    fn collect(&self, id: NodeId, f: &mut dyn FnMut(&Ui, NodeId)) {
        let Some(n) = self.node(id) else { return };
        if !n.visible || !n.enabled || is_empty(n.place.rect.get()) {
            return;
        }
        f(self, id);
        for child in &n.children {
            self.collect(*child, f);
        }
    }

    /// The components Tab stops at, in order, those of the open layers last.
    pub fn tab_order(&mut self) -> Vec<NodeId> {
        self.layout();
        self.roots().into_iter().flat_map(|root| self.focus_order(root)).collect()
    }

    fn roots(&self) -> Vec<NodeId> {
        core::iter::once(self.root).chain(self.layers.iter().map(|l| l.root)).collect()
    }

    /// What shows of a rectangle of a component, which may be scrolled away or
    /// go past the window; empty when nothing does.
    pub fn visible_part(&self, id: NodeId, r: Rect) -> Rect {
        let seen = self.seen_of(id, r);
        if is_empty(seen) { [0; 4] } else { seen }
    }

    /// The nearest ancestor that cuts its children, such as one that scrolls:
    /// a component under it may be out of the window.
    pub fn clip_of(&self, id: NodeId) -> Option<NodeId> {
        self.closest(self.node(id)?.parent?, |_, n| n.widget.as_ref().is_some_and(|w| w.clips()))
    }

    /// The root of the layer a component opened: the list of a combo box, which
    /// has the active option while the field keeps the focus.
    pub fn owned_layer(&self, id: NodeId) -> Option<NodeId> {
        self.layers.iter().rfind(|l| l.owner == Some(id)).map(|l| l.root)
    }

    /// Accessibility data of the exposed nodes and items, in reading order.
    ///
    /// The tree adds what it knows: what is disabled, what is modal, and the
    /// tooltip as the description of a component without one. What is inside a
    /// button (a card pressed as a whole, the body of an expander) comes after
    /// it and not below it, because assistive technology reads a button as a
    /// single thing. A layer that holds the keyboard with nothing in it to focus
    /// is told as focused.
    pub fn access(&mut self) -> Vec<AccessNode> {
        self.layout();
        let holds = self.layers.iter().rfind(|l| l.how.holds()).map(|l| l.root).filter(|_| self.focus.is_none());
        let mut out = Vec::new();
        for root in self.roots() {
            let from = out.len();
            self.access_node(root, 0, false, &mut out);
            let modal = self.layers.iter().any(|l| l.root == root && l.how.modal);
            if let Some(first) = out.get_mut(from).filter(|_| modal) {
                first.access.modal = true;
            }
            if let Some(first) = out.get_mut(from).filter(|n| Some(n.id) == holds) {
                first.focused = true;
            }
        }
        out
    }

    fn access_node(&mut self, id: NodeId, depth: usize, disabled: bool, out: &mut Vec<AccessNode>) {
        let Some(n) = self.nodes.get(id.index as usize) else { return };
        if !n.visible || is_empty(n.place.rect.get()) {
            return;
        }
        let Some(widget) = n.widget.as_ref() else { return };
        let (rect, disabled, focused) = (n.place.rect.get(), disabled || !n.enabled, self.focus == Some(id));
        let mut access = widget.access_in(&self.env);
        if access.description.is_empty()
            && let Some(tip) = widget.tip().filter(|t| *t != access.name)
        {
            access.description = tip.into();
        }
        let mut next = depth;
        let from_content = access.role != Role::None && access.name.is_empty() && widget.named_by_content();
        let at = out.len();
        if access.role != Role::None {
            access.disabled |= disabled;
            let active = access.active_item;
            let single = access.role == Role::Button;
            out.push(AccessNode { id, item: None, depth, rect: widget.access_rect(&self.env, rect), focused, access });
            next += 1;
            for i in widget.access_items(&mut self.env, rect) {
                let mut access = i.access;
                access.disabled |= disabled;
                out.push(AccessNode { id, item: Some(i.index), depth: next + i.depth, rect: i.rect, focused: focused && active == Some(i.index), access });
            }
            next -= usize::from(single);
        }
        for c in self.children(id).to_vec() {
            self.access_node(c, next, disabled, out);
        }
        if from_content {
            let said = |n: &AccessNode| n.item.is_none() && matches!(n.access.role, Role::Text | Role::Heading);
            let inside = out.split_off(at + 1);
            let words: Vec<&str> = inside.iter().filter(|n| said(n)).map(|n| n.access.name.as_str()).collect();
            let access = &mut out[at].access;
            access.name = words.join(" ");
            if access.name.is_empty() {
                // an icon alone: the tooltip is its name
                access.name = core::mem::take(&mut access.description);
            }
            out.extend(inside.into_iter().filter(|n| !said(n)));
        }
    }

    /// Activates an item of [`Widget::access_items`] for assistive technology.
    /// Like a press, it gives the focus to the component, closes the menus
    /// above it, and does nothing below a modal layer.
    pub fn activate_item(&mut self, id: NodeId, index: usize) {
        if self.go_to_node(id) {
            self.send(id, Event::Item(index));
        }
    }

    /// Activates a whole component for assistive technology. One that paints
    /// its own items only gets the focus.
    pub fn activate_node(&mut self, id: NodeId) {
        if self.go_to_node(id) && !self.items_of(id).is_empty() {
            // the component may have something to do besides taking the focus
            self.send(id, Event::Access(None, AccessAction::Activate));
        } else {
            self.activate_item(id, 0);
        }
    }

    fn items_of(&mut self, id: NodeId) -> Vec<AccessItem> {
        let Some(n) = self.nodes.get(id.index as usize).filter(|n| n.generation == id.generation) else { return Vec::new() };
        n.widget.as_ref().map(|w| w.access_items(&mut self.env, n.place.rect.get())).unwrap_or_default()
    }

    /// Does what assistive technology asks, of a component or of one of its
    /// items; true when it was done. The component has the first word, with
    /// [`Event::Access`]. For one that does not answer, the tree focuses,
    /// activates and reveals; the rest is only the component's to do.
    ///
    /// Nothing happens in a component that is disabled, hidden or below a modal
    /// layer, nor in a disabled item. `Focus` scrolls to the component and shows
    /// the focus, as Tab does. `Reveal` does not move the focus; everything else does what the same
    /// thing done by hand does with it.
    pub fn access_do(&mut self, id: NodeId, item: Option<usize>, action: AccessAction) -> bool {
        self.layout();
        if !self.shown(id) {
            return false;
        }
        let passive = matches!(action, AccessAction::Focus | AccessAction::Reveal);
        if !passive && item.is_some_and(|i| self.items_of(id).iter().any(|a| a.index == i && a.access.disabled)) {
            return false;
        }
        if action != AccessAction::Reveal && !self.go_to_node(id) {
            return false;
        }
        let focused = self.focus == Some(id);
        if action == AccessAction::Focus && focused {
            self.set_show_focus(true);
            let r = self.rect(id);
            self.reveal(id, r);
        }
        if self.send(id, Event::Access(item, action)) {
            return true;
        }
        match action {
            AccessAction::Focus => item.is_none() && focused,
            AccessAction::Activate => {
                let items = item.is_none() && !self.items_of(id).is_empty();
                // a field, and what paints its own items, only takes the focus
                (!items && self.send(id, Event::Item(item.unwrap_or(0)))) || (item.is_none() && focused)
            }
            AccessAction::Reveal => {
                let r = match item {
                    Some(item) => self.items_of(id).into_iter().find(|i| i.index == item).map(|i| i.rect),
                    None => Some(self.rect(id)),
                };
                r.is_some_and(|r| {
                    self.reveal(id, r);
                    true
                })
            }
            _ => false,
        }
    }

    /// Puts a text in place of what a field has, as if it had been selected and
    /// pasted; false in a component that does not take one, or not this one.
    pub fn access_write(&mut self, id: NodeId, text: &str) -> bool {
        let access = |ui: &Ui| ui.node(id).and_then(|n| n.widget.as_ref()).map(|w| w.access_in(&ui.env));
        let Some(Access { value: Some(old), read_only: false, .. }) = access(self) else { return false };
        if self.access_text(id).is_none() || !self.access_do(id, None, AccessAction::Select(0, old.len())) {
            return false;
        }
        self.with_widget(id, |widget, cx| widget.paste(cx, text));
        // of a password there is only how long it is
        access(self).is_some_and(|a| a.password || a.value.is_some_and(|v| v == text || v != old))
    }

    /// The text of a field, with its caret; `None` in a component without one.
    pub fn access_text(&mut self, id: NodeId) -> Option<AccessText> {
        self.layout();
        let n = self.nodes.get(id.index as usize).filter(|n| n.generation == id.generation)?;
        n.widget.as_ref()?.access_text(&mut self.env, n.place.rect.get())
    }

    fn go_to_node(&mut self, id: NodeId) -> bool {
        self.layout();
        let layer = self.layer_of(id);
        if !self.shown(id) || !self.enabled(id) || self.layers.iter().skip(layer.map_or(0, |l| l + 1)).any(|l| l.how.modal) {
            return false;
        }
        self.go_to(Some(id), layer);
        self.node(id).is_some()
    }
}

/// The smallest rectangle around two.
fn join(a: Rect, b: Rect) -> Rect {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

fn moved(r: Rect, by: (i32, i32)) -> Rect {
    [r[0] + by.0, r[1] + by.1, r[2] + by.0, r[3] + by.1]
}

/// Where a cancelled press ends: outside of everything.
const AWAY: i32 = -(1 << 20);

/// How long the pointer rests before a tooltip, in milliseconds.
const TIP_DELAY: u32 = 600;

/// Where a layer goes, inside `area`: the window, or the room of the layers,
/// where what is told from the window still is. `margin` is what a snackbar
/// keeps from the bottom.
fn place_layer(anchor: Anchor, (mut w, h): Extent, area: Rect, window: Rect, margin: i32) -> Rect {
    let (x, y) = match anchor {
        Anchor::Below { r, match_width } => {
            if match_width {
                w = w.max(r[2] - r[0]);
            }
            (r[0], if r[3] + h > area[3] && r[1] - h >= area[1] { r[1] - h } else { r[3] })
        }
        Anchor::Beside(r) => (if r[2] + w > area[2] && r[0] - w >= area[0] { r[0] - w } else { r[2] }, r[1]),
        Anchor::Centre => (mid(window[0], window[2], w), mid(window[1], window[3], h)),
        Anchor::Bottom => (mid(window[0], window[2], w), window[3] - h - margin),
        Anchor::LeftEdge => return [window[0], window[1], window[0] + w, window[3]],
        Anchor::At(x, y) => (x, y),
    };
    let (x, y) = (x.min(area[2] - w).max(area[0]), y.min(area[3] - h).max(area[1]));
    [x, y, x + w, y + h]
}

/// Measuring pass.
pub struct Measure<'a> {
    pass: &'a Pass<'a>,
    /// Themes and text.
    pub env: &'a mut Env,
    id: NodeId,
}

impl<'a> Measure<'a> {
    /// Visible children of the widget being measured.
    pub fn children(&self) -> Vec<NodeId> {
        self.kids().collect()
    }

    /// The same without a list, which costs memory: they are not borrowed from
    /// here, so each can be measured or placed on the way.
    pub fn kids(&self) -> impl Iterator<Item = NodeId> + use<'a> {
        let nodes: &'a [Node] = self.pass.nodes;
        nodes[self.id.index as usize].children.iter().copied().filter(|c| nodes[c.index as usize].visible)
    }

    /// A child, when it has this type: a container reads how it is to be placed.
    pub fn widget<W: Widget>(&self, id: NodeId) -> Option<&'a W> {
        let widget: &'a dyn Any = &**self.pass.nodes[id.index as usize].widget.as_ref()?;
        widget.downcast_ref()
    }

    /// The same pass over another node, to look at what is under a child.
    pub fn at(&mut self, id: NodeId) -> Measure<'_> {
        Measure { pass: self.pass, env: self.env, id }
    }

    /// Size a child wants.
    pub fn child(&mut self, id: NodeId, max: Extent) -> Extent {
        let node: &'a Node = &self.pass.nodes[id.index as usize];
        if let Some(size) = node.place.size(max) {
            return size;
        }
        let Some(widget) = node.widget.as_ref() else { return (0, 0) };
        // what it notes while measuring may be for another size than it has: it
        // is arranged again, and so is all from it to who asks, who may not be
        // its parent
        node.place.arranged.set(false);
        self.pass.nodes[self.id.index as usize].place.arranged.set(false);
        let mut between = node.parent.filter(|p| *p != self.id);
        while let Some(id) = between {
            let n = &self.pass.nodes[id.index as usize];
            n.place.arranged.set(false);
            between = n.parent.filter(|p| *p != self.id);
        }
        let size = widget.measure(&mut Measure { pass: self.pass, env: self.env, id }, max);
        node.place.keep(max, size);
        size
    }

    /// What a child answers to [`Widget::joins_caption`].
    pub fn joins_caption(&self, id: NodeId) -> bool {
        self.pass.nodes[id.index as usize].widget.as_ref().is_some_and(|w| w.joins_caption(self.env))
    }

    /// Share of the free space a child takes.
    pub fn grow(&self, id: NodeId) -> i32 {
        i32::from(self.pass.nodes[id.index as usize].grow)
    }

    /// A measure of the theme.
    pub fn size(&self, size: Size) -> i32 {
        self.env.size(size)
    }

    /// Logical pixels in display pixels: a size, a gap or a padding.
    pub fn px(&self, v: i32) -> i32 {
        self.env.px(v)
    }
}

/// Placing pass.
pub struct Arrange<'a> {
    m: Measure<'a>,
}

impl<'a> core::ops::Deref for Arrange<'a> {
    type Target = Measure<'a>;
    fn deref(&self) -> &Measure<'a> {
        &self.m
    }
}

impl core::ops::DerefMut for Arrange<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.m
    }
}

impl Arrange<'_> {
    /// The next [`Arrange::place`] of a child arranges what is inside it even in
    /// the size it had: its parent told it something else that counts.
    pub fn arrange_again(&mut self, id: NodeId) {
        self.m.pass.nodes[id.index as usize].place.arranged.set(false);
    }

    /// Gives a child its rectangle. A child that is not placed, or gets an
    /// empty rectangle, is hidden with everything under it: no paint, no
    /// input, no Tab stop, no accessibility data.
    pub fn place(&mut self, id: NodeId, r: Rect) {
        let pass = self.m.pass;
        let node = &pass.nodes[id.index as usize];
        let p = &node.place;
        p.placed.set(pass.run);
        let old = p.rect.replace(r);
        let same = (old[2] - old[0], old[3] - old[1]) == (r[2] - r[0], r[3] - r[1]);
        if same && p.arranged.get() && p.caption.get() == self.m.env.joined_caption {
            if old != r {
                let (by, bound) = ((r[0] - old[0], r[1] - old[1]), p.bound.get());
                pass.note(id, bound, true);
                p.bound.set(moved(bound, by));
                pass.shift(id, by);
            }
            return;
        }
        if old != r && p.noted.replace(pass.run) != pass.run {
            pass.note(id, old, false);
        }
        let Some(widget) = node.widget.as_ref() else { return };
        p.caption.set(self.m.env.joined_caption);
        p.spread.set(true);
        widget.arrange(&mut Arrange { m: Measure { pass, env: self.m.env, id } }, r);
        p.arranged.set(true);
        if widget.animates() && !pass.moving.borrow().contains(&id) {
            pass.moving.borrow_mut().push(id);
        }
        // a child its parent did not place, or placed in nothing, is hidden
        let (mut bound, cuts) = (r, widget.clips());
        for child in &node.children {
            let c = &pass.nodes[child.index as usize].place;
            if c.placed.get() != pass.run {
                if !is_empty(c.bound.get()) {
                    pass.note(*child, c.bound.get(), true);
                }
                pass.hide(*child);
            } else if !cuts && !is_empty(c.bound.get()) {
                bound = join(bound, c.bound.get());
            }
        }
        let bound = if is_empty(r) { [0; 4] } else { bound };
        let before = p.bound.replace(bound);
        // in the same place, but what goes out of it is cut now, or was
        if old == r && before != bound {
            pass.note(id, before, true);
        }
    }
}

/// Painting pass.
pub struct Paint<'a> {
    /// Where to paint.
    pub target: &'a mut dyn Target,
    /// Themes and text.
    pub env: &'a mut Env,
    /// Rectangle of the widget.
    pub rect: Rect,
    /// Rectangles of its children.
    pub child_rects: &'a [Rect],
    /// Hot, pushed, focused (when it is to be shown), disabled, active.
    pub state: State,
    /// It has the focus, shown or not (a field shows its caret).
    pub focused: bool,
    /// What the components above it give.
    pub inherited: Inherited,
}

impl Paint<'_> {
    /// Paints a part of the theme.
    pub fn part(&mut self, part: Part, r: Rect, state: State) {
        self.env.part(self.target, part, r, state);
    }

    /// Tells that the component paints up to the edges of `r` by itself, with no
    /// part of the theme. What leaves its rectangle is painted again with it, as
    /// far as [`Env::spill`]; tell what it reaches in any state.
    pub fn reaches(&mut self, r: Rect) {
        self.env.note_extent(r, self.target.clip());
    }

    /// Paints a part of the common components.
    pub fn common(&mut self, part: crate::Common, r: Rect, state: State) {
        self.part(Part::Common(part), r, state);
    }

    /// Runs `paint` with a target that paints only inside `clips`, which do not
    /// overlap, as those of [`crate::corner_clips`].
    pub fn in_clips(&mut self, clips: &[Rect], paint: impl FnOnce(&mut Paint<'_>)) {
        let mut target = Cut { target: self.target, clips };
        paint(&mut Paint { target: &mut target, env: self.env, rect: self.rect, child_rects: self.child_rects, state: self.state, focused: self.focused, inherited: self.inherited });
    }

    /// Paints a part only when the theme has its own drawing for it; false when
    /// it does not, and the component draws an icon instead.
    pub fn try_part(&mut self, part: Part, r: Rect, state: State) -> bool {
        let style = &*self.env.style;
        let drawn = !matches!(part, Part::Common(c) if !style.draws(c)) && style.draw(self.target, part, r, state, style.default_colors()) == Drawn::Done;
        if drawn {
            self.env.note_reach(style, part, r, self.target.clip());
        }
        drawn
    }

    /// Draws one line of text, its capitals centred vertically in `r`.
    pub fn text(&mut self, role: TextRole, text: &str, r: Rect, align: Align, color: crate::Rgb) {
        self.env.draw_text(self.target, role, text, r, align, color);
    }

    /// A measure of the theme.
    pub fn size(&self, size: Size) -> i32 {
        self.env.size(size)
    }

    /// Logical pixels in display pixels: a size, a gap or a padding.
    pub fn px(&self, v: i32) -> i32 {
        self.env.px(v)
    }

    /// A semantic colour of the theme.
    pub fn color(&self, role: crate::ColorRole) -> crate::Rgb {
        self.env.style.color(role)
    }

    /// Colour of the label of a part, for icons.
    pub fn label(&self, part: crate::Common, state: State) -> crate::Rgb {
        self.env.label(Part::Common(part), state)
    }

    /// Draws the label of a part in the theme's look: colour, emboss, and the
    /// shift of a pushed part.
    pub fn label_text(&mut self, role: TextRole, part: crate::Common, state: State, text: &str, r: Rect, align: Align) {
        self.env.label_text(self.target, role, Part::Common(part), state, text, r, align);
    }
}

/// What a widget can do while handling an event.
pub struct EventCx<'a> {
    /// Themes and text.
    pub env: &'a mut Env,
    /// The widget.
    pub id: NodeId,
    /// Its rectangle.
    pub rect: Rect,
    /// Size of the window.
    pub window: Extent,
    /// Its children.
    pub children: &'a [NodeId],
    /// Their rectangles.
    pub child_rects: &'a [Rect],
    out: &'a mut Vec<Action>,
    requests: &'a mut Vec<Request>,
    redraw: &'a mut Vec<Rect>,
    relayout: &'a mut bool,
    only: &'a mut bool,
    reach: Reach,
}

impl EventCx<'_> {
    /// Tells the app, or the owner of the layer, what happened.
    pub fn emit(&mut self, action: Action) {
        self.out.push(action);
    }

    /// Asks for a new paint of the widget.
    pub fn redraw(&mut self) {
        self.redraw.push(inset(self.rect, -self.reach.out));
    }

    /// How far an item of this widget may paint outside its own rectangle: the
    /// margin to ask with [`EventCx::redraw_in`].
    pub fn spill(&self) -> i32 {
        self.reach.item
    }

    /// Asks for a new paint of a part of the widget: an item of a list, a
    /// caret. Cheaper than [`EventCx::redraw`] on old machines.
    pub fn redraw_in(&mut self, r: Rect) {
        self.redraw.push(inset(r, -self.env.px(2)));
    }

    /// The same, when it is all that changed: the actions emitted in this event
    /// do not ask for the paint of the whole widget.
    pub fn redraw_only(&mut self, r: Rect) {
        self.redraw_in(r);
        *self.only = true;
    }

    /// Asks for a new layout and paint.
    pub fn relayout(&mut self) {
        *self.relayout = true;
    }

    /// Opens a layer owned by this widget.
    pub fn open(&mut self, widget: impl Widget, how: Layer) {
        self.requests.push(Request::Open(Box::new(widget), None, how));
    }

    /// The same, with a component inside the one of the layer.
    pub fn open_with(&mut self, widget: impl Widget, inside: impl Widget, how: Layer) {
        self.requests.push(Request::Open(Box::new(widget), Some(Box::new(inside)), how));
    }

    /// Closes the layer this widget lives in. Actions emitted in the same event
    /// still reach the owner.
    pub fn close(&mut self) {
        self.requests.push(Request::CloseLayer);
    }

    /// Closes the layer this widget opened.
    pub fn close_owned(&mut self) {
        self.requests.push(Request::CloseOwned);
    }

    /// Sends an event to the widget of the layer this one opened: the keys of a
    /// field that keeps the focus while its list is open.
    pub fn tell_owned(&mut self, event: Event) {
        self.requests.push(Request::TellOwned(event));
    }

    /// Ends the ripple of the last press of this widget: what it was over moved
    /// or is another thing.
    pub fn drop_ink(&mut self) {
        self.requests.push(Request::DropInk);
    }

    /// The press being handled is not on something that shows it: the edge of a
    /// column, the space after the last one.
    pub fn no_ink(&mut self) {
        self.requests.push(Request::NoInk);
    }

    /// Asks for [`Event::Tick`] when the clock (`env.clock`) gets to a time;
    /// it replaces the previous request of this widget.
    pub fn wake_at(&mut self, milliseconds: u32) {
        self.requests.push(Request::Wake(milliseconds));
    }

    /// Asks the scrolling ancestors to show a rectangle of this widget.
    pub fn reveal(&mut self, r: Rect) {
        self.requests.push(Request::Reveal(r));
    }

    /// Puts text in the host clipboard.
    pub fn copy(&mut self, text: String) {
        self.requests.push(Request::Copy(text));
    }

    /// Asks for the clipboard text; it comes in [`Widget::paste`].
    pub fn request_paste(&mut self) {
        self.requests.push(Request::Paste);
    }

    /// Moves the focus.
    pub fn focus(&mut self, id: NodeId) {
        self.requests.push(Request::Focus(id));
    }

    /// A measure of the theme.
    pub fn size(&self, size: Size) -> i32 {
        self.env.size(size)
    }

    /// Logical pixels in display pixels: a size, a gap or a padding.
    pub fn px(&self, v: i32) -> i32 {
        self.env.px(v)
    }
}
