// SPDX-License-Identifier: MPL-2.0

//! A small change paints a small part, in every theme, and that part is enough: the image is the one of a whole
//! paint. A layer hides what is below it, and what is below still comes to its end.

use std::cell::Cell;
use std::rc::Rc;

use uui_controls::{CheckBox, Icon, Label, Progress, RadioGroup, Slider, Switch};
use uui_core::{Anchor, Arrange, Button, CardKind, Common, Direction, Env, Extent, Flex, Key, Layer, Measure, Mods, Motion, NodeId, Paint, Rect, Scroll, Spacer, State, Ui, Widget};
use uui_docs::{Choice, THEMES, make};
use uui_inputs::{ComboBox, SearchField, SegmentedButton, TextField};
use uui_lists::{List, ListItem, Tree, TreeNode};
use uui_navigation::{Breadcrumb, Tabs, ToolBar, ToolItem};
use uui_overlays::{Dialog, MenuEntry, MenuPopup};
use uui_render_soft::Pixels;
use uui_testkit::marks::SCALES;
use uui_text::TextEngine;
use uui_text_web::WebText;

const SIZE: (i32, i32) = (420, 420);

struct Screen {
    ui: Ui,
    pixels: Vec<u32>,
    clock: u32,
    what: String,
}

impl Screen {
    fn new(style: usize, n: usize, rtl: bool, motion: bool) -> Screen {
        Screen::with(style, n, rtl, motion, Box::<WebText>::default())
    }

    fn with(style: usize, n: usize, rtl: bool, motion: bool, text: Box<dyn TextEngine>) -> Screen {
        let choice = Choice { style, frame: style, scale: SCALES[n % SCALES.len()], ..Choice::default() };
        let (s, f) = make(&choice);
        let mut ui = Ui::new(Env::new(s, f, text), Flex::column().pad(8).gap(8));
        ui.set_motion(if motion { Motion::On } else { Motion::Off });
        ui.set_direction(if rtl { Direction::Rtl } else { Direction::Ltr });
        ui.set_scale(choice.scale);
        ui.resize(SIZE.0, SIZE.1);
        Screen { ui, pixels: vec![0; (SIZE.0 * SIZE.1) as usize], clock: 0, what: format!("{} {n} rtl {rtl} motion {motion}", THEMES[style].id) }
    }

    fn paint(&mut self) -> i32 {
        let damage = self.ui.take_damage();
        for r in &damage {
            // what is not painted again would show
            let mut t = Pixels::new(&mut self.pixels, SIZE.0, SIZE.1);
            uui_core::Target::set_clip(&mut t, *r);
            uui_core::Target::fill(&mut t, *r, 0x12_3456);
            self.ui.paint(&mut t);
        }
        damage.iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum()
    }

    /// Paints what changed; the image has to be that of a whole paint. The answer is how many pixels were asked.
    fn check(&mut self, step: &str) -> i32 {
        while self.ui.poll().is_some() {}
        let area = self.paint();
        let partial = self.pixels.clone();
        // nothing counts as painted after it
        let mut whole = vec![0x12_3456; partial.len()];
        self.ui.paint(&mut Pixels::new(&mut whole, SIZE.0, SIZE.1));
        if let Some(p) = (0..whole.len()).find(|p| whole[*p] != partial[*p]) {
            panic!("{}: {step}: {} pixels, the first at {}, {}", self.what, (0..whole.len()).filter(|p| whole[*p] != partial[*p]).count(), p as i32 % SIZE.0, p as i32 / SIZE.0);
        }
        area
    }

    fn wait(&mut self, ms: u32, step: &str) {
        self.clock += ms;
        self.ui.tick(self.clock);
        self.check(step);
    }

    /// The same after some frames of what moves.
    fn frames(&mut self, step: &str) {
        self.check(step);
        for ms in [16, 50, 120, 400, 3000] {
            self.wait(ms, step);
        }
    }

    fn click(&mut self, at: (i32, i32), step: &str) {
        self.ui.pointer_down(at.0, at.1, 1, Button::Main, Mods::default());
        self.check(step);
        self.ui.pointer_up(at.0, at.1);
        self.frames(step);
    }
}

fn everywhere(test: impl Fn(usize, usize, bool, bool) + Sync) {
    std::thread::scope(|scope| {
        for style in 0..THEMES.len() {
            let test = &test;
            scope.spawn(move || {
                for n in 0..SCALES.len() {
                    for how in 0..4 {
                        test(style, n, how & 1 == 1, how & 2 == 2);
                    }
                }
            });
        }
    });
}

#[test]
fn a_bar_paints_what_was_filled() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let root = s.ui.root();
        let bar = s.ui.add(root, Progress::bar("Copying").length(300).value(500));
        s.frames("first");
        let set = |s: &mut Screen, v: Option<u16>| s.ui.get_mut::<Progress>(bar).expect("a bar").set_value(v);
        for v in [510, 0, 3, 20, 60, 990, 1000, 700, 701, 40, 0, 1000] {
            set(&mut s, Some(v));
            s.frames(&format!("to {v}"));
        }
        // another value while it is on its way, and two before a paint
        for (a, b) in [(900, 100), (100, 950), (500, 0)] {
            set(&mut s, Some(a));
            s.wait(60, "on its way");
            set(&mut s, Some(b));
            set(&mut s, Some(b + 10));
            s.frames("back");
        }
        set(&mut s, None);
        s.wait(300, "busy");
        set(&mut s, Some(400));
        s.frames("not busy");
        // the round ends are most of it in a short bar
        if n == 0 && s.ui.env.style.waves().is_none() {
            let r = s.ui.rect(bar);
            set(&mut s, Some(410));
            let area = s.check("a step");
            assert!(area < (r[2] - r[0]) * (r[3] - r[1]) / 3, "{}: {area} pixels", s.what);
        }
    });
}

/// What the app puts in the place of a bar was painted elsewhere, or not at all.
#[test]
fn another_bar_in_its_place_is_painted() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let root = s.ui.root();
        let bar = |v| Progress::bar("Copying").length(200).value(v);
        let (a, b) = (s.ui.add(root, bar(100)), s.ui.add(root, bar(900)));
        s.frames("first");
        let other = s.ui.get::<Progress>(b).expect("a bar").clone();
        *s.ui.get_mut::<Progress>(a).expect("a bar") = other.clone();
        // and once more before a paint
        s.ui.get_mut::<Progress>(a).expect("a bar").set_value(Some(950));
        s.frames("a copy of the other");
        let old = std::mem::replace(s.ui.get_mut::<Progress>(a).expect("a bar"), bar(300));
        s.frames("a new one");
        *s.ui.get_mut::<Progress>(a).expect("a bar") = old;
        s.frames("the old one is back");
        *s.ui.get_mut::<Progress>(a).expect("a bar") = Progress::ring("Copying").length(200).value(950);
        s.frames("a ring");
    });
}

#[test]
fn a_mark_paints_only_itself() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let root = s.ui.root();
        let check = s.ui.add(root, CheckBox::new("A long label of a check box"));
        let switch = s.ui.add(root, Switch::new("A switch"));
        let radio = s.ui.add(root, RadioGroup::new("Mode", &["One", "Two of them", "Three"]).selected(0));
        s.frames("first");
        let end = |s: &Screen, id: NodeId, row: i32| {
            let r = s.ui.rect(id);
            (if rtl { r[0] + 40 } else { r[2] - 40 }, r[1] + (r[3] - r[1]) * (2 * row + 1) / if id == radio { 6 } else { 2 })
        };
        for id in [check, switch] {
            let at = end(&s, id, 0);
            s.ui.pointer_move(at.0, at.1);
            let r = s.ui.rect(id);
            let area = s.check("over it");
            assert!(id != check || area < (r[2] - r[0]) * (r[3] - r[1]) * 2 / 3, "{}: {area} pixels", s.what);
            s.frames("over it");
            s.click(at, "pressed");
            s.click(at, "again");
        }
        for (row, key) in [(1, Key::Down), (2, Key::Tab), (0, Key::Up), (1, Key::Space)] {
            let at = end(&s, radio, row);
            // a key during the press shows the focus
            s.ui.pointer_down(at.0, at.1, 1, Button::Main, Mods::default());
            s.wait(30, "down");
            s.ui.key(key, Mods::default());
            s.wait(30, "a key");
            s.ui.pointer_up(at.0, at.1);
            s.frames("up");
            s.ui.key(Key::Down, Mods::default());
            s.frames("another key");
        }
        for _ in 0..4 {
            s.ui.tab(false);
            s.ui.key(Key::Space, Mods::default());
            s.frames("by the keyboard");
        }
        s.ui.pointer_leave();
        s.ui.set_enabled(check, false);
        s.frames("disabled");
    });
}

/// At its ends the shadow of a thumb is out of the component, where nothing was painted before. It gets there in one frame.
#[test]
fn a_thumb_is_painted_with_its_shadow() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let root = s.ui.root();
        s.ui.add(root, Slider::new("Volume", 0, 100).value(40).width(200));
        s.wait(10, "first");
        s.ui.tab(false);
        for key in [Key::End, Key::PageDown, Key::Home] {
            s.ui.key(key, Mods::default());
            s.check("a key");
            s.wait(3000, "it is there");
        }
    });
}

/// Icons and marks of a row with less room than they need go on below the scroll bar.
#[test]
fn a_row_that_goes_below_the_bar_is_painted_with_it() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let row = s.ui.add(s.ui.root(), Narrow(70, 200));
        let deep = (0..9).fold(TreeNode::new(100, "The last"), |child, i| TreeNode::new(i, "One in the other").expanded(true).child(child));
        let tree = Tree::new((0..30).map(|i| TreeNode::new(200 + i, "One of many")).fold(vec![deep], |mut all, one| {
            all.push(one);
            all
        }));
        let list = List::new((0..30).map(|i| ListItem::new(&format!("Row {i}")).icon(Icon::Folder)).collect::<Vec<_>>());
        let lists = [s.ui.add(row, tree), s.ui.add(row, list)];
        s.frames("first");
        for id in lists {
            let r = s.ui.rect(id);
            for i in 0..8 {
                s.ui.pointer_move((r[0] + r[2]) / 2, r[1] + (r[3] - r[1]) * (2 * i + 1) / 16);
                s.check("over a row");
            }
            s.click(((r[0] + r[2]) / 2, r[1] + (r[3] - r[1]) / 3), "a press");
            for key in [Key::Down, Key::Down, Key::Up, Key::Enter] {
                s.ui.key(key, Mods::default());
                s.frames("a key");
            }
            s.ui.pointer_leave();
            s.frames("it left");
        }
    });
}

/// During a press the pointer goes over the hidden part of an item, and from there to the part that shows.
#[test]
fn an_item_that_is_cut_lights_up_in_a_press() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let root = s.ui.root();
        s.ui.add(root, Label::new("Above"));
        let scroll = s.ui.add(root, Scroll::new());
        s.ui.set_grow(scroll, 1);
        let page = s.ui.add(scroll, Flex::column());
        let radio = s.ui.add(page, RadioGroup::new("Mode", &["One", "Two of them", "Three"]).selected(1));
        s.ui.add(page, Spacer(900));
        s.frames("first");
        let (view, r) = (s.ui.rect(scroll), s.ui.rect(radio));
        let half = (r[3] - r[1]) / 6;
        assert!(s.ui.wheel(view[0] + 20, view[1] + 20, half));
        s.frames("scrolled");
        assert_eq!(s.ui.rect(radio)[1], view[1] - half);
        let x = if rtl { r[2] - 5 } else { r[0] + 5 };
        s.ui.pointer_down(x, r[1] + 4 * half, 1, Button::Main, Mods::default());
        s.frames("down");
        for y in [view[1] - 2, view[1] + 2, view[1] - 2, view[1] + half / 2] {
            s.ui.pointer_move(x, y);
            s.frames("moved");
        }
        s.ui.pointer_up(x, view[1] + 2);
        s.frames("up");
    });
}

/// The focus around an item changes its shape with the press, when the keyboard shows it in the middle of one.
#[test]
fn the_focus_goes_along_with_a_press() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let root = s.ui.root();
        let items: [Box<dyn Widget>; 5] = [
            Box::new(ToolBar::new("Tools", vec![ToolItem::new(1, Icon::Plus, "New"), ToolItem::new(2, Icon::Edit, "Change")]).bare()),
            Box::new(Tabs::new(&["One", "Two"])),
            Box::new(SegmentedButton::new("Parts", &["One", "Two"])),
            Box::new(Breadcrumb::new("Path", &["One", "Two"])),
            Box::new(RadioGroup::new("Mode", &["One", "Two"]).selected(0)),
        ];
        let ids = items.map(|w| s.ui.add_boxed(root, w));
        s.frames("first");
        for id in ids {
            let at = {
                let r = s.ui.rect(id);
                (if rtl { r[2] - 12 } else { r[0] + 12 }, r[1] + (r[3] - r[1]) / if id == ids[4] { 4 } else { 2 })
            };
            s.ui.pointer_down(at.0, at.1, 1, Button::Main, Mods::default());
            s.frames("down");
            for _ in 0..ids.len() {
                s.ui.tab(false);
            }
            s.frames("the focus shows");
            s.ui.pointer_move(at.0, SIZE.1 - 1);
            s.frames("out of it");
            s.ui.pointer_move(at.0, at.1);
            s.frames("over it again");
            s.ui.pointer_up(at.0, SIZE.1 - 1);
            s.frames("up");
        }
    });
}

#[test]
fn a_letter_paints_what_it_moved() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let root = s.ui.root();
        let plain = s.ui.add(root, TextField::new("Name").helper("Below it").placeholder("Your name").width(150));
        s.ui.add(root, TextField::new("Secret").password().width(150));
        s.ui.add(root, SearchField::new("Search").width(150));
        s.ui.add(root, TextField::new("Hebrew").text("שלום abc").width(150));
        s.frames("first");
        let shift = Mods { shift: true, ..Mods::default() };
        for field in 0..4 {
            s.ui.tab(false);
            s.frames("the focus");
            for (i, c) in "a word WWW iii and too long for it".chars().enumerate() {
                s.ui.type_char(c);
                let area = s.check("a letter");
                if field == 0 && i == 6 {
                    let r = s.ui.rect(plain);
                    assert!(rtl || area < (r[2] - r[0]) * (r[3] - r[1]) / 4, "{}: {area} pixels", s.what);
                }
            }
            for (key, mods) in [(Key::Left, Mods::default()), (Key::Backspace, Mods::default()), (Key::Left, shift), (Key::Left, shift), (Key::Right, shift), (Key::Delete, Mods::default()), (Key::Home, Mods::default()), (Key::Right, Mods::default()), (Key::End, shift), (Key::Left, shift), (Key::Letter('a'), Mods { ctrl: true, ..Mods::default() })] {
                s.ui.key(key, mods);
                s.check("a key");
            }
            s.ui.type_char('x');
            s.check("in place of it all");
            // more than one before a paint
            for c in "many letters".chars() {
                s.ui.type_char(c);
            }
            s.ui.key(Key::Home, Mods::default());
            s.ui.type_char('q');
            s.ui.key(Key::End, Mods::default());
            s.check("many at once");
            s.wait(500, "the caret goes");
            s.ui.key(Key::Left, shift);
            s.ui.paste("ab");
            s.check("a paste");
            s.wait(500, "the caret goes again");
            for _ in 0..14 {
                s.ui.key(Key::Backspace, Mods::default());
                s.frames("empty at the end");
            }
            s.ui.type_char('z');
            s.frames("not empty any more");
        }
    });
}

/// An accent of its own is painted over the letter before the caret. The other text engine has blocks for letters.
#[cfg(windows)]
#[test]
fn an_accent_is_painted_with_its_letter() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::with(style, n, rtl, motion, Box::<uui_text_gdi::Gdi>::default());
        let root = s.ui.root();
        s.ui.add(root, TextField::new("Name").width(150));
        s.ui.add(root, ComboBox::new("Name", ["a"]).width(150));
        s.frames("first");
        for _ in 0..2 {
            s.ui.tab(false);
            for c in "a\u{303}W\u{361}a\u{20e3}".chars() {
                s.ui.type_char(c);
                s.check(&format!("{c:?}"));
            }
            for _ in 0..5 {
                s.ui.key(Key::Backspace, Mods::default());
                s.check("one less");
            }
        }
    });
}

/// Its children beside each other, each with this size, whatever they need.
struct Narrow(i32, i32);

impl Widget for Narrow {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, cx.px(self.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for (i, id) in (0..).zip(cx.children().to_vec()) {
            let x = r[0] + cx.px((self.0 + 10) * i);
            cx.place(id, [x, r[1], x + cx.px(self.0), r[3]]);
        }
    }
}

/// Paints one colour, and counts how many times.
struct Spy(u32, Rc<Cell<u32>>);

impl Widget for Spy {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, 60)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        self.1.set(self.1.get() + 1);
        let r = cx.rect;
        cx.target.fill(r, self.0);
    }
}

/// A layer that shows what is below it but in one card.
struct Glass;

impl Widget for Glass {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (200, 160)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        cx.target.veil(r, 0xFF, 90);
        cx.common(Common::Card(CardKind::Filled), [r[0] + 20, r[1] + 20, r[2] - 20, r[1] + 100], cx.state.only(State::ACTIVE));
    }
}

#[test]
fn a_layer_hides_what_is_below_it() {
    everywhere(|style, n, rtl, motion| {
        let mut s = Screen::new(style, n, rtl, motion);
        let root = s.ui.root();
        let paints = Rc::new(Cell::new(0));
        let spies: Vec<NodeId> = (0..3).map(|i| s.ui.add(root, Spy(0x80 + i, paints.clone()))).collect();
        let check = s.ui.add(root, CheckBox::new("Below"));
        let bar = s.ui.add(root, Progress::bar("Below").length(300).value(200));
        s.ui.add(root, TextField::new("").named("Below").text("text"));
        s.frames("first");
        let light = |anchor| Layer { anchor, modal: false, light: true, takes_focus: true };
        let entries = |n: u32| (0..n).map(|i| MenuEntry::new(i, &format!("Command {i}"))).collect::<Vec<_>>();
        for what in 0..5 {
            let (hx, hy) = (if rtl { SIZE.0 - 30 } else { 30 }, 30);
            let mut also = None;
            let layer = match what {
                0 => s.ui.open_layer(Box::new(MenuPopup::new(entries(6))), light(Anchor::At(hx, hy)), None),
                1 => {
                    also = Some(s.ui.open_layer(Box::new(MenuPopup::new(entries(7))), light(Anchor::At(hx, hy)), None));
                    s.frames("a menu");
                    s.ui.open_layer(Box::new(MenuPopup::new(entries(3))), light(Anchor::At(hx + if rtl { -40 } else { 40 }, hy + 40)), None)
                }
                2 => s.ui.open_layer(Box::new(Dialog::new("Question", "A text of some words")), Dialog::layer(), None),
                3 => s.ui.open_layer(Box::new(Glass), light(Anchor::At(hx, hy)), None),
                _ => {
                    let column = s.ui.open_layer(Box::new(Flex::column().pad(10)), light(Anchor::At(hx, hy)), None);
                    s.ui.add(column, Label::new("Nothing behind it"));
                    column
                }
            };
            s.frames("open");
            let r = s.ui.rect(layer);
            for i in 0..6 {
                s.ui.pointer_move(r[0] + 20, r[1] + (r[3] - r[1]) * (2 * i + 1) / 12);
                s.frames("over it");
            }
            s.ui.key(Key::Down, Mods::default());
            s.frames(&format!("a key in {what}"));
            // what changes below it
            s.ui.get_mut::<CheckBox>(check).expect("a box").set_state((what % 2 == 0).into());
            s.ui.get_mut::<Progress>(bar).expect("a bar").set_value(Some(900 - 150 * what as u16));
            s.ui.get_mut::<Spy>(spies[1]).expect("a spy").0 += 0x20;
            s.frames("below");
            s.ui.set_enabled(check, false);
            s.wait(30, "disabled");
            s.ui.set_enabled(check, true);
            s.frames("enabled");
            if let Some(menu) = also {
                let r = s.ui.rect(menu);
                s.ui.pointer_move(r[0] + 5, r[3] - 10);
                s.frames("the menu below");
            }
            s.ui.activate(what % 2 == 1);
            s.frames("active");
            s.ui.close_layer(layer);
            s.frames("closed");
            if let Some(menu) = also {
                s.ui.close_layer(menu);
                s.frames("the other closed");
            }
        }
    });
}

/// In a menu, going from a command to another paints nothing of the window.
#[test]
fn what_is_covered_is_not_painted() {
    let mut seen = Vec::new();
    for (style, theme) in THEMES.iter().enumerate() {
        let mut s = Screen::new(style, 0, false, false);
        let root = s.ui.root();
        let paints = Rc::new(Cell::new(0));
        let below = s.ui.add(root, Spy(0xFF, paints.clone()));
        s.ui.set_grow(below, 1);
        let how = Layer { anchor: Anchor::At(20, 20), modal: false, light: true, takes_focus: true };
        let menu = s.ui.open_layer(Box::new(MenuPopup::new((0..9).map(|i| MenuEntry::new(i, "A command")).collect())), how, None);
        s.frames("open");
        let r: Rect = s.ui.rect(menu);
        let middle = |i: i32| (r[1] + r[3]) / 2 + i * s.ui.env.size(uui_core::Size::MenuItem);
        let at = [middle(0), middle(1)];
        s.ui.pointer_move(r[0] + 20, at[0]);
        s.paint();
        paints.set(0);
        s.ui.pointer_move(r[0] + 20, at[1]);
        s.paint();
        if paints.get() > 0 {
            seen.push(theme.id);
        }
    }
    assert!(seen.is_empty(), "painted below a menu: {seen:?}");
}
