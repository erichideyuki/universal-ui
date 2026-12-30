// SPDX-License-Identifier: MPL-2.0

//! The tree, the passes over it and the input routing.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::Any;
use core::cell::{Cell, RefCell};

use crate::cloud::{Averages, Cloud, Clouded, below};
use crate::corners::{Cut, Thin};
use crate::shape::{contains, inset, intersect, is_empty, mirrored};
use crate::env::{INKS, LiveInk, Reach};
use crate::env::JoinedCaption;
use crate::motion::{Look, NodeMotion, Phase, Settled, Way, Wish, beside, join, surface_of};
use crate::still::{Cover, Still, area_of, gather};
use uui_scene::{BLENDED, PATTERNED};

use crate::{Access, AccessAction, AccessItem, AccessNode, AccessText, Action, Align, Animation, Button, ColorRole, Cursor, Direction, Env, Event, Extent, Glass, InkStep, Key, Mirror, Mods, Motion, ONE, Part, Rect, Role, Run, Offset, Scale, Scaled, ScreenColors, Size, State, Style, Target, TextRole, Token, UiEvent, Value, mid};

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

    /// False for one that only places its children, with nothing in
    /// [`Widget::paint`] nor in [`Widget::paint_over`]: then a child that moves is not a reason to paint
    /// all of it again.
    fn paints(&self) -> bool {
        true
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

    /// A press on it, or on what is in it and takes no focus, gives it the focus. One that is moved by a part of it, such as
    /// the line between two sides, says no: it is reached with the keyboard.
    fn focused_by_press(&self) -> bool {
        true
    }

    /// A point of its rectangle `r` is its own, and not of what is over it there: its children, and what else its parent
    /// placed in the same place. It is for what is thinner than a hand can take, such as the line between two panes. A
    /// press there leaves the focus where it is.
    fn takes(&self, env: &Env, r: Rect, x: i32, y: i32) -> bool {
        let _ = (env, r, x, y);
        false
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

    /// It has work left to do, in pieces. Asked after the app adds or changes it ([`Ui::get_mut`]); then it gets
    /// [`Event::Tick`] at the next tick, and from there on it asks with [`EventCx::wake_at`].
    fn has_work(&self) -> bool {
        false
    }

    /// Its pixels change all the time (progress with no known end): it is
    /// painted at every frame while [`Animation::Progress`] moves. For a change
    /// that ends, use [`Paint::share`] and the like.
    fn animates(&self) -> bool {
        false
    }

    /// The order its children are read and Tab goes through them, when that is not the one they are in. Each is told once;
    /// what is not told is neither read nor reached.
    fn children_order(&self) -> Option<Vec<NodeId>> {
        None
    }

    /// It asks for the paint of every change by itself, with
    /// [`EventCx::redraw_in`]: also of the item that is pressed, activated or
    /// chosen. Otherwise the whole widget is painted again when the pointer
    /// comes, leaves, presses or releases, and when it emits an [`Action`].
    fn repaints_items(&self) -> bool {
        false
    }

    /// What of it was last painted, in one number for [`Widget::changed`]. The tree asks before the app changes the
    /// component, because the app may put another in its place.
    ///
    /// After [`Ui::get_mut`], one without children that answers it is measured again for the limits it was asked
    /// for: with the same answers nothing is laid out. So all that is around it may depend on its size only.
    fn painted(&self) -> Option<i32> {
        None
    }

    /// What to paint in its rectangle `r` after a change by [`Ui::get_mut`]: from `painted` to how it is. `None` is all of it.
    fn changed(&self, env: &Env, r: Rect, painted: i32) -> Option<Rect> {
        let _ = (env, r, painted);
        None
    }

    /// The part of `r` that shows the pointer, a press and what an [`Action`] tells, with what the
    /// theme may paint around it. The rest changes only with the focus.
    fn state_rect(&self, env: &Env, r: Rect) -> Rect {
        let _ = env;
        r
    }

    /// Children are cut at its rectangle.
    fn clips(&self) -> bool {
        false
    }

    /// Where the children of one that [`Widget::clips`] show, when it is less than its rectangle.
    fn inside(&self, env: &Env, r: Rect) -> Rect {
        let _ = env;
        r
    }

    /// It slides its children, all of them together, and [`Widget::clips`]. What it paints itself where
    /// they are does not depend on how far they slid, and what is beside them (its scroll
    /// bar) is painted at every step. When all a layout did was to slide them,
    /// the host moves the pixels ([`Ui::take_slides`]).
    fn scrolls(&self) -> bool {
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

    /// As the root of a layer, the part of the theme that is its surface, which
    /// says how it opens and closes ([`Style::passage`]). `None` is that of a
    /// layer in its place: a dialog in the middle, a message at the foot, a side
    /// bar at the edge, and a menu for what opens from something.
    fn surface(&self) -> Option<Part> {
        None
    }

    /// Text shown when the pointer rests on it.
    fn tip(&self) -> Option<&str> {
        None
    }

    /// The tip of an item that it paints itself, under the point `x`, `y` of its rectangle `r`, with a number that tells
    /// the items apart. The tip of another item waits its own turn. Where there is none, [`Widget::tip`] counts.
    fn tip_at(&self, env: &Env, r: Rect, x: i32, y: i32) -> Option<(usize, String)> {
        let _ = (env, r, x, y);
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
    /// What it scrolls was painted with these ([`Target::anchored`]).
    anchored: u8,
    /// What of it is on its way.
    motion: Cell<Option<Box<NodeMotion>>>,
    place: Place,
}

impl Node {
    /// Something of it, or of what is in it, may be painted in a clip: `near` is that clip with the margin of the
    /// tree around it.
    fn is_near(&self, near: Rect) -> bool {
        let b = self.place.bound.get();
        b[1] < near[3] && b[3] > near[1] && b[0] < near[2] && b[2] > near[0] && self.visible && !is_empty(self.place.rect.get())
    }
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
    /// One of them took the place of another, which is not known any more.
    dropped: Cell<bool>,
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
    /// The first frame in which all of it was painted where it is; 0 before.
    first: Cell<u32>,
    /// It is only seen, on its way out ([`Arrange::place_leaving`]).
    leaving: Cell<bool>,
    /// It was disabled when it was last painted.
    disabled: Cell<bool>,
}

impl Place {
    /// How many sizes are kept: a scrolling area asks with and without its bar,
    /// a column asks again with the height left when it places, and a row with
    /// its own height. With one less, each of them takes the place of another.
    const SIZES: usize = 4;

    fn forget(&self) {
        self.sizes.iter().for_each(|s| s.set(None));
        self.next.set(0);
        self.dropped.set(false);
        self.arranged.set(false);
    }

    /// What is painted in it may be there for the first time.
    fn is_fresh(&self, frame: u32) -> bool {
        self.first.get() == 0 || self.first.get() == frame
    }

    fn size(&self, max: Extent) -> Option<Extent> {
        self.sizes.iter().filter_map(Cell::get).find(|s| s.0 == max).map(|s| s.1)
    }

    fn keep(&self, max: Extent, size: Extent) {
        let at = usize::from(self.next.get());
        if self.sizes[at].replace(Some((max, size))).is_some() {
            self.dropped.set(true);
        }
        self.next.set(((at + 1) % Place::SIZES) as u8);
    }
}

/// A rectangle that changed in a layout.
struct Change {
    id: NodeId,
    old: Rect,
    /// It moved, or was hidden, with everything below it: `old` is its bound.
    whole: bool,
    /// It moved by this, with all that is below it, and nothing of that changed.
    by: Option<(i32, i32)>,
}

/// Pixels that the host moves on the screen, before it paints what changed: see
/// [`Ui::take_slides`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slide {
    /// The surface: `None` is the window, and a name one of [`Ui::popups`]. Only a host that
    /// calls [`Ui::set_layer_room`] ever gets a name.
    pub root: Option<NodeId>,
    /// Only what is in it moves, and only inside it: the rest of the window stays.
    pub area: Rect,
    /// To the right, in pixels.
    pub dx: i32,
    /// Down.
    pub dy: i32,
}

impl Slide {
    /// The pixels to copy: the rectangle they come from. It goes `dx` and `dy` away.
    pub fn from(&self) -> Rect {
        intersect(self.area, moved(self.area, (-self.dx, -self.dy)))
    }
}

/// One that was not told yet, and what was painted in it ([`Target::anchored`]).
struct Shift {
    slide: Slide,
    anchored: u8,
}

/// One run of the layout.
struct Pass<'a> {
    nodes: &'a [Node],
    /// Number of this run.
    run: u32,
    changes: &'a RefCell<Vec<Change>>,
    /// Nodes placed that change all the time.
    moving: &'a RefCell<Vec<NodeId>>,
    /// The sizes asked are those at the end of what moves: what it is now stays
    /// as it is, and here go the nodes with a value that has not come to its end.
    ends: Option<&'a RefCell<Vec<NodeId>>>,
}

impl Pass<'_> {
    fn note(&self, id: NodeId, old: Rect, whole: bool) {
        self.changes.borrow_mut().push(Change { id, old, whole, by: None });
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
        let node = &self.nodes[id.index as usize];
        let p = &node.place;
        // it does not go on from here when it comes back
        node.motion.set(None);
        p.first.set(0);
        p.leaving.set(false);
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

/// Where a layer goes. Left and right are those of a window from left to right: in one from
/// right to left everything here is turned over.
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
    /// Over the rectangle and aligned to its left, at least as wide: its top is `up` pixels above that of the rectangle, and it goes as far
    /// as it has to for all of it to show. It opens both ways from the rectangle.
    Over {
        /// The rectangle.
        r: Rect,
        /// How far above it.
        up: i32,
    },
    /// Over the rectangle, aligned to its right, or to its left when there is no room on that side; below it when there is none over it.
    Above(Rect),
    /// To the right of the rectangle (submenus); to the left without room.
    Beside(Rect),
    /// Centred in the window.
    Centre,
    /// At the bottom centre of the window (snackbar).
    Bottom,
    /// The left edge, whole height (navigation drawer).
    LeftEdge,
    /// At a point (context menu): the pixel in its corner.
    At(i32, i32),
}

impl Anchor {
    /// The same in a window of this width that reads the other way.
    fn turned(self, width: i32) -> Anchor {
        match self {
            Anchor::Below { r, match_width } => Anchor::Below { r: mirrored(r, width), match_width },
            Anchor::Over { r, up } => Anchor::Over { r: mirrored(r, width), up },
            Anchor::Above(r) => Anchor::Above(mirrored(r, width)),
            Anchor::Beside(r) => Anchor::Beside(mirrored(r, width)),
            Anchor::At(x, y) => Anchor::At(width - 1 - x, y),
            Anchor::Centre | Anchor::Bottom | Anchor::LeftEdge => self,
        }
    }
}

/// How a layer behaves. One that takes the focus and is neither modal nor light stays open while what is below it is used, as a
/// box to find text: the keyboard is in it or below it, where the last press or F6 took it.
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

    /// It stays open while what is below is used.
    fn stays(&self) -> bool {
        self.takes_focus && !self.modal && !self.light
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
    /// It has closed and is only seen, on its way out: it takes no input.
    pub leaving: bool,
    /// How opaque it is now. [`Ui::paint_popup`] paints it whole: the host shows
    /// its surface with this opacity, or, where it cannot, shows it at once, and
    /// closes it when it leaves.
    pub opacity: u8,
    /// How far from `rect` it is shown now, in display pixels. The host moves the
    /// surface, without painting it again.
    pub offset: (i32, i32),
}

/// A layer that has closed and is still seen. Its nodes have other ids than when
/// it was open, so nobody finds them.
struct Leaving {
    root: NodeId,
    /// The id its root had.
    name: NodeId,
    how: Layer,
    /// How many of the open layers are below it.
    above: usize,
    way: Way,
}

/// The tooltip.
struct Tip {
    text: String,
    r: Rect,
    way: Option<Way>,
    /// Where the pointer was.
    at: Anchor,
}

/// What of the layers is painted.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Which {
    All,
    /// Without what is on surfaces of their own.
    Window,
}

struct OpenLayer {
    root: NodeId,
    owner: Option<NodeId>,
    how: Layer,
    /// Who gets the focus back: who had it when the layer opened or, for a
    /// message and one that stays, when the focus went into it.
    previous_focus: Option<NodeId>,
    /// Of one that stays: the keyboard is somewhere else, and who in it had the focus last.
    away: bool,
    kept_focus: Option<NodeId>,
    /// The corner where it was put, in the place of its anchor ([`Ui::move_layer`]).
    at: Option<(i32, i32)>,
    /// Waiting for a focusable node: the app may add children after opening.
    pending_focus: bool,
    /// While it opens.
    way: Option<Way>,
    /// What of it is opaque, in this rectangle ([`Cover`]); `None` until it is asked.
    cover: Option<(Rect, Rect)>,
}

enum Request {
    /// The root of the layer, and what is inside it.
    Open(Box<dyn Widget>, Vec<Box<dyn Widget>>, Layer),
    CloseLayer,
    MoveLayer(i32, i32),
    CloseOwned,
    TellOwned(Event),
    FocusOwned,
    Focus(NodeId),
    FocusIn(NodeId),
    Raise(NodeId),
    Wake(u32),
    Repeat(u32),
    Reveal(Rect),
    Copy(String),
    Paste,
    DropInk,
    NoInk,
}

/// The tree and its state.
///
/// Inside it, x grows from the side the window reads from, for the layout and for every component.
/// Its public functions take and give what is on the screen, x to the right: each turns that over
/// when the window goes from right to left, and nothing in here calls one that does.
pub struct Ui {
    /// Themes and text.
    pub env: Env,
    nodes: Vec<Node>,
    free: Vec<u32>,
    root: NodeId,
    layers: Vec<OpenLayer>,
    leaving: Vec<Leaving>,
    /// What is below the layers that show it, by the first id of their roots, with where they were; that of the tooltips has none.
    clouds: Vec<(Option<NodeId>, Rect, Cloud)>,
    size: Extent,
    /// Where layers may go, when that is not the window; and as the host said it.
    room: Option<Rect>,
    given_room: Option<Rect>,
    /// What the app says of the direction, and what the host does.
    direction: Direction,
    host_rtl: bool,
    /// What is being painted: the window, or one popup.
    surface: Rect,
    /// [`Env::spill`] during a paint.
    margin: i32,
    dirty_layout: bool,
    /// Number of layouts done, not 0 while one runs.
    run: u32,
    /// Nodes that asked to be woken; some may not wait any more.
    waiting: Vec<NodeId>,
    /// Nodes that may be painted again at every tick.
    moving: Vec<NodeId>,
    /// Lists used again, so that a paint or an event asks no memory.
    changes: Vec<Change>,
    /// Nodes that will tell what of them changed, and what they had painted ([`Widget::changed`]).
    touched: Vec<(NodeId, i32)>,
    /// What the app added or changed since the last layout, for [`Widget::has_work`].
    given: Vec<NodeId>,
    spare: Vec<Vec<Rect>>,
    spare_layers: Cell<Vec<(NodeId, Layer, Option<Way>)>>,
    /// What changed since the last paint, in few rectangles, once the pixels of `shifts`
    /// are in their new places.
    damage: Vec<Rect>,
    /// The lowest place where something is to be painted, 0 for the root and then the layers: since the last
    /// frame, and in this one.
    lowest: (usize, usize),
    shifts: Vec<Shift>,
    /// The component that told that its rows scrolled ([`ScrollBar::scrolled`]).
    scrolled: Option<NodeId>,
    focus: Option<NodeId>,
    /// Who had the focus last below the layers that stay open.
    below: Option<NodeId>,
    show_focus: bool,
    hot: Option<NodeId>,
    captured: Option<NodeId>,
    /// Who asked for an [`Event::Repeat`], and when; it ends with the press.
    repeat: Option<(NodeId, u32)>,
    pointer: (i32, i32),
    /// The last input was of the pointer, and not of the keyboard or of assistive technology.
    points: bool,
    /// It stands still on the screen and has another place in the tree: what is under it
    /// is to be told, though nothing there moved.
    pointer_turned: bool,
    /// The component that the wheel scrolled last, and whether it glides: where it comes to rest
    /// something else is under the pointer.
    glided: Option<(NodeId, bool)>,
    /// Whose tip is waited for or shown, since when, and of which item of it.
    tip: Option<(NodeId, u32, Option<usize>)>,
    /// The one on the screen, and the one before it, on its way out.
    tip_shown: Option<Tip>,
    tip_gone: Option<Tip>,
    /// The last press, while its theme still shows it.
    inks: Vec<(NodeId, LiveInk)>,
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
            leaving: Vec::new(),
            clouds: Vec::new(),
            size: (0, 0),
            room: None,
            given_room: None,
            direction: Direction::Auto,
            host_rtl: false,
            surface: [0; 4],
            margin: 0,
            dirty_layout: true,
            run: 0,
            waiting: Vec::new(),
            moving: Vec::new(),
            changes: Vec::new(),
            touched: Vec::new(),
            given: Vec::new(),
            spare: Vec::new(),
            spare_layers: Cell::default(),
            damage: Vec::new(),
            lowest: (0, 0),
            shifts: Vec::new(),
            scrolled: None,
            focus: None,
            below: None,
            show_focus: false,
            hot: None,
            captured: None,
            repeat: None,
            pointer: (AWAY, AWAY), points: false, pointer_turned: false, glided: None,
            tip: None,
            tip_shown: None,
            tip_gone: None,
            inks: Vec::new(),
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
        let node = Node { generation: 0, widget: Some(widget), parent, children: Vec::new(), grow: 0, enabled: true, visible: true, wake: None, reach: None, anchored: 0, motion: Cell::default(), place: Place::default() };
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
        self.given.push(id);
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
        // nobody may lay out for long, and then these would be more and more
        let nodes = &self.nodes;
        self.given.retain(|g| nodes[g.index as usize].generation == g.generation);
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
        node.motion.set(None);
        node.generation += 1;
        let children = core::mem::take(&mut node.children);
        self.free.push(id.index);
        for child in children {
            self.free_tree(child);
        }
        self.let_go(id);
    }

    /// Nothing holds a node that is not there any more.
    fn let_go(&mut self, id: NodeId) {
        if self.captured == Some(id) {
            // what is under the pointer lights up
            self.release();
        }
        for held in [&mut self.focus, &mut self.hot, &mut self.paste_to] {
            if *held == Some(id) {
                *held = None;
            }
        }
        // a tick takes it out too, and with nobody else to wake there may be none
        self.waiting.retain(|w| *w != id);
    }

    /// Gives other ids to a node and to all below it: for everybody it is gone,
    /// and it can still be painted.
    fn rename(&mut self, id: NodeId, parent: Option<NodeId>) -> NodeId {
        let node = &mut self.nodes[id.index as usize];
        node.generation += 1;
        let new = NodeId { generation: node.generation, ..id };
        (node.parent, node.wake) = (parent, None);
        let mut children = core::mem::take(&mut node.children);
        children.iter_mut().for_each(|c| *c = self.rename(*c, Some(new)));
        self.nodes[id.index as usize].children = children;
        self.let_go(id);
        // a ripple goes on
        self.inks.iter_mut().filter(|i| i.0 == id).for_each(|i| i.0 = new);
        self.env.moving.get_mut().iter_mut().filter(|i| **i == id).for_each(|i| *i = new);
        new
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
    /// painted again. One that answers [`Widget::painted`] is laid out again only when it asks for another size.
    pub fn get_mut<W: Widget>(&mut self, id: NodeId) -> Option<&mut W> {
        if let Some(n) = self.node(id)
            && let Some(m) = n.motion.take()
            // when nobody sees it change it is as it is when it shows again
            && !is_empty(self.seen_of(id, n.place.rect.get()))
        {
            n.motion.set(Some(m));
        }
        match self.node(id).and_then(|n| n.widget.as_ref()?.painted()) {
            Some(painted) => self.touched.push((id, painted)),
            None => {
                self.invalidate(id);
                self.damage_whole(id);
            }
        }
        if self.given.last() != Some(&id) {
            self.given.push(id);
        }
        // what goes out of it may take something from it, or may be cut now
        if let Some((rect, bound)) = self.node(id).map(|n| (n.place.rect.get(), n.place.bound.get()))
            && bound != rect
        {
            self.damage_seen(id, inset(bound, -self.env.spill()));
        }
        let widget: &mut dyn Any = &mut **self.node_mut(id)?.widget.as_mut()?;
        widget.downcast_mut()
    }

    /// Rectangle of a node after the last layout, on the screen.
    pub fn rect(&self, id: NodeId) -> Rect {
        self.turned(self.rect_of(id))
    }

    fn rect_of(&self, id: NodeId) -> Rect {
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
        self.forget_motion();
        self.env.set_styles(style, frame);
        self.forget_reach();
        self.relayout();
    }

    /// The fonts have other letters than before, as when one that a page did not have arrives: all is measured and painted again. What is
    /// open stays, unlike with other themes.
    pub fn fonts_changed(&mut self) {
        self.env.reopen_fonts();
        self.forget_reach();
        self.relayout();
    }

    /// Sets how many display pixels make a logical one. The host gives the size
    /// of the window in display pixels, right after ([`Ui::resize`]).
    pub fn set_scale(&mut self, scale: Scale) {
        if self.env.scale() != scale {
            self.dismiss_light();
            self.forget_motion();
            let (new, old) = (i64::from(scale.raw()), i64::from(self.env.scale().raw()));
            for at in self.layers.iter_mut().filter_map(|l| l.at.as_mut()) {
                *at = ((i64::from(at.0) * new / old) as i32, (i64::from(at.1) * new / old) as i32);
            }
            self.env.set_scale(scale);
            self.forget_reach();
            self.relayout();
        }
    }

    /// Tells the themes how many colours the screen has. The host does it before it paints; true when there is all to paint again.
    pub fn set_screen(&mut self, colors: ScreenColors) -> bool {
        let changed = self.env.style.set_screen(colors) | self.env.frame.set_screen(colors);
        if changed {
            self.forget_motion();
            self.relayout();
        }
        changed
    }

    // ----- direction -----

    /// Which way the window goes: `Auto`, as the host says, or always one. From right to left all of it is turned over,
    /// left for right, but for text, images and what the themes keep as it is. Light layers close.
    pub fn set_direction(&mut self, direction: Direction) {
        self.direction = direction;
        self.turn();
    }

    /// The host tells that the program, or the page, says it goes from right to left. It is
    /// not the language of the system: a program that was not translated stays as it is.
    pub fn set_host_direction(&mut self, rtl: bool) {
        self.host_rtl = rtl;
        self.turn();
    }

    /// The window goes from right to left now.
    pub fn is_rtl(&self) -> bool {
        self.env.rtl
    }

    fn turn(&mut self) {
        let rtl = match self.direction {
            Direction::Auto => self.host_rtl,
            Direction::Ltr => false,
            Direction::Rtl => true,
        };
        if self.env.rtl != rtl {
            self.dismiss_light();
            self.forget_motion();
            // it stays where it is on the screen
            if self.pointer != (AWAY, AWAY) {
                self.pointer.0 = self.size.0 - 1 - self.pointer.0;
                self.pointer_turned = true;
            }
            self.env.rtl = rtl;
            self.room = self.given_room.map(|r| self.turned(r));
            self.forget_reach();
            self.relayout();
        }
    }

    /// A rectangle from the tree to the screen, or back. That of what is hidden is the same.
    fn turned(&self, r: Rect) -> Rect {
        if self.env.rtl && r != [0; 4] { mirrored(r, self.size.0) } else { r }
    }

    /// The same for a pixel.
    fn turned_x(&self, x: i32) -> i32 {
        if self.env.rtl { self.size.0 - 1 - x } else { x }
    }

    fn turn_damage(&self, damage: &mut [Rect]) {
        if self.env.rtl {
            damage.iter_mut().for_each(|r| *r = mirrored(*r, self.size.0));
        }
    }

    /// Runs `paint` on the target of the host, turned over when the window is.
    fn on_target(&mut self, t: &mut dyn Target, paint: impl FnOnce(&mut Ui, &mut dyn Target)) {
        self.margin = self.env.spill();
        if self.env.rtl {
            let sum = self.size.0;
            paint(self, &mut Mirror { target: t, sum });
        } else {
            paint(self, t);
        }
    }

    /// Changes a token of the themes in use by its name (`uui.size.button`,
    /// `md.sys.color.primary`), or gives the theme's value back with `None`.
    /// False when neither theme has it, or the value is of another kind. A new
    /// theme starts without changes: a host that keeps them sets them again.
    ///
    /// Those of movement (`uui.motion` and `uui.motion.*`) are of the user and not
    /// of the look: they stay when the theme changes.
    pub fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        if Token::parse(name).is_some_and(Token::is_motion) {
            self.forget_motion();
            self.damage_all();
            return self.env.set_token(name, value);
        }
        let known = self.env.set_token(name, value);
        if known {
            self.dismiss_light();
            self.forget_motion();
            self.forget_reach();
            self.relayout();
        }
        known
    }

    // ----- movement -----

    /// Whether anything moves: `Auto`, as the system says, `On` or `Off`. It is
    /// the token `uui.motion`; each sort of movement has one of its own
    /// (`uui.motion.ripple`), which wins over this.
    pub fn set_motion(&mut self, motion: Motion) {
        self.set_token("uui.motion", Some(Value::Motion(motion)));
    }

    /// The host tells whether the system, or the browser, wants things to move.
    /// True until it is told.
    pub fn set_system_motion(&mut self, on: bool) {
        if self.env.system_motion != on {
            self.env.system_motion = on;
            self.forget_motion();
            self.damage_all();
        }
    }

    /// The machine is too slow to show a movement ([`crate::Pacer::is_slow`]):
    /// what is on its way to an end goes there at once, and what changes from
    /// here on does not start to move, until it is told otherwise. What is busy
    /// goes on.
    pub fn hurry(&mut self, on: bool) {
        if on && !self.env.hurried {
            self.settle();
        }
        self.env.hurried = on;
    }

    /// Takes everything that is on its way to its end, for a host whose window
    /// is not seen.
    pub fn settle(&mut self) {
        for id in core::mem::take(self.env.moving.get_mut()) {
            let Some(mut m) = self.node(id).and_then(|n| n.motion.take()) else { continue };
            if m.arranges() {
                self.invalidate(id);
            }
            m.finish();
            m.listed = false;
            self.nodes[id.index as usize].motion.set(Some(m));
            self.damage_tree(id);
        }
        while !self.inks.is_empty() {
            self.end_ink(0);
        }
        while let Some(l) = self.leaving.pop() {
            self.end_leaving(&l);
        }
        for i in 0..self.layers.len() {
            if self.layers[i].way.take().is_some() {
                self.damage_all();
            }
        }
        if let Some(tip) = self.tip_gone.take() {
            self.damage_tip(&tip);
        }
        if let Some(tip) = &mut self.tip_shown
            && tip.way.take().is_some()
        {
            self.damage_all();
        }
    }

    /// The same, and what comes next is as if it were seen for the first time.
    fn forget_motion(&mut self) {
        self.settle();
        for n in &self.nodes {
            n.motion.set(None);
            n.place.first.set(0);
        }
    }

    /// What has closed and was still seen is gone.
    fn end_leaving(&mut self, l: &Leaving) {
        if l.how.modal {
            self.damage_all();
        } else {
            self.damage_rect(l.way.shown);
            self.damage_tree(l.root);
        }
        self.free_tree(l.root);
    }

    /// Asks for the paint of what moves at this moment, and ends what has come
    /// to its end.
    fn step_motion(&mut self) {
        let mut at = 0;
        while let Some(id) = self.env.moving.get_mut().get(at).copied() {
            let Some(mut m) = self.node(id).and_then(|n| n.motion.take()) else {
                self.env.moving.get_mut().swap_remove(at);
                continue;
            };
            let r = self.rect_of(id);
            let mut areas = self.spare.pop().unwrap_or_default();
            let all = m.step(&self.env, (r[0], r[1]), |r| areas.push(r));
            let goes_on = m.moves();
            m.listed = goes_on;
            self.nodes[id.index as usize].motion.set(Some(m));
            let room = self.room_of(id);
            if !areas.is_empty() {
                self.note_change(id);
            }
            areas.drain(..).for_each(|r| self.damage_rect(intersect(r, room)));
            self.give_back(areas);
            if all {
                self.damage_node(id);
            }
            if goes_on { at += 1 } else { _ = self.env.moving.get_mut().swap_remove(at) }
        }
        self.step_layers();
    }

    fn step_layers(&mut self) {
        for i in 0..self.layers.len() {
            let l = &self.layers[i];
            let Some(way) = l.way else { continue };
            let next = self.step_way(way, self.rect_of(l.root), l.how.anchor, l.how.modal, self.floats(i));
            self.layers[i].way = next;
        }
        let mut i = 0;
        while i < self.leaving.len() {
            let l = &self.leaving[i];
            let float = self.room.is_some() && !l.how.modal;
            if let Some(way) = self.step_way(l.way, self.rect_of(l.root), l.how.anchor, l.how.modal, float) {
                self.leaving[i].way = way;
                i += 1;
            } else {
                let l = self.leaving.remove(i);
                self.free_tree(l.root);
            }
        }
        let float = self.room.is_some();
        if let Some(mut tip) = self.tip_shown.take() {
            tip.way = tip.way.and_then(|w| self.step_way(w, tip.r, tip.at, false, float));
            self.tip_shown = Some(tip);
        }
        if let Some(mut tip) = self.tip_gone.take() {
            tip.way = tip.way.and_then(|w| self.step_way(w, tip.r, tip.at, false, float));
            self.tip_gone = tip.way.is_some().then_some(tip);
        }
    }

    /// One frame of a layer on its way; `None` when it has come.
    fn step_way(&mut self, mut way: Way, r: Rect, anchor: Anchor, modal: bool, float: bool) -> Option<Way> {
        let clock = self.env.clock;
        way.start.get_or_insert(clock);
        let now = way.phase(&self.env);
        let look = way.look(&self.env, r, anchor);
        let shown = if now == Phase::Over && !way.on { [0; 4] } else { look.covers(r, self.env.spill(), self.everywhere()) };
        if modal {
            // the scrim is over all of the window
            self.damage_rect(self.window());
        } else if !float || look.grown.is_some() || now == Phase::Over {
            // the host shows the opacity and the place of what is on a surface of its own
            self.damage_rect(way.shown);
            self.damage_rect(shown);
        }
        way.shown = shown;
        (now != Phase::Over).then_some(way)
    }

    /// Every layer and tooltip on its way.
    fn ways(&self) -> impl Iterator<Item = &Way> {
        let tips = [&self.tip_shown, &self.tip_gone].into_iter().flatten().filter_map(|t| t.way.as_ref());
        self.layers.iter().filter_map(|l| l.way.as_ref()).chain(self.leaving.iter().map(|l| &l.way)).chain(tips)
    }

    /// The next thing of all that is on its way: now, or at a time.
    fn next_move(&self) -> Option<Phase> {
        let mut soonest: Option<u32> = None;
        let moving = self.env.moving.borrow();
        let nodes = moving.iter().filter_map(|id| {
            let cell = &self.node(*id)?.motion;
            let m = cell.take()?;
            let next = m.next(&self.env);
            cell.set(Some(m));
            next
        });
        for next in nodes.chain(self.ways().map(|w| w.phase(&self.env))) {
            let Phase::Waits(at) = next else { return Some(Phase::Moves) };
            soonest = Some(soonest.map_or(at, |s| if at.wrapping_sub(s).cast_signed() < 0 { at } else { s }));
        }
        soonest.map(Phase::Waits)
    }

    /// The layout of a node changes as it moves.
    fn arranges(&self, id: NodeId) -> bool {
        self.node(id).is_some_and(|n| {
            let m = n.motion.take();
            let arranges = m.as_ref().is_some_and(|m| m.arranges());
            n.motion.set(m);
            arranges
        })
    }

    /// A node has something on its way: it is looked at in every frame.
    fn list_moving(&mut self, id: NodeId) {
        if let Some(mut m) = self.node(id).and_then(|n| n.motion.take()) {
            if m.moves() && !m.listed {
                m.listed = true;
                self.env.moving.get_mut().push(id);
            }
            self.nodes[id.index as usize].motion.set(Some(m));
        }
    }

    /// The parts of a node are in the places of others: they do not change, they
    /// are other things.
    fn forget_parts(&mut self, id: NodeId) {
        let Some(n) = self.node(id) else { return };
        n.place.first.set(0);
        if let Some(mut m) = n.motion.take() {
            let (r, mut areas) = (self.rect_of(id), self.spare.pop().unwrap_or_default());
            m.forget_parts(&self.env, (r[0], r[1]), |r| areas.push(r));
            self.nodes[id.index as usize].motion.set(Some(m));
            areas.drain(..).for_each(|r| self.damage_seen(id, r));
            self.give_back(areas);
        }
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
        self.shifts.clear();
        self.lowest.0 = 0;
        self.layers.iter_mut().for_each(|l| l.cover = None);
        self.damage.push(self.window());
        for i in 0..self.layers.len() {
            if self.floats(i) {
                self.damage_rect(self.popup_rect(self.rect_of(self.layers[i].root)));
            }
        }
        for i in 0..self.leaving.len() {
            self.damage_rect(self.leaving[i].way.shown);
        }
        for r in [&self.tip_shown, &self.tip_gone].map(|t| t.as_ref().map(|t| t.r)).into_iter().flatten() {
            self.damage_rect(self.popup_rect(r));
        }
    }

    fn damage_tip(&mut self, tip: &Tip) {
        self.damage_rect(inset(tip.r, -self.env.spill()));
        self.damage_rect(tip.way.map_or([0; 4], |w| w.shown));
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
        let r = intersect(r, self.everywhere());
        if is_empty(r) {
            return;
        }
        gather(&mut self.damage, r, Ui::DAMAGE);
    }

    /// Most slides told in one frame.
    const SLIDES: usize = 4;

    /// What `area`, inside the window, shows of a node is `by` pixels away from here on, and
    /// the host may move the pixels. `child` when it is all of its child that moved. What
    /// was to be painted there goes along, and what stands still is painted where it is and
    /// where its picture goes. False when all of the area is to be painted.
    fn shift(&mut self, id: NodeId, area: Rect, by: (i32, i32), child: bool) -> bool {
        let there = |r: Rect| intersect(moved(r, by), area);
        // what shows through a glass stays where it is
        let top = self.top_of(id);
        if is_empty(there(area)) || self.clouds.iter().any(|c| c.0 == Some(top)) {
            return false;
        }
        let Some(still) = self.stands_still(id, area, by, child) else { return false };
        let mut root = id;
        while let Some(parent) = self.node(root).and_then(|n| n.parent) {
            root = parent;
        }
        let root = self.layers.iter().position(|l| l.root == root).filter(|l| self.floats(*l)).map(|_| root);
        // one inside the other: only the last one moves, and what the other left to be painted goes along
        while let Some(at) = self.shifts.iter().position(|s| (s.slide.area != area || s.slide.root != root) && !is_empty(intersect(s.slide.area, area))) {
            let old = self.shifts.swap_remove(at);
            self.damage_rect(old.slide.area);
        }
        let before = self.shifts.iter().position(|s| s.slide.area == area);
        if before.is_none() && self.shifts.len() == Ui::SLIDES {
            return false;
        }
        let spare = self.spare.pop().unwrap_or_default();
        let mut waited = core::mem::replace(&mut self.damage, spare);
        for r in waited.drain(..) {
            let inside = intersect(r, area);
            // a popup may have something to paint at the same place, on its own surface
            if inside != r || self.room.is_some() {
                self.damage_rect(r);
            }
            self.damage_rect(there(inside));
        }
        self.give_back(waited);
        for r in &still.things {
            self.damage_rect(*r);
            self.damage_rect(there(*r));
        }
        for r in still.edges.iter().copied().chain(beside(area, there(area))) {
            self.damage_rect(r);
        }
        self.give_back(still.things);
        self.give_back(still.edges);
        let mut slide = Slide { root, area, dx: by.0, dy: by.1 };
        let mut anchored = self.nodes[id.index as usize].anchored;
        if let Some(at) = before {
            let old = self.shifts.swap_remove(at);
            (slide.dx, slide.dy) = (slide.dx + old.slide.dx, slide.dy + old.slide.dy);
            anchored |= old.anchored;
        }
        if (slide.dx, slide.dy) != (0, 0) {
            self.shifts.push(Shift { slide, anchored });
        }
        true
    }

    /// Finds what does not go along when `area` moves: what is below and above the
    /// component, down to what covers it all. `None` when too much is on its way there.
    fn stands_still(&mut self, id: NodeId, area: Rect, by: (i32, i32), child: bool) -> Option<Still> {
        // from the root down, with what is given to each
        let mut path = Vec::with_capacity(16);
        let mut at = Some(id);
        while let Some(id) = at {
            path.push((id, State::NONE, Inherited::default()));
            at = self.node(id)?.parent;
        }
        path.reverse();
        let layer = self.layers.iter().position(|l| l.root == path[0].0);
        // a layer that comes or goes
        if path[0].0 != self.root && layer.is_none_or(|l| self.layers[l].way.is_some()) {
            return None;
        }
        let mut still = Still::new(area, by, self.env.scale(), [(); 2].map(|()| self.spare.pop().unwrap_or_default()));
        still.mirrored = self.env.rtl;
        self.env.probing.set(true);
        let (mut inherited, mut above, mut fades) = (State::NONE, Inherited::default(), false);
        for i in 0..path.len() {
            let (id, next) = (path[i].0, path.get(i + 1).map(|n| n.0));
            let state = self.state_of(id, inherited);
            (path[i].1, path[i].2) = (state, above);
            self.probe(id, state, above, false, &mut still);
            let n = &self.nodes[id.index as usize];
            fades |= next.is_some() && self.fades(id);
            // those painted before the next one may be covered by it
            for c in n.children.iter().take_while(|c| Some(**c) != next).filter(|_| next.is_some() || !child) {
                self.probe_tree(*c, &mut still);
            }
            if let (Some(next), Some(w)) = (next, &n.widget) {
                inherited = state.only(State::DISABLED.with(State::NESTED)).when(w.card_under(&self.env, n.place.rect.get(), next), State::NESTED);
                above = w.inherit(&self.env, state, above);
            }
        }
        // below a layer is something else, that shows where the layer has nothing
        let seen_through = layer.is_some() && !still.covered;
        for (i, &(id, state, above)) in path.iter().enumerate().rev() {
            if let Some((next, ..)) = path.get(i + 1) {
                for c in self.children(id).iter().skip_while(|c| *c != next).skip(1) {
                    self.probe_tree(*c, &mut still);
                }
            }
            self.probe(id, state, above, true, &mut still);
        }
        // over a popup with a surface of its own there is nothing
        if layer.is_none_or(|l| !self.floats(l)) {
            self.probe_layers(layer.map_or(0, |l| l + 1), &mut still);
        }
        self.env.probing.set(false);
        for (n, ink) in &self.inks {
            if let Some((_, r)) = ink.area.filter(|_| path.iter().any(|p| p.0 == *n)) {
                still.thing(r);
            }
        }
        (!fades && !seen_through).then_some(still)
    }

    /// Something of a node other than what glides is on its way.
    fn fades(&self, id: NodeId) -> bool {
        self.node(id).is_some_and(|n| {
            let m = n.motion.take();
            let moves = m.as_ref().is_some_and(|m| m.moves());
            n.motion.set(m);
            moves
        })
    }

    /// Paints a node without what is in it, on what notes where things stand.
    fn probe(&mut self, id: NodeId, state: State, inherited: Inherited, over: bool, still: &mut dyn Target) {
        let n = &self.nodes[id.index as usize];
        let (rect, clip) = (n.place.rect.get(), still.clip());
        let Some(widget) = n.widget.as_ref().filter(|w| w.paints()) else { return };
        let mut child_rects = self.spare.pop().unwrap_or_default();
        child_rects.extend(n.children.iter().map(|c| self.nodes[c.index as usize].place.rect.get()));
        self.env.motion.replace(n.motion.take());
        self.env.watch(rect);
        let cx = &mut Paint { target: still, env: &mut self.env, rect, child_rects: &child_rects, state, focused: self.focus == Some(id), inherited };
        if over { widget.paint_over(cx) } else { widget.paint(cx) }
        n.motion.set(self.env.motion.take());
        still.set_clip(clip);
        self.give_back(child_rects);
    }

    /// Notes a component beside the one that scrolls, and what is in it, by its place.
    fn probe_tree(&self, id: NodeId, still: &mut Still) {
        let Some(n) = self.node(id) else { return };
        let (r, clip) = (n.place.rect.get(), still.clip());
        if !n.visible || is_empty(r) || is_empty(intersect(inset(n.place.bound.get(), -self.env.spill()), clip)) {
            return;
        }
        if n.widget.as_ref().is_none_or(|w| w.paints()) {
            still.thing(inset(r, -self.reach(id).out));
        }
        if n.widget.as_ref().is_some_and(|w| w.clips()) {
            still.set_clip(intersect(clip, r));
        }
        if !is_empty(still.clip()) {
            n.children.iter().for_each(|c| self.probe_tree(*c, still));
        }
        still.set_clip(clip);
    }

    /// The layers from one on, with those that go away over them, and the tooltips.
    fn probe_layers(&self, from: usize, still: &mut Still) {
        let spill = self.env.spill();
        let open = self.layers.iter().enumerate().skip(from).filter(|(i, _)| !self.floats(*i)).map(|(_, l)| (l.root, l.how.modal, l.way));
        let gone = self.leaving.iter().filter(|l| l.above >= from && (self.room.is_none() || l.how.modal)).map(|l| (l.root, l.how.modal, Some(l.way)));
        for (root, modal, way) in open.chain(gone) {
            if modal {
                self.env.part(still, Part::Common(crate::Common::Scrim), self.window(), State::NONE);
            }
            still.thing(inset(self.node(root).map_or([0; 4], |n| n.place.bound.get()), -spill));
            still.thing(way.map_or([0; 4], |w| w.shown));
        }
        for tip in [&self.tip_shown, &self.tip_gone].into_iter().flatten().filter(|_| self.room.is_none()) {
            still.thing(inset(tip.r, -spill));
            still.thing(tip.way.map_or([0; 4], |w| w.shown));
        }
    }

    /// The rows of a component, in `rows`, went `by` pixels away from where they were
    /// seen last. `area` is all that goes with them, bar included. In an event
    /// everything of the component is as it is at once.
    fn rows_scrolled(&mut self, id: NodeId, area: Rect, rows: Rect, by: (i32, i32), event: bool) {
        let Some(n) = self.node(id) else { return };
        let (r, mut m) = (n.place.rect.get(), n.motion.take().unwrap_or_default());
        if event {
            (self.no_ink, self.scrolled) = (true, Some(id));
        }
        // the rows went from under the press it was showing
        while let Some(at) = self.inks.iter().position(|(n, ink)| *n == id && (event || ink.area.is_some_and(|(_, r)| by != (0, 0) && !is_empty(intersect(r, rows))))) {
            self.end_ink(at);
        }
        // one that was not painted yet goes along
        self.inks.iter_mut().filter(|(n, ink)| *n == id && ink.area.is_none() && ink.at.is_some_and(|(x, y)| contains(rows, x, y))).for_each(|(_, ink)| ink.follow(by));
        let inside = |q: Rect| moved(q, (-r[0], -r[1]));
        let (all, settled) = if event { (r, Settled::All) } else { (area, Settled::Rows) };
        let mut areas = self.spare.pop().unwrap_or_default();
        let known = m.scroll(&self.env, (r[0], r[1]), self.env.frames.wrapping_add(1).max(1), (inside(all), inside(rows), by), settled, |r| areas.push(r));
        self.nodes[id.index as usize].motion.set(Some(m));
        areas.drain(..).for_each(|r| self.damage_seen(id, r));
        self.give_back(areas);
        let seen = self.seen_of(id, rows);
        if !known {
            self.forget_parts(id);
            self.damage_node(id);
        } else if by != (0, 0) && !is_empty(seen) && !self.shift(id, seen, by, false) {
            self.damage_rect(seen);
        }
    }

    /// Marks a node and what it may paint around itself.
    fn damage_node(&mut self, id: NodeId) {
        let r = self.rect_of(id);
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
            let r = inset(self.rect_of(child), -self.reach(child).out);
            if !is_empty(self.rect_of(child)) && intersect(r, done) != r {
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

    /// Something of a node changed: it is painted also where a layer covers it, to know how it is.
    fn note_change(&mut self, id: NodeId) {
        if self.lowest.0 > 0 {
            self.lowest.0 = self.lowest.0.min(self.layer_of(id).map_or(0, |l| l + 1));
        }
    }

    /// Marks what shows of a rectangle that a node paints in.
    fn damage_seen(&mut self, id: NodeId, r: Rect) {
        let window = intersect(r, self.everywhere());
        if is_empty(window) {
            return;
        }
        self.note_change(id);
        // its surface may be another one now
        if let Some(l) = self.layers.iter_mut().find(|l| l.root == id && l.cover.is_some_and(|c| intersect(c.1, r) == c.1)) {
            l.cover = None;
        }
        if !self.damage.iter().any(|d| intersect(*d, window) == window) {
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
            self.damage_seen(id, inset(self.rect_of(id), -self.env.spill()));
        }
    }

    fn forget_reach(&mut self) {
        self.nodes.iter_mut().for_each(|n| n.reach = None);
    }

    /// After a change of the pointer or an action: a widget that repaints its
    /// items has already asked for what it needs.
    fn damage_change(&mut self, id: NodeId) {
        let Some((n, w)) = self.node(id).and_then(|n| Some((n, n.widget.as_ref()?))) else { return };
        if w.repaints_items() {
            return;
        }
        let r = n.place.rect.get();
        let part = w.state_rect(&self.env, r);
        if part == r || is_empty(r) {
            self.damage_node(id);
        } else {
            self.damage_seen(id, inset(part, -self.reach(id).item));
        }
    }

    /// Forgets the tooltip, and what it covered is painted again.
    fn drop_tip(&mut self) {
        self.tip = None;
        if let Some(mut tip) = self.tip_shown.take() {
            self.damage_tip(&tip);
            // one that was still coming goes from where it is
            tip.way = self.way_out(tip.way, Part::Common(crate::Common::Tooltip));
            if tip.way.is_some()
                && let Some(older) = self.tip_gone.replace(tip)
            {
                self.damage_tip(&older);
            }
        }
    }

    /// How something goes, when the theme shows it.
    fn way_out(&self, way: Option<Way>, part: Part) -> Option<Way> {
        let from = way.map_or([ONE; 4], |w| w.values(&self.env));
        let mut out = Way::new(part, false, from);
        out.shown = way.map_or([0; 4], |w| w.shown);
        self.passes(out)
    }

    fn passes(&self, way: Way) -> Option<Way> {
        (self.env.ticked && !self.env.hurried && !way.is_none(&self.env)).then_some(way)
    }

    /// What must be painted again, as few rectangles; empty when nothing
    /// changed. The host paints the window once for each, with it as the clip:
    /// what is outside stays from the last time.
    pub fn take_damage(&mut self) -> Vec<Rect> {
        self.gather_damage();
        self.drop_shifts();
        let mut damage = core::mem::take(&mut self.damage);
        self.turn_damage(&mut damage);
        damage
    }

    /// The same in a list of the host, whose memory is used again at every
    /// frame.
    pub fn take_damage_in(&mut self, out: &mut Vec<Rect>) {
        self.gather_damage();
        self.drop_shifts();
        out.clear();
        out.append(&mut self.damage);
        self.turn_damage(out);
    }

    /// The same for a host that can move pixels on the screen: what scrolled is moved, and only
    /// what came in, or really changed, is painted. The host first does every
    /// one of `slides`, in any order, since they do not overlap, and then paints `damage`:
    ///
    /// ```
    /// # use uui_core::{Scroll, Spacer, Rect, Slide, Ui};
    /// # fn show(ui: &mut Ui, screen: &mut [u32], width: usize, slides: &mut Vec<Slide>, damage: &mut Vec<Rect>) {
    /// ui.take_slides(1, slides, damage);
    /// for s in slides.iter() {
    ///     uui_render_soft::slide(screen, width, s.from(), s.dx, s.dy);
    /// }
    /// // and then what is in `damage`, as always
    /// # }
    /// # let mut ui = uui_testkit::ui(Box::new(uui_testkit::Plain::default()), Box::new(uui_testkit::Plain::default()), (100, 100), Scroll::new());
    /// # let root = ui.root();
    /// # ui.add(root, Spacer(500));
    /// # let (mut slides, mut damage, mut screen) = (Vec::new(), Vec::new(), vec![0; 10_000]);
    /// # show(&mut ui, &mut screen, 100, &mut slides, &mut damage);
    /// # assert_eq!((slides.len(), &damage[..]), (0, &[[0, 0, 100, 100]][..]));
    /// ui.wheel(10, 10, 20);
    /// # show(&mut ui, &mut screen, 100, &mut slides, &mut damage);
    /// // the content went 20 pixels up, beside the scroll bar
    /// assert_eq!((slides[0].dx, slides[0].dy), (0, -20));
    /// ```
    ///
    /// - The picture that moves is the one on the screen, with all that is over it:
    ///   `damage` counts with that. So it is all or nothing: a host that cannot move
    ///   one (part of the window is under another, say) adds its `area` to what it paints.
    /// - `damage` may have places inside an `area`, such as the row under the pointer. Where the pixels that move are
    ///   seen while they do, a host leaves these out of the move, or they would change twice.
    /// - `tile` is the side of the block by which the screen dithers gradients and images, as
    ///   `uui_render_soft::Pixel::TILE`, and 1 where it does not. An area with any of them
    ///   moves only by whole blocks, and is painted otherwise.
    /// - What scrolls in a popup with a surface of its own ([`Ui::set_layer_room`]) is moved
    ///   there: see [`Slide::root`].
    pub fn take_slides(&mut self, tile: i32, slides: &mut Vec<Slide>, damage: &mut Vec<Rect>) {
        self.gather_damage();
        slides.clear();
        for Shift { slide, anchored } in core::mem::take(&mut self.shifts) {
            let whole = |side: i32| slide.dx % side == 0 && slide.dy % side == 0;
            let paints: i64 = self.damage.iter().map(|d| area_of(intersect(*d, slide.area))).sum();
            // with almost all of it to be painted there is no use in moving the rest
            if is_empty(slide.from()) || paints * 4 > area_of(slide.area) * 3 || (anchored & PATTERNED != 0 && !whole(8)) || (anchored & BLENDED != 0 && !whole(tile.max(1))) {
                self.damage_rect(slide.area);
            } else {
                slides.push(slide);
            }
        }
        damage.clear();
        damage.append(&mut self.damage);
        self.turn_damage(damage);
        if self.env.rtl {
            slides.iter_mut().for_each(|s| (s.area, s.dx) = (mirrored(s.area, self.size.0), -s.dx));
        }
    }

    /// Nobody moves the pixels: they are painted.
    fn drop_shifts(&mut self) {
        while let Some(s) = self.shifts.pop() {
            self.damage_rect(s.slide.area);
        }
    }

    fn gather_damage(&mut self) {
        self.layout();
        self.env.frames = self.env.frames.wrapping_add(1).max(1);
        if self.env.moves(Animation::Progress) {
            for i in 0..self.moving.len() {
                let id = self.moving[i];
                if self.moves(id) {
                    let out = self.nodes[id.index as usize].reach.map_or(self.env.spill(), |r| r.out);
                    self.damage_seen(id, inset(self.rect_of(id), -out));
                }
            }
        }
        self.move_ink();
        self.step_motion();
        self.clear_clouds();
        self.lowest = (usize::MAX, self.lowest.0);
    }

    /// A node that is painted again at every tick: not one that is scrolled away or outside the window, which would only keep the host awake.
    fn moves(&self, id: NodeId) -> bool {
        self.node(id).is_some_and(|n| n.visible && !is_empty(n.place.rect.get()) && n.widget.as_ref().is_some_and(|w| w.animates()) && !is_empty(self.seen_of(id, n.place.rect.get())))
    }

    // ----- ink -----

    /// Starts to show a press on a node. Those before it go on to their end.
    fn start_ink(&mut self, id: NodeId, at: Option<(i32, i32)>) {
        self.release_ink();
        // with less motion the pressed state is enough
        if self.env.ticked && !self.env.hurried && self.env.moves(Animation::Ripple) && !self.no_ink && self.node(id).is_some() {
            if self.inks.len() == INKS {
                // the oldest, but before it one that shows nowhere: a press where the node paints no part
                self.end_ink(self.inks.iter().position(|(_, k)| k.area.is_none() && k.up.is_some()).unwrap_or(0));
            }
            let up = at.is_none().then_some(self.env.clock);
            self.inks.push((id, LiveInk { at, down: self.env.clock, up, area: None, step: None, place: [0; 4] }));
            self.damage_change(id);
            if let Some((x, y)) = at.filter(|_| self.node(id).and_then(|n| n.widget.as_ref()).is_some_and(|w| w.repaints_items())) {
                // it may not ask for the item that is pressed, when nothing else of it changes: the paint of the pixel there finds the
                // part, and then all of that is asked for
                self.damage_seen(id, [x, y, x + 1, y + 1]);
            }
        }
    }

    /// Ends one, and what is below it is painted.
    fn end_ink(&mut self, at: usize) {
        if let (_, LiveInk { area: Some((_, r)), .. }) = self.inks.remove(at) {
            self.damage_rect(r);
        }
    }

    /// Ends those of a node: what it shows is not where it was.
    fn drop_ink(&mut self, id: NodeId) {
        while let Some(at) = self.inks.iter().position(|(n, _)| *n == id) {
            self.end_ink(at);
        }
    }

    /// The button went up, or the pointer left what was pressed.
    fn release_ink(&mut self) {
        let clock = self.env.clock;
        for (_, ink) in self.inks.iter_mut().filter(|(_, ink)| ink.up.is_none()) {
            ink.up = Some(clock);
            // with no part that took it there is nothing to go away
            if ink.area.is_some() {
                ink.step = ink.step.map(|_| InkStep::Moving);
            }
        }
    }

    /// The parts the presses move over are painted again at every tick.
    fn move_ink(&mut self) {
        let mut at = 0;
        while let Some((id, ink)) = self.inks.get(at).copied() {
            if !self.shown(id) || !self.env.moves(Animation::Ripple) || ink.step == Some(InkStep::Done) {
                self.end_ink(at);
                continue;
            }
            if ink.step == Some(InkStep::Moving)
                && let Some((_, r)) = ink.area
            {
                let r = intersect(r, self.room_of(id));
                if is_empty(r) {
                    self.end_ink(at);
                    continue;
                }
                self.note_change(id);
                self.damage_rect(r);
            }
            at += 1;
        }
    }

    /// Where a node can be seen to paint. A part of it may be larger: the row of a table is as wide as all its columns.
    fn room_of(&self, id: NodeId) -> Rect {
        self.seen_of(id, inset(self.rect_of(id), -self.reach(id).out))
    }

    /// After a layout: a press shown in what moved away, or shows no more, ends,
    /// since no paint would come to end it.
    fn check_ink(&mut self) {
        let mut at = 0;
        while let Some((id, ink)) = self.inks.get(at).copied() {
            let (old, now) = (ink.place, self.nodes[id.index as usize].place.rect.get());
            let gone = match ink.area {
                Some(_) if now[..2] != old[..2] => true,
                Some(_) if now != old => {
                    // another size: the paint finds the part again
                    let ink = &mut self.inks[at].1;
                    (ink.area, ink.step) = (None, None);
                    false
                }
                Some((_, area)) => is_empty(self.seen_of(id, area)),
                None => {
                    // not painted yet: it goes along with what was pressed
                    self.inks[at].1.follow((now[0] - old[0], now[1] - old[1]));
                    false
                }
            };
            if gone || !self.shown(id) { self.end_ink(at) } else { at += 1 }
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
        let float = self.room.is_some() && (self.layers.iter().any(|l| l.root == top && !l.how.modal) || self.leaving.iter().any(|l| l.root == top && !l.how.modal));
        intersect(seen, if float { self.everywhere() } else { self.window() })
    }

    fn ink_moves(&self) -> bool {
        self.inks.iter().any(|(_, ink)| ink.step == Some(InkStep::Moving))
    }

    /// Next event of a component.
    pub fn poll(&mut self) -> Option<UiEvent> {
        self.events.pop_front()
    }

    // ----- layers -----

    /// Opens a layer above the screen; what happens in it is told to `owner`
    /// ([`Event::Layer`]), or comes out as events when there is none.
    ///
    /// Its anchor is on the screen, as [`Ui::rect`] tells it; [`EventCx::open`] takes one as the
    /// component sees it.
    pub fn open_layer(&mut self, widget: Box<dyn Widget>, how: Layer, owner: Option<NodeId>) -> NodeId {
        let how = if self.env.rtl { Layer { anchor: how.anchor.turned(self.size.0), ..how } } else { how };
        self.open(widget, how, owner)
    }

    fn open(&mut self, widget: Box<dyn Widget>, how: Layer, owner: Option<NodeId>) -> NodeId {
        self.open_so(widget, how, owner, true)
    }

    /// The same; it only comes little by little when it does not take the place of another.
    fn open_so(&mut self, widget: Box<dyn Widget>, how: Layer, owner: Option<NodeId>, comes: bool) -> NodeId {
        self.cancel();
        if how.stays() && owner.is_none() {
            self.dismiss_light();
        }
        let part = widget.surface().unwrap_or_else(|| surface_of(how.anchor, how.modal));
        let root = self.insert(None, widget);
        let previous_focus = self.focus;
        let way = if comes { self.passes(Way::new(part, true, [0; 4])) } else { None };
        if how.stays() && previous_focus.is_some_and(|f| self.layer_of(f).is_none_or(|at| !self.layers[at].how.stays())) {
            self.below = previous_focus;
        }
        self.layers.push(OpenLayer { root, owner, how, previous_focus, away: false, kept_focus: None, at: None, pending_focus: how.takes_focus, way, cover: None });
        if how.stays() {
            self.go_beside(Some(root));
        }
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

    /// Closes the layer with this root and those opened from it. For the app it
    /// is gone at once, with its nodes; the theme may still show it going, over
    /// what is below, where nothing reaches it.
    pub fn close_layer(&mut self, root: NodeId) {
        self.close_so(root, true);
    }

    /// The same; it is only seen going when nothing takes its place.
    fn close_so(&mut self, root: NodeId, goes: bool) {
        let Some(at) = self.layers.iter().position(|l| l.root == root) else { return };
        let layer = self.layers.remove(at);
        self.lowest.0 = 0;
        if layer.how.modal {
            self.damage_all();
        } else {
            self.damage_tree(root);
        }
        while let Some(child) = self.layers.iter().find(|l| l.owner.is_some_and(|o| self.top_of(o) == root)).map(|l| l.root) {
            self.close_so(child, goes);
        }
        let had_focus = self.focus.map_or(layer.how.takes_focus && !layer.away, |f| self.top_of(f) == root);
        let part = self.node(root).and_then(|n| n.widget.as_ref()).and_then(|w| w.surface()).unwrap_or_else(|| surface_of(layer.how.anchor, layer.how.modal));
        // one that nobody saw does not go little by little
        let began = layer.way.filter(|w| w.start.is_some());
        let seen = self.node(root).is_some_and(|n| (n.place.first.get() != 0 || began.is_some()) && !is_empty(n.place.rect.get()));
        // one on its way in was not yet at its place
        self.damage_rect(began.map_or([0; 4], |w| w.shown));
        match self.way_out(layer.way, part).filter(|_| seen && goes) {
            Some(way) => {
                let new = self.rename(root, None);
                self.leaving.push(Leaving { root: new, name: root, how: layer.how, above: at, way });
            }
            None => self.free_tree(root),
        }
        if had_focus {
            let is_there = |f: &NodeId| self.node(*f).is_some();
            // it may have been in another one that stayed open and is closed now
            let below = self.below.filter(|_| layer.how.stays());
            let back = layer.previous_focus.filter(is_there).or(below.filter(is_there));
            self.focus_on(back);
        }
        self.dirty_layout = true;
    }

    /// Puts a layer somewhere else: its top left corner, as [`Ui::rect`] tells it. It never goes out of the window, nor
    /// when that gets smaller: there it is moved in, and goes back when there is room again.
    pub fn move_layer(&mut self, root: NodeId, x: i32, y: i32) {
        self.layout();
        let r = self.rect_of(root);
        self.put_layer(root, if self.env.rtl { (self.size.0 - (r[2] - r[0])).saturating_sub(x) } else { x }, y);
    }

    /// The same, from the side the window reads from.
    fn put_layer(&mut self, root: NodeId, x: i32, y: i32) {
        let Some(at) = self.layers.iter().position(|l| l.root == root) else { return };
        let (r, area) = (self.rect_of(root), self.area_of(at));
        let r = place_layer(Anchor::At(x, y), (r[2] - r[0], r[3] - r[1]), area, area, 0);
        if self.layers[at].at.replace((r[0], r[1])) != Some((r[0], r[1])) {
            self.dirty_layout = true;
        }
    }

    /// Where a layer may be.
    fn area_of(&self, layer: usize) -> Rect {
        self.room.filter(|_| self.floats(layer)).unwrap_or(self.window())
    }

    /// The layer that has the keyboard: the last one that is not a message, nor one that stays open while something else is used.
    fn keyboard(&self) -> Option<usize> {
        self.layers.iter().rposition(|l| !l.how.is_message() && !l.away)
    }

    /// The keyboard goes to a layer that stays open, which comes to the front of the others like it, or to what is below
    /// all of them.
    fn go_beside(&mut self, root: Option<NodeId>) {
        for i in 0..self.layers.len() {
            let l = &mut self.layers[i];
            let away = l.how.stays() && Some(l.root) != root;
            if l.away != away {
                (l.away, l.pending_focus) = (away, l.pending_focus && !away);
                let changed = l.root;
                self.damage_node(changed);
            }
        }
        let Some(from) = self.layers.iter().position(|l| Some(l.root) == root) else { return };
        let to = self.layers.iter().rposition(|l| l.how.stays()).unwrap_or(from);
        if from < to {
            let layer = self.layers.remove(from);
            self.damage_tree(layer.root);
            self.layers.insert(to, layer);
            self.lowest.0 = 0;
        }
    }

    /// Notes where the focus is going, among the layers that stay open and what is below them. In a menu, or in a dialog that
    /// is over them, the keyboard is still of the one it was in.
    fn note_focus(&mut self, id: NodeId) {
        let at = self.layer_of(id);
        match at.map(|at| self.layers[at].how) {
            Some(how) if how.stays() => {
                let at = at.unwrap_or_default();
                if self.layers[at].away {
                    self.layers[at].previous_focus = self.focus.or(self.below);
                }
                self.layers[at].kept_focus = Some(id);
                self.go_beside(Some(self.layers[at].root));
            }
            None if self.top_of(id) == self.root => self.focus_below(id),
            Some(how) if how.modal && self.layers.iter().rposition(|l| l.how.stays()) > at => self.focus_below(id),
            _ => {}
        }
    }

    fn focus_below(&mut self, id: NodeId) {
        self.below = Some(id);
        self.go_beside(None);
    }

    /// Gives the focus back to who had it last in a layer that stays open, or below all of them for `None`. To one where nobody
    /// had it, it goes to the first that takes it: in a layer always, and below when `first`.
    fn focus_beside(&mut self, root: Option<NodeId>, first: bool) {
        let base = self.layers.iter().rfind(|l| l.how.modal).map_or(self.root, |l| l.root);
        let (tree, last) = match root {
            Some(root) => (root, self.layers.iter().find(|l| l.root == root).and_then(|l| l.kept_focus)),
            None => (base, self.below),
        };
        let last = last.filter(|f| self.shown(*f) && self.enabled(*f) && self.top_of(*f) == tree);
        let to = last.or_else(|| self.focus_order(tree).first().copied().filter(|_| first || root.is_some()));
        self.focus_on(to);
        if to.is_none() {
            self.go_beside(root);
        }
    }

    /// F6: from what is below to each of the layers that stay open, and round. False when there are none, or something over
    /// them has the keyboard.
    fn next_beside(&mut self, back: bool) -> bool {
        let modal = self.layers.iter().rposition(|l| l.how.modal);
        let now = self.keyboard();
        if now > modal && now.is_some_and(|at| self.layers[at].how.light && self.layers[at].how.takes_focus) {
            return false;
        }
        let mut all: Vec<Option<NodeId>> = self.layers.iter().skip(modal.map_or(0, |m| m + 1)).filter(|l| l.how.stays()).map(|l| Some(l.root)).collect();
        if all.is_empty() {
            return false;
        }
        self.dismiss_light();
        // they change places when they come to the front, and the turn of each does not
        all.sort_by_key(|id| id.map(|id| id.index));
        all.insert(0, None);
        let here = self.keyboard().map(|at| self.layers[at].root);
        let at = all.iter().position(|r| *r == here).unwrap_or(0);
        self.focus_beside(all[(at + if back { all.len() - 1 } else { 1 }) % all.len()], true);
        if let Some(focus) = self.focus {
            let r = self.rect_of(focus);
            self.reveal(focus, r);
        }
        true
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
        if self.given_room != room {
            let other = self.room.is_some() != room.is_some();
            self.given_room = room;
            self.room = room.map(|r| self.turned(r));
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
        let mut all = Vec::new();
        let mut add = |root, body, how: Option<Layer>, anchor, way: Option<Way>, leaving: bool| {
            let rect = self.popup_rect(body);
            if !is_empty(rect) {
                // before its first frame it is as it starts
                let look = way.map(|w| Way { start: w.start.or(Some(self.env.clock)), ..w }.look(&self.env, body, anchor));
                let (light, takes_focus) = how.filter(|_| !leaving).map_or((false, false), |h| (h.light, h.takes_focus));
                let (dx, dy) = look.map_or((0, 0), |l| l.offset);
                let offset = (if self.env.rtl { -dx } else { dx }, dy);
                all.push(PopupLayer { root, rect: self.turned(rect), body: self.turned(body), light, takes_focus, leaving, opacity: look.map_or(255, |l| l.opacity), offset });
            }
        };
        for i in 0..=self.layers.len() {
            for l in self.leaving.iter().filter(|l| self.goes_after(l, i) && self.room.is_some() && !l.how.modal) {
                add(Some(l.name), self.rect_of(l.root), Some(l.how), l.how.anchor, Some(l.way), true);
            }
            if i < self.layers.len() && self.floats(i) {
                let l = &self.layers[i];
                let how = Layer { takes_focus: l.how.takes_focus && !l.away, ..l.how };
                add(Some(l.root), self.rect_of(l.root), Some(how), l.how.anchor, l.way, false);
            }
        }
        if self.room.is_some()
            && let Some(tip) = self.tip_shown.as_ref().or(self.tip_gone.as_ref())
        {
            add(None, tip.r, None, tip.at, tip.way, self.tip_shown.is_none());
        }
        all
    }

    /// A layer on its way out is painted before the `i`th open one.
    fn goes_after(&self, l: &Leaving, i: usize) -> bool {
        l.above.min(self.layers.len()) == i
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
            self.forget_motion();
            if self.env.rtl && self.pointer != (AWAY, AWAY) {
                // it stays where it is on the screen
                self.pointer_turned |= width != self.size.0;
                self.pointer.0 += width - self.size.0;
            }
            self.size = (width, height);
            self.env.window = self.size;
            self.room = self.given_room.map(|r| self.turned(r));
            self.relayout();
        }
    }

    /// Size a component wants, at most `max` (a side may be `UNBOUNDED`), for a
    /// host that sizes its window by what is in it. It is the size it has when what
    /// moves has come to its end: a panel that was just opened answers as open.
    pub fn measure(&mut self, id: NodeId, max: Extent) -> Extent {
        if self.node(id).is_none() {
            return (0, 0);
        }
        self.look_at_touched();
        // the sizes kept on the way are of another moment
        for i in 0..self.env.moving.get_mut().len() {
            let id = self.env.moving.get_mut()[i];
            if self.arranges(id) {
                self.invalidate(id);
            }
        }
        let (changes, moving, ends) = (RefCell::default(), RefCell::default(), RefCell::default());
        let pass = &Pass { nodes: &self.nodes, run: self.run, changes: &changes, moving: &moving, ends: Some(&ends) };
        let size = Measure { pass, env: &mut self.env, id }.child(id, max);
        // and those of the end are not for the layout of now
        for id in ends.into_inner() {
            self.invalidate(id);
        }
        // what a component notes while measuring is for the size it has
        self.dirty_layout = true;
        size
    }

    fn run_layout(&mut self) {
        self.dirty_layout = false;
        // 0 is of the nodes never placed
        self.run = self.run.wrapping_add(1).max(1);
        for i in 0..self.inks.len() {
            self.inks[i].1.place = self.rect_of(self.inks[i].0);
        }
        let (window, spill) = (self.window(), self.env.spill());
        let changes = RefCell::new(core::mem::take(&mut self.changes));
        let moving = RefCell::new(core::mem::take(&mut self.moving));
        let pass = &Pass { nodes: &self.nodes, run: self.run, changes: &changes, moving: &moving, ends: None };
        Arrange { m: Measure { pass, env: &mut self.env, id: self.root } }.place(self.root, window);
        for (i, l) in self.layers.iter().enumerate() {
            let area = self.area_of(i);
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
            let r = place_layer(l.at.map_or(l.how.anchor, |(x, y)| Anchor::At(x, y)), (mw, mh), area, window, self.env.px(16));
            Arrange { m: Measure { pass, env: &mut self.env, id: l.root } }.place(l.root, r);
        }
        let mut moving = moving.into_inner();
        moving.retain(|id| self.node(*id).and_then(|n| n.widget.as_ref()).is_some_and(|w| w.animates()));
        self.moving = moving;
        let mut changes = changes.into_inner();
        // where things were comes before the pixels move
        let mut slid = false;
        // the children of one component come together: it is asked once
        let mut asked = (None, false);
        for i in 0..changes.len() {
            if let Some(by) = changes[i].by {
                let what = Some((self.node(changes[i].id).and_then(|n| n.parent), by));
                if asked.0 != what {
                    asked = (what, self.slides(&changes, i));
                }
                if !asked.1 {
                    self.know_again(changes[i].id, None);
                    changes[i].by = None;
                }
            }
            let c = &changes[i];
            slid |= c.by.is_some();
            if c.by.is_none() && !is_empty(c.old) && self.node(c.id).is_some_and(|n| c.old != if c.whole { n.place.bound.get() } else { n.place.rect.get() }) {
                self.damage_seen(c.id, inset(c.old, -spill));
            }
        }
        let mut asked = (None, false);
        for c in changes.iter_mut().filter(|_| slid) {
            let (Some(by), Some(parent)) = (c.by, self.node(c.id).and_then(|n| n.parent)) else { continue };
            if asked.0 != Some(parent) {
                asked = (Some(parent), self.slide_children(parent, by));
            }
            c.by = c.by.filter(|_| asked.1);
        }
        // a parent may paint around its children: it is painted again with them
        for Change { id, old, whole, by } in changes.drain(..) {
            let Some(n) = self.node(id) else { continue };
            let (now, parent) = (if whole { n.place.bound.get() } else { n.place.rect.get() }, n.parent);
            if by.is_some() {
                parent.into_iter().for_each(|p| self.nodes[p.index as usize].place.around.set(self.run));
                continue;
            }
            if now != old {
                if !is_empty(now) {
                    self.damage_seen(id, inset(now, -spill));
                }
                // once for all its children, since it may look at each of them
                if let Some(parent) = parent
                    && self.node(parent).is_some_and(|n| n.place.around.replace(self.run) != self.run && n.widget.as_ref().is_none_or(|w| w.paints()))
                {
                    self.damage_node(parent);
                }
            }
        }
        self.changes = changes;
        self.check_ink();
        self.cancel_dead();
        if self.tip.is_some_and(|(id, ..)| !self.shown(id)) {
            self.drop_tip();
        }
        if let Some(focus) = self.focus
            && !self.shown(focus)
        {
            let above = self.closest(focus, |id, n| id != focus && self.shown(id) && n.widget.as_ref().is_some_and(|w| w.focusable()));
            self.focus_on(above);
        }
    }

    /// A child that moved in this layout went with all the others of a parent that scrolls and is where it was.
    fn slides(&self, changes: &[Change], at: usize) -> bool {
        let parent = |id: NodeId| self.node(id).and_then(|n| n.parent);
        let Some((id, p)) = parent(changes[at].id).and_then(|id| Some((id, self.node(id)?))) else { return false };
        if p.place.noted.get() == self.run || !p.widget.as_ref().is_some_and(|w| w.scrolls()) {
            return false;
        }
        let seen = p.children.iter().filter(|c| !is_empty(self.rect_of(**c))).count();
        seen == changes.iter().filter(|c| c.by == changes[at].by && parent(c.id) == Some(id) && !is_empty(self.rect_of(c.id))).count()
    }

    /// The host is to move the pixels of all the children of a component that scrolls. False when
    /// they are to be painted.
    fn slide_children(&mut self, id: NodeId, by: (i32, i32)) -> bool {
        let view = self.rect_of(id);
        let Some(r) = self.children(id).iter().map(|c| self.rect_of(*c)).filter(|r| !is_empty(*r)).reduce(join) else { return false };
        // they go along one side, and what is after them there stays: the bar
        let area = match by {
            (0, _) => [view[0], view[1], r[2], view[3]],
            (_, 0) => [view[0], view[1], view[2], r[3]],
            _ => return false,
        };
        let area = intersect(area, view);
        let seen = self.seen_of(id, area);
        while let Some(at) = self.inks.iter().position(|(n, ink)| ink.area.is_some() && *n != id && self.is_within(*n, id)) {
            self.end_ink(at);
        }
        let moves = !is_empty(seen) && self.shift(id, seen, by, true);
        if moves {
            beside(view, area).into_iter().filter(|r| !is_empty(*r)).for_each(|r| self.damage_seen(id, r));
        } else {
            // where they were
            self.damage_rect(self.seen_of(id, view));
        }
        self.children(id).iter().for_each(|c| self.know_again(*c, moves.then_some(seen)));
        moves
    }

    /// After all of a node moved: what is painted in it may be there for the first time. What
    /// went along with its pixels, and is in `kept`, was there, and is only new in the next frame.
    fn know_again(&self, id: NodeId, kept: Option<Rect>) {
        let n = &self.nodes[id.index as usize];
        let kept = kept.filter(|k| !is_empty(intersect(*k, n.place.bound.get())));
        let known = kept.is_some_and(|k| !is_empty(intersect(k, n.place.rect.get()))) && n.place.first.get() != 0;
        n.place.first.set(if known { self.env.frames.wrapping_add(1).max(1) } else { 0 });
        n.children.iter().for_each(|c| self.know_again(*c, kept));
    }

    /// Visible, with all its ancestors, in the last layout.
    fn shown(&self, id: NodeId) -> bool {
        self.node(id).is_some() && self.closest(id, |_, n| !n.visible || n.place.leaving.get() || is_empty(n.place.rect.get())).is_none()
    }

    /// What the app changed in place is painted, and laid out when it asks for another size.
    fn look_at_touched(&mut self) {
        while let Some((id, painted)) = self.touched.pop() {
            match self.node(id).and_then(|n| n.widget.as_ref()?.changed(&self.env, n.place.rect.get(), painted)) {
                Some(r) => self.damage_seen(id, r),
                None => self.damage_whole(id),
            }
            if !self.asks_the_same(id) {
                self.invalidate(id);
            }
        }
    }

    /// A component that the app changed answers the sizes that it did, all of them: nothing around it moves.
    fn asks_the_same(&mut self, id: NodeId) -> bool {
        if self.node(id).is_none() {
            return false;
        }
        let Node { widget: Some(widget), children, place, .. } = &self.nodes[id.index as usize] else { return false };
        if !children.is_empty() || place.dropped.get() {
            return false;
        }
        // a layout would note it
        let starts = widget.animates() && !self.moving.contains(&id);
        let (changes, moving) = (RefCell::default(), RefCell::default());
        let pass = &Pass { nodes: &self.nodes, run: self.run, changes: &changes, moving: &moving, ends: None };
        let same = place.sizes.iter().filter_map(Cell::get).all(|(max, size)| widget.measure(&mut Measure { pass, env: &mut self.env, id }, max) == size);
        if starts {
            self.moving.push(id);
        }
        same
    }

    /// Who has work to do after a change of the app is woken for it.
    fn start_work(&mut self) {
        while let Some(id) = self.given.pop() {
            let now = self.env.clock;
            if let Some(n) = self.node_mut(id)
                && n.widget.as_ref().is_some_and(|w| w.has_work())
                && n.wake.replace(now).is_none()
            {
                self.waiting.push(id);
            }
        }
    }

    /// Lays out if something changed.
    pub fn layout(&mut self) {
        self.look_at_touched();
        // the app changed what the pointer is on: what is in it may be somewhere else, as the buttons of a window that was maximized
        self.pointer_turned |= self.hot.is_some_and(|id| self.given.contains(&id));
        self.start_work();
        if self.dirty_layout {
            let at = |ui: &Ui| (ui.hot, ui.hot.map(|id| ui.rect_of(id)));
            let was = at(self);
            self.run_layout();
            // one that the layout hid does not see its button go up
            if self.captured.is_some_and(|id| is_empty(self.rect_of(id))) {
                self.cancel();
            }
            // what is under a pointer that stands still may be another thing
            let (x, y) = self.pointer;
            let (over, layer) = if contains(self.everywhere(), x, y) { self.target_at(x, y) } else { (None, None) };
            if self.hot_for(over) != self.hot || self.tip.is_some_and(|t| self.tip_under(over) != Some((t.0, t.2))) {
                self.hover(over);
            }
            // it is in another place, or what is in it is, or the pointer is
            if core::mem::take(&mut self.pointer_turned) || at(self) != was || self.hot.and_then(|id| self.node(id)).is_some_and(|n| n.place.around.get() == self.run) {
                self.tell_pointer(over, layer);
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
        self.dirty_layout
            || !self.touched.is_empty()
            || !self.damage.is_empty()
            || !self.shifts.is_empty()
            || self.ink_moves()
            || (self.env.moves(Animation::Progress) && self.moving.iter().any(|id| self.moves(*id)))
            || self.next_move() == Some(Phase::Moves)
    }

    /// Paints the window, inside the target's clip. Everything counts as
    /// painted after it; a host that keeps the last image paints only the
    /// rectangles of [`Ui::take_damage`].
    pub fn paint(&mut self, t: &mut dyn Target) {
        self.layout();
        self.drop_shifts();
        self.on_target(t, |ui, t| {
            // what a part painted before this one found out stays to be painted
            let clip = t.clip();
            ui.damage.retain(|d| intersect(*d, clip) != *d);
            ui.surface = ui.everywhere();
            ui.paint_layers(t, Which::All);
            ui.paint_tips(t);
        });
    }

    /// Paints only what is in the window: the screen and the modal layers. The
    /// rest is painted with [`Ui::paint_popup`]. Nothing counts as painted
    /// after it: the host asks [`Ui::take_damage`] what to paint, of the window
    /// and of the popups at once.
    pub fn paint_window(&mut self, t: &mut dyn Target) {
        self.layout();
        self.drop_shifts();
        self.surface = self.window();
        self.on_target(t, |ui, t| {
            ui.paint_layers(t, Which::Window);
            if ui.room.is_none() {
                ui.paint_tips(t);
            }
        });
    }

    /// Paints one of [`Ui::popups`], in window coordinates: with
    /// [`uui_scene::Offset`] its corner goes to the corner of its surface.
    /// Nothing is painted where it has nothing (beyond round corners, under a
    /// shadow), and one that has closed paints nothing. While it opens or closes
    /// it is painted whole and in its place: see [`PopupLayer::opacity`] and
    /// [`PopupLayer::offset`].
    pub fn paint_popup(&mut self, root: Option<NodeId>, t: &mut dyn Target) {
        self.layout();
        self.on_target(t, |ui, t| ui.paint_one(root, t));
    }

    fn paint_one(&mut self, root: Option<NodeId>, t: &mut dyn Target) {
        let Some(root) = root else {
            let gone = self.tip_shown.is_none();
            let Some(tip) = self.tip_shown.take().or_else(|| self.tip_gone.take()) else { return };
            self.surface = self.popup_rect(tip.r);
            let look = self.look(tip.way, tip.r, tip.at);
            self.paint_tip(t, &tip, look.map(as_popup));
            *(if gone { &mut self.tip_gone } else { &mut self.tip_shown }) = Some(tip);
            return;
        };
        let open = self.layers.iter().find(|l| l.root == root).map(|l| (l.root, l.how, l.way));
        let Some((id, how, way)) = open.or_else(|| self.leaving.iter().find(|l| l.name == root).map(|l| (l.root, l.how, Some(l.way)))) else { return };
        self.surface = self.popup_rect(self.rect_of(id));
        let look = self.look(way, self.rect_of(id), how.anchor).map(as_popup);
        self.paint_layer(&mut Scaled::new(t, self.env.scale()), id, Layer { modal: false, ..how }, look);
    }

    fn look(&self, way: Option<Way>, r: Rect, anchor: Anchor) -> Option<Look> {
        way.map(|w| w.look(&self.env, r, anchor))
    }

    /// Paints the screen and the layers.
    fn paint_layers(&mut self, t: &mut dyn Target, which: Which) {
        let t = &mut Scaled::new(t, self.env.scale());
        let floats = |modal: bool| which == Which::Window && self.room.is_some() && !modal;
        let mut order = self.spare_layers.take();
        order.push((self.root, Layer { anchor: Anchor::Centre, modal: false, light: false, takes_focus: false }, None));
        for i in 0..=self.layers.len() {
            order.extend(self.leaving.iter().filter(|l| self.goes_after(l, i) && !floats(l.how.modal)).map(|l| (l.root, l.how, Some(l.way))));
            order.extend(self.layers.get(i).filter(|l| !floats(l.how.modal)).map(|l| (l.root, l.how, l.way)));
        }
        let first = self.first_seen(t.clip(), &order);
        for (i, (root, how, way)) in order.drain(..).enumerate().skip(first) {
            let look = self.look(way, self.rect_of(root), how.anchor);
            // what it dims is covered too
            self.paint_layer(t, root, Layer { modal: how.modal && i > first, ..how }, look);
        }
        self.spare_layers.set(order);
    }

    /// The place in `order` of the layer that covers all of `whole` with something opaque, when nothing changed below it: what is
    /// there needs no paint. 0, the root, when there is none.
    fn first_seen(&mut self, whole: Rect, order: &[(NodeId, Layer, Option<Way>)]) -> usize {
        let inside = |r: Rect| intersect(r, whole) == whole;
        for (i, (root, _, way)) in order.iter().enumerate().skip(1).rev() {
            let r = self.rect_of(*root);
            if way.is_none()
                && inside(r)
                && let Some(at) = self.layers.iter().position(|l| l.root == *root)
                && self.lowest.0.min(self.lowest.1) > at
                // one that comes or goes changes with the clock
                && order[..i].iter().all(|l| l.2.is_none())
                && inside(self.cover_of(at, r))
            {
                return i;
            }
        }
        0
    }

    /// What a layer covers with something opaque, in its place `all`.
    fn cover_of(&mut self, at: usize, all: Rect) -> Rect {
        if let Some(c) = self.layers[at].cover.filter(|c| c.0 == all) {
            return c.1;
        }
        let (mut cover, root) = (Cover::new(all, self.env.scale()), self.layers[at].root);
        self.env.probing.set(true);
        self.probe(root, self.state_of(root, State::NONE), Inherited::default(), false, &mut cover);
        self.env.probing.set(false);
        self.layers[at].cover = Some((all, cover.covered));
        cover.covered
    }

    /// The part of one of [`Ui::popups`] that is opaque, in window coordinates: a surface that keeps the opacity of
    /// each pixel needs to find it out only around that. Empty when it is not known, as while the popup opens or closes.
    pub fn popup_cover(&mut self, root: Option<NodeId>) -> Rect {
        self.layout();
        let Some(at) = self.layers.iter().position(|l| Some(l.root) == root && l.way.is_none()) else { return [0; 4] };
        let r = self.cover_of(at, self.rect_of(self.layers[at].root));
        self.turned(r)
    }

    /// What was below a layer that shows it has changed: all of the layer is painted again, with what is there now.
    fn clear_clouds(&mut self) {
        let mut i = 0;
        while i < self.clouds.len() {
            let (name, r, cloud) = &self.clouds[i];
            let (r, at) = (*r, name.map(|n| self.layers.iter().position(|l| l.root == n)));
            let gone = match (name, at) {
                (Some(name), Some(None)) => !self.leaving.iter().any(|l| l.name == *name),
                (None, _) => self.tip_shown.is_none() && self.tip_gone.is_none(),
                _ => false,
            };
            let below = self.lowest.0 <= at.flatten().unwrap_or(self.layers.len());
            // one that goes away keeps what it had: it is there for a moment
            let changed = below && at != Some(None) && self.damage.iter().any(|d| !is_empty(intersect(*d, cloud.area())));
            if changed && !gone {
                self.damage_rect(r);
            }
            if changed || gone { _ = self.clouds.swap_remove(i) } else { i += 1 }
        }
    }

    /// Finds out what is below the layer `name`, the first `under` of the layers, when it shows it.
    fn see_below(&mut self, name: Option<NodeId>, under: usize, r: Rect, part: Part) -> Option<Glass> {
        // while something is probed no other is
        let glass = self.env.style.glass(part).filter(|_| !self.env.probing.get())?;
        if let Some(at) = self.clouds.iter().position(|c| c.0 == name) {
            if self.clouds[at].1 == r {
                return Some(glass);
            }
            self.clouds.swap_remove(at);
        }
        let area = below(r, self.window(), self.env.scale());
        if is_empty(area) {
            return None;
        }
        let mut t = Averages::new(area, self.env.scale(), self.env.style.color(ColorRole::Window));
        self.env.probing.set(true);
        self.env.sampling.set(true);
        self.sample(self.root, State::NONE, Inherited::default(), &mut t);
        for i in 0..under.min(self.layers.len()) {
            let (root, modal) = (self.layers[i].root, self.layers[i].how.modal);
            if modal {
                self.env.part(&mut t, Part::Common(crate::Common::Scrim), self.window(), State::NONE);
            }
            self.sample(root, State::NONE, Inherited::default(), &mut t);
        }
        self.env.probing.set(false);
        self.env.sampling.set(false);
        self.clouds.push((name, r, t.blurred()));
        Some(glass)
    }

    /// Draws a tree as it is, and notes nothing of it.
    fn sample(&mut self, id: NodeId, inherited: State, above: Inherited, t: &mut dyn Target) {
        let Some(n) = self.node(id) else { return };
        let (rect, outer) = (n.place.rect.get(), t.clip());
        if !n.visible || is_empty(rect) || is_empty(intersect(inset(n.place.bound.get(), -self.env.spill()), outer)) {
            return;
        }
        let state = self.state_of(id, inherited);
        self.probe(id, state, above, false, t);
        let widget = self.node(id).and_then(|n| n.widget.as_ref());
        if let Some(w) = widget.filter(|w| w.clips()) {
            t.set_clip(intersect(outer, w.inside(&self.env, rect)));
        }
        let below = widget.map_or(above, |w| w.inherit(&self.env, state, above));
        for i in 0..self.node(id).map_or(0, |n| n.children.len()) {
            let child = self.nodes[id.index as usize].children[i];
            let nested = self.nodes[id.index as usize].widget.as_ref().is_some_and(|w| w.card_under(&self.env, rect, child));
            self.sample(child, state.only(State::DISABLED.with(State::NESTED)).when(nested, State::NESTED), below, t);
        }
        t.set_clip(outer);
        self.probe(id, state, above, true, t);
    }

    /// Paints one layer, on its way when there is a `look`.
    fn paint_layer(&mut self, t: &mut dyn Target, root: NodeId, how: Layer, look: Option<Look>) {
        let whole = t.clip();
        let part = self.node(root).and_then(|n| n.widget.as_ref()?.surface()).unwrap_or_else(|| surface_of(how.anchor, how.modal));
        let (name, under) = match self.leaving.iter().find(|l| l.root == root) {
            Some(l) => (l.name, l.above),
            None => (root, self.layers.iter().position(|l| l.root == root).unwrap_or(0)),
        };
        let glass = if root == self.root { None } else { self.see_below(Some(name), under, self.rect_of(root), part) };
        if how.modal {
            let (part, window) = (Part::Common(crate::Common::Scrim), self.window());
            match look.map_or(255, |l| l.scrim) {
                0 => {}
                255 => self.env.part(t, part, window, State::NONE),
                alpha => self.env.part(&mut Thin { target: t, alpha }, part, window, State::NONE),
            }
            t.set_clip(whole);
        }
        let Some(look) = look else {
            self.paint_over_cloud(t, root, glass.map(|g| (Some(name), g)), (0, 0));
            return t.set_clip(whole);
        };
        let r = self.rect_of(root);
        let (spill, bound) = (self.env.spill(), self.node(root).map_or(r, |n| n.place.bound.get()));
        let t = &mut Offset { target: t, x: -look.offset.0, y: -look.offset.1 };
        in_group(t, inset(bound, -spill), look.opacity, &mut |t| {
            if let Some((now, container)) = look.grown {
                let around = t.clip();
                let mut edge = now;
                if container {
                    self.env.grown.set(Some((r, now, around)));
                    // what is in it stays off the border that moves
                    let line = self.env.stroke(1);
                    for i in 0..4 {
                        if now[i] != r[i] {
                            edge[i] += if i < 2 { line } else { -line };
                        }
                    }
                } else {
                    // what is around the sides that do not move is there already
                    for i in 0..4 {
                        if now[i] == r[i] {
                            edge[i] += if i < 2 { -spill } else { spill };
                        }
                    }
                }
                // what is in it is as far from its place as the edge that moves; the container is drawn where that puts it
                let by = look.carried;
                let t = &mut Offset { target: t, x: -by.0, y: -by.1 };
                let back = |q: Rect| moved(q, (-by.0, -by.1));
                if container {
                    self.env.grown.set(Some((r, back(now), back(around))));
                }
                t.set_clip(back(intersect(around, edge)));
                if !is_empty(t.clip()) {
                    self.paint_over_cloud(t, root, glass.map(|g| (Some(name), g)), (look.offset.0 + by.0, look.offset.1 + by.1));
                } else if container {
                    // only its shadow or its border is there
                    self.env.part(t, part, r, self.state_of(root, State::NONE).only(State::ACTIVE));
                }
                self.env.grown.set(None);
            } else {
                self.paint_over_cloud(t, root, glass.map(|g| (Some(name), g)), look.offset);
            }
        });
        t.set_clip([whole[0] - look.offset.0, whole[1] - look.offset.1, whole[2] - look.offset.0, whole[3] - look.offset.1]);
    }

    /// The tree of a layer, on a target that knows what is below it when it shows that. `by` is how far from its place it is.
    fn paint_over_cloud(&mut self, t: &mut dyn Target, root: NodeId, below: Option<(Option<NodeId>, Glass)>, by: (i32, i32)) {
        // taken out while the tree is painted
        let cloud = below.and_then(|(name, glass)| Some((self.clouds.swap_remove(self.clouds.iter().position(|c| c.0 == name)?), glass)));
        let Some((cloud, glass)) = cloud else { return self.paint_node(t, root, State::NONE, Inherited::default()) };
        self.paint_node(&mut Clouded::new(t, &cloud.2, glass, by), root, State::NONE, Inherited::default());
        self.clouds.push(cloud);
    }

    fn paint_node(&mut self, t: &mut dyn Target, id: NodeId, inherited: State, above: Inherited) {
        let Some(node) = self.nodes.get(id.index as usize) else { return };
        let (rect, outer) = (node.place.rect.get(), t.clip());
        let Some(widget) = node.widget.as_ref().filter(|_| node.is_near(inset(outer, -self.margin))) else { return };
        let mine = widget.paints() && !is_empty(intersect(outer, inset(rect, -self.reach(id).out)));
        if !mine && widget.clips() && is_empty(intersect(outer, rect)) {
            return;
        }
        let state = self.state_of(id, inherited);
        let (clips, scrolls) = (widget.clips(), widget.scrolls());
        let mut child_rects = Vec::new();
        if mine {
            child_rects = self.spare.pop().unwrap_or_default();
            child_rects.extend(node.children.iter().map(|c| self.nodes[c.index as usize].place.rect.get()));
        }
        let focused = self.focus == Some(id);
        let all = self.surface;
        let around = intersect(inset(rect, -self.margin), all);
        let whole = intersect(around, outer) == around;
        if mine {
            let node = &self.nodes[id.index as usize];
            let fresh = node.place.is_fresh(self.env.frames);
            self.env.painting.set(Some(((rect[0], rect[1]), fresh)));
            self.env.motion.replace(node.motion.take());
            let disabled = state.has(State::DISABLED);
            if node.place.disabled.replace(disabled) != disabled && !fresh {
                self.env.dims(disabled);
            }
            let shows = |(n, k): &(NodeId, LiveInk)| *n == id && k.area.is_none_or(|(_, r)| !is_empty(intersect(r, outer)));
            self.env.inks.get_mut().extend(self.inks.iter().filter(|k| shows(k)).map(|(_, k)| LiveInk { step: None, ..*k }));
            self.env.watch(rect);
            self.env.anchored.set(0);
            widget.paint(&mut Paint { target: t, env: &mut self.env, rect, child_rects: &child_rects, state, focused, inherited: above });
            self.note_anchored(id, self.env.anchored.get(), whole);
            let room = if self.inks.iter().any(|k| k.0 == id) { self.room_of(id) } else { all };
            // what was pressed took no ink, or is not there any more; when only
            // a part of it was painted, it may be in another part
            let (mut now, mut found) = (self.env.inks.get_mut().drain(..), [0; 4]);
            for kept in self.inks.iter_mut().filter(|k| shows(k)) {
                let (Some(now), before) = (now.next(), kept.1) else { break };
                let place = intersect(before.area.map_or(rect, |(_, r)| r), room);
                let over = (intersect(place, outer) == place).then_some(InkStep::Done);
                // another rectangle of the same frame may have painted it
                kept.1 = LiveInk { step: now.step.or(over).or(before.step), ..now };
                // its part is known from here on: another rectangle of this frame may have painted it without the press
                if let (None, Some((_, r))) = (before.area, now.area)
                    && let r = intersect(r, room)
                    && intersect(r, outer) != r
                {
                    found = join(found, r);
                }
            }
            drop(now);
            self.damage_seen(id, found);
            let seen = self.env.reach();
            self.learn_reach(id, seen, whole);
            self.painted_motion(id);
        }
        if clips {
            let inside = self.nodes[id.index as usize].widget.as_ref().map_or(rect, |w| w.inside(&self.env, rect));
            t.set_clip(intersect(outer, inside));
        }
        if !is_empty(t.clip()) {
            let before = t.anchored().filter(|_| scrolls).map(core::mem::take);
            let below = self.nodes[id.index as usize].widget.as_ref().map_or(above, |w| w.inherit(&self.env, state, above));
            // each child gives the clip back as it was
            let near = inset(t.clip(), -self.margin);
            for i in 0..self.nodes[id.index as usize].children.len() {
                let child = self.nodes[id.index as usize].children[i];
                if !self.nodes[child.index as usize].is_near(near) {
                    continue;
                }
                let nested = self.nodes[id.index as usize].widget.as_ref().is_some_and(|w| w.card_under(&self.env, rect, child));
                self.paint_node(t, child, state.only(State::DISABLED.with(State::NESTED)).when(nested, State::NESTED), below);
            }
            if let (Some(before), Some(now)) = (before, t.anchored()) {
                let inside = *now;
                *now |= before;
                self.note_anchored(id, inside, whole);
            }
        }
        t.set_clip(outer);
        if mine && let Some(widget) = self.nodes[id.index as usize].widget.as_ref() {
            let node = &self.nodes[id.index as usize];
            self.env.painting.set(Some(((rect[0], rect[1]), node.place.is_fresh(self.env.frames))));
            self.env.motion.replace(node.motion.take());
            self.env.watch(rect);
            widget.paint_over(&mut Paint { target: t, env: &mut self.env, rect, child_rects: &child_rects, state, focused, inherited: above });
            let seen = self.env.reach();
            self.learn_reach(id, seen, whole);
            self.painted_motion(id);
            self.know(id, outer);
        }
        self.give_back(child_rects);
    }

    /// Of the state of a node, what the tree knows.
    fn state_of(&self, id: NodeId, inherited: State) -> State {
        let state = inherited
            .when(!self.nodes[id.index as usize].enabled, State::DISABLED)
            // the title of a layer that stays open tells where the keyboard is
            .when(self.env.active && !self.layers.iter().any(|l| l.away && l.root == id), State::ACTIVE)
            .when(self.hot == Some(id) && self.captured.is_none_or(|c| c == id), State::HOT)
            .when(self.captured == Some(id) && self.hot == Some(id), State::PUSHED)
            .when(self.focus == Some(id) && self.show_focus, State::FOCUSED);
        if state.has(State::DISABLED) { state.without(State::HOT).without(State::PUSHED) } else { state }
    }

    /// What a node scrolls was painted, all of it when `whole`.
    fn note_anchored(&mut self, id: NodeId, now: u8, whole: bool) {
        let n = &mut self.nodes[id.index as usize];
        n.anchored = if whole { now } else { n.anchored | now };
    }

    /// What moves in a node goes back to it after a paint.
    fn painted_motion(&mut self, id: NodeId) {
        self.env.painting.set(None);
        if let Some(mut m) = self.env.motion.get_mut().take() {
            m.painted();
            let glides = m.glides(&self.env);
            self.nodes[id.index as usize].motion.set(Some(m));
            self.list_moving(id);
            if glides && self.points && self.glided.is_none() {
                // no event told of it: a click made what it shows shorter, and it goes back to where that ends. After a key what is
                // under a pointer that stands still does not light up
                self.glided = Some((id, true));
            }
        }
    }

    /// After a paint of a node that is new, or in another place or size: when all
    /// that shows of it was painted, how each part of it looks is known. What was
    /// not painted is not there any more.
    fn know(&mut self, id: NodeId, painted: Rect) {
        let node = &self.nodes[id.index as usize];
        if !node.place.is_fresh(self.env.frames) {
            return;
        }
        let seen = self.seen_of(id, node.place.rect.get());
        if intersect(seen, painted) == seen {
            node.place.first.set(self.env.frames);
            if let Some(mut m) = node.motion.take() {
                m.forget_unseen(self.env.frames);
                node.motion.set(Some(m));
            }
        }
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
        let Some(text) = self.tip.and_then(|(id, _, item)| self.tip_of(id, item)) else { return };
        let (w, h) = (self.env.width(TextRole::Small, &text) + 2 * self.env.px(8), self.env.line(TextRole::Small) + 2 * self.env.px(4));
        let at = Anchor::At(self.pointer.0 + self.env.px(4), self.pointer.1 + self.env.px(20));
        let r = place_layer(at, (w, h), self.room.unwrap_or(self.window()), self.window(), 0);
        if !is_empty(r) {
            let way = self.passes(Way::new(Part::Common(crate::Common::Tooltip), true, [0; 4]));
            self.tip_shown = Some(Tip { text, r, way, at });
            self.damage_rect(inset(r, -self.env.spill()));
        }
    }

    /// The text of the tip of a node, or of one of its items, if the pointer is still on it.
    fn tip_of(&self, id: NodeId, item: Option<usize>) -> Option<String> {
        let n = self.node(id)?;
        let w = n.widget.as_ref()?;
        match item {
            Some(item) => w.tip_at(&self.env, n.place.rect.get(), self.pointer.0, self.pointer.1).filter(|t| t.0 == item).map(|t| t.1),
            None => w.tip().map(String::from),
        }
    }

    fn paint_tips(&mut self, t: &mut dyn Target) {
        for gone in [true, false] {
            let place = if gone { &mut self.tip_gone } else { &mut self.tip_shown };
            let Some(tip) = place.take() else { continue };
            let look = self.look(tip.way, tip.r, tip.at);
            self.paint_tip(t, &tip, look);
            *(if gone { &mut self.tip_gone } else { &mut self.tip_shown }) = Some(tip);
        }
    }

    fn paint_tip(&mut self, t: &mut dyn Target, tip: &Tip, look: Option<Look>) {
        let t = &mut Scaled::new(t, self.env.scale());
        let (offset, opacity) = look.map_or(((0, 0), 255), |l| (l.offset, l.opacity));
        let (part, whole, spill) = (Part::Common(crate::Common::Tooltip), t.clip(), self.env.spill());
        let moved = &mut Offset { target: t, x: -offset.0, y: -offset.1 };
        let glass = self.see_below(None, self.layers.len(), tip.r, part);
        in_group(moved, inset(tip.r, -spill), opacity, &mut |t| {
            match (glass, self.clouds.iter().find(|c| c.0.is_none())) {
                (Some(glass), Some(c)) => self.env.part(&mut Clouded::new(t, &c.2, glass, offset), part, tip.r, State::NONE),
                _ => self.env.part(t, part, tip.r, State::NONE),
            }
            let color = self.env.label(part, State::NONE);
            self.env.draw_text(t, TextRole::Small, &tip.text, tip.r, Align::Centre, color);
        });
        t.set_clip(whole);
    }

    // ----- input -----

    /// Advances the clock. Call it before each input event and before painting:
    /// what an event starts (a blinking caret, a repeat, a ripple, the wait for
    /// a tooltip) counts from the last time given here.
    pub fn tick(&mut self, milliseconds: u32) {
        // before the clock goes on: who has work gets this tick
        self.start_work();
        let before = self.env.clock;
        self.env.clock = milliseconds;
        self.env.ticked = true;
        // what the layout moves is somewhere else now
        for i in 0..self.env.moving.get_mut().len() {
            let id = self.env.moving.get_mut()[i];
            if before != milliseconds && self.arranges(id) {
                self.invalidate(id);
            }
        }
        for i in 0..self.env.moving.get_mut().len() {
            let id = self.env.moving.get_mut()[i];
            let Some(mut m) = self.node(id).and_then(|n| n.motion.take()) else { continue };
            let gone = m.glided(&self.env);
            self.nodes[id.index as usize].motion.set(Some(m));
            for (area, rows, by) in gone.into_iter().flatten() {
                let r = self.rect_of(id);
                self.rows_scrolled(id, moved(area, (r[0], r[1])), moved(rows, (r[0], r[1])), by, false);
            }
        }
        if let Some((id, was)) = self.glided {
            let glides = self.node(id).and_then(|n| n.motion.take()).is_some_and(|m| {
                let glides = m.glides(&self.env);
                self.nodes[id.index as usize].motion.set(Some(m));
                glides
            });
            self.glided = (glides || !was).then_some((id, glides || was));
            if was && !glides && self.captured.is_none() {
                self.point(self.pointer.0, self.pointer.1);
            }
        }
        if let Some((_, since, _)) = self.tip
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
        if let Some((id, _)) = self.repeats().filter(|r| milliseconds.wrapping_sub(r.1) < 1 << 31) {
            self.repeat = None;
            self.send(id, Event::Repeat { x: self.pointer.0, y: self.pointer.1 });
        }
    }

    /// The repeat that was asked for, while the press holds.
    fn repeats(&self) -> Option<(NodeId, u32)> {
        self.repeat.filter(|r| self.captured == Some(r.0))
    }

    /// When the next [`Ui::tick`] matters to a component or a tooltip, so that
    /// the host can sleep until then.
    pub fn next_wake(&self) -> Option<u32> {
        let tip = self.tip.map(|t| t.1.wrapping_add(TIP_DELAY)).filter(|t| t.wrapping_sub(self.env.clock) < 1 << 31);
        let now = self.env.clock;
        let later = match self.next_move() {
            Some(Phase::Waits(at)) => Some(at),
            _ => None,
        };
        self.waiting.iter().filter_map(|id| self.node(*id)?.wake).chain(tip).chain(later).chain(self.repeats().map(|r| r.1)).min_by_key(|t| t.wrapping_sub(now).cast_signed())
    }

    /// The window became active or inactive.
    pub fn activate(&mut self, on: bool) {
        self.env.active = on;
        self.damage_all();
    }

    fn enabled(&self, id: NodeId) -> bool {
        let mut at = Some(id);
        while let Some(n) = at.and_then(|id| self.node(id)) {
            if !n.enabled || !n.visible || n.place.leaving.get() {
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
        if !node.visible || node.place.leaving.get() || (!inside && node.widget.as_ref().is_some_and(|w| w.clips())) {
            return None;
        }
        if inside && self.takes(id, x, y) {
            return Some(id);
        }
        // most of them are somewhere else
        let near = |c: &&NodeId| contains(self.nodes[c.index as usize].place.bound.get(), x, y);
        let over = || node.children.iter().rev().filter(near);
        over().find(|c| self.takes(**c, x, y)).copied().or_else(|| over().find_map(|c| self.hit(*c, x, y))).or(inside.then_some(id))
    }

    /// What [`Widget::takes`] answers, of one that is seen there.
    fn takes(&self, id: NodeId, x: i32, y: i32) -> bool {
        let Some(n) = self.node(id) else { return false };
        let r = n.place.rect.get();
        n.visible && !n.place.leaving.get() && contains(r, x, y) && n.widget.as_ref().is_some_and(|w| w.takes(&self.env, r, x, y))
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

    /// Sends an event to one node, without going up to its parents. The event is as a
    /// component gets it: nothing in it is turned over.
    pub fn send(&mut self, id: NodeId, event: Event) -> bool {
        self.with_widget(id, |widget, cx| widget.event(cx, event)).unwrap_or(false)
    }

    fn with_widget<R>(&mut self, id: NodeId, f: impl FnOnce(&mut dyn Widget, &mut EventCx<'_>) -> R) -> Option<R> {
        let (rect, size, reach) = (self.rect_of(id), self.size, self.reach(id));
        let owned = self.owned_layer(id).map_or([0; 4], |l| self.rect_of(l));
        let mut widget = self.node_mut(id).and_then(|n| n.widget.take())?;
        let (mut out, mut requests, mut relayout, mut only) = (Vec::new(), Vec::new(), false, false);
        let (mut arrange, mut scrolled) = (false, Vec::new());
        let mut redraw = self.spare.pop().unwrap_or_default();
        self.env.motion.replace(self.nodes[id.index as usize].motion.take());
        let children = &self.nodes[id.index as usize].children;
        let room = self.room.unwrap_or([0, 0, size.0, size.1]);
        let result = f(
            &mut *widget,
            &mut EventCx {
                env: &mut self.env,
                id,
                rect,
                window: size,
                room,
                owned,
                children,
                nodes: &self.nodes,
                out: &mut out,
                requests: &mut requests,
                redraw: &mut redraw,
                relayout: &mut relayout,
                arrange: &mut arrange,
                scrolled: &mut scrolled,
                only: &mut only,
                reach,
                shows_focus: self.show_focus && self.focus == Some(id),
            },
        );
        if widget.animates() && !self.moving.contains(&id) {
            self.moving.push(id);
        }
        let motion = self.env.motion.get_mut().take();
        let glides = !scrolled.is_empty() && motion.as_ref().is_some_and(|m| m.glides(&self.env));
        if let Some(n) = self.node_mut(id) {
            n.widget = Some(widget);
            n.motion.set(motion);
        }
        self.list_moving(id);
        if glides && self.glided.is_none() {
            self.glided = Some((id, false));
        }
        let mut done = 0;
        for (at, area, rows, by) in scrolled {
            for r in redraw.drain(..at - core::mem::replace(&mut done, at)) {
                // the margin around a row is not of what stands still beside the rows
                let row = intersect(r, inset(rows, -self.env.px(2))) == r;
                self.damage_seen(id, if row { intersect(r, rows) } else { r });
            }
            self.rows_scrolled(id, area, rows, by, true);
        }
        redraw.drain(..).for_each(|r| self.damage_seen(id, r));
        self.give_back(redraw);
        if relayout {
            self.damage_whole(id);
            self.invalidate(id);
        } else if !out.is_empty() && !only {
            self.damage_change(id);
        }
        if arrange {
            self.invalidate(id);
        }
        let layer = self.layer_of(id);
        // taken before the requests: one of them may close the layer
        let owner = layer.and_then(|at| self.layers.get(at)).and_then(|l| l.owner);
        // a menu in the place of another is there at once: with both seen through, neither could be read
        let opens = requests.iter().rposition(|r| matches!(r, Request::Open(_, _, how) if !how.modal));
        let mut instead = false;
        for (i, request) in requests.into_iter().enumerate() {
            match request {
                Request::Open(widget, inside, how) => {
                    let root = self.open_so(widget, how, Some(id), !core::mem::take(&mut instead));
                    if !inside.is_empty() {
                        for widget in inside {
                            self.insert(Some(root), widget);
                        }
                        self.layout();
                    }
                }
                Request::CloseLayer => {
                    if layer.is_some() {
                        self.close_layer(self.top_of(id));
                    }
                }
                Request::MoveLayer(x, y) => self.put_layer(self.top_of(id), x, y),
                Request::CloseOwned => {
                    if let Some(root) = self.layers.iter().find(|l| l.owner == Some(id)).map(|l| l.root) {
                        instead |= opens.is_some_and(|open| open > i);
                        self.close_so(root, !instead);
                    }
                }
                Request::TellOwned(event) => {
                    if let Some(root) = self.layers.iter().find(|l| l.owner == Some(id)).map(|l| l.root) {
                        self.send(root, event);
                    }
                }
                Request::FocusOwned => {
                    if let Some(root) = self.owned_layer(id) {
                        self.focus_in(root);
                    }
                }
                Request::Focus(id) => self.focus_on(Some(id)),
                Request::FocusIn(id) => {
                    self.focus_in(id);
                }
                Request::Raise(id) => self.raise(id),
                Request::Wake(at) => {
                    if let Some(n) = self.node_mut(id)
                        && n.wake.replace(at).is_none()
                    {
                        self.waiting.push(id);
                    }
                }
                Request::Repeat(at) => self.repeat = Some((id, at)),
                Request::Reveal(r) => self.reveal(id, r),
                Request::Copy(text) => self.copied = Some(text),
                Request::Paste => self.paste_to = Some(id),
                Request::DropInk | Request::NoInk => {
                    self.drop_ink(id);
                    self.forget_parts(id);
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
        let base = self.rect_of(id);
        let mut at = self.node(id).and_then(|n| n.parent);
        while let Some(parent) = at {
            // each scroll moves the node, so its place is read again
            self.layout();
            let now = self.rect_of(id);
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
                return match cursor {
                    Cursor::SizeDown if self.env.rtl => Cursor::SizeUp,
                    Cursor::SizeUp if self.env.rtl => Cursor::SizeDown,
                    _ => cursor,
                };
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
        self.repeat = None;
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
            if self.captured == hot {
                // in a press it was told of moves also over what is cut of it: the item there was not painted as hot
                self.send(new, Event::Leave);
            }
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
        let tip = self.tip_under(over);
        if tip != self.tip.map(|t| (t.0, t.2)) {
            self.drop_tip();
            self.tip = tip.map(|(id, item)| (id, self.env.clock, item));
        }
    }

    /// Whose tip is under the pointer: the nearest node that has one there, and the item.
    fn tip_under(&self, over: Option<NodeId>) -> Option<(NodeId, Option<usize>)> {
        let mut at = over;
        while let Some(id) = at {
            let n = self.node(id)?;
            if let Some(w) = n.widget.as_ref() {
                if let Some((item, _)) = w.tip_at(&self.env, n.place.rect.get(), self.pointer.0, self.pointer.1) {
                    return Some((id, Some(item)));
                }
                if w.tip().is_some() {
                    return Some((id, None));
                }
            }
            at = n.parent;
        }
        None
    }

    /// Tells what came under a pointer that stands still where it is: the item there may
    /// be another. In a menu or a list that drops the keyboard has the highlight
    /// too, and only a pointer that moves takes it.
    fn tell_pointer(&mut self, over: Option<NodeId>, layer: Option<usize>) {
        if self.captured.is_none()
            && layer.and_then(|l| self.layers.get(l)).is_none_or(|l| !l.how.light)
            && let Some(id) = over
        {
            self.bubble(id, Event::Move { x: self.pointer.0, y: self.pointer.1 });
        }
    }

    /// The pointer moved.
    pub fn pointer_move(&mut self, x: i32, y: i32) {
        self.point(self.turned_x(x), y);
    }

    fn point(&mut self, x: i32, y: i32) {
        self.layout();
        (self.pointer, self.points) = ((x, y), true);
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
        self.glided = None;
        self.hover(None);
    }

    /// A button went down.
    pub fn pointer_down(&mut self, x: i32, y: i32, count: u8, button: Button, mods: Mods) {
        self.press(self.turned_x(x), y, count, button, mods);
    }

    fn press(&mut self, x: i32, y: i32, count: u8, button: Button, mods: Mods) {
        if button == Button::Main {
            // the host did not tell that it went up: it was out of the window
            self.cancel();
        }
        self.point(x, y);
        self.drop_tip();
        self.set_show_focus(false);
        let (id, layer) = self.target_at(x, y);
        self.scrolled = None;
        let opener = self.go_to(id, layer, true);
        let Some(id) = id.filter(|id| self.node(*id).is_some()) else { return };
        let layers = self.layers.len();
        self.no_ink = false;
        if button == Button::Main {
            // of a press that nobody held
            self.repeat = None;
        }
        let used = self.bubble(id, Event::Down { x, y, count, button, mods });
        if button == Button::Main
            && let Some(used) = used
        {
            self.start_ink(used, Some((x, y)));
        }
        // only the main button drags: the host does not tell when another goes up
        if button == Button::Main && self.layers.len() <= layers {
            // what the press took out of sight holds nothing: what is under the pointer lights up in its place
            // (nothing to do when the press changed no place)
            if self.dirty_layout || !self.touched.is_empty() {
                self.layout();
            }
            self.captured = used.filter(|u| self.node(*u).is_some() && !is_empty(self.rect_of(*u)));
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
        // the focus brought its item into view, and something else is under the pointer
        if self.scrolled.is_some() && self.layers.len() == layers {
            self.tell_pointer(Some(id), layer);
        }
    }

    /// What comes before pressing a node of a layer: closes the light layers
    /// above it, except that the widget that opened them decides by itself
    /// (answers true), and gives it the focus, since the press may open a layer
    /// that takes it.
    fn go_to(&mut self, id: Option<NodeId>, layer: Option<usize>, pressed: bool) -> bool {
        let opener = id.is_some_and(|id| self.layers.last().is_some_and(|l| l.how.light && l.owner.is_some_and(|o| self.is_within(id, o))));
        while !opener && self.layers.last().is_some_and(|l| l.how.light) && (id.is_none() || layer.is_none_or(|l| self.layers.len() - 1 > l)) {
            self.dismiss(self.layers.len() - 1);
        }
        let (x, y) = self.pointer;
        let kept = pressed && id.is_some_and(|id| self.takes(id, x, y));
        let focus = id.filter(|_| !kept).and_then(|id| self.closest(id, |_, n| n.widget.as_ref().is_some_and(|w| w.focusable() && (!pressed || w.focused_by_press()))));
        if focus.is_some_and(|f| self.enabled(f)) {
            self.focus_on(focus);
        } else if let Some(id) = id
            && let top = self.top_of(id)
            && let beside = self.layers.iter().find(|l| l.root == top && l.how.stays())
            && beside.map_or(self.keyboard().is_some_and(|at| self.layers[at].how.stays()) && self.layer_of(id).is_none_or(|at| self.layers[at].how.modal), |l| l.away)
        {
            // on the title, or between the controls
            self.focus_beside(beside.map(|l| l.root), false);
        }
        opener
    }

    /// Main button up.
    pub fn pointer_up(&mut self, x: i32, y: i32) {
        let x = self.turned_x(x);
        (self.pointer, self.points) = ((x, y), true);
        self.release_ink();
        if let Some(id) = self.release() {
            let inside = contains(self.rect_of(id), x, y);
            self.send(id, Event::Up { x, y, inside });
        }
        self.layout();
        let (over, layer) = self.target_at(x, y);
        self.hover(over);
        // during the press only what was pressed was told
        self.tell_pointer(over, layer);
    }

    /// Wheel over a point; true when something used it, so that the host may
    /// scroll what is outside when nothing did.
    pub fn wheel(&mut self, x: i32, y: i32, dy: i32) -> bool {
        let x = self.turned_x(x);
        self.layout();
        self.scrolled = None;
        let Some(used) = self.target_at(x, y).0.and_then(|id| self.bubble(id, Event::Wheel(dy))) else { return false };
        if self.scrolled == Some(used) {
            // it told how far, and what goes with it is known
        } else if self.node(used).and_then(|n| n.widget.as_ref()).is_some_and(|w| w.scrolls()) {
            let r = self.rect_of(used);
            self.rows_scrolled(used, r, [0; 4], (0, 0), true);
        } else {
            // the rows went from under the press it was showing
            self.drop_ink(used);
            self.forget_parts(used);
        }
        // something else is under the pointer
        self.point(x, y);
        self.glided = Some((used, false));
        true
    }

    /// Key down; true when something used it. `Left` and `Right` are those of the
    /// keyboard: from right to left the components get the other one.
    pub fn key(&mut self, key: Key, mods: Mods) -> bool {
        let key = match key {
            Key::Left if self.env.rtl => Key::Right,
            Key::Right if self.env.rtl => Key::Left,
            _ => key,
        };
        self.key_down(key, mods, true)
    }

    /// Tab, for a host with other things to focus around this window: past the
    /// last component, or before the first, nothing has the focus and it
    /// answers false. [`Ui::key`] goes round instead.
    pub fn tab(&mut self, back: bool) -> bool {
        self.key_down(Key::Tab, Mods { shift: back, ..Mods::default() }, false)
    }

    fn key_down(&mut self, key: Key, mods: Mods, round: bool) -> bool {
        self.points = false;
        self.layout();
        self.set_show_focus(true);
        let top = self.keyboard();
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
            Key::Function(6) if !(mods.ctrl || mods.alt || mods.meta) => self.next_beside(mods.shift),
            Key::Escape => {
                let top = self.keyboard().filter(|at| self.layers[*at].how.light);
                top.into_iter().for_each(|at| self.dismiss(at));
                top.is_some()
            }
            _ => false,
        }
    }

    /// A typed character.
    pub fn type_char(&mut self, c: char) -> bool {
        self.points = false;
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
        if let Some(id) = id {
            self.note_focus(id);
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

    /// Lays out, and moves the focus to the first component in or under `id` that takes it; false when there is none,
    /// and the focus stays.
    pub fn focus_in(&mut self, id: NodeId) -> bool {
        self.layout();
        // what is above may keep it from being used
        let first = self.enabled(id).then(|| self.focus_order(id).first().copied()).flatten();
        if let Some(first) = first {
            self.focus_on(Some(first));
            let r = self.rect_of(first);
            self.reveal(first, r);
        }
        first.is_some()
    }

    /// Makes a node the last child of its parent: it is painted over the others, and is under the pointer before them.
    pub fn raise(&mut self, id: NodeId) {
        let Some(parent) = self.node(id).and_then(|n| n.parent) else { return };
        let Some(p) = self.node_mut(parent) else { return };
        if p.children.last() == Some(&id) {
            return;
        }
        p.children.retain(|c| *c != id);
        p.children.push(id);
        self.damage_node(id);
        // one that places its children by their order places them again
        self.invalidate(parent);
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
        let layer = self.layers.iter().rposition(|l| l.how.holds() && !l.away);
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
        self.env.back.set(back);
        self.focus_on(Some(order[next]));
        self.env.back.set(false);
        let r = self.rect_of(order[next]);
        self.reveal(order[next], r);
        true
    }

    /// The children as they are read.
    fn in_order(&self, id: NodeId) -> Vec<NodeId> {
        let all = self.children(id);
        let order = self.node(id).and_then(|n| n.widget.as_ref()).and_then(|w| w.children_order());
        order.map_or_else(|| all.to_vec(), |order| order.into_iter().filter(|c| all.contains(c)).collect())
    }

    /// Visits the visible and enabled nodes in order.
    fn collect(&self, id: NodeId, f: &mut dyn FnMut(&Ui, NodeId)) {
        let Some(n) = self.node(id) else { return };
        if !n.visible || !n.enabled || n.place.leaving.get() || is_empty(n.place.rect.get()) {
            return;
        }
        f(self, id);
        for child in self.in_order(id) {
            self.collect(child, f);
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
        let seen = self.seen_of(id, self.turned(r));
        if is_empty(seen) { [0; 4] } else { self.turned(seen) }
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

    /// The root of the last layer opened that is still there and is a `W`: what there is one of at a time looks for itself.
    pub fn layer_with<W: Widget>(&self) -> Option<NodeId> {
        self.layers.iter().rfind(|l| self.get::<W>(l.root).is_some()).map(|l| l.root)
    }

    /// Accessibility data of the exposed nodes and items, in reading order.
    ///
    /// The tree adds what it knows: what is disabled, what is modal, and the
    /// tooltip as the description of a component without one. What is inside a
    /// button (a card pressed as a whole, the body of an expander) or a separator
    /// (the sides of a split view) comes after it and not below it, because
    /// assistive technology reads each of them as a single thing. A layer that holds the keyboard with nothing in it to focus
    /// is told as focused.
    pub fn access(&mut self) -> Vec<AccessNode> {
        self.layout();
        let holds = self.layers.iter().rfind(|l| l.how.holds() && !l.away).map(|l| l.root).filter(|_| self.focus.is_none());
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
        if self.env.rtl {
            out.iter_mut().for_each(|n| n.rect = mirrored(n.rect, self.size.0));
        }
        out
    }

    fn access_node(&mut self, id: NodeId, depth: usize, disabled: bool, out: &mut Vec<AccessNode>) {
        let Some(n) = self.nodes.get(id.index as usize) else { return };
        if !n.visible || n.place.leaving.get() || is_empty(n.place.rect.get()) {
            return;
        }
        let Some(widget) = n.widget.as_ref() else { return };
        self.env.motion.replace(n.motion.take());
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
            let single = matches!(access.role, Role::Button | Role::Separator);
            out.push(AccessNode { id, item: None, depth, rect: widget.access_rect(&self.env, rect), focused, access });
            next += 1;
            for i in widget.access_items(&mut self.env, rect) {
                let mut access = i.access;
                access.disabled |= disabled;
                out.push(AccessNode { id, item: Some(i.index), depth: next + i.depth, rect: i.rect, focused: focused && active == Some(i.index), access });
            }
            next -= usize::from(single);
        }
        n.motion.set(self.env.motion.get_mut().take());
        for c in self.in_order(id) {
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
        self.env.motion.replace(n.motion.take());
        let items = n.widget.as_ref().map(|w| w.access_items(&mut self.env, n.place.rect.get())).unwrap_or_default();
        n.motion.set(self.env.motion.get_mut().take());
        items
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
        self.points = false;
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
            let r = self.rect_of(id);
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
                    None => Some(self.rect_of(id)),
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
        if self.text_of(id).is_none() || !self.access_do(id, None, AccessAction::Select(0, old.len())) {
            return false;
        }
        self.with_widget(id, |widget, cx| widget.paste(cx, text));
        // of a password there is only how long it is
        access(self).is_some_and(|a| a.password || a.value.is_some_and(|v| v == text || v != old))
    }

    /// The text of a field, with its caret; `None` in a component without one.
    pub fn access_text(&mut self, id: NodeId) -> Option<AccessText> {
        let mut text = self.text_of(id)?;
        if self.env.rtl {
            let width = self.size.0;
            text.x = width - text.x;
            for line in &mut text.lines {
                line.rect = mirrored(line.rect, width);
                line.edges.iter_mut().for_each(|x| *x = width - *x);
                line.cells.iter_mut().for_each(|c| *c = [width - c[1], width - c[0]]);
            }
        }
        Some(text)
    }

    fn text_of(&mut self, id: NodeId) -> Option<AccessText> {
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
        self.go_to(Some(id), layer, false);
        self.node(id).is_some()
    }
}

fn moved(r: Rect, by: (i32, i32)) -> Rect {
    [r[0] + by.0, r[1] + by.1, r[2] + by.0, r[3] + by.1]
}

/// Runs `paint` with one opacity for all it paints inside `r`; at once in a
/// target that cannot.
fn in_group(t: &mut dyn Target, r: Rect, opacity: u8, paint: &mut dyn FnMut(&mut dyn Target)) {
    let clip = t.clip();
    let r = intersect(r, clip);
    if opacity == 0 || is_empty(r) {
        return;
    }
    let group = opacity < 255 && t.begin_group(r);
    if group {
        t.set_clip(r);
    }
    paint(t);
    if group {
        t.set_clip(clip);
        t.end_group(opacity);
    }
}

/// What of a layer on its way the tree paints when it is on a surface of its
/// own; the rest is of the host.
fn as_popup(look: Look) -> Look {
    Look { opacity: 255, offset: (0, 0), ..look }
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
        Anchor::Over { r, up } => {
            w = w.max(r[2] - r[0]);
            (r[0], r[1] - up)
        }
        Anchor::Above(r) => (if r[2] - w < area[0] { r[0] } else { r[2] - w }, if r[1] - h < area[1] && r[3] + h <= area[3] { r[3] } else { r[1] - h }),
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

    /// A share that goes from 0 to [`ONE`] when `on`, and back: how much of a
    /// branch is unfolded. While it moves, this component is measured and placed
    /// again at every frame, and nothing else that did not change is. `key`
    /// tells the values of a component from each other, `part` and `animation`
    /// say who asks, for the theme to answer how it goes ([`Style::moves`]).
    ///
    /// The first time it is asked, after the component was hidden, and where
    /// nothing moves, it is there at once. [`Paint::share`] with the same key
    /// has the same value.
    pub fn share(&mut self, key: u8, animation: Animation, part: Part, on: bool) -> i32 {
        self.asks(Wish { layout: true, ..Wish::share(key, animation, part, on) })
    }

    /// The same for a number, such as a width or how far something scrolled, on
    /// its way to `to`.
    pub fn value(&mut self, key: u8, animation: Animation, part: Part, to: i32) -> i32 {
        self.asks(Wish { layout: true, ..Wish::new(key, animation, part, to) })
    }

    /// The same, already there: the user drags it.
    pub fn put(&mut self, key: u8, animation: Animation, part: Part, to: i32) -> i32 {
        self.asks(Wish { layout: true, from: Some(to), ..Wish::new(key, animation, part, to) })
    }

    fn asks(&mut self, wish: Wish) -> i32 {
        let node = &self.pass.nodes[self.id.index as usize];
        let mut motion = node.motion.take();
        if let Some(ends) = self.pass.ends {
            if motion.as_ref().is_some_and(|m| !m.is_at(&wish)) {
                ends.borrow_mut().push(self.id);
            }
            node.motion.set(motion);
            return wish.to[0];
        }
        let value = self.env.tween(&mut motion, (0, 0), (0, 0), &wish)[0];
        if let Some(m) = motion.as_mut().filter(|m| m.moves() && !m.listed) {
            m.listed = true;
            self.env.moving.get_mut().push(self.id);
        }
        node.motion.set(motion);
        value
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

    /// The share of the component itself: it was asked to take free space ([`Ui::set_grow`]).
    pub fn own_grow(&self) -> i32 {
        self.grow(self.id)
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

    /// Places a child that is only seen, on its way out: the body of a panel
    /// that closes. For the pointer, the keyboard and assistive technology it is
    /// not there any more. In the end it is not placed at all.
    pub fn place_leaving(&mut self, id: NodeId, r: Rect) {
        self.place(id, r);
        self.leaves(id);
    }

    /// The same for a child that something else has just placed, such as a [`crate::Flex`].
    pub fn leaves(&mut self, id: NodeId) {
        self.m.pass.nodes[id.index as usize].place.leaving.set(true);
    }

    /// Gives a child its rectangle. A child that is not placed, or gets an
    /// empty rectangle, is hidden with everything under it: no paint, no
    /// input, no Tab stop, no accessibility data.
    pub fn place(&mut self, id: NodeId, r: Rect) {
        let pass = self.m.pass;
        let node = &pass.nodes[id.index as usize];
        let p = &node.place;
        p.placed.set(pass.run);
        p.leaving.set(false);
        let old = p.rect.replace(r);
        let same = (old[2] - old[0], old[3] - old[1]) == (r[2] - r[0], r[3] - r[1]);
        if same && p.arranged.get() && p.caption.get() == self.m.env.joined_caption {
            if old != r {
                let (by, bound) = ((r[0] - old[0], r[1] - old[1]), p.bound.get());
                pass.changes.borrow_mut().push(Change { id, old: bound, whole: true, by: Some(by) });
                p.bound.set(moved(bound, by));
                pass.shift(id, by);
            }
            return;
        }
        if old != r {
            p.first.set(0);
            if p.noted.replace(pass.run) != pass.run {
                pass.note(id, old, false);
            }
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

/// The keys from here on are of the engine: one for each [`crate::Mark`], and those of the
/// scroll bars.
const MARKS: u8 = 200;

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

    /// A part with the look of its state at once, whatever the theme animates: one of which there are many alike, or that is there only for a moment.
    pub fn part_at_rest(&mut self, part: Part, r: Rect, state: State) {
        self.env.part_at_rest(self.target, part, r, state);
    }

    /// A part that changes its place or its width inside a cell: [`Env::part_in`].
    pub fn part_in(&mut self, part: Part, cell: Rect, r: Rect, state: State) {
        self.env.part_in(self.target, part, cell, r, state);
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

    /// The parts at the end of the rows are in other places in this frame, as when a scroll bar comes beside them: before
    /// they are painted. One that is not known where it is now shows its state at once; those that are go on.
    pub fn renew(&mut self, area: Rect) {
        self.env.renew(area);
    }

    /// Some bits of the state of a part are still on their way, though it has its new state already: for what
    /// waits for them to be gone. The part was painted before, in this paint.
    pub fn is_fading(&self, part: crate::Common, r: Rect, state: State) -> bool {
        self.env.is_fading(Part::Common(part), r, state)
    }

    /// Runs `paint` with a target that paints only inside `clips`, which do not
    /// overlap, as those of [`crate::corner_clips`].
    pub fn in_clips(&mut self, clips: &[Rect], paint: impl FnOnce(&mut Paint<'_>)) {
        if let Some(whole) = clips.iter().copied().reduce(join).filter(|_| self.env.probing.get() && !self.env.sampling.get()) {
            paint(self);
            // what is out of them does not move with what is in them
            for r in clips.iter().flat_map(|c| [[whole[0], c[1], c[0], c[3]], [c[2], c[1], whole[2], c[3]]]).filter(|r| !is_empty(*r)) {
                self.target.gradient(r, 0, 0, uui_scene::Axis::Vertical);
            }
            return;
        }
        let mut target = Cut::new(self.target, clips);
        paint(&mut Paint { target: &mut target, env: self.env, rect: self.rect, child_rects: self.child_rects, state: self.state, focused: self.focused, inherited: self.inherited });
    }

    /// Runs `paint` with a target where everything has this colour, or as usual with `None`: for the mark of an item that has one of its own.
    pub fn in_color(&mut self, color: Option<crate::Rgb>, paint: impl FnOnce(&mut Paint<'_>)) {
        let Some(color) = color else { return paint(self) };
        let mut target = uui_scene::Tinted { target: self.target, color };
        paint(&mut Paint { target: &mut target, env: self.env, rect: self.rect, child_rects: self.child_rects, state: self.state, focused: self.focused, inherited: self.inherited });
    }

    /// Paints what goes along when the component scrolls: its rows. All that is painted out of this
    /// call, below or above it, stands still (a header, the scroll bar, a border),
    /// and is painted again where the moved pixels would leave it. See [`ScrollBar::scrolled`].
    pub fn in_scroll(&mut self, paint: impl FnOnce(&mut Paint<'_>)) {
        if self.env.probing.get() && !self.env.sampling.get() {
            return;
        }
        let before = self.target.anchored().map(core::mem::take);
        paint(self);
        if let (Some(before), Some(now)) = (before, self.target.anchored()) {
            self.env.anchored.set(self.env.anchored.get() | *now);
            *now |= before;
        }
    }

    /// Paints a part only when the theme has its own drawing for it; false when
    /// it does not, and the component draws an icon instead.
    pub fn try_part(&mut self, part: Part, r: Rect, state: State) -> bool {
        self.env.own_part(self.target, part, r, state)
    }

    /// A share that goes from 0 to [`ONE`] when `on`, and back: the place of a
    /// thumb, an opacity. The theme answers how it goes ([`Style::moves`], with
    /// `animation` and `part`), and only `area` is painted again while it moves,
    /// with what `part` may paint around it. `key` tells the values of a
    /// component from each other.
    ///
    /// The first time it is asked, after the component was hidden or the theme
    /// or the size of the window changed, and where nothing moves, it is there
    /// at once. When `on` changes on the way it goes back from where it is.
    pub fn share(&mut self, key: u8, animation: Animation, part: Part, on: bool, area: Rect) -> i32 {
        self.asks(Wish { area, ..Wish::share(key, animation, part, on) })[0]
    }

    /// The same, along `how`, which the app chose and not the theme. The settings of
    /// movement hold for it too.
    pub fn share_along(&mut self, how: crate::Move, key: u8, animation: Animation, on: bool, area: Rect) -> i32 {
        self.asks(Wish { area, own: Some(how), ..Wish::share(key, animation, Part::SizeGrip, on) })[0]
    }

    /// The same for a number, on its way to `to`: the filled part of a bar.
    pub fn value(&mut self, key: u8, animation: Animation, part: Part, to: i32, area: Rect) -> i32 {
        self.asks(Wish { area, ..Wish::new(key, animation, part, to) })[0]
    }

    /// The same, already there: the user drags it.
    pub fn put(&mut self, key: u8, animation: Animation, part: Part, to: i32, area: Rect) -> i32 {
        self.asks(Wish { area, from: Some(to), ..Wish::new(key, animation, part, to) })[0]
    }

    /// As [`Paint::value`], of how far a bar in `area` is filled, in thousandths of its length: only what
    /// is filled, or not any more, is painted while it moves, and the round ends.
    pub fn filled(&mut self, key: u8, animation: Animation, part: Part, to: i32, area: Rect) -> i32 {
        self.asks(Wish { area, fills: true, ..Wish::new(key, animation, part, to) })[0]
    }

    /// As [`Paint::value`], of a number that moves what is in `area`: rows that
    /// glide, or make room. While it moves other things are at each place in it, and
    /// none of them is taken for the one that was there.
    pub fn shift(&mut self, key: u8, animation: Animation, part: Part, to: i32, area: Rect) -> i32 {
        self.asks(Wish { area, shifts: true, ..Wish::new(key, animation, part, to) })[0]
    }

    /// The share, from 0 to [`ONE`], of a component that takes the place of another in the same
    /// area: the page of a tab. It begins the first time it is asked after the component came into sight, when
    /// it `comes` in the place of the other; when it does not, or later, it is there. `on` only tells the theme which of
    /// two movements it is ([`crate::Change::on`]): that of what comes, or that of what goes. As in
    /// [`Paint::shift`], what was at a place in the area is not taken for what is there now.
    pub fn enter(&mut self, key: u8, animation: Animation, part: Part, on: bool, comes: bool, area: Rect) -> i32 {
        self.asks(Wish { area, on: Some(on), shifts: true, enters: comes.then_some(0), ..Wish::new(key, animation, part, ONE) })[0]
    }

    /// Paints the mark of what is chosen, in a theme where it is a thing of its own
    /// that goes from one item to another ([`Style::slides`]); in the others it
    /// does nothing. `what` is the item and `r` its rectangle; `None` when there is none to
    /// be seen. When the item itself is somewhere else, the mark is with it at once.
    /// The answer is where it is while it is on its way: an item it is over does not
    /// show what goes between two of them.
    pub fn mark(&mut self, mark: crate::Mark, what: Option<(usize, Rect)>, state: State) -> Option<Rect> {
        if !self.env.style.slides(mark) {
            return None;
        }
        let key = MARKS + mark as u8;
        let Some((what, to)) = what else {
            self.env.drop_tween(key);
            return None;
        };
        let part = Part::Common(crate::Common::Mark(mark));
        let wish = Wish { place: true, what: Some(what), to, area: to, ..Wish::share(key, Animation::Selection, part, true) };
        let now = self.asks(wish);
        self.part(part, now, state);
        (now != to).then_some(now)
    }

    /// The same for a rectangle that slides, inside the component: the mark
    /// under the chosen tab. What is painted again is where it was and where it
    /// is. When the component itself moves it goes with it, and with another
    /// size it is there at once.
    pub fn slide(&mut self, key: u8, animation: Animation, part: Part, to: Rect) -> Rect {
        self.asks(Wish { place: true, to, area: to, ..Wish::share(key, animation, part, true) })
    }

    pub(crate) fn asks(&mut self, wish: Wish) -> [i32; 4] {
        let r = self.rect;
        let mut motion = self.env.motion.take();
        let value = self.env.tween(&mut motion, (r[0], r[1]), (r[2] - r[0], r[3] - r[1]), &wish);
        self.env.motion.replace(motion);
        value
    }

    /// Paints the mark of an item when several may be chosen: each has one of its own, which goes nowhere, and is known by its place.
    pub fn mark_of(&mut self, mark: crate::Mark, r: Rect, state: State) {
        if self.env.style.slides(mark) {
            self.env.stands.set(true);
            self.part(Part::Common(crate::Common::Mark(mark)), r, state);
            self.env.stands.set(false);
        }
    }

    /// Paints things that go under others of the same component, as columns that scroll under those that stay. Parts are known by where
    /// they start, and two of one kind may start at the same place there: with a number for each of these groups, one is not taken for
    /// the other. What is painted without this is of group 0.
    pub fn apart(&mut self, group: u8, paint: impl FnOnce(&mut Paint<'_>)) {
        let before = self.env.group.replace(group);
        paint(self);
        self.env.group.set(before);
    }

    /// Paints a part that has another one in it, painted after it, which takes the presses in `other`: they do not show on this one.
    pub fn common_around(&mut self, part: crate::Common, r: Rect, state: State, other: Option<Rect>) {
        self.env.aside.set(other);
        self.common(part, r, state);
        self.env.aside.set(None);
    }

    /// Draws one line of text, its capitals centred vertically in `r`.
    pub fn text<'a>(&mut self, role: TextRole, text: impl Into<Run<'a>>, r: Rect, align: Align, color: crate::Rgb) {
        self.env.draw_text(self.target, role, text, r, align, color);
    }

    /// Draws one line in a face of the app ([`Env::draw_face`]).
    pub fn face_text<'a>(&mut self, face: &crate::Face<'_>, text: impl Into<Run<'a>>, r: Rect, align: Align, color: crate::Rgb) {
        self.env.draw_face(self.target, face, text, r, align, color);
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
    pub fn label_text<'a>(&mut self, role: TextRole, part: crate::Common, state: State, text: impl Into<Run<'a>>, r: Rect, align: Align) {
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
    /// Where a light layer may go: the window or, with popups of the host, what it gave ([`Ui::set_layer_room`]).
    pub room: Rect,
    /// Where the layer that it opened is, as it was laid out last; empty when none is.
    pub owned: Rect,
    /// Its children.
    pub children: &'a [NodeId],
    nodes: &'a [Node],
    out: &'a mut Vec<Action>,
    requests: &'a mut Vec<Request>,
    redraw: &'a mut Vec<Rect>,
    relayout: &'a mut bool,
    arrange: &'a mut bool,
    /// How many of `redraw` came before; all that goes with the rows, the rows, and how far.
    scrolled: &'a mut Vec<(usize, Rect, Rect, (i32, i32))>,
    only: &'a mut bool,
    reach: Reach,
    /// It has the focus, and that is shown.
    pub shows_focus: bool,
}

impl EventCx<'_> {
    /// The rectangle of one of its children, in their order.
    pub fn child_rect(&self, i: usize) -> Option<Rect> {
        Some(self.nodes[self.children.get(i)?.index as usize].place.rect.get())
    }

    /// Tells the app, or the owner of the layer, what happened.
    pub fn emit(&mut self, action: Action) {
        self.out.push(action);
    }

    /// The actions emitted so far in this event, taken out: for a component that holds another, hands it the event, and
    /// reads what it told without letting that out.
    pub fn taken(&mut self) -> Vec<Action> {
        core::mem::take(self.out)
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

    /// As [`Paint::share`], for a component that wants its movement to start at
    /// the time of the event and not at the frame that comes after it. The paint
    /// asks it again, in the same way.
    pub fn share(&mut self, key: u8, animation: Animation, part: Part, on: bool, area: Rect) -> i32 {
        self.asks(&Wish { area, ..Wish::share(key, animation, part, on) })
    }

    /// Starts a movement of [`Paint::share`] or [`Paint::shift`] from one end or from where
    /// it is, whatever was asked with the same key before: another
    /// branch of the tree opens. `from` is `None` for the end it does not go to.
    /// Where other things are in `area` now, tell it with [`EventCx::shifted`].
    pub fn begin(&mut self, key: u8, animation: Animation, part: Part, on: bool, from: Option<i32>, area: Rect) {
        let from = from.unwrap_or(if on { 0 } else { ONE });
        self.asks(&Wish { area, from: Some(from), ..Wish::share(key, animation, part, on) });
    }

    /// The mark of what is chosen ([`Paint::mark`]) is at its item in the next frame,
    /// and does not go there: where it was is gone. The caller has both painted again.
    pub fn drop_mark(&mut self, mark: crate::Mark) {
        self.env.drop_tween(MARKS + mark as u8);
    }

    /// What is painted in `area` is not what was there, though the component is the
    /// same: rows went to other places. As [`EventCx::drop_ink`] for a part of it, but
    /// the ripple goes on.
    pub fn shifted(&mut self, area: Rect) {
        let r = self.rect;
        if let Some(m) = self.env.motion.get_mut() {
            m.shift(self.env.frames.wrapping_add(1).max(1), [area[0] - r[0], area[1] - r[1], area[2] - r[0], area[3] - r[1]]);
        }
    }

    pub(crate) fn asks(&mut self, wish: &Wish) -> i32 {
        let r = self.rect;
        let mut motion = self.env.motion.take();
        let value = self.env.tween(&mut motion, (r[0], r[1]), (r[2] - r[0], r[3] - r[1]), wish)[0];
        self.env.motion.replace(motion);
        value
    }

    /// Asks for a new layout and paint.
    pub fn relayout(&mut self) {
        *self.relayout = true;
    }

    /// Asks for a new layout only: its children go to other places, and what the component
    /// paints by itself does not change with them, or was asked for with
    /// [`EventCx::redraw_in`].
    pub fn rearrange(&mut self) {
        *self.arrange = true;
    }

    /// What is seen in `rows` is `by` pixels away from here on, to the right and down, with all the
    /// pixels that go along ([`Paint::in_scroll`]); `area` is all that belongs to it, scroll
    /// bar included, which the caller has painted again where it changed. What was asked to be painted before this call goes along;
    /// after it, places are the new ones. A press the component was showing ends. [`ScrollBar::scrolled`] does all of it.
    pub fn scrolled(&mut self, area: Rect, rows: Rect, by: (i32, i32)) {
        self.scrolled.push((self.redraw.len(), area, rows, by));
    }

    /// The same for components that are already in boxes.
    pub fn open_boxed(&mut self, widget: Box<dyn Widget>, inside: Vec<Box<dyn Widget>>, how: Layer) {
        self.requests.push(Request::Open(widget, inside, how));
    }

    /// Opens a layer owned by this widget.
    pub fn open(&mut self, widget: impl Widget, how: Layer) {
        self.requests.push(Request::Open(Box::new(widget), Vec::new(), how));
    }

    /// The same, with a component inside the one of the layer.
    pub fn open_with(&mut self, widget: impl Widget, inside: impl Widget, how: Layer) {
        self.open_all(widget, alloc::vec![Box::new(inside)], how);
    }

    /// The same, with several.
    pub fn open_all(&mut self, widget: impl Widget, inside: Vec<Box<dyn Widget>>, how: Layer) {
        self.requests.push(Request::Open(Box::new(widget), inside, how));
    }

    /// Closes the layer this widget lives in. Actions emitted in the same event
    /// still reach the owner.
    pub fn close(&mut self) {
        self.requests.push(Request::CloseLayer);
    }

    /// Puts the layer this widget lives in somewhere else, its corner as this widget sees it; it stays inside the window
    /// ([`Ui::move_layer`]).
    pub fn move_layer(&mut self, x: i32, y: i32) {
        self.requests.push(Request::MoveLayer(x, y));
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

    /// Moves the focus into the layer this widget opened, where the press that chose it again took it out.
    pub fn focus_owned(&mut self) {
        self.requests.push(Request::FocusOwned);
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

    /// Makes a node the last child of its parent ([`Ui::raise`]).
    pub fn raise(&mut self, id: NodeId) {
        self.requests.push(Request::Raise(id));
    }

    /// Moves the focus to the first component in or under `id` that takes it, after the layout ([`Ui::focus_in`]).
    pub fn focus_in(&mut self, id: NodeId) {
        self.requests.push(Request::FocusIn(id));
    }

    /// Asks for [`Event::Tick`] when the clock (`env.clock`) gets to a time;
    /// it replaces the previous request of this widget.
    pub fn wake_at(&mut self, milliseconds: u32) {
        self.requests.push(Request::Wake(milliseconds));
    }

    /// Asks for [`Event::Repeat`] when the clock gets to a time, if the press that is held then is still the one on this
    /// widget: for what goes on while a button is held. It is apart from [`EventCx::wake_at`].
    pub fn repeat_at(&mut self, milliseconds: u32) {
        self.requests.push(Request::Repeat(milliseconds));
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
