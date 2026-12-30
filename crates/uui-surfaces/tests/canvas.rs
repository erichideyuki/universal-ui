// SPDX-License-Identifier: MPL-2.0

//! A drawing of the app in a window: where it goes, and what is painted when it changes.

use uui_core::{Direction, Flex, Role, Scale, Ui};
use uui_paint::{Brush, Color, FillRule, Painter, Path};
use uui_surfaces::{Canvas, Draw};
use uui_testkit::{Plain, assert_partial_repaint, shot_ui};

/// A dark square on a light ground, near the left.
struct Square(f64);

impl Draw for Square {
    fn draw(&self, p: &mut Painter<'_>, (w, h): (f64, f64)) {
        let mut path = Path::new();
        path.rect([0.0, 0.0, w, h]);
        p.fill(&path, &Brush::Solid(Color::rgb(0xF0_E0C0)), FillRule::NonZero);
        path.clear();
        path.rect([self.0, 10.0, self.0 + 8.0, 18.0]);
        p.fill(&path, &Brush::Solid(Color::rgb(0x20_4080)), FillRule::NonZero);
    }
}

fn ui(size: (i32, i32)) -> Ui {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), size, Flex::row().pad(10));
    let root = ui.root();
    ui.add(root, Canvas::new((100, 40), Square(4.0)).named("A square"));
    ui.layout();
    ui
}

#[test]
fn it_draws_in_its_place_at_the_scale_of_the_display() {
    for scale in [Scale::ONE, Scale::dpi(120), Scale::dpi(192)] {
        let mut ui = ui((300, 200));
        ui.set_scale(scale);
        ui.layout();
        let id = ui.children(ui.root())[0];
        let r = ui.rect(id);
        assert_eq!((r[2] - r[0], r[3] - r[1]), (scale.px(100), scale.px(40)));
        let image = shot_ui(&mut ui, (300, 200));
        assert_eq!([image.at(r[0], r[1]), image.at(r[2] - 1, r[3] - 1), image.at(r[0] + scale.px(8), r[1] + scale.px(14))], [0xF0_E0C0, 0xF0_E0C0, 0x20_4080]);
        assert!(image.at(r[2], r[3] - 1) != 0xF0_E0C0 && image.at(r[0] - 1, r[1]) != 0xF0_E0C0);
        assert_partial_repaint(&mut ui, (300, 200));
        let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
        assert_eq!((node.access.role, node.access.name.as_str()), (Role::Image, "A square"));
    }
}

#[test]
fn only_what_changed_is_painted_again() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        for scale in [Scale::ONE, Scale::dpi(120)] {
            let mut ui = ui((300, 200));
            ui.set_direction(direction);
            ui.set_scale(scale);
            ui.layout();
            let id = ui.children(ui.root())[0];
            let mut kept = shot_ui(&mut ui, (300, 200));
            ui.take_damage();
            for x in [6.0, 13.0, 50.0, 90.0] {
                let canvas = ui.get_mut::<Canvas<Square>>(id).unwrap();
                let from = canvas.drawing().0;
                canvas.change(Some([from.min(x), 10.0, from.max(x) + 8.0, 18.0]), |s| s.0 = x);
                ui.layout();
                let damage = ui.take_damage();
                assert_eq!(damage.len(), 1);
                let r = damage[0];
                assert!(r[2] - r[0] <= scale.px((from - x).abs() as i32 + 8) + 4 && r[3] - r[1] <= scale.px(8) + 4, "{r:?}");
                let now = shot_ui(&mut ui, (300, 200));
                for y in r[1]..r[3] {
                    let line = (y * 300 + r[0]) as usize..(y * 300 + r[2]) as usize;
                    kept.pixels[line.clone()].copy_from_slice(&now.pixels[line]);
                }
                assert!(kept.pixels == now.pixels, "to {x}");
                ui.take_damage();
            }
            // without a word of where, and with more changes than it keeps, nothing is left behind
            ui.get_mut::<Canvas<Square>>(id).unwrap().change(None, |s| s.0 = 0.0);
            ui.layout();
            let (r, all) = (ui.take_damage()[0], ui.rect(id));
            assert_eq!(uui_core::shape::intersect(r, all), all);
            shot_ui(&mut ui, (300, 200));
            let canvas = ui.get_mut::<Canvas<Square>>(id).unwrap();
            for i in 0..30 {
                let x = f64::from(i);
                canvas.change(Some([x, 10.0, x + 9.0, 18.0]), |s| s.0 = x + 1.0);
            }
            ui.layout();
            let r = ui.take_damage()[0];
            assert!(r[2] - r[0] >= scale.px(38) && r[2] - r[0] < scale.px(45), "{r:?}");
        }
    }
}
