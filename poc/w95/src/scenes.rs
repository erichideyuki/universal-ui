// SPDX-License-Identifier: MPL-2.0

//! What is measured: small screens, and what a user does in each. The user is
//! a script with a step every 50 ms.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use uui_controls::{Button, CheckBox, Icon, Label, LoadingIndicator, Progress, Switch};
use uui_core::{Align, Button as Pointer, Env, Flex, Key, Mods, NodeId, Rect, Scroll, Style, Ui, Value};
use uui_inputs::{Select, TextField};
use uui_lists::{List, Tree, TreeNode};
use uui_navigation::{NavItem, PaneDecl, RailMode, Scaffold, SideBar, Tabs};
use uui_overlays::{ButtonRole, Dialog, MenuButton, MenuEntry};
use uui_surfaces::Expander;
use uui_text_gdi::Gdi;
use uui_theme_era::{Classic, Glass, SevenLike, XpLike};
use uui_theme_material::{Material, Seed};
use uui_theme_winui::WinUi;

/// Names of the scenes, in the order they run.
pub const ALL: [&str; 11] = ["still", "bar1", "bar4", "ring1", "ring4", "hover", "toggle", "type", "open", "expand", "scroll"];

/// One movement each, again and again, each with the time to come to its end:
/// `scenes:moves`.
pub const MOVES: [&str; 10] = ["go-menu", "go-list", "go-dialog", "go-expand", "go-side", "go-tree", "go-tabs", "go-switch", "go-hover", "go-scroll"];

/// Only when they are asked for by name: a part of `open`; what only Material 3
/// Expressive draws; somebody who uses everything; and a menu, another, and
/// one after 30 s.
pub const MORE: [&str; 6] = ["dialog", "loading", "load4", "wave", "mixed", "later"];

/// Steps between two movements: 1.5 s.
const GAP: usize = 30;
/// Steps of `later` without anything: 30 s.
const IDLE: usize = 600;

/// Rows of what scrolls.
const ROWS: usize = 1000;

fn style(name: &str) -> Box<dyn Style> {
    match name {
        "material" => Box::new(Material::new(Seed::ALL[0], false)),
        "material-low" => Box::new(Material::new(Seed::ALL[0], false).low_resolution_corners(true)),
        "dense" => Box::new(Material::dense(Seed::ALL[0], false)),
        "expressive" => Box::new(Material::new(Seed::ALL[0], false).expressive(true)),
        "winui" => Box::new(WinUi::new(false, uui_theme_winui::ACCENT)),
        "w10" => Box::new(Classic::w10()),
        "xp" => Box::new(XpLike::era()),
        "7" => Box::new(SevenLike::new(Glass::Plain)),
        _ => Box::new(Classic::w9x()),
    }
}

/// A screen and where the script presses.
pub struct Scene {
    pub ui: Ui,
    name: &'static str,
    at: Vec<NodeId>,
}

fn centre(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn entries() -> Vec<MenuEntry> {
    vec![
        MenuEntry::new(1, "New").shortcut("Ctrl+N"),
        MenuEntry::new(2, "Open").shortcut("Ctrl+O"),
        MenuEntry::new(3, "Save").shortcut("Ctrl+S"),
        MenuEntry::separator(),
        MenuEntry::new(4, "Word wrap").checked(true),
        MenuEntry::new(5, "Close"),
    ]
}

fn cities() -> Select {
    Select::new("City", ["Curitiba", "Fortaleza", "Manaus", "Porto Alegre", "Recife", "Salvador"]).selected(1).width(200)
}

fn numbered() -> List {
    let rows: Vec<String> = (1..=ROWS).map(|n| format!("Row {n} of the list")).collect();
    List::new(rows.iter().map(String::as_str)).named("List")
}

fn ask(ui: &mut Ui) {
    Dialog::new("Save the changes?", "The document was changed since it was last saved.")
        .button(1, "Save", ButtonRole::Affirmative)
        .button(2, "Discard", ButtonRole::Destructive)
        .button(3, "Cancel", ButtonRole::Cancel)
        .show(ui);
}

fn press(ui: &mut Ui, (x, y): (i32, i32)) {
    ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
}

fn click_at(ui: &mut Ui, p: (i32, i32)) {
    ui.pointer_move(p.0, p.1);
    press(ui, p);
    ui.pointer_up(p.0, p.1);
}

fn click(ui: &mut Ui, id: NodeId) {
    let p = centre(ui.rect(id));
    click_at(ui, p);
}

fn words(ui: &mut Ui, at: NodeId, lines: usize) {
    for i in 0..lines {
        ui.add(at, Label::new(&format!("Line {i} of what is inside.")));
    }
}

impl Scene {
    pub fn new(name: &'static str, theme: &str, size: (i32, i32), motion: bool, tokens: &[(&'static str, &'static str)]) -> Scene {
        let env = Env::new(style(theme), style(theme), Box::<Gdi>::default());
        let mut ui = Ui::new(env, Flex::column().pad(16).gap(16).align(Align::Start));
        ui.set_system_motion(motion);
        for (name, value) in tokens {
            assert!(ui.set_token(name, Value::parse(value)), "no token {name}");
        }
        let root = ui.root();
        let mut at = Vec::new();
        match name {
            "bar1" | "bar4" => {
                for i in 0..if name == "bar1" { 1 } else { 4 } {
                    ui.add(root, Label::new(&format!("Copying {i}")));
                    at.push(ui.add(root, Progress::bar("Copying").busy().length(280)));
                }
            }
            "ring1" | "ring4" => {
                for i in 0..if name == "ring1" { 1 } else { 4 } {
                    ui.add(root, Label::new(&format!("Copying {i}")));
                    at.push(ui.add(root, Progress::ring("Copying").busy()));
                }
            }
            "still" | "hover" | "toggle" | "type" => {
                // the same dialog as `uui-bench`, with 50 controls
                let scroll = ui.add(root, Scroll::new());
                ui.set_grow(scroll, 1);
                let page = ui.add(scroll, Flex::column().pad(12).gap(8));
                let mut field = None;
                for i in 0..10 {
                    let row = ui.add(page, Flex::row().gap(12));
                    ui.add(row, Label::new(&format!("Setting {i}")));
                    let f = ui.add(row, TextField::new("Name").text(&format!("Value {i}")).width(180));
                    field.get_or_insert(f);
                    at.push(ui.add(row, CheckBox::new("Enabled").checked(i % 2 == 0)));
                    at.push(ui.add(row, Switch::new("Always")));
                    at.push(ui.add(row, Button::new("Change")));
                }
                at.extend(field);
            }
            "open" | "dialog" | "later" | "go-menu" | "go-list" | "go-dialog" => {
                let row = ui.add(root, Flex::row().gap(12));
                at.push(ui.add(row, MenuButton::new("File", entries())));
                at.push(ui.add(row, cities()));
                words(&mut ui, root, 8);
            }
            "expand" | "go-expand" => {
                for i in 0..3 {
                    let e = ui.add(root, Expander::new(["General", "Network", "Privacy"][i]).open(i == 1));
                    words(&mut ui, e, 5);
                    at.push(e);
                }
            }
            "wave" => {
                at.push(ui.add(root, Progress::bar("Copying").busy().length(280)));
            }
            "loading" | "load4" => {
                for _ in 0..if name == "loading" { 1 } else { 4 } {
                    at.push(ui.add(root, LoadingIndicator::new("Reading")));
                }
            }
            "go-side" => {
                let screen = ui.add(root, Scaffold::new().rail(RailMode::Expanded).pane(PaneDecl::view()));
                ui.set_grow(screen, 1);
                Scaffold::set_rail(&mut ui, screen, SideBar::new("Folders", vec![
                    NavItem::new(Icon::Folder, "All notes").count("24"),
                    NavItem::new(Icon::Folder, "Work").count("5"),
                    NavItem::new(Icon::Trash, "Deleted").count("2"),
                ]).expanded().selected(1));
                let page = Scaffold::set_pane(&mut ui, screen, 0, Flex::column().gap(8));
                words(&mut ui, page, 10);
                at.push(screen);
            }
            "go-tree" => {
                let mut documents = TreeNode::new(1, "Documents").icon(Icon::Folder).expanded(true);
                for i in 0..5 {
                    documents = documents.child(TreeNode::new(10 + i, &format!("Folder {i}")).icon(Icon::Folder));
                }
                let nodes = vec![documents, TreeNode::new(2, "Pictures").icon(Icon::Folder), TreeNode::new(3, "Music").icon(Icon::Folder)];
                at.push(ui.add(root, Tree::new(nodes).named("Folders").selected(1).visible_rows(10)));
            }
            "go-tabs" => {
                let tabs = ui.add(root, Tabs::new(&["General", "Network", "Privacy"]).named("Settings"));
                for _ in 0..3 {
                    let page = Tabs::add_panel(&mut ui, tabs, Flex::column().pad(16).gap(8));
                    words(&mut ui, page, 5);
                }
                at.push(tabs);
            }
            "go-switch" | "go-hover" => {
                at.push(ui.add(root, Switch::new("Always")));
                at.push(ui.add(root, Button::new("Change")));
            }
            "mixed" => {
                let row = ui.add(root, Flex::row().gap(12));
                at.push(ui.add(row, MenuButton::new("File", entries())));
                at.push(ui.add(row, cities()));
                at.push(ui.add(row, Button::new("Change")));
                at.push(ui.add(row, CheckBox::new("Enabled")));
                at.push(ui.add(row, Switch::new("Always")));
                let e = ui.add(root, Expander::new("Details"));
                words(&mut ui, e, 3);
                at.push(e);
                at.push(ui.add(root, numbered().visible_rows(8)));
            }
            _ => {
                at.push(ui.add(root, numbered().visible_rows(14)));
            }
        }
        ui.resize(size.0, size.1);
        Scene { ui, name, at }
    }

    /// Each input is a movement to follow to its end.
    pub fn is_of_moves(&self) -> bool {
        self.name.starts_with("go-") || matches!(self.name, "mixed" | "later")
    }

    /// Steps of the script, where it has a length of its own.
    pub fn steps(&self) -> Option<usize> {
        match self.name {
            "later" => Some(6 * GAP + IDLE),
            "mixed" => Some(600),
            name => name.starts_with("go-").then_some(8 * GAP),
        }
    }

    /// Every other step, one of the two ends of a movement.
    fn turn(&mut self, n: usize) -> Option<&'static str> {
        if !n.is_multiple_of(GAP) {
            return None;
        }
        let (ui, at) = (&mut self.ui, self.at[0]);
        let there = (n / GAP).is_multiple_of(2);
        let key = |ui: &mut Ui, key| _ = ui.key(key, Mods::default());
        Some(match (self.name, there) {
            ("go-menu", true) => {
                click(ui, at);
                "open menu"
            }
            ("go-list", true) => {
                click(ui, self.at[1]);
                "open list"
            }
            ("go-dialog", true) => {
                ask(ui);
                "open dialog"
            }
            ("go-menu" | "go-list" | "go-dialog", false) => {
                key(ui, Key::Escape);
                "close"
            }
            ("go-expand", _) => {
                let r = ui.rect(at);
                click_at(ui, (r[0] + 40, r[1] + 12));
                if there { "open expander" } else { "close expander" }
            }
            ("go-side", _) => {
                Scaffold::toggle_rail(ui, at);
                if there { "close side bar" } else { "open side bar" }
            }
            ("go-tree", _) => {
                ui.focus_on(Some(at));
                key(ui, if there { Key::Left } else { Key::Right });
                if there { "close branch" } else { "open branch" }
            }
            ("go-tabs", _) => {
                ui.focus_on(Some(at));
                key(ui, if there { Key::Right } else { Key::Left });
                "tab"
            }
            ("go-switch", _) => {
                click(ui, at);
                if there { "switch on" } else { "switch off" }
            }
            ("go-hover", _) => {
                let p = if there { centre(ui.rect(self.at[1])) } else { (700, 500) };
                ui.pointer_move(p.0, p.1);
                if there { "hover" } else { "leave" }
            }
            _ => {
                let (x, y) = centre(ui.rect(at));
                ui.wheel(x, y, if n / GAP % 4 < 2 { 96 } else { -96 });
                "wheel"
            }
        })
    }

    /// Ten seconds of somebody who uses everything.
    fn use_all(&mut self, n: usize) -> Option<&'static str> {
        let at = &self.at;
        let ui = &mut self.ui;
        let escape = |ui: &mut Ui| _ = ui.key(Key::Escape, Mods::default());
        Some(match n % 200 {
            n @ 0..=19 => {
                let p = centre(ui.rect(at[n / 2 % 5]));
                ui.pointer_move(p.0, if n.is_multiple_of(2) { p.1 } else { 4 });
                "hover"
            }
            20 => {
                click(ui, at[0]);
                "open menu"
            }
            n @ 26..=31 => {
                let r = ui.rect(at[0]);
                ui.pointer_move(r[0] + 30, r[3] + 20 + (n as i32 - 26) * 20);
                "hover in menu"
            }
            36 | 80 | 176 => {
                escape(ui);
                "close"
            }
            44 => {
                click(ui, at[4]);
                "switch"
            }
            50 => {
                click(ui, at[3]);
                "check"
            }
            56 => {
                ask(ui);
                "open dialog"
            }
            94 | 112 => {
                let r = ui.rect(at[5]);
                click_at(ui, (r[0] + 40, r[1] + 12));
                "expander"
            }
            n @ 128..=147 => {
                let (x, y) = centre(ui.rect(at[6]));
                ui.wheel(x, y, if n < 138 { 48 } else { -48 });
                "wheel"
            }
            158 => {
                click(ui, at[1]);
                "open list"
            }
            _ => return None,
        })
    }

    /// The step `n` of the script: what it is called in the report. `None` when
    /// nothing is done.
    pub fn step(&mut self, n: usize) -> Option<&'static str> {
        if self.name.starts_with("go-") {
            return self.turn(n);
        }
        if self.name == "mixed" {
            return self.use_all(n);
        }
        if self.name == "later" {
            // two menus, a pause, and another
            let n = if n < 4 * GAP { n } else { n.checked_sub(IDLE)? };
            if !n.is_multiple_of(GAP) || n > 5 * GAP {
                return None;
            }
            let there = (n / GAP).is_multiple_of(2);
            if there { click(&mut self.ui, self.at[0]) } else { _ = self.ui.key(Key::Escape, Mods::default()) }
            return Some(if there { "open menu" } else { "close" });
        }
        let ui = &mut self.ui;
        match self.name {
            "hover" => {
                // in and out of the controls of the first rows
                let r = ui.rect(self.at[(n / 2) % 12]);
                let (x, y) = centre(r);
                ui.pointer_move(if n.is_multiple_of(2) { x } else { 4 }, y);
                Some("hover")
            }
            "toggle" => {
                // a press of 100 ms every 600 ms
                let p = centre(ui.rect(self.at[(n / 12) % 12]));
                match n % 12 {
                    0 => ui.pointer_move(p.0, p.1),
                    1 => press(ui, p),
                    3 => ui.pointer_up(p.0, p.1),
                    _ => return None,
                }
                Some(["hover", "press", "", "release"][n % 12])
            }
            "type" => {
                if n == 0 {
                    ui.focus_on(self.at.last().copied());
                    return Some("focus");
                }
                ui.type_char(char::from(b'a' + (n % 26) as u8));
                Some("type")
            }
            "open" | "dialog" => {
                let (menu, select) = (self.at[0], self.at[1]);
                match if self.name == "dialog" { 32 + n % 16 } else { n % 48 } {
                    0 => {
                        click(ui, menu);
                        Some("open menu")
                    }
                    i @ 6..=11 => {
                        let r = ui.rect(menu);
                        ui.pointer_move(r[0] + 30, r[3] + 20 + (i as i32 - 6) * 20);
                        Some("hover in menu")
                    }
                    14 => {
                        ui.key(Key::Escape, Mods::default());
                        Some("close menu")
                    }
                    16 => {
                        click(ui, select);
                        Some("open select")
                    }
                    22..=25 => {
                        ui.key(Key::Down, Mods::default());
                        Some("key in list")
                    }
                    28 => {
                        ui.key(Key::Escape, Mods::default());
                        Some("close select")
                    }
                    32 => {
                        ask(ui);
                        Some("open dialog")
                    }
                    42 => {
                        ui.key(Key::Escape, Mods::default());
                        Some("close dialog")
                    }
                    _ => None,
                }
            }
            "expand" => {
                if !n.is_multiple_of(12) {
                    return None;
                }
                let r = ui.rect(self.at[n / 12 % 2]);
                let p = (r[0] + 40, r[1] + 12);
                ui.pointer_move(p.0, p.1);
                press(ui, p);
                ui.pointer_up(p.0, p.1);
                Some("expand")
            }
            "scroll" => {
                let (x, y) = centre(ui.rect(self.at[0]));
                ui.wheel(x, y, if n % 80 < 40 { 48 } else { -48 });
                Some("scroll")
            }
            _ => None,
        }
    }
}
