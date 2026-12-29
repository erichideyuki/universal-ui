// SPDX-License-Identifier: MPL-2.0

//! A page for the tests: it calls the module as `bindings/web` does, with canvases that are lists of pixels.

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use uui_core::Rect;
use uui_web::exports::*;
use uui_web::page::host;

// ----- the tape -----

/// Writes a tape.
#[derive(Clone)]
pub struct Tape(pub Vec<u8>);

impl Tape {
    pub fn new(kind: u8) -> Tape {
        Tape(vec![1, 0, kind])
    }
    pub fn u8(mut self, v: u8) -> Tape {
        self.0.push(v);
        self
    }
    pub fn u32(mut self, v: u32) -> Tape {
        self.0.extend(v.to_le_bytes());
        self
    }
    pub fn i32(self, v: i32) -> Tape {
        self.u32(v as u32)
    }
    pub fn str(mut self, text: &str) -> Tape {
        self.0.extend((text.len() as u32).to_le_bytes());
        self.0.extend(text.as_bytes());
        self
    }
    pub fn all(mut self, v: &[u32]) -> Tape {
        v.iter().for_each(|v| self.0.extend(v.to_le_bytes()));
        self
    }

    pub fn ribbon(self, form: u8, tab: &str, places: &str, first: &str) -> Tape {
        self.u8(1).str("Letter").u8(form).u8(0).str(tab).str(places).str(first).u8(1).u8(1)
    }
    pub fn tab(self, id: &str, label: &str, place: u32, hidden: bool) -> Tape {
        self.u8(3).str(id).str(label).u32(place).u8(if hidden { 4 } else { 0 })
    }
    pub fn group(self, id: &str, label: &str, launcher: u32) -> Tape {
        self.u8(4).str(id).str(label).u32(ICON).u32(launcher).u8(0)
    }
    /// A button, or another kind of tool, with an icon.
    pub fn tool(self, n: u32, kind: u8, menu: u32, size: u8, label: &str) -> Tape {
        self.u8(8).u32(n).u8(kind).u32(menu).u8(size).u32(ICON + n % 100).str(label).str("").str("").u8(1).i32(-1)
    }
    pub fn slot(self, place: u32, label: &str, tall: bool, widths: [u32; 5]) -> Tape {
        self.u8(9).u32(place).str(label).u8(tall.into()).all(&widths).u8(0)
    }
    pub fn entry(self, n: u32, flags: u8, label: &str) -> Tape {
        self.u8(64).u32(n).u8(flags).u32(0).i32(-1).str(label).str("")
    }
}

pub const ICON: u32 = 0xE000;
pub const BOLD: u32 = 1;
pub const COPY: u32 = 2;
pub const BORDERS: u32 = 3;
pub const PASTE: u32 = 4;
pub const RULER: u32 = 5;
pub const ROWS: u32 = 6;
pub const DIALOG: u32 = 7;
pub const PLACE: u32 = 0x1000_0000;
pub const FILE: u32 = PLACE;
pub const FONTS: u32 = PLACE + 1; // a menu button
pub const BORDERS_MENU: u32 = PLACE + 2;
pub const BORDERS_IN_TABLE: u32 = PLACE + 3;
pub const FIELD: u32 = PLACE + 4;
pub const LOOKS: u32 = PLACE + 5;
pub const FIRST: u32 = 0x4000_0000;

/// A letter: a menu, two tabs and one for tables that is out of sight.
pub fn letter(form: u8, places: &str) -> Tape {
    Tape::new(1)
        .ribbon(form, "home", places, "top=home%2Ftext,home%2Flooks/table%2Fcells")
        .u8(2).str("lock_toolbars").str("Travar as barras")
        .u8(2).str("nothing").str("of ours")
        .tab("file", "File", FILE, false)
        .tab("home", "Home", 0, false)
        .group("home/text", "Text", DIALOG)
        .u8(5).tool(PASTE, 0, 0, 2, "Paste")
        .u8(6).tool(BOLD, 1, 0, 0, "Bold").tool(COPY, 0, 0, 0, "Copy").u8(10).tool(BORDERS, 4, BORDERS_MENU, 0, "Borders")
        .u8(7).slot(FIELD, "Font", false, [120, 0, 0, 0, 100]).tool(FONTS, 3, FONTS, 1, "Fonts")
        .group("home/looks", "Looks", 0)
        .u8(5).slot(LOOKS, "Styles", true, [30, 60, 2, 5, 110])
        .tab("view", "View", 0, false)
        .group("view/show", "Show", 0)
        .u8(6).tool(RULER, 2, 0, 1, "Ruler")
        .tab("table", "Table", 0, true)
        .group("table/cells", "Cells", 0)
        .u8(6).tool(ROWS, 0, 0, 1, "Rows").u8(7).tool(BORDERS, 4, BORDERS_IN_TABLE, 1, "Borders")
}

/// Three entries, one of them with a menu.
pub fn entries() -> Tape {
    Tape::new(3)
        .entry(FIRST, 1, "One")
        .u8(65)
        .entry(FIRST + 1, 0, "Off")
        .entry(FIRST + 2, 1 | 8, "More of it")
        .entry(FIRST + 3, 1 | 2 | 4, "Inside")
        .u8(66)
}

// ----- JSON -----

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(i64),
    Text(String),
    List(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    pub fn read(text: &str) -> Json {
        let mut left = text;
        let json = Json::part(&mut left);
        assert_eq!(left, "", "of {text}");
        json
    }

    fn part(t: &mut &str) -> Json {
        let first = t.chars().next().expect("JSON that ends early");
        match first {
            '[' | '{' => {
                *t = &t[1..];
                let (mut list, mut object) = (Vec::new(), BTreeMap::new());
                while !t.starts_with([']', '}']) {
                    if first == '{' {
                        let Json::Text(key) = Json::part(t) else { panic!("no key at {t}") };
                        *t = t.strip_prefix(':').unwrap();
                        assert!(object.insert(key.clone(), Json::part(t)).is_none(), "{key} is there twice");
                    } else {
                        list.push(Json::part(t));
                    }
                    if let Some(rest) = t.strip_prefix(',') {
                        assert!(!rest.starts_with([']', '}']));
                        *t = rest;
                    }
                }
                *t = &t[1..];
                if first == '{' { Json::Object(object) } else { Json::List(list) }
            }
            '"' => {
                let (mut out, mut chars) = (String::new(), t[1..].char_indices());
                while let Some((i, c)) = chars.next() {
                    match c {
                        '"' => {
                            *t = &t[i + 2..];
                            return Json::Text(out);
                        }
                        '\\' => match chars.next().unwrap().1 {
                            'n' => out.push('\n'),
                            'u' => {
                                let code: String = (0..4).map(|_| chars.next().unwrap().1).collect();
                                out.push(char::from_u32(u32::from_str_radix(&code, 16).unwrap()).unwrap());
                            }
                            c => out.push(c),
                        },
                        c => out.push(c),
                    }
                }
                panic!("a text without end");
            }
            _ => {
                let end = t.find([',', ']', '}']).unwrap_or(t.len());
                let (word, rest) = t.split_at(end);
                *t = rest;
                match word {
                    "null" => Json::Null,
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    n => Json::Number(n.parse().unwrap_or_else(|_| panic!("{n} is no number"))),
                }
            }
        }
    }

    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Object(o) => o.get(key).unwrap_or(&Json::Null),
            _ => panic!("{self:?} is no object"),
        }
    }
    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(l) => l,
            _ => panic!("{self:?} is no list"),
        }
    }
    pub fn text(&self) -> &str {
        match self {
            Json::Text(t) => t,
            _ => "",
        }
    }
    pub fn number(&self) -> i32 {
        match self {
            Json::Number(n) => *n as i32,
            _ => panic!("{self:?} is no number"),
        }
    }
    pub fn n(&self) -> Option<u32> {
        match self.get("n") {
            Json::Number(n) => Some(*n as u32),
            _ => None,
        }
    }
    pub fn yes(&self, key: &str) -> bool {
        *self.get(key) == Json::Bool(true)
    }
    pub fn rect(&self, key: &str) -> Rect {
        let v: Vec<i32> = self.get(key).list().iter().map(Json::number).collect();
        [v[0], v[1], v[2], v[3]]
    }
}

// ----- the page -----

#[derive(Clone, Default)]
pub struct Canvas {
    pub width: i32,
    pub height: i32,
    /// Red, green, blue and opacity, from the lowest byte.
    pub pixels: Vec<u32>,
}

impl Canvas {
    fn of(r: Rect) -> Canvas {
        let (width, height) = (r[2] - r[0], r[3] - r[1]);
        Canvas { width, height, pixels: vec![0; (width * height) as usize] }
    }
    pub fn at(&self, x: i32, y: i32) -> u32 {
        self.pixels[(y * self.width + x) as usize]
    }
}

pub fn give(bytes: &[u8]) {
    let to = uui_input(bytes.len());
    // SAFETY: there is room for as many bytes as were asked for.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), to, bytes.len()) };
}

pub fn said(len: usize) -> String {
    // SAFETY: the answer has that many bytes, and nothing was called since.
    unsafe { String::from_utf8(std::slice::from_raw_parts(uui_out(), len).to_vec()).unwrap() }
}

pub fn theme(id: &str) -> usize {
    Json::read(&said(uui_themes())).list().iter().position(|t| t.get("id").text() == id).unwrap_or_else(|| panic!("no theme {id}"))
}

pub fn names() -> Vec<String> {
    Json::read(&said(uui_themes())).list().iter().map(|t| t.get("id").text().to_owned()).collect()
}

pub const SIZE: (i32, i32) = (900, 500);

/// Answers for the menu of each place: a tape, or nothing.
type Menus = Rc<RefCell<BTreeMap<u32, Vec<u8>>>>;

pub struct Page {
    pub id: usize,
    pub time: u32,
    pub motion: bool,
    pub canvases: BTreeMap<String, Canvas>,
    pub frame: Json,
    pub events: Vec<Json>,
    /// The menus of the app that are ours to draw. The others the app opens.
    pub menus: Menus,
    /// The places that were asked for.
    pub asked: Rc<RefCell<Vec<u32>>>,
    /// Pixels painted in the last frame.
    pub painted: usize,
    size: (i32, i32),
    room: Rect,
}

fn painted(id: usize, surface: usize, whole: bool, canvas: Canvas) -> (Canvas, usize) {
    let to = Rc::new(RefCell::new((canvas, 0)));
    let into = to.clone();
    host::on_put(move |r, pixels| {
        let (canvas, n) = &mut *into.borrow_mut();
        assert!(r[0] >= 0 && r[1] >= 0 && r[2] <= canvas.width && r[3] <= canvas.height, "{r:?} is out of a canvas of {} x {}", canvas.width, canvas.height);
        *n += pixels.len();
        for (y, row) in (r[1]..r[3]).zip(pixels.chunks((r[2] - r[0]) as usize)) {
            let at = (y * canvas.width + r[0]) as usize;
            canvas.pixels[at..at + row.len()].iter_mut().zip(row).for_each(|(to, p)| *to = p.0);
        }
    });
    uui_paint(id, surface, whole.into());
    host::on_put(|_, _| {});
    Rc::try_unwrap(to).ok().unwrap().into_inner()
}

impl Page {
    pub fn new(tape: &Tape, look: &str, scale: u32) -> Page {
        Page::made(tape, look, scale, false)
    }

    /// The same where things move, as in most browsers.
    pub fn moving(tape: &Tape, look: &str) -> Page {
        Page::made(tape, look, 1 << 16, true)
    }

    fn made(tape: &Tape, look: &str, scale: u32, motion: bool) -> Page {
        let menus = Menus::default();
        let asked = Rc::<RefCell<Vec<u32>>>::default();
        let (m, a) = (menus.clone(), asked.clone());
        host::on_ask(move |_, place| {
            a.borrow_mut().push(place);
            m.borrow().get(&place).cloned()
        });
        give(&tape.0);
        let id = uui_new(SIZE.0, SIZE.1, scale, theme(look), 0, -1);
        assert!(id >= 0, "{}", said(uui_error()));
        let mut p = Page {
            id: id as usize, time: 1000, motion, canvases: BTreeMap::new(), frame: Json::Null, events: Vec::new(), menus, asked, painted: 0, size: SIZE,
            room: [-50, -80, SIZE.0 + 50, SIZE.1 + 60],
        };
        p.before();
        p.show();
        p
    }

    /// The area of the editor is as wide as this.
    pub fn resize(&mut self, width: i32) {
        self.before();
        uui_size(self.id, width, self.size.1);
        self.size.0 = width;
        self.after();
    }

    pub fn answers(&self, place: u32, tape: &Tape) {
        self.menus.borrow_mut().insert(place, tape.0.clone());
    }

    fn before(&mut self) {
        uui_room(self.id, self.room[0], self.room[1], self.room[2], self.room[3]);
        uui_tick(self.id, self.time, self.motion.into());
    }

    fn after(&mut self) {
        let news = Json::read(&said(uui_events(self.id)));
        self.events.extend(news.list().iter().cloned());
        self.show();
    }

    /// A frame, when there is something to paint.
    pub fn show(&mut self) -> bool {
        self.painted = 0;
        if uui_tick(self.id, self.time, self.motion.into()) == 0 {
            return false;
        }
        let frame = Json::read(&said(uui_frame(self.id)));
        let mut canvases = BTreeMap::new();
        for (i, s) in frame.get("surfaces").list().iter().enumerate() {
            let (key, r) = (s.get("key").text().to_owned(), s.rect("rect"));
            let old = self.canvases.remove(&key).filter(|c| (c.width, c.height) == (r[2] - r[0], r[3] - r[1]));
            let whole = old.is_none();
            let mut canvas = old.unwrap_or_else(|| Canvas::of(r));
            if whole || s.yes("dirty") {
                let (c, n) = painted(self.id, i, whole, canvas);
                self.painted += n;
                canvas = c;
            }
            assert!(canvases.insert(key, canvas).is_none(), "two surfaces have one key");
        }
        self.canvases = canvases;
        self.frame = frame;
        true
    }

    /// Lets time go by, in pictures of 16 ms.
    pub fn wait(&mut self, milliseconds: u32) {
        for _ in 0..milliseconds.div_ceil(16) {
            self.time += 16;
            self.before();
            self.after();
        }
    }

    pub fn state(&mut self, tape: &Tape) -> Result<(), String> {
        self.before();
        give(&tape.0);
        if uui_state(self.id) < 0 {
            return Err(said(uui_error()));
        }
        self.after();
        Ok(())
    }

    pub fn pointer(&mut self, kind: u32, (x, y): (i32, i32)) {
        self.before();
        uui_pointer(self.id, kind, x, y, u32::from(matches!(kind, 1 | 4)), 0);
        self.after();
    }

    pub fn press(&mut self, at: (i32, i32)) {
        self.pointer(0, at);
        self.pointer(1, at);
        self.pointer(2, at);
    }

    pub fn key(&mut self, code: u32, mods: u32) -> u32 {
        self.before();
        let used = uui_key(self.id, code, mods);
        self.after();
        used
    }

    pub fn act(&mut self, line: usize, action: u32) -> bool {
        self.before();
        let done = uui_do(self.id, line, action, 0) != 0;
        self.after();
        done
    }

    pub fn dismiss(&mut self, bits: u32) {
        self.dismiss_above(bits, 0);
    }

    /// Closes what is above a surface of the last frame.
    pub fn dismiss_above(&mut self, bits: u32, surface: usize) {
        self.before();
        uui_dismiss(self.id, bits, surface);
        self.after();
    }

    pub fn host_closed(&mut self) {
        self.before();
        uui_host_closed(self.id);
        self.after();
    }

    pub fn token(&mut self, text: &str) -> bool {
        give(text.as_bytes());
        let known = uui_token(self.id) != 0;
        self.after();
        known
    }

    pub fn family(&mut self, text: &str) {
        give(text.as_bytes());
        uui_family(self.id);
        self.after();
    }

    pub fn open(&self) -> u32 {
        uui_layers(self.id)
    }

    pub fn lines(&self) -> Vec<Json> {
        Json::read(&said(uui_access(self.id))).list().to_vec()
    }

    /// The first line with this name that is a part of something.
    pub fn find(&self, name: &str) -> Json {
        let lines = self.lines();
        let all = || lines.iter().filter(|l| l.get("name").text() == name);
        let found = all().find(|l| *l.get("item") != Json::Null).or_else(|| all().next());
        found.cloned().unwrap_or_else(|| panic!("{name} is not in {:?}", lines.iter().map(|l| l.get("name").text()).collect::<Vec<_>>()))
    }

    pub fn has(&self, name: &str) -> bool {
        self.lines().iter().any(|l| l.get("name").text() == name)
    }

    pub fn click(&mut self, name: &str) {
        let r = self.find(name).rect("rect");
        self.press(((r[0] + r[2]) / 2, (r[1] + r[3]) / 2));
    }

    /// Presses the arrow of a split tool, which is a part of its own.
    pub fn click_menu(&mut self, place: u32) {
        let lines = self.lines();
        let r = lines.iter().find(|l| l.n() == Some(place)).unwrap_or_else(|| panic!("no line of {place:#x}")).rect("rect");
        self.press(((r[0] + r[2]) / 2, (r[1] + r[3]) / 2));
    }

    pub fn surfaces(&self) -> &[Json] {
        self.frame.get("surfaces").list()
    }

    pub fn surface(&self, key: &str) -> &Json {
        self.surfaces().iter().find(|s| s.get("key").text() == key).unwrap_or_else(|| panic!("no {key} in {:?}", self.keys()))
    }

    pub fn keys(&self) -> Vec<String> {
        self.surfaces().iter().map(|s| s.get("key").text().to_owned()).collect()
    }

    pub fn kinds(&self) -> Vec<&str> {
        self.surfaces().iter().map(|s| s.get("kind").text()).collect()
    }

    /// The events since the last time, each in a few words.
    pub fn told(&mut self) -> Vec<String> {
        let word = |e: &Json| match e.get("e").text() {
            "run" => format!("run {}", e.n().unwrap()),
            "pick" => format!("pick {}", e.n().unwrap() - FIRST),
            "open" => format!("open {} {} by key {}", e.get("place").number() as u32 - PLACE, e.get("surface").text(), e.yes("keyboard")),
            "shut" => format!("shut {}", e.get("place").number() as u32),
            "tab" => format!("tab {}", e.get("id").text()),
            "places" => format!("places {}", e.get("v").text()),
            what => format!("{what} {}", e.get("v").number()),
        };
        self.events.drain(..).map(|e| word(&e)).collect()
    }

    /// What was painted little by little is what all of it at once is. What is on its way out keeps the picture it had when it closed.
    #[track_caller]
    pub fn same(&self, what: &str) {
        for (i, s) in self.surfaces().iter().enumerate().filter(|(_, s)| !s.yes("leaving")) {
            let key = s.get("key").text();
            let kept = &self.canvases[key];
            let (whole, _) = painted(self.id, i, true, Canvas::of(s.rect("rect")));
            if let Some(at) = kept.pixels.iter().zip(&whole.pixels).position(|(a, b)| a != b) {
                let (x, y) = (at as i32 % kept.width, at as i32 / kept.width);
                panic!("{what}: ({x}, {y}) of {key} at {:?} is {:08x}, and would be {:08x}", s.rect("rect"), kept.pixels[at], whole.pixels[at]);
            }
        }
    }

    /// What is seen at a pixel of the window over a colour of the document, by the surfaces of it alone.
    pub fn seen(&self, x: i32, y: i32, back: u8) -> [i32; 3] {
        let mut c = [i32::from(back); 3];
        for s in self.surfaces() {
            let r = s.rect("rect");
            if x < r[0] || y < r[1] || x >= r[2] || y >= r[3] {
                continue;
            }
            let p = self.canvases[s.get("key").text()].at(x - r[0], y - r[1]);
            let alpha = (p >> 24) as i32;
            for (i, c) in c.iter_mut().enumerate() {
                *c = ((p >> (8 * i) & 255) as i32 * alpha + *c * (255 - alpha) + 127) / 255;
            }
        }
        c
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        uui_free(self.id);
    }
}
