// SPDX-License-Identifier: MPL-2.0

//! The tree, the passes over it and the input routing.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::Any;

use crate::shape::{contains, intersect, is_empty};
use crate::{Access, AccessItem, AccessNode, Action, Align, Button, Cursor, Drawn, Env, Event, Extent, Key, Mods, Part, Rect, Role, State, Style, Target, TextRole, UiEvent};

/// Identifies a node; a removed node's id never becomes valid again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId {
    index: u32,
    generation: u32,
}

/// A component or a container: behaviour and state, no pixels of its own.
pub trait Widget: Any {
    /// Size it wants, at most `max` (a side may be `UNBOUNDED`).
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent;

    /// Places the children inside `r` with [`Arrange::place`]. By default each
    /// child takes the whole rectangle.
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for i in 0..cx.children().len() {
            let child = cx.children()[i];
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

    /// Receives the text asked with [`EventCx::request_paste`].
    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        let _ = (cx, text);
    }

    /// Its pixels change all the time (progress with no known end). For a
    /// change that ends, use [`EventCx::wake_at`].
    fn animates(&self) -> bool {
        false
    }

    /// Children are cut at its rectangle.
    fn clips(&self) -> bool {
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

    /// Items it paints by itself, one level below it: rows, tabs, menu items.
    /// A virtualized component gives only the visible ones, with
    /// [`Access::position`].
    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let _ = (env, r);
        Vec::new()
    }
}

struct Node {
    generation: u32,
    /// Taken out while it handles an event.
    widget: Option<Box<dyn Widget>>,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    rect: Rect,
    grow: u16,
    enabled: bool,
    visible: bool,
    wake: Option<u32>,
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
    /// Moves the focus into it.
    pub takes_focus: bool,
}

struct OpenLayer {
    root: NodeId,
    owner: Option<NodeId>,
    how: Layer,
    previous_focus: Option<NodeId>,
    /// Waiting for a focusable node: the app may add children after opening.
    pending_focus: bool,
}

enum Request {
    Open(Box<dyn Widget>, Layer),
    CloseLayer,
    CloseOwned,
    Focus(NodeId),
    Wake(u32),
    Reveal(Rect),
    Copy(String),
    Paste,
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
    dirty_layout: bool,
    dirty: bool,
    focus: Option<NodeId>,
    show_focus: bool,
    hot: Option<NodeId>,
    captured: Option<NodeId>,
    pointer: (i32, i32),
    tip: Option<(NodeId, u32)>,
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
            dirty_layout: true,
            dirty: true,
            focus: None,
            show_focus: false,
            hot: None,
            captured: None,
            pointer: (-1, -1),
            tip: None,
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
        let node = Node { generation: 0, widget: Some(widget), parent, children: Vec::new(), rect: [0; 4], grow: 0, enabled: true, visible: true, wake: None };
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
        self.relayout();
        id
    }

    /// Adds a component as the last child of `parent`.
    pub fn add(&mut self, parent: NodeId, widget: impl Widget) -> NodeId {
        self.insert(Some(parent), Box::new(widget))
    }

    /// Removes a component and everything under it. When the focus was there,
    /// it goes to the next component in Tab order, or to the previous one.
    pub fn remove(&mut self, id: NodeId) {
        self.remove_all(&[id]);
    }

    fn remove_all(&mut self, ids: &[NodeId]) {
        let heir = self.heir(ids);
        for &id in ids {
            if let Some(parent) = self.node(id).and_then(|n| n.parent)
                && let Some(p) = self.node_mut(parent)
            {
                p.children.retain(|c| *c != id);
            }
            self.free_tree(id);
        }
        // popups of a removed component go with it
        while let Some(orphan) = self.layers.iter().find(|l| l.owner.is_some_and(|o| self.node(o).is_none())).map(|l| l.root) {
            self.close_layer(orphan);
        }
        self.relayout();
        if heir.is_some() {
            self.focus_on(heir);
        }
    }

    /// Who gets the focus when it is in one of the components to be removed.
    fn heir(&mut self, gone: &[NodeId]) -> Option<NodeId> {
        let inside = |ui: &Ui, id| gone.iter().any(|g| ui.is_within(id, *g));
        let focus = self.focus.filter(|f| inside(self, *f))?;
        self.layout();
        let order = self.focus_order(self.top_of(focus));
        let (before, after) = order.split_at(order.iter().position(|o| *o == focus)?);
        after.iter().chain(before.iter().rev()).copied().find(|id| !inside(self, *id))
    }

    /// Removes the children of a component.
    pub fn clear(&mut self, id: NodeId) {
        let children = self.children(id).to_vec();
        self.remove_all(&children);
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

    /// The component, to be changed; the layout is redone.
    pub fn get_mut<W: Widget>(&mut self, id: NodeId) -> Option<&mut W> {
        self.relayout();
        let widget: &mut dyn Any = &mut **self.node_mut(id)?.widget.as_mut()?;
        widget.downcast_mut()
    }

    /// Rectangle of a node after the last layout.
    pub fn rect(&self, id: NodeId) -> Rect {
        self.node(id).map_or([0; 4], |n| n.rect)
    }

    /// Share of the free space a node takes in a [`crate::Flex`].
    pub fn set_grow(&mut self, id: NodeId, grow: u16) {
        if let Some(n) = self.node_mut(id) {
            n.grow = grow;
        }
        self.relayout();
    }

    /// Enables or disables a node and everything under it.
    pub fn set_enabled(&mut self, id: NodeId, on: bool) {
        if let Some(n) = self.node_mut(id) {
            n.enabled = on;
        }
        self.dirty = true;
    }

    /// Shows or hides a node; hidden, it takes no space.
    pub fn set_visible(&mut self, id: NodeId, on: bool) {
        if let Some(n) = self.node_mut(id) {
            n.visible = on;
        }
        self.relayout();
    }

    /// Replaces the themes. Light layers close: their anchors move.
    pub fn set_styles(&mut self, style: Box<dyn Style>, frame: Box<dyn Style>) {
        self.dismiss_light();
        self.env.set_styles(style, frame);
        self.relayout();
    }

    /// Asks for a new layout and paint.
    pub fn relayout(&mut self) {
        self.dirty_layout = true;
        self.dirty = true;
    }

    /// Next event of a component.
    pub fn poll(&mut self) -> Option<UiEvent> {
        self.events.pop_front()
    }

    // ----- layers -----

    /// Opens a layer above the screen; what happens in it is told to `owner`
    /// ([`Event::Layer`]), or comes out as events when there is none.
    pub fn open_layer(&mut self, widget: Box<dyn Widget>, how: Layer, owner: Option<NodeId>) -> NodeId {
        let root = self.insert(None, widget);
        let previous_focus = self.focus;
        self.layers.push(OpenLayer { root, owner, how, previous_focus, pending_focus: how.takes_focus });
        self.captured = None;
        self.tip = None;
        self.layout();
        root
    }

    /// Closes the layer with this root and those opened from it.
    pub fn close_layer(&mut self, root: NodeId) {
        let Some(at) = self.layers.iter().position(|l| l.root == root) else { return };
        let layer = self.layers.remove(at);
        while let Some(child) = self.layers.iter().find(|l| l.owner.is_some_and(|o| self.top_of(o) == root)).map(|l| l.root) {
            self.close_layer(child);
        }
        let had_focus = self.focus.is_none_or(|f| self.top_of(f) == root);
        self.free_tree(root);
        if layer.how.takes_focus && had_focus {
            let back = layer.previous_focus.filter(|f| self.node(*f).is_some());
            self.focus_on(back);
        }
        self.relayout();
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

    /// Number of open layers.
    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    // ----- layout -----

    /// Changes the window size; light layers close.
    pub fn resize(&mut self, width: i32, height: i32) {
        if self.size != (width, height) {
            self.dismiss_light();
            self.size = (width, height);
            self.relayout();
        }
    }

    fn run_layout(&mut self) {
        self.dirty_layout = false;
        let (w, h) = self.size;
        let mut places = alloc::vec![(self.root, [0, 0, w, h])];
        for l in &self.layers {
            let (mw, mh) = Measure { nodes: &self.nodes, env: &mut self.env, id: l.root }.child(l.root, (w, h));
            let (mw, mh) = (mw.min(w), mh.min(h));
            places.push((l.root, place_layer(l.how.anchor, (mw, mh), (w, h))));
        }
        let mut rects = Vec::new();
        for (id, r) in places {
            Arrange { m: Measure { nodes: &self.nodes, env: &mut self.env, id }, rects: &mut rects }.place(id, r);
        }
        // a child its parent did not place, or placed in nothing, is hidden
        self.nodes.iter_mut().for_each(|n| n.rect = [0; 4]);
        for (id, r) in rects {
            if let Some(n) = self.node_mut(id) {
                n.rect = r;
            }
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
        self.node(id).is_some() && self.closest(id, |_, n| !n.visible || is_empty(n.rect)).is_none()
    }

    /// Lays out if something changed.
    pub fn layout(&mut self) {
        if self.dirty_layout {
            self.run_layout();
        }
        if let Some(at) = self.layers.iter().rposition(|l| l.pending_focus)
            && let Some(first) = self.focus_order(self.layers[at].root).first().copied()
        {
            self.layers[at].pending_focus = false;
            self.focus_on(Some(first));
        }
    }

    // ----- paint -----

    /// True when the window must be painted again.
    pub fn needs_paint(&self) -> bool {
        self.dirty || (self.env.motion && self.nodes.iter().any(|n| n.visible && n.widget.as_ref().is_some_and(|w| w.animates())))
    }

    /// Paints the window, inside the target's clip.
    pub fn paint(&mut self, t: &mut dyn Target) {
        self.layout();
        self.dirty = false;
        let whole = t.clip();
        self.paint_node(t, self.root, State::NONE);
        for i in 0..self.layers.len() {
            let layer = &self.layers[i];
            let root = layer.root;
            if layer.how.modal {
                self.env.part(t, Part::Common(crate::Common::Scrim), [0, 0, self.size.0, self.size.1], State::NONE);
            }
            self.paint_node(t, root, State::NONE);
            t.set_clip(whole);
        }
        self.paint_tip(t);
        t.set_clip(whole);
    }

    fn paint_node(&mut self, t: &mut dyn Target, id: NodeId, inherited: State) {
        let Some(node) = self.nodes.get(id.index as usize) else { return };
        if !node.visible || is_empty(node.rect) {
            return;
        }
        let Some(widget) = node.widget.as_ref() else { return };
        let outer = t.clip();
        let state = inherited
            .when(!node.enabled, State::DISABLED)
            .when(self.env.active, State::ACTIVE)
            .when(self.hot == Some(id) && self.captured.is_none_or(|c| c == id), State::HOT)
            .when(self.captured == Some(id) && self.hot == Some(id), State::PUSHED)
            .when(self.focus == Some(id) && self.show_focus, State::FOCUSED);
        let state = if state.has(State::DISABLED) { state.without(State::HOT).without(State::PUSHED) } else { state };
        let rect = node.rect;
        let clips = widget.clips();
        let child_rects: Vec<Rect> = node.children.iter().map(|c| self.rect(*c)).collect();
        let focused = self.focus == Some(id);
        widget.paint(&mut Paint { target: t, env: &mut self.env, rect, child_rects: &child_rects, state, focused });
        if clips {
            t.set_clip(intersect(outer, rect));
        }
        if !is_empty(t.clip()) {
            for i in 0..self.nodes[id.index as usize].children.len() {
                let child = self.nodes[id.index as usize].children[i];
                self.paint_node(t, child, State::NONE.when(state.has(State::DISABLED), State::DISABLED));
            }
        }
        t.set_clip(outer);
        if let Some(widget) = self.nodes[id.index as usize].widget.as_ref() {
            widget.paint_over(&mut Paint { target: t, env: &mut self.env, rect, child_rects: &child_rects, state, focused });
        }
    }

    fn paint_tip(&mut self, t: &mut dyn Target) {
        let Some((id, since)) = self.tip else { return };
        if self.env.clock.wrapping_sub(since) < TIP_DELAY {
            return;
        }
        let Some(text) = self.node(id).and_then(|n| n.widget.as_ref()).and_then(|w| w.tip()).map(String::from) else { return };
        let (w, h) = (self.env.width(TextRole::Small, &text) + 16, self.env.line(TextRole::Small) + 8);
        let r = place_layer(Anchor::At(self.pointer.0 + 4, self.pointer.1 + 20), (w, h), self.size);
        let part = Part::Common(crate::Common::Tooltip);
        self.env.part(t, part, r, State::NONE);
        let color = self.env.label(part, State::NONE);
        self.env.draw_text(t, TextRole::Small, &text, r, Align::Centre, color);
    }

    // ----- input -----

    /// Advances the clock; call it before painting.
    pub fn tick(&mut self, milliseconds: u32) {
        let before = self.env.clock;
        self.env.clock = milliseconds;
        if let Some((_, since)) = self.tip
            && before.wrapping_sub(since) < TIP_DELAY
            && milliseconds.wrapping_sub(since) >= TIP_DELAY
        {
            self.dirty = true;
        }
        let due: Vec<u32> = (0..self.nodes.len() as u32).filter(|i| self.nodes[*i as usize].wake.is_some_and(|w| milliseconds.wrapping_sub(w) < 1 << 31)).collect();
        for index in due {
            let node = &mut self.nodes[index as usize];
            node.wake = None;
            let id = NodeId { index, generation: node.generation };
            self.send(id, Event::Tick);
        }
    }

    /// When the next [`Ui::tick`] matters to a component or a tooltip, so that
    /// the host can sleep until then.
    pub fn next_wake(&self) -> Option<u32> {
        let tip = self.tip.map(|t| t.1.wrapping_add(TIP_DELAY)).filter(|t| t.wrapping_sub(self.env.clock) < 1 << 31);
        let now = self.env.clock;
        self.nodes.iter().filter_map(|n| n.wake).chain(tip).min_by_key(|t| t.wrapping_sub(now).cast_signed())
    }

    /// The window became active or inactive.
    pub fn activate(&mut self, on: bool) {
        self.env.active = on;
        self.dirty = true;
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
        let inside = contains(node.rect, x, y);
        if !node.visible || is_empty(node.rect) || (!inside && node.widget.as_ref().is_some_and(|w| w.clips())) {
            return None;
        }
        node.children.iter().rev().find_map(|c| self.hit(*c, x, y)).or(inside.then_some(id))
    }

    /// The node under a point, looking at the layers first, and the layer it
    /// is in. Nothing below a modal layer answers. Below a light layer, only
    /// other light layers and the widget that opened it do: a menu stays
    /// alive under its submenu, and a menu bar under its menu.
    fn target_at(&self, x: i32, y: i32) -> (Option<NodeId>, Option<usize>) {
        let mut opener = None;
        for (i, l) in self.layers.iter().enumerate().rev() {
            if let Some(id) = self.hit(l.root, x, y) {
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
        (self.hit(self.root, x, y).filter(|id| opener.is_none_or(|o| self.is_within(*id, o))), None)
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
        let (rect, size) = (self.rect(id), self.size);
        let mut widget = self.node_mut(id).and_then(|n| n.widget.take())?;
        let (mut out, mut requests, mut redraw, mut relayout) = (Vec::new(), Vec::new(), false, false);
        let children = self.children(id).to_vec();
        let child_rects: Vec<Rect> = children.iter().map(|c| self.rect(*c)).collect();
        let result = f(
            &mut *widget,
            &mut EventCx {
                env: &mut self.env,
                id,
                rect,
                window: size,
                children: &children,
                child_rects: &child_rects,
                out: &mut out,
                requests: &mut requests,
                redraw: &mut redraw,
                relayout: &mut relayout,
            },
        );
        if let Some(n) = self.node_mut(id) {
            n.widget = Some(widget);
        }
        self.dirty |= redraw || relayout || !out.is_empty();
        self.dirty_layout |= relayout;
        let layer = self.layer_of(id);
        // taken before the requests: one of them may close the layer
        let owner = layer.and_then(|at| self.layers.get(at)).and_then(|l| l.owner);
        for request in requests {
            match request {
                Request::Open(widget, how) => {
                    self.open_layer(widget, how, Some(id));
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
                Request::Focus(id) => self.focus_on(Some(id)),
                Request::Wake(at) => {
                    if let Some(n) = self.node_mut(id) {
                        n.wake = Some(at);
                    }
                }
                Request::Reveal(r) => self.reveal(id, r),
                Request::Copy(text) => self.copied = Some(text),
                Request::Paste => self.paste_to = Some(id),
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
        self.node(id).and_then(|n| Some(n.widget.as_ref()?.cursor(n.rect, x, y))).unwrap_or_default()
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

    fn set_hot(&mut self, hot: Option<NodeId>) {
        if self.hot == hot {
            return;
        }
        if let Some(old) = core::mem::replace(&mut self.hot, hot) {
            self.send(old, Event::Leave);
        }
        self.dirty = true;
    }

    /// Hot node and tooltip for what is under the pointer.
    fn hover(&mut self, over: Option<NodeId>) {
        let hot = over.map(|id| self.closest(id, |_, n| n.widget.as_ref().is_some_and(|w| w.hoverable())).unwrap_or(id));
        self.set_hot(hot);
        let tip = over.and_then(|id| self.closest(id, |_, n| n.widget.as_ref().is_some_and(|w| w.tip().is_some())));
        if tip != self.tip.map(|t| t.0) {
            self.tip = tip.map(|id| (id, self.env.clock));
            self.dirty = true;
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
        self.pointer = (-1, -1);
        self.hover(None);
    }

    /// A button went down.
    pub fn pointer_down(&mut self, x: i32, y: i32, count: u8, button: Button, mods: Mods) {
        self.pointer_move(x, y);
        self.tip = None;
        self.show_focus = false;
        self.dirty = true;
        let (id, layer) = self.target_at(x, y);
        let opener = self.go_to(id, layer);
        let Some(id) = id.filter(|id| self.node(*id).is_some()) else { return };
        let layers = self.layers.len();
        let used = self.bubble(id, Event::Down { x, y, count, button, mods });
        // only the main button drags: the host does not tell when another goes up
        if button == Button::Main && self.layers.len() <= layers {
            self.captured = used.filter(|u| self.node(*u).is_some());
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
        if let Some(id) = self.captured.take() {
            let inside = contains(self.rect(id), x, y);
            self.send(id, Event::Up { x, y, inside });
            self.dirty = true;
        }
        self.layout();
        let over = self.target_at(x, y).0;
        self.hover(over);
    }

    /// Wheel over a point; true when something used it, so that the host may
    /// scroll what is outside when nothing did.
    pub fn wheel(&mut self, x: i32, y: i32, dy: i32) -> bool {
        self.layout();
        self.target_at(x, y).0.and_then(|id| self.bubble(id, Event::Wheel(dy))).is_some()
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
        self.show_focus = true;
        self.dirty = true;
        let from = self.focus.unwrap_or(self.layers.last().map_or(self.root, |l| l.root));
        if self.bubble(from, Event::Key(key, mods)).is_some() {
            return true;
        }
        match key {
            Key::Tab => self.move_focus(mods.shift, round) || round,
            Key::Escape if self.layers.last().is_some_and(|l| l.how.light) => {
                self.dismiss(self.layers.len() - 1);
                true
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
        if let Some(old) = core::mem::replace(&mut self.focus, id) {
            self.send(old, Event::Focus(false));
        }
        if let Some(new) = id {
            self.send(new, Event::Focus(true));
        }
        self.dirty = true;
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
        let layer = self.layers.iter().rev().find(|l| l.how.takes_focus || l.how.modal).map(|l| l.root);
        let order = self.focus_order(layer.unwrap_or(self.root));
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
        if !n.visible || !n.enabled || is_empty(n.rect) {
            return;
        }
        f(self, id);
        for child in &n.children {
            self.collect(*child, f);
        }
    }

    /// Accessibility data of the exposed nodes and items, in reading order.
    pub fn access(&mut self) -> Vec<AccessNode> {
        self.layout();
        let mut out = Vec::new();
        let roots: Vec<NodeId> = core::iter::once(self.root).chain(self.layers.iter().map(|l| l.root)).collect();
        for root in roots {
            self.access_node(root, 0, false, &mut out);
        }
        out
    }

    fn access_node(&mut self, id: NodeId, depth: usize, disabled: bool, out: &mut Vec<AccessNode>) {
        let Some(n) = self.nodes.get(id.index as usize) else { return };
        if !n.visible || is_empty(n.rect) {
            return;
        }
        let Some(widget) = n.widget.as_ref() else { return };
        let (rect, disabled, focused) = (n.rect, disabled || !n.enabled, self.focus == Some(id));
        let mut access = widget.access();
        let mut next = depth;
        if access.role != Role::None {
            access.disabled |= disabled;
            let active = access.active_item;
            out.push(AccessNode { id, item: None, depth, rect, focused, access });
            next += 1;
            for i in widget.access_items(&mut self.env, rect) {
                let mut access = i.access;
                access.disabled |= disabled;
                out.push(AccessNode { id, item: Some(i.index), depth: next, rect: i.rect, focused: focused && active == Some(i.index), access });
            }
        }
        for c in self.children(id).to_vec() {
            self.access_node(c, next, disabled, out);
        }
    }

    /// Activates an item of [`Widget::access_items`] for assistive technology.
    /// Like a press, it gives the focus to the component, closes the menus
    /// above it, and does nothing below a modal layer.
    pub fn activate_item(&mut self, id: NodeId, index: usize) {
        if self.reach(id) {
            self.send(id, Event::Item(index));
        }
    }

    /// Activates a whole component for assistive technology. One that paints
    /// its own items only gets the focus.
    pub fn activate_node(&mut self, id: NodeId) {
        let Some(n) = self.nodes.get(id.index as usize).filter(|n| n.generation == id.generation) else { return };
        if n.widget.as_ref().is_some_and(|w| !w.access_items(&mut self.env, n.rect).is_empty()) {
            self.reach(id);
        } else {
            self.activate_item(id, 0);
        }
    }

    fn reach(&mut self, id: NodeId) -> bool {
        let layer = self.layer_of(id);
        if !self.enabled(id) || self.layers.iter().skip(layer.map_or(0, |l| l + 1)).any(|l| l.how.modal) {
            return false;
        }
        self.go_to(Some(id), layer);
        self.node(id).is_some()
    }
}

/// How long the pointer rests before a tooltip, in milliseconds.
const TIP_DELAY: u32 = 600;

fn place_layer(anchor: Anchor, (mut w, h): Extent, (ww, wh): Extent) -> Rect {
    let (x, y) = match anchor {
        Anchor::Below { r, match_width } => {
            if match_width {
                w = w.max(r[2] - r[0]);
            }
            (r[0], if r[3] + h > wh && r[1] - h >= 0 { r[1] - h } else { r[3] })
        }
        Anchor::Beside(r) => (if r[2] + w > ww && r[0] - w >= 0 { r[0] - w } else { r[2] }, r[1]),
        Anchor::Centre => ((ww - w) / 2, (wh - h) / 2),
        Anchor::Bottom => ((ww - w) / 2, wh - h - 16),
        Anchor::LeftEdge => return [0, 0, w, wh],
        Anchor::At(x, y) => (x, y),
    };
    let (x, y) = (x.min(ww - w).max(0), y.min(wh - h).max(0));
    [x, y, x + w, y + h]
}

/// Measuring pass.
pub struct Measure<'a> {
    nodes: &'a [Node],
    /// Themes and text.
    pub env: &'a mut Env,
    id: NodeId,
}

impl<'a> Measure<'a> {
    /// Visible children of the widget being measured.
    pub fn children(&self) -> Vec<NodeId> {
        self.nodes[self.id.index as usize].children.iter().copied().filter(|c| self.nodes[c.index as usize].visible).collect()
    }

    /// Size a child wants.
    pub fn child(&mut self, id: NodeId, max: Extent) -> Extent {
        let nodes: &'a [Node] = self.nodes;
        let Some(widget) = nodes[id.index as usize].widget.as_ref() else { return (0, 0) };
        widget.measure(&mut Measure { nodes, env: self.env, id }, max)
    }

    /// Share of the free space a child takes.
    pub fn grow(&self, id: NodeId) -> i32 {
        i32::from(self.nodes[id.index as usize].grow)
    }

    /// A measure of the theme.
    pub fn size(&self, size: crate::Size) -> i32 {
        self.env.style.size(size)
    }
}

/// Placing pass.
pub struct Arrange<'a> {
    m: Measure<'a>,
    rects: &'a mut Vec<(NodeId, Rect)>,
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
    /// Gives a child its rectangle. A child that is not placed, or gets an
    /// empty rectangle, is hidden with everything under it: no paint, no
    /// input, no Tab stop, no accessibility data.
    pub fn place(&mut self, id: NodeId, r: Rect) {
        self.rects.push((id, r));
        let nodes = self.m.nodes;
        let Some(widget) = nodes[id.index as usize].widget.as_ref() else { return };
        widget.arrange(&mut Arrange { m: Measure { nodes, env: self.m.env, id }, rects: self.rects }, r);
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
}

impl Paint<'_> {
    /// Paints a part of the theme.
    pub fn part(&mut self, part: Part, r: Rect, state: State) {
        self.env.part(self.target, part, r, state);
    }

    /// Paints a part of the common components.
    pub fn common(&mut self, part: crate::Common, r: Rect, state: State) {
        self.part(Part::Common(part), r, state);
    }

    /// Paints a part only when the theme has its own drawing for it; false when
    /// it does not, and the component draws an icon instead.
    pub fn try_part(&mut self, part: Part, r: Rect, state: State) -> bool {
        let style = &*self.env.style;
        !matches!(part, Part::Common(c) if !style.draws(c)) && style.draw(self.target, part, r, state, style.default_colors()) == Drawn::Done
    }

    /// Draws one line of text, centred vertically in `r`.
    pub fn text(&mut self, role: TextRole, text: &str, r: Rect, align: Align, color: crate::Rgb) {
        self.env.draw_text(self.target, role, text, r, align, color);
    }

    /// A measure of the theme.
    pub fn size(&self, size: crate::Size) -> i32 {
        self.env.style.size(size)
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
    redraw: &'a mut bool,
    relayout: &'a mut bool,
}

impl EventCx<'_> {
    /// Tells the app, or the owner of the layer, what happened.
    pub fn emit(&mut self, action: Action) {
        self.out.push(action);
    }

    /// Asks for a new paint.
    pub fn redraw(&mut self) {
        *self.redraw = true;
    }

    /// Asks for a new layout and paint.
    pub fn relayout(&mut self) {
        *self.relayout = true;
    }

    /// Opens a layer owned by this widget.
    pub fn open(&mut self, widget: impl Widget, how: Layer) {
        self.requests.push(Request::Open(Box::new(widget), how));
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
    pub fn size(&self, size: crate::Size) -> i32 {
        self.env.style.size(size)
    }
}
