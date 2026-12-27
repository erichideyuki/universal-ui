// SPDX-License-Identifier: MPL-2.0

//! What a list, a table and a tree cost to paint, in every theme and both directions: the background once, and for a
//! step of the wheel the rows that came in and the thumb.

use uui_controls::ListItem;
use uui_core::shape::{Brush, Shape, intersect, is_empty};
use uui_core::{Common, Direction, Env, Flex, Motion, Part, Rect, Rgb, State, Target, Ui};
use uui_docs::{Choice, THEMES, make};
use uui_grid::{CellValue, Grid, GridColumn};
use uui_lists::{Column, List, Table, Tree, TreeNode};
use uui_render_soft::Pixels;
use uui_scene::{Axis, Image, Mask, Pattern8};
use uui_text_web::WebText;

const SIZE: (i32, i32) = (420, 420);
const ALL: i32 = SIZE.0 * SIZE.1;

fn area(r: Rect) -> i32 {
    if is_empty(r) { 0 } else { (r[2] - r[0]) * (r[3] - r[1]) }
}

/// Counts the pixels that are filled with something opaque.
struct Fills(Rect, i32);

impl Target for Fills {
    fn bounds(&self) -> Rect {
        [0, 0, SIZE.0, SIZE.1]
    }
    fn clip(&self) -> Rect {
        self.0
    }
    fn set_clip(&mut self, clip: Rect) {
        self.0 = intersect(clip, self.bounds());
    }
    fn fill(&mut self, r: Rect, _: Rgb) {
        self.1 += area(intersect(r, self.0));
    }
    fn pattern(&mut self, _: Rect, _: &Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {}
    fn invert(&mut self, _: Rect) {}
    fn mask(&mut self, _: i32, _: i32, _: &Mask<'_>, _: Rgb) {}
    fn image(&mut self, _: i32, _: i32, _: &Image<'_>) {}
    fn gradient(&mut self, r: Rect, from: Rgb, _: Rgb, _: Axis) {
        self.fill(r, from);
    }
    fn shape(&mut self, shape: &Shape) -> bool {
        if let Shape::Fill(r, _, Brush::Solid(color), _) = *shape {
            self.fill(r, color);
        }
        true
    }
}

fn screen(style: usize, what: usize, rtl: bool) -> Ui {
    let (s, f) = make(&Choice { style, frame: style, ..Choice::default() });
    let mut ui = Ui::new(Env::new(s, f, Box::<WebText>::default()), Flex::column());
    ui.set_motion(Motion::Off);
    ui.set_direction(if rtl { Direction::Rtl } else { Direction::Ltr });
    let (root, name) = (ui.root(), |i: usize| format!("Row {i}"));
    let one = match what {
        0 => ui.add(root, List::new((0..200).map(|i| ListItem::new(&name(i))))),
        1 => ui.add(root, (0..200).fold(Table::new(vec![Column::new("Name", 200), Column::new("Size", 100)]), |t, i| t.row([name(i), i.to_string()]))),
        2 => ui.add(root, Grid::new(vec![GridColumn::new("Name").width(200), GridColumn::new("Size").width(100)], (0..200).map(|i| vec![CellValue::from(name(i)), CellValue::from(i as i32)]).collect::<Vec<_>>())),
        _ => ui.add(root, Tree::new((0..200).map(|i| TreeNode::new(i as u32, &name(i))).collect())),
    };
    ui.set_grow(one, 1);
    ui.resize(SIZE.0, SIZE.1);
    ui
}

/// Paints what changed over the image of before; how many pixels and rectangles that is.
fn paint(ui: &mut Ui, image: &mut [u32]) -> (i32, usize) {
    let (mut slides, mut damage) = (Vec::new(), Vec::new());
    ui.take_slides(1, &mut slides, &mut damage);
    for s in &slides {
        uui_render_soft::slide(image, SIZE.0 as usize, s.from(), s.dx, s.dy);
    }
    for r in &damage {
        let mut t = Pixels::new(image, SIZE.0, SIZE.1);
        t.set_clip(*r);
        t.fill(*r, 0);
        ui.paint(&mut t);
    }
    (damage.iter().map(|r| area(*r)).sum(), damage.len())
}

#[test]
fn the_background_is_painted_once_and_a_step_paints_what_came_in() {
    for (theme, what) in (0..THEMES.len()).flat_map(|t| (0..4).map(move |w| (t, w))) {
        for rtl in [false, true] {
            let mut ui = screen(theme, what, rtl);
            let id = format!("{} {what}, rtl {rtl}", THEMES[theme].id);
            ui.take_damage();
            let mut fills = Fills([0, 0, SIZE.0, SIZE.1], 0);
            ui.paint(&mut fills);
            assert!(fills.1 < ALL * 3 / 2, "{id}: filled {} of {ALL}", fills.1);

            let mut image = vec![0; ALL as usize];
            ui.paint(&mut Pixels::new(&mut image, SIZE.0, SIZE.1));
            ui.pointer_move(150, 200);
            paint(&mut ui, &mut image);
            for turn in [48, 48, -48, 7, 300] {
                assert!(ui.wheel(150, 200, turn), "{id}");
                let (pixels, parts) = paint(&mut ui, &mut image);
                let mut whole = vec![0; ALL as usize];
                ui.paint(&mut Pixels::new(&mut whole, SIZE.0, SIZE.1));
                assert!(whole == image, "{id}: after {turn}");
                if !ui.env.style.lights_rows() {
                    // the rows that came in and the thumb, twice when it went far; a jump of nearly all of it moves nothing
                    assert!(turn == 300 || parts <= 3 && pixels < (turn.abs() + 8) * SIZE.0 + 4000, "{id}: {pixels} in {parts} for {turn}");
                }
            }
        }
    }
}

/// A theme that says its rows do not light up draws them the same with the pointer over them.
#[test]
fn a_theme_tells_whether_its_rows_light_up() {
    let part = Part::Common(Common::ListRow);
    for (theme, info) in THEMES.iter().enumerate() {
        let (style, _) = make(&Choice { style: theme, frame: theme, ..Choice::default() });
        let look = |state: State| {
            let mut image = vec![0x00FF_FFFF; 200 * 40];
            style.draw(&mut Pixels::new(&mut image, 200, 40), part, [10, 10, 190, 30], state, style.default_colors());
            (image, style.label(part, state, style.default_colors()).color)
        };
        let bits = [State::ACTIVE, State::SELECTED, State::EMPHASIZED, State::FOCUSED, State::DISABLED];
        let lights = (0..1 << bits.len()).any(|n| {
            let state = bits.iter().enumerate().fold(State::NONE, |s, (i, b)| s.when(n >> i & 1 != 0, *b));
            look(state) != look(state.with(State::HOT))
        });
        assert_eq!(lights, style.lights_rows(), "{}", info.id);
    }
}
