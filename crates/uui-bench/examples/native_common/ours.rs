// SPDX-License-Identifier: MPL-2.0

//! Side B: a theme of ours in the surface the library uses, `uui-platform-win32`.

use std::cell::RefCell;

use uui_controls::{Button, CheckBox, Label, Progress, RadioGroup};
use uui_core::{Env, Flex, Motion, NodeId, Offset, Rect, Scale, Size, Slide, Style, TextRole, Ui, Value};
use uui_inputs::{Select, TextField};
use uui_lists::{Column, List, Table, Tree, TreeNode};
use uui_platform_win32::{Content, Options, Surface};
use uui_render_soft::Bands;
use uui_scene::{Axis, Image, Mask, Pattern8, Rgb, Target, shape};
use uui_surfaces::GroupBox;

use crate::common::sys::{self, DefWindowProcW, DestroyWindow, Handle, Info, SendMessageW, ShowWindow};
use crate::common::{self, Act, CITIES, COLUMNS, ROOTS, ROWS, Screen};

#[link(name = "gdi32")]
unsafe extern "system" {
    fn GdiFlush() -> i32;
    fn SetDIBitsToDevice(dc: Handle, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, first: u32, rows: u32, bits: *const u32, info: *const Info, usage: u32) -> i32;
}

thread_local! {
    static SURFACE: RefCell<Option<Surface>> = const { RefCell::new(None) };
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    // `WM_MOUSELEAVE`: the pointer of the user is elsewhere
    if message == 0x2A3 {
        return 0;
    }
    let surface = SURFACE.with(|s| s.try_borrow().ok().and_then(|s| s.clone())).filter(|s| s.handle() == hwnd);
    // SAFETY: the parameters as they came.
    surface.and_then(|s| s.message(hwnd, message, w, l)).unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, message, w, l) })
}

struct Content1(Ui);

impl Content for Content1 {
    fn ui(&mut self) -> &mut Ui {
        &mut self.0
    }
    fn pump(&mut self) {
        while self.0.poll().is_some() {}
        // the clipboard is that of the user
        self.0.take_copied();
        assert!(!self.0.wants_paste());
    }
}

/// Where the script goes.
#[derive(Clone, Default)]
struct Places {
    button: Option<NodeId>,
    check: Option<NodeId>,
    field: Option<NodeId>,
    combo: Option<NodeId>,
    bar: Option<NodeId>,
    /// Every control, in the order it was made, with its text.
    all: Vec<(&'static str, NodeId, String)>,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn UpdateLayeredWindow(hwnd: Handle, screen: Handle, at: *const [i32; 2], size: *const [i32; 2], dc: Handle, from: *const [i32; 2], key: u32, blend: *const u32, flags: u32) -> i32;
    fn ScrollDC(dc: Handle, dx: i32, dy: i32, area: *const Rect, clip: *const Rect, region: Handle, lost: *mut Rect) -> i32;
}

/// Counts what is drawn and draws nothing: calls and pixels of fills, patterns, letters, and the rest.
struct Count {
    all: Rect,
    clip: Rect,
    kinds: [(u64, u64); 4],
}

impl Count {
    fn add(&mut self, kind: usize, r: Rect) {
        let r = shape::intersect(r, self.clip);
        if !shape::is_empty(r) {
            self.kinds[kind].0 += 1;
            self.kinds[kind].1 += area(r);
        }
    }
}

impl Target for Count {
    fn bounds(&self) -> Rect {
        self.all
    }
    fn clip(&self) -> Rect {
        self.clip
    }
    fn set_clip(&mut self, clip: Rect) {
        self.clip = shape::intersect(clip, self.all);
    }
    fn fill(&mut self, r: Rect, _: Rgb) {
        self.add(0, r);
    }
    fn pattern(&mut self, r: Rect, _: &Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {
        self.add(1, r);
    }
    fn invert(&mut self, r: Rect) {
        self.add(3, r);
    }
    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, _: Rgb) {
        self.add(2, [x, y, x + mask.width, y + mask.height]);
    }
    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.add(3, [x, y, x + image.width, y + image.height]);
    }
    fn gradient(&mut self, r: Rect, _: Rgb, _: Rgb, _: Axis) {
        self.add(3, r);
    }
}

/// Draws all but the large fills after the first one: what a list would cost if its background was painted once.
struct Once<'a> {
    target: &'a mut dyn Target,
    large: u32,
}

impl Target for Once<'_> {
    fn bounds(&self) -> Rect {
        self.target.bounds()
    }
    fn clip(&self) -> Rect {
        self.target.clip()
    }
    fn set_clip(&mut self, clip: Rect) {
        self.target.set_clip(clip);
    }
    fn fill(&mut self, r: Rect, color: Rgb) {
        if area(r) > 100_000 {
            self.large += 1;
            if self.large > 1 {
                return;
            }
        }
        self.target.fill(r, color);
    }
    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fore: Rgb, back: Option<Rgb>) {
        self.target.pattern(r, pattern, origin, fore, back);
    }
    fn invert(&mut self, r: Rect) {
        self.target.invert(r);
    }
    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask(x, y, mask, color);
    }
    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.target.image(x, y, image);
    }
    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.target.gradient(r, from, to, axis);
    }
}

/// Bytes of a strip, as in `uui-platform-win32`.
const STRIP: usize = 256 * 1024;

/// Copies parts of an image to the window in strips of [`STRIP`], of at most `most` rows;
/// tells how many calls that is.
fn copies(dc: Handle, pixels: &[u32], parts: &[Rect], most: i32) -> u32 {
    let mut calls = 0;
    for r in parts {
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let rows = if most == i32::MAX { h } else { ((STRIP / 4) as i32 / w).clamp(1, most) };
        for y in (0..h).step_by(rows as usize) {
            let n = rows.min(h - y);
            assert!(pixels.len() >= (w * n) as usize);
            // SAFETY: the pixels are as many as told.
            unsafe { SetDIBitsToDevice(dc, r[0], r[1] + y, w as u32, n as u32, 0, 0, 0, n as u32, pixels.as_ptr(), &Info::new(w, n), 0) };
            calls += 1;
        }
    }
    // SAFETY: waits for what was drawn.
    unsafe { GdiFlush() };
    calls
}

/// Gives a theme by its name.
pub type Styles = fn(&str) -> (Box<dyn Style>, Box<dyn Style>);

struct Ours {
    styles: Styles,
    theme: String,
    /// The popups go to windows of their own, as in a form of another toolkit.
    child: bool,
    /// Heights of the rows of a list, a table and a tree, instead of those of the theme.
    rows: Option<[i32; 3]>,
    at: Places,
    main: Handle,
    hwnd: Handle,
    screen: Screen,
    bands: Bands,
}

/// 50 controls and the two frames around some of them.
fn form(ui: &mut Ui) -> Places {
    let mut at = Places::default();
    let root = ui.root();
    let page = ui.add(root, Flex::column().pad(12).gap(12));
    let top = ui.add(page, Flex::row().gap(24).align(uui_core::Align::Start));
    for column in 0..2 {
        let column_at = ui.add(top, Flex::column().gap(8));
        for i in 0..5 {
            let row = ui.add(column_at, Flex::row().gap(8));
            let text = format!("Name {}", column * 5 + i + 1);
            let label = ui.add(row, Label::new(&text));
            let value = format!("Value {}", column * 5 + i + 1);
            let field = ui.add(row, TextField::new("").named(&text).text(&value).width(130));
            at.all.push(("label", label, text));
            at.all.push(("field", field, value));
            at.field.get_or_insert(field);
        }
    }
    let group = ui.add(top, GroupBox::new("Options"));
    at.all.push(("group", group, "Options".into()));
    for i in 0..8 {
        let text = format!("Option {}", i + 1);
        let check = ui.add(group, CheckBox::new(&text).checked(i % 2 == 0));
        at.all.push(("check", check, text));
        at.check.get_or_insert(check);
    }
    let group = ui.add(top, GroupBox::new("Mode"));
    at.all.push(("group", group, "Mode".into()));
    for g in 0..2 {
        let names: Vec<String> = (0..3).map(|i| format!("Mode {}", g * 3 + i + 1)).collect();
        let radios = ui.add(group, RadioGroup::new("Mode", &names.iter().map(String::as_str).collect::<Vec<_>>()).selected(g));
        at.all.push(("radio", radios, names.join("|")));
    }
    let row = ui.add(page, Flex::row().gap(12));
    for i in 0..4 {
        let combo = ui.add(row, Select::new("", CITIES).named("City").selected(i).width(180));
        at.all.push(("combo", combo, i.to_string()));
        at.combo.get_or_insert(combo);
    }
    let row = ui.add(page, Flex::row().gap(24));
    for i in 0..2 {
        let bar = ui.add(row, Progress::bar("Copying").value(300 + i * 200).length(380));
        at.all.push(("progress", bar, (300 + i * 200).to_string()));
        at.bar.get_or_insert(bar);
    }
    let row = ui.add(page, Flex::row().gap(8));
    for i in 0..8 {
        let text = format!("Button {}", i + 1);
        let button = ui.add(row, Button::new(&text));
        at.all.push(("button", button, text));
        at.button.get_or_insert(button);
    }
    at
}

impl Ours {
    fn build(&self, what: Screen) -> (Ui, Places) {
        let (style, frame) = (self.styles)(&self.theme);
        let mut ui = Ui::new(Env::new(style, frame, Box::<uui_text_gdi::Gdi>::default()), Flex::column());
        // the end of each change, painted once
        ui.set_motion(Motion::Off);
        if let Some(rows) = self.rows.filter(|_| what != Screen::Form) {
            // a row is never lower than a line of its text
            for (name, v) in [("uui.size.row", rows[0]), ("uui.size.table-row", rows[1]), ("uui.size.tree-row", rows[2]), ("uui.text.body.line", rows[0].min(rows[2]))] {
                assert!(ui.set_token(name, Some(Value::Px(v))), "{name}");
            }
        }
        let mut at = Places::default();
        let root = ui.root();
        let one = match what {
            Screen::Form => {
                at = form(&mut ui);
                return (ui, at);
            }
            Screen::List => ui.add(root, List::new((0..ROWS).map(|i| uui_controls::ListItem::new(&common::row(i)))).selected(3)),
            Screen::Table => {
                let columns = COLUMNS.iter().map(|(name, width)| Column::new(name, *width)).collect();
                let table = (0..ROWS).fold(Table::new(columns), |t, i| t.row((0..COLUMNS.len()).map(|c| common::cell(i, c))));
                let table = ui.add(root, table);
                ui.get_mut::<Table>(table).expect("a table").select(&[3]);
                table
            }
            Screen::Tree => {
                let children = ROWS / ROOTS;
                let nodes = (0..ROOTS).map(|r| {
                    let first = r * children;
                    let node = TreeNode::new(first as u32, &common::row(first)).expanded(true);
                    (1..children).fold(node, |n, i| n.child(TreeNode::new((first + i) as u32, &common::row(first + i))))
                });
                ui.add(root, Tree::new(nodes.collect()).selected(3))
            }
        };
        ui.set_grow(one, 1);
        at.all.push(("one", one, String::new()));
        (ui, at)
    }

    fn surface(&self) -> Surface {
        SURFACE.with_borrow(|s| s.clone()).expect("an open window")
    }

    fn send(&self, message: u32, w: usize, x: i32, y: i32) {
        // SAFETY: a message to our window.
        unsafe { SendMessageW(self.hwnd, message, w, ((y << 16) | (x & 0xFFFF)) as isize) };
    }

    fn rect(&self, id: Option<NodeId>) -> Rect {
        self.surface().read(|c| c.ui().rect(id.expect("a place"))).expect("a tree")
    }

    fn centre(&self, id: Option<NodeId>) -> (i32, i32) {
        let r = self.rect(id);
        // near the start: a check box may be wider than its text
        (r[0] + 8.min((r[2] - r[0]) / 2), (r[1] + r[3]) / 2)
    }

    /// Where the popup is, in the window.
    fn list(&self) -> Option<Rect> {
        let combo = self.at.combo?;
        self.surface().read(|c| c.ui().owned_layer(combo).map(|root| c.ui().rect(root))).flatten()
    }

    /// Three rows.
    fn notch(&self, i: usize) -> i32 {
        let size = if self.screen == Screen::Tree { Size::TreeRow } else if self.screen == Screen::Table { Size::TableRow } else { Size::Row };
        let rows = self.surface().read(|c| 3 * c.ui().env.row(size, TextRole::Body)).expect("a tree");
        if i % 40 < 20 { rows } else { -rows }
    }

    /// One change of the tree, without the window: for the count.
    fn change(&self, ui: &mut Ui, act: Act, i: usize) {
        let click = |ui: &mut Ui, id: Option<NodeId>, down: bool, up: bool| {
            let (x, y) = self.centre(id);
            if down {
                ui.pointer_down(x, y, 1, uui_core::Button::Main, Default::default());
            }
            if up {
                ui.pointer_up(x, y);
            }
        };
        match act {
            Act::Press => click(ui, self.at.button, true, false),
            Act::Release => click(ui, self.at.button, false, true),
            Act::Toggle => click(ui, self.at.check, true, true),
            Act::Open | Act::Show => click(ui, self.at.combo, true, true),
            Act::Type => _ = ui.type_char(letter(i)),
            Act::Progress => ui.get_mut::<Progress>(self.at.bar.expect("a bar")).expect("a bar").set_value(Some(level(i))),
            Act::Whole => ui.relayout(),
            _ => {}
        }
    }
}

fn letter(i: usize) -> char {
    (b'a' + (i % 26) as u8) as char
}

fn level(i: usize) -> u16 {
    if i.is_multiple_of(2) { 700 } else { 300 }
}

fn area(r: Rect) -> u64 {
    ((r[2] - r[0]).max(0) as u64) * ((r[3] - r[1]).max(0) as u64)
}

impl common::Side for Ours {
    fn open(&mut self, what: Screen) -> Handle {
        let size = what.size();
        self.screen = what;
        self.main = common::window("UuiBenchOurs", procedure, size, 0);
        self.hwnd = self.main;
        if self.child {
            let name = sys::wide("UuiBenchOurs");
            // SAFETY: a window inside ours, of the class just made. WS_CHILD | WS_VISIBLE
            self.hwnd = unsafe { sys::CreateWindowExW(0, name.as_ptr(), std::ptr::null(), 0x5000_0000, 0, 0, size.0, size.1, self.main, 0, sys::module(), std::ptr::null()) };
        }
        let (ui, at) = self.build(what);
        self.at = at;
        let surface = Surface::attach(self.hwnd, Box::new(Content1(ui)), Options { quiet: true, child: self.child, scale: Some(Scale::ONE), ..Options::default() });
        SURFACE.set(Some(surface));
        // SAFETY: our window; `SW_SHOWNOACTIVATE`.
        unsafe { ShowWindow(self.main, 4) };
        if what != Screen::Form {
            self.surface().pretend_focus();
        }
        self.main
    }

    fn close(&mut self) {
        self.surface().detach();
        SURFACE.set(None);
        // SAFETY: ours.
        unsafe { DestroyWindow(self.main) };
    }

    fn before(&mut self, act: Act, i: usize) {
        let open = self.list().is_some();
        if open && matches!(act, Act::Open | Act::Show) {
            // Escape
            self.send(0x100, 0x1B, 0, 0);
        }
        match act {
            Act::Press if i > 0 => {
                let (x, y) = self.centre(self.at.button);
                self.send(0x202, 0, x, y);
            }
            Act::Release => {
                let (x, y) = self.centre(self.at.button);
                self.send(0x201, 1, x, y);
            }
            Act::Type => {
                self.surface().pretend_focus();
                if i.is_multiple_of(12) {
                    let field = self.at.field;
                    self.surface().input(|c| {
                        c.ui().focus_on(field);
                        c.ui().get_mut::<TextField>(field.expect("a field")).expect("a field").set_text("Va");
                        c.ui().key(uui_core::Key::End, Default::default());
                    });
                }
            }
            _ => {}
        }
    }

    fn act(&mut self, act: Act, i: usize) {
        match act {
            Act::Nothing => {}
            Act::Whole => unsafe {
                // SAFETY: our window. RDW_INVALIDATE | RDW_ERASE | RDW_FRAME | RDW_ALLCHILDREN
                sys::RedrawWindow(self.main, std::ptr::null(), 0, 0x485);
            },
            Act::Press | Act::Release => {
                let (x, y) = self.centre(self.at.button);
                if act == Act::Press { self.send(0x201, 1, x, y) } else { self.send(0x202, 0, x, y) }
            }
            Act::Toggle | Act::Open | Act::Show => {
                let (x, y) = self.centre(if act == Act::Toggle { self.at.check } else { self.at.combo });
                self.send(0x201, 1, x, y);
                self.send(0x202, 0, x, y);
            }
            Act::Type => self.send(0x102, letter(i) as usize, 0, 0),
            Act::Progress => {
                let bar = self.at.bar.expect("a bar");
                self.surface().input(|c| c.ui().get_mut::<Progress>(bar).expect("a bar").set_value(Some(level(i))));
            }
            Act::Wheel => {
                let (x, y) = common::away();
                // 60 pixels for a turn of 120
                self.send(0x20A, ((-self.notch(i) * 2) as usize & 0xFFFF) << 16, x + 100, y + 200);
            }
        }
    }

    fn print(&mut self, act: Act, dc: Handle) {
        let r = self.place(act);
        let surface = self.surface();
        let bands = &mut self.bands;
        surface.read(|c| {
            let back = c.background();
            let ui = c.ui();
            bands.paint(
                (r[2] - r[0], r[3] - r[1]),
                &[[0, 0, r[2] - r[0], r[3] - r[1]]],
                back,
                |t| ui.paint(&mut Offset { target: t, x: r[0], y: r[1] }),
                |b, pixels, _| {
                    let (w, h) = (b[2] - b[0], b[3] - b[1]);
                    // SAFETY: the rows given are inside `pixels`.
                    unsafe { SetDIBitsToDevice(dc, b[0], b[1], w as u32, h as u32, 0, 0, 0, h as u32, pixels.as_ptr(), &Info::new(w, h), 0) };
                },
            );
        });
    }

    fn part(&mut self, act: Act) -> (i32, i32) {
        if act == Act::Open {
            self.act(act, 0);
        }
        let r = self.place(act);
        (r[2] - r[0], r[3] - r[1])
    }

    /// The same change in a tree without a window, that tells what it has to paint.
    fn asked(&mut self, act: Act, i: usize) -> Option<(u64, u64)> {
        let (mut ui, at) = self.build(self.screen);
        let mine = std::mem::replace(&mut self.at, at);
        let (w, h) = self.screen.size();
        ui.resize(w, h);
        let (mut slides, mut damage) = (Vec::<Slide>::new(), Vec::new());
        if act == Act::Release {
            self.change(&mut ui, Act::Press, i);
        }
        if act == Act::Type {
            ui.focus_on(self.at.field);
        }
        ui.take_slides(1, &mut slides, &mut damage);
        ui.paint(&mut uui_render_soft::Pixels::new(&mut vec![0; (w * h) as usize], w, h));
        if act == Act::Wheel {
            ui.wheel(100, 200, self.notch(0));
        } else {
            self.change(&mut ui, act, i);
        }
        ui.take_slides(1, &mut slides, &mut damage);
        self.at = mine;
        Some((damage.iter().map(|r| area(*r)).sum(), slides.iter().map(|s| area(s.from())).sum()))
    }
}

impl Ours {
    fn place(&self, act: Act) -> Rect {
        match act {
            Act::Press => self.rect(self.at.button),
            Act::Toggle => self.rect(self.at.check),
            Act::Type => self.rect(self.at.field),
            Act::Progress => self.rect(self.at.bar),
            Act::Open | Act::Show => self.list().expect("an open list"),
            _ => {
                let (w, h) = self.screen.size();
                [0, 0, w, h]
            }
        }
    }

    /// Where the time of a paint goes: the tree, the pixels and the copy; and what a step of the wheel moves.
    fn split(&mut self) {
        use common::Side;
        let take = |name: &str, f: &mut dyn FnMut()| {
            let mut all: Vec<f64> = (0..300)
                .map(|_| {
                    let t = std::time::Instant::now();
                    f();
                    t.elapsed().as_secs_f64() * 1e6
                })
                .collect();
            print!("  {name} {:.1}", common::middle(&mut all, 50));
        };
        self.popup(&take);
        for (what, act) in [(Screen::Form, Act::Whole), (Screen::Form, Act::Press), (Screen::List, Act::Whole), (Screen::Table, Act::Whole), (Screen::Tree, Act::Whole)] {
            let main = self.open(what);
            common::finish(main, false);
            let r = self.place(act);
            let size = (r[2] - r[0], r[3] - r[1]);
            let all = [0, 0, size.0, size.1];
            let surface = self.surface();
            print!("{what:?} {act:?}: us:");
            surface.read(|c| {
                let back = c.background();
                let ui = c.ui();
                let mut kinds = [(0, 0); 4];
                take("tree", &mut || {
                    let mut count = Count { all, clip: all, kinds: [(0, 0); 4] };
                    ui.paint(&mut Offset { target: &mut count, x: r[0], y: r[1] });
                    kinds = count.kinds;
                });
                take("tree and pixels", &mut || self.bands.paint(size, &[all], back, |t| ui.paint(&mut Offset { target: t, x: r[0], y: r[1] }), |_, pixels, _| _ = std::hint::black_box(pixels)));
                if what != Screen::Form {
                    take("the same with one background", &mut || self.bands.paint(size, &[all], back, |t| ui.paint(&mut Once { target: t, large: 0 }), |_, pixels, _| _ = std::hint::black_box(pixels)));
                }
                print!("  fills, patterns, letters, others (calls, pixels): {kinds:?}");
            });
            // SAFETY: the DC of our window, given back; the pixels are as many as told.
            unsafe {
                let dc = sys::GetDC(self.hwnd);
                let pixels = vec![0u32; 64 * 256];
                take("copy of 256 x 64", &mut || _ = copies(dc, &pixels, &[[0, 0, 256, 64]], 64));
                take("copy of 16 x 16", &mut || _ = copies(dc, &pixels, &[[0, 0, 16, 16]], 64));
                if act == Act::Whole {
                    let part = [2, 2, size.0 - 20, size.1 - 2];
                    let mut lost = [0; 4];
                    take("ScrollDC", &mut || {
                        ScrollDC(dc, 0, -51, &part, &part, 0, &mut lost);
                        GdiFlush();
                    });
                }
                sys::ReleaseDC(self.hwnd, dc);
            }
            if what != Screen::Form {
                self.step(size, &take);
            }
            println!();
            self.close();
        }
    }

    /// The list of a combo box in a window of its own, in pieces.
    fn popup(&mut self, take: &dyn Fn(&str, &mut dyn FnMut())) {
        use common::Side;
        let main = self.open(Screen::Form);
        common::finish(main, false);
        let size = self.part(Act::Open);
        let mut image = common::Image::new(size);
        print!("a list of {size:?} in a window of its own: us:");
        take("painted once", &mut || self.print(Act::Open, image.dc));
        let (x, y) = common::away();
        let mut times = [Vec::new(), Vec::new(), Vec::new()];
        for _ in 0..100 {
            let mut lap = std::time::Instant::now();
            let mut end = |i: usize| {
                times[i].push(lap.elapsed().as_secs_f64() * 1e6);
                lap = std::time::Instant::now();
            };
            let name = sys::wide("UuiBenchOurs");
            // SAFETY: a window of the class of ours, made and gone here, off every screen, never active.
            unsafe {
                // WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED, WS_POPUP
                let hwnd = sys::CreateWindowExW(0x0808_0080, name.as_ptr(), std::ptr::null(), 0x8000_0000, x, y, size.0, size.1, self.main, 0, sys::module(), std::ptr::null());
                end(0);
                // AC_SRC_ALPHA, opaque; ULW_ALPHA
                assert_ne!(UpdateLayeredWindow(hwnd, 0, &[x, y], &[size.0, size.1], image.dc, &[0, 0], 0, &0x01FF_0000, 2), 0);
                ShowWindow(hwnd, 4);
                GdiFlush();
                end(1);
                DestroyWindow(hwnd);
                end(2);
            }
        }
        for (name, all) in ["the window made", "given its image and shown", "gone"].iter().zip(&mut times) {
            print!("  {name} {:.1}", common::middle(all, 50));
        }
        println!();
        image.pixels();
        self.close();
    }

    /// A step of the wheel in pieces: in the surface, and the same in a tree without a window.
    fn step(&mut self, size: (i32, i32), take: &dyn Fn(&str, &mut dyn FnMut())) {
        use common::Side;
        let mut i = 0;
        take("step in the window", &mut || {
            self.act(Act::Wheel, i);
            common::finish(self.main, false);
            i += 1;
        });
        let up = self.notch(0);
        let (mut ui, _) = self.build(self.screen);
        ui.resize(size.0, size.1);
        let (mut slides, mut damage) = (Vec::<Slide>::new(), Vec::new());
        let mut turn = |ui: &mut Ui, i: &mut i32| {
            ui.wheel(100, 200, if *i % 40 < 20 { up } else { -up });
            *i += 1;
            ui.take_slides(1, &mut slides, &mut damage);
            damage.clone()
        };
        let mut i = 0;
        turn(&mut ui, &mut i);
        take("the tree of it", &mut || _ = turn(&mut ui, &mut i));
        take("and its pixels", &mut || {
            let damage = turn(&mut ui, &mut i);
            self.bands.paint(size, &damage, 0, |t| ui.paint(t), |_, pixels, _| _ = std::hint::black_box(pixels));
        });
        let mut access = 0;
        take("the tree told to assistive technology", &mut || access = ui.access().len());
        let damage = turn(&mut ui, &mut i);
        print!(" ({access} nodes) damage {damage:?}");
        let surface = self.surface();
        take("an input that changes nothing", &mut || _ = surface.input(|_| {}));
        // SAFETY: the DC of our window, given back; the pixels are as many as told.
        unsafe {
            let dc = sys::GetDC(self.hwnd);
            let pixels = vec![0u32; (size.0 * size.1) as usize];
            let mut calls = 0;
            take("the copies of it", &mut || calls = copies(dc, &pixels, &damage, Bands::<u32>::ROWS));
            print!(" ({calls} calls)");
            take("one copy a rectangle", &mut || calls = copies(dc, &pixels, &damage, i32::MAX));
            print!(" ({calls} calls)");
            // the rows that came in, and the part of the scroll bar where the thumb was and is
            let came = [[2, size.1 - 2 - up, size.0 - 18, size.1 - 2], [size.0 - 18, 16, size.0 - 2, 76]];
            take("copies of only what came in", &mut || calls = copies(dc, &pixels, &came, Bands::<u32>::ROWS));
            print!(" ({calls} calls)");
            sys::ReleaseDC(self.hwnd, dc);
        }
    }

    /// Tells the native side where everything is.
    fn layout(&self) {
        let (mut ui, at) = self.build(Screen::Form);
        ui.resize(common::FORM.0, common::FORM.1);
        let text = ui.env.style.text(TextRole::Body);
        println!("look\t{}\t{}\t{}\t{}\t{}\t{}", text.faces[0], text.size, u8::from(text.smooth), ui.env.row(Size::Row, TextRole::Body), ui.env.row(Size::TreeRow, TextRole::Body), ui.env.row(Size::MenuItem, TextRole::Menu));
        let nodes = ui.access();
        let tell = |kind: &str, r: Rect, text: &str| println!("{kind}\t{}\t{}\t{}\t{}\t{text}", r[0], r[1], r[2], r[3]);
        for (kind, id, text) in &at.all {
            let r = ui.rect(*id);
            match *kind {
                "radio" => {
                    for (n, text) in nodes.iter().filter(|n| n.id == *id && n.item.is_some()).zip(text.split('|')) {
                        tell(kind, n.rect, text);
                    }
                }
                "field" => tell(kind, ui.get::<TextField>(*id).expect("a field").box_rect(&ui.env, r), text),
                kind => tell(kind, r, text),
            }
        }
    }
}

/// `THEME [child] [rows=N,N,N] [pictures=FOLDER] WAY...`, `layout THEME`, or `THEME split`.
pub fn main(styles: Styles) {
    common::settle();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let layout = args.first() == Some(&"layout");
    let theme = args[usize::from(layout)].to_owned();
    let rows = args.iter().find_map(|a| a.strip_prefix("rows=")).map(|r| {
        let mut r = r.split(',').map(|n| n.parse().expect("a height"));
        [0; 3].map(|_| r.next().expect("three heights"))
    });
    let mut ours = Ours { styles, theme, child: args.contains(&"child"), rows, at: Places::default(), main: 0, hwnd: 0, screen: Screen::Form, bands: Bands::with(Bands::<u32>::ROWS, STRIP) };
    if layout {
        return ours.layout();
    }
    if args.contains(&"split") {
        return ours.split();
    }
    let pictures = args.iter().find_map(|a| a.strip_prefix("pictures="));
    let ways: Vec<&str> = args.iter().copied().filter(|a| ["window", "fence", "memory", "start"].contains(a)).collect();
    common::main(&mut ours, &ways, pictures);
}
