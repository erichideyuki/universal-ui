// SPDX-License-Identifier: MPL-2.0

//! Dates, the calendar and the date field, through the tree.

use uui_core::{Action, Align, Arrange, Button as Pointer, ColorRole, Extent, Flex, Key, Measure, Mods, NodeId, Paint, Rect, Role, Ui, UiEvent, Value, Widget};
use uui_pickers::{Calendar, Date, DateField, DateFormat, DateOrder};
use uui_testkit::{Plain, assert_partial_repaint, check, press, shot_ui};

/// A window background, so that the sheet reads like a window.
struct Back;

impl Back {
    fn row() -> Flex {
        Flex::row().pad(12).gap(16).align(Align::Start)
    }
}

impl Widget for Back {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        Self::row().measure(cx, max)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        Self::row().arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let color = cx.color(ColorRole::Window);
        cx.target.fill(cx.rect, color);
    }
}

fn day(y: i32, m: u32, d: u32) -> Date {
    Date::new(y, m, d).unwrap()
}

fn one(widget: impl Widget) -> (Ui, NodeId) {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (500, 400), Back);
    let root = ui.root();
    let id = ui.add(root, widget);
    ui.layout();
    ui.focus_on(Some(id));
    (ui, id)
}

fn events(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e: UiEvent| e.action).collect()
}

fn tap(ui: &mut Ui, x: i32, y: i32) {
    ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
    ui.pointer_up(x, y);
}

/// The rectangle of the day with this accessible name.
fn named(ui: &mut Ui, name: &str) -> Rect {
    ui.access().into_iter().find(|n| n.access.name == name).unwrap_or_else(|| panic!("no {name}")).rect
}

#[test]
fn dates() {
    assert_eq!(day(1970, 1, 1).days(), 0);
    assert_eq!(day(2000, 3, 1).days(), 11017);
    assert_eq!(day(1969, 12, 31).days(), -1);
    // every day of four centuries comes back and follows the previous one
    let mut previous = day(1899, 12, 31);
    for n in day(1900, 1, 1).days()..=day(2300, 12, 31).days() {
        let d = Date::from_days(n);
        assert_eq!(d.days(), n);
        assert!(d > previous && (d.day() == previous.day() + 1 || d.day() == 1));
        previous = d;
    }
    assert_eq!(Date::new(2023, 2, 29), None);
    assert!(Date::new(2024, 2, 29).is_some() && Date::new(1900, 2, 29).is_none());
    // 2026-12-21 is a Monday
    assert_eq!(day(2026, 12, 21).weekday(), 0);
    assert_eq!(day(2026, 1, 31).add_months(1), day(2026, 2, 28));
    assert_eq!(day(2026, 1, 15).add_months(-1), day(2025, 12, 15));
    assert_eq!(Date::MAX.add_days(10), Date::MAX);
}

#[test]
fn formats() {
    let dmy = DateFormat { order: DateOrder::Dmy, separator: '/' };
    let mdy = DateFormat { order: DateOrder::Mdy, separator: '/' };
    assert_eq!(DateFormat::default().write(day(2026, 3, 5)), "2026-03-05");
    assert_eq!(dmy.write(day(2026, 3, 5)), "05/03/2026");
    assert_eq!(dmy.read(" 5.3.2026 "), Some(day(2026, 3, 5)));
    assert_eq!(mdy.read("5/3/2026"), Some(day(2026, 5, 3)));
    assert_eq!(dmy.read("5/3/26"), None);
    assert_eq!(dmy.read("5/3/2026/1"), None);
    assert_eq!(dmy.pattern(), "DD/MM/YYYY");
}

#[test]
fn the_calendar_keyboard_follows_the_date_grid_pattern() {
    let (mut ui, id) = one(Calendar::new(day(2026, 12, 21)));
    let at = |ui: &Ui| ui.get::<Calendar>(id).unwrap().cursor_date();
    for (key, want) in [
        (Key::Left, day(2026, 12, 20)),
        (Key::Down, day(2026, 12, 27)),
        (Key::Home, day(2026, 12, 21)),
        (Key::End, day(2026, 12, 27)),
        (Key::Right, day(2026, 12, 28)),
        (Key::PageDown, day(2027, 1, 28)),
        (Key::Up, day(2027, 1, 21)),
        (Key::PageUp, day(2026, 12, 21)),
    ] {
        press(&mut ui, key);
        assert_eq!(at(&ui), want, "{key:?}");
    }
    ui.key(Key::PageDown, Mods { shift: true, ..Mods::default() });
    assert_eq!(at(&ui), day(2027, 12, 21));
    assert_eq!(events(&mut ui), []);
    press(&mut ui, Key::Enter);
    assert_eq!(events(&mut ui), [Action::Value(day(2027, 12, 21).days())]);
}

#[test]
fn the_calendar_mouse_limits_and_access() {
    let (mut ui, id) = one(Calendar::new(day(2026, 12, 21)).limits(day(2026, 12, 10), day(2027, 1, 10)).today(day(2026, 12, 21)));
    let q = named(&mut ui, "15 December 2026");
    tap(&mut ui, q[0] + 3, q[1] + 3);
    let q = named(&mut ui, "5 December 2026");
    tap(&mut ui, q[0] + 3, q[1] + 3);
    assert_eq!(events(&mut ui), [Action::Value(day(2026, 12, 15).days())]);
    assert_eq!(ui.get::<Calendar>(id).unwrap().chosen(), Some(day(2026, 12, 15)));
    // the next month button, at the top right
    let r = ui.rect(id);
    tap(&mut ui, r[2] - 20, r[1] + 20);
    assert_eq!(ui.get::<Calendar>(id).unwrap().cursor_date(), day(2027, 1, 10));
    let grid = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!((grid.access.role, grid.access.name.as_str()), (Role::Grid, "January 2027"));
    ui.activate_item(id, 3);
    assert_eq!(events(&mut ui), [Action::Value(day(2027, 1, 3).days())]);
    assert_partial_repaint(&mut ui, (500, 400));
}

fn field(ui: &Ui, id: NodeId) -> (String, Option<Date>, bool) {
    let f = ui.get::<DateField>(id).unwrap();
    (f.value().into(), f.current(), f.error().is_some())
}

#[test]
fn a_typed_date_is_taken_on_enter_or_when_leaving() {
    let (mut ui, id) = one(DateField::new("Due", day(2026, 12, 21)));
    for c in "2026-12-24".chars() {
        ui.type_char(c);
    }
    assert!(!press(&mut ui, Key::Enter));
    assert_eq!(field(&ui, id), ("2026-12-24".into(), Some(day(2026, 12, 24)), false));
    let got = events(&mut ui);
    assert_eq!((got.len(), got[10]), (11, Action::Value(day(2026, 12, 24).days())));
    press(&mut ui, Key::Backspace);
    press(&mut ui, Key::Backspace);
    ui.focus_on(None);
    assert_eq!(field(&ui, id), ("2026-12-".into(), None, true));
}

#[test]
fn the_date_field_picks_from_its_calendar() {
    let (mut ui, id) = one(DateField::new("Due", day(2026, 12, 21)).date(day(2026, 12, 1)));
    let r = ui.rect(id);
    tap(&mut ui, r[2] - 10, r[3] - 8);
    assert_eq!(ui.layer_count(), 1);
    let q = named(&mut ui, "9 December 2026");
    tap(&mut ui, q[0] + 3, q[1] + 3);
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(id)));
    assert_eq!(field(&ui, id), ("2026-12-09".into(), Some(day(2026, 12, 9)), false));
    assert_eq!(events(&mut ui), [Action::Value(day(2026, 12, 9).days())]);
    ui.key(Key::Down, Mods { alt: true, ..Mods::default() });
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Enter);
    assert_eq!(field(&ui, id).1, Some(day(2026, 12, 10)));
    // Escape closes without changing
    ui.key(Key::Down, Mods { alt: true, ..Mods::default() });
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Escape);
    assert_eq!((ui.layer_count(), field(&ui, id).1), (0, Some(day(2026, 12, 10))));
}

#[test]
fn sheet() {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (760, 560), Back);
    let root = ui.root();
    let cal = ui.add(root, Calendar::new(day(2026, 12, 21)).selected(Some(day(2026, 12, 15))).today(day(2026, 12, 21)).limits(day(2026, 12, 4), Date::MAX));
    let column = ui.add(root, Flex::column().gap(8).align(Align::Start));
    ui.add(column, DateField::new("Date", day(2026, 12, 21)).date(day(2026, 12, 15)));
    ui.add(column, DateField::new("Empty", day(2026, 12, 21)));
    let off = ui.add(column, DateField::new("Disabled", day(2026, 12, 21)).date(day(2026, 1, 1)));
    ui.set_enabled(off, false);
    let open = ui.add(column, DateField::new("Open", day(2026, 12, 21)).format(DateFormat { order: DateOrder::Dmy, separator: '/' }));
    let other = ui.add(root, Calendar::new(day(2026, 2, 1)).first_weekday(6).selected(Some(day(2026, 2, 14))));
    ui.layout();
    ui.focus_on(Some(open));
    ui.key(Key::Down, Mods { alt: true, ..Mods::default() });
    // a keyboard cursor on the first calendar
    ui.focus_on(Some(cal));
    ui.key(Key::Right, Mods::default());
    ui.layout();
    assert!(ui.rect(other)[2] <= 760);
    check(env!("CARGO_MANIFEST_DIR"), "pickers", &shot_ui(&mut ui, (760, 560)));
    assert_partial_repaint(&mut ui, (760, 560));
}

#[test]
fn hovering_paints_only_the_two_days_again() {
    let (mut ui, _) = one(Calendar::new(day(2026, 12, 21)));
    ui.set_token("uui.size.calendar-day-width", Some(Value::Px(37)));
    let size = |r: Rect| (r[2] - r[0]) * (r[3] - r[1]);
    let cell = named(&mut ui, "1 December 2026");
    assert_eq!((cell[2] - cell[0], cell[3] - cell[1]), (37, 29));
    ui.pointer_move(cell[0] + 3, cell[1] + 3);
    ui.take_damage();
    for name in ["2 December 2026", "10 December 2026", "31 December 2026"] {
        let q = named(&mut ui, name);
        ui.pointer_move(q[0] + 3, q[1] + 3);
        let damage: i32 = ui.take_damage().into_iter().map(size).sum();
        assert!(damage > 0 && damage < 3 * size(cell), "{name}: {damage}");
        ui.pointer_move(q[0] + 4, q[1] + 3);
        assert!(ui.take_damage().is_empty());
    }
}

#[test]
fn the_field_is_as_high_as_a_drop_down_list() {
    let (mut ui, id) = one(DateField::new("", day(2026, 12, 21)));
    ui.set_token("uui.size.select", Some(Value::Px(31)));
    ui.layout();
    assert_eq!(ui.rect(id)[3] - ui.rect(id)[1], 31);
}
