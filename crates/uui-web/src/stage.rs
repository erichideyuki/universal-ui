// SPDX-License-Identifier: MPL-2.0

//! One ribbon of a page: its tree, the surfaces it is seen on, and what it tells the app.

use std::cell::{Cell, RefCell};
use std::fmt::Write;
use std::rc::Rc;

use uui_core::shape::{contains, intersect, is_empty, sides_of};
use uui_core::{AccessNode, Action, ColorRole, Env, Event, Flex, Key, Mods, NodeId, Offset, Rect, Rgb, Scale, Style, TextRole, Ui, Value};
use uui_overlays::MenuPopup;
use uui_platform_web::access::{quote, rect};
use uui_platform_web::themes::{THEMES, with_accent};
use uui_platform_web::{Numbers, access, input};
use uui_render_soft::{Bands, Rgba, paint_clear, straight};
use uui_ribbon::{Arrangement, AskMenu, Form, LineKey, Ribbon, RibbonNodes, SurfaceKey};
use uui_text_web::{LIGHT, WebText};

use crate::page;
use crate::tape::{self, COMMANDS, Change, ENTRIES, MenuPlace, Refused};

/// The token that has what is below a menu show through it. Here that is the document of the page, which nobody can read.
const GLASS: &str = "uui.effect.glass";

/// Where the toolbars are when all are hidden: an empty text would say that nothing is told. [`Arrangement::from_text`] reads it as no
/// place at all.
const NOWHERE: &str = "none";

/// A menu, or a list, is open.
pub const MENUS: u32 = 1;
/// A panel is: a group that became a button, what is behind a », or the ribbon over the document.
pub const PANELS: u32 = 2;

/// How a ribbon looks.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// An index of [`uui_platform_web::themes::THEMES`].
    pub theme: usize,
    pub dark: bool,
    /// From right to left.
    pub rtl: bool,
    pub accent: Option<Rgb>,
    pub scale: Scale,
}

/// The buffers that every ribbon paints in.
pub struct Painter {
    bands: Bands<Rgba>,
    /// What is seen through, and what of it goes to the page.
    image: Vec<u32>,
    pixels: Vec<Rgba>,
}

impl Default for Painter {
    fn default() -> Painter {
        // strips larger than the usual: each one costs a call to the browser
        Painter { bands: Bands::with(512, Painter::PIXELS * 4), image: Vec::new(), pixels: Vec::new() }
    }
}

impl Painter {
    /// Pixels painted at once, at most, unless a row has more.
    const PIXELS: usize = 64 * 1024;
}

/// Which surface it is, for as long as it is there.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Name {
    Strip,
    Bar(String),
    Line,
    /// A layer of the tree, by a number of its own.
    Layer(u32),
    Tip,
}

impl Name {
    /// It is a part of the picture of the window, and not one of its own.
    fn is_window(&self) -> bool {
        matches!(self, Name::Strip | Name::Bar(_) | Name::Line)
    }

    fn write(&self, out: &mut String) {
        match self {
            Name::Strip => out.push_str("\"strip\""),
            Name::Bar(id) => quote(out, &format!("bar:{id}")),
            Name::Line => out.push_str("\"line\""),
            Name::Layer(n) => _ = write!(out, "\"layer:{n}\""),
            Name::Tip => out.push_str("\"tip\""),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Strip,
    Bar,
    Line,
    Menu,
    Panel,
    Tip,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Strip => "strip",
            Kind::Bar => "bar",
            Kind::Line => "line",
            Kind::Menu => "menu",
            Kind::Panel => "panel",
            Kind::Tip => "tip",
        }
    }
}

/// A surface of the last frame.
#[derive(Clone, Debug)]
struct Shown {
    name: Name,
    kind: Kind,
    /// The layer it is of.
    root: Option<NodeId>,
    rect: Rect,
    solid: Rect,
    /// A toolbar without what is around it.
    body: Rect,
    light: bool,
    leaving: bool,
    opacity: u8,
    offset: (i32, i32),
    /// What of it is to be painted, in window coordinates.
    damage: Vec<Rect>,
}

/// A layer that has a surface.
struct LayerName {
    root: NodeId,
    number: u32,
    kind: Kind,
}

/// What the app is told.
#[derive(Clone, Debug, PartialEq, Eq)]
enum News {
    Run(u32),
    Pick(u32),
    /// `beside` an entry of a menu that stays open, or else below what asks for it.
    Open { place: u32, rect: Rect, on: Name, keyboard: bool, beside: bool },
    /// What the app opened beside an entry is to close.
    Shut(u32),
    Tab(String),
    Form(Form),
    Lock(bool),
    Places(String),
}

/// What the app knows of the ribbon.
struct Known {
    tab: String,
    form: Form,
    locked: bool,
    places: String,
}

pub struct Stage {
    ui: Ui,
    nodes: RibbonNodes,
    /// The toolbars, by the id of their group.
    bars: Vec<(String, NodeId)>,
    menus: Vec<MenuPlace>,
    /// The places whose menu the app said to open itself, in the input that is being done.
    refused: Rc<RefCell<Vec<u32>>>,
    look: Look,
    size: (i32, i32),
    /// The tokens the page changed, by name.
    tokens: Vec<(String, Value)>,
    /// The families of the interface of the app, for the themes with no font of their own.
    family: String,
    /// The faces of the theme, and those that are opened for them.
    faces: Rc<RefCell<Option<(String, String)>>>,
    /// The letters are light on something dark.
    light: Rc<Cell<bool>>,
    news: Vec<News>,
    known: Known,
    /// The input that is being done came from the keyboard, or from assistive technology.
    by_key: bool,
    /// The menu and its entry that have something of the app beside them, and the place of that.
    beside: Option<(NodeId, usize, u32)>,
    shown: Vec<Shown>,
    layers: Vec<LayerName>,
    /// The number of the last one that had a surface.
    last_layer: u32,
    /// Every surface is to be painted, whatever changed.
    all: bool,
    damage: Vec<Rect>,
    /// The lines of assistive technology as they were told last.
    lines: Vec<AccessNode>,
}

fn styles(look: &Look, tokens: &[(String, Value)]) -> (Box<dyn Style>, Box<dyn Style>) {
    let one = || {
        let mut style = with_accent(look.theme, look.dark, look.accent);
        tokens.iter().for_each(|(name, value)| _ = style.set_token(name, Some(*value)));
        style.set_token(GLASS, Some(Value::Number(0)));
        style
    };
    (one(), one())
}

impl Stage {
    /// The ribbon `id` as its description says. A menu of its own is asked by that number.
    pub fn new(id: u32, description: &[u8], look: Look, size: (i32, i32)) -> Result<Stage, Refused> {
        let refused = Rc::<RefCell<Vec<u32>>>::default();
        let ask = |place: u32| -> AskMenu {
            let refused = refused.clone();
            Rc::new(move || {
                let entries = page::ask(id, place);
                if entries.is_none() {
                    refused.borrow_mut().push(place);
                }
                entries
            })
        };
        let d = tape::description(description, ask)?;
        let (style, frame) = styles(&look, &[]);
        let faces = Rc::<RefCell<Option<(String, String)>>>::default();
        let light = Rc::new(Cell::new(look.dark));
        let (instead, on_dark) = (faces.clone(), light.clone());
        let text = WebText::with(Rc::new(move |asked| {
            let own = instead.borrow().as_ref().filter(|f| f.0 == asked).map(|f| f.1.clone());
            if on_dark.get() { Some(format!("{},{LIGHT}", own.as_deref().unwrap_or(asked))) } else { own }
        }));
        let mut ui = Ui::new(Env::new(style, frame, Box::new(text)), Flex::column());
        ui.env.words = d.words;
        ui.set_host_direction(look.rtl);
        ui.set_scale(look.scale);
        ui.resize(size.0, size.1);
        // what opens has a surface of its own from the first time
        ui.set_layer_room(Some([0, 0, size.0, size.1]));
        let root = ui.root();
        let nodes = d.ribbon.build(&mut ui, root);
        ui.set_grow(nodes.ribbon, 1);
        if let Some(places) = d.places {
            Ribbon::set_arrangement(&mut ui, nodes.ribbon, places);
        }
        let bar = |node: NodeId| match Ribbon::key_of(&ui, nodes.ribbon, node, None) {
            Some(LineKey::Group(id)) => Some((id, node)),
            _ => None,
        };
        let bars = ui.children(nodes.ribbon).iter().filter_map(|n| bar(*n)).collect();
        let known = Known { tab: String::new(), form: Form::Ribbon, locked: false, places: String::new() };
        let mut stage = Stage {
            ui, nodes, bars, menus: d.menus, refused, look, size, tokens: Vec::new(), family: String::new(), faces, light, news: Vec::new(), known, by_key: false, beside: None, shown: Vec::new(),
            layers: Vec::new(), last_layer: 0, all: true, damage: Vec::new(), lines: Vec::new(),
        };
        stage.known = stage.now();
        // it asked for one that cannot be chosen
        if let Some(tab) = d.tab.filter(|t| *t != stage.known.tab) {
            stage.known.tab = tab;
            stage.tell_changes();
        }
        Ok(stage)
    }

    fn ribbon(&self) -> Option<&Ribbon> {
        self.ui.get(self.nodes.ribbon)
    }

    fn now(&self) -> Known {
        let none = Known { tab: String::new(), form: Form::Ribbon, locked: false, places: String::new() };
        self.ribbon().map_or(none, |r| Known {
            tab: r.tab_id(r.tab()).unwrap_or_default().into(),
            form: r.form(),
            locked: r.is_locked(),
            places: Some(r.arrangement_kept().to_text()).filter(|t| !t.is_empty()).unwrap_or_else(|| NOWHERE.into()),
        })
    }

    // ----- what the app is told -----

    fn tell_changes(&mut self) {
        let now = self.now();
        let before = std::mem::replace(&mut self.known, now);
        let now = &self.known;
        self.news.extend((before.tab != now.tab).then(|| News::Tab(now.tab.clone())));
        self.news.extend((before.form != now.form).then_some(News::Form(now.form)));
        self.news.extend((before.locked != now.locked).then_some(News::Lock(now.locked)));
        self.news.extend((before.places != now.places).then(|| News::Places(now.places.clone())));
    }

    /// Takes what the tree told, after anything that was done to it.
    pub fn pump(&mut self) {
        while let Some(event) = self.ui.poll() {
            match event.action {
                Action::Command(Ribbon::CHANGED) => self.tell_changes(),
                Action::Command(n) if COMMANDS.contains(&n) => self.news.push(News::Run(n)),
                Action::Command(n) if ENTRIES.contains(&n) => self.news.push(News::Pick(n)),
                _ => {}
            }
        }
        while let Some(asked) = Ribbon::take_asked(&self.ui, self.nodes.ribbon) {
            let place = self.place_of(asked.command);
            let on = match asked.on {
                SurfaceKey::Strip => Name::Strip,
                SurfaceKey::Bar(id) => Name::Bar(id),
                SurfaceKey::Line => Name::Line,
                SurfaceKey::Layer(root) => self.layers.iter().find(|l| l.root == root).map_or(Name::Strip, |l| Name::Layer(l.number)),
            };
            self.news.push(News::Open { place, rect: asked.rect, on, keyboard: asked.keyboard || self.by_key, beside: false });
        }
        self.look_beside();
        self.refused.borrow_mut().clear();
        self.by_key = false;
    }

    /// Tells what the app is to open beside an entry of a menu, and what of that is to close: its entry is not the open one any more, or
    /// its menu went.
    fn look_beside(&mut self) {
        let mut now = None;
        for p in self.ui.popups().into_iter().filter(|p| !p.leaving) {
            let Some(root) = p.root else { continue };
            let r = self.ui.rect(root);
            let Some(menu) = self.ui.get::<MenuPopup>(root) else { continue };
            now = menu.beside(&self.ui.env, r).map(|(i, rect)| (root, i, menu.entries()[i].command, rect)).or(now);
        }
        if let Some((root, i, place)) = self.beside
            && now.is_none_or(|n| (n.0, n.1) != (root, i))
        {
            self.news.push(News::Shut(place));
            self.beside = None;
        }
        let Some((root, i, command, rect)) = now.filter(|_| self.beside.is_none()) else { return };
        let place = if ENTRIES.contains(&command) {
            command
        } else {
            match Ribbon::key_of(&self.ui, self.nodes.ribbon, root, Some(i)) {
                Some(LineKey::Command(n) | LineKey::Menu(n)) => self.place_of(n),
                _ => return,
            }
        };
        self.beside = Some((root, i, place));
        // the frame that comes names its surface, when it is a new one
        let on = self.layers.iter().find(|l| l.root == root).map_or(Name::Strip, |l| Name::Layer(l.number));
        self.news.push(News::Open { place, rect, on, keyboard: self.by_key, beside: true });
    }

    /// The place of the menu that the app is to open for a tool. The same command may have one here and another there: the app was
    /// asked for the right one an instant ago.
    fn place_of(&self, command: u32) -> u32 {
        let of = |place: &u32| *place == command || self.menus.iter().any(|m| m.command == command && m.place == *place);
        let asked = self.refused.borrow().iter().rev().copied().find(of);
        asked.or_else(|| self.menus.iter().find(|m| m.command == command).map(|m| m.place)).unwrap_or(command)
    }

    /// Writes what the app was not told yet, and forgets it.
    pub fn write_news(&mut self, out: &mut String) {
        out.push('[');
        for (i, news) in self.news.drain(..).enumerate() {
            if i > 0 {
                out.push(',');
            }
            let text = |out: &mut String, what: &str, key: &str, text: &str| {
                _ = write!(out, "{{\"e\":\"{what}\",\"{key}\":");
                quote(out, text);
                out.push('}');
            };
            match news {
                News::Run(n) => _ = write!(out, "{{\"e\":\"run\",\"n\":{n}}}"),
                News::Pick(n) => _ = write!(out, "{{\"e\":\"pick\",\"n\":{n}}}"),
                News::Shut(place) => _ = write!(out, "{{\"e\":\"shut\",\"place\":{place}}}"),
                News::Open { place, rect: r, on, keyboard, beside } => {
                    _ = write!(out, "{{\"e\":\"open\",\"place\":{place},\"rect\":");
                    rect(out, r);
                    out.push_str(",\"surface\":");
                    on.write(out);
                    _ = write!(out, ",\"keyboard\":{keyboard},\"beside\":{beside}}}");
                }
                News::Tab(id) => text(out, "tab", "id", &id),
                News::Form(form) => _ = write!(out, "{{\"e\":\"form\",\"v\":{}}}", u8::from(form == Form::Toolbars)),
                News::Lock(on) => _ = write!(out, "{{\"e\":\"lock\",\"v\":{}}}", u8::from(on)),
                News::Places(places) => text(out, "places", "v", &places),
            }
        }
        out.push(']');
    }

    // ----- what the app says -----

    /// Does the changes of a tape, or none when it is refused. A number or an id that is not there is of something this ribbon does
    /// not have, and changes nothing.
    pub fn change(&mut self, tape: &[u8]) -> Result<(), Refused> {
        let changes = tape::changes(tape)?;
        let (ui, id) = (&mut self.ui, self.nodes.ribbon);
        let tab_named = |ui: &Ui, name: &str| ui.get::<Ribbon>(id).and_then(|r| r.tab_named(name));
        let (mut tab, mut form, mut locked, mut places) = (None, None, None, false);
        for change in &changes {
            match *change {
                Change::Enabled(n, on) => Ribbon::set_enabled(ui, id, n, on),
                Change::On(n, on) => Ribbon::set_on(ui, id, n, on),
                Change::Swatch(n, color) => Ribbon::set_swatch(ui, id, n, color),
                Change::ShowTab(name, on) => {
                    if let Some(tab) = tab_named(ui, name) {
                        Ribbon::set_tab_shown(ui, id, tab, on);
                    }
                }
                Change::ShowGroup(group, on) => Ribbon::set_group_shown(ui, id, group, on),
                Change::ShowTool(n, on) => Ribbon::set_tool_shown(ui, id, n, on),
                Change::Label(n, label, tip) => Ribbon::set_label(ui, id, n, label, tip),
                Change::Slot(n, width) => Ribbon::set_slot(ui, id, n, width),
                Change::TabColor(name, color) => {
                    if let Some(tab) = tab_named(ui, name) {
                        Ribbon::set_tab_color(ui, id, tab, color);
                    }
                }
                Change::Tab(name) => {
                    tab = Some(name);
                    if let Some(tab) = tab_named(ui, name) {
                        Ribbon::set_tab(ui, id, tab);
                    }
                }
                Change::Form(f) => {
                    form = Some(f);
                    Ribbon::set_form(ui, id, f);
                }
                Change::Lock(on) => {
                    locked = Some(on);
                    Ribbon::set_locked(ui, id, on);
                }
                Change::Places(text) => {
                    places = true;
                    // no text is that of the first time, as in a description
                    let first = ui.get::<Ribbon>(id).filter(|_| text.is_empty()).map(Ribbon::first_arrangement);
                    Ribbon::set_arrangement(ui, id, first.unwrap_or_else(|| Arrangement::from_text(text)));
                }
            }
        }
        // it knows what it asked for; the rest is news, as the tab that took the place of one that went
        let now = self.now();
        if let Some(tab) = tab {
            self.known.tab = tab.into();
        }
        self.known.form = form.unwrap_or(self.known.form);
        self.known.locked = locked.unwrap_or(self.known.locked);
        if places {
            self.known.places = now.places;
        }
        self.tell_changes();
        Ok(())
    }

    /// The menu that the app opened for a tool closed.
    pub fn host_closed(&mut self) {
        if let Some((menu, ..)) = self.beside.take() {
            if self.ui.popups().iter().any(|p| p.root == Some(menu) && !p.leaving) {
                self.ui.send(menu, Event::Layer(Action::Dismiss));
            }
            return;
        }
        Ribbon::host_closed(&mut self.ui, self.nodes.ribbon);
    }

    /// Another look. The tokens the page changed stay.
    pub fn restyle(&mut self, look: Look) {
        self.look = look;
        self.open_fonts();
    }

    /// A font of the page arrived. What is open stays.
    pub fn fonts_changed(&mut self) {
        self.ui.fonts_changed();
        self.all = true;
    }

    /// Opens every font again: they closed with the themes.
    pub fn open_fonts(&mut self) {
        let (style, frame) = styles(&self.look, &self.tokens);
        self.light.set(self.look.dark);
        let own = style.text(TextRole::Body).faces.join(",");
        let family = Some(&self.family).filter(|f| !f.is_empty() && !THEMES[self.look.theme.min(THEMES.len() - 1)].own_font);
        *self.faces.borrow_mut() = family.map(|f| (own.clone(), format!("{f},{own}")));
        self.ui.set_host_direction(self.look.rtl);
        self.ui.set_scale(self.look.scale);
        self.ui.set_styles(style, frame);
        self.all = true;
    }

    /// The families of the interface of the app, as CSS has them; empty for none.
    pub fn set_family(&mut self, family: &str) {
        if self.family != family.trim() {
            self.family = family.trim().into();
            self.open_fonts();
        }
    }

    /// Writes the font of the labels: the faces that are looked for, in order, and its size, line and weight.
    pub fn write_font(&self, out: &mut String) {
        let font = self.ui.env.style.text(TextRole::Body);
        let own = font.faces.join(",");
        let faces = self.faces.borrow();
        let all = faces.as_ref().map_or(own.as_str(), |f| &f.1);
        out.push_str("{\"faces\":[");
        for (i, face) in all.split(',').map(|f| f.trim().trim_matches(['"', '\''])).filter(|f| !f.is_empty()).enumerate() {
            if i > 0 {
                out.push(',');
            }
            quote(out, face);
        }
        _ = write!(out, "],\"size\":{},\"line\":{},\"weight\":{}}}", font.size, font.line, font.weight);
    }

    /// Changes a token, or gives the theme's value back with `None`. False when the theme does not have it; it is kept all the same,
    /// for one that does.
    pub fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        if name == GLASS {
            return self.ui.env.style.token(name).is_some();
        }
        self.tokens.retain(|t| t.0 != name);
        self.tokens.extend(value.map(|v| (name.to_owned(), v)));
        self.ui.set_token(name, value)
    }

    /// The tokens of the theme and their values.
    pub fn tokens(&self) -> Vec<(String, Value)> {
        let style = &self.ui.env.style;
        let names = uui_core::Token::all().map(uui_core::Token::name).chain(style.own_tokens().into_iter().map(String::from));
        names.filter_map(|name| style.token(&name).map(|value| (name, value))).collect()
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        self.size = (width, height);
        self.ui.resize(width, height);
    }

    /// Where what opens may go, in window coordinates.
    pub fn set_room(&mut self, room: Rect) {
        self.ui.set_layer_room(Some(room));
    }

    /// The page lost what it had of the surfaces.
    pub fn repaint(&mut self) {
        self.ui.relayout();
        self.all = true;
    }

    // ----- input -----

    /// Advances the clock; true when there is something to paint.
    pub fn tick(&mut self, milliseconds: u32, motion: bool, slow: bool) {
        self.ui.set_system_motion(motion);
        self.ui.hurry(slow);
        self.ui.tick(milliseconds);
    }

    pub fn needs_paint(&self) -> bool {
        self.all || self.ui.needs_paint()
    }

    pub fn wake(&self) -> i32 {
        input::wake(&self.ui)
    }

    pub fn pointer(&mut self, kind: u32, x: i32, y: i32, count: u8, mods: u32) {
        input::pointer(&mut self.ui, kind, x, y, count, mods);
    }

    pub fn wheel(&mut self, x: i32, y: i32, dy: i32) -> bool {
        self.ui.wheel(x, y, dy)
    }

    /// A key, as [`input::press`].
    pub fn key(&mut self, code: u32, mods: u32) -> u32 {
        self.by_key = true;
        let (key, held) = (input::key(code), input::mods(mods));
        if key == Some(Key::Function(1)) && held == (Mods { ctrl: true, ..Mods::default() }) {
            // it is for the ribbon wherever the focus is, and says nothing of where the focus is
            let used = Ribbon::key(&mut self.ui, self.nodes.ribbon, Key::Function(1), held);
            self.tell_changes();
            return used.into();
        }
        input::press(&mut self.ui, code, mods)
    }

    pub fn typed(&mut self, c: char) -> bool {
        self.by_key = true;
        self.ui.type_char(c)
    }

    pub fn blur(&mut self) {
        self.ui.dismiss_light();
        self.ui.focus_on(None);
    }

    pub fn activate(&mut self, on: bool) {
        self.ui.activate(on);
    }

    pub fn cursor(&self) -> u32 {
        input::cursor(self.ui.cursor())
    }

    pub fn ask(&mut self, line: usize, action: u32, value: i32) -> bool {
        self.by_key = true;
        input::ask(&mut self.ui, &self.lines, line, action, value)
    }

    // ----- what is open -----

    /// The layers that are open and that a press outside closes, from the lowest.
    fn open_layers(&mut self) -> Vec<(NodeId, Kind)> {
        self.ui.layout();
        let open = self.ui.popups().into_iter().filter(|p| p.light && !p.leaving).filter_map(|p| p.root);
        open.map(|root| (root, kind_of(&self.ui, root))).collect()
    }

    /// What is open: [`MENUS`] and [`PANELS`].
    pub fn open(&mut self) -> u32 {
        self.open_layers().iter().fold(0, |all, l| all | bit(l.1))
    }

    /// Closes the menus, the panels or both, of those above a surface of the last frame. What was opened from one goes with it.
    pub fn dismiss(&mut self, bits: u32, above: usize) {
        let above = self.shown.get(above).and_then(|s| s.root);
        if bits & (MENUS | PANELS) == MENUS | PANELS && above.is_none() {
            return self.ui.dismiss_light();
        }
        // one that comes back would never end this
        for _ in 0..self.ui.layer_count() {
            let open = self.open_layers();
            // the toolbars and the strip are below all of them
            let from = above.and_then(|root| open.iter().position(|l| l.0 == root)).map_or(0, |i| i + 1);
            let Some((layer, _)) = open.into_iter().skip(from).find(|l| bit(l.1) & bits != 0) else { return };
            let owner = self.owner_of(layer);
            self.ui.close_layer(layer);
            if let Some(owner) = owner {
                self.ui.send(owner, Event::Layer(Action::Dismiss));
            }
        }
    }

    /// The component that opened a layer.
    fn owner_of(&self, layer: NodeId) -> Option<NodeId> {
        let mut left: Vec<NodeId> = self.ui.popups().iter().filter(|p| !p.leaving).filter_map(|p| p.root).chain([self.ui.root()]).collect();
        while let Some(id) = left.pop() {
            if self.ui.owned_layer(id) == Some(layer) {
                return Some(id);
            }
            left.extend(self.ui.children(id));
        }
        None
    }

    // ----- what is seen -----

    /// Takes what changed since the last frame, and writes where each surface is.
    pub fn frame(&mut self, out: &mut String) {
        let mut damage = std::mem::take(&mut self.damage);
        self.ui.take_damage_in(&mut damage);
        let mut next = self.surfaces();
        for s in &mut next {
            match self.shown.iter_mut().find(|o| o.name == s.name) {
                // what was not painted yet still is to be
                Some(o) if o.rect == s.rect && !self.all => {
                    s.damage = std::mem::take(&mut o.damage);
                    s.damage.extend(damage.iter().map(|d| intersect(*d, s.rect)).filter(|d| !is_empty(*d)));
                }
                _ => s.damage = vec![s.rect],
            }
        }
        self.all = false;
        self.damage = damage;
        // which of two that meet shows what is there changes when one of them goes to another place
        let place = |s: &Shown| (s.rect, s.body);
        let window = |list: &[Shown]| list.iter().filter(|s| s.name.is_window()).map(|s| (s.name.clone(), place(s))).collect::<Vec<_>>();
        let (old, new) = (window(&self.shown), window(&next));
        for (name, moved) in old.iter().filter(|o| !new.contains(o)).chain(new.iter().filter(|n| !old.contains(n))) {
            for s in next.iter_mut().filter(|s| s.name.is_window() && s.name != *name) {
                let r = intersect(moved.0, s.rect);
                if !is_empty(r) {
                    s.damage.push(r);
                }
            }
        }
        for s in &mut next {
            tidy(&mut s.damage);
        }
        self.shown = next;

        let (top, tabs) = self.ribbon().map_or((0, 0), Ribbon::heights);
        let most = Ribbon::most_height(&mut self.ui, self.nodes.ribbon);
        _ = write!(out, "{{\"top\":{top},\"tabs\":{tabs},\"most\":{most},\"surfaces\":[");
        for (i, s) in self.shown.iter().enumerate() {
            out.push_str(if i == 0 { "{\"key\":" } else { ",{\"key\":" });
            s.name.write(out);
            _ = write!(out, ",\"kind\":\"{}\",\"rect\":", s.kind.name());
            rect(out, s.rect);
            out.push_str(",\"solid\":");
            rect(out, s.solid);
            _ = write!(
                out,
                ",\"light\":{},\"leaving\":{},\"opacity\":{},\"offset\":[{},{}],\"dirty\":{}}}",
                s.light, s.leaving, s.opacity, s.offset.0, s.offset.1, !s.damage.is_empty()
            );
        }
        out.push_str("],\"slots\":[");
        let slots = Ribbon::slots(&mut self.ui, self.nodes.ribbon);
        let slots = slots.into_iter().filter_map(|s| {
            let on = match s.on {
                SurfaceKey::Strip => Name::Strip,
                SurfaceKey::Bar(id) => Name::Bar(id),
                SurfaceKey::Line => Name::Line,
                SurfaceKey::Layer(root) => Name::Layer(self.layers.iter().find(|l| l.root == root)?.number),
            };
            self.shown.iter().any(|o| o.name == on).then_some((s.command, on, s.rect, s.small, s.count))
        });
        for (i, (n, on, r, small, count)) in slots.enumerate() {
            _ = write!(out, "{}{{\"n\":{n},\"surface\":", if i == 0 { "" } else { "," });
            on.write(out);
            out.push_str(",\"rect\":");
            rect(out, r);
            _ = write!(out, ",\"small\":{small},\"count\":{count}}}");
        }
        out.push_str("]}");
    }

    /// The surfaces as they are now, from the lowest to the highest.
    fn surfaces(&mut self) -> Vec<Shown> {
        let mut out = Vec::new();
        for s in Ribbon::surfaces(&mut self.ui, self.nodes.ribbon) {
            let (name, kind, body) = match s.key {
                SurfaceKey::Strip => (Name::Strip, Kind::Strip, s.solid),
                SurfaceKey::Bar(id) => {
                    let body = self.bars.iter().find(|b| b.0 == id).map_or(s.rect, |b| intersect(self.ui.rect(b.1), s.rect));
                    (Name::Bar(id), Kind::Bar, body)
                }
                SurfaceKey::Line => (Name::Line, Kind::Line, s.rect),
                SurfaceKey::Layer(_) => continue,
            };
            out.push(Shown { name, kind, root: None, rect: s.rect, solid: s.solid, body, light: false, leaving: s.leaving, opacity: 255, offset: (0, 0), damage: Vec::new() });
        }
        let popups = self.ui.popups();
        self.layers.retain(|l| popups.iter().any(|p| p.root == Some(l.root)));
        for p in popups {
            let (name, kind) = match p.root {
                None => (Name::Tip, Kind::Tip),
                Some(root) => {
                    let at = self.layers.iter().position(|l| l.root == root);
                    // one that nobody saw does not come only to go
                    if at.is_none() && p.leaving {
                        continue;
                    }
                    let at = at.unwrap_or_else(|| {
                        self.last_layer += 1;
                        // once it closed nobody finds what it was
                        self.layers.push(LayerName { root, number: self.last_layer, kind: kind_of(&self.ui, root) });
                        self.layers.len() - 1
                    });
                    (Name::Layer(self.layers[at].number), self.layers[at].kind)
                }
            };
            let solid = self.ui.popup_cover(p.root);
            out.push(Shown { name, kind, root: p.root, rect: p.rect, solid, body: p.rect, light: p.light, leaving: p.leaving, opacity: p.opacity, offset: p.offset, damage: Vec::new() });
        }
        out
    }

    /// Paints what changed of a surface of the last frame, or all of it, and gives it to the page.
    pub fn paint(&mut self, painter: &mut Painter, surface: usize, whole: bool, put: &mut dyn FnMut(Rect, &[Rgba])) {
        let Some(s) = self.shown.get_mut(surface) else { return };
        let mut damage = std::mem::take(&mut s.damage);
        if whole {
            damage = vec![s.rect];
        }
        let s = s.clone();
        let mut put = |r: Rect, pixels: &[Rgba]| put([r[0] - s.rect[0], r[1] - s.rect[1], r[2] - s.rect[0], r[3] - s.rect[1]], pixels);
        for r in damage {
            // the strip is opaque but for what hangs from it
            let solid = if s.kind == Kind::Strip { intersect(r, s.solid) } else { [0; 4] };
            if !is_empty(solid) {
                let back = self.ui.env.style.color(ColorRole::Window);
                let ui = &mut self.ui;
                painter.bands.paint(self.size, &[solid], back, |t| ui.paint_window(t), |r, pixels, _| put(r, pixels));
            }
            for part in sides_of(r, solid).into_iter().filter(|p| !is_empty(*p)) {
                let rows = (Painter::PIXELS / (part[2] - part[0]) as usize).max(1);
                for y in (part[1]..part[3]).step_by(rows) {
                    self.paint_clear(painter, &s, [part[0], y, part[2], part[3].min(y + rows as i32)], &mut put);
                }
            }
        }
    }

    /// Paints a part of a surface with the opacity of each pixel.
    fn paint_clear(&mut self, painter: &mut Painter, s: &Shown, r: Rect, put: &mut dyn FnMut(Rect, &[Rgba])) {
        let size = (r[2] - r[0], r[3] - r[1]);
        let from = |q: Rect| if is_empty(q) { [0; 4] } else { [q[0] - r[0], q[1] - r[1], q[2] - r[0], q[3] - r[1]] };
        let Painter { image, pixels, .. } = painter;
        image.clear();
        image.resize((size.0 * size.1) as usize, 0);
        let ui = &mut self.ui;
        let window = s.name.is_window();
        paint_clear(image, size, [0, 0, size.0, size.1], from(intersect(s.solid, r)), |t| {
            let t = &mut Offset { target: t, x: r[0], y: r[1] };
            if window { ui.paint_window(t) } else { ui.paint_popup(s.root, t) }
        });
        if window {
            // where two surfaces of the window meet both would show the same, and what is translucent would be seen twice
            for q in self.of_others(s, r) {
                let q = from(q);
                for y in q[1]..q[3] {
                    let row = (y * size.0) as usize;
                    image[row + q[0] as usize..row + q[2] as usize].fill(0);
                }
            }
        }
        straight(image, size.0, [0, 0, size.0, size.1], pixels);
        put(r, pixels);
    }

    /// The parts of `r` that another surface shows in the place of `s`, which is one of the window: the highest toolbar that has it,
    /// or else the lowest surface. So the shadow of a loose toolbar on the strip is painted by the strip, below what the app has there.
    fn of_others(&self, s: &Shown, r: Rect) -> Vec<Rect> {
        let window: Vec<&Shown> = self.shown.iter().filter(|o| o.name.is_window()).collect();
        let at = window.iter().position(|o| o.name == s.name).unwrap_or(0);
        let above = window[at + 1..].iter().map(|o| intersect(o.body, r));
        let below = window[..at].iter().flat_map(|o| {
            let both = intersect(o.rect, r);
            let own = intersect(s.body, both);
            if is_empty(own) { [both, [0; 4], [0; 4], [0; 4]] } else { sides_of(both, own) }
        });
        above.chain(below).filter(|q| !is_empty(*q)).collect()
    }

    // ----- assistive technology -----

    /// Writes the lines of the tree, with the surface that each is on and what it is of.
    pub fn write_access(&mut self, out: &mut String, numbers: &mut Numbers<usize>, id: usize) {
        self.lines = self.ui.access();
        let mut on: Vec<(NodeId, Name)> = Vec::new();
        for s in &self.shown {
            match (&s.name, s.root) {
                (Name::Bar(bar), _) => on.extend(self.bars.iter().find(|b| b.0 == *bar).map(|b| (b.1, s.name.clone()))),
                (_, Some(root)) if !s.leaving => {
                    let mut left = vec![root];
                    while let Some(node) = left.pop() {
                        on.push((node, s.name.clone()));
                        left.extend(self.ui.children(node));
                    }
                }
                _ => {}
            }
        }
        let (ribbon, menus, bars) = (self.nodes.ribbon, &self.menus, &self.bars);
        access::lines(out, &mut self.ui, &self.lines, numbers, id, |out, ui, n| {
            out.push_str(",\"surface\":");
            match on.iter().find(|o| o.0 == n.id) {
                Some((_, name)) => name.write(out),
                None => Name::Strip.write(out),
            }
            let mut text = |key: &str, id: &str| {
                _ = write!(out, ",\"{key}\":");
                quote(out, id);
            };
            let number = match Ribbon::key_of(ui, ribbon, n.id, n.item) {
                Some(LineKey::Tab(id)) => return text("tab", &id),
                Some(LineKey::Group(id)) => return text("group", &id),
                Some(LineKey::Command(n)) => n,
                Some(LineKey::Menu(command)) => {
                    // the menu of the same command in another group has another place
                    let group = bars.iter().find(|b| b.1 == n.id).map(|b| &b.0);
                    let tab = ui.get::<Ribbon>(ribbon).map(Ribbon::tab);
                    let all = || menus.iter().filter(|m| m.command == command);
                    let here = all().find(|m| group.map_or(Some(m.tab) == tab, |g| m.group == *g));
                    here.or_else(|| all().next()).map_or(command, |m| m.place)
                }
                None => return,
            };
            _ = write!(out, ",\"n\":{number}");
        });
    }
}

fn kind_of(ui: &Ui, root: NodeId) -> Kind {
    if ui.get::<MenuPopup>(root).is_some() { Kind::Menu } else { Kind::Panel }
}

fn bit(kind: Kind) -> u32 {
    if kind == Kind::Menu { MENUS } else { PANELS }
}

/// Takes out what is inside another, and makes one of many.
fn tidy(damage: &mut Vec<Rect>) {
    const MANY: usize = 16;
    let inside = |a: Rect, b: Rect| contains(b, a[0], a[1]) && contains(b, a[2] - 1, a[3] - 1);
    let mut i = 0;
    while i < damage.len() {
        let r = damage[i];
        if (0..damage.len()).any(|j| j != i && inside(r, damage[j]) && (r != damage[j] || j < i)) {
            damage.remove(i);
        } else {
            i += 1;
        }
    }
    if damage.len() > MANY {
        let all = damage.iter().fold(damage[0], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        *damage = vec![all];
    }
}
