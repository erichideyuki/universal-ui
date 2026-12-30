// SPDX-License-Identifier: MPL-2.0

//! A picker of any colour: an area, a strip and a field, which show the same colour (the WAI-ARIA "Slider" pattern for the first
//! two).

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use uui_core::shape::{Brush, Corners, Smoothing, blend, fill_round, inset, intersect, is_empty, mix, sides_of, stroke_round};
use uui_core::{Button as Pointer, *};
use uui_inputs::TextField;

use crate::color::{Hsv, TURN, WHOLE, hex, read_hex};

// Measures, in logical pixels.
const WIDTH: i32 = 256;
const AREA: i32 = 160;
const STRIP: i32 = 20;
const FIELD: i32 = 120;
/// Room for the focus around the area and the strip, and so around all.
const RING: i32 = 4;
/// Each colour of the old and the new.
const PATCH: i32 = 24;
/// The mark on the area, and the one on the strip.
const SPOT: i32 = 14;
const BAR: i32 = 10;
/// Width of the pieces with one saturation, or one hue: the eye does not tell two beside each other apart, and a slow machine
/// works out one colour for each of their rows.
const PIECE: i32 = 2;

/// What an arrow moves: one in a hundred, and one degree.
const STEP: i32 = WHOLE / 100;
const DEGREE: i32 = 1;
/// How many times that a page key moves, and an arrow with Shift.
const PAGE: i32 = 10;

/// What a [`ColorPicker`] shows and says; the app gives it in the language of the user.
#[derive(Clone, Copy, Debug)]
pub struct PickerNames {
    /// The area.
    pub area: &'static str,
    /// Across it.
    pub saturation: &'static str,
    /// Up in it.
    pub brightness: &'static str,
    /// The strip.
    pub hue: &'static str,
    /// The field.
    pub hexadecimal: &'static str,
    /// The colour as it is now.
    pub new: &'static str,
    /// The colour that was there.
    pub current: &'static str,
}

impl PickerNames {
    /// English.
    pub const ENGLISH: PickerNames =
        PickerNames { area: "Saturation and brightness", saturation: "Saturation", brightness: "Brightness", hue: "Hue", hexadecimal: "Hexadecimal", new: "New", current: "Current" };
}

/// The parts, in their order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Piece {
    Area,
    Strip,
    Field,
    Patches,
}

/// What the parts have together.
#[derive(Debug)]
struct Shared {
    names: PickerNames,
    hsv: Cell<Hsv>,
    /// Kept beside it: a colour that was typed is given back as it was.
    color: Cell<Rgb>,
    current: Rgb,
    field: RefCell<TextField>,
    /// Where each part is, from the corner of the picker.
    places: Cell<[Rect; 4]>,
}

impl Shared {
    fn show(&self, color: Rgb) {
        let color = color & 0xFF_FFFF;
        self.hsv.set(Hsv::of(color, self.hsv.get()));
        self.color.set(color);
        self.field.borrow_mut().set_text(&hex(color));
    }

    /// What one of the parts did: the others are painted where they change, and the app is told.
    fn change(&self, cx: &mut EventCx<'_>, own: Piece, hsv: Hsv, color: Rgb) {
        let (was, before) = (self.hsv.replace(hsv), self.color.replace(color));
        let places = self.places.get();
        let (x, y) = (cx.rect[0] - places[own as usize][0], cx.rect[1] - places[own as usize][1]);
        let place = |piece: Piece| {
            let r = places[piece as usize];
            [r[0] + x, r[1] + y, r[2] + x, r[3] + y]
        };
        if was.hue != hsv.hue {
            let strip = inner(cx.env, place(Piece::Strip));
            for hsv in [was, hsv] {
                let q = bar(cx.env, strip, hsv);
                cx.redraw_in(q);
            }
            cx.redraw_in(place(Piece::Area));
        } else if was != hsv {
            let area = inner(cx.env, place(Piece::Area));
            for hsv in [was, hsv] {
                let q = spot(cx.env, area, hsv);
                cx.redraw_in(q);
            }
        }
        if before != color {
            if own != Piece::Field {
                self.field.borrow_mut().set_text(&hex(color));
                cx.redraw_in(inset(place(Piece::Field), -cx.env.spill()));
            }
            cx.redraw_in(place(Piece::Patches));
            cx.emit(Action::Value(color as i32));
        }
    }

    fn put(&self, cx: &mut EventCx<'_>, own: Piece, hsv: Hsv) {
        if hsv != self.hsv.get() {
            self.change(cx, own, hsv, hsv.rgb());
        }
    }
}

/// A part of `r` without the room of the focus.
fn inner(env: &Env, r: Rect) -> Rect {
    inset(r, env.px(RING))
}

/// How far along `from..to` a value of `whole` is.
fn along(from: i32, to: i32, value: i32, whole: i32) -> i32 {
    from + ((to - from - 1).max(0) * value + whole / 2) / whole
}

/// The value of `whole` at a place of `from..to`, or at the end it is past.
fn value_at(from: i32, to: i32, at: i32, whole: i32) -> i32 {
    let room = (to - from - 1).max(1);
    ((at - from).clamp(0, room) * whole + room / 2) / room
}

/// The mark on the area: its middle is the colour, but where it would leave the area.
fn spot(env: &Env, r: Rect, hsv: Hsv) -> Rect {
    let side = env.px(SPOT);
    let (x, y) = (along(r[0], r[2], hsv.sat, WHOLE), along(r[1], r[3], WHOLE - hsv.val, WHOLE));
    let (x, y) = ((x - side / 2).min(r[2] - side).max(r[0]), (y - side / 2).min(r[3] - side).max(r[1]));
    [x, y, x + side, y + side]
}

/// The mark on the strip.
fn bar(env: &Env, r: Rect, hsv: Hsv) -> Rect {
    let wide = env.px(BAR);
    let x = (along(r[0], r[2], hsv.hue, TURN) - wide / 2).min(r[2] - wide).max(r[0]);
    [x, r[1], x + wide, r[3]]
}

/// The pieces of `r` that the clip shows: from where to where, and which of how many.
fn pieces(cx: &Paint<'_>, r: Rect) -> impl Iterator<Item = ([i32; 2], i32, i32)> + use<> {
    let (clip, wide) = (intersect(cx.target.clip(), r), cx.px(PIECE).max(1));
    let last = ((r[2] - r[0] + wide - 1) / wide - 1).max(1);
    let seen = if is_empty(clip) { 0..0 } else { (clip[0] - r[0]) / wide..(clip[2] - r[0] + wide - 1) / wide };
    seen.map(move |i| {
        let x = r[0] + i * wide;
        ([x, (x + wide).min(r[2])], i, last)
    })
}

/// White between two black lines: one of them is seen over any colour.
fn paint_mark(cx: &mut Paint<'_>, r: Rect, radius: i32) {
    let smooth = if cx.env.style.effect(Effect::Smooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth };
    let (thin, thick) = (cx.env.stroke(1), cx.env.stroke(2));
    for (from, wide, color) in [(0, thin, 0), (thin, thick, 0xFF_FFFF), (thin + thick, thin, 0)] {
        stroke_round(cx.target, inset(r, from), Corners::all((radius - from).max(0)), wide, color, smooth);
    }
}

/// What the area and the strip paint over their colours: that they cannot be used, or the focus around them.
fn paint_state(cx: &mut Paint<'_>, r: Rect) {
    if cx.state.has(State::DISABLED) {
        let color = cx.color(ColorRole::Window);
        blend(cx.target, r, color, 160);
    }
    if cx.state.has(State::FOCUSED) {
        cx.part(Part::FocusRect, cx.rect, State::FOCUSED);
    }
}

/// How far a key moves a value: a step, or a long one, with the two keys given.
fn stepped(key: Key, long: bool, (less, more): (Key, Key), step: i32) -> Option<i32> {
    let step = if long { step * PAGE } else { step };
    match key {
        k if k == less => Some(-step),
        k if k == more => Some(step),
        _ => None,
    }
}

/// Saturation across and brightness up.
struct Area {
    shared: Rc<Shared>,
    dragging: bool,
    /// The one of its two sliders that was moved last.
    up: bool,
}

/// Percent of a saturation or a brightness.
fn percent(v: i32) -> i32 {
    (v + 5) / 10
}

impl Area {
    /// Where each of its sliders is told to be: they are over each other, and assistive technology wants two places.
    fn halves(r: Rect) -> [Rect; 2] {
        let middle = (r[1] + r[3]) / 2;
        [[r[0], middle, r[2], r[3]], [r[0], r[1], r[2], middle]]
    }
}

impl Widget for Area {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, cx.px(AREA) + 2 * cx.px(RING))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, hsv) = (inner(cx.env, cx.rect), self.shared.hsv.get());
        let pure = Hsv { sat: WHOLE, val: WHOLE, ..hsv }.rgb();
        for (x, i, last) in pieces(cx, r) {
            // from its colour down to black
            let brush = Brush::Vertical(mix(0xFF_FFFF, pure, (i * 255 / last) as u8), 0);
            fill_round(cx.target, [x[0], r[1], x[1], r[3]], Corners::NONE, brush, Smoothing::Hard);
        }
        let q = spot(cx.env, r, hsv);
        paint_mark(cx, q, (q[2] - q[0]) / 2);
        paint_state(cx, r);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (r, hsv) = (inner(cx.env, cx.rect), self.shared.hsv.get());
        let mut to = hsv;
        match event {
            Event::Down { x, y, button: Pointer::Main, .. } => {
                cx.no_ink();
                self.dragging = true;
                (to.sat, to.val) = (value_at(r[0], r[2], x, WHOLE), WHOLE - value_at(r[1], r[3], y, WHOLE));
            }
            Event::Move { x, y } if self.dragging => (to.sat, to.val) = (value_at(r[0], r[2], x, WHOLE), WHOLE - value_at(r[1], r[3], y, WHOLE)),
            Event::Up { .. } => self.dragging = false,
            Event::Key(key, m) if !(m.ctrl || m.alt || m.meta) => {
                let up = stepped(key, m.shift, (Key::Down, Key::Up), STEP).or(stepped(key, true, (Key::PageDown, Key::PageUp), STEP));
                match (key, up) {
                    (_, Some(by)) => to.val += by,
                    (Key::Home, _) => to.sat = 0,
                    (Key::End, _) => to.sat = WHOLE,
                    _ => match stepped(key, m.shift, (Key::Left, Key::Right), STEP) {
                        Some(by) => to.sat += by,
                        None => return false,
                    },
                }
                self.up = up.is_some();
            }
            Event::Access(Some(i @ 0..=1), action) => {
                let value = if i == 1 { &mut to.val } else { &mut to.sat };
                match action {
                    AccessAction::Focus => {}
                    AccessAction::Increase => *value += STEP,
                    AccessAction::Decrease => *value -= STEP,
                    AccessAction::SetValue(v) => *value = v.clamp(0, 100) * 10,
                    _ => return false,
                }
                self.up = i == 1;
            }
            _ => return false,
        }
        let to = Hsv { sat: to.sat.clamp(0, WHOLE), val: to.val.clamp(0, WHOLE), ..to };
        self.shared.put(cx, Piece::Area, to);
        true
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
        Access { active_item: Some(usize::from(self.up)), ..Access::new(Role::Group, self.shared.names.area) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (hsv, names, halves) = (self.shared.hsv.get(), &self.shared.names, Area::halves(inner(env, r)));
        let slider = |index: usize, name: &str, value: i32| AccessItem {
            index,
            rect: halves[index],
            depth: 0,
            access: Access { value: Some(format!("{}%", percent(value))), range: Some((percent(value), 0, 100)), vertical: Some(index == 1), ..Access::new(Role::Slider, name) },
        };
        alloc::vec![slider(0, names.saturation, hsv.sat), slider(1, names.brightness, hsv.val)]
    }
}

/// The hues, side by side.
struct Strip {
    shared: Rc<Shared>,
    dragging: bool,
}

impl Widget for Strip {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, cx.px(STRIP) + 2 * cx.px(RING))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, hsv) = (inner(cx.env, cx.rect), self.shared.hsv.get());
        for (x, i, last) in pieces(cx, r) {
            let color = Hsv { hue: (i * TURN + last / 2) / last, sat: WHOLE, val: WHOLE }.rgb();
            cx.target.fill([x[0], r[1], x[1], r[3]], color);
        }
        let q = bar(cx.env, r, hsv);
        paint_mark(cx, q, cx.px(3));
        paint_state(cx, r);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (r, hsv) = (inner(cx.env, cx.rect), self.shared.hsv.get());
        let to = match event {
            Event::Down { x, button: Pointer::Main, .. } => {
                cx.no_ink();
                self.dragging = true;
                value_at(r[0], r[2], x, TURN)
            }
            Event::Move { x, .. } if self.dragging => value_at(r[0], r[2], x, TURN),
            Event::Up { .. } => {
                self.dragging = false;
                hsv.hue
            }
            Event::Key(Key::Home, m) if !(m.ctrl || m.alt || m.meta) => 0,
            Event::Key(Key::End, m) if !(m.ctrl || m.alt || m.meta) => TURN,
            Event::Key(key, m) if !(m.ctrl || m.alt || m.meta) => {
                let by = stepped(key, m.shift, (Key::Left, Key::Right), DEGREE).or(stepped(key, m.shift, (Key::Down, Key::Up), DEGREE)).or(stepped(key, true, (Key::PageDown, Key::PageUp), DEGREE));
                let Some(by) = by else { return false };
                hsv.hue + by
            }
            Event::Access(None, AccessAction::Increase) => hsv.hue + DEGREE,
            Event::Access(None, AccessAction::Decrease) => hsv.hue - DEGREE,
            Event::Access(None, AccessAction::SetValue(v)) => v,
            _ => return false,
        };
        self.shared.put(cx, Piece::Strip, Hsv { hue: to.clamp(0, TURN), ..hsv });
        true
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
        let hue = self.shared.hsv.get().hue;
        Access { value: Some(format!("{hue}°")), range: Some((hue, 0, TURN)), vertical: Some(false), ..Access::new(Role::Slider, self.shared.names.hue) }
    }
}

/// The colour as text. What is typed counts as soon as it is a colour; Enter, or the focus leaving, writes the colour again.
struct HexField(Rc<Shared>);

impl HexField {
    fn typed(&self, cx: &mut EventCx<'_>, before: &str) {
        // that the text changed is of no use to the app
        cx.taken();
        let text: String = self.0.field.borrow().value().into();
        if text == before {
            return;
        }
        cx.redraw();
        if let Some(color) = read_hex(&text) {
            self.0.change(cx, Piece::Field, Hsv::of(color, self.0.hsv.get()), color);
        }
    }

    fn write(&self, cx: &mut EventCx<'_>) {
        let text = hex(self.0.color.get());
        let mut field = self.0.field.borrow_mut();
        if field.value() != text {
            field.set_text(&text);
            cx.redraw();
        }
    }
}

impl Widget for HexField {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.0.field.borrow().measure(cx, max)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn cursor(&self, r: Rect, x: i32, y: i32) -> Cursor {
        self.0.field.borrow().cursor(r, x, y)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        self.0.field.borrow().paint(cx);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        // what a dialog does with Enter is of the dialog
        if matches!(event, Event::Key(Key::Enter, _)) {
            self.write(cx);
            return false;
        }
        let before: String = self.0.field.borrow().value().into();
        let used = self.0.field.borrow_mut().event(cx, event);
        self.typed(cx, &before);
        if event == Event::Focus(false) {
            self.write(cx);
        }
        used
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        let before: String = self.0.field.borrow().value().into();
        self.0.field.borrow_mut().paste(cx, text);
        self.typed(cx, &before);
    }

    fn access(&self) -> Access {
        self.0.field.borrow().access()
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        self.0.field.borrow().access_text(env, r)
    }
}

/// The new colour and the one that was there, side by side under their names.
struct Patches(Rc<Shared>);

impl Widget for Patches {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, cx.env.line(TextRole::Small) + cx.px(2) + cx.px(PATCH))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, line, s) = (cx.rect, cx.env.stroke(1), &self.0);
        let (middle, top) = ((r[0] + r[2]) / 2, r[1] + cx.env.line(TextRole::Small));
        let (text, frame) = (cx.color(ColorRole::TextDim), cx.color(ColorRole::Line));
        let boxed = [r[0], top + cx.px(2), r[2], r[3]];
        for (from, to, name, color) in [(r[0], middle, s.names.new, s.color.get()), (middle, r[2], s.names.current, s.current)] {
            cx.text(TextRole::Small, name, [from, r[1], to, top], Align::Start, text);
            cx.target.fill([from, boxed[1], to, boxed[3]], color);
        }
        for side in sides_of(boxed, inset(boxed, line)) {
            cx.target.fill(side, frame);
        }
    }

    fn access(&self) -> Access {
        let s = &self.0;
        Access::new(Role::Image, &format!("{} {}, {} {}", s.names.new, hex(s.color.get()), s.names.current, hex(s.current)))
    }
}

/// A picker of any colour: saturation and brightness in an area, the hue in a strip, a field with the hexadecimal, and the new
/// colour beside the one that was there. Put it in the tree with [`ColorPicker::show`].
///
/// Its parts emit [`Action::Value`] with the colour at every change; [`ColorPicker::told`] reads it. An app that only wants the
/// last one, as with a dialog, asks [`ColorPicker::color`].
#[derive(Clone, Debug)]
pub struct ColorPicker {
    name: String,
    shared: Rc<Shared>,
}

impl ColorPicker {
    /// Starting at a colour, which stays as the current one.
    pub fn new(name: &str, color: Rgb) -> ColorPicker {
        ColorPicker::named(name, color, PickerNames::ENGLISH)
    }

    /// The same with other words.
    pub fn named(name: &str, color: Rgb, names: PickerNames) -> ColorPicker {
        let field = TextField::new(names.hexadecimal).max_length(7).direction(Direction::Ltr).width(FIELD);
        let start = Hsv { hue: 0, sat: 0, val: 0 };
        let shared = Shared { names, hsv: Cell::new(start), color: Cell::new(0), current: color & 0xFF_FFFF, field: RefCell::new(field), places: Cell::default() };
        shared.show(color);
        ColorPicker { name: name.into(), shared: Rc::new(shared) }
    }

    /// Adds it, with its parts, to `parent`. The node is that of the picker.
    pub fn show(self, ui: &mut Ui, parent: NodeId) -> NodeId {
        let shared = self.shared.clone();
        let id = ui.add(parent, self);
        ui.add(id, Area { shared: shared.clone(), dragging: false, up: false });
        ui.add(id, Strip { shared: shared.clone(), dragging: false });
        ui.add(id, HexField(shared.clone()));
        ui.add(id, Patches(shared));
        id
    }

    /// The colour, when the event is of a part of the picker `id`.
    pub fn told(ui: &Ui, id: NodeId, event: &UiEvent) -> Option<Rgb> {
        match event.action {
            Action::Value(color) if ui.children(id).contains(&event.source) => Some(color as Rgb),
            _ => None,
        }
    }

    /// The colour as it is now.
    pub fn color(&self) -> Rgb {
        self.shared.color.get()
    }

    /// Changes it, without telling the app.
    pub fn set_color(&mut self, color: Rgb) {
        // the hue of a dark colour is not known by the colour alone
        if color & 0xFF_FFFF != self.shared.color.get() {
            self.shared.show(color);
        }
    }
}

impl Widget for ColorPicker {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (ring, gap) = (cx.px(RING), cx.px(RING));
        let width = (cx.px(WIDTH) + 2 * ring).min(max.0);
        let mut height = gap + ring;
        let mut foot = 0;
        for (i, kid) in cx.children().into_iter().enumerate() {
            let high = cx.child(kid, (width, UNBOUNDED)).1;
            if i < Piece::Field as usize { height += high } else { foot = high.max(foot) }
        }
        (width, height + foot)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let (ring, gap, width) = (cx.px(RING), cx.px(RING), r[2] - r[0]);
        let kids = cx.children();
        let [area, strip, field, patches] = kids[..] else { return };
        let mut high = |id| cx.child(id, (width, UNBOUNDED)).1;
        let (a, s, foot) = (high(area), high(strip), high(field).max(high(patches)));
        let (y1, y2) = (r[1] + a, r[1] + a + s + gap);
        let split = r[0] + ring + cx.px(FIELD).min((width - 2 * ring) / 2);
        let places = [
            [r[0], r[1], r[2], y1],
            [r[0], y1, r[2], y1 + s],
            [r[0] + ring, y2, split, y2 + foot],
            [split + cx.px(16), y2, r[2] - ring, y2 + foot],
        ];
        for (id, place) in [area, strip, field, patches].into_iter().zip(places) {
            cx.place(id, place);
        }
        self.shared.places.set(places.map(|q| [q[0] - r[0], q[1] - r[1], q[2] - r[0], q[3] - r[1]]));
    }

    fn paints(&self) -> bool {
        false
    }

    fn access(&self) -> Access {
        Access::new(Role::Group, &self.name)
    }
}
