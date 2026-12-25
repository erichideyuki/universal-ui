// SPDX-License-Identifier: MPL-2.0

//! What moves: the settings, the values of a component, the states of its
//! parts, the layers and the layout, with a plain theme where everything does.

use uui_core::*;
use uui_render_soft::Pixels;
use uui_testkit::{Lively, Plain, Shot, click, press, shot, ui};

const SIZE: (i32, i32) = (200, 160);

/// A tree that keeps its image, as a window does.
struct Screen {
    ui: Ui,
    pixels: Vec<u32>,
    clock: u32,
}

impl Screen {
    fn new(root: impl Widget) -> Screen {
        Screen { ui: ui(Box::new(Lively::default()), Box::new(Lively::default()), SIZE, root), pixels: vec![0; (SIZE.0 * SIZE.1) as usize], clock: 1000 }
    }

    /// Paints what changed; how many pixels it was.
    fn paint(&mut self) -> i32 {
        let mut area = 0;
        for r in self.ui.take_damage() {
            let mut t = Pixels::new(&mut self.pixels, SIZE.0, SIZE.1);
            t.set_clip(r);
            t.fill(r, 0xFFFFFF);
            self.ui.paint(&mut t);
            area += (r[2] - r[0]) * (r[3] - r[1]);
        }
        area
    }

    /// Goes on by a time and paints; what is on the screen is what a whole paint
    /// gives.
    fn after(&mut self, ms: u32) -> i32 {
        self.clock += ms;
        self.ui.tick(self.clock);
        let area = self.paint();
        let whole = shot(SIZE.0, SIZE.1, 0xFFFFFF, |t| self.ui.paint(t));
        assert!(whole.pixels == self.pixels, "the paint in parts at {}", self.clock);
        area
    }

    fn at(&self, x: i32, y: i32) -> Rgb {
        self.pixels[(y * SIZE.0 + x) as usize]
    }

    fn rests(&self) -> bool {
        !self.ui.needs_paint() && self.ui.next_wake().is_none()
    }
}

const THUMB: Part = Part::Common(Common::Switch { position: 0 });

/// A box of 60 by 20 with a mark that slides 100 pixels to the right when it is
/// on.
#[derive(Default)]
struct Slide {
    on: bool,
    chosen: usize,
}

impl Slide {
    fn mark(&self, r: Rect) -> Rect {
        let x = r[0] + self.chosen as i32 * 30;
        [x, r[1] + 20, x + 30 + 10 * self.chosen as i32, r[1] + 24]
    }
}

impl Widget for Slide {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, 24)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let [x, y, ..] = cx.rect;
        let share = cx.share(0, Animation::Toggle, THUMB, self.on, [x, y, x + 110, y + 10]);
        let left = x + part_of(100, share);
        cx.target.fill([left, y, left + 10, y + 10], 0xFF0000);
        let mark = cx.slide(1, Animation::Selection, Part::Common(Common::Tab(Place::Only)), self.mark(cx.rect));
        cx.target.fill(mark, 0x0000FF);
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if let Event::Item(_) = event {
            self.on = !self.on;
            cx.redraw();
        }
        true
    }
}

/// Where the red square starts.
fn thumb(s: &Screen) -> i32 {
    (0..SIZE.0).find(|x| s.at(*x, 2) == 0xFF0000).unwrap_or(-1)
}

/// Where the blue mark is.
fn mark(s: &Screen) -> (i32, i32) {
    let on = |x: &i32| s.at(*x, 22) == 0x0000FF;
    ((0..SIZE.0).find(on).unwrap_or(-1), (0..SIZE.0).filter(on).count() as i32)
}

/// Its theme leaves by 4 around a part.
fn slides() -> (Screen, NodeId) {
    let s = Screen::new(Flex::column());
    let mut s = s;
    let root = s.ui.root();
    let id = s.ui.add(root, Slide::default());
    (s, id)
}

#[test]
fn a_value_goes_from_where_it_is_to_where_it_is_wanted() {
    let (mut s, id) = slides();
    s.ui.get_mut::<Slide>(id).unwrap().on = true;
    // the first time it is there
    s.after(0);
    assert_eq!((thumb(&s), s.rests()), (100, true));
    s.ui.get_mut::<Slide>(id).unwrap().on = false;
    s.after(16);
    assert_eq!((thumb(&s), s.ui.needs_paint()), (100, true));
    s.after(40);
    let middle = thumb(&s);
    assert!((1..100).contains(&middle), "{middle}");
    // back from where it is
    s.ui.get_mut::<Slide>(id).unwrap().on = true;
    s.after(0);
    assert_eq!(thumb(&s), middle);
    s.after(20);
    assert!(thumb(&s) > middle);
    // a long pause changes nothing of where it ends
    s.after(5000);
    assert_eq!((thumb(&s), s.rests()), (100, true));
    s.after(16);
    assert_eq!(s.after(16), 0);
}

#[test]
fn only_what_moves_is_painted() {
    let (mut s, id) = slides();
    s.after(0);
    s.ui.send(id, Event::Item(0));
    s.after(16);
    let area = s.after(16);
    // the area it told, with what the theme may paint around it
    assert!((110 * 10..=118 * 14).contains(&area), "{area}");
    s.after(1000);
    // the mark: where it was and where it is
    s.ui.get_mut::<Slide>(id).unwrap().chosen = 1;
    s.after(16);
    let mut most = 0;
    while !s.rests() {
        most = most.max(s.after(16));
    }
    assert!((30 * 4..=(70 + 8) * 12).contains(&most), "{most}");
    assert_eq!(mark(&s), (30, 40));
}

#[test]
fn a_rectangle_slides_with_its_component_and_not_in_it() {
    let (mut s, id) = slides();
    s.after(0);
    assert_eq!(mark(&s), (0, 30));
    s.ui.get_mut::<Slide>(id).unwrap().chosen = 2;
    s.after(16);
    s.after(60);
    let (x, w) = mark(&s);
    assert!((1..60).contains(&x) && (31..50).contains(&w), "{x} {w}");
    s.after(1000);
    assert_eq!(mark(&s), (60, 50));
    // the size of the component changed, and nobody chose anything
    let root = s.ui.root();
    *s.ui.get_mut::<Flex>(root).unwrap() = Flex::column().width(150).pad_sides([8, 0, 0, 0]);
    s.after(16);
    assert_eq!((mark(&s), s.rests()), ((68, 50), true));
}

#[test]
fn nothing_moves_that_nobody_saw() {
    let (mut s, id) = slides();
    s.after(0);
    // hidden and shown again
    s.ui.set_visible(id, false);
    s.after(16);
    s.ui.get_mut::<Slide>(id).unwrap().on = true;
    s.ui.set_visible(id, true);
    s.after(16);
    assert_eq!((thumb(&s), s.rests()), (100, true));
    // a theme, a scale or a size of the window
    for change in [|ui: &mut Ui| ui.set_styles(Box::new(Lively::default()), Box::new(Lively::default())), |ui: &mut Ui| ui.resize(200, 159), |ui: &mut Ui| ui.resize(200, 160)] {
        s.ui.send(id, Event::Item(0));
        change(&mut s.ui);
        s.after(16);
        assert!(s.rests() && matches!(thumb(&s), 0 | 100), "{}", thumb(&s));
    }
    // scrolled out of view
    let mut s = Screen::new(Scroll::new());
    let root = s.ui.root();
    let column = s.ui.add(root, Flex::column());
    let id = s.ui.add(column, Slide::default());
    s.ui.add(column, Flex::column().height(500));
    // and there at once: on its way out it would be seen
    s.ui.set_token("uui.motion.scroll", Some(Value::Motion(Motion::Off)));
    s.after(0);
    s.ui.wheel(50, 50, 100);
    s.after(16);
    s.ui.get_mut::<Slide>(id).unwrap().on = true;
    s.after(16);
    s.ui.wheel(50, 50, -100);
    s.after(16);
    s.after(16);
    assert_eq!((thumb(&s), s.rests()), (100, true));
}

#[test]
fn a_program_without_a_clock_sees_the_end() {
    let mut ui = ui(Box::new(Lively::default()), Box::new(Lively::default()), SIZE, Flex::column());
    let root = ui.root();
    let id = ui.add(root, Slide::default());
    let first = |s: &Shot| (0..SIZE.0).find(|x| s.at(*x, 2) == 0xFF0000);
    let paint = |ui: &mut Ui| {
        ui.take_damage();
        shot(SIZE.0, SIZE.1, 0, |t| ui.paint(t))
    };
    assert_eq!(first(&paint(&mut ui)), Some(0));
    ui.send(id, Event::Item(0));
    assert_eq!(first(&paint(&mut ui)), Some(100));
    let layer = ui.open_layer(Box::new(Surface(90, 40)), Layer { anchor: Anchor::Centre, modal: true, light: false, takes_focus: false }, None);
    let open = paint(&mut ui);
    assert_eq!((open.at(100, 80), open.at(2, 150)), (0x123456, 0));
    ui.close_layer(layer);
    assert_ne!(paint(&mut ui).at(100, 80), 0x123456);
}

#[test]
fn a_setting_of_its_own_wins_then_that_of_all_then_the_system() {
    let on = |v| Value::parse(v);
    // system, all, its own, and whether it moves
    let table = [
        (true, None, None, true),
        (false, None, None, false),
        (false, Some("on"), None, true),
        (true, Some("off"), None, false),
        (true, Some("off"), Some("on"), true),
        (false, Some("auto"), Some("on"), true),
        (true, Some("on"), Some("off"), false),
        (true, Some("auto"), Some("auto"), true),
        (false, Some("auto"), Some("auto"), false),
    ];
    for (system, all, own, moves) in table {
        let (mut s, id) = slides();
        s.ui.set_system_motion(system);
        assert!(s.ui.set_token("uui.motion", all.and_then(on)) && s.ui.set_token("uui.motion.toggle", own.and_then(on)));
        // they are of the user: another theme keeps them
        s.ui.set_styles(Box::new(Lively::default()), Box::new(Lively::default()));
        assert_eq!(s.ui.env.moves(Animation::Toggle), moves);
        s.after(0);
        s.ui.send(id, Event::Item(0));
        s.after(16);
        assert_eq!(!s.rests(), moves, "{system} {all:?} {own:?}");
        assert_eq!(thumb(&s), if moves { 0 } else { 100 });
    }
    // turned off on the way: at once at the end
    let (mut s, id) = slides();
    s.after(0);
    s.ui.send(id, Event::Item(0));
    s.after(16);
    s.after(50);
    s.ui.set_motion(Motion::Off);
    s.after(0);
    assert_eq!((thumb(&s), s.rests()), (100, true));
    assert_eq!(s.ui.env.motion(), Motion::Off);
    // a machine that cannot show it, and one that can again
    s.ui.set_motion(Motion::Auto);
    s.ui.send(id, Event::Item(0));
    s.after(16);
    s.after(50);
    s.ui.hurry(true);
    s.after(0);
    assert_eq!((thumb(&s), s.rests()), (0, true));
    s.ui.send(id, Event::Item(0));
    s.after(16);
    assert_eq!((thumb(&s), s.rests()), (100, true));
    s.ui.hurry(false);
    s.ui.send(id, Event::Item(0));
    s.after(16);
    assert_eq!((thumb(&s), s.rests()), (100, false));
}

/// Rows of 20 that light up and are chosen, with a label in each.
#[derive(Default)]
struct Rows {
    count: usize,
    hot: Option<usize>,
    chosen: Vec<usize>,
    /// Rows scrolled out at the top.
    skip: usize,
}

impl Rows {
    fn row(r: Rect, i: usize) -> Rect {
        [r[0], r[1] + 20 * i as i32, r[2], r[1] + 20 * i as i32 + 20]
    }
}

impl Widget for Rows {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, 20 * self.count as i32)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        for i in 0..self.count {
            let r = Rows::row(cx.rect, i);
            if shape::is_empty(shape::intersect(r, cx.target.clip())) {
                continue;
            }
            let state = State::NONE.when(self.hot == Some(i), State::HOT).when(self.chosen.contains(&(i + self.skip)), State::SELECTED).when(cx.state.has(State::DISABLED), State::DISABLED);
            cx.common(Common::ListRow, r, state);
            cx.label_text(TextRole::Body, Common::ListRow, state, "x", [r[0] + 100, r[1], r[2], r[3]], Align::Start);
        }
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let now = match event {
            Event::Move { y, .. } => Some((y - cx.rect[1]) as usize / 20),
            Event::Leave => None,
            Event::Wheel(dy) => {
                self.skip += usize::from(dy > 0);
                cx.redraw();
                return true;
            }
            _ => return false,
        };
        let old = std::mem::replace(&mut self.hot, now);
        if old != now {
            old.into_iter().chain(now).for_each(|i| cx.redraw_in(Rows::row(cx.rect, i)));
        }
        true
    }
    fn hoverable(&self) -> bool {
        true
    }
    fn repaints_items(&self) -> bool {
        true
    }
}

const HOT: Rgb = 0xD0E0FF;

fn rows(count: usize) -> (Screen, NodeId) {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let id = s.ui.add(root, Rows { count, ..Rows::default() });
    s.after(0);
    (s, id)
}

#[test]
fn a_state_fades_in_the_rows_that_changed() {
    let (mut s, _) = rows(6);
    s.ui.pointer_move(10, 30);
    let whole = s.after(10);
    assert_eq!(s.at(10, 30), 0xFFFFFF, "it starts from what it was");
    s.after(50);
    let half = s.at(10, 30);
    assert_eq!(half, 0xE7EFFF, "{half:06x}");
    // the next row: this one goes back from where it is while the other comes
    s.ui.pointer_move(10, 50);
    s.after(0);
    assert_eq!((s.at(10, 30), s.at(10, 50)), (half, 0xFFFFFF));
    let area = s.after(40);
    // two rows of 200 by 20, and what the theme may paint around them
    assert!(area <= 200 * (40 + 16) && area <= whole * 3, "{area}");
    assert!(s.at(10, 30) > half && s.at(10, 50) < 0xFFFFFF);
    s.after(100);
    assert_eq!(s.at(10, 50), HOT);
    s.after(100);
    assert_eq!(s.at(10, 30), 0xFFFFFF);
    s.after(500);
    assert!(s.rests());
}

#[test]
fn what_scrolls_does_not_fade() {
    let (mut s, id) = rows(6);
    s.ui.get_mut::<Rows>(id).unwrap().chosen = vec![2];
    s.after(16);
    s.after(1000);
    let chosen = |s: &Screen| (0..6).filter(|i| s.at(10, 20 * i + 4) == 0x3060C0).collect::<Vec<_>>();
    assert_eq!(chosen(&s), [2]);
    // the same thing in another place is not a change
    s.ui.wheel(300, 300, 10);
    s.ui.wheel(10, 110, 10);
    s.after(16);
    assert_eq!(chosen(&s), [1]);
    // and choosing is one
    s.ui.get_mut::<Rows>(id).unwrap().chosen = vec![4];
    s.after(1000);
    assert_eq!(chosen(&s), [1]);
    s.after(240);
    assert_eq!(chosen(&s), [3]);
    // the shape has a movement of its own, a spring, which takes longer
    assert!(!s.rests());
    s.after(500);
    assert!(s.rests());
}

#[test]
fn a_label_goes_with_its_part() {
    let (mut s, id) = rows(3);
    let label = |s: &Screen| (24..36).map(|y| s.at(102, y)).max_by_key(|c| c.abs_diff(s.at(10, 30))).unwrap();
    assert_eq!(label(&s), 0x202020);
    s.ui.get_mut::<Rows>(id).unwrap().chosen = vec![1];
    s.after(16);
    s.after(40);
    let (face, text) = (s.at(10, 30), label(&s));
    assert!(text != 0x202020 && text != 0xFFFFFF && face != 0xFFFFFF && face != 0x3060C0, "{face:06x} {text:06x}");
    s.after(500);
    assert_eq!((s.at(10, 30), label(&s)), (0x3060C0, 0xFFFFFF));
}

#[test]
fn many_parts_take_little_and_all_get_there() {
    let (mut s, id) = rows(8);
    // more than are kept, in a component taller than the window
    s.ui.get_mut::<Rows>(id).unwrap().count = 60;
    s.after(16);
    s.ui.get_mut::<Rows>(id).unwrap().chosen = (0..60).collect();
    s.after(16);
    s.after(60);
    s.after(1000);
    assert!(s.rests() && (0..8).all(|i| s.at(10, 20 * i + 4) == 0x3060C0));
    s.ui.set_enabled(id, false);
    s.after(16);
    assert!((0..8).all(|i| s.at(10, 20 * i + 4) == 0x3060C0));
    s.after(50);
    // all of a component at once, however many parts it has
    let half = s.at(10, 4);
    assert!(half != 0x3060C0 && half != 0xE8E8E8 && (0..8).all(|i| s.at(10, 20 * i + 4) == half), "{half:06x}");
    s.after(200);
    assert!(s.rests() && (0..8).all(|i| s.at(10, 20 * i + 4) == 0xE8E8E8));
}

/// The surface of a layer, of a size, with something in it that takes a press.
struct Surface(i32, i32);

impl Widget for Surface {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (self.0, self.1)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        cx.part(Part::MenuPopup, cx.rect, State::NONE);
        cx.target.fill(shape::inset(cx.rect, 8), 0x123456);
    }
    fn focusable(&self) -> bool {
        true
    }
    fn access(&self) -> Access {
        Access::new(Role::Menu, "menu")
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if matches!(event, Event::Down { .. }) {
            cx.emit(Action::Click);
        }
        matches!(event, Event::Down { .. })
    }
}

fn menu(x: i32, y: i32) -> Layer {
    Layer { anchor: Anchor::At(x, y), modal: false, light: true, takes_focus: true }
}

#[test]
fn a_layer_opens_and_closes_over_what_is_below() {
    let (mut s, _) = rows(8);
    let below = s.pixels.clone();
    let id = s.ui.open_layer(Box::new(Surface(80, 60)), menu(20, 30), None);
    s.after(16);
    assert!(s.pixels == below, "it starts from nothing");
    s.after(30);
    let coming = s.at(60, 50);
    assert!(coming != 0x123456 && s.ui.needs_paint(), "{coming:06x}");
    s.after(200);
    assert_eq!((s.at(60, 50), s.rests(), s.ui.layer_count()), (0x123456, true, 1));
    let open = s.pixels.clone();
    s.ui.close_layer(id);
    // for the program it is gone at once
    assert_eq!((s.ui.layer_count(), s.ui.rect(id), s.ui.focus()), (0, [0; 4], None));
    assert!(s.ui.get::<Surface>(id).is_none() && !s.ui.access().iter().any(|n| n.access.role == Role::Menu));
    s.after(0);
    assert!(s.pixels == open, "it goes from what it was");
    s.after(30);
    let going = s.at(60, 50);
    assert!(going != 0x123456 && going != below[(50 * SIZE.0 + 60) as usize]);
    // a press goes through to what is below
    s.ui.pointer_down(60, 50, 1, Button::Main, Mods::default());
    assert!(s.ui.poll().is_none());
    s.ui.pointer_leave();
    s.after(200);
    s.after(300);
    assert!(s.pixels == below && s.rests());
}

#[test]
fn a_layer_that_closes_while_it_opens_goes_from_where_it_is() {
    let (mut s, _) = rows(8);
    let id = s.ui.open_layer(Box::new(Surface(80, 60)), Layer { anchor: Anchor::Centre, modal: true, light: false, takes_focus: true }, None);
    s.after(16);
    s.after(60);
    let before = (s.at(100, 80), s.at(2, 4));
    s.ui.close_layer(id);
    s.after(0);
    assert_eq!((s.at(100, 80), s.at(2, 4)), before);
    s.after(500);
    assert_eq!((s.at(2, 4), s.rests()), (0xFFFFFF, true));
}

#[test]
fn a_dialog_rises_and_its_scrim_comes_with_it() {
    let (mut s, _) = rows(8);
    let how = Layer { anchor: Anchor::Centre, modal: true, light: false, takes_focus: true };
    s.ui.open_layer(Box::new(Surface(80, 60)), how, None);
    s.after(16);
    assert_eq!(s.at(2, 4), 0xFFFFFF);
    let mut last = (0xFFFFFF, i32::MIN);
    for _ in 0..6 {
        s.after(30);
        let top = (0..160).find(|y| s.at(100, *y).abs_diff(s.at(2, *y)) > 0x100000).unwrap_or(0);
        assert!(s.at(2, 4) < last.0 && top >= last.1, "{:06x} {top} after {last:?}", s.at(2, 4));
        last = (s.at(2, 4), top);
    }
    s.after(500);
    // where a dialog that did not move is
    let mut plain = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column());
    let root = plain.root();
    plain.add(root, Rows { count: 8, ..Rows::default() });
    plain.open_layer(Box::new(Surface(80, 60)), how, None);
    plain.pointer_leave();
    assert!(shot(SIZE.0, SIZE.1, 0xFFFFFF, |t| plain.paint(t)).pixels == s.pixels);
}

/// A popup on a surface of its own: the host shows its opacity and its place.
#[test]
fn a_popup_tells_its_host_how_it_comes() {
    let (mut s, _) = rows(3);
    s.ui.set_layer_room(Some([-100, -100, 400, 400]));
    let id = s.ui.open_layer(Box::new(Surface(80, 60)), menu(20, 140), None);
    s.clock += 16;
    s.ui.tick(s.clock);
    s.ui.take_damage();
    let popup = s.ui.popups()[0];
    assert_eq!((popup.root, popup.opacity, popup.leaving, popup.light), (Some(id), 0, false, true));
    s.clock += 1000;
    s.ui.tick(s.clock);
    s.ui.take_damage();
    let popup = s.ui.popups()[0];
    assert_eq!((popup.opacity, popup.offset, popup.leaving), (255, (0, 0), false));
    assert!(s.rests());
    // one that was never painted would be gone at once
    shot(300, 300, 0, |t| s.ui.paint_popup(Some(id), &mut Offset { target: t, x: popup.rect[0], y: popup.rect[1] }));
    s.ui.close_layer(id);
    s.ui.take_damage();
    let first = s.ui.popups()[0];
    // the same name, so that the host keeps its surface, and no input
    assert_eq!((first.root, first.opacity, first.leaving, first.light, first.takes_focus), (Some(id), 255, true, false, false));
    s.clock += 40;
    s.ui.tick(s.clock);
    // nothing in it is painted again
    assert!(s.ui.needs_paint() && s.ui.take_damage().is_empty());
    let popup = s.ui.popups()[0];
    assert!((1..255).contains(&popup.opacity), "{popup:?}");
    // it is painted whole: the opacity is of the host
    let image = shot(300, 300, 0xFFFFFF, |t| s.ui.paint_popup(Some(id), &mut Offset { target: t, x: popup.rect[0], y: popup.rect[1] }));
    assert_eq!(image.at(40, 30), 0x123456);
    s.clock += 1000;
    s.ui.tick(s.clock);
    s.ui.take_damage();
    assert!(s.ui.popups().is_empty() && s.rests());
}

/// A head of 20 and a body that unfolds below it.
struct Fold(bool);

impl Widget for Fold {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let share = cx.share(0, Animation::Expand, Part::Common(Common::ExpanderBody), self.0);
        let body = cx.children().first().map_or(0, |c| cx.child(*c, max).1);
        (max.0, 20 + part_of(body, share))
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let share = cx.share(0, Animation::Expand, Part::Common(Common::ExpanderBody), self.0);
        let Some(child) = cx.children().first().copied() else { return };
        let body = cx.child(child, (r[2] - r[0], UNBOUNDED)).1;
        // it comes from under the head
        let r = [r[0], r[3] - body, r[2], r[3]];
        match (self.0, share) {
            (true, _) => cx.place(child, r),
            (false, 0) => {}
            _ => cx.place_leaving(child, r),
        }
    }
    fn paint_over(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        cx.common(Common::ExpanderHeader, [r[0], r[1], r[2], r[1] + 20], State::NONE.when(self.0, State::OPEN));
    }
    fn clips(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if matches!(event, Event::Item(_)) {
            self.0 = !self.0;
            cx.relayout();
        }
        false
    }
}

/// Counts how often it is measured.
struct Counted(std::rc::Rc<std::cell::Cell<u32>>);

impl Widget for Counted {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        self.0.set(self.0.get() + 1);
        (30, 30)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        cx.target.fill(cx.rect, 0x00AA00);
    }
}

#[test]
fn a_height_moves_and_the_rest_of_the_layout_is_kept() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let count = std::rc::Rc::new(std::cell::Cell::new(0));
    let before = s.ui.add(root, Flex::column());
    s.ui.add(before, Counted(count.clone()));
    let fold = s.ui.add(root, Fold(false));
    let body = s.ui.add(fold, Surface(60, 60));
    // what comes after it in the column has more or less room at each frame, and is asked again
    let after = s.ui.add(root, Counted(Default::default()));
    s.after(0);
    assert_eq!((s.ui.rect(after)[1], s.ui.rect(body)), (50, [0; 4]));
    count.set(0);
    s.ui.send(fold, Event::Item(0));
    s.after(16);
    assert_eq!(s.ui.rect(after)[1], 50);
    let mut last = 50;
    let mut frames = 0;
    while !s.rests() {
        s.after(16);
        let now = s.ui.rect(after)[1];
        // what is asked is what is on the screen, and so is what is pressed
        assert!(now >= last && s.at(5, now) == 0x00AA00 && s.at(100, now - 1) != 0x00AA00, "{now} after {last}");
        frames += i32::from(now != last);
        last = now;
    }
    assert_eq!((last, count.get()), (110, 0), "the others were measured");
    // of the 19 there were, some at the end move less than a pixel
    assert!((8..20).contains(&frames), "{frames}");
    // open: a press on the body is for it
    click(&mut s.ui, body);
    assert!(s.ui.poll().is_some() && s.ui.focus() == Some(body));
    s.after(16);
    s.ui.send(fold, Event::Item(0));
    s.after(16);
    s.after(60);
    // it is seen going, and is not there for anybody
    let r = s.ui.rect(body);
    assert!(s.ui.rect(after)[1] > 60 && !shape::is_empty(r) && s.at(100, r[3] - 12) == 0x123456);
    assert_eq!(s.ui.focus(), None);
    assert!(!s.ui.access().iter().any(|n| n.id == body) && !s.ui.tab_order().contains(&body));
    s.ui.pointer_down(100, r[3] - 12, 1, Button::Main, Mods::default());
    assert!(s.ui.poll().is_none());
    s.ui.pointer_leave();
    s.after(1000);
    assert_eq!((s.ui.rect(after)[1], s.ui.rect(body), s.rests()), (50, [0; 4], true));
}

#[test]
fn a_movement_that_waits_lets_the_host_sleep() {
    // the theme shows a scroll 40 ms late
    struct Late(i32);
    impl Widget for Late {
        fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
            (200, 20)
        }
        fn paint(&self, cx: &mut Paint<'_>) {
            let x = cx.value(3, Animation::Scroll, Part::SizeGrip, self.0, cx.rect);
            cx.target.fill([x, 0, x + 10, 10], 0xFF0000);
        }
    }
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let id = s.ui.add(root, Late(0));
    s.after(0);
    s.ui.get_mut::<Late>(id).unwrap().0 = 100;
    s.after(16);
    assert_eq!((s.ui.needs_paint(), s.ui.next_wake()), (false, Some(s.clock + 40)));
    s.after(39);
    assert!(!s.ui.needs_paint());
    s.after(1);
    assert!(s.ui.needs_paint() && s.ui.next_wake().is_none());
    s.after(60);
    assert_eq!(thumb(&s), 50);
    s.after(60);
    assert_eq!((thumb(&s), s.rests()), (100, true));
}

#[test]
fn a_window_that_is_not_seen_has_nothing_on_its_way() {
    let (mut s, id) = slides();
    s.after(0);
    let layer = s.ui.open_layer(Box::new(Surface(80, 60)), menu(20, 60), None);
    s.after(300);
    s.ui.send(id, Event::Item(0));
    s.ui.close_layer(layer);
    s.after(16);
    assert!(!s.rests());
    s.ui.settle();
    s.after(0);
    assert_eq!((thumb(&s), s.rests(), s.at(60, 80)), (100, true, 0xFFFFFF));
}

#[test]
fn a_tooltip_comes_and_goes() {
    struct Told;
    impl Widget for Told {
        fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
            (30, 30)
        }
        fn tip(&self) -> Option<&str> {
            Some("a tip")
        }
    }
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    s.ui.add(root, Told);
    s.after(0);
    let below = s.pixels.clone();
    s.ui.pointer_move(10, 10);
    s.after(600);
    s.after(16);
    assert!(s.pixels == below, "it waits a little more");
    s.after(60);
    let coming = s.pixels.clone();
    s.after(500);
    assert!(coming != below && coming != s.pixels && s.rests());
    let there = s.pixels.clone();
    s.ui.pointer_leave();
    s.after(0);
    assert!(s.pixels == there);
    s.after(30);
    assert!(s.pixels != there && s.pixels != below);
    s.after(100);
    assert!(s.pixels == below && s.rests());
    // the keyboard has nothing to do with it
    press(&mut s.ui, Key::Tab);
}

/// Frames that do not come change neither the speed nor the end.
#[test]
fn frames_that_are_lost_change_nothing() {
    let place = |steps: &[u32]| {
        let (mut s, id) = slides();
        s.after(0);
        s.ui.send(id, Event::Item(0));
        s.after(10);
        steps.iter().for_each(|ms| _ = s.after(*ms));
        (thumb(&s), s.rests())
    };
    assert_eq!(place(&[90]), place(&[4; 20].iter().copied().chain([10]).collect::<Vec<_>>()));
    assert_eq!(place(&[50, 40]), place(&[90]));
    assert_eq!(place(&[1000]), place(&[7; 60]));
}

/// A layout that moves a component under a pointer that stands still leaves another of its items there.
#[test]
fn the_item_under_a_still_pointer_is_the_one_that_is_hot() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let above = s.ui.add(root, Flex::column().height(20));
    let id = s.ui.add(root, Rows { count: 6, ..Rows::default() });
    s.after(0);
    s.ui.pointer_move(10, 70);
    assert_eq!(s.ui.get::<Rows>(id).unwrap().hot, Some(2));
    *s.ui.get_mut::<Flex>(above).unwrap() = Flex::column().height(40);
    s.after(16);
    assert_eq!(s.ui.get::<Rows>(id).unwrap().hot, Some(1));
    // it comes from elsewhere
    s.ui.set_visible(id, false);
    s.after(16);
    assert_eq!(s.ui.get::<Rows>(id).unwrap().hot, None);
    s.ui.set_visible(id, true);
    s.after(16);
    assert_eq!(s.ui.get::<Rows>(id).unwrap().hot, Some(1));
    s.ui.pointer_leave();
    *s.ui.get_mut::<Flex>(above).unwrap() = Flex::column().height(20);
    s.after(16);
    assert_eq!(s.ui.get::<Rows>(id).unwrap().hot, None);
    // in a menu the keyboard has the highlight too: only a pointer that moves takes it
    s.ui.pointer_move(30, 50);
    let menu = s.ui.open_layer(Box::new(Rows { count: 3, ..Rows::default() }), menu(0, 40), None);
    s.after(300);
    assert_eq!(s.ui.get::<Rows>(menu).unwrap().hot, None);
    s.ui.pointer_move(30, 51);
    assert_eq!(s.ui.get::<Rows>(menu).unwrap().hot, Some(0));
}

/// What a host that sizes its window by the tree asks is what there will be, not what there is on the way.
#[test]
fn a_size_for_the_host_is_the_one_at_the_end() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let fold = s.ui.add(root, Fold(false));
    s.ui.add(fold, Surface(60, 60));
    s.after(0);
    let asks = |s: &mut Screen| (s.ui.measure(root, (200, UNBOUNDED)).1, s.ui.measure(fold, (200, UNBOUNDED)).1);
    assert_eq!(asks(&mut s), (20, 20));
    for (end, start) in [(80, 20), (20, 80)] {
        s.ui.send(fold, Event::Item(0));
        assert_eq!(asks(&mut s), (end, end), "before a frame");
        s.after(16);
        let height = |s: &Screen| s.ui.rect(fold)[3] - s.ui.rect(fold)[1];
        assert_eq!(height(&s), start, "to ask does not end it");
        s.after(100);
        let now = height(&s);
        assert!(20 < now && now < 80, "{now}");
        assert_eq!(asks(&mut s), (end, end), "on the way");
        s.after(0);
        assert_eq!(height(&s), now);
        s.after(1000);
        assert_eq!((height(&s), asks(&mut s)), (end, (end, end)));
        s.after(16);
        assert!(s.rests());
    }
}

/// A menu that fits neither below nor above what it opens from covers some of it, and grows from the side that is near.
#[test]
fn a_layer_that_covers_its_anchor_grows_from_the_near_side() {
    // where the first and the last row of it are, in a frame on the way
    let grows = |anchor: Anchor| {
        let mut s = Screen::new(Flex::column());
        s.after(0);
        let id = s.ui.open_layer(Box::new(Surface(80, 130)), Layer { anchor, ..menu(0, 0) }, None);
        s.after(16);
        s.after(20);
        let r = s.ui.rect(id);
        let rows: Vec<i32> = (0..SIZE.1).filter(|y| s.at(r[0] + 40, *y) != 0xFFFFFF).collect();
        // the theme paints up to 6 around it
        (r[1], rows[0] <= r[1], *rows.last().unwrap() + 1 >= r[3])
    };
    let below = |top, bottom| Anchor::Below { r: [0, top, 60, bottom], match_width: false };
    assert_eq!(grows(below(0, 20)), (20, true, false), "it fits below");
    assert_eq!(grows(below(140, 160)), (10, false, true), "it fits above");
    assert_eq!(grows(below(20, 40)), (30, true, false), "it covers a field at the top");
    assert_eq!(grows(below(120, 140)), (30, false, true), "and one at the foot");
    assert_eq!(grows(Anchor::At(0, 40)), (30, true, false));
    assert_eq!(grows(Anchor::At(0, 150)), (30, false, true));
}

/// Two rows; the second may be chosen.
struct Pair {
    on: bool,
}

impl Widget for Pair {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, 80)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        for (top, on) in [(0, false), (50, self.on)] {
            let (row, state) = ([r[0], r[1] + top, r[2], r[1] + top + 20], State::NONE.when(on, State::HOT));
            cx.common(Common::ListRow, row, state);
            cx.label_text(TextRole::Body, Common::ListRow, state, "x", row, Align::Start);
        }
    }
}

/// A part that is out of what is painted is not drawn, but what it is told of its state counts from then on.
#[test]
fn a_part_out_of_the_clip_keeps_its_state() {
    let run = |parts: [Rect; 2]| {
        let mut s = Screen::new(Flex::column());
        let id = s.ui.add(s.ui.root(), Pair { on: false });
        s.after(0);
        s.ui.get_mut::<Pair>(id).unwrap().on = true;
        s.ui.take_damage();
        let whole = |s: &mut Screen, clip: Rect| {
            let mut t = Pixels::new(&mut s.pixels, SIZE.0, SIZE.1);
            t.set_clip(clip);
            t.fill(clip, 0xFFFFFF);
            s.ui.paint(&mut t);
        };
        // the frame where it changes, in two parts: the first row alone, and then the rest or less
        for clip in parts {
            whole(&mut s, clip);
        }
        s.ui.tick(s.clock + 50);
        whole(&mut s, [0, 0, SIZE.0, SIZE.1]);
        s.at(100, 60)
    };
    let all = [0, 0, SIZE.0, SIZE.1];
    let half = run([all, all]);
    assert!(half != 0xFFFFFF && half != HOT, "{half:06x}");
    assert_eq!(run([[0, 0, SIZE.0, 20], [0, 0, SIZE.0, 30]]), half);
}

/// A label with no part under it.
struct Alone;

impl Widget for Alone {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, 20)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        cx.target.fill(cx.rect, 0xFFFFFF);
        cx.label_text(TextRole::Body, Common::ListRow, State::NONE, "x", cx.rect, Align::Start);
    }
}

/// The label of a part goes with the part of its own component, and not with that of the one painted before it.
#[test]
fn a_label_without_a_part_does_not_go_with_that_of_another() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let id = s.ui.add(root, Rows { count: 1, chosen: vec![0], ..Rows::default() });
    s.ui.add(root, Alone);
    s.after(0);
    let label = |s: &mut Screen| shot(SIZE.0, SIZE.1, 0xFFFFFF, |t| s.ui.paint(t)).pixels[(20 * SIZE.0) as usize..].iter().copied().min();
    let rest = label(&mut s);
    s.ui.get_mut::<Rows>(id).unwrap().chosen.clear();
    s.after(0);
    s.after(50);
    assert!(!s.rests());
    assert_eq!(label(&mut s), rest);
}
