// SPDX-License-Identifier: MPL-2.0

//! Measures the engine without a window.
//!
//!   uui-bench time [WAY...] [THEME...]    times, pixels written and memory of
//!                                         a dialog, and of a turn of the wheel in
//!                                         each component that scrolls
//!   uui-bench hash FILE [WAY...]          a hash of the pixels of every example,
//!                                         in every theme, after the same input
//!
//! With `rtl` the window goes from right to left, and `hash` has the examples in Hebrew and Arabic too; with `arabic`
//! the texts of `time` are in Arabic, of about the same length. With `web`, `time` measures the text engine of the page, whose
//! glyphs are blocks out of a browser.
//!
//! What scrolls is moved on the screen, as a window can; with `paints` it is all painted.
//!
//! `WAY` is how a window is painted: `whole` (a buffer of the window is kept),
//! `bands` (strips) or `walk` (strips, with the tree gone through for each);
//! `32`, `canvas` or `565` is the format of the pixels; `rows=N` and `kb=N` limit
//! a strip. Without it, `bands 32`. The hashes of every way are the same in a
//! format, and those of `32` and `canvas` are the same.
//!
//! `hash` uses synthetic glyphs, so its file is the same on every machine: two
//! versions of the engine draw the same when their files are the same.
//! `time` uses the text of the system on Windows. The cost of a machine with a
//! slow memory follows the pixels written and copied more than the time shown
//! here, so both are told.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

use uui_controls::{Button, CheckBox, Icon, Label, ListItem, Switch};
use uui_core::{Button as Pointer, ColorRole, Env, Flex, Key, Mods, NodeId, Rect, Scale, Scroll, Ui, Widget};
use uui_docs::{Choice, EXAMPLES, THEMES, make};
use uui_inputs::{TextArea, TextField};
use uui_lists::{Column, List, Table, Tree, TreeNode};
use uui_navigation::{NavItem, SideBar};
use uui_render_soft::{Bands, Pixel, Rgb565, Rgba};
use uui_text::TextEngine;

mod host;
use host::{Host, Way};

/// Counts what is asked of the system.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to `System` as it came.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        let live = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
        PEAK.fetch_max(live, Relaxed);
        // SAFETY: as asked.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        // SAFETY: as asked.
        unsafe { System.dealloc(p, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// How the windows of a run are painted.
#[derive(Clone, Copy)]
struct Options {
    way: Way,
    strip: (i32, usize),
    /// With less motion: only what stays is seen.
    still: bool,
    /// The host cannot move pixels.
    paints: bool,
    /// From right to left.
    rtl: bool,
    /// `time` with the text engine of the page, whose glyphs are blocks here.
    web: bool,
    /// The texts of `time`.
    words: &'static Words,
}

/// Texts of the same screen in two languages; numbers go after them.
struct Words {
    setting: &'static str,
    name: &'static str,
    value: &'static str,
    enabled: &'static str,
    always: &'static str,
    change: &'static str,
    /// Of the list, the table, the tree and the side bar.
    rows: [&'static str; 5],
    line: [&'static str; 2],
}

const ENGLISH: Words = Words { setting: "Setting", name: "Name", value: "Value", enabled: "Enabled", always: "Always", change: "Change", rows: ["Row number", "Column", "Cell", "Node number", "Place number"], line: ["Line number", " of a text that is there to be scrolled"] };
const ARABIC: Words = Words { setting: "إعداد", name: "الاسم", value: "قيمة", enabled: "مفعل", always: "دائما", change: "تغيير", rows: ["صف رقم", "عمود", "خلية", "عقدة رقم", "مكان رقم"], line: ["السطر رقم", " من نص موجود هنا ليمرر إلى أعلى وأسفل"] };

impl Options {
    fn host<P: Pixel>(self, width: i32, height: i32) -> Host<P> {
        let mut host = Host::new(width, height, self.way, self.strip);
        host.paints = self.paints;
        host
    }
}

fn main() {
    let mut options = Options { way: Way::Bands, strip: (Bands::<u32>::ROWS, Bands::<u32>::BYTES), still: false, paints: false, rtl: false, web: false, words: &ENGLISH };
    let mut format = "32".to_owned();
    let mut rest = Vec::new();
    for arg in std::env::args().skip(1) {
        match (arg.as_str(), arg.split_once('=')) {
            ("still", _) => options.still = true,
            ("paints", _) => options.paints = true,
            ("rtl", _) => options.rtl = true,
            ("web", _) => options.web = true,
            ("arabic", _) => (options.rtl, options.words) = (true, &ARABIC),
            ("whole", _) => options.way = Way::Whole,
            ("walk", _) => options.way = Way::Walk,
            ("bands", _) => options.way = Way::Bands,
            ("32" | "canvas" | "565", _) => format = arg,
            (_, Some(("rows", n))) => options.strip.0 = n.parse().expect("a number"),
            (_, Some(("kb", n))) => options.strip.1 = n.parse::<usize>().expect("a number") * 1024,
            _ => rest.push(arg),
        }
    }
    match format.as_str() {
        "32" => run::<u32>(options, &rest),
        "canvas" => run::<Rgba>(options, &rest),
        _ => run::<Rgb565>(options, &rest),
    }
}

fn run<P: Pixel>(options: Options, args: &[String]) {
    match args.first().map(String::as_str) {
        Some("hash") => hash::<P>(options, args.get(1).map_or("hash.txt", String::as_str)),
        Some("time") => {
            let all = ["w9x", "xp-like-era", "w10", "material"].map(String::from);
            time::<P>(options, if args.len() > 1 { &args[1..] } else { &all[..] });
        }
        _ => eprintln!("uui-bench time [WAY...] [THEME...] | uui-bench hash FILE [WAY...] [still]; both take rtl, and time arabic and web"),
    }
}

// ----- hash -----

const FRAMES: [u32; 8] = [0, 30, 90, 160, 300, 520, 800, 1400];

/// The pixels after each step of the same input, in one number each.
fn walk<P: Pixel>(options: Options, example: usize, theme: usize, dark: bool, scale: Scale) -> String {
    let choice = Choice { style: theme, frame: theme, dark, scale, rtl: options.rtl, ..Choice::default() };
    let (style, frame) = make(&choice);
    let e = &EXAMPLES[example];
    let mut ui = Ui::new(Env::new(style, frame, Box::<uui_text_web::WebText>::default()), Flex::column().pad(16).gap(12));
    let root = ui.root();
    let mut handler = (e.build)(&mut ui, root);
    ui.set_system_motion(!options.still);
    ui.set_host_direction(options.rtl);
    ui.set_scale(scale);
    let (w, h) = (scale.px(e.size.0.min(720)), scale.px(if e.size.1 == 0 { 420 } else { e.size.1 }));
    ui.resize(w, h);
    let mut host = options.host::<P>(w, h);
    let mut line = format!("{} {}{} {}", e.id, THEMES[theme].id, if dark { " dark" } else { "" }, scale.px(100));
    let mut clock = 0;
    let mut step = |ui: &mut Ui, host: &mut Host<P>| {
        while let Some(event) = ui.poll() {
            handler(ui, event);
        }
        clock += 16;
        ui.tick(clock);
        host.present(ui);
        _ = write!(line, " {:016x}", fnv(host.screen()));
    };
    step(&mut ui, &mut host);
    // the pointer over a grid, with presses in some places
    for (i, (x, y)) in (0..7).flat_map(|y| (0..6).map(move |x| (x, y))).enumerate() {
        let (x, y) = (w * (2 * x + 1) / 12, h * (2 * y + 1) / 14);
        ui.pointer_move(x, y);
        if i % 3 == 0 {
            ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
            step(&mut ui, &mut host);
            ui.pointer_up(x, y);
        }
        if i % 2 == 0 {
            step(&mut ui, &mut host);
        }
    }
    ui.key(Key::Escape, Mods::default());
    for i in 0..6 {
        ui.tab(false);
        ui.key([Key::Down, Key::Space, Key::Right][i % 3], Mods::default());
        ui.type_char('a');
        step(&mut ui, &mut host);
    }
    ui.wheel(w / 2, h / 2, 60);
    step(&mut ui, &mut host);
    for ms in FRAMES {
        ui.tick(2000 + ms);
        host.present(&mut ui);
    }
    step(&mut ui, &mut host);
    // the partial paints left the same as painting it all
    let kept = fnv(host.screen());
    ui.relayout();
    host.present(&mut ui);
    if fnv(host.screen()) != kept {
        line.push_str(" partial-differs");
    }
    line
}

fn fnv(pixels: impl Iterator<Item = u32>) -> u64 {
    pixels.fold(0xCBF2_9CE4_8422_2325, |h, p| (h ^ u64::from(p)).wrapping_mul(0x0100_0000_01B3))
}

fn hash<P: Pixel>(options: Options, file: &str) {
    let mut jobs = Vec::new();
    // without `rtl` the file is that of before there was any
    for example in (0..EXAMPLES.len()).filter(|e| options.rtl || EXAMPLES[*e].area != "Right to left") {
        for (theme, info) in THEMES.iter().enumerate() {
            for dark in [false, true] {
                for scale in [Scale::ONE, Scale::ratio(3, 2)] {
                    if !dark || info.dark {
                        jobs.push((example, theme, dark, scale));
                    }
                }
            }
        }
    }
    let next = AtomicUsize::new(0);
    // half of the machine is left to the others
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).max(1);
    let mut lines: Vec<(usize, String)> = std::thread::scope(|s| {
        let work = || {
            let mut mine = Vec::new();
            while let Some((e, t, d, scale)) = jobs.get(next.fetch_add(1, Relaxed)).copied() {
                mine.push(((e * 1000 + t) * 4 + usize::from(d) * 2 + usize::from(scale != Scale::ONE), walk::<P>(options, e, t, d, scale)));
            }
            mine
        };
        let threads: Vec<_> = (0..workers).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().expect("a worker")).collect()
    });
    lines.sort();
    let text: String = lines.iter().map(|(_, l)| format!("{l}\n")).collect();
    std::fs::write(file, &text).expect("the file");
    println!("{} lines, {} with a partial paint that differs", lines.len(), text.matches("partial-differs").count());
}

// ----- time -----

fn text(options: Options) -> Box<dyn TextEngine> {
    #[cfg(windows)]
    if !options.web {
        return Box::<uui_text_gdi::Gdi>::default();
    }
    _ = options;
    Box::<uui_text_web::WebText>::default()
}

struct Dialog {
    ui: Ui,
    boxes: Vec<NodeId>,
    field: NodeId,
    /// The first row.
    row: NodeId,
}

/// A text with its number, in one allocation.
fn numbered(text: &str, i: usize) -> String {
    let mut out = String::with_capacity(32);
    _ = write!(out, "{text} {i}");
    out
}

/// A window of 800 × 600 with `n` controls in rows, in a scrolling area.
fn dialog(theme: usize, n: usize, options: Options) -> Dialog {
    let words = options.words;
    let choice = Choice { style: theme, frame: theme, ..Choice::default() };
    let (style, frame) = make(&choice);
    let mut ui = Ui::new(Env::new(style, frame, text(options)), Flex::column());
    let root = ui.root();
    let scroll = ui.add(root, Scroll::new());
    ui.set_grow(scroll, 1);
    let page = ui.add(scroll, Flex::column().pad(12).gap(8));
    let (mut boxes, mut field, mut first) = (Vec::new(), None, None);
    for i in 0..n.div_ceil(5) {
        let row = ui.add(page, Flex::row().gap(12));
        first.get_or_insert(row);
        ui.add(row, Label::new(&numbered(words.setting, i)));
        let f = ui.add(row, TextField::new(words.name).text(&numbered(words.value, i)).width(180));
        field.get_or_insert(f);
        boxes.push(ui.add(row, CheckBox::new(words.enabled).checked(i % 2 == 0)));
        ui.add(row, Switch::new(words.always));
        ui.add(row, Button::new(words.change));
    }
    ui.set_host_direction(options.rtl);
    ui.set_system_motion(!options.still);
    ui.resize(800, 600);
    Dialog { ui, boxes, field: field.expect("a field"), row: first.expect("a row") }
}

/// The same window with nothing but one component, that scrolls.
fn alone(theme: usize, what: impl Widget, options: Options) -> Dialog {
    let (style, frame) = make(&Choice { style: theme, frame: theme, ..Choice::default() });
    let mut ui = Ui::new(Env::new(style, frame, text(options)), Flex::column());
    let root = ui.root();
    let row = ui.add(root, what);
    ui.set_grow(row, 1);
    ui.set_system_motion(!options.still);
    ui.set_host_direction(options.rtl);
    ui.resize(800, 600);
    Dialog { ui, boxes: Vec::new(), field: row, row }
}

/// Each component that paints its own rows, with `n` of them.
fn components(theme: usize, n: usize, options: Options) -> [(&'static str, Dialog); 5] {
    let Words { rows: [row, column, cell, node, place], line, .. } = options.words;
    let list = List::new((0..n).map(|i| ListItem::new(&format!("{row} {i}")))).selected(3);
    let columns = (0..4).map(|c| Column::new(&format!("{column} {c}"), 180)).collect();
    let table = (0..n).fold(Table::new(columns), |t, i| t.row((0..4).map(|c| format!("{cell} {i} {c}"))));
    let tree = Tree::new((0..n as u32).map(|i| TreeNode::new(i, &format!("{node} {i}"))).collect());
    let bar = SideBar::new("Places", (0..n).map(|i| NavItem::new(Icon::Folder, &format!("{place} {i}"))).collect()).expanded();
    let story: String = (0..n).map(|i| format!("{} {i}{}\n", line[0], line[1])).collect();
    let text = TextArea::new("Story").text(&story).rows(200);
    [("list ", alone(theme, list, options)), ("table ", alone(theme, table, options)), ("tree ", alone(theme, tree, options)), ("side ", alone(theme, bar, options)), ("text ", alone(theme, text, options))]
}

struct Sample {
    micros: Vec<f64>,
    written: u64,
    copied: u64,
    slid: u64,
    allocs: usize,
}

/// Runs `act` and paints, `times` times.
fn measure<P: Pixel>(d: &mut Dialog, host: &mut Host<P>, times: usize, act: impl FnMut(&mut Dialog, usize)) -> Sample {
    measure_after(d, host, times, |_, _, _| {}, act)
}

/// The same, with something before each time that does not count.
fn measure_after<P: Pixel>(d: &mut Dialog, host: &mut Host<P>, times: usize, mut before: impl FnMut(&mut Dialog, &mut Host<P>, usize), mut act: impl FnMut(&mut Dialog, usize)) -> Sample {
    let mut s = Sample { micros: Vec::new(), written: 0, copied: 0, slid: 0, allocs: 0 };
    for i in 0..times {
        before(d, host, i);
        let calls = CALLS.load(Relaxed);
        let start = Instant::now();
        act(d, i);
        host.present(&mut d.ui);
        s.micros.push(start.elapsed().as_secs_f64() * 1e6);
        s.allocs += CALLS.load(Relaxed) - calls;
        s.copied += host.copied();
        s.slid += host.slid();
    }
    // the same again, counting pixels
    for i in 0..times {
        before(d, host, i + times);
        act(d, i + times);
        s.written += host.count(&mut d.ui);
    }
    s
}

fn report(theme: &str, n: usize, name: &str, mut s: Sample) {
    s.micros.sort_by(f64::total_cmp);
    let k = s.micros.len();
    println!("{theme:12} {n:4} {name:16} {:9.1} {:9.1} {:9} {:9} {:9} {:7}", s.micros[k / 2], s.micros[k * 9 / 10], s.written / k as u64, s.copied / k as u64, s.slid / k as u64, s.allocs / k);
}

fn time<P: Pixel>(options: Options, names: &[String]) {
    println!("{:12} {:>4} {:16} {:>9} {:>9} {:>9} {:>9} {:>9} {:>7}", "theme", "n", "operation", "median us", "p90 us", "written", "copied", "moved", "allocs");
    for name in names {
        let theme = THEMES.iter().position(|t| t.id == name).expect("a theme of the page");
        for n in [50, 500] {
            let mut firsts = Sample { micros: Vec::new(), written: 0, copied: 0, slid: 0, allocs: 0 };
            for _ in 0..10 {
                let calls = CALLS.load(Relaxed);
                let start = Instant::now();
                let mut d = dialog(theme, n, options);
                let mut host = options.host::<P>(800, 600);
                host.present(&mut d.ui);
                firsts.micros.push(start.elapsed().as_secs_f64() * 1e6);
                firsts.allocs += CALLS.load(Relaxed) - calls;
            }
            report(name, n, "create", firsts);
            let base = LIVE.load(Relaxed);
            let mut d = dialog(theme, n, options);
            let mut host = options.host::<P>(800, 600);
            host.present(&mut d.ui);
            let live = LIVE.load(Relaxed) - base - host.screen_bytes();
            PEAK.store(LIVE.load(Relaxed), Relaxed);
            for _ in 0..3 {
                d.ui.relayout();
                host.present(&mut d.ui);
            }
            let peak = PEAK.load(Relaxed) - base - host.screen_bytes();
            let s = measure(&mut d, &mut host, 40, |d, _| d.ui.relayout());
            report(name, n, "paint all", s);
            // the same without the layout
            let s = measure(&mut d, &mut host, 40, |d, _| d.ui.activate(true));
            report(name, n, "repaint", s);
            let s = measure(&mut d, &mut host, 40, |d, _| {
                // a change of the content, as an app makes it
                let id = d.boxes[0];
                d.ui.get_mut::<CheckBox>(id);
                d.ui.layout();
            });
            report(name, n, "change one", s);
            // everything below it moves
            let s = measure(&mut d, &mut host, 40, |d, i| d.ui.set_visible(d.row, i % 2 == 1));
            report(name, n, "hide or show", s);
            let s = measure(&mut d, &mut host, 60, |d, i| {
                let r = d.ui.rect(d.boxes[1]);
                let (x, y) = (r[0] + 4, (r[1] + r[3]) / 2);
                d.ui.tick(i as u32 * 1000);
                d.ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
                d.ui.pointer_up(x, y);
                while d.ui.poll().is_some() {}
            });
            report(name, n, "toggle", s);
            // the first frame of it, when what was on its way before is over
            let mut clock = 1_000_000;
            // beside the rows, at the side they start from
            let away = if options.rtl { 797 } else { 2 };
            let hover = |d: &mut Dialog, i: usize| {
                let r = d.ui.rect(d.boxes[(i / 2) % 8]);
                d.ui.pointer_move(if i.is_multiple_of(2) { r[0] + 4 } else { away }, (r[1] + r[3]) / 2);
            };
            let mut rest = |d: &mut Dialog, host: &mut Host<P>| {
                clock += 1000;
                d.ui.tick(clock);
                host.present(&mut d.ui);
            };
            let s = measure_after(&mut d, &mut host, 200, |d, host, _| rest(d, host), hover);
            report(name, n, "hover", s);
            // each of the frames after it, of a component that fades
            let s = measure_after(
                &mut d,
                &mut host,
                200,
                |d, host, i| {
                    if i.is_multiple_of(5) {
                        rest(d, host);
                        hover(d, i / 5);
                        host.present(&mut d.ui);
                    }
                },
                |d, _| d.ui.tick(d.ui.env.clock + 16),
            );
            report(name, n, "hover, fading", s);
            let field = d.field;
            d.ui.focus_on(Some(field));
            let s = measure(&mut d, &mut host, 60, |d, i| {
                d.ui.type_char((b'a' + (i % 26) as u8) as char);
                while d.ui.poll().is_some() {}
            });
            report(name, n, "type", s);
            let s = measure(&mut d, &mut host, 60, |d, _| {
                d.ui.tab(false);
            });
            report(name, n, "tab", s);
            if n > 50 {
                let mut others = components(theme, n, options);
                for (what, d) in [("", &mut d)].into_iter().chain(others.iter_mut().map(|(what, d)| (*what, d))) {
                    // a turn of the wheel, and the frame where it has come to its place
                    let step = |d: &mut Dialog, i: usize| {
                        d.ui.wheel(400, 300, if i % 40 < 20 { 48 } else { -48 });
                        d.ui.tick(d.ui.env.clock + 1000);
                    };
                    d.ui.tick(3_000_000);
                    d.ui.relayout();
                    host.present(&mut d.ui);
                    let s = measure(d, &mut host, 60, step);
                    report(name, n, &format!("{what}scroll"), s);
                    // each frame of a glide, in a theme that has one
                    let frame = |d: &mut Dialog, _: usize| d.ui.tick(d.ui.env.clock + 16);
                    let start = |d: &mut Dialog, host: &mut Host<P>, i: usize| {
                        if i.is_multiple_of(5) {
                            d.ui.tick(d.ui.env.clock + 1000);
                            d.ui.wheel(400, 300, if i % 40 < 20 { 48 } else { -48 });
                            host.present(&mut d.ui);
                        }
                    };
                    let s = measure_after(d, &mut host, 60, start, frame);
                    report(name, n, &format!("{what}glide"), s);
                }
            }
            // texts whose order was worked out, in a paint of all and in one that keeps the layout
            let resolves = [Ui::relayout as fn(&mut Ui), |ui| ui.activate(true)].map(|act| {
                act(&mut d.ui);
                let before = d.ui.env.resolves();
                host.present(&mut d.ui);
                d.ui.env.resolves() - before
            });
            println!("{name:12} {n:4} texts from right to left worked out: {} to paint all, {} to repaint", resolves[0], resolves[1]);
            // the clock with nothing to do
            let start = Instant::now();
            for i in 0..2000u32 {
                d.ui.tick(2_000_000 + i);
                std::hint::black_box((d.ui.needs_paint(), d.ui.next_wake()));
            }
            let idle = start.elapsed().as_secs_f64() * 1e6 / 2000.0;
            println!("{name:12} {n:4} idle tick      {idle:9.2}");
            println!("{name:12} {n:4} memory: tree, text and buffers {} KB, of them buffers {} KB; most while painting {} KB", live / 1024, host.bytes() / 1024, peak / 1024);
        }
    }
}

/// The colour below everything.
fn back(ui: &Ui) -> u32 {
    ui.env.style.color(ColorRole::Window)
}

/// Pixels in some rectangles.
fn area(rects: &[Rect]) -> u64 {
    rects.iter().map(|r| (r[2] - r[0]) as u64 * (r[3] - r[1]) as u64).sum()
}
