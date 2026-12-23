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
