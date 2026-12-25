// SPDX-License-Identifier: MPL-2.0

//! The calendar and the date field in a window from right to left (`docs/rtl.md`).

use uui_core::{Action, Align, Direction, Flex, Key, Mods, NodeId, Ui};
use uui_pickers::{Calendar, Date, DateField};
use uui_testkit::{Lively, Plain, Twins, assert_accessible, press, ui};

const SIZE: (i32, i32) = (420, 420);

fn day(y: i32, m: u32, d: u32) -> Date {
    Date::new(y, m, d).unwrap()
}

fn events(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

/// The first column is at the right, the arrows go where they point, and the months slide the other way.
#[test]
fn the_calendar_turned_over() {
    for lively in [false, true] {
        let mut twins = Twins::new(SIZE, || {
            let style = || -> Box<dyn uui_core::Style> { if lively { Box::<Lively>::default() } else { Box::<Plain>::default() } };
            let mut ui = ui(style(), style(), SIZE, Flex::column().pad(8).align(Align::Start));
            ui.add(ui.root(), Calendar::new(day(2026, 12, 24)).selected(Some(day(2026, 12, 24))).today(day(2026, 12, 25)));
            ui
        });
        twins.check("at rest");
        let id = twins.ltr.tab_order()[0];
        twins.each(|ui| ui.focus_on(Some(id)));
        for key in [Key::Right, Key::Down, Key::Down, Key::Left, Key::Home, Key::End, Key::PageUp, Key::Left, Key::Enter] {
            twins.key(key, Mods::default());
            twins.check(&format!("{key:?}"));
            for _ in 0..3 {
                twins.each(|ui| ui.tick(ui.env.clock + 60));
                twins.check(&format!("on the way of {key:?}"));
            }
            let (a, b) = twins.each(events);
            assert_eq!(a, b);
        }
        let r = twins.ltr.rect(id);
        for (x, y) in [(r[0] + 20, r[1] + 20), (r[2] - 20, r[1] + 20), (r[0] + 30, r[1] + 110), (r[0] + 90, r[1] + 140)] {
            twins.move_to(x, y);
            twins.check("under the pointer");
            twins.click(x, y);
            twins.check("pressed");
            let (a, b) = twins.each(events);
            assert_eq!(a, b);
        }
    }
}

#[test]
fn an_arrow_goes_to_the_day_at_its_side() {
    let mut ui = ui(Box::<Plain>::default(), Box::<Plain>::default(), SIZE, Flex::column());
    let id = ui.add(ui.root(), Calendar::new(day(2026, 12, 16)));
    ui.set_direction(Direction::Rtl);
    ui.layout();
    ui.focus_on(Some(id));
    let place = |ui: &mut Ui| {
        assert_accessible(ui);
        let now = ui.get::<Calendar>(id).unwrap().cursor_date().day() as usize;
        ui.access().into_iter().find(|n| n.id == id && n.item == Some(now)).unwrap().rect[0]
    };
    let start = place(&mut ui);
    press(&mut ui, Key::Left);
    assert!(place(&mut ui) < start);
    assert_eq!(ui.get::<Calendar>(id).unwrap().cursor_date(), day(2026, 12, 17));
}

/// A date alone is read as it was written, and its calendar opens under it.
#[test]
fn a_date_field_turned_over() {
    let mut twins = Twins::new(SIZE, || {
        let mut ui = ui(Box::<Plain>::default(), Box::<Plain>::default(), SIZE, Flex::column().pad(8).align(Align::Start));
        ui.add(ui.root(), DateField::new("Day", day(2026, 12, 24)).date(day(2026, 12, 24)).helper("Of arrival"));
        ui.add(ui.root(), DateField::new("Other", day(2026, 12, 24)));
        ui
    });
    let id: NodeId = twins.ltr.tab_order()[0];
    twins.check("at rest");
    let r = twins.ltr.rect(id);
    twins.click(r[2] - 12, r[3] - 40);
    let open = twins.each(|ui| ui.get::<DateField>(id).unwrap().is_open());
    assert_eq!(open, (true, true));
    twins.check("open");
    for key in [Key::Right, Key::Down, Key::Enter] {
        twins.key(key, Mods::default());
    }
    let (a, b) = twins.each(|ui| (ui.get::<DateField>(id).unwrap().value().to_string(), events(ui)));
    assert_eq!((a.0.as_str(), &a), ("2027-01-01", &b));
    // the digits are upright, and at the start
    let line = twins.rtl.access_text(id).unwrap().lines.remove(0);
    assert!(!line.rtl && line.edges.windows(2).all(|w| w[0] < w[1]));
    assert_accessible(&mut twins.rtl);
}
