// SPDX-License-Identifier: MPL-2.0

//! Geometry of the rows at every scale, their states, and how little is
//! painted for a change.

use std::cell::RefCell;
use std::rc::Rc;

use uui_controls::Icon;
use uui_core::shape::{Brush, contains, intersect, is_empty};
use uui_core::*;
use uui_lists::*;
use uui_render_soft::Pixels;
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, Shot, assert_partial_repaint, press, shot, shot_ui, ui};

type Drawn3 = (Part, Rect, State);

/// The plain theme, and a list of what was painted with it.
struct Spy(Plain, Rc<RefCell<Vec<Drawn3>>>);

impl Theme for Spy {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
        if !is_empty(intersect(r, t.clip())) {
            self.1.borrow_mut().push((part, r, s));
        }
        self.0.draw(t, part, r, s, colors)
    }
    fn content(&self, part: Part, r: Rect, s: State) -> Rect {
        self.0.content(part, r, s)
    }
    fn label(&self, part: Part, s: State, colors: &[ColorRef]) -> Label {
        self.0.label(part, s, colors)
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        self.0.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        self.0.metric(metric)
    }
    fn default_colors(&self) -> &[ColorRef] {
        self.0.default_colors()
    }
}

impl Style for Spy {
    fn draws(&self, part: Common) -> bool {
        self.0.draws(part)
    }
    fn name(&self) -> &'static str {
        "Spy"
    }
    fn tuning(&self) -> &Tuning {
        self.0.tuning()
    }
    fn tuning_mut(&mut self) -> &mut Tuning {
        self.0.tuning_mut()
    }
    fn own_corner(&self, corner: Corner) -> i32 {
        self.0.own_corner(corner)
    }
    fn own_text(&self, role: TextRole) -> TextStyle {
        self.0.own_text(role)
    }
    fn own_size(&self, size: Size) -> Option<i32> {
        self.0.own_size(size)
    }
    fn own_color(&self, role: ColorRole) -> Rgb {
        self.0.own_color(role)
    }
    fn caption(&self) -> CaptionShape {
        self.0.caption()
    }
}

/// One colour, to see what a list without a frame leaves alone.
struct Page;

const PAGE: Rgb = 0x00C0_FFC0;

impl Widget for Page {
    fn paint(&self, cx: &mut Paint<'_>) {
        uui_core::shape::fill_round(cx.target, cx.rect, uui_core::shape::Corners::NONE, Brush::Solid(PAGE), uui_core::shape::Smoothing::Hard);
    }
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
}

struct Screen {
    ui: Ui,
    id: NodeId,
    drawn: Rc<RefCell<Vec<Drawn3>>>,
    size: (i32, i32),
}

/// The plain theme with a press shown as a bar that grows from the point, and
/// goes 200 ms after the release.
struct Inked(Spy);
impl Theme for Inked {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
        self.0.0.draw(t, part, r, s, colors)
    }
    fn content(&self, part: Part, r: Rect, s: State) -> Rect {
        self.0.content(part, r, s)
    }
    fn label(&self, part: Part, s: State, colors: &[ColorRef]) -> Label {
        self.0.label(part, s, colors)
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        self.0.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        self.0.metric(metric)
    }
    fn default_colors(&self) -> &[ColorRef] {
        self.0.default_colors()
    }
}
impl Style for Inked {
    fn name(&self) -> &'static str {
        "Inked"
    }
    fn draws(&self, part: Common) -> bool {
        self.0.draws(part)
    }
    fn tuning(&self) -> &Tuning {
        self.0.tuning()
    }
    fn tuning_mut(&mut self) -> &mut Tuning {
        self.0.tuning_mut()
    }
    fn own_corner(&self, corner: Corner) -> i32 {
        self.0.own_corner(corner)
    }
    fn own_text(&self, role: TextRole) -> TextStyle {
        self.0.own_text(role)
    }
    fn own_size(&self, size: Size) -> Option<i32> {
        self.0.own_size(size)
    }
    fn own_color(&self, role: ColorRole) -> Rgb {
        self.0.own_color(role)
    }
    fn caption(&self) -> CaptionShape {
        self.0.caption()
    }
    fn takes_ink(&self, part: Part, _: State) -> bool {
        matches!(part, Part::Common(Common::ListRow | Common::ColumnHeader(_)))
    }
    fn ink_step(&self, _: Part, _: Rect, ink: &Ink) -> InkStep {
        if ink.left.is_some_and(|l| l >= 200) { InkStep::Done } else { InkStep::Moving }
    }
    fn draw_ink(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, inks: &[Ink]) {
        self.0.1.borrow_mut().push((part, r, s));
        self.draw(t, part, r, s, self.default_colors());
        for ink in inks {
            let (x, grown) = (ink.at.map_or(r[0], |a| a.0), ink.age as i32 / 8);
            t.fill(intersect([x - grown, r[1] + 2, x + grown, r[1] + 5], r), 0x00FF_0000);
        }
    }
}

/// The widget over the whole window, 10 pixels from its edges.
fn screen(widget: impl Widget, scale: Scale, tokens: &[(&str, i32)]) -> Screen {
    let drawn = Rc::<RefCell<Vec<Drawn3>>>::default();
    let size = (scale.px(260), scale.px(200));
    let mut ui = ui(Box::new(Spy(Plain::default(), drawn.clone())), Box::new(Plain::default()), size, Page);
    // without a clock no press is shown moving
    ui.tick(0);
    ui.set_scale(scale);
    for (name, v) in tokens {
        assert!(ui.set_token(name, Some(Value::Px(*v))), "{name}");
    }
    let holder = ui.add(ui.root(), Flex::column().pad(10));
    let id = ui.add(holder, widget);
    ui.focus_on(Some(id));
    ui.layout();
    Screen { ui, id, drawn, size }
}

impl Screen {
    /// Shows the presses.
    fn ink(&mut self) {
        self.ui.set_styles(Box::new(Inked(Spy(Plain::default(), self.drawn.clone()))), Box::new(Plain::default()));
    }

    /// Whether a press is being shown.
    fn shows_a_press(&mut self) -> bool {
        self.paint();
        self.ui.needs_paint()
    }

    /// Paints all of it; what the theme painted.
    fn paint(&mut self) -> Vec<Drawn3> {
        self.drawn.borrow_mut().clear();
        shot_ui(&mut self.ui, self.size);
        self.drawn.take()
    }

    fn rows(&mut self) -> Vec<Rect> {
        let is = |n: &&AccessNode| n.access.position.is_some() && matches!(n.access.role, Role::ListItem | Role::TreeItem | Role::Row);
        self.ui.access().iter().filter(is).map(|n| n.rect).collect()
    }

    /// Moves the pointer to the middle of a row.
    fn point(&mut self, row: usize) {
        let r = self.rows()[row];
        self.ui.pointer_move((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    }

    fn click(&mut self, row: usize) {
        self.point(row);
        let r = self.rows()[row];
        let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        self.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        self.ui.pointer_up(x, y);
    }

    /// Everything to be painted again is inside these rows, but for the margin
    /// of `EventCx::redraw_in`.
    fn assert_damage_in(&mut self, rows: &[usize]) {
        let rects = self.rows();
        let damage = self.ui.take_damage();
        assert!(!damage.is_empty() && damage.len() <= rows.len(), "{damage:?}");
        for d in damage {
            let (top, bottom) = (d[1] + 2, d[3] - 2);
            assert!(rows.iter().any(|r| top >= rects[*r][1] && top < rects[*r][3]), "{d:?} starts outside");
            assert!(rows.iter().any(|r| bottom > rects[*r][1] && bottom <= rects[*r][3]), "{d:?} ends outside");
            assert!(bottom - top <= rows.iter().map(|r| rects[*r][3] - rects[*r][1]).sum(), "{d:?} is higher than the rows");
        }
    }
}

fn of(drawn: &[Drawn3], part: Common) -> Vec<(Rect, State)> {
    drawn.iter().filter(|d| d.0 == Part::Common(part)).map(|d| (d.1, d.2)).collect()
}

fn list(n: usize, lines: usize) -> List {
    List::new((0..n).map(|i| {
        let item = ListItem::new(&format!("Item {i}")).trailing("9:41");
        match lines {
            1 => item,
            2 => item.secondary("second"),
            _ => item.secondary("second").tertiary(Some(Icon::Folder), "third"),
        }
    }))
}

fn table(n: usize) -> Table {
    let mut t = Table::new(vec![Column::new("Name", 90), Column::new("Size", 60).align(Align::End), Column::new("Kind", 50)]).resizable(true);
    t.set_rows((0..n).map(|i| vec![format!("Row {i}"), i.to_string(), "Text".into()]).collect());
    t
}

fn tree(n: u32) -> Tree {
    let branch = (2..n).fold(TreeNode::new(1, "Branch").expanded(true), |b, i| b.child(TreeNode::new(i, "Leaf").child(TreeNode::new(1_000_000 + i, "Deep"))));
    Tree::new(vec![TreeNode::new(0, "Root").expanded(true).child(branch)]).selected(1)
}

/// One of each, with `n` rows.
fn each(n: usize, f: impl Fn(&str, &mut dyn FnMut(Scale, &[(&str, i32)]) -> Screen)) {
    f("list", &mut |s, t| screen(list(n, 1), s, t));
    f("list of three lines", &mut |s, t| screen(list(n, 3).separators(), s, t));
    f("table", &mut |s, t| screen(table(n), s, t));
    f("tree", &mut |s, t| screen(tree(n as u32), s, t));
}

#[test]
fn a_row_starts_where_the_one_before_ends_at_every_scale() {
    for scale in SCALES {
        each(30, |name, make| {
            let mut s = make(scale, &[("uui.size.list-inset", 8)]);
            for _ in 0..2 {
                let rows = s.rows();
                assert!(rows.len() > 2, "{name}");
                assert!(rows.windows(2).all(|w| w[0][3] == w[1][1] && w[0][3] - w[0][1] == w[1][3] - w[1][1]), "{name} at {scale:?}: {rows:?}");
                let fills = of(&s.paint(), Common::ListRow);
                let inset = scale.px(8);
                for (fill, row) in fills.iter().zip(&rows) {
                    assert_eq!(fill.0, [row[0] + inset, row[1], row[2] - inset, row[3]], "{name} at {scale:?}");
                }
                assert_eq!(fills.len(), rows.len(), "{name}");
                s.ui.wheel(50, scale.px(100), 7);
            }
            assert_partial_repaint(&mut s.ui, s.size);
        });
    }
}

/// Away from the round corners of the frame the rows are painted without going around them, so each row and each
/// column of pixels alone is asked for here.
#[test]
fn what_is_painted_beside_the_corners_of_the_frame_is_the_same() {
    for scale in SCALES {
        for corner in [0, 3, 12] {
            each(30, |name, make| {
                let mut s = make(scale, &[("uui.corner.field", corner), ("uui.corner.menu", corner), ("uui.corner.card", corner)]);
                s.ui.wheel(50, scale.px(60), 7);
                let whole = shot_ui(&mut s.ui, s.size);
                let (w, h) = s.size;
                let mut lines = |clips: &mut dyn Iterator<Item = Rect>| shot(w, h, 0x00FF_00FF, |t| for clip in clips {
                    t.set_clip(clip);
                    s.ui.paint(t);
                });
                assert!(lines(&mut (0..h).map(|y| [0, y, w, y + 1])).pixels == whole.pixels, "{name}, rows, {corner} at {scale:?}");
                assert!(lines(&mut (0..w).map(|x| [x, 0, x + 1, h])).pixels == whole.pixels, "{name}, columns, {corner} at {scale:?}");
            });
        }
    }
}

#[test]
fn height_of_one_two_and_three_lines() {
    let height = |lines, tokens: &[(&str, i32)], scale| {
        let r = screen(list(3, lines), scale, tokens).rows()[0];
        r[3] - r[1]
    };
    // a row is 22 and a small line 16
    assert_eq!([1, 2, 3].map(|n| height(n, &[], Scale::ONE)), [22, 38, 54]);
    let own = [("uui.size.row-2", 48), ("uui.size.row-3", 62)];
    assert_eq!([1, 2, 3].map(|n| height(n, &own, Scale::ONE)), [22, 48, 62]);
    // each measure is converted by itself: 27.5, 20, 60 and 77.5
    let s = Scale::ratio(5, 4);
    assert_eq!([1, 2, 3].map(|n| height(n, &[], s)), [28, 48, 68]);
    assert_eq!([1, 2, 3].map(|n| height(n, &own, s)), [28, 60, 78]);

    let height = |widget: fn() -> Screen| {
        let r = widget().rows()[0];
        r[3] - r[1]
    };
    assert_eq!(height(|| screen(tree(4), Scale::ONE, &[("uui.size.tree-row", 19)])), 19);
    assert_eq!(height(|| screen(table(4), Scale::ONE, &[("uui.size.table-row", 21)])), 21);
}

/// Rows of the picture with something of another colour than `back`.
fn inked(shot: &Shot, x: core::ops::Range<i32>, y: core::ops::Range<i32>, back: Rgb) -> Vec<core::ops::Range<i32>> {
    let mut out: Vec<core::ops::Range<i32>> = Vec::new();
    for y in y.filter(|y| x.clone().any(|x| shot.at(x, *y) != back)) {
        match out.last_mut() {
            Some(r) if r.end == y => r.end += 1,
            _ => out.push(y..y + 1),
        }
    }
    out
}

#[test]
fn three_lines_are_in_the_middle_of_the_row() {
    let mut s = screen(list(1, 3).frameless(), Scale::ONE, &[("uui.size.row-3", 62)]);
    let r = s.rows()[0];
    let shot = shot_ui(&mut s.ui, s.size);
    let at = |v: i32| r[1] + v;
    // lines of 18, 16 and 16 from 6; capitals of 8, 7 and 7 in the middle of each
    let label = inked(&shot, r[0] + 30..r[0] + 34, r[1]..r[3], PAGE);
    assert_eq!(label, [at(11)..at(19), at(28)..at(35), at(44)..at(51)]);
    // the trailing text is on the first line only, against the end
    let end = r[2] - 8;
    assert_eq!(inked(&shot, end - 5..end, r[1]..r[3], PAGE).len(), 1);
    assert!(inked(&shot, end..r[2], r[1]..r[3], PAGE).is_empty());
}

#[test]
fn a_long_label_leaves_room_for_the_trailing_text() {
    let long = "a very long subject that does not fit in the width of this list at all";
    let mut s = screen(List::new([ListItem::new(long).strong().trailing("9:41")]).frameless(), Scale::ONE, &[]);
    let r = s.rows()[0];
    let shot = shot_ui(&mut s.ui, s.size);
    // four letters of 5, and the gap of 8 before them
    let from = r[2] - 8 - 20;
    assert!((from - 8..from).all(|x| (r[1]..r[3]).all(|y| shot.at(x, y) == PAGE)));
    assert!((r[1]..r[3]).any(|y| shot.at(from, y) != PAGE));
}

#[test]
fn without_a_frame_what_is_behind_shows() {
    let widgets: [fn() -> Screen; 3] =
        [|| screen(list(2, 1).frameless(), Scale::ONE, &[]), || screen(table(2).frameless(), Scale::ONE, &[]), || screen(tree(3).frameless(), Scale::ONE, &[])];
    for make in widgets {
        let mut s = make();
        let (r, shot) = (s.ui.rect(s.id), shot_ui(&mut s.ui, s.size));
        assert_eq!(shot.at(r[2] - 1, r[3] - 1), PAGE);
    }
}

#[test]
fn a_separator_is_not_beside_a_lit_row() {
    let lines = |s: &mut Screen| {
        let rows = s.rows();
        of(&s.paint(), Common::Divider).iter().map(|(d, _)| rows.iter().position(|r| r[3] == d[3]).expect("at the end of a row")).collect::<Vec<_>>()
    };
    for scale in SCALES {
        let mut s = screen(list(6, 1).separators(), scale, &[]);
        assert_eq!(lines(&mut s), [0, 1, 2, 3, 4], "none after the last");
        let line = of(&s.paint(), Common::Divider)[0].0;
        assert_eq!((line[0], line[3] - line[1]), (s.rows()[0][0] + scale.px(8), scale.stroke(1)), "from the start of the text");
        s.click(1);
        s.ui.pointer_leave();
        assert_eq!(lines(&mut s), [2, 3, 4]);
        s.point(4);
        assert_eq!(lines(&mut s), [2]);
    }
    let mut s = screen(list(6, 1), Scale::ONE, &[]);
    assert!(lines(&mut s).is_empty(), "only when asked");
}

#[test]
fn the_selection_is_emphasized_only_with_the_focus_in_an_active_window() {
    each(4, |name, make| {
        let mut s = make(Scale::ONE, &[]);
        s.click(1);
        s.ui.pointer_leave();
        let marked = |s: &mut Screen| {
            let rows = of(&s.paint(), Common::ListRow);
            assert!(rows.iter().all(|r| r.1.has(State::SELECTED) || !r.1.has(State::EMPHASIZED)), "{name}");
            assert_eq!(rows.iter().filter(|r| r.1.has(State::SELECTED)).count(), 1, "{name}");
            rows.iter().any(|r| r.1.has(State::EMPHASIZED))
        };
        assert!(marked(&mut s), "{name}");
        s.ui.activate(false);
        assert!(!marked(&mut s), "{name}: inactive window");
        s.ui.activate(true);
        s.ui.focus_on(None);
        assert!(!marked(&mut s), "{name}: without the focus");
        s.ui.focus_on(Some(s.id));
        assert!(marked(&mut s), "{name}");
        s.ui.set_enabled(s.id, false);
        assert!(!marked(&mut s), "{name}: disabled");
    });
}

#[test]
fn only_the_rows_involved_are_painted_again() {
    each(100, |name, make| {
        let mut s = make(Scale::ONE, &[]);
        s.point(0);
        s.paint();
        // no pixel changes: nothing to paint
        s.point(0);
        assert!(s.ui.take_damage().is_empty(), "{name}");
        s.point(2);
        s.assert_damage_in(&[0, 2]);
        s.click(2);
        s.paint();
        s.click(0);
        s.assert_damage_in(&[0, 2]);
        s.ui.pointer_leave();
        s.assert_damage_in(&[0]);
        press(&mut s.ui, Key::Down);
        s.paint();
        press(&mut s.ui, Key::Down);
        s.assert_damage_in(&[1, 2]);
    });
}

#[test]
fn a_hundred_thousand_rows_cost_what_a_hundred_do() {
    let costs = |n: usize| {
        let out = RefCell::new(Vec::new());
        each(n, |_, make| {
            let mut s = make(Scale::ONE, &[]);
            s.point(1);
            let whole = s.paint().len();
            s.point(0);
            let mut some = 0;
            for r in s.ui.take_damage() {
                s.drawn.borrow_mut().clear();
                shot(s.size.0, s.size.1, 0, |t| {
                    t.set_clip(r);
                    s.ui.paint(t);
                });
                some += of(&s.drawn.take(), Common::ListRow).len();
            }
            assert!(some <= 4, "{some} rows painted for a hover");
            out.borrow_mut().push((whole, some));
        });
        out.into_inner()
    };
    assert_eq!(costs(100), costs(100_000));
}

#[test]
fn marks_are_in_the_middle_of_their_row_at_every_scale() {
    for scale in SCALES {
        for row in [16, 17, 22, 40] {
            let mut s = screen(tree(5), scale, &[("uui.size.tree-row", row), ("uui.size.side-indent", 19)]);
            let rows = s.rows();
            let marks = of(&s.paint(), Common::TreeToggle);
            assert!(marks.len() >= 4);
            for ((m, _), q) in marks.iter().zip(&rows) {
                assert_eq!(m[1] + m[3], q[1] + q[3], "{scale:?} {row}");
            }
            // one level is one indent, whatever the height of the row
            assert_eq!(marks[1].0[0] - marks[0].0[0], scale.px(19));
        }
    }
}

#[test]
fn a_column_follows_the_pointer_at_every_scale() {
    for scale in SCALES {
        let mut s = screen(table(3), scale, &[]);
        let head = |s: &mut Screen, name: &str| s.ui.access().iter().find(|n| n.access.name == name).unwrap().rect;
        let r = head(&mut s, "Name");
        assert_eq!(r[2] - r[0], scale.px(90));
        let y = (r[1] + r[3]) / 2;
        s.ui.pointer_move(r[2] + scale.px(4), y);
        assert_eq!(s.ui.cursor(), Cursor::SizeHorizontal);
        s.ui.pointer_down(r[2], y, 1, Button::Main, Mods::default());
        s.ui.pointer_move(r[2] + 31, y);
        s.ui.pointer_up(r[2] + 31, y);
        // the width is kept in logical pixels
        let off = (head(&mut s, "Name")[2] - r[2] - 31).abs();
        assert!(off * 2 <= scale.px(1) + 1, "{off} at {scale:?}");
        assert_eq!(head(&mut s, "Name")[2], head(&mut s, "Size")[0]);
    }
}

#[test]
fn painting_the_damage_is_painting_everything() {
    let paint = |ui: &mut Ui, pixels: &mut Vec<u32>, size: (i32, i32), r: Rect| {
        let mut t = Pixels::new(pixels, size.0, size.1);
        t.set_clip(r);
        ui.paint(&mut t);
    };
    for scale in [Scale::ONE, Scale::ratio(3, 2)] {
        each(12, |name, make| {
            let mut s = make(scale, &[("uui.size.list-inset", 6)]);
            s.ink();
            let size = s.size;
            let mut kept = shot_ui(&mut s.ui, size).pixels;
            let mut seed = 0x9E37_79B9u32;
            let mut below = |n: i32| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                (seed % n as u32) as i32
            };
            const KEYS: [Key; 8] = [Key::Up, Key::Down, Key::Space, Key::Enter, Key::Left, Key::Right, Key::Home, Key::End];
            for n in 0..400 {
                let (x, y) = (below(size.0), below(size.1));
                let what = below(12);
                match what {
                    0..=4 => s.ui.pointer_move(x, y),
                    5 | 6 => s.ui.pointer_down(x, y, 1 + (what == 6) as u8, Button::Main, Mods { shift: x % 5 == 0, ..Mods::default() }),
                    7 | 8 => s.ui.pointer_up(x, y),
                    9 => _ = press(&mut s.ui, KEYS[below(8) as usize]),
                    10 => _ = s.ui.wheel(x, y, below(60) - 30),
                    _ => s.ui.pointer_leave(),
                }
                s.ui.tick(n * 40);
                for r in s.ui.take_damage() {
                    paint(&mut s.ui, &mut kept, size, r);
                }
                let whole = shot_ui(&mut s.ui, size).pixels;
                let wrong = (0..whole.len()).find(|p| whole[*p] != kept[*p]);
                assert_eq!(wrong.map(|p| (p as i32 % size.0, p as i32 / size.0)), None, "{name} at {scale:?}, step {n}: {what} at {x},{y}");
            }
        });
    }
}

#[test]
fn a_changed_tree_shows_the_change() {
    let mut s = screen(tree(4), Scale::ONE, &[]);
    let before = s.rows().len();
    s.ui.get_mut::<Tree>(s.id).unwrap().node_mut(1).unwrap().children.push(TreeNode::new(99, "New"));
    assert_eq!(s.rows().len(), before + 1);
    s.ui.get_mut::<Tree>(s.id).unwrap().select(Some(99));
    let chosen = s.ui.access().into_iter().find(|n| n.access.selected == Some(true)).unwrap();
    assert_eq!(chosen.access.name, "New");
    assert!(contains(s.ui.rect(s.id), chosen.rect[0], chosen.rect[1]));
}

#[test]
fn a_press_moves_over_its_row_when_only_some_rows_are_painted() {
    each(40, |name, make| {
        let mut s = make(Scale::ONE, &[]);
        s.ink();
        s.click(3);
        s.paint();
        // row 0 is painted again before row 1, and on its own
        s.point(0);
        s.ui.wheel(50, 100, 9);
        s.paint();
        let press_at = |s: &mut Screen, x: i32, y: i32| {
            s.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
            s.drawn.borrow_mut().clear();
            let damage = s.ui.take_damage();
            let size = s.size;
            for r in damage {
                shot(size.0, size.1, 0, |t| {
                    t.set_clip(r);
                    s.ui.paint(t);
                });
            }
            let drawn = s.drawn.take();
            s.ui.pointer_up(x, y);
            // its end, or it would still be shown with the next one
            s.ui.tick(s.ui.env.clock + 1000);
            s.paint();
            s.paint();
            assert_eq!(drawn.len(), 1, "{name}: {drawn:?}");
            assert!(contains(drawn[0].1, x, y), "{name}");
            drawn[0]
        };
        let r = s.rows()[1];
        assert_eq!(press_at(&mut s, 60, (r[1] + r[3]) / 2).0, Part::Common(Common::ListRow));
        if name == "table" {
            // a scrolled row goes on, hidden, under the header
            let y = s.rows()[0][1] + 2;
            assert!(matches!(press_at(&mut s, 60, y).0, Part::Common(Common::ColumnHeader(_))));
        }
    });
}

#[test]
fn only_what_acts_shows_a_press() {
    let mut table = table(3);
    table = table.sorted(0, true);
    let mut s = screen(table, Scale::ONE, &[]);
    s.ink();
    s.paint();
    let head = s.ui.access().iter().find(|n| n.access.name == "Size").unwrap().rect;
    let y = (head[1] + head[3]) / 2;
    let mut press = |x: i32, y: i32| {
        s.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        s.ui.pointer_up(x, y);
        let shows = s.shows_a_press();
        s.ui.tick(s.ui.env.clock + 1000);
        s.paint();
        shows
    };
    assert!(press((head[0] + head[2]) / 2, y));
    // the edge drags, and below the last row there is nothing
    assert!(!press(head[2], y));
    assert!(!press(head[0] + 5, 180));
}

#[test]
fn a_press_does_not_stay_when_its_row_scrolls_away() {
    each(40, |name, make| {
        for key in [None, Some(Key::End)] {
            let mut s = make(Scale::ONE, &[]);
            s.ink();
            s.click(1);
            assert!(s.shows_a_press(), "{name}");
            match key {
                None => assert!(s.ui.wheel(50, 100, 200)),
                Some(k) => assert!(press(&mut s.ui, k)),
            }
            assert!(!s.shows_a_press(), "{name} {key:?}");
        }
    });
}

#[test]
fn a_row_holds_its_letters() {
    for scale in SCALES {
        each(3, |name, make| {
            let mut s = make(scale, &[("uui.text.body.size", 28), ("uui.text.small.size", 24)]);
            let line = s.ui.env.line(TextRole::Body);
            assert!(line >= scale.px(28));
            for r in s.rows() {
                assert!(r[3] - r[1] >= line, "{name} at {scale:?}");
            }
        });
    }
    // a header too
    let mut s = screen(table(3), Scale::ONE, &[("uui.text.strong.size", 40)]);
    let r = s.ui.access().iter().find(|n| n.access.name == "Size").unwrap().rect;
    assert!(r[3] - r[1] >= 40);
}

#[test]
fn a_squeezed_table_stays_in_its_place() {
    for scale in [Scale::ONE, Scale::ratio(3, 2)] {
        for n in [0, 3, 40] {
            for side in 0..60 {
                for (w, h) in [(200, side), (side, 100), (side, side)] {
                    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (300, 200), Page);
                    ui.set_scale(scale);
                    let root = ui.root();
                    let holder = ui.add(root, Flex::column().pad(20).align(Align::Start));
                    let boxed = ui.add(holder, Flex::column().width(w).height(h));
                    let id = ui.add(boxed, table(n));
                    ui.set_grow(id, 1);
                    let s = shot_ui(&mut ui, (300, 200));
                    let r = ui.rect(id);
                    for y in 0..200 {
                        for x in 0..300 {
                            assert!(contains(r, x, y) || s.at(x, y) == PAGE, "{x},{y} outside of {r:?}, {n} rows at {scale:?}");
                        }
                    }
                    ui.wheel(r[0] + 3, r[1] + 3, 10);
                    press(&mut ui, Key::Down);
                }
            }
        }
    }
}

/// Left edge of the first letter and right edge of the last one in the rows.
fn ink_of(s: &mut Screen, q: Rect) -> (i32, i32) {
    let shot = shot_ui(&mut s.ui, s.size);
    let dark: Vec<i32> = (q[0]..q[2]).filter(|x| (q[1]..q[3]).any(|y| [0x20_20_20, 0x60_60_60].contains(&shot.at(*x, y)))).collect();
    (dark[0], dark[dark.len() - 1] + 1)
}

#[test]
fn what_is_in_a_row_keeps_its_own_distance_to_the_sides() {
    for scale in SCALES {
        for pad in [5, 16] {
            let tokens = [("uui.size.row-pad", pad), ("uui.size.gap", 3), ("uui.size.list-inset", 4)];
            let list = List::new([uui_controls::ListItem::new("Name").trailing("9 kB")]);
            let table = Table::new(vec![Column::new("A", 60), Column::new("B", 60).align(Align::End)]).row(["one", "two"]);
            for mut s in [screen(list, scale, &tokens), screen(table, scale, &tokens)] {
                let q = s.rows()[0];
                let (ink, away) = (ink_of(&mut s, q), scale.px(4) + scale.px(pad));
                assert_eq!(ink.0, q[0] + away, "{scale:?}");
                // the block of a letter ends one pixel before its advance
                assert!((q[2] - away - ink.1).abs() <= 1, "{scale:?}: {ink:?} in {q:?}");
            }
        }
    }
}

#[test]
fn a_framed_list_is_off_its_frame_at_the_top_too() {
    for scale in SCALES {
        for inset in [0, 8] {
            let tokens = [("uui.size.list-inset", inset)];
            let kinds = [(screen(list(20, 1), scale, &tokens), 0), (screen(tree(20), scale, &tokens), 0), (screen(table(20), scale, &tokens), 1)];
            for (mut s, header) in kinds {
                let r = s.ui.rect(s.id);
                let line = s.ui.env.stroke(1);
                let above = r[1] + line + header * s.ui.env.row(Size::ColumnHeader, s.ui.env.style.header_text());
                assert_eq!(s.rows()[0][1], above + scale.px(inset) / 2, "{scale:?}");
                s.ui.focus_on(Some(s.id));
                press(&mut s.ui, Key::End);
                let last = *s.rows().last().unwrap();
                assert_eq!(last[3], r[3] - line - scale.px(inset) / 2, "{scale:?}");
            }
            let mut s = screen(list(20, 1).frameless(), scale, &tokens);
            assert_eq!(s.rows()[0][1], s.ui.rect(s.id)[1], "nothing around it");
        }
    }
}

#[test]
fn the_last_header_is_told_to_the_theme() {
    let places = |rows| {
        let mut s = screen(table(rows), Scale::ONE, &[]);
        let drawn = s.paint();
        drawn.iter().filter_map(|d| if let Part::Common(Common::ColumnHeader(p)) = d.0 { Some(p) } else { None }).collect::<Vec<Place>>()
    };
    let (few, many) = (places(2), places(200));
    assert!(few[..few.len() - 1].iter().all(|p| !p.is_last()) && few[few.len() - 1].is_last());
    // the header goes on over the scroll bar
    assert_eq!(many.len(), few.len() + 1);
    assert!(many[..few.len()].iter().all(|p| !p.is_last()) && many[few.len()].is_last());
}

#[test]
fn the_first_fold_mark_leaves_room_for_the_mark_of_the_selection() {
    for scale in SCALES {
        for (indent, pad) in [(16, 8), (24, 16), (19, 6)] {
            let tokens = [("uui.size.side-indent", indent), ("uui.size.row-pad", pad)];
            let mut s = screen(tree(3), scale, &tokens);
            let mark = of(&s.paint(), Common::TreeToggle)[0].0;
            let row = s.rows()[0];
            // a mark is about half an icon wide
            let start = (mark[0] + mark[2]) / 2 - scale.px(16) / 4;
            assert!((start - row[0] - scale.px(pad)).abs() <= 2, "{scale:?}: {start} in {row:?}");
        }
    }
}

/// Headers, rows and scroll bars stay off the round corners of the frame: the
/// theme's own pixels are there, as with nothing inside.
#[test]
fn what_is_inside_follows_the_corners_of_the_frame() {
    let round = [("uui.corner.field", 8), ("uui.size.list-inset", 0)];
    let frame = |s: &mut Screen| {
        let r = s.ui.rect(s.id);
        let shot = shot_ui(&mut s.ui, s.size);
        // what the inside of a curve of 8 leaves out for sure
        let near = [(0, 0), (1, 1), (2, 1), (1, 2), (3, 1), (1, 3)];
        near.map(|(x, y)| [(r[0] + x, r[1] + y), (r[2] - 1 - x, r[1] + y), (r[0] + x, r[3] - 1 - y), (r[2] - 1 - x, r[3] - 1 - y)].map(|(x, y)| shot.at(x, y)))
    };
    let empty = frame(&mut screen(list(0, 1), Scale::ONE, &round));
    for (name, mut s) in [("list", screen(list(200, 1), Scale::ONE, &round)), ("table", screen(table(200), Scale::ONE, &round)), ("tree", screen(tree(200), Scale::ONE, &round))] {
        s.ui.focus_on(None);
        assert_eq!(frame(&mut s), empty, "{name}");
    }
}

/// The rows of a list go along with their pixels: what is painted is what came in, the bar
/// and the rows that changed, by any way of scrolling.
#[test]
fn a_list_that_scrolls_moves_its_rows() {
    let size = (300, 400);
    let mut tree = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, List::new((0..200).map(|i| ListItem::new(&format!("Row {i}")))).separators().selected(2));
    let (mut slides, mut damage) = (Vec::new(), Vec::new());
    let mut pixels = vec![0u32; (size.0 * size.1) as usize];
    let mut show = |ui: &mut Ui| {
        ui.take_slides(1, &mut slides, &mut damage);
        for s in &slides {
            uui_render_soft::slide(&mut pixels, size.0 as usize, s.from(), s.dx, s.dy);
        }
        for r in &damage {
            let mut t = Pixels::new(&mut pixels, size.0, size.1);
            t.set_clip(*r);
            t.fill(*r, 0xFFFFFF);
            ui.paint(&mut t);
        }
        assert!(shot(size.0, size.1, 0xFFFFFF, |t| ui.paint(t)).pixels == pixels, "after {slides:?}");
        (slides.iter().map(|s| s.dy).sum::<i32>(), damage.iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum::<i32>())
    };
    show(&mut tree);
    let root = tree.root();
    let bar = tree.env.size(Size::ScrollBar);
    let right = tree.rect(root)[2] - bar / 2 - 1;
    let most = size.0 * size.1 / 2;
    tree.wheel(50, 100, 48);
    let (by, painted) = show(&mut tree);
    assert!(by == -48 && painted < most, "wheel {by} {painted}");
    // the end of the bar, and a drag of its thumb
    tree.pointer_down(right, size.1 - 5, 1, Button::Main, Mods::default());
    tree.pointer_up(right, size.1 - 5);
    show(&mut tree);
    press(&mut tree, Key::Home);
    show(&mut tree);
    tree.pointer_down(right, 20, 1, Button::Main, Mods::default());
    show(&mut tree);
    tree.pointer_move(right, 23);
    let (by, painted) = show(&mut tree);
    assert!(by < 0 && painted < most, "drag {by} {painted}");
    tree.pointer_up(right, 23);
    show(&mut tree);
    // the keyboard brings the row with the focus into view
    tree.focus_on(Some(root));
    press(&mut tree, Key::Home);
    show(&mut tree);
    let steps: Vec<_> = (0..40).map(|_| { press(&mut tree, Key::Down); show(&mut tree) }).collect();
    assert!(steps.iter().any(|(by, _)| *by < 0) && steps.iter().all(|(_, painted)| *painted < most), "{steps:?}");
}
