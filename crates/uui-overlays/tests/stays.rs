// SPDX-License-Identifier: MPL-2.0

//! The dialog that stays open while the window below it is used.

use uui_controls::{Button as Push, Label};
use uui_core::*;
use uui_overlays::*;
use uui_testkit::marks::SCALES;
use uui_testkit::{Lively, Plain, Recorder, assert_accessible, assert_partial_repaint, click, press, shot_ui, ui};

const SIZE: (i32, i32) = (640, 480);
const SHAPES: [DialogShape; 6] = [DialogShape::WindowsClassic, DialogShape::Windows, DialogShape::Macos, DialogShape::Gnome, DialogShape::Kde, DialogShape::Ios];

struct Screen {
    ui: Ui,
    first: NodeId,
    second: NodeId,
    label: NodeId,
    menu: NodeId,
    off: NodeId,
}

fn entries() -> Vec<MenuEntry> {
    vec![MenuEntry::new(51, "One"), MenuEntry::new(52, "Two")]
}

fn screen() -> Screen {
    screen_in(Box::new(Plain::default()), Box::new(Plain::default()))
}

fn screen_in(style: Box<dyn Style>, frame: Box<dyn Style>) -> Screen {
    let mut ui = ui(style, frame, SIZE, Flex::column().align(Align::Start).pad(4).gap(4));
    let root = ui.root();
    let first = ui.add(root, Push::new("First"));
    let second = ui.add(root, Push::new("Second"));
    let label = ui.add(root, Label::new("Only text"));
    let menu = ui.add(root, MenuButton::new("Window menu", entries()));
    let off = ui.add(root, Push::new("Off"));
    ui.set_enabled(off, false);
    ui.layout();
    ui.focus_on(Some(second));
    Screen { ui, first, second, label, menu, off }
}

struct Find {
    nodes: DialogNodes,
    word: NodeId,
    case: NodeId,
    label: NodeId,
    menu: NodeId,
    off: NodeId,
}

fn find(ui: &mut Ui, title: &str, shape: DialogShape) -> Find {
    let nodes = Dialog::new(title, "In all of the text").shape(shape).stays_open().button(1, "Next", ButtonRole::Affirmative).button(2, "Close", ButtonRole::Cancel).show(ui);
    let label = ui.add(nodes.body, Label::new("Nothing yet"));
    let word = ui.add(nodes.body, Push::new("Word"));
    let case = ui.add(nodes.body, Push::new("Case"));
    let menu = ui.add(nodes.body, MenuButton::new("More", entries()));
    let off = ui.add(nodes.body, Push::new("Off"));
    ui.set_enabled(off, false);
    ui.layout();
    ui.focus_on(Some(word));
    Find { nodes, word, case, label, menu, off }
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    core::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn go(ui: &mut Ui, (x, y): (i32, i32)) {
    ui.pointer_move(x, y);
}

fn down(ui: &mut Ui, (x, y): (i32, i32)) {
    go(ui, (x, y));
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
}

/// On the title and on none of its buttons.
fn title(ui: &Ui, dialog: NodeId) -> (i32, i32) {
    let r = ui.rect(dialog);
    ((r[0] + r[2]) / 2, r[1] + 10)
}

fn drag(ui: &mut Ui, dialog: NodeId, by: (i32, i32)) {
    let from = title(ui, dialog);
    let to = (from.0 + by.0, from.1 + by.1);
    down(ui, from);
    go(ui, to);
    ui.pointer_up(to.0, to.1);
    ui.layout();
}

fn moved(r: Rect, by: (i32, i32)) -> Rect {
    [r[0] + by.0, r[1] + by.1, r[2] + by.0, r[3] + by.1]
}

#[test]
fn a_press_takes_the_keyboard_there_and_closes_nothing() {
    for shape in SHAPES {
        let mut s = screen();
        let f = find(&mut s.ui, "Find", shape);
        let ui = &mut s.ui;
        // away from what is below it
        drag(ui, f.nodes.dialog, (200, 100));
        actions(ui);
        assert_eq!(ui.focus(), Some(f.word), "{shape:?}");
        click(ui, s.first);
        assert_eq!((ui.focus(), ui.layer_count()), (Some(s.first), 1), "{shape:?}");
        assert_eq!(actions(ui), [Action::Click], "what is below hears the press");
        click(ui, f.case);
        assert_eq!(ui.focus(), Some(f.case));
        // text, what is disabled and the room around give it back to who had it
        for (there, here) in [(s.label, f.label), (s.off, f.off), (ui.root(), f.nodes.body)] {
            let r = ui.rect(there);
            let at = if there == ui.root() { (r[0] + 1, r[3] - 1) } else { (r[0] + 2, r[1] + 2) };
            down(ui, at);
            ui.pointer_up(at.0, at.1);
            assert_eq!(ui.focus(), Some(s.first), "{shape:?}");
            click(ui, here);
            assert_eq!(ui.focus(), Some(f.case), "{shape:?}");
        }
        click(ui, s.first);
        let at = title(ui, f.nodes.dialog);
        down(ui, at);
        ui.pointer_up(at.0, at.1);
        assert_eq!((ui.focus(), ui.layer_count()), (Some(f.case), 1), "{shape:?}: by its title");
    }
}

#[test]
fn tab_stays_where_the_keyboard_is_and_f6_takes_it_across() {
    let mut s = screen();
    let f = find(&mut s.ui, "Find", DialogShape::Windows);
    let ui = &mut s.ui;
    let round = |ui: &mut Ui| {
        let first = ui.focus().unwrap();
        let mut all = vec![first];
        loop {
            press(ui, Key::Tab);
            match ui.focus().unwrap() {
                id if id == first => return all,
                id => all.push(id),
            }
        }
    };
    let mut inside = vec![f.word, f.case, f.menu];
    inside.extend(&f.nodes.buttons);
    assert_eq!(round(ui), inside);
    assert!(press(ui, Key::Function(6)));
    assert_eq!(ui.focus(), Some(s.second), "who had it");
    assert_eq!(round(ui), [s.second, s.menu, s.first]);
    press(ui, Key::Tab);
    press(ui, Key::Function(6));
    assert_eq!(ui.focus(), Some(f.word));
    press(ui, Key::Function(6));
    assert_eq!(ui.focus(), Some(s.menu));
    // the end of the window is still an end, for a page around it
    ui.focus_on(Some(s.menu));
    assert!(!ui.tab(false));
    ui.close_layer(f.nodes.dialog);
    assert!(!press(ui, Key::Function(6)), "there is nowhere to go");
}

#[test]
fn only_escape_inside_it_closes_it() {
    let mut s = screen();
    let f = find(&mut s.ui, "Find", DialogShape::Windows);
    let ui = &mut s.ui;
    ui.focus_on(Some(s.first));
    assert!(!press(ui, Key::Escape));
    // with nothing below that has the focus either
    ui.focus_on(None);
    assert!(!press(ui, Key::Escape));
    assert_eq!(ui.layer_count(), 1);
    // the others tell their command and leave it open
    click(ui, f.nodes.buttons[0]);
    ui.focus_on(Some(f.word));
    actions(ui);
    ui.focus_on(Some(f.nodes.buttons[0]));
    press(ui, Key::Enter);
    assert_eq!((actions(ui), ui.layer_count()), (vec![Action::Command(1)], 1));
    ui.focus_on(Some(s.first));
    ui.focus_on(Some(f.case));
    press(ui, Key::Escape);
    assert_eq!((actions(ui), ui.layer_count(), ui.focus()), (vec![Action::Command(2)], 0, Some(s.first)), "back to who had it last, not when it opened");
}

#[test]
fn closed_from_below_it_leaves_the_focus() {
    let mut s = screen();
    let f = find(&mut s.ui, "Find", DialogShape::Windows);
    s.ui.focus_on(Some(s.first));
    s.ui.close_layer(f.nodes.dialog);
    assert_eq!(s.ui.focus(), Some(s.first));
}

#[test]
fn menus_open_from_both_and_close_alone() {
    let mut s = screen();
    let f = find(&mut s.ui, "Find", DialogShape::Windows);
    let ui = &mut s.ui;
    drag(ui, f.nodes.dialog, (200, 100));
    actions(ui);
    for menu in [s.menu, f.menu] {
        click(ui, menu);
        assert_eq!(ui.layer_count(), 2);
        press(ui, Key::Escape);
        assert_eq!((ui.layer_count(), ui.focus()), (1, Some(menu)), "one Escape, the menu");
        press(ui, Key::Enter);
        press(ui, Key::Down);
        press(ui, Key::Enter);
        assert_eq!((ui.layer_count(), ui.focus(), actions(ui)), (1, Some(menu), vec![Action::Command(52)]));
        // a press on either side closes the menu alone
        for other in [s.first, f.case] {
            click(ui, menu);
            click(ui, other);
            assert_eq!((ui.layer_count(), actions(ui)), (1, vec![]));
        }
        // the keyboard goes on where the menu was
        press(ui, Key::Tab);
        let next = ui.focus().unwrap();
        let after = if menu == s.menu { s.first } else { f.nodes.buttons[0] };
        assert_eq!(next, after);
    }
    // a question over all of it gives the keyboard back to it
    ui.focus_on(Some(f.case));
    let ask = Dialog::new("Start again?", "").button(9, "OK", ButtonRole::Affirmative).show(ui);
    assert!(!press(ui, Key::Function(6)), "modal: nothing else is reached");
    click(ui, s.first);
    assert_eq!(ui.focus(), Some(ask.buttons[0]));
    press(ui, Key::Enter);
    assert_eq!((ui.layer_count(), ui.focus()), (1, Some(f.case)));
    press(ui, Key::Escape);
    assert_eq!(ui.layer_count(), 0);
}

#[test]
fn of_two_the_one_that_is_pressed_comes_to_the_front() {
    let mut s = screen();
    let a = find(&mut s.ui, "Find", DialogShape::WindowsClassic);
    let b = find(&mut s.ui, "Styles", DialogShape::WindowsClassic);
    let ui = &mut s.ui;
    drag(ui, b.nodes.dialog, (120, 60));
    let (ra, rb) = (ui.rect(a.nodes.dialog), ui.rect(b.nodes.dialog));
    // a corner that both have
    let both = (rb[0] + 6, rb[1] + 6);
    let front = |ui: &mut Ui| {
        let shot = shot_ui(ui, SIZE);
        (both.0..ra[2]).map(|x| shot.at(x, both.1 + 10)).collect::<Vec<_>>()
    };
    let last = |ui: &mut Ui| ui.access().into_iter().rfind(|n| n.access.role == Role::Dialog).unwrap().id;
    assert!(both.0 < ra[2] && both.1 < ra[3]);
    let before = front(ui);
    assert_eq!(last(ui), b.nodes.dialog);
    ui.take_damage();
    let at = title(ui, a.nodes.dialog);
    down(ui, at);
    ui.pointer_up(at.0, at.1);
    assert_eq!((last(ui), ui.focus()), (a.nodes.dialog, Some(a.word)));
    assert!(ui.take_damage().iter().any(|d| d[0] <= both.0 && both.0 < d[2] && d[1] <= both.1 && both.1 < d[3]));
    assert!(front(ui) != before);
    assert_partial_repaint(ui, SIZE);
    // round, the same way each time, in both directions
    let stops = |ui: &mut Ui, shift: bool| -> Vec<NodeId> {
        (0..6)
            .map(|_| {
                ui.key(Key::Function(6), Mods { shift, ..Mods::default() });
                ui.focus().unwrap()
            })
            .collect()
    };
    assert_eq!(stops(ui, false), [b.word, s.second, a.word, b.word, s.second, a.word]);
    assert_eq!(stops(ui, true), [s.second, b.word, a.word, s.second, b.word, a.word]);
    // the one that closes gives the focus to who had it before
    press(ui, Key::Escape);
    assert_eq!((ui.layer_count(), ui.focus()), (1, Some(b.word)));
    press(ui, Key::Escape);
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(s.second)), "the other is gone: below");
}

#[test]
fn it_is_carried_by_its_title_and_never_leaves_the_window() {
    for scale in SCALES {
        for rtl in [false, true] {
            for shape in SHAPES {
                let mut s = screen();
                let ui = &mut s.ui;
                let size = (scale.px(SIZE.0), scale.px(SIZE.1));
                ui.set_scale(scale);
                ui.resize(size.0, size.1);
                ui.set_direction(if rtl { Direction::Rtl } else { Direction::Ltr });
                let f = find(ui, "Find", shape);
                let at = ui.rect(f.nodes.dialog);
                drag(ui, f.nodes.dialog, (-30, 20));
                assert_eq!(ui.rect(f.nodes.dialog), moved(at, (-30, 20)), "{shape:?} {scale:?} {rtl}");
                assert_eq!(actions(ui), [Action::Moved]);
                // by the text, by what is in it and by a press that goes nowhere it stays
                for id in [f.label, f.off, f.case] {
                    let r = ui.rect(id);
                    let p = (r[0] + 2, r[1] + 2);
                    down(ui, p);
                    go(ui, (p.0 + 40, p.1 + 40));
                    ui.pointer_up(p.0 + 40, p.1 + 40);
                    ui.layout();
                }
                actions(ui);
                drag(ui, f.nodes.dialog, (0, 0));
                assert_eq!((ui.rect(f.nodes.dialog), actions(ui)), (moved(at, (-30, 20)), vec![]));
                // far out it stops at the side, and comes back under the pointer
                let from = title(ui, f.nodes.dialog);
                let here = ui.rect(f.nodes.dialog);
                down(ui, from);
                go(ui, (-5000, 9000));
                ui.layout();
                let r = ui.rect(f.nodes.dialog);
                assert_eq!((r[0], r[3]), (0, size.1));
                go(ui, from);
                ui.pointer_up(from.0, from.1);
                ui.layout();
                assert_eq!(ui.rect(f.nodes.dialog), here);
                // the app puts it somewhere, and reads it back
                ui.move_layer(f.nodes.dialog, 7, 9);
                ui.layout();
                assert_eq!(ui.rect(f.nodes.dialog)[..2], [7, 9]);
                ui.move_layer(f.nodes.dialog, 9000, 9000);
                ui.layout();
                assert_eq!(ui.rect(f.nodes.dialog)[2..], [size.0, size.1]);
                // a smaller window has it inside, and a larger one where it was
                let was = ui.rect(f.nodes.dialog);
                ui.resize(scale.px(400), scale.px(400));
                ui.layout();
                let r = ui.rect(f.nodes.dialog);
                assert!(r[0] >= 0 && r[1] >= 0 && r[2] <= scale.px(400) && r[3] <= scale.px(400), "{r:?}");
                assert_accessible(ui);
                ui.resize(size.0, size.1);
                ui.layout();
                assert_eq!(ui.rect(f.nodes.dialog), was);
            }
        }
    }
}

#[test]
fn its_place_goes_with_the_scale() {
    let mut s = screen();
    let f = find(&mut s.ui, "Find", DialogShape::Windows);
    s.ui.move_layer(f.nodes.dialog, 100, 40);
    s.ui.set_scale(Scale::ratio(2, 1));
    s.ui.resize(2 * SIZE.0, 2 * SIZE.1);
    s.ui.layout();
    assert_eq!(s.ui.rect(f.nodes.dialog)[..2], [200, 80]);
}

#[test]
fn a_modal_dialog_is_not_carried() {
    let mut s = screen();
    let nodes = Dialog::new("Sure?", "It is not coming back.").shape(DialogShape::WindowsClassic).button(1, "OK", ButtonRole::Affirmative).show(&mut s.ui);
    let at = s.ui.rect(nodes.dialog);
    drag(&mut s.ui, nodes.dialog, (40, 40));
    assert_eq!((s.ui.rect(nodes.dialog), actions(&mut s.ui)), (at, vec![]));
}

#[test]
fn assistive_technology_is_told_that_the_rest_can_be_used() {
    for shape in SHAPES {
        let mut s = screen();
        let f = find(&mut s.ui, "Find", shape);
        let ui = &mut s.ui;
        assert_accessible(ui);
        let told = ui.access().into_iter().find(|n| n.id == f.nodes.dialog && n.item.is_none()).unwrap().access;
        assert_eq!((told.role, &*told.name, told.modal), (Role::Dialog, "Find", false));
        assert!(ui.access_do(s.first, None, AccessAction::Activate), "below it");
        assert_eq!((actions(ui), ui.focus(), ui.layer_count()), (vec![Action::Click], Some(s.first), 1));
        assert!(ui.access_do(f.case, None, AccessAction::Focus));
        assert_eq!(ui.focus(), Some(f.case));
    }
}

#[test]
fn what_is_painted_again_is_enough() {
    for (shape, lively) in SHAPES.into_iter().flat_map(|s| [(s, false), (s, true)]) {
        let style = || -> Box<dyn Style> { if lively { Box::new(Lively::default()) } else { Box::new(Plain::default()) } };
        let mut s = screen_in(style(), style());
        s.ui.tick(1000);
        let f = find(&mut s.ui, "Find", shape);
        let ui = &mut s.ui;
        let mut clock = 1000;
        let mut kept = shot_ui(ui, SIZE);
        ui.take_damage();
        // goes over the damage of each step alone, and compares with all of it painted
        let mut step = |ui: &mut Ui, kept: &mut uui_testkit::Shot, what: &str| {
            let damage = ui.take_damage();
            let now = shot_ui(ui, SIZE);
            for d in &damage {
                for y in d[1]..d[3] {
                    for x in d[0]..d[2] {
                        kept.pixels[(y * SIZE.0 + x) as usize] = now.at(x, y);
                    }
                }
            }
            assert!(kept.pixels == now.pixels, "{shape:?} {lively}: {what}");
            clock += 40;
            ui.tick(clock);
            damage
        };
        let from = title(ui, f.nodes.dialog);
        down(ui, from);
        step(ui, &mut kept, "taken");
        for by in [3, 40, 90] {
            go(ui, (from.0 - by, from.1 + by));
            step(ui, &mut kept, "carried");
        }
        ui.pointer_up(from.0 - 90, from.1 + 90);
        step(ui, &mut kept, "let go");
        click(ui, s.first);
        step(ui, &mut kept, "below");
        press(ui, Key::Function(6));
        step(ui, &mut kept, "back");
        // what was on its way is there
        for _ in 0..40 {
            step(ui, &mut kept, "rests");
        }
        press(ui, Key::Tab);
        let damage = step(ui, &mut kept, "inside");
        let r = ui.rect(f.nodes.dialog);
        assert!(damage.iter().map(|d| (d[2] - d[0]) * (d[3] - d[1])).sum::<i32>() < (r[2] - r[0]) * (r[3] - r[1]), "not all of it");
        assert_partial_repaint(ui, SIZE);
        press(ui, Key::Escape);
        for _ in 0..20 {
            step(ui, &mut kept, "closed");
        }
    }
}

#[test]
fn its_title_tells_where_the_keyboard_is() {
    let look = Recorder::default();
    let mut s = screen_in(Box::new(Plain::default()), Box::new(look.clone()));
    let f = find(&mut s.ui, "Find", DialogShape::WindowsClassic);
    let active = |ui: &mut Ui| {
        look.log.borrow_mut().clear();
        _ = shot_ui(ui, SIZE);
        look.painted(|c| matches!(c, Common::WindowBack { .. }))[0].1.has(State::ACTIVE)
    };
    assert!(active(&mut s.ui));
    s.ui.focus_on(Some(s.first));
    assert!(!active(&mut s.ui));
    // its menu is of it
    click(&mut s.ui, f.menu);
    assert!(active(&mut s.ui) && s.ui.focus() != Some(f.menu));
    click(&mut s.ui, s.menu);
    click(&mut s.ui, s.menu);
    assert!(!active(&mut s.ui));
}

#[test]
fn without_a_text_it_keeps_no_line_for_one() {
    for shape in SHAPES {
        let height = |stays: bool| {
            let mut s = screen();
            let d = Dialog::new("Find", "").shape(shape).button(1, "Next", ButtonRole::Affirmative);
            let nodes = if stays { d.stays_open() } else { d }.show(&mut s.ui);
            let field = s.ui.add(nodes.body, Push::new("Word"));
            s.ui.layout();
            let (all, r, foot) = (s.ui.rect(nodes.dialog), s.ui.rect(field), s.ui.rect(nodes.buttons[0]));
            assert!(all[1] < r[1] && r[3] < foot[1], "{shape:?}: {all:?} {r:?} {foot:?}");
            all[3] - all[1]
        };
        // the icon of macOS is higher than a line
        assert!(height(true) < height(false) || shape == DialogShape::Macos, "{shape:?}");
    }
}

#[test]
fn escape_while_it_is_carried_only_puts_it_back() {
    let mut s = screen();
    let f = find(&mut s.ui, "Find", DialogShape::Windows);
    let (r, from) = (s.ui.rect(f.nodes.dialog), title(&s.ui, f.nodes.dialog));
    actions(&mut s.ui);
    down(&mut s.ui, from);
    go(&mut s.ui, (from.0 + 50, from.1 + 40));
    s.ui.layout();
    assert_eq!(s.ui.rect(f.nodes.dialog), moved(r, (50, 40)));
    press(&mut s.ui, Key::Escape);
    go(&mut s.ui, (from.0 + 60, from.1 + 40));
    s.ui.pointer_up(from.0 + 60, from.1 + 40);
    s.ui.layout();
    assert_eq!((s.ui.rect(f.nodes.dialog), s.ui.layer_count(), actions(&mut s.ui)), (r, 1, vec![]));
    // and then it closes as before
    s.ui.focus_on(Some(f.word));
    press(&mut s.ui, Key::Escape);
    assert_eq!(s.ui.layer_count(), 0);
}

#[test]
fn it_tells_that_it_moved_only_when_it_did() {
    let mut s = screen();
    let f = find(&mut s.ui, "Find", DialogShape::Windows);
    s.ui.move_layer(f.nodes.dialog, i32::MIN, i32::MIN);
    s.ui.layout();
    actions(&mut s.ui);
    drag(&mut s.ui, f.nodes.dialog, (-5, -5));
    assert_eq!((s.ui.rect(f.nodes.dialog)[..2].to_vec(), actions(&mut s.ui)), (vec![0, 0], vec![]));
    drag(&mut s.ui, f.nodes.dialog, (5, 5));
    assert_eq!(actions(&mut s.ui), [Action::Moved]);
    s.ui.set_direction(Direction::Rtl);
    for x in [i32::MIN, i32::MAX] {
        s.ui.move_layer(f.nodes.dialog, x, 0);
        s.ui.layout();
        let r = s.ui.rect(f.nodes.dialog);
        assert_eq!(if x < 0 { r[0] } else { r[2] }, if x < 0 { 0 } else { SIZE.0 });
    }
}

#[test]
fn over_a_modal_dialog_the_keyboard_goes_back_to_who_had_it_there() {
    for by_press in [false, true] {
        let mut s = screen();
        let nodes = Dialog::new("Options", "").button(9, "Close", ButtonRole::Cancel).show(&mut s.ui);
        let label = s.ui.add(nodes.body, Label::new("Only text"));
        s.ui.add(nodes.body, Push::new("One"));
        let two = s.ui.add(nodes.body, Push::new("Two"));
        s.ui.layout();
        s.ui.focus_on(Some(two));
        let f = find(&mut s.ui, "Find", DialogShape::Windows);
        s.ui.move_layer(f.nodes.dialog, i32::MAX, i32::MAX);
        s.ui.layout();
        if by_press {
            let r = s.ui.rect(label);
            down(&mut s.ui, (r[0] + 2, r[1] + 2));
            s.ui.pointer_up(r[0] + 2, r[1] + 2);
        } else {
            press(&mut s.ui, Key::Function(6));
        }
        assert_eq!(s.ui.focus(), Some(two), "by a press: {by_press}");
    }
}
