// SPDX-License-Identifier: MPL-2.0

//! What each component moves, with a plain theme where everything does: what is
//! seen on the way, that it ends where it would have been at once, and that for
//! the pointer and assistive technology it is there from the start.

use uui_controls::{Label, Progress, Slider};
use uui_core::*;
use uui_inputs::{Chip, SegmentedButton, TextField};
use uui_lists::{List, Tree, TreeNode};
use uui_navigation::{NavItem, PaneDecl, RailMode, Scaffold, SideBar, Tabs};
use uui_pickers::{Calendar, Date};
use uui_surfaces::Expander;
use uui_testkit::{Lively, Shot, shot, ui};
use uui_view::{Arranged, Painted, div};

const SIZE: (i32, i32) = (400, 300);
const MARK: Rgb = 0x3060C0;

struct Screen {
    ui: Ui,
    clock: u32,
}

impl Screen {
    fn new(root: impl Widget) -> Screen {
        let mut s = Screen { ui: ui(Box::new(Lively::default()), Box::new(Lively::default()), SIZE, root), clock: 1000 };
        s.after(0);
        s
    }

    /// Goes on by a time; the image then.
    fn after(&mut self, ms: u32) -> Shot {
        self.clock += ms;
        self.ui.tick(self.clock);
        self.ui.take_damage();
        self.see()
    }

    fn see(&mut self) -> Shot {
        shot(SIZE.0, SIZE.1, 0xFFFFFF, |t| self.ui.paint(t))
    }

    /// The first frame after an input.
    fn begin(&mut self) -> Shot {
        self.after(1)
    }

    /// All has come to its end: the image, which is the one without movement.
    fn end(&mut self) -> Shot {
        for _ in 0..60 {
            self.after(30);
        }
        assert!(!self.ui.needs_paint(), "it rests");
        let moved = self.see();
        self.ui.set_motion(Motion::Off);
        let still = self.see();
        self.ui.set_motion(Motion::Auto);
        self.after(1);
        assert!(moved.pixels == still.pixels, "it ends where it would be at once");
        moved
    }

    fn press(&mut self, x: i32, y: i32) {
        self.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        self.ui.pointer_up(x, y);
    }

    /// From where to where a colour goes in a row of pixels.
    fn span(image: &Shot, y: i32, color: Rgb) -> Option<(i32, i32)> {
        let has = |x: &i32| image.at(*x, y) == color;
        Some(((0..SIZE.0).find(has)?, (0..SIZE.0).rfind(has)? + 1))
    }
}

/// Alone in the middle of a column, so that it has its own height.
fn column() -> Flex {
    Flex::column().align(Align::Start)
}

#[test]
fn the_mark_of_a_tab_goes_to_the_other_and_stretches() {
    let mut s = Screen::new(column());
    let root = s.ui.root();
    let id = s.ui.add(root, Tabs::new(&["One", "Two", "Three"]).with_area());
    let first = s.after(1);
    let items: Vec<Rect> = s.ui.access().into_iter().filter(|n| n.access.role == Role::Tab).map(|n| n.rect).collect();
    let y = items[0][3] - 2;
    assert_eq!(Screen::span(&first, y, MARK), Some((items[0][0], items[0][2])));
    s.press(items[2][0] + 5, items[2][1] + 5);
    // the panel and assistive technology are there already
    assert_eq!(s.ui.get::<Tabs>(id).unwrap().current(), 2);
    assert!(s.ui.access().iter().any(|n| n.access.role == Role::Tab && n.access.name == "Three" && n.access.selected == Some(true)));
    assert_eq!(Screen::span(&s.begin(), y, MARK), Some((items[0][0], items[0][2])));
    let (a, b) = Screen::span(&s.after(60), y, MARK).unwrap();
    assert!(a > items[0][0] && b < items[2][2] && b - a > items[0][2] - items[0][0], "{a}..{b}");
    let end = s.end();
    assert_eq!(Screen::span(&end, y, MARK), Some((items[2][0], items[2][2])));
    // in another place, but on the same tab: with it at once
    s.ui.get_mut::<Flex>(root).map(|f| *f = f.pad(20)).unwrap();
    assert_eq!(Screen::span(&s.begin(), y + 20, MARK), Some((items[2][0] + 20, items[2][2] + 20)));
}

#[test]
fn a_segment_that_was_chosen_alone_slides_and_several_do_not() {
    let mut s = Screen::new(column());
    let root = s.ui.root();
    let id = s.ui.add(root, SegmentedButton::new("", &["A", "B", "C"]).multiple().selected(0).selected(2));
    let image = s.after(1);
    let r = s.ui.rect(id);
    let (y, w) = (r[1] + 5, r[2] / 3);
    assert_eq!([0, 1, 2].map(|i| image.at(r[0] + w * i + 5, y) == 0xFFD080), [true, false, true]);
    s.press(w + w / 2, y);
    s.ui.pointer_leave();
    let image = s.end();
    assert_eq!([0, 1, 2].map(|i| image.at(r[0] + w * i + 5, y) == 0xFFD080), [true; 3]);
}

#[test]
fn a_slider_goes_to_a_click_and_stays_with_a_drag() {
    let mut s = Screen::new(column());
    let root = s.ui.root();
    let id = s.ui.add(root, Slider::new("", 0, 100).width(300));
    s.after(1);
    let r = s.ui.rect(id);
    let y = (r[1] + r[3]) / 2;
    let filled = |i: &Shot| Screen::span(i, y, MARK).map_or(0, |s| s.1);
    s.ui.pointer_down(200, y, 1, Button::Main, Mods::default());
    assert_eq!(s.ui.poll().map(|e| e.action), Some(Action::Value(s.ui.get::<Slider>(id).unwrap().current())), "the value is there at once");
    assert!(filled(&s.begin()) < 20);
    let on_the_way = filled(&s.after(60));
    assert!((20..190).contains(&on_the_way), "{on_the_way}");
    // the pointer moves: from here on the thumb is under it
    s.ui.pointer_move(260, y);
    let image = s.begin();
    assert!((240..270).contains(&filled(&image)), "{}", filled(&image));
    s.ui.pointer_up(260, y);
    s.end();
    s.ui.key(Key::Home, Mods::default());
    assert!(filled(&s.begin()) > 200);
    assert!(filled(&s.end()) < 20);
}

#[test]
fn progress_grows() {
    let mut s = Screen::new(column());
    let root = s.ui.root();
    let id = s.ui.add(root, Progress::bar("").length(300));
    s.after(1);
    let filled = |i: &Shot| Screen::span(i, 2, MARK).map_or(0, |s| s.1);
    s.ui.get_mut::<Progress>(id).unwrap().set_value(Some(800));
    assert_eq!(s.ui.access().iter().find(|n| n.id == id).unwrap().access.value.as_deref(), Some("80%"));
    assert!(filled(&s.begin()) < 5);
    let now = filled(&s.after(75));
    assert!((100..140).contains(&now), "{now}");
    let end = s.end();
    assert!((235..=240).contains(&filled(&end)), "{}", filled(&end));
    // and the sort alone
    s.ui.set_token("uui.motion.progress", Some(Value::Motion(Motion::Off)));
    s.after(1);
    s.ui.get_mut::<Progress>(id).unwrap().set_value(Some(100));
    assert!(filled(&s.begin()) < 32);
}

#[test]
fn a_panel_makes_room_and_what_closes_is_gone_for_everybody_else() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let id = s.ui.add(root, Expander::new("More"));
    let inside = s.ui.add(id, uui_controls::Button::new("Inside"));
    let below = s.ui.add(root, Label::new("Below"));
    s.after(1);
    let top = |s: &Screen| s.ui.rect(below)[1];
    let closed = top(&s);
    s.press(20, 10);
    s.begin();
    assert_eq!(top(&s), closed);
    s.after(100);
    let on_the_way = top(&s);
    s.end();
    let open = top(&s);
    assert!(closed < on_the_way && on_the_way < open, "{closed} {on_the_way} {open}");
    let button = s.ui.rect(inside);
    s.press(20, 10);
    s.begin();
    s.after(60);
    assert_eq!(s.ui.rect(inside), button, "it is seen where it was");
    assert!(!s.ui.access().iter().any(|n| n.id == inside), "and told no more");
    s.ui.poll();
    s.press((button[0] + button[2]) / 2, button[1] + 2);
    assert!(!core::iter::from_fn(|| s.ui.poll()).any(|e| e.source == inside), "nor pressed");
    s.end();
    assert_eq!((top(&s), s.ui.rect(inside)), (closed, [0; 4]));
}

fn tree() -> Tree {
    let leaf = |i| TreeNode::new(i, "Leaf");
    Tree::new(vec![TreeNode::new(1, "One").child(leaf(2)).child(leaf(3)).child(leaf(4)), TreeNode::new(5, "Two")]).visible_rows(6)
}

/// The rows that have something written, from the top.
fn written(image: &Shot, r: Rect, height: i32) -> Vec<bool> {
    (0..6).map(|i| (r[0] + 40..r[2] - 20).any(|x| (2..height - 2).any(|y| image.at(x, r[1] + 1 + i * height + y) != 0xFFFFFF))).collect()
}

#[test]
fn a_branch_is_uncovered_and_covered_again() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let id = s.ui.add(root, tree());
    s.after(1);
    let r = s.ui.rect(id);
    let height = s.ui.env.row(Size::TreeRow, TextRole::Body);
    let count = |s: &mut Screen| s.ui.access().iter().filter(|n| n.access.role == Role::TreeItem).count();
    s.ui.focus_on(Some(id));
    s.ui.key(Key::Right, Mods::default());
    assert_eq!(count(&mut s), 5, "all of them are told at once");
    let image = s.begin();
    assert_eq!(written(&image, r, height), [true, true, false, false, false, false], "the one below has not moved yet");
    s.after(100);
    let open = s.end();
    assert_eq!(written(&open, r, height), [true, true, true, true, true, false]);
    // back, and what goes is still seen
    s.ui.key(Key::Left, Mods::default());
    assert_eq!(count(&mut s), 2);
    let image = s.begin();
    assert_eq!(written(&image, r, height), [true, true, true, true, true, false]);
    // turned back on the way it goes on from there
    s.after(80);
    let before = s.see();
    s.ui.key(Key::Right, Mods::default());
    assert!(written(&s.begin(), r, height).iter().filter(|w| **w).count() <= written(&before, r, height).iter().filter(|w| **w).count() + 1);
    assert!(s.end().pixels == open.pixels);
}

#[test]
fn a_section_of_a_side_bar_folds_with_its_mark() {
    let item = |label: &str| NavItem::new(uui_controls::Icon::Folder, label).level(1);
    let mut s = Screen::new(Flex::row().align(Align::Stretch));
    let root = s.ui.root();
    let id = s.ui.add(root, SideBar::new("", vec![NavItem::section("A").expanded(true), item("One"), item("Two"), NavItem::section("B").expanded(true), item("Three")]).expanded().selected(4));
    let image = s.after(1);
    let mark = |i: &Shot| (0..SIZE.1).find(|y| i.at(0, *y) == MARK || i.at(1, *y) == MARK || i.at(2, *y) == MARK || (0..30).any(|x| i.at(x, *y) == MARK));
    let open = mark(&image).unwrap();
    s.ui.focus_on(Some(id));
    s.ui.key(Key::Home, Mods::default());
    s.ui.key(Key::Left, Mods::default());
    let start = s.begin();
    assert_eq!(mark(&start), Some(open), "the mark goes with its item, and does not slide");
    let half = s.after(60);
    let end = s.end();
    let (half, end) = (mark(&half).unwrap(), mark(&end).unwrap());
    assert!(end < half && half < open, "{end} {half} {open}");
}

#[test]
fn the_mark_of_a_covered_item_is_at_its_parent_at_once() {
    let item = |label: &str| NavItem::new(uui_controls::Icon::Folder, label);
    let mut s = Screen::new(Flex::row().align(Align::Stretch));
    let root = s.ui.root();
    let items = vec![item("A").expanded(true), item("One").level(1), item("Two").level(1), item("B")];
    let id = s.ui.add(root, SideBar::new("", items).expanded().selected(2));
    let mark = |i: &Shot| {
        let rows: Vec<i32> = (0..SIZE.1).filter(|y| (0..30).any(|x| i.at(x, *y) == MARK)).collect();
        (rows[0], rows.len())
    };
    let first = s.after(1);
    s.ui.focus_on(Some(id));
    s.ui.key(Key::Left, Mods::default());
    s.ui.key(Key::Left, Mods::default());
    assert_eq!(s.ui.get::<SideBar>(id).unwrap().current(), Some(0));
    let start = s.begin();
    let half = s.after(60);
    let end = s.end();
    assert!(mark(&end) < mark(&first));
    assert_eq!((mark(&start), mark(&half)), (mark(&end), mark(&end)));
    // and one that is chosen after it slides again
    s.ui.key(Key::Down, Mods::default());
    s.ui.key(Key::Enter, Mods::default());
    s.begin();
    let half = mark(&s.after(60));
    assert!(half > mark(&end) && half < mark(&s.end()));
}

#[test]
fn a_wheel_glides_and_what_it_leaves_under_the_pointer_lights_up() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let id = s.ui.add(root, List::new((0..100).map(|i| format!("Row {i}")).collect::<Vec<_>>().iter().map(String::as_str)).visible_rows(8));
    s.after(1);
    let r = s.ui.rect(id);
    s.ui.pointer_move(50, r[1] + 30);
    s.end();
    let first = |s: &mut Screen| s.ui.access().iter().find(|n| n.access.role == Role::ListItem).unwrap().access.name.clone();
    assert!(s.ui.wheel(50, r[1] + 30, 200));
    assert_ne!(first(&mut s), "Row 0", "it is told where it goes");
    let start = s.begin();
    let mid = s.after(100);
    let end = s.end();
    assert!(start.pixels != mid.pixels && mid.pixels != end.pixels);
    // hot, and drawn as in a tree where it was there at once
    let y = r[1] + 30;
    assert!((60..300).any(|x| end.at(x, y) == 0xD0E0FF), "the row under the pointer is the hot one");
    // the thumb dragged, or the keyboard: at once
    s.ui.focus_on(Some(id));
    s.ui.key(Key::End, Mods::default());
    let image = s.begin();
    let after = s.after(100);
    let rows = |i: &Shot| (0..r[3]).filter(|y| (10..60).any(|x| i.at(x, *y) == 0x202020)).collect::<Vec<_>>();
    assert_eq!(rows(&image), rows(&after));
    s.end();
}

#[test]
fn a_month_goes_out_as_the_other_comes() {
    let mut s = Screen::new(column());
    let root = s.ui.root();
    let id = s.ui.add(root, Calendar::new(Date::new(2026, 2, 10).unwrap()));
    s.after(1);
    s.ui.focus_on(Some(id));
    let before = s.end();
    s.ui.key(Key::PageDown, Mods::default());
    assert!(s.ui.access().iter().any(|n| n.access.name == "31 March 2026"), "it is told at once");
    let start = s.begin();
    // the days are still those of the other month, at their places
    let r = s.ui.rect(id);
    let days = |i: &Shot| (r[3] - 90..r[3] - 10).flat_map(|y| (r[0] + 10..r[2] - 10).map(move |x| (x, y))).map(|(x, y)| i.at(x, y)).collect::<Vec<_>>();
    assert!(days(&start) == days(&before));
    let mid = s.after(90);
    let end = s.end();
    assert!(days(&start) != days(&mid) && days(&mid) != days(&end));
}

#[test]
fn an_error_makes_room_under_its_field() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let id = s.ui.add(root, TextField::new("Name"));
    let below = s.ui.add(root, Label::new("Below"));
    s.after(1);
    let before = s.ui.rect(below)[1];
    s.ui.get_mut::<TextField>(id).unwrap().set_error(Some("Too short"));
    s.begin();
    assert_eq!(s.ui.rect(below)[1], before);
    s.after(120);
    let mid = s.ui.rect(below)[1];
    s.end();
    assert!(before < mid && mid < s.ui.rect(below)[1]);
}

#[test]
fn the_check_mark_of_a_filter_makes_room() {
    let mut s = Screen::new(Flex::row().align(Align::Start));
    let root = s.ui.root();
    let id = s.ui.add(root, Chip::new("Unread").filter(false));
    let next = s.ui.add(root, Chip::new("Next"));
    s.after(1);
    let before = s.ui.rect(next)[0];
    s.ui.activate_node(id);
    s.begin();
    assert_eq!(s.ui.rect(next)[0], before);
    s.after(120);
    let mid = s.ui.rect(next)[0];
    s.end();
    assert!(before < mid && mid < s.ui.rect(next)[0]);
}

#[test]
fn the_rail_goes_out_with_the_panes_beside_it() {
    let mut s = Screen::new(Stack);
    s.ui.resize(900, 300);
    let root = s.ui.root();
    let id = s.ui.add(root, Scaffold::new().pane(PaneDecl::new()).rail(RailMode::Expanded));
    let rail = Scaffold::set_rail(&mut s.ui, id, SideBar::new("", vec![NavItem::new(uui_controls::Icon::Folder, "One")]));
    let pane = Scaffold::set_pane(&mut s.ui, id, 0, Label::new("Text"));
    s.after(1);
    let (left, wide) = (s.ui.rect(pane)[0], s.ui.rect(rail));
    assert!(!Scaffold::toggle_rail(&mut s.ui, id));
    s.begin();
    assert_eq!((s.ui.rect(pane)[0], s.ui.rect(rail)), (left, wide));
    s.after(100);
    let (mid, going) = (s.ui.rect(pane)[0], s.ui.rect(rail));
    assert_eq!(going[2] - going[0], wide[2] - wide[0], "it goes whole");
    assert!(going[2] < wide[2] && mid < left);
    assert!(!s.ui.access().iter().any(|n| n.id == rail));
    s.end();
    assert_eq!(s.ui.rect(rail), [0; 4]);
    assert!(s.ui.rect(pane)[0] < mid);
    Scaffold::toggle_rail(&mut s.ui, id);
    s.begin();
    s.end();
    assert_eq!((s.ui.rect(pane)[0], s.ui.rect(rail)), (left, wide));
}

#[test]
fn a_box_goes_to_its_hover_in_the_time_it_says() {
    let mut s = Screen::new(Stack);
    let root = s.ui.root();
    div().size_full().bg(uui_view::rgb(0x000000)).transition_with(Move::linear(100)).hover(|l| l.bg(uui_view::rgb(0xFFFFFF))).build(&mut s.ui, root);
    s.after(1);
    s.ui.pointer_move(50, 50);
    let colors = [0, 50, 60].map(|ms| s.after(ms).at(50, 50));
    assert_eq!((colors[0], colors[2]), (0x000000, 0xFFFFFF));
    assert!((0x707070..0x909090).contains(&colors[1]), "{:06x}", colors[1]);
    s.ui.set_token("uui.motion.state", Some(Value::Motion(Motion::Off)));
    s.ui.pointer_leave();
    assert_eq!(s.after(1).at(50, 50), 0x000000);
}

/// A host that gives a component a window of its own asks its size once, after the change.
#[test]
fn the_size_told_to_a_host_does_not_wait_for_the_movement() {
    let mut s = Screen::new(Flex::column());
    let root = s.ui.root();
    let field = s.ui.add(root, TextField::new("Name"));
    let panel = s.ui.add(root, Expander::new("More"));
    s.ui.add(panel, uui_controls::Button::new("Inside"));
    s.ui.add(root, Label::new("Below"));
    s.after(1);
    let height = |s: &mut Screen, id| s.ui.measure(id, (SIZE.0, UNBOUNDED)).1;
    for on in [true, false, true, false] {
        let before = (height(&mut s, field), height(&mut s, panel), height(&mut s, root));
        s.ui.get_mut::<TextField>(field).unwrap().set_error(on.then_some("Too short"));
        s.ui.get_mut::<Expander>(panel).unwrap().set_open(on);
        let after = (height(&mut s, field), height(&mut s, panel), height(&mut s, root));
        assert!((after.0 > before.0, after.1 > before.1, after.2 > before.2) == (on, on, on) && after != before, "{before:?} {after:?}");
        s.begin();
        s.after(60);
        assert_eq!((height(&mut s, field), height(&mut s, panel), height(&mut s, root)), after);
        s.end();
        assert_eq!((height(&mut s, field), height(&mut s, panel), height(&mut s, root)), after);
    }
}
