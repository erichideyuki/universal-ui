// SPDX-License-Identifier: MPL-2.0

//! What is seen on the way, in the themes of the page: that things which go
//! together do, and that what is painted in parts is whole at each moment.

use uui_controls::{Icon, LoadingIndicator, Progress, Slider};
use uui_core::*;
use uui_docs::{Choice, EXAMPLES, Stage, THEMES, make};
use uui_inputs::{Chip, SegmentedButton, TextField};
use uui_lists::{List, Tree, TreeNode};
use uui_navigation::{NavItem, SideBar, Tabs};
use uui_pickers::{Date, DateField};
use uui_render_soft::Pixels;
use uui_testkit::{Lively, Shot, shot, ui};

const SIZE: (i32, i32) = (400, 300);
/// What is chosen or done, in the plain theme.
const MARK: Rgb = 0x3060C0;

struct Screen {
    ui: Ui,
    clock: u32,
    /// The image of a host that paints only what changed.
    kept: Shot,
}

impl Screen {
    /// In a theme of the page, or in the plain one where everything moves.
    fn new(theme: &str, root: impl Widget) -> Screen {
        let make = || -> Box<dyn Style> {
            match THEMES.iter().position(|t| t.id == theme) {
                Some(style) => make(&Choice { style, frame: style, ..Choice::default() }).0,
                None => Box::new(Lively::default()),
            }
        };
        let mut s = Screen { ui: ui(make(), make(), SIZE, root), clock: 1000, kept: shot(SIZE.0, SIZE.1, 0, |_| {}) };
        s.after(0);
        s
    }

    /// Goes on by a time; the image then.
    fn after(&mut self, ms: u32) -> Shot {
        self.clock += ms;
        self.ui.tick(self.clock);
        // a paint may find out that something goes farther than it was asked for
        for _ in 0..2 {
            for r in self.ui.take_damage() {
                let mut t = Pixels::new(&mut self.kept.pixels, SIZE.0, SIZE.1);
                t.set_clip(r);
                t.fill(r, 0xFFFFFF);
                self.ui.paint(&mut t);
            }
        }
        self.kept.clone()
    }

    /// The image is that of painting all of it.
    fn is_whole(&mut self) -> bool {
        self.ui.relayout();
        let whole = shot(SIZE.0, SIZE.1, 0xFFFFFF, |t| self.ui.paint(t));
        self.ui.take_damage();
        for (i, (now, whole)) in self.kept.pixels.iter().zip(&whole.pixels).enumerate().filter(|(_, (a, b))| a != b).take(1) {
            println!("{now:x} where the whole image has {whole:x}, at {}, {}", i as i32 % SIZE.0, i as i32 / SIZE.0);
        }
        whole == self.kept
    }

    /// All has come to its end.
    fn end(&mut self) -> Shot {
        for _ in 0..60 {
            self.after(30);
        }
        assert!(!self.ui.needs_paint(), "it rests");
        self.kept.clone()
    }

    fn press(&mut self, (x, y): (i32, i32)) {
        self.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        self.ui.pointer_up(x, y);
    }

    fn key(&mut self, key: Key) {
        self.ui.key(key, Mods::default());
    }

    /// Where the items of a component are.
    fn items(&mut self, id: NodeId) -> Vec<Rect> {
        self.ui.access().into_iter().filter(|n| n.id == id && n.item.is_some()).map(|n| n.rect).collect()
    }
}

fn middle(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn column() -> Flex {
    Flex::column().align(Align::Start)
}

fn item(label: &str) -> NavItem {
    NavItem::new(Icon::Folder, label)
}

/// How far the done part goes in a row of pixels.
fn filled(image: &Shot, y: i32) -> i32 {
    (0..SIZE.0).rfind(|x| image.at(*x, y) == MARK).map_or(0, |x| x + 1)
}

#[test]
fn a_pointer_that_passes_after_a_click_does_not_end_the_glide() {
    let mut s = Screen::new("lively", column());
    let root = s.ui.root();
    let id = s.ui.add(root, Slider::new("", 0, 100).width(300));
    s.after(1);
    let y = middle(s.ui.rect(id)).1;
    s.press((200, y));
    s.after(1);
    for x in [200, 201, 230] {
        s.ui.pointer_move(x, y);
        let now = filled(&s.after(20), y);
        assert!((1..180).contains(&now), "{now} with the pointer at {x}");
    }
    let end = filled(&s.end(), y);
    assert!((185..205).contains(&end), "{end}");
}

#[test]
fn a_value_that_comes_after_a_busy_time_is_there_at_once() {
    let mut s = Screen::new("lively", column());
    let root = s.ui.root();
    let id = s.ui.add(root, Progress::bar("").value(1000).length(300));
    s.after(1);
    let set = |s: &mut Screen, value| {
        s.ui.get_mut::<Progress>(id).unwrap().set_value(value);
        filled(&s.after(1), 2)
    };
    set(&mut s, None);
    s.after(500);
    assert_eq!(set(&mut s, Some(0)), 0);
    // from here on it grows again
    set(&mut s, Some(1000));
    let mid = filled(&s.after(75), 2);
    assert!((100..200).contains(&mid), "{mid}");
}

#[test]
fn a_loading_indicator_with_a_value_goes_to_it() {
    let mut s = Screen::new("material-expressive", column().pad(20));
    let root = s.ui.root();
    let id = s.ui.add(root, LoadingIndicator::new("").value(0).size(80));
    let first = s.after(1);
    s.ui.get_mut::<LoadingIndicator>(id).unwrap().set_value(Some(1000));
    let start = s.after(1);
    let mid = s.after(100);
    let end = s.end();
    assert!(start == first && mid != start && mid != end);
}

/// The mark goes over the others, one of them under the pointer.
#[test]
fn what_the_mark_goes_by_is_painted_whole() {
    let names = ["One", "Two", "Three", "Four"];
    for theme in ["macos", "ios"] {
        for tabs in [true, false] {
            for (from, to, over) in (0..64).map(|i| (i / 16, i / 4 % 4, i % 4)).filter(|(a, b, _)| a != b) {
                let mut s = Screen::new(theme, Flex::column());
                let root = s.ui.root();
                let id = if tabs { s.ui.add(root, Tabs::new(&names)) } else { s.ui.add(root, SegmentedButton::new("", &names).selected(0)) };
                s.after(1);
                let rects = s.items(id);
                s.press(middle(rects[from]));
                s.end();
                s.press(middle(rects[to]));
                s.ui.pointer_move(middle(rects[over]).0, middle(rects[over]).1);
                for i in 0..40 {
                    s.after(16);
                    assert!(s.is_whole(), "{theme}, tabs {tabs}: from {from} to {to} with the pointer on {over}, frame {i}");
                }
            }
        }
    }
}

/// The pointer goes to a row above a branch while it opens or closes.
#[test]
fn a_row_above_a_branch_that_moves_lights_up() {
    let node = |i, label: &str| TreeNode::new(i, label);
    for theme in ["macos", "winui", "ios", "material"] {
        for (tree, open) in [(true, true), (true, false), (false, true), (false, false)] {
            let mut s = Screen::new(theme, Flex::column());
            let root = s.ui.root();
            let id = if tree {
                let branch = node(2, "B").child(node(3, "One")).child(node(4, "Two")).expanded(!open);
                s.ui.add(root, Tree::new(vec![node(1, "A"), branch, node(5, "C")]).visible_rows(6))
            } else {
                s.ui.add(root, SideBar::new("", vec![item("A"), item("B").expanded(!open), item("One").level(1), item("C")]).expanded())
            };
            s.after(1);
            let first = middle(s.items(id)[0]);
            s.ui.focus_on(Some(id));
            s.key(Key::Down);
            s.key(if open { Key::Right } else { Key::Left });
            s.after(1);
            s.ui.pointer_move(first.0, first.1);
            for i in 0..60 {
                s.after(16);
                assert!(s.is_whole(), "{theme}, tree {tree}, opens {open}: frame {i}");
            }
        }
    }
}

/// With a scroll bar beside the rows the arrow still turns, and the press goes on after the rows are there.
#[test]
fn the_arrow_of_a_branch_turns_beside_a_scroll_bar() {
    // without a bar, with one, and with one that goes
    for (more, bar) in [(0, "none"), (12, "always"), (3, "goes")] {
        let mut s = Screen::new("material", Flex::column());
        let root = s.ui.root();
        let mut items = vec![item("A"), item("B").expanded(true), item("One").level(1), item("Two").level(1)];
        items.extend((0..more).map(|_| item("C")));
        let id = s.ui.add(root, SideBar::new("", items).expanded());
        s.after(1);
        let row = s.items(id)[1];
        let arrow = |i: &Shot| (row[1]..row[3]).flat_map(|y| (row[0]..row[0] + 40).map(move |x| (x, y))).map(|(x, y)| i.at(x, y)).collect::<Vec<_>>();
        let (x, y) = (row[0] + 20, middle(row).1);
        s.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        assert_eq!(s.ui.get::<SideBar>(id).unwrap().items()[1].expanded, Some(false), "{bar}");
        s.ui.pointer_up(x, y);
        let mut seen: Vec<Vec<Rgb>> = Vec::new();
        for _ in 0..12 {
            seen.push(arrow(&s.after(16)));
        }
        let pressed = s.after(28);
        let wide = s.items(id)[1][2] - row[2];
        assert_eq!(wide > 0, bar == "goes", "{bar}: {wide}");
        let end = s.end();
        assert!(s.is_whole());
        // more than the press alone gives: the pixels of the arrow in the middle of the way
        seen.dedup();
        println!("{bar}: {} images of the arrow", seen.len());
        assert!(arrow(&pressed) != arrow(&end), "{bar}: the press ended with the rows");
    }
}

/// The mark of a section goes with the end of the rows, which the scroll bar moves, and does not turn there.
#[test]
fn a_mark_that_only_goes_to_another_place_does_not_turn() {
    let mut s = Screen::new("material", Flex::column());
    let root = s.ui.root();
    let mut items = vec![NavItem::section("A").expanded(true), item("B").level(1).expanded(true), item("One").level(2), item("Two").level(2)];
    items.extend((0..3).map(|_| item("C").level(1)));
    let id = s.ui.add(root, SideBar::new("", items).expanded().selected(4));
    s.ui.focus_on(Some(id));
    s.after(1);
    let title = s.items(id)[0];
    let mark = |i: &Shot, right: i32| (title[1]..title[3]).flat_map(|y| (right - 40..right).map(move |x| (x, y))).map(|(x, y)| i.at(x, y)).collect::<Vec<_>>();
    let open = mark(&s.end(), title[2]);
    for key in [Key::Left, Key::Right] {
        s.ui.access_do(id, Some(1), if key == Key::Left { AccessAction::Collapse } else { AccessAction::Expand });
        for _ in 0..40 {
            let i = s.after(16);
            assert!([0, 12].iter().any(|by| mark(&i, title[2] + by) == open), "{key:?}");
        }
    }
}

/// The same, with nothing pressed: the keyboard closes it.
#[test]
fn the_arrow_turns_by_the_keyboard_too() {
    for more in [0, 12, 3] {
        for tree in [true, false] {
            let mut s = Screen::new("material", Flex::column());
            let root = s.ui.root();
            let id = if tree {
                let leaf = |i| TreeNode::new(i, "Leaf");
                let mut all = vec![TreeNode::new(1, "A"), TreeNode::new(2, "B").child(leaf(3)).child(leaf(4)).expanded(true)];
                all.extend((0..more).map(|i| leaf(10 + i)));
                s.ui.add(root, Tree::new(all).selected(2).visible_rows(6))
            } else {
                let mut items = vec![item("A"), item("B").expanded(true), item("One").level(1), item("Two").level(1)];
                items.extend((0..more).map(|_| item("C")));
                s.ui.add(root, SideBar::new("", items).selected(1).expanded())
            };
            s.ui.focus_on(Some(id));
            s.after(1);
            let row = s.items(id)[1];
            s.end();
            s.key(Key::Left);
            let mut seen: Vec<Vec<Rgb>> = Vec::new();
            for _ in 0..12 {
                let i = s.after(16);
                seen.push((row[1]..row[3]).flat_map(|y| (row[0]..row[0] + 60).map(move |x| (x, y))).map(|(x, y)| i.at(x, y)).collect());
                assert!(s.is_whole());
            }
            seen.dedup();
            assert!(seen.len() > 6, "tree {tree}, {more} more rows: {} images of the arrow", seen.len());
        }
    }
}

#[test]
fn the_colour_of_a_filter_goes_with_its_width() {
    for theme in ["material", "material-expressive", "winui"] {
        let mut s = Screen::new(theme, Flex::row().align(Align::Start).pad(10));
        let root = s.ui.root();
        let id = s.ui.add(root, Chip::new("Unread").filter(false));
        s.after(1);
        let r = s.ui.rect(id);
        let at = |i: &Shot| i.at(r[0] + 6, middle(r).1);
        for on in [true, false] {
            let before = at(&s.end());
            s.ui.activate_node(id);
            let start = at(&s.after(1));
            let mid = at(&s.after(33));
            let end = at(&s.end());
            assert_eq!(start, before, "{theme} {on}: the first frame");
            assert!(before != end && mid != end && mid != before, "{theme} {on}: {before:x} {mid:x} {end:x}");
        }
    }
}

#[test]
fn the_label_of_a_field_takes_the_colour_of_an_error_with_its_border() {
    let mut s = Screen::new("material", Flex::column().pad(10));
    let root = s.ui.root();
    let id = s.ui.add(root, TextField::new("Name"));
    s.ui.focus_on(Some(id));
    s.end();
    let colors = [ColorRole::Error, ColorRole::Accent].map(|c| s.ui.env.style.color(c));
    let count = |i: &Shot, color: Rgb| i.pixels.iter().filter(|p| **p == color).count();
    // the line below has no height yet, and then is gone at once
    for (error, new, old) in [(Some("Too short"), colors[0], colors[1]), (None, colors[1], colors[0])] {
        s.ui.get_mut::<TextField>(id).unwrap().set_error(error);
        let start = s.after(1);
        assert_eq!(count(&start, new), 0, "{error:?}: something has the new colour already");
        assert!(count(&start, old) > 0);
        assert!(count(&s.end(), new) > 0);
    }
}

#[test]
fn a_placeholder_comes_little_by_little_after_the_label() {
    let mut s = Screen::new("material", Flex::column().pad(10));
    let root = s.ui.root();
    let id = s.ui.add(root, TextField::new("Name").placeholder("a long text as an example of what goes here").width(360));
    let empty = s.after(1);
    s.ui.focus_on(Some(id));
    let images: Vec<Shot> = (0..60).map(|_| s.after(5)).collect();
    let end = s.end();
    // where the label never is, and the text is at the end
    let r = s.ui.rect(id);
    let (x, y) = (r[0] + 150..r[2] - 20).flat_map(|x| (r[1] + 15..r[3] - 10).map(move |y| (x, y))).min_by_key(|(x, y)| end.at(*x, *y) & 0xFF).unwrap();
    let mut shades: Vec<Rgb> = images.iter().map(|i| i.at(x, y)).collect();
    shades.dedup();
    assert_eq!((shades.first(), shades.last()), (Some(&empty.at(x, y)), Some(&end.at(x, y))));
    assert!(shades.len() > 3, "{shades:x?}");
}

#[test]
fn a_separator_waits_for_the_fill_beside_it_to_go() {
    let mut s = Screen::new("material-expressive", Flex::column());
    let root = s.ui.root();
    let id = s.ui.add(root, List::new(["One", "Two", "Three", "Four", "Five"]).separators().visible_rows(5));
    s.after(1);
    let rows = s.items(id);
    let press = |s: &mut Screen, i: usize| {
        s.press(middle(rows[i]));
        s.ui.pointer_leave();
    };
    let line = |i: &Shot, row: usize| i.at(200, rows[row][3] - 1);
    press(&mut s, 1);
    let before = s.end();
    press(&mut s, 4);
    let start = s.after(1);
    for row in [0, 1] {
        assert_eq!(line(&start, row), line(&before, row), "the line under row {row}");
    }
    let end = s.end();
    assert!(s.is_whole());
    assert_eq!([0, 1].map(|row| line(&end, row)), [line(&end, 2); 2], "they are there in the end");
    assert_ne!(line(&end, 0), line(&before, 0));
}

#[test]
fn the_calendar_of_a_date_comes_as_a_card() {
    let mut s = Screen::new("lively", column());
    let root = s.ui.root();
    let id = s.ui.add(root, DateField::new("Day", Date::new(2026, 2, 10).unwrap()));
    let before = s.after(1);
    s.ui.focus_on(Some(id));
    s.ui.key(Key::Down, Mods { alt: true, ..Mods::default() });
    assert_eq!(s.ui.layer_count(), 1);
    // the plain theme fades a card after a moment; a menu would be there, and grow, from the first one
    let r = s.ui.rect(id);
    let below = |i: &Shot| i.pixels[((r[3] + 8) * SIZE.0) as usize..].to_vec();
    s.after(1);
    assert!(below(&s.after(15)) == below(&before));
    assert!(below(&s.after(80)) != below(&before));
}

#[test]
fn the_example_of_the_settings_shows_what_the_page_chose() {
    let example = EXAMPLES.iter().find(|e| e.id == "motion").unwrap();
    let mut s = Stage::new(example, &Choice::default(), 600, 500);
    let chosen = |s: &mut Stage| s.ui.access().into_iter().filter(|n| n.access.role == Role::Radio && n.access.checked == Some(Checked::On)).map(|n| n.access.name).collect::<Vec<_>>();
    assert_eq!(chosen(&mut s), ["As the system", "As everything"]);
    s.set_token("uui.motion", Value::parse("off"));
    assert_eq!(chosen(&mut s), ["Off", "As everything"]);
    s.set_token("uui.motion.ripple", Value::parse("on"));
    assert_eq!(chosen(&mut s), ["Off", "On"]);
    s.reset_tokens();
    assert_eq!(chosen(&mut s), ["As the system", "As everything"]);
}
