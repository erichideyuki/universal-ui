// SPDX-License-Identifier: MPL-2.0

//! The JSON told to the page, and the numbers in it.

use uui_controls::{Button, CheckBox};
use uui_core::{Access, AccessNode, Checked, Flex, Live, NodeId, Popup, Role, Ui};
use uui_platform_web::access::{lines, quote};
use uui_platform_web::{Numbers, input};
use uui_testkit::Plain;

fn tree() -> (Ui, [NodeId; 2]) {
    let style = || Box::new(Plain::default());
    let mut ui = uui_testkit::ui(style(), style(), (300, 200), Flex::column());
    let root = ui.root();
    let nodes = [ui.add(root, Button::new("Say \"a\\b\"")), ui.add(root, CheckBox::new("On"))];
    (ui, nodes)
}

fn json(ui: &mut Ui, nodes: &[AccessNode], numbers: &mut Numbers<u8>, more: impl FnMut(&mut String, &mut Ui, &AccessNode)) -> String {
    let mut out = String::new();
    lines(&mut out, ui, nodes, numbers, 1, more);
    out
}

#[test]
fn a_text_is_a_string_of_json() {
    let mut out = String::new();
    quote(&mut out, "a\"\\\n\t\u{1}é😀");
    assert_eq!(out, r#""a\"\\\n\u0009\u0001é😀""#);
}

#[test]
fn a_line_has_every_member_that_is_not_the_usual() {
    let (mut ui, [button, _]) = tree();
    let all = Access {
        role: Role::SpinButton, name: "n".into(), value: Some("v".into()), range: Some((5, 0, 9)), checked: Some(Checked::Mixed), selected: Some(false), disabled: true,
        active_item: Some(3), position: Some((2, 7)), expanded: Some(true), description: "d".into(), invalid: true, required: true, read_only: true, multiline: true,
        password: true, placeholder: "p".into(), level: Some(4), popup: Some(Popup::List), shortcut: "Ctrl+S".into(), multiselect: true, vertical: Some(true),
        sorted: Some(false), cell: Some((1, 2)), live: Some(Live::Assertive), current: true, modal: true,
    };
    let node = |item, access| AccessNode { id: button, item, depth: 2, rect: [1, -2, 3, 4], focused: item.is_some(), access };
    let nodes = [node(None, Access::default()), node(Some(6), all)];
    let told = json(&mut ui, &nodes, &mut Numbers::default(), |_, _, _| {});
    assert_eq!(told, concat!(
        r#"[{"node":1,"depth":2,"rect":[1,-2,3,4],"stop":true},"#,
        r#"{"node":1,"depth":2,"rect":[1,-2,3,4],"role":"spinbutton","name":"n","value":"v","description":"d","placeholder":"p","shortcut":"Ctrl+S","#,
        r#""checked":"mixed","popup":"listbox","live":"assertive","selected":false,"expanded":true,"vertical":true,"sorted":false,"focused":true,"disabled":true,"#,
        r#""invalid":true,"required":true,"readonly":true,"multiline":true,"password":true,"multiselect":true,"current":true,"modal":true,"#,
        r#""active":3,"item":6,"level":4,"position":[2,7],"cell":[1,2],"range":[5,0,9]}]"#,
    ));
    assert_eq!(json(&mut ui, &[], &mut Numbers::default(), |_, _, _| {}), "[]");
}

#[test]
fn a_host_adds_its_own_members_at_the_end_of_each_line() {
    let (mut ui, _) = tree();
    let nodes = ui.access();
    let mut seen = 0;
    let told = json(&mut ui, &nodes, &mut Numbers::default(), |out, _, n| {
        seen += 1;
        out.push_str(",\"surface\":");
        quote(out, &n.access.name);
    });
    assert_eq!(seen, nodes.len());
    assert!(told.contains(r#""role":"button","name":"Say \"a\\b\"","stop":true,"surface":"Say \"a\\b\""}"#), "{told}");
    assert!(told.contains(r#""role":"checkbox","name":"On","checked":"false","stop":true,"surface":"On"}"#), "{told}");
}

#[test]
fn a_component_keeps_its_number_and_no_other_gets_it() {
    let (mut ui, [a, b]) = tree();
    let mut numbers = Numbers::default();
    assert_eq!([(1, a), (1, b), (2, a), (1, a)].map(|(tree, node)| numbers.of(tree, node)), [1, 2, 3, 1]);
    numbers.gone(1);
    assert_eq!([(2, a), (1, a), (1, b)].map(|(tree, node)| numbers.of(tree, node)), [3, 4, 5]);
    ui.remove(a);
    let root = ui.root();
    let c = ui.add(root, Button::new("in its place"));
    assert_eq!([(1, c), (1, b)].map(|(tree, node)| numbers.of(tree, node)), [6, 5]);
}

/// What comes and goes for hours, as a menu, does not leave its numbers behind.
#[test]
fn the_numbers_of_what_is_gone_are_forgotten() {
    let (mut ui, [_, kept]) = tree();
    let root = ui.root();
    let mut numbers = Numbers::default();
    let (other, first) = (numbers.of(2, kept), numbers.of(1, kept));
    for _ in 0..3000 {
        let new = ui.add(root, Button::new("x"));
        let nodes = ui.access();
        json(&mut ui, &nodes, &mut numbers, |_, _, _| {});
        ui.remove(new);
    }
    assert_eq!((numbers.of(2, kept), numbers.of(1, kept)), (other, first));
    assert!(numbers.len() < 1100, "{}", numbers.len());
}

#[test]
fn a_line_is_asked_by_its_place() {
    let (mut ui, [_, check]) = tree();
    let nodes = ui.access();
    let line = nodes.iter().position(|n| n.id == check).unwrap();
    assert!(input::ask(&mut ui, &nodes, line, 1, 0));
    assert_eq!(ui.access()[line].access.checked, Some(Checked::On));
    assert!(input::ask(&mut ui, &nodes, line, 0, 0) && ui.focus() == Some(check));
    assert!(!input::ask(&mut ui, &nodes, nodes.len(), 1, 0));
}
