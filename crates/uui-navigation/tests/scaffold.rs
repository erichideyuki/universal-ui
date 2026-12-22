// SPDX-License-Identifier: MPL-2.0

//! The scaffold: the pure function against the rules of `docs/scaffold.md`,
//! and the component through `Ui`.

use uui_controls::Button;
use uui_core::*;
use uui_navigation::scaffold_layout::{Chrome, Config, Kind, Layout, Toggle, layout, place};
use uui_navigation::*;
use uui_testkit::{Plain, assert_partial_repaint, click, ui};

/// Windows buttons as tall as the row up to 48 (A9).
const WIN: CaptionShape = CaptionShape {
    height: 32,
    width: 46,
    close_width: 46,
    button_height: 32,
    align: CaptionAlign::Stretch { most: 48 },
    ..CaptionShape::BASE
};

/// The three lights (docs/temas.md §3.2).
const MAC: CaptionShape = CaptionShape {
    height: 32,
    side: Side::Left,
    order: &[CaptionButton::Close, CaptionButton::Minimize, CaptionButton::Maximize],
    width: 14,
    close_width: 14,
    button_height: 14,
    gap: 9,
    margin: 9,
    unified_margin: 19,
    align: CaptionAlign::Centre,
    ..CaptionShape::BASE
};

fn win<'a>(panes: &'a [PaneDecl], bars: &'a [BarDecl]) -> Config<'a> {
    Config { caption: WIN, panes, bars, ..Config::BASE }
}

fn mac<'a>(panes: &'a [PaneDecl], bars: &'a [BarDecl]) -> Config<'a> {
    Config { caption: MAC, own_side_bar: true, bar_h: 52, rail_w: [80, 200], toggle: 32, rail_bg: Bg::Color(0xEEEEEE), ..win(panes, bars) }
}

const TWO: [PaneDecl; 2] = [PaneDecl { background: Bg::Transparent, fr: 1 }, PaneDecl { background: Bg::Transparent, fr: 1 }];

const fn bar() -> BarDecl {
    BarDecl::new()
}

#[test]
fn appbars_flow_like_a_grid() {
    let none = |_| false;
    // A1, A3: the second goes to the second pane; a full row starts the next
    assert_eq!(place(&[bar(), bar(), bar()], 2, none), [(0, 0, 1), (0, 1, 1), (1, 0, 1)]);
    assert_eq!(place(&[bar().colspan(2)], 2, none), [(0, 0, 2)]);
    assert_eq!(place(&[bar().colskip(1), bar().rowskip(1)], 2, none), [(0, 1, 1), (1, 0, 1)]);
    // C4: a colspan does not cross a card
    assert_eq!(place(&[bar().colspan(2)], 2, |i| i == 1), [(0, 0, 1)]);
}

#[test]
fn a_transparent_pane_has_the_body_padding_and_equal_backgrounds_overlap() {
    let l = layout(&win(&[], &[]), 800, 600); // P4
    assert_eq!(l.panes.len(), 1);
    assert_eq!(l.panes[0].content, [16, 0, 784, 584]); // P3: nothing on top without an appbar
    let l = layout(&win(&TWO, &const { [bar()] }), 800, 600);
    // P6: -S between two equal backgrounds, so the bodies are S apart
    assert_eq!(l.panes[1].content[0] - l.panes[0].content[2], 16);
    // P3: only the pane under the appbar gets S on top
    assert_eq!(l.panes[0].content[1], l.row_h[0] + 16);
    assert_eq!(l.panes[1].content[1], l.row_h[0]);
    let coloured = [TWO[0], PaneDecl::new().background(Bg::Color(0x123456))];
    let l = layout(&win(&coloured, &[]), 800, 600);
    assert_eq!(l.panes[1].content[0] - l.panes[0].content[2], 32);
    assert_eq!(l.panes[1].kind, Kind::Fill);
}

#[test]
fn unified_first_row_is_56_and_the_buttons_stop_at_48() {
    // T2: an appbar of 48 grows, and so does an empty first row
    let l = layout(&win(&TWO, &const { [bar()] }), 900, 600);
    assert_eq!((l.row_h[0], l.h0), (56, 56));
    assert_eq!(layout(&win(&TWO, &const { [bar().rowskip(1)] }), 900, 600).row_h[0], 56);
    // separate and reserved keep their own
    let l = layout(&Config { titlebar: TitleBar::Separate, ..win(&TWO, &const { [bar()] }) }, 900, 600);
    assert_eq!((l.row_h[0], l.chrome[0]), (48, (Chrome::Title, 0, 32)));
    assert_eq!(l.caption, (0, 0));
    // A9, T1: 48 high at the top, the width scaled to 69
    let buttons = caption_buttons(&WIN, [0, 0, 900, 600], 56, true, CaptionButtons::default());
    assert_eq!(buttons[0].2, [900 - 3 * 69, 0, 900 - 2 * 69, 48]);
    assert_eq!(layout(&win(&TWO, &const { [bar()] }), 900, 600).caption, (0, 207));
}

#[test]
fn window_buttons_push_the_content_of_the_bar_not_its_background() {
    let l = layout(&win(&TWO, &const { [bar(), bar()] }), 900, 600);
    let b = l.bar(1).unwrap();
    assert_eq!((b.rect[2], b.back[2], b.pad[1]), (900 - 207, 900, 8)); // A4
    // A7, A11: the first one is free of them
    assert_eq!(l.bar(0).unwrap().pad, [16, 16]);
    // in a reserved bar nothing is pushed
    let l = layout(&Config { titlebar: TitleBar::Reserved, ..win(&TWO, &const { [bar(), bar()] }) }, 900, 600);
    assert_eq!(l.bar(1).unwrap().rect[2], 900);
}

#[test]
fn a_coloured_appbar_paints_the_whole_row() {
    let l = layout(&win(&TWO, &const { [bar().color(0x223344), bar()] }), 900, 600);
    assert_eq!(l.bands, [([0, 0, 900, 56], 0x223344)]); // A10
}

#[test]
fn rail_and_toggle() {
    let cfg = Config { rail: RailMode::Normal, ..win(&TWO, &const { [bar()] }) };
    let l = layout(&cfg, 900, 600);
    assert_eq!((l.toggle, l.rail_rect), (Toggle::Rail, [0, 0, 80, 600]));
    // P7: the first pane has the rail's colour and goes S under it
    assert_eq!(l.panes[0].rect[0], 64);
    assert_eq!(l.panes[0].content[0], 80);
    // R1: closed, the toggle goes to the first appbar, made when there is none
    let cfg = Config { rail: RailMode::Modal, ..win(&TWO, &const { [bar().colskip(1)] }) };
    let l = layout(&cfg, 900, 600);
    assert_eq!(l.toggle, Toggle::Bar);
    assert!(l.bars.iter().any(|b| b.decl.is_none() && b.toggle && b.col == 0 && b.row == 0));
}

#[test]
fn the_toggle_in_the_rail_keeps_clear_of_buttons_on_its_side() {
    let cfg = Config { own_side_bar: false, toggle: 40, ..mac(&TWO, &const { [bar()] }) };
    // beside the lights when both fit
    let l = layout(&Config { rail: RailMode::Expanded, ..cfg }, 900, 600);
    assert_eq!((l.toggle, l.caption.0), (Toggle::Rail, 79));
    assert_eq!(l.toggle_rect, [83, 8, 123, 48]);
    // under their row in the narrow rail
    let l = layout(&Config { rail: RailMode::Normal, ..cfg }, 900, 600);
    assert_eq!(l.toggle_rect, [20, 56, 60, 96]);
    // a title bar or a menu bar of its own row leaves the rail alone
    for cfg in [Config { titlebar: TitleBar::Outside, ..cfg }, Config { menus: true, ..cfg }] {
        let l = layout(&Config { rail: RailMode::Normal, ..cfg }, 900, 600);
        assert_eq!((l.toggle_rect[0], l.toggle_rect[1]), (20, l.app_top + (l.row_h[0] - 40) / 2));
    }
}

#[test]
fn a_theme_with_its_side_bar_never_shows_a_normal_rail() {
    let cfg = Config { rail: RailMode::Normal, ..mac(&TWO, &const { [bar()] }) };
    let l = layout(&cfg, 900, 600);
    // R2: open, the toggle at the end of the side bar's strip, past the lights
    assert_eq!((l.rail, l.toggle, l.rail_rect[2]), (RailMode::Expanded, Toggle::Slot, 200));
    assert_eq!(l.toggle_rect, [160, 12, 192, 44]);
    assert!(l.caption.0 < l.toggle_rect[0]);
    // closed: after the lights, at the start of the first appbar
    let cfg = Config { rail: RailMode::Modal, ..mac(&TWO, &const { [bar()] }) };
    let l = layout(&cfg, 900, 600);
    assert_eq!(l.caption, (19 + 3 * 14 + 2 * 9, 0));
    assert_eq!(l.bars[0].rect[0], l.caption.0 + 4);
    assert!(l.toggle_rect[0] > l.caption.0);
    // T1: the lights centre in the row of 56
    let lights = caption_buttons(&MAC, [0, 0, 900, 600], 56, true, CaptionButtons::default());
    assert_eq!(lights[0].2, [19, 21, 33, 35]);
    // the menu row is as tall, and the menu bar starts after the lights
    let cfg = Config { menus: true, rail: RailMode::Normal, ..mac(&TWO, &const { [bar()] }) };
    let l = layout(&cfg, 900, 600);
    assert_eq!(l.chrome, [(Chrome::Menu, 0, 56)]);
    assert_eq!((l.menu_rect[0], l.app_top, l.rail_rect[1]), (l.caption.0, 56, 56)); // R3
}

#[test]
fn cards() {
    let panes = [TWO[0], PaneDecl::card()];
    let cfg = Config { rail: RailMode::Normal, ..win(&panes, &const { [bar(), bar()] }) };
    let l = layout(&cfg, 900, 600);
    let (a, b) = (*l.pane(0).unwrap(), *l.pane(1).unwrap());
    assert_eq!(b.rect[0] - a.rect[2], 16); // C2
    assert_eq!((b.rect[1], b.rect[2], b.rect[3]), (16, 884, 584)); // C3, Q24
    assert!(l.bar(1).unwrap().in_card); // C1
    assert_eq!(l.bar(1).unwrap().rect[1], 16); // C6: only the card's bar goes down
    assert_eq!(l.bar(0).unwrap().rect[1], 0);
    assert_eq!(b.content, [b.rect[0] + 16, 16 + 56 + 16, 868, 568]); // C7
    // next to an open rail the card touches it
    let l = layout(&Config { rail: RailMode::Normal, ..win(&[PaneDecl::card()], &[]) }, 900, 600);
    assert_eq!(l.panes[0].rect[0], 80);
    let l = layout(&win(&[PaneDecl::card()], &[]), 900, 600);
    assert_eq!(l.panes[0].rect, [16, 16, 884, 584]);
}

#[test]
fn small_window_shows_one_pane_and_no_card() {
    let panes = [TWO[0], PaneDecl::card()];
    let cfg = Config { rail: RailMode::Normal, active: 1, ..win(&panes, &const { [bar(), bar()] }) };
    let l: Layout = layout(&cfg, 500, 600);
    assert!(l.compact && l.panes.len() == 1);
    assert_eq!((l.panes[0].kind, l.rail), (Kind::Plain, RailMode::Modal));
    assert_eq!(l.panes[0].content, [16, l.row_h[0] + 16, 484, 584]); // C5
    assert!(l.bar(0).is_none() && l.bar(1).unwrap().toggle);
}

fn app(rail: bool) -> (Ui, NodeId, [NodeId; 4]) {
    let scaffold = Scaffold::new()
        .pane(PaneDecl::new())
        .pane(PaneDecl::card().fr(2))
        .appbar(BarDecl::new())
        .appbar(BarDecl::new())
        .rail(if rail { RailMode::Normal } else { RailMode::None });
    let mut ui = ui(Box::new(Plain), Box::new(Plain), (800, 400), scaffold);
    let root = ui.root();
    let a = Scaffold::set_pane(&mut ui, root, 0, Button::new("Left"));
    let b = Scaffold::set_pane(&mut ui, root, 1, Button::new("Right"));
    let search = Scaffold::set_bar(&mut ui, root, 0, BarPart::Center, Button::new("Search"));
    let end = Scaffold::set_bar(&mut ui, root, 1, BarPart::End, Button::new("Send"));
    if rail {
        let items = vec![NavItem::new(uui_controls::Icon::Inbox, "Inbox")];
        Scaffold::set_rail(&mut ui, root, SideBar::new("Mail", items));
    }
    ui.layout();
    (ui, root, [a, b, search, end])
}

#[test]
fn the_component_places_the_widgets_and_toggles_the_rail() {
    let (mut ui, root, [a, b, search, end]) = app(true);
    let l = ui.get::<Scaffold>(root).unwrap().layout_in(&ui.env, 800, 400);
    let content = |i: usize| l.pane(i).unwrap().content;
    assert_eq!(ui.rect(a)[0], content(0)[0]);
    assert_eq!(ui.rect(b)[0], content(1)[0]);
    // P7: this theme's rail has a colour of its own, so the pane keeps its S
    assert_eq!(content(0)[0], l.rail_rect[2] + ui.env.style.size(Size::Spacing));
    let bar0 = l.bar(0).unwrap();
    assert_eq!((ui.rect(search)[0], ui.rect(search)[2]), (bar0.rect[0] + 16, bar0.rect[2] - 16));
    let bar1 = l.bar(1).unwrap();
    assert_eq!(ui.rect(end)[2], bar1.rect[2] - bar1.pad[1]);
    assert_partial_repaint(&mut ui, (800, 400));
    // the rail's toggle tells a command; answering it closes the rail
    let toggle = ui.children(root).last().copied().unwrap();
    click(&mut ui, toggle);
    assert_eq!(ui.poll().map(|e| e.action), Some(Action::Command(Scaffold::TOGGLE)));
    let before = ui.rect(a);
    assert!(!Scaffold::toggle_rail(&mut ui, root));
    ui.layout();
    assert!(ui.get::<Scaffold>(root).unwrap().is_collapsed());
    assert!(ui.rect(a)[0] < before[0]);
    assert!(!ui.access().iter().any(|n| n.access.name == "Inbox"));
    assert!(!Scaffold::toggle_rail(&mut ui, root));
    assert!(ui.access().iter().any(|n| n.access.name == "Inbox"));
}

#[test]
fn what_a_small_window_hides_leaves_the_tab_order() {
    let (mut ui, root, [a, b, ..]) = app(false);
    ui.resize(400, 400);
    ui.layout();
    let names: Vec<String> = ui.access().into_iter().map(|n| n.access.name).collect();
    assert!(names.contains(&"Left".into()) && !names.contains(&"Right".into()));
    assert!(ui.rect(a)[2] <= 400);
    ui.get_mut::<Scaffold>(root).unwrap().set_active(1);
    ui.layout();
    assert!(ui.rect(b)[0] >= 0 && ui.rect(b)[2] <= 400);
    assert!(!ui.access().iter().any(|n| n.access.name == "Left"));
}

#[test]
fn without_appbars_the_rail_starts_under_its_toggle() {
    let mut ui = ui(Box::new(Plain), Box::new(Plain), (800, 400), Scaffold::new().title_bar(TitleBar::Outside).rail(RailMode::Normal));
    let root = ui.root();
    let side = Scaffold::set_rail(&mut ui, root, SideBar::new("Mail", vec![NavItem::new(uui_controls::Icon::Inbox, "Inbox")]));
    ui.layout();
    let toggle = ui.children(root)[1];
    assert!(ui.rect(toggle)[1] >= 0);
    assert!(ui.rect(side)[1] >= ui.rect(toggle)[3]);
}
