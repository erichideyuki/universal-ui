// SPDX-License-Identifier: MPL-2.0

//! Layout, input, focus and layers, with a plain theme and a plain widget.

use uui_core::*;
use uui_testkit::{assert_partial_repaint, click, press, shot, shot_ui, ui};

struct Plain;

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
    fn text(&self, _: TextRole) -> TextStyle {
        TextStyle { faces: &["x"], size: 12, weight: 400, line: 16, smooth: true }
    }
    fn size(&self, _: Size) -> i32 {
        16
    }
    fn color(&self, _: ColorRole) -> Rgb {
        0
    }
    fn caption(&self) -> CaptionShape {
        unimplemented!()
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
    ui(Box::new(Plain), Box::new(Plain), (200, 100), root)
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
    // a message is a layer that does not hold the focus
    ui.open_layer(Box::new(Press), layer(false, false, false), None);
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
        (0..self.0).map(|index| AccessItem { index, rect: r, access: Access::default() }).collect()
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
