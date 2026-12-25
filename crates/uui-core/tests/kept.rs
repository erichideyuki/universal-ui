// SPDX-License-Identifier: MPL-2.0

//! What is measured and placed again after a change, and what is not. That the
//! result is that of a full layout is told by `uui-docs/tests/kept_layout.rs`.

use std::cell::Cell;
use std::rc::Rc;

use uui_core::*;
use uui_testkit::Plain;

/// How often a component was asked.
#[derive(Clone, Default)]
struct Asked(Rc<(Cell<u32>, Cell<u32>, Cell<u32>)>);

impl Asked {
    /// Measured, arranged and painted since the last time.
    fn take(&self) -> (u32, u32, u32) {
        (self.0.0.take(), self.0.1.take(), self.0.2.take())
    }
}

struct Probe {
    size: Extent,
    asked: Asked,
}

impl Widget for Probe {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        self.asked.0.0.set(self.asked.0.0.get() + 1);
        self.size
    }
    fn arrange(&self, _: &mut Arrange<'_>, _: Rect) {
        self.asked.0.1.set(self.asked.0.1.get() + 1);
    }
    fn paint(&self, _: &mut Paint<'_>) {
        self.asked.0.2.set(self.asked.0.2.get() + 1);
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { .. } => {
                self.size.1 += 10;
                cx.relayout();
            }
            Event::Tick => cx.redraw(),
            Event::Key(..) => cx.wake_at(cx.env.clock + 100),
            _ => return false,
        }
        true
    }
    fn focusable(&self) -> bool {
        true
    }
}

const NOTHING: (u32, u32, u32) = (0, 0, 0);

fn paint(ui: &mut Ui) -> Vec<Rect> {
    let changed = ui.take_damage();
    uui_testkit::shot(200, 100, 0, |t| {
        for r in &changed {
            t.set_clip(*r);
            ui.paint(t);
        }
    });
    changed
}

/// Two boxes in a column that scrolls, the second one out of the view.
fn two() -> (Ui, [NodeId; 4], [Asked; 2]) {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 100), Scroll::new());
    let page = ui.add(ui.root(), Flex::column());
    let asked = [Asked::default(), Asked::default()];
    let a = ui.add(page, Probe { size: (50, 150), asked: asked[0].clone() });
    let b = ui.add(page, Probe { size: (50, 150), asked: asked[1].clone() });
    paint(&mut ui);
    asked.iter().for_each(|a| _ = a.take());
    let ids = [ui.root(), page, a, b];
    (ui, ids, asked)
}

#[test]
fn only_what_changed_is_measured() {
    let (mut ui, [_, page, a, b], [first, second]) = two();
    ui.get_mut::<Probe>(a);
    paint(&mut ui);
    assert!(first.take().0 > 0);
    assert_eq!(second.take(), NOTHING);
    // larger, so the other one moves
    ui.get_mut::<Probe>(a).unwrap().size.1 = 170;
    paint(&mut ui);
    assert_eq!(ui.rect(b)[1], 170);
    assert_eq!((second.take().1, second.take().2), (0, 0));
    // in an event
    first.take();
    ui.pointer_down(5, 5, 1, Button::Main, Mods::default());
    ui.pointer_up(5, 5);
    ui.layout();
    assert_eq!((ui.rect(a)[3], ui.rect(b)[1]), (180, 180));
    ui.set_visible(a, false);
    ui.layout();
    assert_eq!((ui.rect(a), ui.rect(b)[1]), ([0; 4], 0));
    ui.set_visible(a, true);
    ui.set_grow(b, 1);
    ui.add(page, Spacer(7));
    ui.layout();
    assert_eq!((ui.rect(a)[3], ui.rect(b)[1]), (180, 180));
    ui.remove(a);
    ui.layout();
    assert_eq!(ui.rect(b)[1], 0);
    // a change of everything
    second.take();
    ui.set_scale(Scale::ratio(3, 2));
    ui.layout();
    assert!(second.take().0 > 0);
}

#[test]
fn scrolling_only_moves() {
    let (mut ui, [_, page, a, b], [first, second]) = two();
    ui.wheel(5, 5, 20);
    ui.layout();
    assert_eq!((ui.rect(page)[1], ui.rect(a)[1], ui.rect(b)[1]), (-20, -20, 130));
    assert_eq!((first.take(), second.take()), (NOTHING, NOTHING));
    paint(&mut ui);
    assert_eq!((first.take(), second.take()), ((0, 0, 1), NOTHING));
    // what comes into the view is painted and answers to the pointer
    ui.wheel(5, 5, 100);
    paint(&mut ui);
    assert_eq!(second.take(), (0, 0, 1));
    ui.pointer_down(5, 90, 1, Button::Main, Mods::default());
    ui.pointer_up(5, 90);
    assert_eq!(ui.focus(), Some(b));
}

#[test]
fn nothing_is_damaged_out_of_the_view() {
    let (mut ui, [.., b], [_, second]) = two();
    ui.get_mut::<Probe>(b);
    assert_eq!(paint(&mut ui), Vec::<Rect>::new());
    assert_eq!(second.take().2, 0);
}

#[test]
fn a_host_that_measures_does_not_disturb() {
    let (mut ui, [root, _, a, b], _) = two();
    let before = [ui.rect(a), ui.rect(b)];
    assert_eq!(ui.measure(root, (90, UNBOUNDED)).1, 300);
    assert_eq!(ui.measure(root, (90, 40)).1, 40);
    ui.layout();
    assert_eq!([ui.rect(a), ui.rect(b)], before);
}

#[test]
fn a_wake_comes_once() {
    let (mut ui, [_, _, a, b], _) = two();
    ui.tick(1000);
    assert_eq!(ui.next_wake(), None);
    ui.focus_on(Some(a));
    ui.key(Key::Home, Mods::default());
    ui.tick(1050);
    ui.key(Key::Home, Mods::default());
    ui.focus_on(Some(b));
    ui.key(Key::Home, Mods::default());
    assert_eq!(ui.next_wake(), Some(1150));
    paint(&mut ui);
    ui.remove(b);
    paint(&mut ui);
    ui.tick(1149);
    assert!(!ui.needs_paint());
    ui.tick(1150);
    assert!(ui.needs_paint());
    assert_eq!(ui.next_wake(), None);
    paint(&mut ui);
    ui.tick(2000);
    assert!(!ui.needs_paint());
}

/// A bar that tells what of it changed. When it is `busy` it moves all the time.
struct Bar {
    size: Extent,
    /// What it answers when it may be only 10 wide.
    tight: i32,
    value: i32,
    busy: bool,
    drawn: Cell<i32>,
}

impl Bar {
    fn new(size: Extent) -> Bar {
        Bar { size, tight: size.1, value: 10, busy: false, drawn: Cell::new(0) }
    }
}

impl Widget for Bar {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        if max.0 == 10 { (10, self.tight) } else { self.size }
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        self.drawn.set(self.value);
        cx.target.fill(cx.rect, 0x808080);
        cx.target.fill([cx.rect[0], cx.rect[1], cx.rect[0] + self.value, cx.rect[3]], 0xFF);
    }
    fn painted(&self) -> Option<i32> {
        Some(self.drawn.get())
    }
    fn changed(&self, _: &Env, r: Rect, painted: i32) -> Option<Rect> {
        (!self.busy).then(|| [r[0] + painted.min(self.value), r[1], r[0] + painted.max(self.value), r[3]])
    }
    fn animates(&self) -> bool {
        self.busy
    }
}

/// Holds one component, and counts how often it is laid out.
struct Holder(Asked);

impl Widget for Holder {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.0.0.0.set(self.0.0.0.get() + 1);
        cx.kids().next().map_or((0, 0), |child| cx.child(child, max))
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.0.0.1.set(self.0.0.1.get() + 1);
        cx.kids().next().into_iter().for_each(|child| cx.place(child, r));
    }
}

fn laid_out(asked: &Asked) -> (u32, u32) {
    let (measured, arranged, _) = asked.take();
    (measured, arranged)
}

/// A bar in a holder over a box, in a column.
fn bar() -> (Ui, [NodeId; 2], Asked) {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 100), Flex::column());
    let asked = Asked::default();
    let holder = ui.add(ui.root(), Holder(asked.clone()));
    let bar = ui.add(holder, Bar::new((60, 10)));
    let below = ui.add(ui.root(), Spacer(20));
    paint(&mut ui);
    asked.take();
    (ui, [bar, below], asked)
}

#[test]
fn a_change_that_asks_for_the_same_size_lays_nothing_out() {
    let (mut ui, [bar, below], asked) = bar();
    assert!(!ui.needs_paint());
    ui.get_mut::<Bar>(bar).unwrap().value = 25;
    // before anybody lays it out
    assert!(ui.needs_paint());
    assert_eq!(paint(&mut ui), [[10, 0, 25, 10]]);
    assert_eq!(laid_out(&asked), (0, 0));
    assert!(!ui.needs_paint());
    // twice before a paint, and back
    ui.get_mut::<Bar>(bar).unwrap().value = 40;
    ui.get_mut::<Bar>(bar).unwrap().value = 20;
    assert_eq!(paint(&mut ui), [[20, 0, 25, 10]]);
    assert_eq!(laid_out(&asked), (0, 0));
    // another size moves what is below
    ui.get_mut::<Bar>(bar).unwrap().size.1 = 30;
    paint(&mut ui);
    assert!(laid_out(&asked).0 > 0);
    assert_eq!((ui.rect(bar)[3], ui.rect(below)[1]), (30, 30));
    // gone before it was looked at
    ui.get_mut::<Bar>(bar);
    ui.remove(bar);
    paint(&mut ui);
    assert_eq!(ui.rect(below)[1], 0);
}

#[test]
fn a_size_for_the_host_has_the_last_change() {
    let (mut ui, [bar, _], _) = bar();
    let root = ui.root();
    // the sizes of these limits are kept
    let ask = |ui: &mut Ui| [ui.measure(root, (200, UNBOUNDED)).1, ui.measure(root, (200, 100)).1, ui.measure(bar, (200, UNBOUNDED)).1];
    assert_eq!(ask(&mut ui), [30, 30, 10]);
    ui.get_mut::<Bar>(bar).unwrap().size.1 = 30;
    assert_eq!(ask(&mut ui), [50, 50, 30]);
}

#[test]
fn a_change_without_a_layout_may_start_to_move() {
    let (mut ui, [bar, _], asked) = bar();
    ui.tick(1000);
    ui.get_mut::<Bar>(bar).unwrap().busy = true;
    paint(&mut ui);
    assert_eq!(laid_out(&asked), (0, 0));
    assert!(ui.needs_paint());
    ui.get_mut::<Bar>(bar).unwrap().busy = false;
    paint(&mut ui);
    assert!(!ui.needs_paint());
}

/// As high as its child is in each of these widths: more than the sizes that are kept.
struct Tries(Vec<i32>);

impl Widget for Tries {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let child = cx.children()[0];
        (60, self.0.iter().map(|w| cx.child(child, (*w, UNBOUNDED)).1).sum())
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let child = cx.children()[0];
        cx.place(child, [r[0], r[1], r[0] + 60, r[1] + 10]);
    }
}

#[test]
fn a_size_that_is_not_kept_any_more_counts() {
    for widths in (1..12).map(|n| (1..=n).map(|w| 10 * w).collect::<Vec<_>>()) {
        let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 200), Flex::column());
        let all = 10 * widths.len() as i32;
        let tries = ui.add(ui.root(), Tries(widths));
        let bar = ui.add(tries, Bar::new((60, 10)));
        let below = ui.add(ui.root(), Spacer(5));
        paint(&mut ui);
        assert_eq!(ui.rect(below)[1], all);
        ui.get_mut::<Bar>(bar).unwrap().tight = 17;
        paint(&mut ui);
        assert_eq!(ui.rect(below)[1], all + 7);
    }
}

/// It tells what changed of it, and has a child whose place depends on it.
struct Shelf {
    left: i32,
}

impl Widget for Shelf {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (100, 20)
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for child in cx.children() {
            cx.place(child, [r[0] + self.left, r[1], r[0] + self.left + 10, r[3]]);
        }
    }
    fn paint(&self, _: &mut Paint<'_>) {}
    fn painted(&self) -> Option<i32> {
        Some(0)
    }
}

#[test]
fn a_component_with_children_is_laid_out_again() {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 100), Flex::column());
    let shelf = ui.add(ui.root(), Shelf { left: 0 });
    let child = ui.add(shelf, Spacer(1));
    paint(&mut ui);
    ui.get_mut::<Shelf>(shelf).unwrap().left = 30;
    ui.layout();
    assert_eq!(ui.rect(child)[0], 30);
}
