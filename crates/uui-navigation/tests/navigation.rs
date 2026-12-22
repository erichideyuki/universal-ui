// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the navigation components through `Ui`, with the plain theme.

use uui_controls::{Button, Icon};
use uui_core::*;
use uui_navigation::*;
use uui_overlays::MenuEntry;
use uui_testkit::{Plain, assert_partial_repaint, check, press, shot_ui, ui};

/// The plain theme with another caption, dark or not, and a colour of its own
/// for an open menu title.
struct Look(CaptionShape, bool);

const OPEN: Rgb = 0x123456;

impl Theme for Look {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
        if part == Part::MenuItem && s.has(State::OPEN) {
            t.fill(r, OPEN);
            return Drawn::Done;
        }
        Plain.draw(t, part, r, s, colors)
    }
    fn content(&self, part: Part, r: Rect, s: State) -> Rect {
        Plain.content(part, r, s)
    }
    fn label(&self, part: Part, s: State, colors: &[ColorRef]) -> Label {
        Plain.label(part, s, colors)
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        Plain.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        Plain.metric(metric)
    }
    fn default_colors(&self) -> &[ColorRef] {
        Plain.default_colors()
    }
}

impl Style for Look {
    fn draws(&self, part: Common) -> bool {
        Plain.draws(part)
    }
    fn name(&self) -> &'static str {
        "Look"
    }
    fn dark(&self) -> bool {
        self.1
    }
    fn text(&self, role: TextRole) -> TextStyle {
        Plain.text(role)
    }
    fn size(&self, size: Size) -> i32 {
        Plain.size(size)
    }
    fn color(&self, role: ColorRole) -> Rgb {
        Plain.color(role)
    }
    fn caption(&self) -> CaptionShape {
        self.0
    }
}

/// A column over the window colour.
struct Page;

impl Widget for Page {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        Flex::column().gap(8).pad(8).align(Align::Stretch).arrange(cx, r);
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let color = cx.color(ColorRole::Window);
        cx.target.fill(cx.rect, color);
    }
}

fn one(widget: impl Widget, size: (i32, i32)) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain), Box::new(Plain), size, Page);
    let id = ui.add(ui.root(), widget);
    ui.layout();
    (ui, id)
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    core::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn item(ui: &mut Ui, name: &str) -> (i32, i32) {
    let r = ui.access().iter().find(|n| n.access.name == name).unwrap_or_else(|| panic!("no item {name}")).rect;
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn press_at(ui: &mut Ui, (x, y): (i32, i32)) {
    ui.pointer_down(x, y, 1, uui_core::Button::Main, Mods::default());
    ui.pointer_up(x, y);
}

fn press_item(ui: &mut Ui, name: &str) {
    let at = item(ui, name);
    press_at(ui, at);
}

fn tabs() -> Tabs {
    Tabs::items(vec![TabItem::new("General"), TabItem::new("Off").enabled(false), TabItem::new("View")])
}

#[test]
fn tabs_select_by_mouse_and_arrows_and_show_one_panel() {
    let (mut ui, id) = one(tabs(), (400, 200));
    let first = Tabs::add_panel(&mut ui, id, Button::new("in first"));
    Tabs::add_panel(&mut ui, id, Button::new("in off"));
    let third = Tabs::add_panel(&mut ui, id, Button::new("in third"));
    ui.layout();
    ui.focus_on(Some(id));
    press(&mut ui, Key::Right); // the disabled tab is skipped
    assert_eq!(actions(&mut ui), [Action::Select(2)]);
    ui.layout();
    let names: Vec<String> = ui.access().into_iter().map(|n| n.access.name).collect();
    assert!(names.contains(&"in third".into()) && !names.contains(&"in first".into()));
    assert!(ui.rect(third)[1] >= 27);
    press(&mut ui, Key::Right);
    assert_eq!(actions(&mut ui), [Action::Select(0)]);
    // keys of a control of the panel do not change tabs
    ui.layout();
    ui.focus_on(Some(first));
    press(&mut ui, Key::Right);
    assert_eq!(ui.get::<Tabs>(id).unwrap().current(), 0);
    assert!(actions(&mut ui).is_empty());
    press_item(&mut ui, "Off");
    assert!(actions(&mut ui).is_empty());
    press_item(&mut ui, "View");
    assert_eq!(actions(&mut ui), [Action::Select(2)]);
    ui.set_enabled(id, false);
    press_item(&mut ui, "General");
    assert!(actions(&mut ui).is_empty());
    let access = ui.access();
    assert!(access.iter().any(|n| n.access.role == Role::Tab && n.access.selected == Some(true) && n.access.disabled));
    assert_partial_repaint(&mut ui, (400, 200));
}

fn menus() -> MenuBar {
    MenuBar::new(vec![
        Menu::new("File", vec![MenuEntry::new(1, "New"), MenuEntry::new(2, "Open")]),
        Menu::new("Edit", vec![MenuEntry::new(3, "Copy")]),
    ])
}

#[test]
fn menu_bar_opens_moves_between_menus_and_tells_commands() {
    let (mut ui, id) = one(menus(), (400, 200));
    let open = |ui: &Ui| ui.get::<MenuBar>(id).unwrap().open_menu();
    ui.focus_on(Some(id));
    press(&mut ui, Key::Down);
    assert_eq!((open(&ui), ui.layer_count()), (Some(0), 1));
    press(&mut ui, Key::Right); // the neighbour menu
    assert_eq!((open(&ui), ui.layer_count()), (Some(1), 1));
    press(&mut ui, Key::Right);
    assert_eq!(open(&ui), Some(0));
    press(&mut ui, Key::Escape);
    assert_eq!((open(&ui), ui.layer_count(), ui.focus()), (None, 0, Some(id)));
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Enter);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Command(3)]);
    assert_eq!(ui.layer_count(), 0);
    // by mouse: open, pass to the neighbour by hovering, choose
    press_item(&mut ui, "File");
    assert_eq!(open(&ui), Some(0));
    let (x, y) = item(&mut ui, "Edit");
    ui.pointer_move(x, y);
    assert_eq!(open(&ui), Some(1));
    press_item(&mut ui, "Copy");
    assert_eq!(actions(&mut ui), [Action::Command(3)]);
    // pressing the open title closes it, and so does a press outside
    press_item(&mut ui, "File");
    press_item(&mut ui, "File");
    assert_eq!((open(&ui), ui.layer_count()), (None, 0));
    press_item(&mut ui, "File");
    press_at(&mut ui, (390, 190));
    assert_eq!((open(&ui), ui.layer_count()), (None, 0));
    assert_partial_repaint(&mut ui, (400, 200));
}

#[test]
fn only_the_open_title_is_painted_open() {
    let size = (400, 200);
    let mut ui = ui(Box::new(Look(CaptionShape::BASE, false)), Box::new(Plain), size, menus());
    let edge = |ui: &mut Ui, name: &str| {
        let at = item(ui, name);
        shot_ui(ui, size).at(at.0, 1)
    };
    let (x, y) = item(&mut ui, "File");
    ui.pointer_move(x, y);
    assert_ne!(edge(&mut ui, "File"), OPEN);
    press_item(&mut ui, "File");
    assert_eq!(edge(&mut ui, "File"), OPEN);
    assert_ne!(edge(&mut ui, "Edit"), OPEN);
}

fn tools() -> ToolBar {
    ToolBar::new(
        "Edit",
        vec![
            ToolItem::new(1, Icon::Cut, "Cut"),
            ToolItem::new(2, Icon::Copy, "Copy").enabled(false),
            ToolItem::separator(),
            ToolItem::new(3, Icon::Star, "Mark").checked(false),
            ToolItem::labelled(4, "Send"),
        ],
    )
}

#[test]
fn tool_bar_has_one_tab_stop_and_toggles() {
    let (mut ui, id) = one(tools(), (400, 100));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Right); // over the disabled button and the separator
    press(&mut ui, Key::Space);
    assert_eq!(actions(&mut ui), [Action::Command(3)]);
    assert_eq!(ui.get::<ToolBar>(id).unwrap().items()[3].checked, Some(true));
    press(&mut ui, Key::End);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Command(4)]);
    press_item(&mut ui, "Cut");
    assert_eq!(actions(&mut ui), [Action::Command(1)]);
    press_item(&mut ui, "Copy");
    assert!(actions(&mut ui).is_empty());
    assert!(!press(&mut ui, Key::Up));
    assert_partial_repaint(&mut ui, (400, 100));
}

#[test]
fn what_does_not_fit_a_tool_bar_goes_to_a_menu() {
    let (mut ui, id) = one(tools(), (110, 200));
    assert!(ui.access().iter().any(|n| n.access.name == "More"));
    assert!(!ui.access().iter().any(|n| n.access.name == "Send"));
    ui.focus_on(Some(id));
    press(&mut ui, Key::End);
    press(&mut ui, Key::Enter);
    assert_eq!(ui.layer_count(), 1);
    press(&mut ui, Key::End);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Command(4)]);
    assert_eq!(ui.layer_count(), 0);
    // the button closes the menu it opened
    for layers in [1, 0] {
        press_item(&mut ui, "More");
        assert_eq!(ui.layer_count(), layers);
    }
    // another button closes it and still runs
    press_item(&mut ui, "More");
    press_item(&mut ui, "Cut");
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(1)], 0));
}

fn places() -> Vec<NavItem> {
    vec![
        NavItem::section("Mail"),
        NavItem::new(Icon::Inbox, "Inbox").badge("3"),
        NavItem::new(Icon::Star, "Starred").enabled(false),
        NavItem::new(Icon::Trash, "Trash"),
    ]
}

#[test]
fn side_bar_moves_without_choosing_and_skips_sections() {
    let (mut ui, id) = one(SideBar::new("Folders", places()).selected(1), (300, 200));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Down);
    assert!(actions(&mut ui).is_empty());
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Select(3)]);
    press(&mut ui, Key::Down); // round, over the section title
    press(&mut ui, Key::Space);
    assert_eq!(actions(&mut ui), [Action::Select(1)]);
    press_item(&mut ui, "Trash");
    assert_eq!(actions(&mut ui), [Action::Select(3)]);
    press_item(&mut ui, "Starred");
    assert!(actions(&mut ui).is_empty());
    assert_eq!(ui.access().iter().filter(|n| n.access.role == Role::ListItem).count(), 3);
    assert_partial_repaint(&mut ui, (300, 200));
}

#[test]
fn a_short_rail_scrolls_to_the_keyboard_item() {
    let (mut ui, id) = one(SideBar::new("Folders", places()).rail(), (300, 90));
    assert!(!ui.access().iter().any(|n| n.access.name == "Trash"));
    ui.focus_on(Some(id));
    press(&mut ui, Key::End);
    assert!(ui.access().iter().any(|n| n.access.name == "Trash"));
    assert_partial_repaint(&mut ui, (300, 90));
}

#[test]
fn navigation_bar_and_breadcrumb() {
    let (mut ui, id) = one(NavigationBar::new("Main", places().split_off(1)).selected(0), (300, 80));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Select(2)]);

    let (mut ui, id) = one(Breadcrumb::new("Path", &["Home", "Projects", "universal"]), (400, 80));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Left);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Select(1)]);
    press_item(&mut ui, "Home");
    assert_eq!(actions(&mut ui), [Action::Select(0)]);
    assert_partial_repaint(&mut ui, (400, 80));
    // too narrow: the first levels go to a menu
    ui.resize(150, 80);
    ui.layout();
    assert!(!ui.access().iter().any(|n| n.access.name == "Home"));
    press_item(&mut ui, "…");
    assert_eq!(ui.layer_count(), 1);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Select(0)]);
    // another level closes the menu
    press_item(&mut ui, "…");
    press_item(&mut ui, "universal");
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Select(2)], 0));
}

fn groups() -> TaskPane {
    TaskPane::new(
        "Tasks",
        vec![
            TaskGroup::new("File tasks", vec![TaskItem::new(1, "New folder").icon(Icon::Folder), TaskItem::new(2, "Publish")]),
            TaskGroup::new("Details", vec![TaskItem::new(3, "Properties")]).open(false),
        ],
    )
}

#[test]
fn task_pane_opens_groups_and_runs_commands() {
    let (mut ui, id) = one(groups(), (260, 300));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Command(1)]);
    press(&mut ui, Key::Left); // back to the header
    press(&mut ui, Key::Left); // closes
    assert_eq!(actions(&mut ui), [Action::Open(false)]);
    assert_eq!(ui.get::<TaskPane>(id).unwrap().toggled(), Some(0));
    assert!(!ui.access().iter().any(|n| n.access.name == "Publish"));
    press_item(&mut ui, "Details");
    assert_eq!(actions(&mut ui), [Action::Open(true)]);
    press_item(&mut ui, "Properties");
    assert_eq!(actions(&mut ui), [Action::Command(3)]);
    assert_partial_repaint(&mut ui, (260, 300));
}

#[test]
fn status_bar_reads_its_fields() {
    let (mut ui, id) = one(StatusBar::new("Ready").field("Ln 4", Some(60)).grip(), (300, 60));
    ui.get_mut::<StatusBar>(id).unwrap().set_text(0, "Saved");
    let access = ui.access();
    assert!(access.iter().any(|n| n.access.role == Role::Status && n.access.name == "Saved, Ln 4"));
}

fn window(bar: TitleBar) -> (Ui, NodeId) {
    let ui = ui(Box::new(Plain), Box::new(Plain), (400, 200), WindowFrame::new("Window").title_bar(bar));
    let root = ui.root();
    (ui, root)
}

#[test]
fn window_frame_buttons_and_hit_test() {
    let (mut ui, id) = window(TitleBar::Separate);
    let child = ui.add(id, Button::new("Body"));
    ui.layout();
    // Plain uses the base shape: border 4, band 30
    assert_eq!(ui.rect(child), [4, 34, 396, 196]);
    let hit = |ui: &Ui, x, y| ui.get::<WindowFrame>(id).unwrap().hit_test(&ui.env, ui.rect(id), x, y);
    assert_eq!(hit(&ui, 100, 15), Hit::Caption);
    assert_eq!(hit(&ui, 100, 100), Hit::Client);
    assert_eq!(hit(&ui, 1, 100), Hit::Resize(-1, 0));
    assert_eq!(hit(&ui, 399, 199), Hit::Resize(1, 1));
    assert_eq!(hit(&ui, 2, 8), Hit::Resize(-1, -1));
    assert_eq!(hit(&ui, 500, 100), Hit::Nothing);
    let (x, y) = item(&mut ui, "Close");
    assert_eq!(hit(&ui, x, y), Hit::Button(CaptionButton::Close));
    ui.pointer_move(1, 100);
    assert_eq!(ui.cursor(), Cursor::SizeHorizontal);
    for name in ["Minimize", "Maximize", "Close"] {
        press_item(&mut ui, name);
    }
    assert_eq!(actions(&mut ui), [Action::Command(WindowFrame::MINIMIZE), Action::Command(WindowFrame::MAXIMIZE), Action::Command(WindowFrame::CLOSE)]);
    ui.pointer_down(100, 15, 2, uui_core::Button::Main, Mods::default());
    ui.pointer_up(100, 15);
    assert_eq!(actions(&mut ui), [Action::Command(WindowFrame::MAXIMIZE)]);
    ui.get_mut::<WindowFrame>(id).unwrap().set_maximized(true);
    ui.layout();
    assert_eq!(ui.rect(child), [0, 30, 400, 200]);
    assert_eq!(hit(&ui, 1, 100), Hit::Client);
    press_item(&mut ui, "Restore");
    assert_eq!(actions(&mut ui), [Action::Command(WindowFrame::RESTORE)]);
    // a press released elsewhere does nothing; the content keeps its own
    let (x, y) = item(&mut ui, "Close");
    ui.pointer_down(x, y, 1, uui_core::Button::Main, Mods::default());
    ui.pointer_up(100, 100);
    assert!(actions(&mut ui).is_empty());
    assert_partial_repaint(&mut ui, (400, 200));
}

/// The cursor tells what the host will do with a press there.
#[test]
fn the_cursor_agrees_with_hit_test() {
    for (shape, maximized) in [(CaptionShape::BASE, false), (CaptionShape { margin: -3, border: 6, ..CaptionShape::BASE }, false), (CaptionShape::BASE, true)] {
        let mut ui = ui(Box::new(Plain), Box::new(Look(shape, false)), (200, 120), WindowFrame::new("Window"));
        let id = ui.root();
        ui.get_mut::<WindowFrame>(id).unwrap().set_maximized(maximized);
        for y in 0..120 {
            for x in 0..200 {
                ui.pointer_move(x, y);
                let expected = match ui.get::<WindowFrame>(id).unwrap().hit_test(&ui.env, ui.rect(id), x, y) {
                    Hit::Resize(_, 0) => Cursor::SizeHorizontal,
                    Hit::Resize(0, _) => Cursor::SizeVertical,
                    Hit::Resize(a, b) => if a == b { Cursor::SizeDown } else { Cursor::SizeUp },
                    _ => Cursor::Arrow,
                };
                assert_eq!(ui.cursor(), expected, "at {x}, {y}");
            }
        }
    }
}

#[test]
fn a_maximized_window_keeps_its_buttons_inside() {
    let shape = CaptionShape { margin: -1, unified_margin: -1, ..CaptionShape::BASE };
    let right = |maximized| caption_buttons(&shape, [0, 0, 400, 200], 30, false, CaptionButtons { maximized, ..CaptionButtons::default() })[2].2[2];
    assert_eq!((right(false), right(true)), (401, 400));
}

/// In a unified bar the buttons stand on the content: a dark frame on light
/// controls, or the other way round, brings its own title band.
#[test]
fn a_frame_of_the_other_scheme_puts_its_band_behind_the_buttons() {
    let size = (400, 200);
    let under = |dark| {
        let frame = Look(CaptionShape::BASE, dark);
        let mut ui = ui(Box::new(Plain), Box::new(frame), size, WindowFrame::new("Window").title_bar(TitleBar::Unified));
        assert_partial_repaint(&mut ui, size);
        let shot = shot_ui(&mut ui, size);
        // below the buttons, beside them, and below the row
        [shot.at(380, 40), shot.at(200, 40), shot.at(380, 70)]
    };
    let window = Plain.color(ColorRole::Window);
    assert_eq!(under(false), [window; 3]);
    assert_eq!(under(true), [0xFFFFFF, window, window]);
}

#[test]
fn unified_and_reserved_frames() {
    let (mut ui, id) = window(TitleBar::Unified);
    // content of a unified window keeps the buttons free: the scaffold does
    let child = ui.add(id, Scaffold::new());
    ui.layout();
    assert_eq!(ui.rect(child), [4, 4, 396, 196]);
    let hit = |ui: &Ui, x, y| ui.get::<WindowFrame>(id).unwrap().hit_test(&ui.env, ui.rect(id), x, y);
    assert_eq!(hit(&ui, 100, 20), Hit::Unified);
    // the buttons answer although the content's rectangle covers them
    press_item(&mut ui, "Close");
    assert_eq!(actions(&mut ui), [Action::Command(WindowFrame::CLOSE)]);
    let (mut ui, id) = window(TitleBar::Reserved);
    let child = ui.add(id, Button::new("Body"));
    ui.layout();
    assert_eq!(ui.rect(child)[1], 34);
}

/// One of each, inside a window.
#[test]
fn sheet() {
    let size = (760, 640);
    let mut ui = ui(Box::new(Plain), Box::new(Plain), size, WindowFrame::new("Navigation"));
    let page = ui.add(ui.root(), Page);
    ui.add(page, menus());
    ui.add(page, tools());
    ui.add(page, Breadcrumb::new("Path", &["Home", "Projects", "universal"]));
    let tabs_id = ui.add(page, Tabs::new(&["General", "View", "Advanced"]));
    Tabs::add_panel(&mut ui, tabs_id, Spacer(48));
    let row = ui.add(page, Flex::row().gap(8).align(Align::Stretch).height(250));
    ui.add(row, SideBar::new("Folders", places()).selected(1));
    ui.add(row, SideBar::new("Rail", places()).rail().selected(3));
    ui.add(row, groups());
    ui.add(page, NavigationBar::new("Main", places().split_off(1)).selected(0));
    ui.add(page, StatusBar::new("Ready").field("Ln 4, Col 2", Some(100)).field("UTF-8", Some(60)).grip());
    ui.layout();
    ui.focus_on(Some(tabs_id));
    press(&mut ui, Key::Right);
    let (x, y) = item(&mut ui, "Cut");
    ui.pointer_move(x, y);
    check(env!("CARGO_MANIFEST_DIR"), "navigation", &shot_ui(&mut ui, size));
    assert_partial_repaint(&mut ui, size);
}
