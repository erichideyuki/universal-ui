// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the navigation components through `Ui`, with the plain theme.

use uui_controls::{Button, Icon};
use uui_core::*;
use uui_navigation::*;
use uui_overlays::MenuEntry;
use uui_testkit::{Plain, assert_partial_repaint, check, press, shot_ui, ui};

/// The plain theme with another caption, dark or not, and a colour of its own
/// for an open menu title.
struct Look(CaptionShape, bool, Plain);

const OPEN: Rgb = 0x123456;

impl Theme for Look {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
        if part == Part::MenuItem && s.has(State::OPEN) {
            t.fill(r, OPEN);
            return Drawn::Done;
        }
        self.2.draw(t, part, r, s, colors)
    }
    fn content(&self, part: Part, r: Rect, s: State) -> Rect {
        self.2.content(part, r, s)
    }
    fn label(&self, part: Part, s: State, colors: &[ColorRef]) -> Label {
        self.2.label(part, s, colors)
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        self.2.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        self.2.metric(metric)
    }
    fn default_colors(&self) -> &[ColorRef] {
        self.2.default_colors()
    }
}

impl Style for Look {
    fn tuning(&self) -> &Tuning {
        self.2.tuning()
    }
    fn tuning_mut(&mut self) -> &mut Tuning {
        self.2.tuning_mut()
    }
    fn own_corner(&self, corner: Corner) -> i32 {
        self.2.own_corner(corner)
    }
    fn draws(&self, part: Common) -> bool {
        self.2.draws(part)
    }
    fn name(&self) -> &'static str {
        "Look"
    }
    fn dark(&self) -> bool {
        self.1
    }
    fn own_text(&self, role: TextRole) -> TextStyle {
        self.2.own_text(role)
    }
    fn own_size(&self, size: Size) -> Option<i32> {
        self.2.own_size(size)
    }
    fn own_color(&self, role: ColorRole) -> Rgb {
        self.2.own_color(role)
    }
    fn caption(&self) -> CaptionShape {
        self.0
    }
}

/// The plain theme with another arrangement of the tabs.
struct Rows(TabLayout, Plain);

impl Theme for Rows {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
        self.1.draw(t, part, r, s, colors)
    }
    fn content(&self, part: Part, r: Rect, s: State) -> Rect {
        self.1.content(part, r, s)
    }
    fn label(&self, part: Part, s: State, colors: &[ColorRef]) -> Label {
        self.1.label(part, s, colors)
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        self.1.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        self.1.metric(metric)
    }
    fn default_colors(&self) -> &[ColorRef] {
        self.1.default_colors()
    }
}

impl Style for Rows {
    fn tuning(&self) -> &Tuning {
        self.1.tuning()
    }
    fn tuning_mut(&mut self) -> &mut Tuning {
        self.1.tuning_mut()
    }
    fn own_corner(&self, corner: Corner) -> i32 {
        self.1.own_corner(corner)
    }
    fn draws(&self, part: Common) -> bool {
        self.1.draws(part)
    }
    fn name(&self) -> &'static str {
        "Rows"
    }
    fn own_text(&self, role: TextRole) -> TextStyle {
        self.1.own_text(role)
    }
    fn own_size(&self, size: Size) -> Option<i32> {
        self.1.own_size(size)
    }
    fn own_color(&self, role: ColorRole) -> Rgb {
        self.1.own_color(role)
    }
    fn caption(&self) -> CaptionShape {
        self.1.caption()
    }
    fn tabs(&self) -> TabLayout {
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
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, Page);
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

/// Segments are apart from their panel; the other tabs touch it.
#[test]
fn only_segments_keep_a_gap_from_the_panel() {
    let mut gaps = Vec::new();
    for layout in [TabLayout::Attached, TabLayout::Segmented] {
        let mut ui = ui(Box::new(Rows(layout, Plain::default())), Box::new(Plain::default()), (400, 200), Page);
        let root = ui.root();
        let id = ui.add(root, tabs());
        let panel = Tabs::add_panel(&mut ui, id, Button::new("in first"));
        ui.layout();
        let tab = ui.access().into_iter().find(|n| n.access.name == "General").unwrap().rect;
        gaps.push(ui.rect(panel)[1] - tab[3]);
        assert_partial_repaint(&mut ui, (400, 200));
    }
    assert_eq!(gaps[0], 0);
    assert!(gaps[1] >= 8, "{gaps:?}");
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
    let mut ui = ui(Box::new(Look(CaptionShape::BASE, false, Plain::default())), Box::new(Plain::default()), size, menus());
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

#[test]
fn a_narrow_tool_bar_stays_in_its_place() {
    let bars: [(fn() -> ToolBar, i32); 3] = [(tools, 0), (|| tools().bare(), 0), (|| tools().bare(), 8)];
    for (make, gap) in bars {
        let (mut ui, id) = one(make(), (400, 200));
        ui.set_token("uui.size.tool-group-gap", Some(Value::Px(gap)));
        ui.set_token("uui.size.tool-group-pad", Some(Value::Px(gap / 2)));
        for width in 17..300 {
            ui.resize(width, 200);
            ui.layout();
            let r = ui.rect(id);
            for n in ui.access().into_iter().filter(|n| n.item.is_some()) {
                assert!(n.rect[0] >= r[0] && n.rect[2] <= r[2], "{} {:?} leaves {r:?}", n.access.name, n.rect);
            }
        }
    }
}

/// A separator is between two buttons, in the bar and in its menu.
#[test]
fn a_tool_bar_cut_at_a_separator_leaves_it_out() {
    let lines = |width: i32| {
        let (mut ui, id) = one(tools(), (width + 16, 300));
        let y = ui.rect(id)[1] + 14;
        let row = |ui: &mut Ui, y: i32| {
            let shot = shot_ui(ui, (width + 16, 300));
            let r = ui.rect(id);
            (r[0]..r[2]).filter(|x| shot.at(*x, y) == Plain::default().color(ColorRole::Line)).count()
        };
        let inside = row(&mut ui, y);
        press_item(&mut ui, "More");
        let menu = ui.access().into_iter().filter(|n| matches!(&*n.access.name, "Mark" | "Send")).map(|n| n.rect[1]).min().unwrap();
        (inside, menu)
    };
    // 4 at each end, 28 for each button, 9 for the separator: cut before it and after it
    let (before, after) = (lines(8 + 28 * 3 + 2), lines(8 + 28 * 3 + 9 + 2));
    assert_eq!(before, after);
}

/// A tool bar at the end of an appbar keeps its "more" button when what is at
/// the start would take all the room.
#[test]
fn the_end_of_an_appbar_is_not_covered_by_its_start() {
    for width in (120..400).step_by(4) {
        let screen = Scaffold::new().title_bar(TitleBar::Outside).pane(PaneDecl::new()).appbar(BarDecl::new());
        let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (width, 200), screen);
        let root = ui.root();
        let start = Scaffold::set_bar(&mut ui, root, 0, BarPart::Start, Button::new("A long name for a pane"));
        let end = Scaffold::set_bar(&mut ui, root, 0, BarPart::End, tools().bare());
        ui.layout();
        assert!(ui.rect(start)[2] <= ui.rect(end)[0], "{width}");
        assert!(ui.access().iter().any(|n| n.access.name == "More" || n.access.name == "Send"), "{width}");
    }
}

#[test]
fn menus_that_do_not_fit_go_to_a_menu() {
    let (mut ui, id) = one(menus(), (400, 200));
    let edit = ui.access().iter().find(|n| n.access.name == "Edit").unwrap().rect;
    // one pixel short
    ui.resize(edit[2] - 1 + 8, 200);
    let names = |ui: &mut Ui| ui.access().into_iter().filter(|n| n.access.role == Role::MenuItem).map(|n| n.access.name).collect::<Vec<_>>();
    assert_eq!(names(&mut ui), ["File", "More"]);
    ui.focus_on(Some(id));
    press(&mut ui, Key::End);
    press(&mut ui, Key::Down);
    assert_eq!(ui.get::<MenuBar>(id).unwrap().open_menu(), Some(2));
    press(&mut ui, Key::Right); // into the menu that did not fit
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Command(3)]);
    assert_eq!(ui.layer_count(), 0);
    // no title without a place takes the keyboard
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Down);
    assert_eq!(ui.get::<MenuBar>(id).unwrap().open_menu(), Some(0));
    press(&mut ui, Key::Escape);
    assert_partial_repaint(&mut ui, (edit[2] + 7, 200));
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
    let current: Vec<bool> = ui.access().iter().filter(|n| n.access.role == Role::Link).map(|n| n.access.current).collect();
    assert_eq!(current, [false, false, true]);
    assert_partial_repaint(&mut ui, (300, 200));
}

#[test]
fn a_short_rail_scrolls_to_the_keyboard_item() {
    let (mut ui, id) = one(SideBar::new("Folders", places()).rail(), (300, 90));
    let seen = |ui: &mut Ui| ui.access().iter().find(|n| n.access.name == "Trash").is_some_and(|n| n.rect[1] < n.rect[3]);
    assert!(!seen(&mut ui));
    ui.focus_on(Some(id));
    press(&mut ui, Key::End);
    assert!(seen(&mut ui));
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
    press_item(&mut ui, "More");
    assert_eq!(ui.layer_count(), 1);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Select(0)]);
    // another level closes the menu
    press_item(&mut ui, "More");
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
    let ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 200), WindowFrame::new("Window").title_bar(bar));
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

/// A window that is maximized has its buttons in another place, and the pointer that pressed one stands still.
#[test]
fn a_button_that_leaves_the_pointer_is_not_lit() {
    let size = (400, 200);
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, WindowFrame::new("Documents"));
    let id = ui.root();
    let place = |ui: &mut Ui, name: &str| ui.access().iter().find(|n| n.access.name == name).unwrap().rect;
    let before = place(&mut ui, "Maximize");
    ui.get_mut::<WindowFrame>(id).unwrap().set_maximized(true);
    ui.layout();
    let after = place(&mut ui, "Restore");
    // a corner of the first that the second has not
    let (x, y) = [(before[0], before[1]), (before[2] - 1, before[3] - 1), (before[0], before[3] - 1)].into_iter().find(|(x, y)| !uui_core::shape::contains(after, *x, *y)).expect("they are in other places");
    ui.get_mut::<WindowFrame>(id).unwrap().set_maximized(false);
    ui.pointer_move(x, y);
    ui.get_mut::<WindowFrame>(id).unwrap().set_maximized(true);
    let still = shot_ui(&mut ui, size);
    ui.pointer_move(x, y);
    assert!(still == shot_ui(&mut ui, size));
}

/// The cursor tells what the host will do with a press there.
#[test]
fn the_cursor_agrees_with_hit_test() {
    for (shape, maximized) in [(CaptionShape::BASE, false), (CaptionShape { margin: -3, border: 6, ..CaptionShape::BASE }, false), (CaptionShape::BASE, true)] {
        let mut ui = ui(Box::new(Plain::default()), Box::new(Look(shape, false, Plain::default())), (200, 120), WindowFrame::new("Window"));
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
        let frame = Look(CaptionShape::BASE, dark, Plain::default());
        let mut ui = ui(Box::new(Plain::default()), Box::new(frame), size, WindowFrame::new("Window").title_bar(TitleBar::Unified));
        assert_partial_repaint(&mut ui, size);
        let shot = shot_ui(&mut ui, size);
        // below the buttons, beside them, and below the row
        [shot.at(380, 40), shot.at(200, 40), shot.at(380, 70)]
    };
    let window = Plain::default().color(ColorRole::Window);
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
    ui.pointer_down(100, 20, 2, uui_core::Button::Main, Mods::default());
    ui.pointer_up(100, 20);
    assert_eq!(actions(&mut ui), [Action::Command(WindowFrame::MAXIMIZE)]);
    ui.pointer_down(100, 120, 2, uui_core::Button::Main, Mods::default());
    ui.pointer_up(100, 120);
    assert!(actions(&mut ui).is_empty());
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
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, WindowFrame::new("Navigation"));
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
    ui.add(row, folders().selected(2));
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

/// Folders as an app of notes has them.
fn folders() -> SideBar {
    let folder = |label: &str, level: u8, count: &str| NavItem::new(Icon::Folder, label).level(level).count(count);
    SideBar::new("Folders", vec![
        NavItem::section("Cloud").expanded(true),
        folder("All notes", 1, "24"),
        folder("Work", 1, "9").expanded(true),
        folder("Meetings", 2, "4").badge("new"),
        folder("Trash", 1, "2").tint(Tint::Fixed(0xC03030)),
        NavItem::section("Tags").expanded(true),
        NavItem::new(Icon::Star, "Ideas").level(1).tint(Tint::Mono),
    ])
    .expanded()
}

fn shown(ui: &mut Ui) -> Vec<String> {
    ui.access().into_iter().filter(|n| n.access.role == Role::TreeItem).map(|n| n.access.name).collect()
}

#[test]
fn folders_and_sections_fold_by_keyboard() {
    let (mut ui, id) = one(folders().selected(3), (300, 400));
    ui.focus_on(Some(id));
    let expanded = |ui: &mut Ui, name: &str| ui.access().iter().find(|n| n.access.name == name).unwrap().access.expanded;
    press(&mut ui, Key::Left); // to the parent
    press(&mut ui, Key::Left); // folds it, and it takes the choice
    assert_eq!(actions(&mut ui), [Action::Open(false), Action::Select(2)]);
    assert_eq!(ui.get::<SideBar>(id).unwrap().toggled(), Some(2));
    assert_eq!(shown(&mut ui), ["Cloud", "All notes", "Work", "Trash", "Tags", "Ideas"]);
    assert_eq!((expanded(&mut ui, "Work"), expanded(&mut ui, "Trash")), (Some(false), None));
    press(&mut ui, Key::Down); // over what is folded
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Select(4)]);
    press(&mut ui, Key::Left); // to the section
    press(&mut ui, Key::Enter); // which only folds
    assert_eq!(actions(&mut ui), [Action::Open(false)]);
    assert_eq!(shown(&mut ui), ["Cloud", "Tags", "Ideas"]);
    assert_eq!(ui.get::<SideBar>(id).unwrap().current(), Some(4));
    press(&mut ui, Key::Right); // unfolds
    press(&mut ui, Key::Right); // goes in
    press(&mut ui, Key::Space);
    assert_eq!(actions(&mut ui), [Action::Open(true), Action::Select(1)]);
    // what was folded inside stays folded
    assert_eq!(shown(&mut ui), ["Cloud", "All notes", "Work", "Trash", "Tags", "Ideas"]);
    let access = ui.access();
    let work = access.iter().find(|n| n.access.name == "Work").unwrap();
    assert_eq!((work.access.position, &*work.access.description, work.access.level), (Some((2, 3)), "9", Some(2)));
    assert_partial_repaint(&mut ui, (300, 400));
    // assistive technology chooses an item, and folds a section
    ui.activate_item(id, 2);
    ui.activate_item(id, 2);
    assert_eq!(actions(&mut ui), [Action::Select(2), Action::Select(2)]);
    ui.activate_item(id, 0);
    assert_eq!(actions(&mut ui), [Action::Open(false)]);
}

#[test]
fn the_pointer_folds_by_the_mark_and_by_the_section_title() {
    let (mut ui, id) = one(folders().selected(1), (300, 400));
    let r = ui.access().iter().find(|n| n.access.name == "Work").unwrap().rect;
    press_at(&mut ui, (r[0] + 8 + 8, (r[1] + r[3]) / 2));
    assert_eq!(actions(&mut ui), [Action::Open(false)]);
    assert_eq!(ui.get::<SideBar>(id).unwrap().current(), Some(1));
    press_item(&mut ui, "Work");
    assert_eq!(actions(&mut ui), [Action::Select(2)]);
    press_item(&mut ui, "Cloud");
    assert_eq!(actions(&mut ui), [Action::Open(false)]);
    assert_eq!(shown(&mut ui), ["Cloud", "Tags", "Ideas"]);
}

#[test]
fn a_rail_shows_the_first_level_whatever_is_folded() {
    let mut side = folders().rail();
    side.items_mut()[0].expanded = Some(false);
    let (mut ui, id) = one(side, (300, 400));
    let names: Vec<String> = ui.access().into_iter().filter(|n| n.access.role == Role::Link).map(|n| n.access.name).collect();
    assert_eq!(names, ["All notes", "Work", "Trash", "Ideas"]);
    ui.focus_on(Some(id));
    assert!(!press(&mut ui, Key::Right));
    assert_partial_repaint(&mut ui, (300, 400));
}

/// The highlight goes to the inset, which only the component adds, and nothing
/// of an item is outside of it.
#[test]
fn everything_of_a_side_bar_item_is_inside_its_highlight() {
    for scale in [Scale::ONE, Scale::ratio(5, 4), Scale::ratio(2, 1)] {
        for width in (160..=320).step_by(8) {
            for chosen in [1, 2, 3, 4, 6] {
                let size = (scale.px(width), scale.px(300));
                let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, folders().selected(chosen).bare());
                ui.set_scale(scale);
                assert!(ui.set_token("uui.size.side-inset", Some(Value::Px(8))));
                let id = ui.root();
                for t in ui.get_mut::<SideBar>(id).unwrap().items_mut() {
                    t.label = "A label that is far too long for the bar".into();
                }
                let shot = shot_ui(&mut ui, size);
                let inset = scale.px(8);
                for y in 0..size.1 {
                    for x in (0..inset).chain(size.0 - inset..size.0) {
                        assert_eq!(shot.at(x, y), 0xFF00FF, "{x}, {y} at {width}, item {chosen}, {scale:?}");
                    }
                }
                let q = ui.access().into_iter().find(|n| n.item == Some(chosen)).unwrap().rect;
                assert_eq!([q[0], q[2]], [inset, size.0 - inset]);
                assert_eq!([shot.at(q[0] + 1, (q[1] + q[3]) / 2), shot.at(q[2] - 2, (q[1] + q[3]) / 2)], [0x3060C0; 2]);
            }
        }
    }
}

#[test]
fn a_bare_tool_bar_groups_its_runs() {
    let paint = |gap: i32| {
        let (mut ui, id) = one(tools().bare(), (400, 100));
        ui.set_token("uui.size.tool-group-gap", Some(Value::Px(gap)));
        ui.set_token("uui.size.tool-group-pad", Some(Value::Px(4)));
        ui.layout();
        let r = ui.rect(id);
        assert_partial_repaint(&mut ui, (400, 100));
        let item = |ui: &mut Ui, name: &str| ui.access().iter().find(|n| n.access.name == name).unwrap().rect;
        (r[3] - r[1], item(&mut ui, "Cut")[0] - r[0], item(&mut ui, "Mark")[0] - item(&mut ui, "Copy")[2], shot_ui(&mut ui, (400, 100)).at(r[0] + 380 - 8, r[1] + 5))
    };
    let window = Plain::default().color(ColorRole::Window);
    // lines: a gap of 8 around the line; groups: their padding and the gap
    assert_eq!(paint(0), (28, 0, 9, window));
    assert_eq!(paint(8), (36, 4, 4 + 8 + 4, window));
    // what does not fit goes to a group of its own at the end
    let (mut ui, id) = one(tools().bare(), (130, 100));
    ui.set_token("uui.size.tool-group-gap", Some(Value::Px(8)));
    ui.set_token("uui.size.tool-group-pad", Some(Value::Px(4)));
    ui.layout();
    let more = ui.access().iter().find(|n| n.access.name == "More").unwrap().rect;
    assert_eq!(more[2], ui.rect(id)[2] - 4);
    assert_partial_repaint(&mut ui, (130, 100));
}

fn area(r: Rect) -> i32 {
    (r[2] - r[0]).max(0) * (r[3] - r[1]).max(0)
}

/// Adds a widget to a node.
type Add = fn(&mut Ui, NodeId);

/// Passing from one item to its neighbour paints those two and nothing else,
/// and gives the image a whole painting gives.
#[test]
fn hovering_repaints_two_items_at_most() {
    let cases: [(Add, [&str; 2]); 7] = [
        (|ui, at| _ = ui.add(at, folders()), ["All notes", "Work"]),
        (|ui, at| _ = ui.add(at, menus()), ["File", "Edit"]),
        (|ui, at| _ = ui.add(at, tools()), ["Mark", "Send"]),
        (|ui, at| _ = ui.add(at, tools().bare()), ["Cut", "Send"]),
        (|ui, at| _ = ui.add(at, Tabs::new(&["General", "View", "Advanced"])), ["General", "View"]),
        (|ui, at| _ = ui.add(at, Breadcrumb::new("Path", &["Home", "Projects"])), ["Home", "Projects"]),
        (|ui, at| _ = ui.add(at, groups()), ["New folder", "Publish"]),
    ];
    for scale in [Scale::ONE, Scale::ratio(3, 2)] {
        for (build, names) in &cases {
            // in a whole window: neither the frame nor the scaffold is painted again
            let size = (scale.px(700), scale.px(420));
            let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, WindowFrame::new("Window").title_bar(TitleBar::Unified));
            ui.set_scale(scale);
            let root = ui.root();
            let screen = ui.add(root, Scaffold::new());
            let page = Scaffold::set_pane(&mut ui, screen, 0, Flex::column());
            build(&mut ui, page);
            let [a, b] = names.map(|n| item(&mut ui, n));
            let [ra, rb] = names.map(|n| ui.access().iter().find(|i| i.access.name == n).unwrap().rect);
            ui.pointer_move(a.0, a.1);
            let mut image = shot_ui(&mut ui, size);
            for (to, most) in [(b, area(ra) + area(rb)), ((size.0 / 2, size.1 - scale.px(20)), area(rb))] {
                ui.pointer_move(to.0, to.1);
                let damage = ui.take_damage();
                let reach = 2 * scale.px(2);
                let edge: i32 = damage.iter().map(|r| (r[2] - r[0] + r[3] - r[1]) * reach).sum();
                let painted: i32 = damage.iter().map(|r| area(*r)).sum();
                assert!(painted > 0 && painted <= most + edge, "{names:?}: {damage:?}");
                for r in damage {
                    let mut target = uui_render_soft::Pixels::new(&mut image.pixels, size.0, size.1);
                    target.set_clip(r);
                    ui.paint(&mut target);
                }
                assert!(image == shot_ui(&mut ui, size), "{names:?}: partial painting differs");
            }
        }
    }
}

/// The buttons of the frame light up alone too, whatever the content does.
#[test]
fn hovering_a_caption_button_repaints_only_it() {
    let (mut ui, id) = window(TitleBar::Unified);
    ui.add(id, Scaffold::new());
    let [a, b] = ["Minimize", "Close"].map(|n| item(&mut ui, n));
    ui.pointer_move(a.0, a.1);
    shot_ui(&mut ui, (400, 200));
    ui.pointer_move(b.0, b.1);
    let painted: i32 = ui.take_damage().into_iter().map(area).sum();
    assert!(painted > 0 && painted <= 2 * 28 * 24 + 100, "{painted}");
}

/// A title is centred in the window at every scale while it fits.
#[test]
fn a_centred_title_is_in_the_middle_of_the_window() {
    let shape = CaptionShape { centre_title: true, icon: false, ..CaptionShape::BASE };
    for scale in uui_testkit::marks::SCALES {
        let size = (scale.px(400) + 1, scale.px(200));
        let mut ui = ui(Box::new(Plain::default()), Box::new(Look(shape, false, Plain::default())), size, WindowFrame::new("HHHH"));
        ui.set_scale(scale);
        let band = scale.px(30);
        let shot = shot_ui(&mut ui, size);
        let text = |c: Rgb| c == 0x202020;
        // only the title band, clear of the buttons
        let mut row = shot.clone();
        for y in 0..row.height {
            for x in 0..row.width {
                if y > band || x > size.0 - scale.px(90) {
                    row.pixels[(y * row.width + x) as usize] = 0;
                }
            }
        }
        let r = uui_testkit::marks::extent(&row, text).unwrap();
        // the last letter of the test font has a column of space after it
        assert!((r[0] + r[2] + 1 - size.0).abs() <= 2, "{r:?} of {size:?} at {scale:?}");
        assert!((r[1] + r[3] - 2 * scale.px(4) - band).abs() <= 1, "{r:?} at {scale:?}");
    }
}

const SIZE: (i32, i32) = (420, 600);

/// Items may go away under the pointer; the next move finds nothing to paint
/// in their place.
#[test]
fn items_that_leave_under_the_pointer_are_forgotten() {
    let (mut ui, pane) = one(groups(), SIZE);
    let root = ui.root();
    let bar = ui.add(root, tools());
    let link = item(&mut ui, "Publish");
    ui.pointer_move(link.0, link.1);
    ui.get_mut::<TaskPane>(pane).unwrap().groups_mut().clear();
    ui.pointer_move(link.0 + 1, link.1);
    let send = item(&mut ui, "Send");
    ui.pointer_move(send.0, send.1);
    ui.get_mut::<ToolBar>(bar).unwrap().items_mut().truncate(1);
    ui.pointer_move(send.0 + 1, send.1);
    shot_ui(&mut ui, SIZE);
}

/// The ink of a key begins at the paint of what it chose, so that is asked for
/// even when nothing else changes there.
#[test]
fn choosing_by_key_paints_the_item() {
    let cases: [Add; 4] = [
        |ui, at| _ = ui.add(at, Breadcrumb::new("Path", &["Home", "Projects"])),
        |ui, at| _ = ui.add(at, tools()),
        |ui, at| _ = ui.add(at, folders()),
        |ui, at| _ = ui.add(at, groups()),
    ];
    for (i, build) in cases.iter().enumerate() {
        let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Page);
        let root = ui.root();
        build(&mut ui, root);
        press(&mut ui, Key::Tab);
        shot_ui(&mut ui, SIZE);
        ui.take_damage();
        press(&mut ui, Key::Enter);
        assert!(!ui.take_damage().is_empty(), "case {i}");
    }
}

/// The items of a component have the height of the letters in them, however
/// large the app makes these. `more` is what an item has besides its line.
fn holds_letters(name: &str, make: impl Fn() -> Box<dyn FnOnce(&mut Ui) -> NodeId>, role: TextRole, more: i32) {
    for scale in [Scale::ONE, Scale::ratio(5, 4), Scale::ratio(2, 1)] {
        let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (1200, 900), Page);
        ui.set_scale(scale);
        for role in TextRole::ALL {
            assert!(ui.set_token(&Token::TextSize(*role).name(), Some(Value::Px(48))));
            assert!(ui.set_token(&Token::TextLine(*role).name(), Some(Value::Px(60))));
        }
        let id = make()(&mut ui);
        ui.layout();
        let least = ui.env.line(role) + scale.px(more);
        assert!(least >= scale.px(60));
        let whole = ui.rect(id);
        assert!(whole[3] - whole[1] >= least, "{name} at {scale:?}");
        for n in ui.access().iter().filter(|n| n.item.is_some()) {
            assert!(n.rect[3] - n.rect[1] >= least, "{name}: {} at {scale:?}", n.access.name);
        }
    }
}

#[test]
fn a_row_holds_its_letters() {
    fn add<W: Widget>(make: impl Fn() -> W + Copy + 'static) -> impl Fn() -> Box<dyn FnOnce(&mut Ui) -> NodeId> {
        move || Box::new(move |ui| ui.add(ui.root(), make()))
    }
    let places = || vec![NavItem::section("Cloud").expanded(true), NavItem::new(Icon::Folder, "Notes").level(1).count("4"), NavItem::new(Icon::Star, "Ideas")];
    let tools = || ToolBar::new("Tools", vec![ToolItem::labelled(1, "Share")]);
    holds_letters("tabs", add(tabs), TextRole::Button, 4);
    holds_letters("menu bar", add(menus), TextRole::Menu, 0);
    holds_letters("breadcrumb", add(|| Breadcrumb::new("Path", &["Computer", "Work"])), TextRole::Strong, 0);
    holds_letters("status bar", add(|| StatusBar::new("Ready").grip()), TextRole::Small, 4);
    holds_letters("task pane", add(|| TaskPane::new("Tasks", vec![TaskGroup::new("File", vec![TaskItem::new(1, "Copy")])])), TextRole::Body, 0);
    holds_letters("tool bar", add(tools), TextRole::Button, 0);
    holds_letters("bare tool bar", add(move || tools().bare()), TextRole::Button, 0);
    holds_letters("side bar", add(move || SideBar::new("Places", places()).expanded()), TextRole::Small, 0);
    let icon = Plain::default().size(Size::Icon) + 2;
    holds_letters("rail", add(move || SideBar::new("Places", places()).rail()), TextRole::Small, icon);
    holds_letters("navigation bar", add(move || NavigationBar::new("Places", places())), TextRole::Small, icon);

    // the bars of a scaffold, and the row of its window, are those of the tool bar and the menu bar
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (1200, 900), WindowFrame::new("Mail").title_bar(TitleBar::Unified));
    for role in [TextRole::Button, TextRole::Menu] {
        ui.set_token(&Token::TextSize(role).name(), Some(Value::Px(80)));
    }
    let root = ui.root();
    let screen = ui.add(root, Scaffold::new().pane(PaneDecl::view()).appbar(BarDecl::new()));
    let bar = Scaffold::set_bar(&mut ui, screen, 0, BarPart::Start, tools().bare());
    ui.layout();
    let (r, line) = (ui.rect(bar), ui.env.line(TextRole::Button));
    assert!(r[3] - r[1] >= line);
    let frame = ui.get::<WindowFrame>(root).unwrap();
    let whole = ui.rect(root);
    assert_eq!(frame.hit_test(&ui.env, whole, 600, whole[1] + line - 2), Hit::Unified);
}

fn inside(a: Rect, b: Rect) -> bool {
    a[0] >= b[0] && a[1] >= b[1] && a[2] <= b[2] && a[3] <= b[3]
}

fn meet(a: Rect, b: Rect) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// T3: the title bar is unified in every frame, except where the window buttons
/// would be over a card. The scaffold follows the frame, and in no width, with
/// no rail and in no title bar is a card under a button.
#[test]
fn window_buttons_are_never_half_over_a_card() {
    let list = PaneDecl::new;
    let bar = BarDecl::new;
    // name, panes, bars, unified with the buttons on the right and on the left
    type Case = (&'static str, Vec<PaneDecl>, Vec<BarDecl>, [bool; 2]);
    let cases: [Case; 5] = [
        ("flat", vec![list(), list()], vec![bar(), bar()], [true, true]),
        ("card on the right", vec![list(), PaneDecl::card()], vec![bar(), bar()], [false, true]),
        ("card on the left", vec![PaneDecl::card(), list()], vec![bar(), bar()], [true, true]),
        ("cards", vec![PaneDecl::card(), PaneDecl::card()], vec![bar(), bar()], [false, true]),
        ("bar over the cards", vec![PaneDecl::card(), PaneDecl::card()], vec![bar().above().colspan(2), bar()], [true, true]),
    ];
    for (name, panes, bars, want) in cases {
        for (side, want) in [(Side::Right, want[0]), (Side::Left, want[1])] {
            for asked in [TitleBar::Auto, TitleBar::Unified, TitleBar::Separate] {
                let frame = Look(CaptionShape { side, ..CaptionShape::BASE }, false, Plain::default());
                let mut ui = ui(Box::new(Plain::default()), Box::new(frame), (1000, 500), WindowFrame::new("Window").title_bar(asked));
                let window = ui.root();
                let mut screen = Scaffold::new().rail(RailMode::Expanded);
                screen = panes.iter().fold(screen, |s, p| s.pane(*p));
                let screen = ui.add(window, bars.iter().fold(screen, |s, b| s.appbar(*b)));
                Scaffold::set_rail(&mut ui, screen, SideBar::new("Places", vec![NavItem::new(Icon::Folder, "Home")]).expanded());
                for (width, collapse) in [(1000, false), (1000, true), (700, false), (400, false)] {
                    ui.resize(width, 500);
                    ui.layout();
                    if collapse {
                        Scaffold::toggle_rail(&mut ui, screen);
                        ui.layout();
                    }
                    let (r, s) = (ui.rect(window), ui.rect(screen));
                    let shape = ui.env.caption();
                    let unified = s[1] - r[1] == shape.border;
                    assert_eq!(unified, match asked { TitleBar::Auto => want, bar => bar == TitleBar::Unified }, "{name} {side:?} {asked:?} {width}");
                    let l = ui.get::<Scaffold>(screen).unwrap().layout_in(&ui.env, s[2] - s[0], s[3] - s[1]);
                    let frame = ui.get::<WindowFrame>(window).unwrap().clone();
                    let buttons: Vec<Rect> = frame.access_items(&mut ui.env, r).into_iter().map(|b| b.rect).collect();
                    assert_eq!(buttons.len(), 3);
                    for b in buttons.iter().map(|b| [b[0] - s[0], b[1] - s[1], b[2] - s[0], b[3] - s[1]]) {
                        for p in l.panes.iter().filter(|p| p.kind == scaffold_layout::Kind::Card) {
                            // at the start they may be whole in the bar of the first card
                            let whole = side == Side::Left && l.bars.iter().any(|q| q.in_card && q.col == 0 && q.row == 0 && inside(b, q.back));
                            assert!(whole || !meet(b, p.rect), "{name} {side:?} {asked:?} {width}: {b:?} over the card {:?}", p.rect);
                        }
                        // nor over the contents of a bar
                        for q in l.bars.iter().map(|q| [q.rect[0] + q.pad[0], q.rect[1], q.rect[2] - q.pad[1], q.rect[3]]) {
                            assert!(!meet(b, q), "{name} {side:?} {asked:?} {width}: {b:?} over the bar {q:?}");
                        }
                    }
                    if collapse {
                        Scaffold::toggle_rail(&mut ui, screen);
                    }
                }
            }
        }
    }
}

/// T4: a frame of the older Windows keeps its title bar whatever is asked.
#[test]
fn some_frames_always_have_a_title_bar() {
    for asked in [TitleBar::Auto, TitleBar::Unified] {
        let frame = Look(CaptionShape { joins: false, ..CaptionShape::BASE }, false, Plain::default());
        let mut ui = ui(Box::new(Plain::default()), Box::new(frame), (900, 400), WindowFrame::new("Window").title_bar(asked));
        let window = ui.root();
        let screen = ui.add(window, Scaffold::new().title_bar(asked).pane(PaneDecl::new()).appbar(BarDecl::new()));
        Scaffold::set_bar(&mut ui, screen, 0, BarPart::Center, Button::new("Bar"));
        ui.layout();
        let (shape, s) = (ui.env.caption(), ui.rect(screen));
        assert_eq!(s[1], shape.border + shape.height);
        let l = ui.get::<Scaffold>(screen).unwrap().layout_in(&ui.env, s[2] - s[0], s[3] - s[1]);
        assert_eq!((l.caption, l.bars[0].rect[2]), ((0, 0), s[2] - s[0]), "no room kept for buttons that are elsewhere");
    }
}

/// A content that is not a scaffold does not know about the buttons.
#[test]
fn other_contents_get_a_title_bar() {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 300), WindowFrame::new("Window"));
    let window = ui.root();
    let content = ui.add(window, Flex::column());
    ui.layout();
    let shape = ui.env.caption();
    assert_eq!(ui.rect(content)[1], shape.border + shape.height);
}

/// A bar over the cards is out of them, and they start below it, all in line.
#[test]
fn a_bar_over_the_cards_is_not_in_one() {
    let screen = Scaffold::new().title_bar(TitleBar::Outside).spacing(8).pane(PaneDecl::card()).pane(PaneDecl::card())
        .appbar(BarDecl::new().above().colspan(2).height(50)).appbar(BarDecl::new().height(30));
    let ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (900, 400), screen);
    let l = ui.get::<Scaffold>(ui.root()).unwrap().layout_in(&ui.env, 900, 400);
    let (over, inside) = (l.bar(0).unwrap(), l.bar(1).unwrap());
    assert!(!over.in_card && inside.in_card);
    assert_eq!((over.rect[0], over.rect[2]), (l.panes[0].rect[0], l.panes[1].rect[2]));
    assert_eq!(over.rect[3] - over.rect[1], 50);
    assert_eq!([l.panes[0].rect[1], l.panes[1].rect[1]], [54, 54]);
    assert_eq!((inside.rect[1], inside.rect[3]), (54, 84));
}

/// The backdrop is under cards only: not without them, nor in a small window,
/// where they go away.
#[test]
fn cards_stand_on_the_backdrop() {
    for (pane, width, want) in [(PaneDecl::card(), 900, 0x123456), (PaneDecl::card(), 400, 0xF4F4F4), (PaneDecl::new(), 900, 0xF4F4F4)] {
        let mut controls = Plain::default();
        assert!(controls.set_token("uui.color.backdrop", Some(Value::Color(0x123456))));
        let mut ui = ui(Box::new(controls), Box::new(Plain::default()), (width, 300), Scaffold::new().title_bar(TitleBar::Outside).pane(pane));
        let shot = shot_ui(&mut ui, (width, 300));
        assert_eq!(shot.at(width / 2, 298), want, "{width}");
    }
}

/// C9: with the window buttons at the start, closing the side bar leaves every
/// card where it was; the buttons go whole into the bar of the first one.
#[test]
fn closing_the_side_bar_moves_no_card_down() {
    for spacing in [4, 8, 16, 24, 32] {
        for height in [0, 48] {
            for scale in [100, 125, 150, 200] {
                let win = WindowFrame::new("Mail");
                let win = if height > 0 { win.row(height + 2 * spacing) } else { win };
                let frame = Look(CaptionShape { side: Side::Left, align: CaptionAlign::Centre, button_height: 14, width: 14, close_width: 14, unified_margin: 18, ..CaptionShape::BASE }, false, Plain::default());
                let mut ui = ui(Box::new(Plain::default()), Box::new(frame), (2000, 900), win);
                ui.set_scale(Scale::ratio(scale, 100));
                let window = ui.root();
                let bar = BarDecl::new().height(height);
                let screen = ui.add(window, Scaffold::new().spacing(spacing).rail(RailMode::Expanded).pane(PaneDecl::card()).pane(PaneDecl::card()).appbar(bar).appbar(bar));
                Scaffold::set_rail(&mut ui, screen, SideBar::new("Places", vec![NavItem::new(Icon::Folder, "Home")]).expanded());
                let mut tops = Vec::new();
                for _ in 0..3 {
                    ui.layout();
                    let (r, s) = (ui.rect(window), ui.rect(screen));
                    let l = ui.get::<Scaffold>(screen).unwrap().layout_in(&ui.env, s[2] - s[0], s[3] - s[1]);
                    tops.push((s[1], l.panes.iter().map(|p| p.rect[1]).collect::<Vec<_>>(), l.bars.iter().map(|b| b.rect[1]).collect::<Vec<_>>()));
                    if l.toggle == scaffold_layout::Toggle::Bar {
                        let frame = ui.get::<WindowFrame>(window).unwrap().clone();
                        for b in frame.access_items(&mut ui.env, r) {
                            let b = [b.rect[0] - s[0], b.rect[1] - s[1], b.rect[2] - s[0], b.rect[3] - s[1]];
                            assert!(inside(b, l.panes[0].rect) && inside(b, l.bars[0].back), "S {spacing} bar {height} {scale}%: {b:?} in {:?}", l.panes[0].rect);
                            assert!(b[2] <= l.toggle_rect[0], "{b:?} over the toggle {:?}", l.toggle_rect);
                        }
                    }
                    Scaffold::toggle_rail(&mut ui, screen);
                }
                assert!(tops.iter().all(|t| *t == tops[0]), "S {spacing} bar {height} {scale}%: {tops:?}");
            }
        }
    }
}

/// The button of the rail is in line with the first bar of the cards also when
/// the title bar is outside.
#[test]
fn the_rail_toggle_is_in_line_with_the_bars_of_the_cards() {
    let screen = Scaffold::new().title_bar(TitleBar::Outside).spacing(8).rail(RailMode::Expanded).pane(PaneDecl::card()).appbar(BarDecl::new().height(48));
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (900, 400), screen);
    let id = ui.root();
    Scaffold::set_bar(&mut ui, id, 0, BarPart::Center, Button::new("Bar"));
    let l = ui.get::<Scaffold>(id).unwrap().layout_in(&ui.env, 900, 400);
    let (bar, toggle) = (l.bars[0].rect, l.toggle_rect);
    assert_eq!(bar[1] + bar[3], toggle[1] + toggle[3]);
}

/// T2: a unified bar with no appbar in the screen still has the row of the
/// window buttons, and the contents start below it.
#[test]
fn the_contents_are_never_under_the_window_buttons() {
    let bar = BarDecl::new;
    let cases: [(&str, Vec<PaneDecl>, Vec<BarDecl>); 4] = [
        ("no bars", vec![PaneDecl::new()], vec![]),
        ("a pane without a bar", vec![PaneDecl::new(), PaneDecl::new()], vec![bar()]),
        ("the pane of the bar is hidden", vec![PaneDecl::new().hidden(), PaneDecl::new()], vec![bar()]),
        ("a bar over one card", vec![PaneDecl::card(), PaneDecl::card()], vec![bar().above()]),
    ];
    for (name, panes, bars) in cases {
        for side in [Side::Left, Side::Right] {
            for width in [900, 500] {
                let frame = Look(CaptionShape { side, ..CaptionShape::BASE }, false, Plain::default());
                let mut ui = ui(Box::new(Plain::default()), Box::new(frame), (width, 400), WindowFrame::new("Window"));
                let window = ui.root();
                let mut decl = panes.iter().fold(Scaffold::new(), |s, p| s.pane(*p));
                decl = bars.iter().fold(decl, |s, b| s.appbar(*b));
                decl.set_active(panes.len() - 1);
                let screen = ui.add(window, decl);
                let bodies: Vec<NodeId> = (0..panes.len()).map(|i| Scaffold::set_pane(&mut ui, screen, i, Button::new("Body"))).collect();
                ui.layout();
                let r = ui.rect(window);
                assert_eq!(ui.rect(screen)[1], ui.env.caption().border, "{name}: unified");
                let frame = ui.get::<WindowFrame>(window).unwrap().clone();
                for b in frame.access_items(&mut ui.env, r) {
                    for body in &bodies {
                        assert!(!meet(b.rect, ui.rect(*body)), "{name} {side:?} {width}: {:?} over {:?}", b.rect, ui.rect(*body));
                    }
                }
            }
        }
    }
}

/// The bars of a card follow one another, whatever rows the bars over the cards
/// have, and its body comes after them.
#[test]
fn the_bars_of_a_card_do_not_overlap() {
    let bar = BarDecl::new;
    for bars in [
        vec![bar().above(), bar(), bar().colskip(1).rowskip(1)],
        vec![bar(), bar().rowskip(1).above().colspan(2), bar().rowskip(2)],
        vec![bar().above().colspan(2), bar().rowskip(1), bar().rowskip(2)],
    ] {
        let l = scaffold_layout::layout(&scaffold_layout::Config { panes: &[PaneDecl::card(), PaneDecl::card()], bars: &bars, ..scaffold_layout::Config::BASE }, 1000, 600);
        for (i, a) in l.bars.iter().enumerate() {
            assert!(l.bars[i + 1..].iter().all(|b| !meet(a.rect, b.rect)), "{:?}", l.bars);
            assert!(l.panes.iter().all(|p| !meet(a.rect, p.content)), "{:?} {:?}", l.bars, l.panes);
        }
    }
}

/// Only what the frame placed under its buttons keeps clear of them, and every
/// scaffold in it follows what the frame did.
#[test]
fn scaffolds_follow_the_frame_they_are_in() {
    let decl = || Scaffold::new().pane(PaneDecl::new()).appbar(BarDecl::new());
    // two of them under a separate bar
    let mut two = ui(Box::new(Plain::default()), Box::new(Plain::default()), (900, 600), WindowFrame::new("Window"));
    let root = two.root();
    let row = two.add(root, Flex::row());
    two.set_grow(row, 1);
    let both = [decl(), decl()].map(|s| two.add(row, s));
    both.iter().for_each(|id| two.set_grow(*id, 1));
    two.layout();
    for id in both {
        let r = two.rect(id);
        assert_eq!(two.get::<Scaffold>(id).unwrap().layout_in(&two.env, r[2] - r[0], r[3] - r[1]).caption, (0, 0));
    }
    // one in a pane of another
    let mut nested = ui(Box::new(Plain::default()), Box::new(Plain::default()), (900, 600), WindowFrame::new("Window"));
    let root = nested.root();
    let outer = nested.add(root, decl());
    let inner = Scaffold::set_pane(&mut nested, outer, 0, decl());
    nested.layout();
    let room = |id: NodeId| {
        let r = nested.rect(id);
        nested.get::<Scaffold>(id).unwrap().layout_in(&nested.env, r[2] - r[0], r[3] - r[1]).caption
    };
    assert_ne!(room(outer), (0, 0));
    assert_eq!(room(inner), (0, 0));
    // what the scaffold asked for does not go against the frame
    for asked in [TitleBar::Separate, TitleBar::Reserved, TitleBar::Unified] {
        let mut one = ui(Box::new(Plain::default()), Box::new(Plain::default()), (900, 400), WindowFrame::new("Window"));
        let root = one.root();
        let screen = one.add(root, decl().title_bar(asked));
        let content = Scaffold::set_bar(&mut one, screen, 0, BarPart::Center, Button::new("Bar"));
        one.layout();
        let (r, at) = (one.rect(root), one.rect(content));
        let frame = one.get::<WindowFrame>(root).unwrap().clone();
        assert!(frame.access_items(&mut one.env, r).iter().all(|b| !meet(b.rect, at)), "{asked:?}");
    }
}

/// The toggle stays in the first row, the one of the bar over the cards.
#[test]
fn the_rail_toggle_is_in_line_with_a_bar_over_the_cards() {
    use scaffold_layout::{Config, layout};
    let bars = [BarDecl::new().above(), BarDecl::new()];
    let l = layout(&Config { titlebar: TitleBar::Outside, rail: RailMode::Normal, panes: &[PaneDecl::card(), PaneDecl::card()], bars: &bars, ..Config::BASE }, 1000, 600);
    let (bar, toggle) = (l.bars[0].rect, l.toggle_rect);
    assert_eq!(bar[1] + bar[3], toggle[1] + toggle[3]);
}

/// The contents of a window are a rectangle; its contour goes over them in the
/// round corners.
#[test]
fn the_contour_of_the_window_goes_round_its_corners() {
    for bar in [TitleBar::Unified, TitleBar::Separate] {
        for scale in [100, 150] {
            let theme = || Box::new(uui_theme_material::Material::new(uui_theme_material::Seed::ALL[0], false));
            let mut ui = ui(theme(), theme(), (600, 400), WindowFrame::new("Window").title_bar(bar));
            ui.set_scale(Scale::ratio(scale, 100));
            let root = ui.root();
            ui.add(root, Scaffold::new().pane(PaneDecl::new()).appbar(BarDecl::new()));
            ui.layout();
            let shot = shot_ui(&mut ui, (600, 400));
            let line = shot.at(0, 200);
            let far = |a: u32, b: u32| (0..3).map(|k| ((a >> (8 * k)) & 255).abs_diff((b >> (8 * k)) & 255)).max().unwrap();
            // where the arc crosses the diagonal, at 0.29 of the radius
            for (x, y) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let at = |k: i32| shot.at(if x > 0 { k } else { 599 - k }, if y > 0 { k } else { 399 - k });
                // smoothed, so at least a part of the way from the content to the line
                assert!((2..8).any(|k| 3 * far(at(k), at(9)) >= far(line, at(9))), "{bar:?} {scale}: corner {x} {y}: {:06X?}, line {line:06X}", (0..8).map(at).collect::<Vec<_>>());
            }
        }
    }
}

/// A10: the colour of a bar in a card has the corners of the card.
#[test]
fn the_colour_of_a_card_has_its_corners() {
    let theme = || Box::new(uui_theme_material::Material::new(uui_theme_material::Seed::ALL[0], false));
    let mut at = [None, Some(0x112233)].map(|color| {
        let bar = color.map_or(BarDecl::new(), |c| BarDecl::new().color(c));
        let mut ui = ui(theme(), theme(), (900, 400), Scaffold::new().title_bar(TitleBar::Outside).pane(PaneDecl::card()).appbar(bar));
        let r = ui.get::<Scaffold>(ui.root()).unwrap().layout_in(&ui.env, 900, 400).panes[0].rect;
        let shot = shot_ui(&mut ui, (900, 400));
        (shot.at(r[0], r[1]), shot.at(450, 300))
    }).into_iter();
    let (plain, colour) = (at.next().unwrap(), at.next().unwrap());
    assert_eq!(plain.0, colour.0);
    assert_eq!(colour.1, 0x112233);
}

/// Tabs and segments tell where they are in the row and which one comes after
/// the chosen one.
#[test]
fn tabs_know_their_place_and_the_chosen_neighbour() {
    let look = uui_testkit::Recorder::default();
    let mut ui = ui(Box::new(look.clone()), Box::new(Plain::default()), (400, 100), Flex::column());
    ui.add(ui.root(), Tabs::new(&["One", "Two", "Three", "Four"]));
    let _ = shot_ui(&mut ui, (400, 100));
    let tabs: Vec<_> = look.log.borrow().iter().filter_map(|(p, _, s)| match p {
        Part::Common(Common::Tab(place)) => Some((*place, s.has(State::SELECTED), s.has(State::AFTER_SELECTED))),
        _ => None,
    }).collect();
    assert_eq!(tabs, [(Place::First, true, false), (Place::Middle, false, true), (Place::Middle, false, false), (Place::Last, false, false)]);
}

/// The items of a navigation bar have an icon size and a text of their own; a
/// rail keeps the usual icon.
#[test]
fn a_navigation_bar_has_its_icon_and_its_text() {
    let ink = |tokens: &[(&str, i32)], bar: bool| {
        let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (300, 200), Flex::column());
        for (name, v) in tokens {
            assert!(ui.set_token(name, Some(Value::Px(*v))), "{name}");
        }
        let items = vec![NavItem::new(Icon::Star, "Home"), NavItem::new(Icon::Star, "Mail")];
        if bar { ui.add(ui.root(), NavigationBar::new("Places", items)) } else { ui.add(ui.root(), SideBar::new("Places", items).rail()) };
        shot_ui(&mut ui, (300, 200)).pixels
    };
    for bar in [true, false] {
        let rest = ink(&[], bar);
        assert_eq!(ink(&[("uui.size.navigation-icon", 30)], bar) != rest, bar);
        assert!(ink(&[("uui.text.navigation.size", 14)], bar) != rest, "{bar}");
        // it is the small text until the app or the theme says otherwise
        assert!(ink(&[("uui.text.small.size", 14)], bar) != rest);
    }
}

/// What a tab shows, and what is in the pane of a card, is told that it stands
/// on a card.
#[test]
fn a_panel_and_a_pane_tell_of_their_card() {
    let look = uui_testkit::Recorder::default();
    let nested = |ui: &mut Ui| {
        look.log.borrow_mut().clear();
        let _ = shot_ui(ui, (700, 300));
        look.painted(|c| matches!(c, Common::Button(_))).iter().map(|(_, s)| s.has(State::NESTED)).collect::<Vec<_>>()
    };
    let button = || Button::new("Go");
    let mut ui1 = ui(Box::new(look.clone()), Box::new(Plain::default()), (700, 300), Flex::column());
    let tabs = ui1.add(ui1.root(), Tabs::new(&["One"]));
    let panel = Tabs::add_panel(&mut ui1, tabs, Flex::column());
    ui1.add(panel, button());
    assert_eq!(nested(&mut ui1), [true]);
    for (pane, on) in [(PaneDecl::card(), true), (PaneDecl::new(), false)] {
        let mut ui = ui(Box::new(look.clone()), Box::new(Plain::default()), (700, 300), Flex::column());
        let screen = ui.add(ui.root(), Scaffold::new().pane(pane));
        let content = Scaffold::set_pane(&mut ui, screen, 0, Flex::column());
        ui.add(content, button());
        assert_eq!(nested(&mut ui), [on]);
    }
}
