// SPDX-License-Identifier: MPL-2.0

//! The scaffold: the pure function against the rules of `docs/scaffold.md`,
//! and the component through `Ui`.

use uui_controls::Button;
use uui_core::*;
use uui_navigation::scaffold_layout::{Chrome, Config, Kind, Layout, Toggle, layout, place};
use uui_navigation::*;
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, assert_partial_repaint, click, shot_ui, ui};

/// Windows buttons as tall as the row up to 48, always as wide (A9).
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
    Config { caption: MAC, own_side_bar: true, bar_h: 52, rail_w: [80, 200], toggle: 32, rail_bg: None, ..win(panes, bars) }
}

const TWO: [PaneDecl; 2] = [PaneDecl::new(); 2];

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
    assert_eq!(l.panes[0].content, [16, 56, 784, 584]); // T2: under the row of the window buttons
    let l = layout(&Config { titlebar: TitleBar::Outside, ..win(&[], &[]) }, 800, 600);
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
    // A9, T1: 48 high at the top, and as wide as in the separate bar
    let buttons = caption_buttons(&WIN, [0, 0, 900, 600], 56, true, CaptionButtons::default());
    assert_eq!(buttons[0].2, [900 - 3 * 46, 0, 900 - 2 * 46, 48]);
    assert_eq!(layout(&win(&TWO, &const { [bar()] }), 900, 600).caption, (0, 138));
}

#[test]
fn window_buttons_push_the_content_of_the_bar_not_its_background() {
    let l = layout(&win(&TWO, &const { [bar(), bar()] }), 900, 600);
    let b = l.bar(1).unwrap();
    assert_eq!((b.rect[2], b.back[2], b.pad[1]), (900 - 138, 900, 8)); // A4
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
    let cfg = Config { rail: RailMode::Normal, titlebar: TitleBar::Outside, ..win(&panes, &const { [bar(), bar()] }) };
    let l = layout(&cfg, 900, 600);
    let (a, b) = (*l.pane(0).unwrap(), *l.pane(1).unwrap());
    assert_eq!(b.rect[0] - a.rect[2], 16); // C2
    assert_eq!((b.rect[1], b.rect[2], b.rect[3]), (16, 884, 584)); // C3, Q24
    assert!(l.bar(1).unwrap().in_card); // C1
    assert_eq!(l.bar(1).unwrap().rect[1], 16); // C6: only the card's bar goes down
    assert_eq!(l.bar(0).unwrap().rect[1], 0);
    assert_eq!(b.content, [b.rect[0] + 16, 16 + 48 + 16, 868, 568]); // C7
    // next to an open rail the card touches it
    let l = layout(&Config { rail: RailMode::Normal, ..win(&[PaneDecl::card()], &[]) }, 900, 600);
    assert_eq!(l.panes[0].rect[0], 80);
    let l = layout(&Config { titlebar: TitleBar::Outside, ..win(&[PaneDecl::card()], &[]) }, 900, 600);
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
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (800, 400), scaffold);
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
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (800, 400), Scaffold::new().title_bar(TitleBar::Outside).rail(RailMode::Normal));
    let root = ui.root();
    let side = Scaffold::set_rail(&mut ui, root, SideBar::new("Mail", vec![NavItem::new(uui_controls::Icon::Inbox, "Inbox")]));
    ui.layout();
    let toggle = ui.children(root)[1];
    assert!(ui.rect(toggle)[1] >= 0);
    assert!(ui.rect(side)[1] >= ui.rect(toggle)[3]);
}

/// The notes window of `docs/scaffold.md` §5: flat panes, edge to edge.
const NOTES: [PaneDecl; 2] = [PaneDecl::view().flush().width(280).limits(220, 400), PaneDecl::view().flush().divider().limits(320, 0)];

/// Side bar of 220 with a colour of its own.
fn notes<'a>(panes: &'a [PaneDecl], bars: &'a [BarDecl]) -> Config<'a> {
    Config { rail: RailMode::Expanded, rail_w: [80, 220], ..mac(panes, bars) }
}

#[test]
fn flush_panes_touch_and_a_line_separates_them() {
    let l = layout(&notes(&NOTES, &const { [bar(), bar()] }), 1080, 600);
    assert_eq!(l.rail_rect, [0, 0, 220, 600]);
    // P8, P9: every body starts right below the row of 56
    assert_eq!(l.panes[0].content, [220, 56, 500, 600]);
    assert_eq!(l.panes[1].content, [501, 56, 1080, 600]);
    assert_eq!(l.lines, [[500, 0, 501, 600]]);
    // A11: the appbars keep their padding
    assert_eq!((l.bars[0].rect, l.bars[0].pad), ([220, 0, 500, 56], [16, 16]));
    // on the first pane the line is at the edge of the rail, and goes with it
    let panes = [PaneDecl::view().divider()];
    let l = layout(&notes(&panes, &[]), 1080, 600);
    assert_eq!((&l.lines[..], l.panes[0].rect[0]), (&[[220, 0, 221, 600]][..], 221));
    assert!(layout(&Config { rail: RailMode::Modal, ..notes(&panes, &[]) }, 1080, 600).lines.is_empty());
    // with a line, equal backgrounds keep the padding of both (P9)
    let panes = [PaneDecl::new(), PaneDecl::new().divider()];
    let l = layout(&win(&panes, &[]), 801, 600);
    assert_eq!(l.panes[1].content[0] - l.panes[0].content[2], 33);
    // beside a card there is a gap and no line
    let panes = [PaneDecl::card(), PaneDecl::new().divider()];
    let l = layout(&win(&panes, &[]), 800, 600);
    assert_eq!((l.panes[1].rect[0] - l.panes[0].rect[2], l.lines.len()), (16, 0));
    // a flush pane has nothing to overlap (P6, P7)
    let panes = [PaneDecl::new().flush(), PaneDecl::new()];
    let l = layout(&Config { rail: RailMode::Normal, ..win(&panes, &[]) }, 880, 600);
    assert_eq!((l.panes[0].content[0], l.panes[1].rect[0]), (80, l.panes[0].rect[2]));
    // in a card the body goes to its border, below its appbar
    let l = layout(&Config { titlebar: TitleBar::Outside, ..win(&[PaneDecl::card().flush()], &const { [bar()] }) }, 800, 600);
    assert_eq!(l.panes[0].content, [17, 16 + 48, 783, 583]);
    let l = layout(&Config { titlebar: TitleBar::Outside, ..win(&[PaneDecl::card().flush()], &[]) }, 800, 600);
    assert_eq!(l.panes[0].content, [17, 17, 783, 583]);
}

#[test]
fn pane_widths_stay_in_their_limits() {
    let widths = |panes: &[PaneDecl], w: i32| -> Vec<i32> { layout(&win(panes, &[]), w, 600).panes.iter().map(|p| p.rect[2] - p.rect[0]).collect() };
    let f = PaneDecl::new().flush();
    // P10: those with a width first, the shares after
    assert_eq!(widths(&[f.width(200), f.fr(1), f.fr(3)], 1000), [200, 200, 600]);
    assert_eq!(widths(&[f.width(100).limits(220, 400), f], 1000), [220, 780]);
    // a share out of its limits is fixed there and the others share again
    assert_eq!(widths(&[f.limits(400, 0), f, f], 900), [400, 250, 250]);
    assert_eq!(widths(&[f.limits(0, 100), f, f], 900), [100, 400, 400]);
    // no room: down to the smallest, the last one first, then in proportion
    assert_eq!(widths(&[f.width(300).limits(200, 0), f.width(500).limits(300, 0)], 700), [300, 400]);
    assert_eq!(widths(&[f.width(300).limits(200, 0), f.width(500).limits(450, 0)], 700), [250, 450]);
    assert_eq!(widths(&[f.width(800).limits(600, 0), f.width(800).limits(600, 0)], 700), [350, 350]);
    // the last pane takes what is left over
    assert_eq!(widths(&[f.width(200), f.width(200)], 1000), [200, 800]);
}

#[test]
fn a_hidden_pane_leaves_with_its_appbars() {
    let page = PaneDecl::view().limits(320, 0);
    let inspector = PaneDecl::new().divider().width(270);
    let bars = [bar().line(), bar().line()];
    let l = layout(&notes(&[page, inspector], &bars), 1080, 600);
    assert_eq!((l.panes[0].rect[2], l.panes[1].rect), (809, [810, 0, 1080, 600]));
    // a line under each bar, as wide as its column
    assert_eq!(l.lines, [[809, 0, 810, 600], [220, 55, 809, 56], [810, 55, 1080, 56]]);
    let l = layout(&notes(&[page, inspector.hidden()], &bars), 1080, 600);
    assert_eq!((l.panes.len(), l.panes[0].rect), (1, [220, 0, 1080, 600]));
    assert_eq!((l.bars.len(), l.bar(0).unwrap().rect[2], l.row_h.len()), (1, 1080, 1));
    // the grid is that of the declaration: the bar of the third pane stays there
    let three = [PaneDecl::new(), PaneDecl::new().hidden(), PaneDecl::new()];
    let l = layout(&win(&three, &const { [bar().colspan(2), bar(), bar().colspan(3)] }), 900, 600);
    let at = |i: usize| (l.bar(i).unwrap().row, l.bar(i).unwrap().col, l.bar(i).unwrap().span);
    assert_eq!([at(0), at(1), at(2)], [(0, 0, 1), (0, 1, 1), (1, 0, 2)]);
    // P4: there is always one
    assert_eq!(layout(&win(&[PaneDecl::new().hidden()], &[]), 900, 600).panes.len(), 1);
}

/// A12: in a card, a bar with its own height is centred with the window buttons.
#[test]
fn a_bar_in_a_card_can_be_in_line_with_the_window_buttons() {
    let panes = [PaneDecl::card().flush().width(300).limits(240, 380), PaneDecl::card()];
    let bars = [bar().height(40), bar().height(40)];
    let cfg = Config { spacing: 8, rail_bg: Some(Bg::Transparent), ..notes(&panes, &bars) };
    let l = layout(&cfg, 1080, 600);
    for b in &l.bars {
        assert_eq!((b.rect[1], b.rect[3]), (8, 48));
    }
    assert_eq!((l.row_h[0], l.h0, l.toggle_rect[1] + l.toggle_rect[3]), (56, 56, 56));
    assert_eq!((l.panes[0].content[1], l.panes[1].content[1]), (48, 56));
    // the height belongs to the bar, not to the row
    let l = layout(&Config { bars: &[bar().height(40), bar()], ..cfg }, 1080, 600);
    assert_eq!((l.bars[0].rect[3], l.bars[1].rect[3]), (48, 64));
}

#[test]
fn the_strip_of_the_open_rail_is_what_the_buttons_and_the_toggle_leave() {
    let cfg = notes(&NOTES, &const { [bar()] });
    let l = layout(&cfg, 1080, 600);
    assert_eq!((l.toggle_rect, l.rail_bar), ([180, 12, 212, 44], [83, 0, 172, 56])); // R4
    let l = layout(&Config { toggle_at: ToggleAt::Start, ..cfg }, 1080, 600);
    assert_eq!((l.toggle_rect, l.rail_bar), ([83, 12, 115, 44], [123, 0, 212, 56]));
    // any theme with an open rail has it; a narrow or closed one does not
    let cfg = Config { own_side_bar: false, caption: WIN, ..cfg };
    assert_eq!(layout(&cfg, 1080, 600).rail_bar, [64, 0, 212, 56]);
    for rail in [RailMode::Normal, RailMode::Modal] {
        assert_eq!(layout(&Config { rail, ..cfg }, 1080, 600).rail_bar, [0; 4]);
    }
}

/// The appbars of a small window are those of the pane it shows: C4 does not
/// depend on whether the card is painted.
#[test]
fn a_small_window_keeps_the_grid_of_a_wide_one() {
    let panes = [PaneDecl::new(), PaneDecl::card()];
    let bars = [bar().colspan(2), bar()];
    let shown = |w, active| layout(&Config { active, ..win(&panes, &bars) }, w, 600).bars.iter().map(|b| (b.decl.unwrap(), b.row, b.col, b.span)).collect::<Vec<_>>();
    for active in [0, 1] {
        assert_eq!(shown(1000, active), [(0, 0, 0, 1), (1, 0, 1, 1)]);
        assert_eq!(shown(500, active), [(active, 0, 0, 1)]);
    }
}

/// A12: the first row grows with a taller bar in a card, and its centre, that
/// of the window buttons and that of the toggle stay one.
#[test]
fn a_taller_bar_in_a_card_takes_the_line_with_it() {
    let bars = [bar().height(48)];
    let l = layout(&Config { spacing: 8, ..notes(&[PaneDecl::card()], &bars) }, 1080, 600);
    let lights = caption_buttons(&MAC, [0, 0, 1080, 600], l.h0, true, CaptionButtons::default());
    let middle = |r: Rect| r[1] + r[3];
    assert_eq!((l.h0, l.bars[0].margin), (64, 4));
    assert_eq!([middle(l.bars[0].rect), middle(l.toggle_rect), middle(lights[0].2)], [64; 3]);
    // the same line without the card, in a small window
    let small = layout(&Config { spacing: 8, ..notes(&[PaneDecl::card()], &bars) }, 500, 600);
    assert_eq!((small.h0, middle(small.bars[0].rect), middle(small.toggle_rect)), (64, 64, 64));
    // without a height of its own the row is the usual one
    assert_eq!(layout(&Config { spacing: 8, ..notes(&[PaneDecl::card()], &[bar()]) }, 1080, 600).h0, 56);
}

/// C9: a card starts below the window buttons that would be over it.
#[test]
fn a_card_starts_under_the_window_buttons() {
    let panes = [PaneDecl::card(), PaneDecl::card()];
    let top = CaptionShape { align: CaptionAlign::Top, height: 30, button_height: 20, ..WIN };
    let cfg = Config { spacing: 8, caption: top, ..win(&panes, &const { [bar().height(40), bar().height(40)] }) };
    let l = layout(&cfg, 900, 600);
    // the buttons end at 25; half S after them
    assert_eq!(l.panes.iter().map(|p| p.rect[1]).collect::<Vec<_>>(), [29, 29]);
    // and there is nothing to keep clear of
    assert_eq!(l.bars[1].rect, [l.panes[1].rect[0], 29, 892, 69]);
    // a card away from them stays where it is, and so does one in a bar of its own
    let panes = [PaneDecl::card(), PaneDecl::new()];
    assert_eq!(layout(&Config { panes: &panes, ..cfg }, 900, 600).panes[0].rect[1], 8);
    let l = layout(&Config { titlebar: TitleBar::Reserved, ..cfg }, 900, 600);
    assert_eq!(l.panes[1].rect[1], l.app_top + 8);
    // buttons as tall as the row, up to 48
    assert_eq!(layout(&Config { caption: WIN, ..cfg }, 900, 600).panes[1].rect[1], 48 + 4);
}

/// P7: a side bar the theme sets apart keeps its S, whatever its colour.
#[test]
fn only_a_rail_on_the_surface_of_the_window_goes_over_a_pane() {
    let start = |rail_bg, pane| layout(&Config { rail: RailMode::Expanded, rail_bg, ..win(&[pane], &[]) }, 900, 600).panes[0].content[0];
    let (window, colour) = (Bg::Transparent, Bg::Color(0xFFFFFF));
    let pane = |bg| PaneDecl::new().background(bg);
    assert_eq!(start(Some(window), pane(window)), 220);
    assert_eq!(start(Some(colour), pane(colour)), 220);
    assert_eq!(start(None, pane(colour)), 236);
    assert_eq!(start(None, pane(window)), 236);
}

/// C10: in a small window a pane that is not the first one has a way back.
#[test]
fn a_small_window_goes_back_to_the_first_pane() {
    let (mut ui, root, _) = app(true);
    let back = Scaffold::set_back(&mut ui, root);
    let names = |ui: &mut Ui| ui.access().into_iter().map(|n| n.access.name).collect::<Vec<_>>();
    ui.get_mut::<Scaffold>(root).unwrap().set_active(1);
    ui.layout();
    assert!(!ui.get::<Scaffold>(root).unwrap().is_compact());
    assert_eq!(ui.rect(back), [0; 4]);
    ui.resize(400, 400);
    ui.layout();
    assert!(ui.get::<Scaffold>(root).unwrap().is_compact());
    let shown = names(&mut ui);
    assert!(shown.contains(&"Back".into()) && shown.contains(&"Right".into()) && !shown.contains(&"Toggle navigation".into()));
    click(&mut ui, back);
    assert_eq!(ui.poll().map(|e| e.action), Some(Action::Command(Scaffold::BACK)));
    ui.get_mut::<Scaffold>(root).unwrap().set_active(0);
    let shown = names(&mut ui);
    assert!(!shown.contains(&"Back".into()) && shown.contains(&"Left".into()) && shown.contains(&"Toggle navigation".into()));
}

/// Fills all it is given.
struct Ink;

impl Widget for Ink {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        cx.target.fill(cx.rect, 0xAA0000);
    }
}

/// A flush body follows the border and the corners of its card, and what is in
/// its bar keeps half S from them (A13).
#[test]
fn a_card_keeps_its_border_its_corners_and_the_margin_of_its_bar() {
    for scale in SCALES {
        let size = (scale.px(700), scale.px(300));
        let paint = |body: bool, bar: bool| {
            let screen = Scaffold::new().title_bar(TitleBar::Outside).spacing(8).pane(PaneDecl::card().flush()).appbar(BarDecl::new().height(40));
            let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, screen);
            ui.set_scale(scale);
            assert!(ui.set_token("uui.corner.card", Some(Value::Px(12))));
            let root = ui.root();
            if body {
                Scaffold::set_pane(&mut ui, root, 0, Ink);
            }
            if bar {
                Scaffold::set_bar(&mut ui, root, 0, BarPart::Center, Ink);
            }
            if body && bar {
                assert_partial_repaint(&mut ui, size);
            }
            shot_ui(&mut ui, size)
        };
        let (empty, full) = (paint(false, false), paint(true, true));
        let card = [scale.px(8), scale.px(8), size.0 - scale.px(8), size.1 - scale.px(8)];
        let (edge, radius) = (scale.stroke(1), scale.px(12));
        let (mut inside, mut first) = (0, size.1);
        for y in 0..size.1 {
            for x in 0..size.0 {
                if full.at(x, y) != 0xAA0000 {
                    assert_eq!(full.at(x, y), empty.at(x, y), "{x}, {y} at {scale:?}");
                    continue;
                }
                first = first.min(y);
                inside += 1;
                assert!(x >= card[0] + edge && x < card[2] - edge && y < card[3] - edge, "{x}, {y} at {scale:?}");
                // the far corner of the pixel is inside of the curve
                let out = |v: i32, lo: i32, hi: i32| (lo + radius - v).max(v + 1 - (hi - radius)).max(0);
                let (dx, dy) = (out(x, card[0], card[2]), out(y, i32::MIN / 2, card[3]));
                assert!(dx == 0 || dy == 0 || dx * dx + dy * dy <= (radius - edge).pow(2), "{x}, {y} at {scale:?}");
            }
        }
        assert!(inside > 0);
        assert_eq!(first - card[1], scale.px(8) / 2, "{scale:?}");
    }
}

/// At any scale the panes cover the width without a hole, and what is on the
/// first row has the centre of the window buttons.
#[test]
fn every_scale_tiles_the_window_and_keeps_one_centre() {
    let cards = [PaneDecl::card().flush().width(300).limits(240, 380), PaneDecl::card()];
    let own = [bar().height(40), bar().height(40)];
    for s in SCALES {
        let px = |v| s.px(v);
        let config = |cfg: Config<'static>| Config {
            scale: s,
            spacing: px(cfg.spacing),
            bar_h: px(cfg.bar_h),
            title_h: px(cfg.title_h),
            menu_h: px(cfg.menu_h),
            rail_w: cfg.rail_w.map(px),
            toggle: px(cfg.toggle),
            caption: cfg.caption.scaled(s),
            ..cfg
        };
        for extra in 0..7 {
            let (w, h) = (px(1080) + extra, px(600));
            let mut l = layout(&config(notes(&NOTES, &const { [BarDecl::new(), BarDecl::new()] })), w, h);
            assert_eq!(l.panes[0].rect[0], l.rail_rect[2], "{s:?}");
            assert_eq!([l.lines[0][0], l.lines[0][2]], [l.panes[0].rect[2], l.panes[1].rect[0]], "{s:?}");
            assert_eq!((l.panes[1].rect[2], l.lines[0][2] - l.lines[0][0]), (w, s.stroke(1)), "{s:?}");
            let buttons = caption_buttons(&MAC.scaled(s), [0, 0, w, h], l.h0, true, CaptionButtons::default());
            // twice the middle; half a pixel is what an odd size cannot avoid
            let middle = |r: Rect| r[1] + r[3];
            let light = middle(buttons[0].2);
            assert!((light - l.h0).abs() <= 1, "{s:?}");
            let cfg = Config { spacing: px(8), panes: &cards, bars: &own, ..config(notes(&[], &[])) };
            l.bars.extend(layout(&cfg, w, h).bars);
            for r in l.bars.iter().map(|b| b.rect).chain([l.toggle_rect]) {
                assert!((middle(r) - light).abs() <= 1, "{r:?} at {s:?}");
            }
        }
    }
}

fn notes_window(scale: Scale) -> (Ui, NodeId, [NodeId; 5]) {
    let screen = Scaffold::new().rail(RailMode::Expanded).rail_width(240).rail_background(Bg::Transparent).spacing(12).pane(NOTES[0]).pane(NOTES[1]).appbar(BarDecl::new()).appbar(BarDecl::new().line());
    let size = (scale.px(900), scale.px(500));
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, WindowFrame::new("Notes").title_bar(TitleBar::Unified));
    ui.set_scale(scale);
    let root = ui.root();
    let s = ui.add(root, screen);
    let items = (0..30).map(|i| NavItem::new(uui_controls::Icon::Folder, &format!("Folder {i}"))).collect();
    let side = Scaffold::set_rail(&mut ui, s, SideBar::new("Folders", items).expanded().selected(1));
    let strip = Scaffold::set_rail_bar(&mut ui, s, Button::new("New"));
    let foot = Scaffold::set_rail_footer(&mut ui, s, Button::new("Settings"));
    let list = Scaffold::set_pane(&mut ui, s, 0, Button::new("List"));
    let page = Scaffold::set_pane(&mut ui, s, 1, Button::new("Page"));
    ui.layout();
    (ui, s, [side, strip, foot, list, page])
}

#[test]
fn the_component_places_strip_footer_and_flush_panes() {
    for scale in SCALES {
        let (mut ui, s, [side, strip, foot, list, page]) = notes_window(scale);
        let px = |v| scale.px(v);
        let screen = ui.rect(s);
        assert_eq!(ui.rect(list)[0], screen[0] + px(240), "{scale:?}");
        assert_eq!(ui.rect(page)[0] - ui.rect(list)[2], scale.stroke(1));
        let (side, strip, foot) = (ui.rect(side), ui.rect(strip), ui.rect(foot));
        // R4: in the first row; R6: S at the sides and Gap above and below
        assert!(strip[1] >= screen[1] && strip[3] <= screen[1] + px(56) && strip[2] <= side[2]);
        assert_eq!([foot[0] - side[0], side[2] - foot[2], screen[3] - foot[3], foot[1] - side[3]], [px(12), px(12), px(8), px(8)]);
        // P11
        Scaffold::set_pane_visible(&mut ui, s, 1, false);
        ui.layout();
        assert_eq!((ui.rect(list)[2], ui.rect(page)), (screen[2], [0; 4]));
        assert!(!ui.get::<Scaffold>(s).unwrap().is_pane_visible(1));
        // R5: they go with the rail
        Scaffold::toggle_rail(&mut ui, s);
        ui.layout();
        let names: Vec<String> = ui.access().into_iter().map(|n| n.access.name).collect();
        assert!(!names.contains(&"New".into()) && !names.contains(&"Settings".into()));
        assert!(names.contains(&"Toggle navigation".into()));
    }
    let (mut ui, ..) = notes_window(Scale::ONE);
    assert_partial_repaint(&mut ui, (900, 500));
}
