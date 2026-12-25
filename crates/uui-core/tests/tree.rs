// SPDX-License-Identifier: MPL-2.0

//! Layout, input, focus and layers, with a plain theme and a plain widget.

use uui_core::*;
use uui_testkit::{assert_partial_repaint, click, press, shot, shot_ui, ui};

#[derive(Default)]
struct Plain {
    tuning: Tuning,
    /// How far the focus ring of a button could go.
    spill: i32,
}

impl Theme for Plain {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, _: &[ColorRef]) -> Drawn {
        if part == Part::PushButton {
            shape::fill_round(t, r, shape::Corners::all(4), shape::Brush::Gloss(0xFFFFFF, 0xEEEEEE, 0xDDDDDD, 0xAAAAAA), Default::default());
            shape::stroke_round(t, r, shape::Corners::all(4), 1, if s.has(State::FOCUSED) { 0xFF0000 } else { 0x333333 }, Default::default());
            return Drawn::Done;
        }
        if matches!(part, Part::Scroll { .. }) {
            t.fill(r, 0x808080);
            return Drawn::Done;
        }
        Drawn::NotDrawn
    }
    fn content(&self, _: Part, r: Rect, _: State) -> Rect {
        r
    }
    fn label(&self, _: Part, _: State, _: &[ColorRef]) -> Label {
        Label { color: 0, emboss: None }
    }
    fn preferred(&self, _: Part) -> Option<(i32, i32)> {
        None
    }
    fn metric(&self, _: Metric) -> Option<i32> {
        None
    }
    fn default_colors(&self) -> &[ColorRef] {
        &[]
    }
}

impl Style for Plain {
    fn draws(&self, _: Common) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "Plain"
    }
    fn tuning(&self) -> &Tuning {
        &self.tuning
    }
    fn tuning_mut(&mut self) -> &mut Tuning {
        &mut self.tuning
    }
    fn spill(&self) -> i32 {
        self.spill
    }
    fn reach(&self, part: Part) -> i32 {
        if part == Part::PushButton { 0 } else { self.spill }
    }
    fn takes_ink(&self, part: Part, _: State) -> bool {
        part == Part::PushButton
    }
    /// A bar that grows 1 pixel in 10 ms up to 10, and goes 100 ms after the
    /// release.
    fn ink_step(&self, _: Part, _: Rect, ink: &Ink) -> InkStep {
        match ink.left {
            Some(l) if l >= 100 => InkStep::Done,
            None if ink.age >= 100 => InkStep::Held,
            _ => InkStep::Moving,
        }
    }
    /// Each press in a line of its own, from the top.
    fn draw_ink(&self, t: &mut dyn Target, _: Part, r: Rect, _: State, inks: &[Ink]) {
        t.fill(r, 0xFFFFFF);
        for (i, ink) in inks.iter().enumerate() {
            let y = if inks.len() == 1 { (r[1], r[3]) } else { (r[1] + i as i32, r[1] + i as i32 + 1) };
            t.fill([r[0], y.0, r[0] + (ink.age / 10).min(10) as i32, y.1], 0x00FF00);
        }
    }
    fn own_corner(&self, _: Corner) -> i32 {
        4
    }
    fn own_text(&self, _: TextRole) -> TextStyle {
        TextStyle { faces: &["x"], size: 12, weight: 400, line: 16, smooth: true }
    }
    fn own_size(&self, _: Size) -> Option<i32> {
        Some(16)
    }
    fn own_color(&self, _: ColorRole) -> Rgb {
        0
    }
    fn caption(&self) -> CaptionShape {
        CaptionShape::BASE
    }
}

/// A box of 60 by 20 that reports clicks and opens a layer on Space.
struct Press;

impl Widget for Press {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 20)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::Button(ButtonKind::Outlined), cx.rect, cx.state);
    }
    fn focusable(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, e: Event) -> bool {
        match e {
            Event::Down { .. } => true,
            Event::Up { inside, .. } => {
                if inside {
                    cx.emit(Action::Click);
                }
                true
            }
            Event::Key(Key::Space, _) => {
                let how = Layer { anchor: Anchor::Below { r: cx.rect, match_width: true }, modal: false, light: true, takes_focus: true };
                cx.open(Press, how);
                true
            }
            Event::Layer(a) => {
                if a == Action::Click {
                    cx.close_owned();
                }
                cx.emit(if a == Action::Click { Action::Select(7) } else { a });
                true
            }
            _ => false,
        }
    }
}

fn down(ui: &mut Ui, x: i32, y: i32) {
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
}

fn tree(root: impl Widget) -> Ui {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 100), root);
    // without a clock no press is shown moving
    ui.tick(0);
    ui
}

#[test]
fn flex_shares_the_free_space() {
    let mut ui = tree(Flex::row().gap(10).pad(5));
    let root = ui.root();
    let a = ui.add(root, Press);
    let b = ui.add(root, Spacer(0));
    let c = ui.add(root, Press);
    ui.set_grow(b, 1);
    ui.layout();
    assert_eq!(ui.rect(a), [5, 40, 65, 60]);
    assert_eq!(ui.rect(c), [135, 40, 195, 60]);
    ui.set_visible(b, false);
    ui.layout();
    assert_eq!(ui.rect(c), [75, 40, 135, 60]);
}

#[test]
fn tab_goes_around_and_skips_disabled() {
    let mut ui = tree(Flex::column());
    let root = ui.root();
    let ids = [ui.add(root, Press), ui.add(root, Press), ui.add(root, Press)];
    ui.set_enabled(ids[1], false);
    for want in [ids[0], ids[2], ids[0]] {
        press(&mut ui, Key::Tab);
        assert_eq!(ui.focus(), Some(want));
    }
    click(&mut ui, ids[1]);
    assert_eq!(ui.poll(), None);
    click(&mut ui, ids[2]);
    assert_eq!(ui.poll(), Some(UiEvent { source: ids[2], action: Action::Click }));
}

#[test]
fn a_layer_talks_to_its_owner_and_gives_the_focus_back() {
    let mut ui = tree(Flex::column().align(Align::Start));
    let root = ui.root();
    let a = ui.add(root, Press);
    press(&mut ui, Key::Tab);
    press(&mut ui, Key::Space);
    assert_eq!(ui.layer_count(), 1);
    assert_ne!(ui.focus(), Some(a));
    // the layer is below the owner: a click in it chooses and closes
    down(&mut ui, 10, 30);
    ui.pointer_up(10, 30);
    assert_eq!(ui.poll(), Some(UiEvent { source: a, action: Action::Select(7) }));
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(a)));
    // Escape, and a press outside, dismiss it
    press(&mut ui, Key::Space);
    press(&mut ui, Key::Escape);
    assert_eq!(ui.poll().map(|e| e.action), Some(Action::Dismiss));
    press(&mut ui, Key::Space);
    down(&mut ui, 190, 90);
    assert_eq!((ui.layer_count(), ui.poll().map(|e| e.action)), (0, Some(Action::Dismiss)));
}

#[test]
fn scroll_moves_the_content_and_partial_painting_matches() {
    let mut ui = tree(Scroll::new());
    let root = ui.root();
    let column = ui.add(root, Flex::column().gap(4));
    let ids: Vec<_> = (0..12).map(|_| ui.add(column, Press)).collect();
    ui.layout();
    ui.wheel(10, 10, 50);
    ui.layout();
    assert_eq!(ui.rect(ids[0])[1], -50);
    ui.wheel(10, 10, 5000);
    ui.layout();
    assert_eq!(ui.rect(ids[11])[3], 100);
    assert_partial_repaint(&mut ui, (200, 100));
}

#[test]
fn shapes_match_their_reference() {
    use shape::*;
    let image = shot(200, 80, 0xFFFFFF, |t| {
        shadow(t, [10, 10, 60, 40], 6, 10, 3, 90);
        fill_round(t, [10, 10, 60, 40], Corners::all(6), Brush::Vertical(0x4A7FD4, 0x2655AE), Smoothing::Smooth);
        stroke_round(t, [70, 10, 120, 40], Corners::top(8), 2, 0xEF8F2C, Smoothing::Smooth);
        fill_round(t, [130, 10, 190, 40], Corners::FULL, Brush::Banded(0xFFFFFF, 0x3E9A47, 4), Smoothing::Hard);
        ring16(t, 30 * 16, 60 * 16, 10 * 16, 32, 0x1E2633, Smoothing::Smooth);
        arc16(t, (60 * 16, 60 * 16), 10 * 16, 48, 0, 96, 0xB93D33, Smoothing::Smooth);
        line16(t, (80 * 16, 50 * 16), (100 * 16, 70 * 16), 32, 0x1E2633, Smoothing::Smooth);
        polygon16(t, &[(110 * 16, 70 * 16), (120 * 16, 50 * 16), (130 * 16, 70 * 16)], 0x1E2633, Smoothing::Smooth);
        blend_round(t, [140, 48, 190, 72], Corners::all(12), 0x2655AE, 100, Smoothing::Smooth);
    });
    uui_testkit::check(env!("CARGO_MANIFEST_DIR"), "shapes", &image);
}

#[test]
fn a_window_paints_every_pixel_it_owns() {
    let mut ui = tree(Press);
    let image = shot_ui(&mut ui, (60, 20));
    assert_eq!(image.at(30, 0), 0x333333);
    assert!(image.at(0, 0) >> 16 > 0x33);
}

/// Opens a layer below itself when pressed; the layer is another one of these.
#[derive(Default)]
struct Opener {
    heard: Vec<Event>,
}

impl Widget for Opener {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 20)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, e: Event) -> bool {
        self.heard.push(e);
        if matches!(e, Event::Down { .. }) && cx.rect[1] < 40 {
            let how = Layer { anchor: Anchor::Below { r: cx.rect, match_width: false }, modal: false, light: true, takes_focus: true };
            cx.open(Opener::default(), how);
        }
        matches!(e, Event::Down { .. } | Event::Move { .. })
    }
}

#[test]
fn stacked_light_layers_stay_reachable() {
    let mut ui = tree(Flex::column().align(Align::Start));
    let root = ui.root();
    let bar = ui.add(root, Opener::default());
    ui.layout();
    down(&mut ui, 5, 5);
    ui.pointer_up(5, 5);
    // opened on the press, the layer keeps the focus
    let menu = ui.focus().expect("focus in the layer");
    assert_ne!(menu, bar);
    down(&mut ui, 5, 25);
    ui.pointer_up(5, 25);
    let submenu = ui.focus().expect("focus in the second layer");
    assert_eq!(ui.layer_count(), 2);
    // the menu and the bar still hear the pointer
    for (id, y) in [(submenu, 45), (menu, 25), (bar, 5)] {
        ui.pointer_move(7, y);
        assert_eq!(ui.get::<Opener>(id).and_then(|o| o.heard.last().copied()), Some(Event::Move { x: 7, y }));
    }
    // removing the owner takes the layers with it
    ui.remove(bar);
    assert_eq!(ui.layer_count(), 0);
}

#[test]
fn a_dialog_filled_after_opening_gets_the_focus() {
    let mut ui = tree(Flex::column());
    let how = Layer { anchor: Anchor::Centre, modal: true, light: false, takes_focus: true };
    let dialog = ui.open_layer(Box::new(Flex::row()), how, None);
    let ok = ui.add(dialog, Press);
    ui.layout();
    assert_eq!(ui.focus(), Some(ok));
}

#[test]
fn keyboard_focus_scrolls_into_view() {
    let mut ui = tree(Scroll::new());
    let root = ui.root();
    let column = ui.add(root, Flex::column());
    let ids: Vec<_> = (0..20).map(|_| ui.add(column, Press)).collect();
    ui.key(Key::Tab, Mods { shift: true, ..Mods::default() });
    ui.layout();
    assert_eq!((ui.focus(), ui.rect(ids[19])[3]), (Some(ids[19]), 100));
}

#[test]
fn a_long_content_does_not_overflow() {
    let mut bar = ScrollBar::default();
    let view = [0, 0, 100, 900];
    bar.scroll_to(3_000_000);
    let ui = tree(Spacer(0));
    assert_eq!(bar.event(&ui.env, view, 4_000_000, Event::Wheel(20)), Some(true));
    assert_eq!(bar.offset(view, 4_000_000), 3_000_020);
}

/// A press that takes the focus, or a message that does not.
fn layer(modal: bool, light: bool, takes_focus: bool) -> Layer {
    Layer { anchor: Anchor::Centre, modal, light, takes_focus }
}

#[test]
fn tab_leaves_at_the_ends_unless_a_layer_holds_the_focus() {
    let mut ui = tree(Flex::column());
    let root = ui.root();
    let ids = [ui.add(root, Press), ui.add(root, Press)];
    assert!(ui.tab(false) && ui.tab(false));
    assert_eq!(ui.focus(), Some(ids[1]));
    assert_eq!((ui.tab(false), ui.focus()), (false, None));
    assert!(ui.tab(true));
    assert_eq!(ui.focus(), Some(ids[1]));
    // a message is a layer that does not hold the focus: it is the last stop
    let message = ui.open_layer(Box::new(Press), layer(false, false, false), None);
    assert!(ui.tab(false) && ui.focus() == Some(message));
    assert_eq!((ui.tab(false), ui.focus()), (false, None));
    let dialog = ui.open_layer(Box::new(Press), layer(true, false, true), None);
    assert!(ui.tab(false) && ui.tab(true));
    assert_eq!(ui.focus(), Some(dialog));
}

#[test]
fn light_layers_close_when_the_size_changes() {
    let mut ui = tree(Flex::column().align(Align::Start));
    let root = ui.root();
    let a = ui.add(root, Press);
    ui.open_layer(Box::new(Press), layer(false, false, false), None);
    press(&mut ui, Key::Tab);
    press(&mut ui, Key::Space);
    assert_eq!(ui.layer_count(), 2);
    ui.resize(200, 100);
    assert_eq!(ui.layer_count(), 2);
    ui.resize(210, 100);
    assert_eq!((ui.layer_count(), ui.focus()), (1, Some(a)));
    assert_eq!(ui.poll(), Some(UiEvent { source: a, action: Action::Dismiss }));
}

#[test]
fn removing_the_focus_passes_it_on() {
    let mut ui = tree(Flex::column());
    let root = ui.root();
    let group = ui.add(root, Flex::column());
    let ids = [ui.add(group, Press), ui.add(group, Press), ui.add(root, Press)];
    ui.focus_on(Some(ids[0]));
    ui.remove(ids[0]);
    assert_eq!(ui.focus(), Some(ids[1]));
    ui.clear(group);
    assert_eq!(ui.focus(), Some(ids[2]));
    let last = ui.add(root, Press);
    ui.focus_on(Some(last));
    ui.remove(last);
    assert_eq!(ui.focus(), Some(ids[2]));
    ui.remove(ids[2]);
    assert_eq!(ui.focus(), None);
}

#[test]
fn the_secondary_button_does_not_drag() {
    let mut ui = tree(Scroll::new());
    let root = ui.root();
    let column = ui.add(root, Flex::column());
    let first = ui.add(column, Press);
    (0..20).for_each(|_| _ = ui.add(column, Press));
    ui.layout();
    for (button, moved) in [(Button::Secondary, false), (Button::Main, true)] {
        ui.pointer_down(190, 5, 1, button, Mods::default());
        ui.pointer_move(190, 60);
        ui.layout();
        assert_eq!(ui.rect(first)[1] < 0, moved);
    }
}

/// Remembers the last item activated.
struct Items(usize, Option<usize>);

impl Widget for Items {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 20)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn event(&mut self, _: &mut EventCx<'_>, e: Event) -> bool {
        if let Event::Item(i) = e {
            self.1 = Some(i);
        }
        true
    }
    fn access_items(&self, _: &mut Env, r: Rect) -> Vec<AccessItem> {
        (0..self.0).map(|index| AccessItem { index, rect: r, depth: 0, access: Access::default() }).collect()
    }
}

#[test]
fn assistive_technology_activates_and_focuses() {
    let mut ui = tree(Flex::column().align(Align::Start));
    let root = ui.root();
    let (plain, list) = (ui.add(root, Items(0, None)), ui.add(root, Items(3, None)));
    let last = |ui: &Ui, id| ui.get::<Items>(id).and_then(|i| i.1);
    ui.activate_node(plain);
    assert_eq!((last(&ui, plain), ui.focus()), (Some(0), Some(plain)));
    // the component itself has no action when its items have
    ui.activate_node(list);
    assert_eq!((last(&ui, list), ui.focus()), (None, Some(list)));
    ui.activate_item(list, 2);
    assert_eq!(last(&ui, list), Some(2));
    // nothing below a dialog answers
    ui.open_layer(Box::new(Press), layer(true, false, true), None);
    ui.activate_item(list, 1);
    assert_eq!(last(&ui, list), Some(2));
}

#[test]
fn lines_break_at_spaces_and_inside_long_words() {
    let mut ui = tree(Spacer(0));
    // each character takes 6 pixels
    let mut lines = |text: &'static str, width| -> Vec<&str> { ui.env.wrap(TextRole::Body, text, width).iter().map(|&(a, b)| &text[a..b]).collect() };
    assert_eq!(lines("one two\n\nthree", 30), ["one ", "two", "", "three"]);
    assert_eq!(lines("a abcdefgh", 30), ["a ", "abcde", "fgh"]);
    assert_eq!(lines("éééé", 12), ["éé", "éé"]);
    assert_eq!(lines("", 12), [""]);
}

#[test]
fn a_press_is_shown_until_its_theme_ends_it() {
    let mut ui = tree(Press);
    let green = |ui: &mut Ui| {
        let damage = ui.take_damage();
        let s = shot(200, 100, 0, |t| ui.paint(t));
        ((0..200).filter(|x| s.at(*x, 10) == 0x00FF00).count(), damage)
    };
    ui.tick(1000);
    green(&mut ui);
    down(&mut ui, 30, 10);
    ui.tick(1050);
    assert_eq!(green(&mut ui).0, 5);
    ui.tick(1100);
    assert!(ui.needs_paint());
    assert_eq!(green(&mut ui), (10, vec![[0, 0, 200, 100]]));
    // held: nothing moves, and nothing is painted
    ui.tick(1500);
    assert!(!ui.needs_paint());
    ui.pointer_up(30, 10);
    ui.tick(1550);
    assert_eq!(green(&mut ui).0, 10);
    ui.tick(1600);
    assert_eq!(green(&mut ui).0, 0);
    green(&mut ui);
    assert!(!ui.needs_paint());
    // from the keyboard it is released at once; with less motion there is none
    ui.set_system_motion(false);
    down(&mut ui, 30, 10);
    assert_eq!(green(&mut ui).0, 0);
}

/// A press goes on to its end when another comes, on the same component or on another.
#[test]
fn several_presses_are_shown_at_a_time() {
    let mut ui = tree(Flex::column());
    let one = ui.add(ui.root(), Press);
    ui.add(ui.root(), Press);
    let _ = one;
    let shown = |ui: &mut Ui, y: i32| {
        let s = shot(200, 100, 0, |t| ui.paint(t));
        (0..200).filter(|x| s.at(*x, y) == 0x00FF00).count()
    };
    ui.tick(1000);
    shown(&mut ui, 0);
    down(&mut ui, 30, 10);
    shown(&mut ui, 0);
    ui.tick(1050);
    ui.pointer_up(30, 10);
    // the same one again, 20 ms after: the lines of both
    ui.tick(1070);
    down(&mut ui, 30, 10);
    ui.tick(1090);
    assert_eq!([shown(&mut ui, 0), shown(&mut ui, 1), shown(&mut ui, 2)], [9, 2, 0]);
    ui.pointer_up(30, 10);
    // and the other component
    down(&mut ui, 30, 30);
    ui.tick(1140);
    assert_eq!([shown(&mut ui, 0), shown(&mut ui, 1), shown(&mut ui, 30)], [10, 7, 5]);
    // the first ends 100 ms after it was released, and the second goes on
    ui.tick(1150);
    assert_eq!([shown(&mut ui, 0), shown(&mut ui, 30)], [8, 6]);
    ui.pointer_up(30, 30);
    ui.tick(1300);
    ui.take_damage();
    assert_eq!([shown(&mut ui, 0), shown(&mut ui, 30)], [0, 0]);
    ui.take_damage();
    assert_eq!(shown(&mut ui, 0), 0);
    assert!(!ui.needs_paint());
    // more than are kept: the oldest leaves its place
    for i in 0..20 {
        ui.tick(2000 + i);
        down(&mut ui, 30, 10);
        shown(&mut ui, 0);
        ui.pointer_up(30, 10);
    }
    ui.tick(2060);
    assert!(shown(&mut ui, 0) > 0);
}

#[test]
fn the_scale_keeps_equal_things_equal() {
    for percent in [100, 125, 150, 175, 200, 300] {
        let mut ui = tree(Flex::column().pad(3).gap(5));
        let boxes: Vec<NodeId> = (0..9).map(|_| ui.add(ui.root(), Flex::row().width(7).height(11))).collect();
        ui.set_scale(Scale::ratio(percent, 100));
        ui.resize(2000, 2000);
        ui.layout();
        let height = ui.env.px(11);
        let gap = ui.env.px(5);
        for pair in boxes.windows(2) {
            let (a, b) = (ui.rect(pair[0]), ui.rect(pair[1]));
            assert_eq!((a[3] - a[1], b[1] - a[3]), (height, gap), "at {percent} %");
        }
    }
}

#[test]
fn capitals_are_in_the_middle() {
    let mut ui = tree(Stack);
    for percent in [100, 125, 150, 175, 200] {
        ui.set_scale(Scale::ratio(percent, 100));
        for height in 12..80 {
            let r = [0, 7, 100, 7 + height];
            let s = shot(100, 100, 0xFFFFFF, |t| ui.env.draw_text(t, TextRole::Body, "H", r, Align::Start, 0));
            let rows: Vec<i32> = (0..100).filter(|y| s.at(1, *y) == 0).collect();
            let (above, below) = (rows[0] - r[1], r[3] - 1 - rows[rows.len() - 1]);
            assert!((above - below).abs() <= 1, "{above} above and {below} below in {height} at {percent} %");
        }
    }
}

#[test]
fn a_token_changes_the_layout_and_comes_back() {
    let mut ui = tree(Stack);
    assert!(ui.set_token("uui.size.button", Some(Value::Px(30))));
    assert_eq!((ui.env.size(Size::Button), ui.env.size(Size::Row)), (30, 16));
    assert!(!ui.set_token("uui.size.nothing", Some(Value::Px(30))));
    assert!(!ui.set_token("uui.size.button", Some(Value::Color(0))));
    assert!(ui.set_token("uui.size.button", None));
    assert_eq!(ui.env.size(Size::Button), 16);
}

/// Paints what changed until nothing moves; false when it never ends.
fn settles(ui: &mut Ui, from: u32) -> bool {
    (1..200).any(|i| {
        ui.tick(from + i * 10);
        for d in ui.take_damage() {
            let _ = shot(200, 100, 0, |t| {
                t.set_clip(d);
                ui.paint(t);
            });
        }
        !ui.needs_paint()
    })
}

#[test]
fn a_press_that_shows_no_more_ends() {
    let rows = |ui: &mut Ui| {
        let root = ui.root();
        let column = ui.add(root, Flex::column().gap(4));
        (0..12).map(|_| ui.add(column, Press)).collect::<Vec<_>>()
    };
    // scrolled away while its theme still moves it
    let mut ui = tree(Scroll::new());
    rows(&mut ui);
    let _ = shot_ui(&mut ui, (200, 100));
    down(&mut ui, 10, 10);
    ui.pointer_up(10, 10);
    let _ = shot_ui(&mut ui, (200, 100));
    assert!(ui.needs_paint());
    ui.wheel(10, 10, 150);
    assert!(settles(&mut ui, 0));
    // out of a window that got smaller
    let mut ui = tree(Flex::column().gap(4));
    let root = ui.root();
    let ids: Vec<_> = (0..4).map(|_| ui.add(root, Press)).collect();
    let _ = shot_ui(&mut ui, (200, 100));
    let y = ui.rect(ids[3])[1] + 5;
    down(&mut ui, 10, y);
    let _ = shot_ui(&mut ui, (200, 100));
    ui.resize(200, y - 10);
    assert!(settles(&mut ui, 0));
}

/// Tells when it lets go, and what it was asked.
#[derive(Default)]
struct Held {
    ups: Vec<(i32, i32, bool)>,
    quiet: bool,
}

impl Widget for Held {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 20)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::Button(ButtonKind::Outlined), cx.rect, cx.state);
    }
    fn focusable(&self) -> bool {
        true
    }
    fn tip(&self) -> Option<&str> {
        Some("Held")
    }
    fn event(&mut self, cx: &mut EventCx<'_>, e: Event) -> bool {
        match e {
            Event::Down { .. } if self.quiet => cx.no_ink(),
            Event::Up { x, y, inside } => self.ups.push((x, y, inside)),
            _ => {}
        }
        matches!(e, Event::Down { .. } | Event::Up { .. })
    }
}

#[test]
fn a_press_ends_without_acting_when_its_widget_cannot_answer() {
    type Way<'a> = &'a dyn Fn(&mut Ui, NodeId);
    let ways: [Way; 4] = [
        &|ui, id| ui.set_enabled(id, false),
        &|ui, id| ui.set_visible(id, false),
        &|ui, _| _ = ui.open_layer(Box::new(Press), layer(true, false, true), None),
        // the release was lost: the button went up outside of the window
        &|ui, _| down(ui, 150, 90),
    ];
    for (i, way) in ways.into_iter().enumerate() {
        let mut ui = tree(Flex::column().align(Align::Start));
        let root = ui.root();
        let id = ui.add(root, Held::default());
        ui.layout();
        down(&mut ui, 10, 10);
        way(&mut ui, id);
        let ups = ui.get::<Held>(id).unwrap().ups.clone();
        assert!(matches!(ups[..], [(x, y, false)] if x < -1000 && y < -1000), "way {i}: {ups:?}");
        ui.pointer_up(10, 10);
        assert_eq!(ui.get::<Held>(id).unwrap().ups.len(), 1, "way {i}");
    }
}

#[test]
fn a_press_may_ask_not_to_be_shown() {
    for quiet in [false, true] {
        let mut ui = tree(Held { quiet, ..Held::default() });
        let _ = shot_ui(&mut ui, (200, 100));
        down(&mut ui, 30, 10);
        ui.tick(50);
        let s = shot_ui(&mut ui, (200, 100));
        assert_eq!(s.at(2, 50) == 0x00FF00, !quiet);
    }
}

#[test]
fn what_comes_under_a_resting_pointer_is_hot() {
    let mut ui = tree(Scroll::new());
    let root = ui.root();
    let column = ui.add(root, Flex::column());
    (0..12).for_each(|_| _ = ui.add(column, Press));
    let hot = |ui: &mut Ui| {
        let _ = ui.take_damage();
        ui.pointer_move(10, 11);
        // nothing changes when it was hot already
        ui.take_damage().is_empty()
    };
    ui.pointer_move(10, 10);
    ui.wheel(10, 10, 40);
    assert!(hot(&mut ui));
    // a component that goes gives its place to the next
    let first = ui.children(column)[0];
    ui.remove(first);
    ui.layout();
    assert!(hot(&mut ui));
}

#[test]
fn the_tooltip_of_a_hidden_component_goes() {
    let mut ui = tree(Flex::column().align(Align::Start));
    let root = ui.root();
    let id = ui.add(root, Held::default());
    ui.layout();
    let before = shot_ui(&mut ui, (200, 100));
    ui.pointer_move(10, 10);
    ui.tick(1000);
    let shown = shot_ui(&mut ui, (200, 100));
    assert!(shown != before);
    ui.set_visible(id, false);
    assert!(shot_ui(&mut ui, (200, 100)).pixels.iter().all(|c| *c == before.at(150, 90)));
}

/// Wants 90 high, and takes less down to its own least.
struct Shrinks(i32);

impl Widget for Shrinks {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (40, 90.min(max.1).max(self.0))
    }
}

#[test]
fn a_popup_shrinks_to_one_side_of_its_field() {
    let place = |least, r| {
        let mut ui = tree(Press);
        let how = Layer { anchor: Anchor::Below { r, match_width: false }, modal: false, light: true, takes_focus: false };
        let id = ui.open_layer(Box::new(Shrinks(least)), how, None);
        ui.rect(id)
    };
    assert_eq!(place(20, [0, 30, 60, 50]), [0, 50, 40, 100]);
    assert_eq!(place(20, [0, 60, 60, 80]), [0, 0, 40, 60]);
    // one that cannot be that short stays in the window
    assert_eq!(place(80, [0, 30, 60, 50]), [0, 10, 40, 100]);
}

#[test]
fn a_bar_in_no_room_does_nothing() {
    let env = tree(Press).env;
    for h in -40..40 {
        for content in [-5, 0, 1, 30, 1000] {
            let mut bar = ScrollBar::default();
            let view = [0, 10, 100, 10 + h];
            bar.scroll_to(20);
            assert!((0..=content.max(0)).contains(&bar.offset(view, content)));
            assert_eq!(bar.thickness(&env, view, content) > 0, content > h.max(0));
            bar.event(&env, view, content, Event::Wheel(10));
            bar.event(&env, view, content, Event::Down { x: 95, y: 10, count: 1, button: Button::Main, mods: Mods::default() });
        }
    }
}

/// Opens a box, and presses it with an arrow key.
struct Teller;

impl Widget for Teller {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 20)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, e: Event) -> bool {
        match e {
            Event::Key(Key::Space, _) => {
                cx.open(Press, Layer { anchor: Anchor::Below { r: cx.rect, match_width: true }, modal: false, light: true, takes_focus: false });
            }
            Event::Key(Key::Down, _) => cx.tell_owned(Event::Up { x: 0, y: 0, inside: true }),
            Event::Layer(a) => cx.emit(a),
            _ => return false,
        }
        true
    }
}

#[test]
fn a_field_talks_to_the_list_it_opened() {
    let mut ui = tree(Teller);
    let root = ui.root();
    ui.layout();
    ui.focus_on(Some(root));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Space);
    assert!(ui.poll().is_none());
    press(&mut ui, Key::Down);
    assert_eq!(ui.poll(), Some(UiEvent { source: root, action: Action::Click }));
    assert_eq!((ui.layer_count(), ui.focus()), (1, Some(root)));
}

#[test]
fn a_hover_paints_no_more_than_the_part_reaches() {
    let mut ui = ui(Box::new(Plain { spill: 30, ..Plain::default() }), Box::new(Plain::default()), (200, 100), Flex::column().align(Align::Start));
    let root = ui.root();
    let id = ui.add(root, Press);
    let hover = |ui: &mut Ui| {
        ui.take_damage();
        ui.pointer_move(10, 10);
        let on = ui.take_damage();
        ui.pointer_leave();
        on
    };
    // not known before all of it is painted
    assert_eq!(hover(&mut ui), [[0, 0, 90, 50]]);
    let _ = shot_ui(&mut ui, (200, 100));
    assert_eq!(hover(&mut ui), [[0, 0, 64, 24]]);
    // the app may have changed what it paints
    ui.get_mut::<Press>(id);
    assert_eq!(hover(&mut ui), [[0, 0, 90, 50]]);
}

/// The bar is told of the pointer anywhere over it, and of its thumb while it
/// is dragged; only the bar is painted again.
#[test]
fn a_scroll_bar_knows_that_the_pointer_is_over_it() {
    let look = uui_testkit::Recorder::default();
    let mut ui = ui(Box::new(look.clone()), Box::new(Plain::default()), (200, 100), Scroll::new());
    let column = ui.add(ui.root(), Flex::column().gap(4));
    (0..12).for_each(|_| _ = ui.add(column, Press));
    let near = |ui: &mut Ui| -> Vec<bool> {
        look.log.borrow_mut().clear();
        let _ = shot_ui(ui, (200, 100));
        look.log.borrow().iter().filter(|(p, ..)| matches!(p, Part::Scroll { .. })).map(|(.., s)| s.has(State::NEAR)).collect()
    };
    let rest = near(&mut ui);
    assert!(rest.len() >= 2 && rest.iter().all(|n| !n), "{rest:?}");
    ui.pointer_move(10, 50);
    ui.take_damage();
    // the end of the track, far from the thumb
    ui.pointer_move(195, 95);
    let changed = ui.take_damage();
    assert!(changed.iter().any(|r| r[2] == 200) && near(&mut ui).iter().all(|n| *n));
    // the bar is 15 wide
    assert!(changed.iter().filter(|r| r[2] == 200).all(|r| r[0] >= 200 - 15 - 2), "{changed:?}");
    // more movement over it changes nothing
    ui.take_damage();
    ui.pointer_move(194, 90);
    assert!(ui.take_damage().is_empty());
    // held, it stays open away from the bar
    ui.pointer_move(195, 5);
    ui.pointer_down(195, 5, 1, Button::Main, Mods::default());
    ui.pointer_move(100, 20);
    assert!(near(&mut ui).iter().all(|n| *n));
    ui.pointer_up(100, 20);
    assert!(near(&mut ui).iter().all(|n| !n));
    ui.pointer_move(195, 95);
    ui.pointer_leave();
    assert!(near(&mut ui).iter().all(|n| !n));
}

/// A widget that says it is a card.
struct Carded;

impl Widget for Carded {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        Flex::column().measure(cx, max)
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        Flex::column().arrange(cx, r);
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::Card(CardKind::Filled), cx.rect, cx.state);
    }
    fn card_under(&self, _: &Env, _: Rect, _: NodeId) -> bool {
        true
    }
}

/// What stands on a card is told so, at any depth, and the card itself is not.
#[test]
fn what_stands_on_a_card_is_told() {
    let look = uui_testkit::Recorder::default();
    let mut ui = ui(Box::new(look.clone()), Box::new(Plain::default()), (200, 100), Flex::column());
    let card = ui.add(ui.root(), Carded);
    let deep = ui.add(card, Flex::column());
    let inner = ui.add(deep, Carded);
    ui.add(inner, Press);
    let _ = shot_ui(&mut ui, (200, 100));
    let cards = look.painted(|c| matches!(c, Common::Card(_)));
    assert_eq!(cards.iter().map(|(_, s)| s.has(State::NESTED)).collect::<Vec<_>>(), [false, true]);
}

/// Paints some pixels out of its rectangle, more after a change.
struct Spread(i32);

impl Widget for Spread {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (40, 20)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let r = shape::inset(cx.rect, -self.0);
        cx.reaches(r);
        cx.target.fill(r, 0xFF_0000);
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        self.0 = 12;
        cx.relayout();
        matches!(event, Event::Text(_))
    }
}

#[test]
fn what_paints_farther_after_a_change_is_not_cut() {
    for (before, by_event) in [(0, false), (0, true), (8, false), (8, true)] {
        let theme = || Box::new(Plain { spill: 12, ..Plain::default() });
        let mut ui = ui(theme(), theme(), (100, 60), Flex::column().pad(20).align(Align::Start));
        let id = ui.add(ui.root(), Spread(before));
        let partial = shot(100, 60, 0, |t| {
            ui.paint(t);
            ui.take_damage();
            if by_event {
                ui.send(id, Event::Text('a'));
            } else {
                ui.get_mut::<Spread>(id).unwrap().0 = 12;
            }
            for clip in ui.take_damage() {
                t.set_clip(clip);
                ui.paint(t);
            }
        });
        assert!(partial == shot(100, 60, 0, |t| ui.paint(t)), "from {before}, in an event: {by_event}");
    }
}

/// Uses a press, is painted again for it, and has no part that shows it.
struct Quiet;

impl Widget for Quiet {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 20)
    }
    fn repaints_items(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let down = matches!(event, Event::Down { .. });
        if down {
            cx.redraw();
        }
        down
    }
}

#[test]
fn a_press_that_shows_nothing_asks_for_no_more_paints() {
    let mut ui = tree(Flex::column().align(Align::Start));
    ui.add(ui.root(), Quiet);
    let frame = |ui: &mut Ui| {
        for clip in ui.take_damage() {
            shot(200, 100, 0, |t| {
                t.set_clip(clip);
                ui.paint(t);
            });
        }
    };
    frame(&mut ui);
    down(&mut ui, 5, 5);
    frame(&mut ui);
    ui.pointer_up(5, 5);
    frame(&mut ui);
    assert!(!ui.needs_paint());
}

#[test]
fn removing_the_root_of_a_layer_closes_it() {
    let mut ui = tree(Flex::column().align(Align::Start));
    let before = ui.add(ui.root(), Press);
    ui.focus_on(Some(before));
    let dialog = ui.open_layer(Box::new(Press), layer(true, false, true), None);
    ui.remove(dialog);
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(before)));
    let after = ui.add(ui.root(), Press);
    ui.layout();
    assert_eq!(ui.rect(after), [0, 20, 60, 40]);
    click(&mut ui, after);
    assert_eq!(ui.poll(), Some(UiEvent { source: after, action: Action::Click }));
}

/// Gives a colour to what is under it, and counts how often it was asked.
struct Tints(std::rc::Rc<std::cell::Cell<u32>>);

impl Widget for Tints {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        Flex::column().measure(cx, max)
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        Flex::column().arrange(cx, r);
    }
    fn tints_children(&self) -> bool {
        self.0.set(self.0.get() + 1);
        true
    }
}

#[test]
fn a_parent_is_painted_again_once_for_all_that_moved() {
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut ui = tree(Tints(asked.clone()));
    let rows: Vec<_> = (0..50).map(|_| ui.add(ui.root(), Press)).collect();
    ui.layout();
    ui.set_visible(rows[0], false);
    asked.set(0);
    ui.layout();
    assert_eq!((asked.get(), ui.rect(rows[2])[1]), (1, 20));
}

#[test]
fn a_press_is_not_shown_little_by_little_in_a_hurry() {
    let mut ui = tree(Held::default());
    ui.tick(10);
    let before = shot_ui(&mut ui, (200, 100));
    let press = |ui: &mut Ui| {
        down(ui, 30, 10);
        ui.pointer_up(30, 10);
    };
    // it is on its way, and the window is not seen any more, or the machine is slow
    for end in [Ui::settle, |ui: &mut Ui| ui.hurry(true)] {
        press(&mut ui);
        ui.tick(60);
        assert!(shot_ui(&mut ui, (200, 100)) != before && ui.needs_paint());
        end(&mut ui);
        let _ = ui.take_damage();
        ui.pointer_leave();
        assert!(shot_ui(&mut ui, (200, 100)) == before && !ui.needs_paint());
    }
    // none starts
    press(&mut ui);
    let _ = shot_ui(&mut ui, (200, 100));
    ui.take_damage();
    assert!(!ui.needs_paint());
    ui.hurry(false);
    press(&mut ui);
    let _ = shot_ui(&mut ui, (200, 100));
    assert!(ui.needs_paint());
}

/// Notes the rectangles of its children in every event.
struct Counts(std::rc::Rc<std::cell::RefCell<Vec<Option<Rect>>>>);

impl Widget for Counts {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for (i, child) in cx.children().into_iter().enumerate() {
            cx.place(child, [r[0], r[1] + 10 * i as i32, r[2], r[1] + 10 * i as i32 + 10]);
        }
    }
    fn event(&mut self, cx: &mut EventCx<'_>, _: Event) -> bool {
        *self.0.borrow_mut() = (0..=cx.children.len()).map(|i| cx.child_rect(i)).collect();
        true
    }
}

#[test]
fn an_event_has_the_rectangles_of_the_children() {
    let seen = std::rc::Rc::default();
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (100, 100), Counts(std::rc::Rc::clone(&seen)));
    let root = ui.root();
    let ids = [1, 2, 3].map(|n| ui.add(root, Spacer(n)));
    ui.layout();
    ui.send(root, Event::Tick);
    let row = |i: i32| Some([0, 10 * i, 100, 10 * i + 10]);
    assert_eq!(seen.take(), [row(0), row(1), row(2), None]);
    ui.remove(ids[0]);
    // until the layout they are where they were
    ui.send(root, Event::Tick);
    assert_eq!(seen.take(), [row(1), row(2), None]);
    ui.layout();
    ui.send(root, Event::Tick);
    assert_eq!(seen.take(), [row(0), row(1), None]);
}
