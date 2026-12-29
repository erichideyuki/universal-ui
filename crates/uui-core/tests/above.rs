// SPDX-License-Identifier: MPL-2.0

//! What a component that holds others needs: one raised over the rest, the focus sent into it, what it told read
//! before it goes out, a tip for each item, and fonts that are not of the theme.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::*;
use uui_testkit::{BlockText, Call, Calls, Plain, assert_partial_repaint, click, press, shot_ui, ui};
use uui_text::{FontId, FontMetrics, FontSpec, Text, TextEngine};

fn plain(root: impl Widget) -> Ui {
    ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 100), root)
}

/// All its children in one place, over each other.
struct Stack;

impl Widget for Stack {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for child in cx.children() {
            cx.place(child, [r[0], r[1], r[0] + 60, r[1] + 30]);
        }
    }
    fn paints(&self) -> bool {
        false
    }
}

/// A square of one colour that is pressed.
struct Square(Rgb);

impl Widget for Square {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 30)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        cx.target.fill(cx.rect, self.0);
    }
    fn focusable(&self) -> bool {
        true
    }
    fn access(&self) -> Access {
        Access::new(Role::Button, &format!("{:06x}", self.0))
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { .. } => true,
            Event::Up { inside: true, .. } => {
                cx.emit(Action::Click);
                true
            }
            _ => false,
        }
    }
}

fn sources(ui: &mut Ui) -> Vec<NodeId> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.source).collect()
}

fn names(ui: &mut Ui) -> Vec<String> {
    ui.access().into_iter().map(|n| n.access.name).collect()
}

#[test]
fn a_raised_node_is_painted_and_hit_over_the_others() {
    let mut ui = plain(Stack);
    let first = ui.add(ui.root(), Square(0xFF0000));
    let second = ui.add(ui.root(), Square(0x0000FF));
    assert_eq!(shot_ui(&mut ui, (200, 100)).at(5, 5), 0x0000FF);
    click(&mut ui, first);
    assert_eq!(sources(&mut ui), [second]);
    let _ = ui.take_damage();
    ui.raise(first);
    let damage = ui.take_damage();
    assert!(damage.iter().any(|d| shape::contains(*d, 5, 5)), "{damage:?}");
    assert_eq!(ui.children(ui.root()), [second, first]);
    assert_eq!(shot_ui(&mut ui, (200, 100)).at(5, 5), 0xFF0000);
    click(&mut ui, first);
    assert_eq!(sources(&mut ui), [first]);
    assert_eq!(names(&mut ui), ["0000ff", "ff0000"]);
    assert_partial_repaint(&mut ui, (200, 100));
    // the last one already: nothing to paint
    let _ = ui.take_damage();
    ui.raise(first);
    assert!(ui.take_damage().is_empty());
}

/// Holds a square without being in the tree with it, and tells its own command for what the square told.
struct Wrapper {
    inner: Square,
    target: Option<NodeId>,
}

impl Widget for Wrapper {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for (i, child) in cx.children().into_iter().enumerate() {
            cx.place(child, [r[0], r[1] + 30 * i as i32, r[2], r[1] + 30 * (i as i32 + 1)]);
        }
    }
    fn focusable(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if let Event::Key(Key::Enter, _) = event {
            if let Some(target) = self.target {
                cx.raise(cx.children[0]);
                cx.focus_in(target);
            }
            return true;
        }
        let used = self.inner.event(cx, event);
        if cx.taken().contains(&Action::Click) {
            cx.emit(Action::Command(7));
        }
        used
    }
}

#[test]
fn what_was_told_is_taken_and_does_not_go_out() {
    let mut ui = plain(Wrapper { inner: Square(0), target: None });
    let root = ui.root();
    click(&mut ui, root);
    let actions: Vec<Action> = std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect();
    assert_eq!(actions, [Action::Command(7)]);
}

#[test]
fn the_focus_goes_to_the_first_that_takes_it_under_a_node() {
    let mut ui = plain(Wrapper { inner: Square(0), target: None });
    let root = ui.root();
    let column = ui.add(root, Flex::column());
    let label = ui.add(column, Flex::row());
    let square = ui.add(column, Square(1));
    let other = ui.add(root, Square(2));
    assert!(!ui.focus_in(label));
    assert_eq!(ui.focus(), None);
    assert!(ui.focus_in(column));
    assert_eq!(ui.focus(), Some(square));
    assert!(ui.focus_in(other));
    assert_eq!(ui.focus(), Some(other));
    // disabled, and what is in it
    ui.set_enabled(column, false);
    assert!(!ui.focus_in(square));
    ui.set_enabled(column, true);
    // from an event, with a node raised before it
    ui.get_mut::<Wrapper>(root).unwrap().target = Some(column);
    ui.focus_on(Some(root));
    press(&mut ui, Key::Enter);
    assert_eq!(ui.focus(), Some(square));
    assert_eq!(ui.children(root), [other, column]);
}

/// Two items side by side, each with a tip, and a tip of its own below them.
struct Items;

impl Widget for Items {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn tip(&self) -> Option<&str> {
        Some("whole")
    }
    fn tip_at(&self, _: &Env, r: Rect, x: i32, y: i32) -> Option<(usize, String)> {
        let i = usize::from(x >= r[0] + 50);
        (y < r[1] + 30 && x < r[0] + 100).then(|| (i, ["left", "right"][i].into()))
    }
}

#[test]
fn each_item_has_its_tip_and_waits_for_it() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let log = Rc::new(RefCell::new(Vec::new()));
        let engine = Calls { engine: BlockText::default(), log: log.clone() };
        let mut ui = Ui::new(Env::new(Box::new(Plain::default()), Box::new(Plain::default()), Box::new(engine)), Items);
        ui.resize(200, 100);
        ui.set_direction(direction);
        let at = |x: i32| if direction == Direction::Rtl { 199 - x } else { x };
        let shown = |ui: &mut Ui| {
            log.borrow_mut().clear();
            let _ = shot_ui(ui, (200, 100));
            log.borrow().iter().find_map(|c| match c {
                Call::Draw(_, text, _) => Some(text.clone()),
                Call::Advances(_) => None,
            })
        };
        ui.tick(0);
        ui.pointer_move(at(10), 10);
        ui.tick(700);
        assert_eq!(shown(&mut ui).as_deref(), Some("left"));
        ui.pointer_move(at(20), 10);
        assert_eq!(shown(&mut ui).as_deref(), Some("left"), "the same item");
        // the next item: the tip goes, and the wait starts again
        ui.pointer_move(at(60), 10);
        assert_eq!(shown(&mut ui), None);
        ui.tick(1200);
        assert_eq!(shown(&mut ui), None);
        ui.tick(1400);
        assert_eq!(shown(&mut ui).as_deref(), Some("right"));
        // past the items the tip of the component counts
        ui.pointer_move(at(60), 60);
        ui.tick(2100);
        assert_eq!(shown(&mut ui).as_deref(), Some("whole"));
    }
}

/// A font as it was asked for: faces, size, weight and italic.
type Spec = (String, i32, u16, bool);

/// An engine that notes the fonts it was asked for and those it was told to close.
#[derive(Default)]
struct Fonts {
    engine: BlockText,
    opened: Rc<RefCell<Vec<Spec>>>,
    closed: Rc<RefCell<usize>>,
}

impl TextEngine for Fonts {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        let Text::Utf8(face) = spec.face else { panic!("UTF-8") };
        self.opened.borrow_mut().push((face.into(), -spec.height64 / 64, spec.weight, spec.italic));
        self.engine.open(spec)
    }
    fn close(&mut self, font: FontId) {
        *self.closed.borrow_mut() += 1;
        self.engine.close(font);
    }
    fn metrics(&self, font: FontId) -> FontMetrics {
        self.engine.metrics(font)
    }
    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]) {
        self.engine.advances(font, text, out);
    }
    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, dx: Option<&[i32]>, color: Rgb) {
        self.engine.draw(t, font, x, baseline, text, dx, color);
    }
}

#[test]
fn faces_of_the_app_are_opened_once_and_the_one_used_longest_ago_goes() {
    let engine = Fonts::default();
    let (opened, closed) = (engine.opened.clone(), engine.closed.clone());
    let mut env = Env::new(Box::new(Plain::default()), Box::new(Plain::default()), Box::new(engine));
    let face = |size| Face { faces: "Georgia,serif", size, weight: 400, italic: false };
    // half of the size for each letter
    assert_eq!(env.face_width(&face(20), "abc"), 30);
    assert_eq!(env.face_width(&Face { italic: true, ..face(20) }, "abc"), 30);
    assert_eq!(env.face_width(&face(20), "ab"), 20);
    assert_eq!(*opened.borrow(), [("Georgia,serif".into(), 20, 400, false), ("Georgia,serif".into(), 20, 400, true)]);
    // 32 are kept: with 30 more they are all there, and the first is used again
    (100..130).for_each(|size| _ = env.face_width(&face(size), "a"));
    env.face_width(&face(20), "a");
    assert_eq!((opened.borrow().len(), *closed.borrow()), (32, 0));
    // one more: the italic one, used longest ago, goes
    env.face_width(&face(200), "a");
    assert_eq!(*closed.borrow(), 1);
    env.face_width(&face(20), "a");
    assert_eq!(opened.borrow().len(), 33);
    env.face_width(&Face { italic: true, ..face(20) }, "a");
    assert_eq!(opened.borrow().len(), 34);
}

#[test]
fn a_line_in_a_face_is_cut_and_goes_with_the_theme_and_the_scale() {
    /// One line in a face of the app.
    struct Line;
    impl Widget for Line {
        fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
            max
        }
        fn paint(&self, cx: &mut Paint<'_>) {
            let face = Face { faces: "serif", size: 20, weight: 700, italic: true };
            cx.face_text(&face, "abcdefgh", [0, 0, 55, 30], Align::Start, 0);
        }
    }
    let engine = Fonts::default();
    let (opened, closed) = (engine.opened.clone(), engine.closed.clone());
    let mut ui = Ui::new(Env::new(Box::new(Plain::default()), Box::new(Plain::default()), Box::new(engine)), Line);
    let dark = shot_ui(&mut ui, (100, 40));
    // nothing past the room it was given
    assert!((55..100).all(|x| (0..40).all(|y| dark.at(x, y) != 0)));
    assert!((0..55).any(|x| (0..30).any(|y| dark.at(x, y) == 0)));
    assert_partial_repaint(&mut ui, (100, 40));
    let before = opened.borrow().len();
    ui.set_scale(Scale::ratio(2, 1));
    let _ = shot_ui(&mut ui, (100, 40));
    assert!(*closed.borrow() >= 1);
    assert_eq!(opened.borrow()[before..], [("serif".into(), 40, 700, true)]);
}
