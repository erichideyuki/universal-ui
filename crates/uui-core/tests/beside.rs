// SPDX-License-Identifier: MPL-2.0

//! Layers that stay open while what is below them is used.

use uui_core::*;
use uui_testkit::{Plain, press, ui};

const STAYS: Layer = Layer { anchor: Anchor::Centre, modal: false, light: false, takes_focus: true };
const MODAL: Layer = Layer { modal: true, ..STAYS };
const LIST: Layer = Layer { anchor: Anchor::At(0, 0), modal: false, light: true, takes_focus: false };

/// Takes the focus when it is told to, and notes the keys.
struct Thing {
    focusable: bool,
    keys: Vec<Key>,
}

fn thing(focusable: bool) -> Thing {
    Thing { focusable, keys: Vec::new() }
}

impl Widget for Thing {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        if cx.children().is_empty() { (60, 20) } else { Flex::column().measure(cx, max) }
    }
    fn focusable(&self) -> bool {
        self.focusable
    }
    fn event(&mut self, _: &mut EventCx<'_>, e: Event) -> bool {
        if let Event::Key(key, _) = e {
            self.keys.push(key);
        }
        false
    }
}

fn window() -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 300), Flex::column().align(Align::Start));
    let field = ui.add(ui.root(), thing(true));
    ui.layout();
    ui.focus_on(Some(field));
    (ui, field)
}

fn keys(ui: &mut Ui, id: NodeId) -> Vec<Key> {
    std::mem::take(&mut ui.get_mut::<Thing>(id).unwrap().keys)
}

#[test]
fn one_with_nothing_to_focus_has_the_keyboard_until_it_goes_below() {
    let (mut ui, field) = window();
    let layer = ui.open_layer(Box::new(thing(false)), STAYS, None);
    assert_eq!(ui.focus(), None);
    press(&mut ui, Key::Enter);
    assert_eq!((keys(&mut ui, layer), keys(&mut ui, field)), (vec![Key::Enter], vec![]));
    press(&mut ui, Key::Function(6));
    assert_eq!(ui.focus(), Some(field));
    keys(&mut ui, layer);
    press(&mut ui, Key::Enter);
    assert_eq!((keys(&mut ui, layer), keys(&mut ui, field)), (vec![], vec![Key::Enter]));
    // what comes later in it does not take the focus from where the user is
    ui.add(layer, thing(true));
    ui.layout();
    assert_eq!(ui.focus(), Some(field));
}

#[test]
fn what_is_below_is_the_modal_layer_when_it_opened_over_one() {
    let (mut ui, field) = window();
    let modal = ui.open_layer(Box::new(Flex::column()), MODAL, None);
    let inside = ui.add(modal, thing(true));
    ui.layout();
    let layer = ui.open_layer(Box::new(Flex::column()), STAYS, None);
    let here = ui.add(layer, thing(true));
    ui.layout();
    for stop in [inside, here, inside] {
        assert_eq!(ui.focus(), Some(if stop == here { inside } else { here }));
        press(&mut ui, Key::Function(6));
        assert_eq!(ui.focus(), Some(stop));
    }
    ui.close_layer(layer);
    ui.close_layer(modal);
    assert_eq!(ui.focus(), Some(field));
}

#[test]
fn a_list_that_leaves_the_focus_closes_on_the_way() {
    let (mut ui, field) = window();
    let layer = ui.open_layer(Box::new(thing(true)), STAYS, None);
    ui.layout();
    press(&mut ui, Key::Function(6));
    ui.open_layer(Box::new(thing(false)), LIST, Some(field));
    press(&mut ui, Key::Function(6));
    assert_eq!((ui.focus(), ui.layer_count()), (Some(layer), 1));
}

#[test]
fn on_surfaces_of_their_own_the_front_one_is_the_last() {
    let (mut ui, field) = window();
    ui.set_layer_room(Some([-500, -500, 900, 900]));
    let (a, b) = (ui.open_layer(Box::new(thing(true)), STAYS, None), ui.open_layer(Box::new(thing(true)), STAYS, None));
    let told = |ui: &mut Ui| {
        ui.take_damage();
        ui.popups().iter().filter(|p| !p.leaving).map(|p| (p.root.unwrap(), p.takes_focus)).collect::<Vec<_>>()
    };
    assert_eq!(told(&mut ui), [(a, false), (b, true)]);
    ui.focus_on(Some(a));
    assert_eq!(told(&mut ui), [(b, false), (a, true)]);
    ui.focus_on(Some(field));
    assert_eq!(told(&mut ui), [(b, false), (a, false)]);
    ui.move_layer(a, -80, 40);
    ui.layout();
    assert_eq!(ui.rect(a)[..2], [-80, 40], "out of the window, where there is room for it");
}
