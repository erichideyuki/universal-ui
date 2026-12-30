// SPDX-License-Identifier: MPL-2.0

//! A split view: two sides, and what is between them, which the user may drag. The panes of the scaffold are dragged by the
//! same code ([`PaneEdge`]).

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use core::cell::Cell;

use uui_core::shape::{contains, is_empty};
use uui_core::*;

/// How far the arrow keys move a division, in logical pixels, and in thousandths of the room.
const STEP: [i32; 2] = [16, 20];
/// The thinnest place where the pointer takes it, in logical pixels.
const REACH: i32 = 8;
/// Length of the grip, in logical pixels.
const GRIP: i32 = 32;
/// What each side keeps when the app says nothing, in logical pixels.
const LEAST: i32 = 48;

/// In what a length is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    /// Logical pixels.
    Px(Scale),
    /// Thousandths of this many display pixels.
    Share(i32),
}

impl Unit {
    fn px(self, v: i32) -> i32 {
        match self {
            Unit::Px(scale) => scale.px(v),
            Unit::Share(room) => ((i64::from(room) * i64::from(v) + 500) / 1000) as i32,
        }
    }

    /// Display pixels in it.
    pub fn told(self, px: i32) -> i32 {
        let (by, per) = match self {
            Unit::Px(scale) => (1 << 16, i64::from(scale.raw())),
            Unit::Share(room) => (1000, i64::from(room.max(1))),
        };
        ((i64::from(px.max(0)) * by + per / 2) / per) as i32
    }

    fn step(self) -> i32 {
        STEP[usize::from(matches!(self, Unit::Share(_)))]
    }
}

/// A division as it is on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Divide {
    /// The sides are one below the other.
    pub column: bool,
    /// The edge that does not move of the side that has the length, along the sides.
    pub from: i32,
    /// That side is the one after the division.
    pub back: bool,
    /// What the numbers below are in.
    pub unit: Unit,
    /// Length of that side.
    pub now: i32,
    /// The shortest it can be here.
    pub least: i32,
    /// The longest.
    pub most: i32,
}

impl Divide {
    fn access(&self, name: &str) -> Access {
        let now = self.now.clamp(self.least, self.most.max(self.least));
        Access {
            value: Some(format!("{now}")),
            range: Some((now, self.least, self.most.max(self.least))),
            // it is the line that is told, and not the sides
            vertical: Some(!self.column),
            ..Access::new(Role::Separator, name)
        }
    }

    fn cursor(&self) -> Cursor {
        if self.column { Cursor::SizeVertical } else { Cursor::SizeHorizontal }
    }
}

/// What the pointer and the keyboard do with a division.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hold {
    /// From the division to where it was taken.
    held: Option<i32>,
    focused: bool,
}

impl Hold {
    /// The new length after an event; `None` when the event is of somebody else. `first` is the one it had at the start.
    fn follow(&mut self, cx: &mut EventCx<'_>, event: Event, d: &Divide, first: i32) -> Option<i32> {
        let way = if d.back { -1 } else { 1 };
        let along = |x, y| if d.column { y } else { x };
        let to = match event {
            Event::Down { button: Button::Main, count, x, y, .. } => {
                cx.no_ink();
                if count == 2 {
                    first
                } else {
                    self.held = Some(along(x, y) - (d.from + way * d.unit.px(d.now)));
                    d.now
                }
            }
            Event::Move { x, y } => d.unit.told(way * (along(x, y) - self.held? - d.from)),
            Event::Up { .. } => {
                self.held.take()?;
                d.now
            }
            Event::Focus(on) => {
                self.focused = on;
                d.now
            }
            // keys that something inside a side did not use are not ours
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => match key {
                Key::Left if !d.column => d.now - way * d.unit.step(),
                Key::Right if !d.column => d.now + way * d.unit.step(),
                Key::Up if d.column => d.now - way * d.unit.step(),
                Key::Down if d.column => d.now + way * d.unit.step(),
                Key::Home => d.least,
                Key::End => d.most,
                _ => return None,
            },
            Event::Access(None, AccessAction::Increase) => d.now + d.unit.step(),
            Event::Access(None, AccessAction::Decrease) => d.now - d.unit.step(),
            Event::Access(None, AccessAction::SetValue(v)) => v,
            _ => return None,
        };
        Some(if to == d.now { to } else { to.min(d.most).max(d.least) })
    }
}

/// Where the pointer takes a division: at least [`REACH`] wide.
fn reach(env: &Env, zone: Rect, column: bool) -> Rect {
    let (a, b) = if column { (1, 3) } else { (0, 2) };
    let wide = env.px(REACH).max(zone[b] - zone[a]);
    let mut out = zone;
    out[a] = mid(zone[a], zone[b], wide);
    out[b] = out[a] + wide;
    out
}

/// What is between the two sides of a [`SplitView`]. Its measures are in logical pixels.
///
/// The pointer takes it in 8 pixels at least, however thin it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Between {
    width: i32,
    color: Option<ColorRole>,
    line: bool,
    grip: bool,
}

impl Between {
    /// Nothing: the sides touch.
    pub const NONE: Between = Between { width: 0, color: None, line: false, grip: false };
    /// A line of the theme.
    pub const LINE: Between = Between { line: true, ..Between::NONE };

    /// Only space, through which what is behind shows.
    pub const fn space(width: i32) -> Between {
        Between { width, ..Between::NONE }
    }

    /// A border of this width, in the colour of the lines of the theme.
    pub const fn border(width: i32) -> Between {
        Between::space(width).color(ColorRole::Line)
    }

    /// Fills it with a colour of the theme.
    pub const fn color(self, color: ColorRole) -> Between {
        Between { color: Some(color), ..self }
    }

    /// A line in the middle of it.
    pub const fn line(self) -> Between {
        Between { line: true, ..self }
    }

    /// The grip of the theme in the middle of it, which tells that it moves. It needs 8 pixels, and gets them.
    pub const fn grip(self) -> Between {
        Between { grip: true, ..self }
    }

    fn thick(&self, env: &Env) -> i32 {
        let width = if self.grip { self.width.max(REACH) } else { self.width };
        env.px(width.max(0)).max(if self.line { env.stroke(1) } else { 0 })
    }

    fn paint(&self, cx: &mut Paint<'_>, r: Rect, column: bool) {
        if let Some(color) = self.color {
            cx.target.fill(r, cx.env.style.color(color));
        }
        let (a, b) = if column { (1, 3) } else { (0, 2) };
        let still = cx.state.at_rest();
        if self.line {
            let line = cx.env.stroke(1);
            let mut q = r;
            q[a] = mid(r[a], r[b], line);
            q[b] = q[a] + line;
            cx.common(Common::Divider, q, still);
        }
        if self.grip {
            let mut q = r;
            let wide = cx.px(REACH);
            q[a] = mid(r[a], r[b], wide);
            q[b] = q[a] + wide;
            let (c, d) = (1 - a, 5 - b);
            let long = cx.px(GRIP).min(r[d] - r[c]);
            q[c] = mid(r[c], r[d], long);
            q[d] = q[c] + long;
            cx.common(Common::ToolHandle, q, still);
        }
    }
}

/// The side that has a length of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keeps {
    First,
    Second,
    /// None: the length is what the first has of the room, in thousandths.
    Share,
}

/// Where a division is, along the sides and from the corner of the component.
#[derive(Clone, Copy, Debug)]
struct Seen {
    /// Start and end of what is between the sides.
    between: (i32, i32),
    /// Start and end of where the pointer takes it.
    taken: (i32, i32),
    divide: Divide,
}

/// Two sides: its first two children that are seen. With one of them hidden the other takes all of it.
///
/// One side is fixed and the other takes what is left ([`SplitView::first`], [`SplitView::second`]), or both change with the
/// room ([`SplitView::share`]). It is split in halves, with a line between them, unless the app says otherwise. A side does not
/// cut what is in it: what may not fit goes in a [`Scroll`].
///
/// When the user moves the division it emits [`Action::Value`] with the new length, which the app may keep and give back.
/// Two clicks on it bring back the one it had at the start.
#[derive(Clone, Debug)]
pub struct SplitView {
    column: bool,
    keeps: Keeps,
    length: i32,
    /// The length it was made with.
    declared: i32,
    /// Least and most of the side with the length.
    limits: (i32, i32),
    other: i32,
    between: Between,
    /// The name of the division, when it can be moved.
    name: Option<String>,
    hold: Hold,
    /// The division as it was placed last; none with only one side.
    seen: Cell<Option<Seen>>,
}

impl SplitView {
    fn new(column: bool) -> SplitView {
        SplitView {
            column,
            keeps: Keeps::Share,
            length: 500,
            declared: 500,
            limits: (LEAST, 0),
            other: LEAST,
            between: Between::LINE,
            name: None,
            hold: Hold::default(),
            seen: Cell::new(None),
        }
    }

    /// The sides are beside each other.
    pub fn row() -> SplitView {
        SplitView::new(false)
    }

    /// The sides are one below the other.
    pub fn column() -> SplitView {
        SplitView::new(true)
    }

    fn keep(self, keeps: Keeps, length: i32) -> SplitView {
        let length = length.max(0);
        SplitView { keeps, length, declared: length, ..self }
    }

    /// The first side has this length, in logical pixels, and the second takes what is left.
    pub fn first(self, px: i32) -> SplitView {
        self.keep(Keeps::First, px)
    }

    /// The second side has this length, in logical pixels, and the first takes what is left.
    pub fn second(self, px: i32) -> SplitView {
        self.keep(Keeps::Second, px)
    }

    /// Both change with the room: the first has this many thousandths of it.
    pub fn share(self, thousandths: i32) -> SplitView {
        self.keep(Keeps::Share, thousandths.min(1000))
    }

    /// The least and the most of the side with a length (of the first one, with [`SplitView::share`]), in logical pixels. A
    /// most of 0 is no limit. The least is 48 when nothing is said.
    pub fn limits(self, least: i32, most: i32) -> SplitView {
        SplitView { limits: (least.max(0), most.max(0)), ..self }
    }

    /// What the other side keeps, in logical pixels; 48 when nothing is said. Where there is no room for both, the side with
    /// the length gives way down to its least.
    pub fn other_least(self, px: i32) -> SplitView {
        SplitView { other: px.max(0), ..self }
    }

    /// What is between them.
    pub fn between(self, between: Between) -> SplitView {
        SplitView { between, ..self }
    }

    /// The user may move the division. `name` is what a screen reader says of it, such as "Height of the notes".
    pub fn resizable(self, name: &str) -> SplitView {
        SplitView { name: Some(name.into()), ..self }
    }

    /// The length asked for: logical pixels, or thousandths with [`SplitView::share`]. In a small room the side may be shorter.
    pub fn length(&self) -> i32 {
        self.length
    }

    /// Changes it.
    pub fn set_length(&mut self, length: i32) {
        self.length = length.max(0);
    }

    /// Changes what is between the sides.
    pub fn set_between(&mut self, between: Between) {
        self.between = between;
    }

    /// Lets the user move the division, or not any more; the name is as in [`SplitView::resizable`].
    pub fn set_resizable(&mut self, name: Option<&str>) {
        self.name = name.map(Into::into);
        self.hold = Hold::default();
    }

    fn unit(&self, env: &Env, room: i32) -> Unit {
        if self.keeps == Keeps::Share { Unit::Share(room) } else { Unit::Px(env.scale()) }
    }

    /// Least, now and most of the side with the length, in display pixels.
    fn lengths(&self, env: &Env, room: i32) -> [i32; 3] {
        let least = env.px(self.limits.0).min(room);
        let most = if self.limits.1 > 0 { env.px(self.limits.1) } else { room };
        let most = most.min(room - env.px(self.other)).max(least);
        [least, self.unit(env, room).px(self.length).clamp(least, most), most]
    }

    /// The part of `r` between two places along the sides.
    fn part(&self, r: Rect, (from, to): (i32, i32)) -> Rect {
        if self.column { [r[0], r[1] + from, r[2], r[1] + to] } else { [r[0] + from, r[1], r[0] + to, r[3]] }
    }

    /// Where the pointer takes the division in `r`, and how that is in the window; `None` when it cannot be moved.
    fn taken(&self, r: Rect) -> Option<(Rect, Divide)> {
        self.name.as_ref()?;
        let Seen { taken, mut divide, .. } = self.seen.get()?;
        divide.from += if self.column { r[1] } else { r[0] };
        Some((self.part(r, taken), divide))
    }
}

impl Widget for SplitView {
    /// As long as its sides want to be, and not as the user left it: what is around it does not move with the division.
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let thick = self.between.thick(cx.env);
        let (mut along, mut across, mut n) = (0, 0, 0);
        for kid in cx.kids().take(2) {
            let (w, h) = cx.child(kid, max);
            let (a, b) = if self.column { (h, w) } else { (w, h) };
            let fixed = matches!((self.keeps, n), (Keeps::First, 0) | (Keeps::Second, 1));
            along += if fixed { cx.px(self.declared) } else { a };
            across = across.max(b);
            n += 1;
        }
        along += if n == 2 { thick } else { 0 };
        let (w, h) = if self.column { (across, along) } else { (along, across) };
        (w.min(max.0), h.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.seen.set(None);
        let mut kids = cx.kids();
        let Some(a) = kids.next() else { return };
        let Some(b) = kids.next() else { return cx.place(a, r) };
        let long = if self.column { r[3] - r[1] } else { r[2] - r[0] };
        let thick = self.between.thick(cx.env).min(long);
        let room = long - thick;
        let [least, now, most] = self.lengths(cx.env, room);
        let back = self.keeps == Keeps::Second;
        let at = if back { room - now } else { now };
        let between = (at, at + thick);
        cx.place(a, self.part(r, (0, at)));
        cx.place(b, self.part(r, (at + thick, long)));
        let unit = self.unit(cx.env, room);
        let zone = reach(cx.env, [at, 0, at + thick, 0], false);
        let divide = Divide { column: self.column, from: if back { long } else { 0 }, back, unit, now: unit.told(now), least: unit.told(least), most: unit.told(most) };
        self.seen.set(Some(Seen { between, taken: (zone[0].max(0), zone[2].min(long)), divide }));
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        if let Some(zone) = self.seen.get().map(|s| self.part(cx.rect, s.between)).filter(|zone| !is_empty(*zone)) {
            self.between.paint(cx, zone, self.column);
        }
    }

    fn paint_over(&self, cx: &mut Paint<'_>) {
        if let Some((zone, _)) = self.taken(cx.rect).filter(|_| cx.state.has(State::FOCUSED)) {
            cx.part(Part::FocusRect, zone, cx.state);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some((zone, d)) = self.taken(cx.rect) else {
            self.hold = Hold::default();
            return false;
        };
        // a press that nothing in a side used comes here too
        if matches!(event, Event::Down { x, y, .. } if !contains(zone, x, y)) {
            return false;
        }
        let Some(to) = self.hold.follow(cx, event, &d, self.declared) else { return false };
        if to != d.now {
            self.length = to;
            cx.emit(Action::Value(to));
            cx.relayout();
        }
        true
    }

    fn takes(&self, _: &Env, r: Rect, x: i32, y: i32) -> bool {
        self.taken(r).is_some_and(|(zone, _)| contains(zone, x, y))
    }

    fn cursor_in(&self, _: State, r: Rect, x: i32, y: i32) -> Option<Cursor> {
        self.taken(r).filter(|(zone, _)| self.hold.held.is_some() || contains(*zone, x, y)).map(|(_, d)| d.cursor())
    }

    fn focusable(&self) -> bool {
        self.name.is_some() && self.seen.get().is_some()
    }

    fn focused_by_press(&self) -> bool {
        false
    }

    fn hoverable(&self) -> bool {
        false
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn clips(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        match (&self.name, self.seen.get()) {
            (Some(name), Some(seen)) => seen.divide.access(name),
            _ => Access::default(),
        }
    }

    fn access_rect(&self, _: &Env, r: Rect) -> Rect {
        self.taken(r).map_or(r, |(zone, _)| zone)
    }
}

/// What the scaffold and the edge of one of its panes tell each other.
#[derive(Debug, Default)]
pub(crate) struct Shared {
    /// The width the user gave, in logical pixels.
    pub width: Cell<Option<i32>>,
    /// The edge as it was placed last.
    pub divide: Cell<Option<Divide>>,
}

/// The edge of a pane, over the space between two of them, which stays as the scaffold makes it.
pub(crate) struct PaneEdge {
    pub name: String,
    pub shared: Rc<Shared>,
    pub hold: Hold,
}

impl PaneEdge {
    /// Where it goes over the space `zone` between two panes.
    pub fn place(env: &Env, zone: Rect) -> Rect {
        reach(env, zone, false)
    }
}

impl Widget for PaneEdge {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        (cx.px(REACH), 0)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        if cx.state.has(State::FOCUSED) {
            cx.part(Part::FocusRect, cx.rect, cx.state);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(d) = self.shared.divide.get() else { return false };
        // the double click gives it back to the declaration
        let reset = matches!(event, Event::Down { button: Button::Main, count: 2, .. });
        let Some(to) = self.hold.follow(cx, event, &d, d.now) else { return false };
        if reset {
            self.shared.width.set(None);
            cx.emit(Action::Value(0));
        } else if to != d.now {
            self.shared.width.set(Some(to));
            cx.emit(Action::Value(to));
        } else {
            return true;
        }
        cx.relayout();
        true
    }

    fn takes(&self, _: &Env, _: Rect, _: i32, _: i32) -> bool {
        true
    }

    fn cursor(&self, _: Rect, _: i32, _: i32) -> Cursor {
        Cursor::SizeHorizontal
    }

    fn focusable(&self) -> bool {
        true
    }

    fn hoverable(&self) -> bool {
        false
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        self.shared.divide.get().map_or_else(Access::default, |d| d.access(&self.name))
    }
}
