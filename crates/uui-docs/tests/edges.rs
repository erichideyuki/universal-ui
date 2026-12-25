// SPDX-License-Identifier: MPL-2.0

//! What a random walk over many trees found at the edges: components with less room than they want, a part wider than what
//! shows of it, and a layer that closes while it is pressed. A paint of what changed gives the image of a whole one.

use uui_controls::{Button as Command, Icon, ListItem, Switch};
use uui_core::{Button, ColorRole, Env, Flex, Key, Mods, NodeId, Rect, Scale, Scroll, Slide, Style, Ui};
use uui_docs::{Choice, THEMES, make};
use uui_lists::{Column, List, Table, Tree, TreeNode};
use uui_navigation::{NavItem, SideBar, TaskGroup, TaskItem, TaskPane};
use uui_overlays::Snackbar;
use uui_render_soft::{Bands, slide};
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
