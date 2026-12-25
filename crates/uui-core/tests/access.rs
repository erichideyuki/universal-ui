// SPDX-License-Identifier: MPL-2.0

//! What assistive technology reads and asks, with the smallest components that
//! show it. Those of the library are tested in their own crates.

use uui_core::*;
use uui_testkit::{Plain, access_problems, assert_accessible, ui};

/// A component made of what the test says.
#[derive(Default)]
struct Told {
    access: Access,
    items: Vec<AccessItem>,
    tip: Option<&'static str>,
    text: Option<AccessText>,
    /// Answers true to this.
    does: Option<AccessAction>,
    seen: Vec<Event>,
}

impl Told {
    fn new(role: Role, name: &str) -> Told {
        Told { access: Access::new(role, name), ..Told::default() }
    }
}

impl Widget for Told {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        if cx.children().is_empty() { (60, 20) } else { Flex::column().measure(cx, max) }
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        Flex::column().arrange(cx, r);
    }
    fn focusable(&self) -> bool {
        self.access.role != Role::Text
    }
    fn event(&mut self, _: &mut EventCx<'_>, e: Event) -> bool {
        self.seen.push(e);
        match e {
            Event::Access(_, a) => self.does == Some(a),
            Event::Item(_) => true,
            _ => false,
        }
    }
    fn paste(&mut self, _: &mut EventCx<'_>, text: &str) {
        self.access.value = Some(text.chars().filter(|c| !c.is_control()).collect());
    }
    fn tip(&self) -> Option<&str> {
        self.tip
    }
    fn access(&self) -> Access {
        self.access.clone()
    }
    fn access_items(&self, _: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.items.iter().map(|i| AccessItem { rect: r, ..i.clone() }).collect()
    }
    fn access_text(&self, _: &mut Env, _: Rect) -> Option<AccessText> {
        self.text.clone()
    }
}

fn item(index: usize, role: Role, name: &str) -> AccessItem {
    AccessItem { index, rect: [0; 4], depth: 0, access: Access::new(role, name) }
}

fn screen() -> Ui {
    ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 200), Flex::column().align(Align::Start))
}

fn one(told: Told) -> (Ui, NodeId) {
    let mut ui = screen();
    let id = ui.add(ui.root(), told);
    ui.layout();
    (ui, id)
}

fn node(ui: &mut Ui, id: NodeId) -> AccessNode {
    ui.access().into_iter().find(|n| n.id == id && n.item.is_none()).expect("exposed")
}

fn seen(ui: &Ui, id: NodeId, e: Event) -> bool {
    ui.get::<Told>(id).unwrap().seen.contains(&e)
}

const LIGHT: Layer = Layer { anchor: Anchor::At(100, 100), modal: false, light: true, takes_focus: false };

#[test]
fn the_component_has_the_first_word_and_the_tree_the_rest() {
    let mut told = Told { does: Some(AccessAction::Increase), ..Told::new(Role::Slider, "Volume") };
    told.items = vec![item(0, Role::Cell, "a"), item(1, Role::Cell, "b")];
    told.items[1].access.disabled = true;
    let (mut ui, id) = one(told);
    assert!(ui.access_do(id, None, AccessAction::Increase));
    assert!(!ui.access_do(id, None, AccessAction::Decrease));
    assert_eq!(ui.focus(), Some(id));
    assert!(ui.access_do(id, Some(0), AccessAction::Activate));
    assert!(seen(&ui, id, Event::Item(0)));
    // a disabled item is as dead as a disabled component
    assert!(!ui.access_do(id, Some(1), AccessAction::Activate));
    assert!(!seen(&ui, id, Event::Item(1)));
    // what has items only takes the focus
    ui.focus_on(None);
    assert!(ui.access_do(id, None, AccessAction::Activate));
    assert_eq!(ui.focus(), Some(id));
    ui.focus_on(None);
    assert!(ui.access_do(id, None, AccessAction::Focus));
    assert!(ui.access_do(id, None, AccessAction::Reveal) && ui.access_do(id, Some(0), AccessAction::Reveal));
    assert!(!ui.access_do(id, Some(9), AccessAction::Reveal));
}

#[test]
fn nothing_answers_when_disabled_hidden_removed_or_below_a_dialog() {
    let (mut ui, id) = one(Told::new(Role::Button, "Go"));
    let other = ui.add(ui.root(), Told::new(Role::Button, "Other"));
    let press = |ui: &mut Ui, id| ui.access_do(id, None, AccessAction::Activate);
    assert!(press(&mut ui, id));
    ui.set_enabled(id, false);
    assert!(!press(&mut ui, id));
    ui.set_enabled(id, true);
    ui.set_visible(id, false);
    assert!(!press(&mut ui, id));
    ui.set_visible(id, true);
    ui.open_layer(Box::new(Told::new(Role::Menu, "Menu")), LIGHT, None);
    ui.remove(other);
    // a late request for what is gone does not close the menu
    ui.activate_node(other);
    ui.activate_item(other, 0);
    assert!(!press(&mut ui, other) && !ui.access_write(other, "x") && ui.access_text(other).is_none());
    assert_eq!(ui.layer_count(), 1);
    ui.open_layer(Box::new(Told::new(Role::Dialog, "Sure?")), Layer { modal: true, light: false, takes_focus: true, anchor: Anchor::Centre }, None);
    assert!(!press(&mut ui, id) && !ui.access_do(id, None, AccessAction::Focus));
}

#[test]
fn focus_scrolls_to_the_component_and_reveal_leaves_the_focus() {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 50), Scroll::new());
    let column = ui.add(ui.root(), Flex::column().align(Align::Start));
    let ids: Vec<NodeId> = (0..9).map(|i| ui.add(column, Told::new(Role::Button, &format!("B{i}")))).collect();
    ui.layout();
    assert_eq!(ui.visible_part(ids[8], ui.rect(ids[8])), [0; 4]);
    // out of view, and still there for a screen reader
    assert_accessible(&mut ui);
    assert!(ui.access_do(ids[8], None, AccessAction::Reveal));
    ui.layout();
    assert_eq!((ui.visible_part(ids[8], ui.rect(ids[8])), ui.focus()), (ui.rect(ids[8]), None));
    assert!(ui.access_do(ids[0], None, AccessAction::Focus));
    ui.layout();
    assert_eq!((ui.rect(ids[0])[1], ui.focus()), (0, Some(ids[0])));
}

#[test]
fn the_tree_tells_what_it_knows() {
    let (mut ui, id) = one(Told { tip: Some("Sends it now"), ..Told::new(Role::Button, "Send") });
    let inside = ui.add(id, Told::new(Role::Text, "a note"));
    // what is in a button is read after it: a button is a single thing
    let nodes = ui.access();
    assert_eq!(nodes.iter().map(|n| (n.id, n.depth)).collect::<Vec<_>>(), [(id, 0), (inside, 0)]);
    assert_eq!(nodes[0].access.description, "Sends it now");
    ui.get_mut::<Told>(id).unwrap().tip = Some("Send");
    assert_eq!(node(&mut ui, id).access.description, "");
    ui.set_enabled(id, false);
    assert!(node(&mut ui, inside).access.disabled);
    // what is disabled keeps no list open
    ui.set_enabled(id, true);
    let list = ui.open_layer(Box::new(Told::new(Role::List, "Names")), LIGHT, Some(id));
    assert_eq!((ui.owned_layer(id), ui.owned_layer(list)), (Some(list), None));
    let dialog = ui.open_layer(Box::new(Told::new(Role::Dialog, "Sure?")), Layer { modal: true, light: false, takes_focus: true, anchor: Anchor::Centre }, None);
    assert_eq!(ui.access().iter().filter(|n| n.access.modal).map(|n| n.id).collect::<Vec<_>>(), [dialog]);
    assert_eq!(ui.tab_order(), [id, list, dialog]);
}

#[test]
fn writing_tells_whether_the_text_was_taken() {
    let mut told = Told { does: Some(AccessAction::Select(0, 3)), text: Some(AccessText::default()), ..Told::new(Role::TextField, "Name") };
    told.access.value = Some("abc".into());
    let (mut ui, id) = one(told);
    assert!(ui.access_write(id, "abd"));
    assert_eq!(node(&mut ui, id).access.value.as_deref(), Some("abd"));
    // nothing of it can be held
    ui.get_mut::<Told>(id).unwrap().access.value = Some("".into());
    ui.get_mut::<Told>(id).unwrap().does = Some(AccessAction::Select(0, 0));
    assert!(!ui.access_write(id, "\u{1}"));
    ui.get_mut::<Told>(id).unwrap().access.read_only = true;
    assert!(!ui.access_write(id, "z"));
}

#[test]
fn the_check_finds_each_fault() {
    let fault = |told: Told| {
        let (mut ui, _) = one(told);
        access_problems(&mut ui).join("; ")
    };
    let with = |role, change: fn(&mut Told)| {
        let mut t = Told::new(role, "Name");
        change(&mut t);
        fault(t)
    };
    assert_eq!(with(Role::Button, |_| ()), "");
    for (role, change, want) in [
        (Role::Button, (|t| t.access.name.clear()) as fn(&mut Told), "no name"),
        (Role::None, |_| (), "has no role"),
        (Role::List, |t| t.items = vec![item(0, Role::None, "x")], "without a role"),
        (Role::List, |t| t.items = vec![item(0, Role::ListItem, "")], "no name"),
        (Role::List, |t| t.items = vec![item(1, Role::ListItem, "a"), item(1, Role::ListItem, "b")], "two items"),
        (Role::List, |t| t.items = vec![AccessItem { depth: 1, ..item(1, Role::ListItem, "a") }], "skips"),
        (Role::Button, |t| t.items = vec![item(0, Role::Button, "x")], "single thing"),
        (Role::List, |t| t.access.active_item = Some(3), "not there"),
        (Role::Button, |t| t.access.position = Some((3, 2)), "position 3 of 2"),
        (Role::Slider, |t| t.access.range = Some((9, 0, 5)), "9 is not in"),
        (Role::Button, |t| t.access.selected = Some(true), "selected"),
        (Role::Slider, |t| t.access.checked = Some(Checked::On), "checked"),
        (Role::TextField, |t| t.access.invalid = true, "why"),
        (Role::TextField, |_| (), "no text to follow"),
        (Role::TextField, |t| {
            t.access.value = Some("é".into());
            t.text = Some(AccessText { anchor: 0, caret: 1, x: 0, lines: vec![AccessLine { start: 0, end: 2, rect: [0; 4], edges: vec![0], ..AccessLine::default() }] });
        }, "caret, 1"),
    ] {
        let got = with(role, change);
        assert!(got.contains(want), "{want:?} is not in {got:?}");
    }
    let mut ui = screen();
    ui.add(ui.root(), Told::new(Role::Text, "Volume:"));
    ui.add(ui.root(), Told::new(Role::Slider, "volume"));
    assert!(access_problems(&mut ui).concat().contains("said again"));
}

const DIALOG: Layer = Layer { anchor: Anchor::Centre, modal: true, light: false, takes_focus: true };
const MESSAGE: Layer = Layer { anchor: Anchor::Bottom, modal: false, light: false, takes_focus: false };

/// Takes no focus, and hears the keys.
struct Quiet(Vec<Key>);

impl Widget for Quiet {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        if cx.children().is_empty() { (60, 20) } else { Flex::column().measure(cx, max) }
    }
    fn event(&mut self, _: &mut EventCx<'_>, e: Event) -> bool {
        if let Event::Key(key, _) = e {
            self.0.push(key);
        }
        false
    }
    fn access(&self) -> Access {
        Access::new(Role::Dialog, "About")
    }
}

#[test]
fn a_dialog_with_nothing_to_focus_has_the_keyboard() {
    let (mut ui, behind) = one(Told::new(Role::Button, "About"));
    ui.focus_on(Some(behind));
    let dialog = ui.open_layer(Box::new(Quiet(Vec::new())), DIALOG, None);
    // a message above it does not take the keys
    let message = ui.open_layer(Box::new(Quiet(Vec::new())), MESSAGE, None);
    assert_eq!(ui.focus(), None);
    assert_eq!(ui.access().iter().filter(|n| n.focused).map(|n| n.id).collect::<Vec<_>>(), [dialog]);
    ui.key(Key::Enter, Mods::default());
    ui.key(Key::Escape, Mods::default());
    ui.type_char('x');
    let keys = |ui: &Ui, id| ui.get::<Quiet>(id).unwrap().0.clone();
    assert_eq!((keys(&ui, dialog), keys(&ui, message)), (vec![Key::Enter, Key::Escape], vec![]));
    assert!(!ui.get::<Told>(behind).unwrap().seen.iter().any(|e| matches!(e, Event::Key(..) | Event::Text(_))));
    // what the app adds later still gets the focus
    let ok = ui.add(dialog, Told::new(Role::Button, "OK"));
    ui.layout();
    assert_eq!(ui.focus(), Some(ok));
    assert!(ui.access().iter().all(|n| n.focused == (n.id == ok)));
    ui.close_layer(dialog);
    assert_eq!(ui.focus(), Some(behind));
}

#[test]
fn tab_goes_to_a_message_and_the_focus_comes_back() {
    let (mut ui, first) = one(Told::new(Role::Button, "First"));
    let last = ui.add(ui.root(), Told::new(Role::Button, "Last"));
    ui.focus_on(Some(first));
    let message = ui.open_layer(Box::new(Told::new(Role::Alert, "Saved")), MESSAGE, None);
    assert_eq!(ui.focus(), Some(first));
    assert!(ui.tab(false) && ui.focus() == Some(last));
    assert!(ui.tab(false) && ui.focus() == Some(message));
    ui.close_layer(message);
    assert_eq!(ui.focus(), Some(last), "where it was, not where it was when it opened");
    // one that closes without the focus moves nothing
    let message = ui.open_layer(Box::new(Told::new(Role::Alert, "Saved")), MESSAGE, None);
    ui.focus_on(None);
    ui.close_layer(message);
    assert_eq!(ui.focus(), None);
    // of a dialog, only those above it are reached
    ui.open_layer(Box::new(Told::new(Role::Alert, "Below")), MESSAGE, None);
    let dialog = ui.open_layer(Box::new(Told::new(Role::Button, "OK")), DIALOG, None);
    let above = ui.open_layer(Box::new(Told::new(Role::Alert, "Above")), MESSAGE, None);
    assert_eq!(ui.focus(), Some(dialog));
    assert!(ui.tab(false) && ui.focus() == Some(above));
    assert!(ui.tab(false) && ui.focus() == Some(dialog));
}
