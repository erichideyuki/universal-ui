// SPDX-License-Identifier: MPL-2.0

//! A ribbon of a word processor, as that of the mockup, for the tests.

#![allow(dead_code)]

use uui_controls::{Drawing, Icon, Letter};
use uui_core::*;
use uui_overlays::MenuEntry;
use uui_ribbon::*;
use uui_testkit::ui;
use uui_theme_era::{Classic, Glass, SevenLike, XpLike};

pub const PASTE: u32 = 1;
pub const CUT: u32 = 2;
pub const COPY: u32 = 3;
pub const BRUSH: u32 = 4;
pub const FONT: u32 = 5;
pub const SIZE: u32 = 6;
pub const BOLD: u32 = 7;
pub const ITALIC: u32 = 8;
pub const UNDER: u32 = 9;
pub const INK: u32 = 10;
pub const BULLETS: u32 = 11;
pub const LEFT: u32 = 12;
pub const CENTRE: u32 = 13;
pub const RIGHT: u32 = 14;
pub const SPACING: u32 = 15;
pub const STYLE: u32 = 16;
pub const FIND: u32 = 17;
pub const REPLACE: u32 = 18;
pub const SELECT: u32 = 19;
pub const TABLE: u32 = 20;
pub const PICTURE: u32 = 21;
pub const RULER: u32 = 22;
pub const FONT_SETTINGS: u32 = 30;
pub const NEW: u32 = 31;
pub const NEWSTYLE: u32 = 32;

static B: Drawing = Drawing { letter: Some(Letter { text: "B", weight: 700, italic: false, size: 15, at: [0, 0] }), ..Drawing::EMPTY };
static I: Drawing = Drawing { letter: Some(Letter { text: "I", weight: 400, italic: true, size: 15, at: [0, 0] }), ..Drawing::EMPTY };
static U: Drawing = Drawing { letter: Some(Letter { text: "U", weight: 400, italic: false, size: 14, at: [0, -2] }), lines: &[&[[-9, 12], [9, 12]]], ..Drawing::EMPTY };

pub fn styles() -> Choice {
    Choice::new(&["Normal", "No spacing", "Title", "Subtitle", "Heading 1", "Heading 2", "Quote", "Strong", "Emphasis", "Code", "Caption", "Reference"])
        .chosen(0)
        .width(104)
        .action(MenuEntry::new(NEWSTYLE, "New style from the text…"))
}

pub fn fonts() -> Choice {
    Choice::new(&["Arial", "Cambria", "Consolas", "Georgia", "Segoe UI", "Verdana"]).chosen(3).width(124).title(0, "All fonts")
}

pub fn home() -> Vec<RibbonGroup> {
    let t = Tool::new;
    let al = |c, l, i: Icon| Tool::new(c, l, i, ToolKind::Radio(1));
    vec![
        RibbonGroup::columns(
            "clipboard",
            "Clipboard",
            Icon::Paste,
            vec![
                t(PASTE, "Paste", Icon::Paste, ToolKind::Split(Opens::Menu(vec![MenuEntry::new(100, "Keep the format"), MenuEntry::new(101, "Text only")]))).large().shortcut("Ctrl+V"),
                t(CUT, "Cut", Icon::Cut, ToolKind::Button).medium().shortcut("Ctrl+X"),
                t(COPY, "Copy", Icon::Copy, ToolKind::Button).medium(),
                t(BRUSH, "Copy format", Icon::Brush, ToolKind::Button).medium(),
            ],
        ),
        RibbonGroup::rows(
            "font",
            "Font",
            Icon::Font,
            vec![
                vec![t(FONT, "Font", Icon::Font, ToolKind::Box(fonts())), t(SIZE, "Size", Icon::Scale, ToolKind::Box(Choice::new(&["10", "12", "14", "18"]).chosen(2).width(52)))],
                vec![
                    Tool::new(BOLD, "Bold", &B, ToolKind::Toggle).shortcut("Ctrl+B"),
                    Tool::new(ITALIC, "Italic", &I, ToolKind::Toggle),
                    Tool::new(UNDER, "Underline", &U, ToolKind::Toggle),
                    Tool::separator(),
                    t(INK, "Text colour", Icon::Palette, ToolKind::Split(Opens::List(Choice::colors(&[("Black", 0x1B1B1B), ("Red", 0xC0392B), ("Blue", 0x1F5FAF)]).chosen(1)))),
                ],
            ],
        )
        .settings(FONT_SETTINGS),
        RibbonGroup::rows(
            "paragraph",
            "Paragraph",
            Icon::Rows,
            vec![
                vec![t(BULLETS, "Bullets", Icon::Menu, ToolKind::Toggle)],
                vec![
                    al(LEFT, "Left", Icon::Article).on(true),
                    al(CENTRE, "Centre", Icon::Menu),
                    al(RIGHT, "Right", Icon::Reply),
                    Tool::separator(),
                    t(SPACING, "Line spacing", Icon::UpDown, ToolKind::Drop(Opens::List(Choice::new(&["1.0", "1.15", "1.5", "2.0"])))),
                ],
            ],
        ),
        RibbonGroup::columns("styles", "Styles", Icon::Theme, vec![t(STYLE, "Style", Icon::Theme, ToolKind::Gallery(styles()))]).settings(33),
        RibbonGroup::columns(
            "editing",
            "Editing",
            Icon::Search,
            vec![
                t(FIND, "Find", Icon::Search, ToolKind::Button).medium(),
                t(REPLACE, "Replace", Icon::UpDown, ToolKind::Button).medium(),
                t(SELECT, "Select", Icon::Grid, ToolKind::Drop(Opens::Menu(vec![MenuEntry::new(110, "All")]))).medium(),
            ],
        ),
    ]
}

pub fn tabs() -> Vec<RibbonTab> {
    let t = Tool::new;
    vec![
        RibbonTab::screen("File", Cover::Window).id("file").with_menu(vec![MenuEntry::new(NEW, "New…"), MenuEntry::new(34, "Save")]),
        RibbonTab::groups("Home", home()).id("home"),
        RibbonTab::groups(
            "Insert",
            vec![
                RibbonGroup::columns("tables", "Tables", Icon::Grid, vec![t(TABLE, "Table", Icon::Grid, ToolKind::Drop(Opens::Own(std::rc::Rc::new(|| Box::new(uui_controls::Button::new("Done")) as Box<dyn Widget>)))).large()]),
                RibbonGroup::columns("pictures", "Pictures", Icon::Video, vec![t(PICTURE, "Picture", Icon::Video, ToolKind::Button).large()]),
            ],
        )
        .id("insert"),
        RibbonTab::groups("View", vec![RibbonGroup::columns("show", "Show", Icon::Gear, vec![t(RULER, "Ruler", Icon::Rows, ToolKind::Check)])]).id("view"),
    ]
}

pub fn arrangement() -> Arrangement {
    Arrangement::new().top(&["clipboard", "font", "styles"]).top(&["paragraph", "editing"])
}

pub const THEMES: [&str; 9] = ["w311", "w9x", "xp", "7", "w10", "winui", "macos", "ios", "material"];

pub fn theme(name: &str) -> Box<dyn Style> {
    match name {
        "w311" => Box::new(Classic::w311()),
        "w9x" => Box::new(Classic::w9x()),
        "xp" => Box::new(XpLike::modern()),
        "7" => Box::new(SevenLike::new(Glass::Translucent)),
        "w10" => Box::new(Classic::w10()),
        "winui" => Box::new(uui_theme_winui::WinUi::new(false, uui_theme_winui::ACCENT)),
        "macos" => Box::new(uui_theme_macos::Macos::new(false, uui_theme_macos::Macos::ACCENT)),
        "ios" => Box::new(uui_theme_ios::Ios::new(false, uui_theme_ios::ACCENTS[0].1.light.rgb())),
        "material-dense" => Box::new(uui_theme_material::Material::dense(uui_theme_material::Seed::ALL[0], false)),
        _ => Box::new(uui_theme_material::Material::new(uui_theme_material::Seed::ALL[0], false)),
    }
}

/// A window of this size with the ribbon, and a component of the app in it.
pub struct Window {
    pub ui: Ui,
    pub nodes: RibbonNodes,
    pub document: NodeId,
    pub size: (i32, i32),
}

impl Window {
    pub fn with(style: &str, size: (i32, i32), ribbon: Ribbon) -> Window {
        let mut ui = ui(theme(style), theme(style), size, Flex::column());
        let root = ui.root();
        let nodes = ribbon.build(&mut ui, root);
        ui.set_grow(nodes.ribbon, 1);
        let document = ui.add(nodes.content, uui_controls::Button::new("Document"));
        ui.layout();
        Window { ui, nodes, document, size }
    }

    pub fn new(style: &str, size: (i32, i32)) -> Window {
        Window::with(style, size, Ribbon::new("Letter", tabs()).arrangement(arrangement()).tab_at_first(1))
    }

    pub fn bars(style: &str, size: (i32, i32)) -> Window {
        Window::with(style, size, Ribbon::new("Letter", tabs()).arrangement(arrangement()).tab_at_first(1).form_at_first(Form::Toolbars))
    }

    pub fn ribbon(&self) -> &Ribbon {
        self.ui.get::<Ribbon>(self.nodes.ribbon).unwrap()
    }

    pub fn picture(&mut self, name: &str) {
        let Some(dir) = std::env::var_os("UUI_SHOTS") else { return };
        self.ui.layout();
        let shot = uui_testkit::shot_ui(&mut self.ui, self.size);
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.png")), uui_testkit::png(&shot)).unwrap();
    }
}

impl Window {
    /// Every node of assistive technology with this name.
    pub fn all(&mut self, name: &str) -> Vec<AccessNode> {
        self.ui.access().into_iter().filter(|n| n.access.name == name).collect()
    }

    /// The first with this name that takes a press: a button, a tab, an item.
    #[track_caller]
    pub fn find(&mut self, name: &str) -> AccessNode {
        let takes: Vec<AccessNode> = self.all(name).into_iter().filter(|n| !matches!(n.access.role, Role::Group | Role::ToolBar | Role::TabPanel | Role::Status)).collect();
        // of what is on top, the first
        let top = takes.last().map(|n| n.id);
        let found = takes.into_iter().find(|n| Some(n.id) == top);
        found.unwrap_or_else(|| panic!("nothing is called {name:?}; there are {:?}", self.names()))
    }

    pub fn has(&mut self, name: &str) -> bool {
        self.all(name).iter().any(|n| !matches!(n.access.role, Role::Group | Role::ToolBar | Role::TabPanel | Role::Status))
    }

    pub fn names(&mut self) -> Vec<String> {
        self.ui.access().into_iter().map(|n| n.access.name).filter(|n| !n.is_empty()).collect()
    }

    pub fn centre(r: Rect) -> (i32, i32) {
        ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
    }

    pub fn click_at(&mut self, x: i32, y: i32) {
        self.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        self.ui.pointer_up(x, y);
        self.ui.layout();
    }

    #[track_caller]
    pub fn click(&mut self, name: &str) {
        let (x, y) = Window::centre(self.find(name).rect);
        self.click_at(x, y);
    }

    pub fn double_click(&mut self, name: &str) {
        let (x, y) = Window::centre(self.find(name).rect);
        self.click_at(x, y);
        self.ui.pointer_down(x, y, 2, Button::Main, Mods::default());
        self.ui.pointer_up(x, y);
        self.ui.layout();
    }

    pub fn key(&mut self, key: Key) -> bool {
        let used = self.ui.key(key, Mods::default());
        self.ui.layout();
        used
    }

    pub fn ctrl_f1(&mut self) -> bool {
        let used = self.ui.key(Key::Function(1), Mods { ctrl: true, ..Mods::default() });
        self.ui.layout();
        used
    }

    /// Activates, as assistive technology does.
    #[track_caller]
    pub fn activate(&mut self, name: &str) {
        let n = self.find(name);
        assert!(self.ui.access_do(n.id, n.item, AccessAction::Activate), "{name} is not activated");
        self.ui.layout();
    }

    /// Puts the keyboard on a part.
    #[track_caller]
    pub fn focus(&mut self, name: &str) {
        let n = self.find(name);
        // the keys show the focus
        self.ui.key(Key::Home, Mods { alt: true, ..Mods::default() });
        self.ui.focus_on(Some(n.id));
        if let Some(i) = n.item {
            self.ui.access_do(n.id, Some(i), AccessAction::Focus);
        }
        self.ui.layout();
    }

    /// The commands told since the last time, without those of the ribbon itself.
    pub fn commands(&mut self) -> Vec<u32> {
        let mut out = Vec::new();
        while let Some(e) = self.ui.poll() {
            if let Action::Command(c) = e.action
                && c < Ribbon::CHANGED
            {
                assert!(self.nodes.is_from(e.source) || e.source == self.document, "{e:?}");
                out.push(c);
            }
        }
        out
    }

    pub fn drag(&mut self, from: (i32, i32), to: (i32, i32), mods: Mods) {
        self.ui.pointer_down(from.0, from.1, 1, Button::Main, mods);
        self.ui.pointer_move((from.0 + to.0) / 2, (from.1 + to.1) / 2);
        self.ui.layout();
        self.ui.pointer_move(to.0, to.1);
        self.ui.layout();
    }

    pub fn release(&mut self, at: (i32, i32)) {
        self.ui.pointer_up(at.0, at.1);
        self.ui.layout();
    }

    pub fn text(&mut self) -> String {
        self.ribbon().arrangement_now().to_text()
    }
}

/// The picture as a host keeps it: only what the tree says changed is painted again.
pub struct Kept(uui_testkit::Shot);

impl Window {
    pub fn keep(&mut self) -> Kept {
        Kept(uui_testkit::shot_ui(&mut self.ui, self.size))
    }

    /// Paints what changed over the kept picture, which is then that of a paint of all of it.
    #[track_caller]
    pub fn same(&mut self, kept: &mut Kept, what: &str) {
        self.ui.layout();
        for r in self.ui.take_damage() {
            let shot = &mut kept.0;
            let mut t = uui_render_soft::Pixels::new(&mut shot.pixels, shot.width, shot.height);
            t.set_clip(r);
            // as a host clears what it paints again
            t.fill(r, 0x00FF_00FF);
            self.ui.paint(&mut t);
        }
        self.ui.relayout();
        let whole = uui_testkit::shot_ui(&mut self.ui, self.size);
        let wrong: Vec<usize> = (0..whole.pixels.len()).filter(|i| whole.pixels[*i] != kept.0.pixels[*i]).collect();
        let at = |i: &usize| (*i as i32 % whole.width, *i as i32 / whole.width);
        assert!(wrong.is_empty(), "{what}: {} pixels, from {:?} to {:?}", wrong.len(), wrong.first().map(at), wrong.last().map(at));
        self.ui.take_damage();
    }

    /// The node of the toolbar with this name.
    #[track_caller]
    pub fn bar(&mut self, name: &str) -> AccessNode {
        self.ui.access().into_iter().find(|n| n.access.role == Role::ToolBar && n.item.is_none() && n.access.name == name).unwrap_or_else(|| panic!("no toolbar {name:?}: {:?}", self.names()))
    }

    /// The place of a node among the children of the ribbon: the later ones are painted over, and pressed before.
    pub fn depth(&mut self, id: NodeId) -> usize {
        self.ui.children(self.nodes.ribbon).iter().position(|c| *c == id).unwrap()
    }

    /// Activates the last thing with this name, which is that of what is open.
    #[track_caller]
    pub fn choose(&mut self, name: &str) {
        let n = self.all(name).into_iter().rfind(|n| n.access.role != Role::Group).unwrap_or_else(|| panic!("{name}: {:?}", self.names()));
        assert!(self.ui.access_do(n.id, n.item, AccessAction::Activate), "{name} is not activated");
        self.ui.layout();
    }

    #[track_caller]
    pub fn expand(&mut self, name: &str) {
        let n = self.all(name).into_iter().rfind(|n| n.access.popup.is_some()).unwrap_or_else(|| panic!("{name}: {:?}", self.names()));
        assert!(self.ui.access_do(n.id, n.item, AccessAction::Expand), "{name} does not expand");
        self.ui.layout();
    }
}
