// SPDX-License-Identifier: MPL-2.0

//! What opens over the window in WinUI: its surface shows what is below it, a list opens with its value over the box, and what is in a menu
//! comes along with its edge.

use uui_core::{Anchor, Common, Direction, Env, Extent, Flex, Layer, Measure, Paint, Part, Rect, Rgb, State, Target, Ui, Value, Widget, upright};
use uui_docs::{Choice, THEMES, make};
use uui_overlays::PopupList;
use uui_render_soft::Pixels;
use uui_scene::{Mask, MaskDepth};
use uui_testkit::{Shot, shot_ui};
use uui_text_web::WebText;

const SIZE: Extent = (460, 420);
const BOX: Rect = [100, 194, 340, 226];

/// Strips of one colour each.
struct Strips(Vec<Rgb>);

impl Widget for Strips {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, SIZE.1)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, n) = (cx.rect, self.0.len() as i32);
        for (i, color) in self.0.iter().enumerate() {
            let at = |i: i32| r[0] + (r[2] - r[0]) * i / n;
            cx.target.fill([at(i as i32), r[1], at(i as i32 + 1), r[3]], *color);
        }
    }
}

fn window(dark: bool, colors: &[Rgb]) -> (Ui, uui_core::NodeId) {
    let n = THEMES.iter().position(|t| t.id == "winui").unwrap();
    let (style, frame) = make(&Choice { style: n, frame: n, dark, ..Choice::default() });
    let mut ui = Ui::new(Env::new(style, frame, Box::<WebText>::default()), Flex::column());
    let root = ui.root();
    let strips = ui.add(root, Strips(colors.to_vec()));
    ui.resize(SIZE.0, SIZE.1);
    (ui, strips)
}

fn list(count: usize, selected: Option<usize>, ui: &Ui) -> (PopupList, Layer) {
    let names: Vec<String> = (0..count).map(|i| format!("Option {i}")).collect();
    PopupList::new(names.iter().map(String::as_str)).selected(selected).over(&ui.env, BOX)
}

/// How far the red of a colour is from its blue.
fn warm(c: Rgb) -> i32 {
    (c >> 16) as i32 - (c & 0xFF) as i32
}

#[test]
fn what_is_below_shows_through_and_the_same_in_pieces() {
    for dark in [false, true] {
        let (mut ui, strips) = window(dark, &[0xE0_3030, 0x30_60E0]);
        let (popup, layer) = list(14, Some(6), &ui);
        let id = ui.open_layer(Box::new(popup), layer, None);
        let whole = shot_ui(&mut ui, SIZE);
        // above the first option
        let r = ui.rect(id);
        let y = r[1] + 3;
        // away from the text, on both sides
        assert!(warm(whole.at(112, y)) > 12 && warm(whole.at(330, y)) < -12, "dark {dark}: {:06X} {:06X}", whole.at(112, y), whole.at(330, y));
        // nothing sharp: from one pixel to the next there is only the grain
        for x in 104..230 {
            let (a, b) = (whole.at(x, y), whole.at(x + 1, y));
            assert!([16, 8, 0].iter().all(|s| (a >> s & 0xFF).abs_diff(b >> s & 0xFF) <= 9), "dark {dark}, {x}: {a:06X} {b:06X}");
        }
        let mut pieces = vec![0; (SIZE.0 * SIZE.1) as usize];
        for top in (0..SIZE.1).step_by(37) {
            let mut t = Pixels::new(&mut pieces, SIZE.0, SIZE.1);
            t.set_clip([0, top, SIZE.0, top + 37]);
            ui.paint(&mut t);
        }
        assert!(pieces == whole.pixels, "dark {dark}: a piece is not as in the whole");

        // what is below changes, and so does all of the popup
        ui.take_damage();
        ui.get_mut::<Strips>(strips).unwrap().0 = vec![0x30_60E0, 0xE0_3030];
        let damage = ui.take_damage();
        assert!(damage.iter().any(|d| d[0] <= r[0] && d[1] <= r[1] && d[2] >= r[2] && d[3] >= r[3]), "{damage:?}");
        let now = shot_ui(&mut ui, SIZE);
        assert!(warm(now.at(112, y)) < -12 && warm(now.at(330, y)) > 12, "dark {dark}");
        // and nothing more is asked for when nothing changes
        ui.take_damage();
        assert!(ui.take_damage().is_empty());

        // a solid surface, for who asks for it
        ui.set_token("uui.effect.glass", Some(Value::Number(0)));
        let (popup, layer) = list(14, Some(6), &ui);
        ui.open_layer(Box::new(popup), layer, None);
        let solid = shot_ui(&mut ui, SIZE);
        assert_eq!((solid.at(112, y), solid.at(330, y)), [(0xF9_F9F9, 0xF9_F9F9), (0x2C_2C2C, 0x2C_2C2C)][usize::from(dark)]);
    }
}

/// The current value is over the box, but near an end of the window, where all of the list shows.
#[test]
fn a_list_opens_with_its_value_over_the_box() {
    let theme = |dark| window(dark, &[0xFF_FFFF]).0;
    let mark = |s: &Shot, accent: Rgb| {
        let rows: Vec<i32> = (0..SIZE.1).filter(|y| (100..110).any(|x| s.at(x, *y) == accent)).collect();
        (rows[0] + rows[rows.len() - 1]) / 2
    };
    for (count, selected) in [(3, 0), (3, 2), (8, 1), (14, 0), (14, 6), (14, 13), (9, 4)] {
        let mut ui = theme(false);
        let (popup, layer) = list(count, Some(selected), &ui);
        let id = ui.open_layer(Box::new(popup), layer, None);
        let image = shot_ui(&mut ui, SIZE);
        let (r, accent) = (ui.rect(id), ui.env.style.color(uui_core::ColorRole::Accent));
        assert!(r[1] >= 0 && r[3] <= SIZE.1 && r[0] == BOX[0] && r[2] >= BOX[2]);
        let y = mark(&image, accent);
        let free = r[1] > 0 && r[3] < SIZE.1;
        assert!(!free || (y - (BOX[1] + BOX[3]) / 2).abs() <= 1, "{selected} of {count}: {y} in {r:?}");
    }
}

/// It opens both ways from the box, and ends whole.
#[test]
fn a_list_grows_from_the_box() {
    let (mut ui, _) = window(false, &[0x00_0000]);
    ui.tick(1000);
    ui.take_damage();
    let (popup, layer) = list(9, Some(4), &ui);
    assert!(matches!(layer.anchor, Anchor::Over { .. }));
    let id = ui.open_layer(Box::new(popup), layer, None);
    let mut last = 0;
    for ms in [0, 40, 90, 160, 260] {
        ui.tick(1000 + ms);
        ui.take_damage();
        let s = shot_ui(&mut ui, SIZE);
        let seen: Vec<i32> = (0..SIZE.1).filter(|y| s.at(220, *y) & 0xFF > 0x80).collect();
        let (top, foot) = (seen[0], seen[seen.len() - 1] + 1);
        assert!(top <= BOX[1] && foot >= BOX[3], "{ms}: {top}..{foot}");
        assert!(foot - top >= last, "{ms}: it goes back");
        last = foot - top;
    }
    let r = ui.rect(id);
    assert!(last >= r[3] - r[1] - 2, "{last} of {r:?}");
}

/// A letter with no symmetry, of a colour that nothing else has.
struct Letter;

impl Widget for Letter {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 40)
    }

    fn surface(&self) -> Option<Part> {
        Some(Part::Common(Common::PopupList))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::PopupList, cx.rect, State::NONE);
        let bits = [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];
        let at = (cx.rect[0] + 20, cx.rect[1] + 12);
        upright(cx.target, cx.rect, |t| t.mask(at.0, at.1, &Mask { width: 4, height: 3, stride: 4, depth: MaskDepth::A8, bits: &bits }, 0xFF_00FF));
    }
}

/// In a window from right to left the letters of a layer that shows what is below it are not turned over.
#[test]
fn a_letter_over_glass_is_not_turned_over() {
    let ink = |direction| {
        let (mut ui, _) = window(false, &[0x30_60E0]);
        ui.set_direction(direction);
        let how = list(3, None, &ui).1;
        ui.open_layer(Box::new(Letter), how, None);
        let s = shot_ui(&mut ui, SIZE);
        let all: Vec<(i32, i32)> = (0..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y))).filter(|(x, y)| s.at(*x, *y) == 0xFF_00FF).collect();
        let corner = (all.iter().map(|p| p.0).min().unwrap(), all.iter().map(|p| p.1).min().unwrap());
        // it did show what is below
        assert!((0..SIZE.0).any(|x| warm(s.at(x, corner.1 - 4)) < -12 && s.at(x, corner.1 - 4) != 0x30_60E0));
        all.into_iter().map(|(x, y)| (x - corner.0, y - corner.1)).collect::<Vec<_>>()
    };
    let left = ink(Direction::Ltr);
    assert_eq!(left, [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2), (3, 2)]);
    assert_eq!(left, ink(Direction::Rtl));
}
