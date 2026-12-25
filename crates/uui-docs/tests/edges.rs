// SPDX-License-Identifier: MPL-2.0

//! What a random walk over many trees found at the edges: components with less room than they want, a part wider than what
//! shows of it, and a layer that closes while it is pressed. A paint of what changed gives the image of a whole one.

use uui_controls::{Button as Command, CheckBox, Icon, Label, ListItem, Switch};
use uui_core::{Button, ColorRole, Env, Flex, Key, Mods, NodeId, Rect, Scale, Scroll, Slide, Style, Target, Ui, Value};
use uui_docs::{Choice, THEMES, make};
use uui_lists::{Column, List, Table, Tree, TreeNode};
use uui_navigation::{NavItem, SideBar, TaskGroup, TaskItem, TaskPane};
use uui_overlays::Snackbar;
use uui_render_soft::{Bands, Pixels, slide};
use uui_surfaces::{Expander, GroupBox};
use uui_testkit::Lively;

fn themes() -> impl Iterator<Item = (&'static str, Box<dyn Style>)> {
    let page = (0..THEMES.len()).map(|t| (THEMES[t].id, make(&Choice { style: t, frame: t, ..Choice::default() }).0));
    page.chain([("lively", Box::new(Lively::default()) as Box<dyn Style>)])
}

fn theme(id: &str) -> Box<dyn Style> {
    themes().find(|t| t.0 == id).unwrap().1
}

struct Window {
    ui: Ui,
    size: (i32, i32),
    pixels: Vec<u32>,
    bands: Bands<u32>,
    slides: Vec<Slide>,
    changed: Vec<Rect>,
}

impl Window {
    fn new(style: Box<dyn Style>, scale: Scale, size: (i32, i32), root: Flex, build: impl FnOnce(&mut Ui, NodeId)) -> Window {
        // the frame theme is not seen here
        let mut ui = Ui::new(Env::new(style, theme("w9x"), Box::<uui_text_web::WebText>::default()), root);
        ui.set_scale(scale);
        let root = ui.root();
        build(&mut ui, root);
        ui.resize(size.0, size.1);
        Window { ui, size, pixels: vec![0; (size.0 * size.1) as usize], bands: Bands::new(), slides: Vec::new(), changed: Vec::new() }
    }

    fn paint(&mut self) {
        self.ui.take_slides(1, &mut self.slides, &mut self.changed);
        for s in &self.slides {
            slide(&mut self.pixels, self.size.0 as usize, s.from(), s.dx, s.dy);
        }
        self.paint_changed();
    }

    fn paint_changed(&mut self) {
        let (ui, pixels, width) = (&mut self.ui, &mut self.pixels, self.size.0);
        let back = ui.env.style.color(ColorRole::Window);
        self.bands.paint(self.size, &self.changed, back, |t| ui.paint(t), |r, strip, stride| {
            for (y, row) in (r[1]..).zip(strip.chunks(stride)) {
                pixels[(y * width + r[0]) as usize..][..row.len()].copy_from_slice(row);
            }
        });
    }

    /// How many pixels a whole paint changes after one of what changed.
    fn wrong(&mut self) -> usize {
        self.paint();
        self.paint();
        let part = self.pixels.clone();
        self.ui.relayout();
        self.paint();
        part.iter().zip(&self.pixels).filter(|(a, b)| a != b).count()
    }
}

impl Window {
    /// The first clip whose paint is not what a whole one has there.
    fn differs(&mut self, clips: impl Iterator<Item = Rect>) -> Option<Rect> {
        let (w, h) = self.size;
        let back = self.ui.env.style.color(ColorRole::Window);
        let mut paint = |pixels: &mut Vec<u32>, clip: Rect| {
            let mut t = Pixels::new(pixels, w, h);
            t.set_clip(clip);
            t.fill(clip, back);
            self.ui.paint(&mut t);
        };
        let mut whole = vec![0; (w * h) as usize];
        paint(&mut whole, [0, 0, w, h]);
        clips.into_iter().find(|clip| {
            let mut part = whole.clone();
            paint(&mut part, *clip);
            part != whole
        })
    }
}

/// The body of an expander on its way is drawn up under the round corners of its header.
#[test]
fn a_header_painted_alone_has_the_body_under_its_corners() {
    let mut wrong = Vec::new();
    for (id, _) in themes() {
        for scale in [Scale::ONE, Scale::ratio(3, 2), Scale::ratio(2, 1)] {
            let mut w = Window::new(theme(id), scale, (scale.px(260), scale.px(160)), Flex::column().pad(8), |ui, root| {
                let e = ui.add(root, Expander::new("Expander"));
                ui.add(e, CheckBox::new("In"));
            });
            w.ui.set_system_motion(true);
            w.ui.tick(1000);
            w.paint();
            let r = w.ui.rect(w.ui.children(w.ui.root())[0]);
            for turn in 0..2 {
                w.ui.pointer_down(r[0] + 20, r[1] + 10, 1, Button::Main, Mods::default());
                w.ui.pointer_up(r[0] + 20, r[1] + 10);
                for clock in (0..320).step_by(40) {
                    w.ui.tick(1000 + turn * 2000 + clock);
                    w.paint();
                    let width = w.size.0;
                    if let Some(clip) = w.differs((r[3] - scale.px(20)..=r[3]).map(|y| [0, 0, width, y])) {
                        wrong.push(format!("{id} at {scale:?}, {turn}, {clock}: {clip:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What has less room than it needs may draw past it: a column of pixels painted alone has the same.
#[test]
fn what_is_squeezed_is_the_same_column_by_column() {
    let mut wrong = Vec::new();
    for (id, _) in themes() {
        for scale in [Scale::ONE, Scale::ratio(3, 1)] {
            for width in (scale.px(1)..30).chain([40]) {
                let size = (scale.px(20) + width, scale.px(200));
                let mut w = Window::new(theme(id), scale, size, Flex::column().pad(10), |ui, root| {
                    ui.add(root, Command::new("Go"));
                    // in less, the box of a check goes farther than its reach tells in some themes: known, and not looked at here
                    if width >= scale.px(10) {
                        ui.add(root, CheckBox::new("On"));
                        ui.add(root, Switch::new("On"));
                    }
                    let group = ui.add(root, GroupBox::new("Group"));
                    ui.add(group, Label::new("In"));
                });
                w.ui.set_system_motion(false);
                w.paint();
                let columns = (0..size.0).map(|x| [x, 0, x + 1, size.1]);
                if let Some(clip) = w.differs(columns.chain((0..size.1).map(|y| [0, y, size.0, size.1]))) {
                    wrong.push(format!("{id} at {scale:?}, {width}: {clip:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The bar is not painted at all when what is painted is beside it, so it may not go out of its place: arrows would, in one too
/// thin for them.
#[test]
fn a_bar_stays_in_its_place() {
    let mut wrong = Vec::new();
    for (id, _) in themes() {
        for thick in 1..20 {
            let mut w = Window::new(theme(id), Scale::ONE, (80, 90), Flex::column().pad(8), |ui, root| {
                assert!(ui.set_token("uui.size.scroll-bar", Some(Value::Px(thick))));
                let list = ui.add(root, List::new((0..40).map(|i| ListItem::new(&format!("Row {i}")))));
                ui.set_grow(list, 1);
            });
            w.ui.set_system_motion(false);
            w.paint();
            if let Some(clip) = w.differs((0..80).flat_map(|x| [[x, 0, x + 1, 90], [0, 0, x + 1, 90]])) {
                wrong.push(format!("{id}, {thick} thick: {clip:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What the bar shows of the pointer comes little by little from when it changed, also when it was not painted then.
#[test]
fn a_bar_out_of_the_paint_keeps_its_state() {
    let run = |first: Rect| {
        let mut w = Window::new(theme("winui"), Scale::ONE, (80, 90), Flex::column().pad(8), |ui, root| {
            let list = ui.add(root, List::new((0..40).map(|i| ListItem::new(&format!("Row {i}")))));
            ui.set_grow(list, 1);
        });
        w.ui.set_system_motion(true);
        w.ui.tick(1000);
        w.paint();
        w.ui.pointer_move(68, 45);
        w.ui.take_damage();
        for (clock, clip) in [(1016, first), (1500, [0, 0, 80, 90])] {
            w.ui.tick(clock);
            w.changed = vec![clip];
            w.paint_changed();
        }
        let now = w.pixels.clone();
        w.ui.tick(3000);
        w.paint();
        assert!(w.pixels != now, "it is not on its way");
        now
    };
    assert!(run([0, 0, 40, 90]) == run([0, 0, 80, 90]));
}

/// The frame of a group stays in the group where it is painted without the title too: the tree would take what goes
/// farther than before as something to paint again.
#[test]
fn what_changes_in_a_group_is_painted_once() {
    for (id, style) in themes() {
        let mut w = Window::new(style, Scale::ONE, (200, 160), Flex::column().pad(20), |ui, root| {
            let group = ui.add(root, GroupBox::new("Group"));
            ui.add(group, CheckBox::new("On"));
        });
        w.ui.set_system_motion(false);
        w.paint();
        assert!(!w.ui.needs_paint(), "{id}");
        w.changed = vec![[0, 60, 200, 160]];
        w.paint_changed();
        assert!(!w.ui.needs_paint(), "{id}, after a part of it");
    }
}

/// The row of a table is as wide as its columns: what is beside the table is no part of the press.
#[test]
fn a_press_goes_on_when_what_is_beside_it_is_painted_too() {
    let mut w = Window::new(theme("material"), Scale::ONE, (400, 200), Flex::row(), |ui, root| {
        let narrow = ui.add(root, Flex::column().width(200));
        let columns = (0..5).map(|_| Column::new("Name", 100)).collect();
        let table = (0..3).fold(Table::new(columns), |t, i| t.row((0..5).map(|k| format!("{i} {k}"))));
        ui.add(narrow, table);
    });
    w.ui.tick(100);
    w.paint();
    let table = w.ui.rect(w.ui.children(w.ui.children(w.ui.root())[0])[0]);
    assert!(table[2] < 300);
    w.ui.pointer_down(60, 80, 1, Button::Main, Mods::default());
    w.paint();
    for clock in [116, 132] {
        w.ui.tick(clock);
        assert!(w.ui.needs_paint(), "the press stopped at {clock}");
        // it asks for nothing outside the table
        w.ui.take_damage_in(&mut w.changed);
        let spill = w.ui.env.spill();
        assert!(!w.changed.is_empty() && w.changed.iter().all(|r| r[2] <= table[2] + spill), "{:?}", w.changed);
        w.changed = vec![[0, 0, 300, 200], [300, 0, 400, 200]];
        w.paint_changed();
    }
    w.ui.pointer_up(60, 80);
    for clock in (148..3000).step_by(16) {
        w.ui.tick(clock);
        w.paint();
    }
    assert!(!w.ui.needs_paint(), "it never ends");
    assert_eq!(w.wrong(), 0);
}

#[test]
fn a_branch_opens_in_a_tree_shorter_than_its_border() {
    for high in 1..12 {
        let mut w = Window::new(theme("material"), Scale::ratio(3, 1), (300, high), Flex::column(), |ui, root| {
            let tree = ui.add(root, Tree::new(vec![TreeNode::new(1, "One").child(TreeNode::new(2, "Two"))]));
            ui.focus_on(Some(tree));
        });
        w.ui.tick(100);
        w.paint();
        for key in [Key::Home, Key::Right, Key::Left] {
            w.ui.key(key, Mods::default());
            w.ui.tick(116);
            w.paint();
        }
    }
}

/// The button under the pointer could not light up while another was held.
#[test]
fn what_is_under_the_pointer_lights_up_when_the_layer_that_was_held_closes() {
    for (id, style) in themes() {
        let mut w = Window::new(style, Scale::ONE, (420, 260), Flex::column().pad(20), |ui, root| {
            ui.add(root, Command::new("In the window"));
        });
        w.ui.set_system_motion(false);
        let bar = Snackbar::new("A message").action(7, "Undo").show(&mut w.ui);
        w.ui.tick(100);
        w.paint();
        let undo = w.ui.tab_order().into_iter().chain(w.ui.children(bar).to_vec()).find(|n| w.ui.get::<Command>(*n).is_some_and(|b| b.text() == "Undo"));
        let r = undo.map_or(w.ui.rect(bar), |n| w.ui.rect(n));
        // where the bar takes a press
        let y = (r[1] + r[3]) / 2;
        w.ui.pointer_down(r[2] - 60, y, 1, Button::Main, Mods::default());
        let button = w.ui.rect(w.ui.children(w.ui.root())[0]);
        w.ui.pointer_move(button[0] + 10, button[1] + 10);
        w.paint();
        w.ui.close_layer(bar);
        assert_eq!(w.wrong(), 0, "{id}");
    }
}

/// Icons go past the end of a row that is narrower than they are.
#[test]
fn what_is_narrower_than_its_icons_scrolls_as_a_whole_paint() {
    let mut wrong = Vec::new();
    for sort in 0..5 {
        for (id, _) in themes() {
            for width in [30, 60, 100, 143, 200] {
                for scale in [Scale::ONE, Scale::ratio(3, 2), Scale::ratio(3, 1)] {
                    let mut w = Window::new(theme(id), scale, (width, 200), Flex::column(), |ui, root| {
                        let group = |i: u32| TaskGroup::new("Tasks", (0..5).map(|k| TaskItem::new(i * 10 + k, "Do").icon(Icon::Folder)).collect());
                        let node = match sort {
                            0 => ui.add(root, TaskPane::new("Tasks", (0..4).map(group).collect())),
                            1 => ui.add(root, SideBar::new("Places", (0..20).map(|i| NavItem::new(Icon::Folder, &format!("Place {i}"))).collect()).expanded()),
                            2 => ui.add(root, List::new((0..40).map(|i| ListItem::new(&format!("Place {i}")).icon(Icon::Folder)))),
                            3 => {
                                // each one in the other
                                let node = |i: u32| TreeNode::new(i, "Place").icon(Icon::Folder).expanded(true);
                                let one = (0..30).rev().fold(node(30), |inner, i| node(i).child(inner));
                                ui.add(root, Tree::new((31..50).map(node).chain([one]).chain((50..70).map(node)).collect()))
                            }
                            _ => {
                                let scroll = ui.add(root, Scroll::new());
                                let all = ui.add(scroll, Flex::column().gap(8));
                                (0..12).for_each(|_| _ = ui.add(all, Switch::new("Switch")));
                                scroll
                            }
                        };
                        ui.set_grow(node, 1);
                    });
                    w.ui.set_system_motion(false);
                    w.ui.tick(100);
                    w.paint();
                    for dy in [1, 24, -7, 200, 30, 48, 48] {
                        w.ui.wheel(5, 100, dy);
                        let n = w.wrong();
                        if n > 0 {
                            wrong.push(format!("{sort} in {id}, {width} at {scale:?}: {n}"));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The line between two rows is where it would be when it is out of the window.
#[test]
fn the_lines_between_rows_scroll_out_as_they_are() {
    for (id, style) in themes() {
        let mut w = Window::new(style, Scale::ONE, (200, 150), Flex::column(), |ui, root| {
            let scroll = ui.add(root, Scroll::new());
            ui.set_grow(scroll, 1);
            let all = ui.add(scroll, Flex::column());
            ui.add(all, List::new((0..20).map(|i| uui_controls::ListItem::new(&format!("Row {i}")))).frameless().separators().visible_rows(20));
        });
        w.ui.set_system_motion(false);
        w.ui.tick(100);
        w.paint();
        for i in 0..60 {
            // over the bar, which is of the outer area
            w.ui.wheel(100, 100, 1);
            assert_eq!(w.wrong(), 0, "{id} at {i}");
        }
    }
}

/// A few presses are shown at a time. One under the rows, where nothing is painted for it, is not one of them.
#[test]
fn presses_that_show_nowhere_leave_the_others() {
    let mut w = Window::new(theme("material"), Scale::ONE, (300, 300), Flex::column(), |ui, root| {
        let id = ui.add(root, Tree::new(vec![TreeNode::new(1, "One"), TreeNode::new(2, "Two")]));
        ui.set_grow(id, 1);
    });
    w.ui.set_system_motion(true);
    let press = |w: &mut Window, clock: u32, y: i32| {
        w.ui.tick(clock);
        w.ui.pointer_down(150, y, 1, Button::Main, Mods::default());
        w.ui.pointer_up(150, y);
        w.paint();
    };
    press(&mut w, 1000, 24);
    for i in 1..=8 {
        press(&mut w, 1000 + i * 10, 280);
    }
    w.ui.tick(1100);
    w.paint();
    // the disc has not come to the end of the row
    let row = |w: &Window| w.pixels[24 * 300 + 20..][..260].to_vec();
    let now = row(&w);
    assert!(now[130] != now[255], "the press of the first row is gone");
}
