// SPDX-License-Identifier: MPL-2.0

//! What moves, in every example and in each component that scrolls, with a theme where everything does and with
//! those of the page:
//!
//! - at each moment, moving the pixels that scrolled and painting what changed gives the
//!   image of painting it all, also in a window too short for the example, that scrolls;
//! - when all has come to its end, the image is that of a tree where nothing
//!   moves, after the same input.

use uui_core::{Button, ColorRole, Env, Flex, Key, Mods, NodeId, Rect, Role, Scale, Scroll, Slide, Style, Ui, UiEvent, shape};
use uui_docs::{Choice, EXAMPLES, Example, THEMES, make};
use uui_render_soft::{Bands, Pixel, Rgb565, slide};
use uui_testkit::Lively;

mod long;
use long::LONG;

/// Numbers that look random and are the same at every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        ((self.0 >> 33) as usize) % sides.max(1)
    }
}

type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

struct Tree<P: Pixel = u32> {
    ui: Ui,
    handler: Handler,
    pixels: Vec<P>,
    size: (i32, i32),
    bands: Bands<P>,
    slides: Vec<Slide>,
    changed: Vec<Rect>,
    /// How many times pixels were moved.
    moves: usize,
}

/// Those of the page, and after them the long ones.
fn example_of(example: usize) -> &'static Example {
    EXAMPLES.get(example).unwrap_or_else(|| &LONG[example - EXAMPLES.len()])
}

/// `theme` past those of the page is the one where everything moves.
fn style(theme: usize) -> Box<dyn Style> {
    if theme < THEMES.len() { make(&Choice { style: theme, frame: theme, ..Choice::default() }).0 } else { Box::new(Lively::default()) }
}

fn name(theme: usize) -> &'static str {
    THEMES.get(theme).map_or("lively", |t| t.id)
}

impl<P: Pixel> Tree<P> {
    fn new(example: usize, theme: usize, scale: Scale, motion: bool) -> Tree<P> {
        Tree::build(example, theme, scale, motion, false)
    }

    /// With `short` the example is in an area that scrolls, two thirds as high. Not one that is a whole
    /// window: it has something that scrolls in it, and is laid out by where the top of the window is.
    fn build(example: usize, theme: usize, scale: Scale, motion: bool, short: bool) -> Tree<P> {
        let short = short && example_of(example).size.1 == 0;
        let mut ui = Ui::new(Env::new(style(theme), style(theme), Box::<uui_text_web::WebText>::default()), Flex::column().pad(16).gap(12));
        ui.set_system_motion(motion);
        let mut root = ui.root();
        if short {
            let scroll = ui.add(root, Scroll::new());
            ui.set_grow(scroll, 1);
            root = ui.add(scroll, Flex::column().pad(8).gap(12));
        }
        let e = example_of(example);
        let handler = (e.build)(&mut ui, root);
        ui.set_scale(scale);
        let width = scale.px(e.size.0.min(720));
        // as tall as it wants: what is squeezed paints out of its place
        ui.resize(width, 4000);
        ui.layout();
        let wants = ui.children(root).iter().map(|c| ui.rect(*c)[3]).max().unwrap_or(0) + scale.px(16);
        let high = if e.size.1 == 0 { wants } else { scale.px(e.size.1) };
        let size = (width, if short { (high * 2 / 3).max(scale.px(90)) } else { high });
        ui.resize(size.0, size.1);
        Tree { ui, handler, pixels: vec![P::default(); (size.0 * size.1) as usize], size, bands: Bands::new(), slides: Vec::new(), changed: Vec::new(), moves: 0 }
    }

    /// The same, from the side that the dice say.
    fn turned(mut self, rtl: bool) -> Tree<P> {
        self.ui.set_host_direction(rtl);
        self
    }

    fn pump(&mut self) {
        while let Some(event) = self.ui.poll() {
            (self.handler)(&mut self.ui, event);
        }
    }

    fn act(&mut self, step: &Step) {
        let ui = &mut self.ui;
        match *step {
            Step::Move(x, y) => ui.pointer_move(x, y),
            Step::Down(x, y) => ui.pointer_down(x, y, 1, Button::Main, Mods::default()),
            Step::Up(x, y) => ui.pointer_up(x, y),
            Step::Menu(x, y) => {
                ui.pointer_down(x, y, 1, Button::Secondary, Mods::default());
            }
            Step::Wheel(x, y, dy) => _ = ui.wheel(x, y, dy),
            Step::Key(key) => _ = ui.key(key, Mods::default()),
            Step::Char(c) => _ = ui.type_char(c),
            Step::Enable(i, on) => ui.set_enabled(nodes(ui)[i], on),
            Step::Show(i, on) => ui.set_visible(nodes(ui)[i], on),
        }
        self.pump();
    }

    /// Moves what scrolled and paints what changed, by strips, once.
    fn paint(&mut self) {
        if std::env::var_os("UUI_PAINTS").is_some() {
            // a host that cannot move pixels
            self.ui.take_damage_in(&mut self.changed);
        } else {
            self.ui.take_slides(P::TILE, &mut self.slides, &mut self.changed);
        }
        let back = self.ui.env.style.color(ColorRole::Window);
        let (ui, pixels, width) = (&mut self.ui, &mut self.pixels, self.size.0);
        for s in &self.slides {
            slide(pixels, width as usize, s.from(), s.dx, s.dy);
            self.moves += 1;
        }
        self.bands.paint(self.size, &self.changed, back, |t| ui.paint(t), |r, strip, stride| {
            for (y, row) in (r[1]..).zip(strip.chunks(stride)) {
                pixels[(y * width + r[0]) as usize..][..row.len()].copy_from_slice(row);
            }
        });
    }

    fn tick(&mut self, clock: u32) {
        self.ui.tick(clock);
        self.pump();
    }
}

#[derive(Clone, Debug)]
enum Step {
    Move(i32, i32),
    Down(i32, i32),
    Up(i32, i32),
    Menu(i32, i32),
    Wheel(i32, i32, i32),
    Key(Key),
    Char(char),
    /// A node, by its place in the tree: what closed later has other ids.
    Enable(usize, bool),
    Show(usize, bool),
}

fn nodes(ui: &Ui) -> Vec<NodeId> {
    let mut all = vec![ui.root()];
    let mut at = 0;
    while at < all.len() {
        all.extend_from_slice(ui.children(all[at]));
        at += 1;
    }
    all
}

/// One step; a press goes up in the next one.
fn choose<P: Pixel>(dice: &mut Dice, tree: &Tree<P>, down: &mut Option<(i32, i32)>) -> Step {
    let (w, h) = tree.size;
    let nodes = nodes(&tree.ui);
    let node = dice.roll(nodes.len());
    let r = shape::intersect(tree.ui.rect(nodes[node]), [0, 0, w, h]);
    let (x, y) = if dice.roll(5) > 0 && !shape::is_empty(r) {
        (r[0] + dice.roll((r[2] - r[0]) as usize) as i32, r[1] + dice.roll((r[3] - r[1]) as usize) as i32)
    } else {
        (dice.roll(w as usize) as i32, dice.roll(h as usize) as i32)
    };
    if let Some((px, py)) = down.take() {
        return if dice.roll(5) == 0 { Step::Up(x, y) } else { Step::Up(px, py) };
    }
    const KEYS: [Key; 11] = [Key::Tab, Key::Tab, Key::Enter, Key::Space, Key::Escape, Key::Down, Key::Down, Key::Up, Key::Left, Key::Right, Key::End];
    match dice.roll(24) {
        0..=6 => Step::Move(x, y),
        7..=13 => {
            *down = Some((x, y));
            Step::Down(x, y)
        }
        14 => Step::Menu(x, y),
        15 => Step::Wheel(x, y, dice.roll(160) as i32 - 80),
        16..=20 => Step::Key(KEYS[dice.roll(KEYS.len())]),
        21 => Step::Char('a'),
        22 => Step::Enable(node, dice.roll(2) == 0 || node == 0),
        _ => Step::Show(node, dice.roll(3) > 0 || node == 0),
    }
}

/// One step where most of them scroll something. The first of `down` is the bar being dragged, or a press.
fn choose_scroll<P: Pixel>(dice: &mut Dice, tree: &Tree<P>, down: &mut Option<(i32, i32)>, drags: &mut bool) -> Step {
    if let Some((px, py)) = down.filter(|_| *drags) {
        if dice.roll(4) == 0 {
            (*down, *drags) = (None, false);
            return Step::Up(px, py);
        }
        let x = if dice.roll(3) == 0 { dice.roll(tree.size.0 as usize) as i32 } else { px + dice.roll(9) as i32 - 4 };
        return Step::Move(x, dice.roll(tree.size.1 as usize) as i32);
    }
    if down.is_some() || dice.roll(3) == 0 {
        return choose(dice, tree, down);
    }
    let all = nodes(&tree.ui);
    let node = all[dice.roll(all.len())];
    let r = match all.iter().find_map(|n| tree.ui.owned_layer(*n)) {
        // what drops over the rest scrolls too
        Some(layer) if dice.roll(3) > 0 => tree.ui.rect(layer),
        _ => tree.ui.visible_part(node, tree.ui.rect(node)),
    };
    let r = shape::intersect(r, [0, 0, tree.size.0, tree.size.1]);
    if shape::is_empty(r) {
        return Step::Key(Key::PageDown);
    }
    let (x, y) = (r[0] + dice.roll((r[2] - r[0]) as usize) as i32, r[1] + dice.roll((r[3] - r[1]) as usize) as i32);
    const KEYS: [Key; 11] = [Key::PageDown, Key::PageDown, Key::PageUp, Key::Home, Key::End, Key::Down, Key::Up, Key::Tab, Key::Left, Key::Right, Key::Enter];
    match dice.roll(15) {
        0..=6 => Step::Wheel(x, y, [48, 48, 48, -48, -48, 1, -3, 7, 16, -400, 400][dice.roll(11)]),
        // the bar is at the end side
        7..=9 => {
            let by = dice.roll(12) as i32;
            (*down, *drags) = (Some((if tree.ui.is_rtl() { r[0] + by } else { r[2] - 1 - by }, y)), true);
            Step::Down(down.unwrap().0, y)
        }
        // the one at the bottom, and a drag of what is there: text is chosen
        n @ 10..=11 => {
            let y = if n == 10 { r[3] - 1 - dice.roll(12) as i32 } else { y };
            (*down, *drags) = (Some((x, y)), true);
            Step::Down(x, y)
        }
        _ => Step::Key(KEYS[dice.roll(KEYS.len())]),
    }
}

/// Every pair of an example and a theme that `take` picks, on some threads; what
/// goes wrong is told together.
fn each(take: impl Fn(usize, usize) -> bool, run: impl Fn(usize, usize) -> Option<String> + Sync) {
    let jobs: Vec<(usize, usize)> = (0..EXAMPLES.len() + LONG.len()).flat_map(|e| (0..=THEMES.len()).map(move |t| (e, t))).filter(|(e, t)| take(*e, *t)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failures = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..5 {
            s.spawn(|| {
                while let Some((example, theme)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).copied() {
                    if let Some(what) = run(example, theme) {
                        failures.lock().unwrap().push(format!("{} in {}, rtl {}: {what}", example_of(example).id, name(theme), is_rtl(example, theme)));
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

/// The theme of `UUI_THEME`, in every example; without it, the one where everything moves, and a fourth of the others.
/// `UUI_EXAMPLE` leaves only one.
fn takes(example: usize, theme: usize, turn: usize) -> bool {
    if std::env::var("UUI_EXAMPLE").is_ok_and(|only| only != example_of(example).id) {
        return false;
    }
    std::env::var("UUI_THEME").map_or(theme == THEMES.len() || (example + theme) % 4 == turn, |only| name(theme) == only)
}

fn seed() -> u64 {
    std::env::var("UUI_SEED").ok().and_then(|n| n.parse().ok()).unwrap_or(1)
}

/// The walk of an example in a theme goes from right to left: half of them do. `UUI_RTL` says it for all, 0 or 1.
fn is_rtl(example: usize, theme: usize) -> bool {
    std::env::var("UUI_RTL").map_or_else(|_| Dice(seed() * 41 + (example * 50 + theme) as u64).roll(2) == 0, |v| v == "1")
}

fn differ<P: Pixel>(a: &[P], b: &[P], width: i32) -> Option<String> {
    let mut box_ = None;
    let mut count = 0;
    for i in (0..a.len()).filter(|i| a[*i] != b[*i]) {
        let (x, y) = (i as i32 % width, i as i32 / width);
        let [l, t, r, d] = box_.unwrap_or([x, y, x, y]);
        box_ = Some([l.min(x), t.min(y), r.max(x + 1), d.max(y + 1)]);
        count += 1;
    }
    box_.map(|b| format!("{count} pixels in {b:?}"))
}

/// Two images that should be the same, in the folder that `UUI_DUMP` names.
fn dump<P: Pixel>(example: usize, (width, height): (i32, i32), got: &[P], want: &[P]) {
    let Some(folder) = std::env::var_os("UUI_DUMP") else { return };
    for (what, pixels) in [("got", got), ("want", want)] {
        let shot = uui_testkit::Shot { width, height, pixels: pixels.iter().map(|p| p.rgb()).collect() };
        std::fs::write(std::path::Path::new(&folder).join(format!("{}-{what}.png", example_of(example).id)), uui_testkit::png(&shot)).unwrap();
    }
}

#[test]
fn a_moment_painted_in_parts_is_the_whole_moment() {
    each(|e, t| takes(e, t, 0), |example, theme| {
        let scale = [Scale::ONE, Scale::ratio(5, 4), Scale::ratio(2, 1)][(example + theme) % 3];
        let mut tree = Tree::<u32>::new(example, theme, scale, true).turned(is_rtl(example, theme));
        let mut dice = Dice(seed() * 1000 + (example * 50 + theme) as u64);
        let (mut clock, mut down, mut done) = (100, None, Vec::new());
        tree.tick(clock);
        tree.paint();
        for _ in 0..70 {
            if dice.roll(3) > 0 {
                let step = choose(&mut dice, &tree, &mut down);
                done.push(format!("{clock}: {step:?}"));
                tree.act(&step);
            }
            clock += [16, 16, 33, 7, 90][dice.roll(5)];
            tree.tick(clock);
            // a paint may find out that something goes farther than it was asked for
            tree.paint();
            tree.paint();
            let partial = tree.pixels.clone();
            tree.ui.relayout();
            tree.paint();
            if let Some(what) = differ(&partial, &tree.pixels, tree.size.0) {
                dump(example, tree.size, &partial, &tree.pixels);
                return Some(format!("{what} at {clock}, after {:?}", &done[done.len().saturating_sub(6)..]));
            }
        }
        None
    });
}

/// The same with much more scrolling, several things in one frame, and layers over it.
/// Answers how many times pixels were moved.
fn scrolls<P: Pixel>(example: usize, theme: usize, motion: bool) -> Result<usize, String> {
    let scale = [Scale::ONE, Scale::ratio(2, 1), Scale::ratio(5, 4)][(example + theme) % 3];
    let mut tree = Tree::<P>::build(example, theme, scale, motion, true).turned(is_rtl(example, theme));
    let mut dice = Dice(seed() * 1300 + (example * 50 + theme) as u64);
    let (mut clock, mut down, mut drags, mut done) = (100, None, false, Vec::new());
    tree.tick(clock);
    tree.paint();
    for _ in 0..110 {
        for _ in 0..[0, 1, 1, 1, 2, 3][dice.roll(6)] {
            let step = choose_scroll(&mut dice, &tree, &mut down, &mut drags);
            done.push(format!("{clock}: {step:?}"));
            tree.act(&step);
            if dice.roll(3) == 0 {
                clock += 7;
                tree.tick(clock);
            }
        }
        // long enough now and then for a tooltip and for what glides to end
        clock += [16, 16, 33, 7, 90, 700][dice.roll(6)];
        tree.tick(clock);
        tree.paint();
        let first = format!("{:?} {:?}", tree.slides, tree.changed);
        tree.paint();
        let partial = tree.pixels.clone();
        tree.ui.relayout();
        tree.paint();
        if let Some(what) = differ(&partial, &tree.pixels, tree.size.0) {
            dump(example, tree.size, &partial, &tree.pixels);
            return Err(format!("{what} at {clock}, painted {first}, after {:?}", &done[done.len().saturating_sub(8)..]));
        }
    }
    Ok(tree.moves)
}

fn walk_scrolling<P: Pixel>(turn: usize) {
    let moves = std::sync::atomic::AtomicUsize::new(0);
    each(|e, t| takes(e, t, turn), |example, theme| {
        [true, false].into_iter().find_map(|motion| match scrolls::<P>(example, theme, motion) {
            Ok(n) => {
                moves.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
                None
            }
            Err(what) => Some(format!("motion {motion}: {what}")),
        })
    });
    let moves = moves.into_inner();
    println!("pixels were moved {moves} times");
    assert!(moves > 100 || ["UUI_PAINTS", "UUI_EXAMPLE"].iter().any(|v| std::env::var_os(v).is_some()), "it tries too little: {moves}");
}

#[test]
fn what_scrolls_and_is_moved_is_the_whole_moment() {
    walk_scrolling::<u32>(3);
}

#[test]
fn what_scrolls_and_is_moved_is_the_whole_moment_in_16_bits() {
    walk_scrolling::<Rgb565>(1);
}

/// A turn of the wheel over each component that scrolls moves its pixels, and paints little: what came in, the bar,
/// and the rows under the pointer before and after.
#[test]
fn a_turn_of_the_wheel_paints_little() {
    for theme in ["w9x", "w10", "material", "macos"].map(|id| THEMES.iter().position(|t| t.id == id).unwrap()) {
        for example in EXAMPLES.len()..EXAMPLES.len() + LONG.len() {
            // drops: the list and the menu are opened first
            let opens = if example_of(example).id == "long_drops" { &[Some(0), Some(2)][..] } else { &[None] };
            for open in opens {
                let mut tree = Tree::<u32>::new(example, theme, Scale::ONE, false);
                tree.tick(100);
                let first = tree.ui.children(tree.ui.root())[open.unwrap_or(0)];
                let mut over = tree.ui.rect(first);
                if open.is_some() {
                    let (x, y) = (over[0] + 20, over[3] - 10);
                    tree.act(&Step::Down(x, y));
                    tree.act(&Step::Up(x, y));
                    over = tree.ui.rect(tree.ui.owned_layer(first).expect("it is open"));
                }
                let (x, y) = ((over[0] + over[2]) / 2, (over[1] + over[3].min(tree.size.1)) / 2);
                tree.act(&Step::Move(x, y));
                tree.paint();
                for _ in 0..3 {
                    tree.act(&Step::Wheel(x, y, 24));
                    tree.paint();
                    let area = |r: &Rect| i64::from(r[2] - r[0]) * i64::from(r[3] - r[1]);
                    let moved: i64 = tree.slides.iter().map(|s| area(&s.area)).sum();
                    let painted: i64 = tree.slides.iter().flat_map(|s| tree.changed.iter().map(|r| shape::intersect(*r, s.area))).filter(|r| !shape::is_empty(*r)).map(|r| area(&r)).sum();
                    assert!(moved > 0 && painted * 3 < moved * 2, "{} {open:?} in {}: {painted} painted of {moved}, {:?} {:?}", example_of(example).id, name(theme), tree.slides, tree.changed);
                }
            }
        }
    }
}

/// New lines at the end of a text, and a text being chosen past the end of what is seen, scroll it: only the lines
/// that changed are painted.
#[test]
fn a_text_that_scrolls_while_it_is_edited_paints_little() {
    let theme = THEMES.iter().position(|t| t.id == "w9x").unwrap();
    let example = EXAMPLES.len() + LONG.iter().position(|e| e.id == "long_text_area").unwrap();
    let mut tree = Tree::<u32>::new(example, theme, Scale::ONE, false);
    let ctrl = Mods { ctrl: true, ..Mods::default() };
    let r = tree.ui.rect(tree.ui.children(tree.ui.root())[0]);
    let check = |tree: &mut Tree<u32>, what: &str| {
        tree.paint();
        let painted: i32 = tree.changed.iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum();
        assert!(tree.slides.len() == 1 && painted * 2 < (r[2] - r[0]) * (r[3] - r[1]), "{what}: {painted} painted, {:?} {:?}", tree.slides, tree.changed);
        let partial = tree.pixels.clone();
        tree.ui.relayout();
        tree.paint();
        assert_eq!(differ(&partial, &tree.pixels, tree.size.0), None, "{what}");
    };
    tree.ui.key(Key::End, ctrl);
    tree.paint();
    for _ in 0..3 {
        tree.act(&Step::Key(Key::Enter));
        check(&mut tree, "a new line");
        tree.act(&Step::Char('a'));
        tree.paint();
        assert_eq!(tree.slides, []);
    }
    tree.ui.key(Key::Home, ctrl);
    tree.act(&Step::Down(r[0] + 40, r[1] + 40));
    tree.act(&Step::Move(r[0] + 60, r[3] - 12));
    tree.paint();
    for i in 0..3 {
        tree.act(&Step::Move(r[0] + 60 + i, r[3] - 12));
        check(&mut tree, "a drag");
    }
}

#[test]
fn what_comes_to_rest_is_what_never_moved() {
    // the example of the settings changes those that this test sets
    each(|e, t| example_of(e).id != "motion" && takes(e, t, 1), |example, theme| {
        let [mut on, mut off] = [true, false].map(|motion| Tree::<u32>::new(example, theme, Scale::ONE, motion).turned(is_rtl(example, theme)));
        let mut dice = Dice(seed() * 77 + (example * 50 + theme) as u64);
        let (mut clock, mut down, mut done) = (100, None, Vec::new());
        // a caret would be there or not by when it began
        on.ui.set_token("uui.motion.caret", uui_core::Value::parse("off"));
        for tree in [&mut on, &mut off] {
            tree.tick(clock);
            tree.paint();
        }
        for _ in 0..40 {
            let step = choose(&mut dice, &on, &mut down);
            done.push(format!("{step:?}"));
            for tree in [&mut on, &mut off] {
                tree.act(&step);
                tree.tick(clock);
                tree.paint();
            }
            // frames until the slowest thing is over
            let mut rest = |on: &mut Tree<u32>, off: &mut Tree<u32>| for _ in 0..25 {
                clock += 60;
                for tree in [&mut *on, off] {
                    tree.tick(clock);
                    tree.paint();
                }
            };
            rest(&mut on, &mut off);
            // a button of a scroll bar that is held goes on for as long as there is something to show
            if on.ui.next_wake().is_some()
                && let Some((x, y)) = down.take()
            {
                for tree in [&mut on, &mut off] {
                    tree.act(&Step::Up(x, y));
                }
                rest(&mut on, &mut off);
            }
            // its last step may have been in the last of these frames
            if on.ui.needs_paint() {
                rest(&mut on, &mut off);
            }
            // what is busy goes on, and has its own look when it does not move; so does a value shown as a wave
            let waves = on.ui.env.style.waves().is_some();
            let busy = |ui: &mut Ui| ui.access().iter().any(|n| n.access.role == Role::Progress && (n.access.value.is_none() || waves));
            if on.ui.needs_paint() && !busy(&mut on.ui) {
                return Some(format!("it never rests after {:?}", &done[done.len().saturating_sub(6)..]));
            }
            let told = |ui: &mut Ui| ui.access().into_iter().map(|n| (n.item, n.depth, n.rect, n.focused, n.access)).collect::<Vec<_>>();
            if told(&mut on.ui) != told(&mut off.ui) {
                return Some(format!("it tells something else after {:?}", &done[done.len().saturating_sub(6)..]));
            }
            // what is busy has its own look when it stands still
            on.ui.set_system_motion(false);
            on.paint();
            let still = on.pixels.clone();
            on.ui.set_system_motion(true);
            on.paint();
            // the pointer on something that does not light up is painted when all is
            off.ui.relayout();
            off.paint();
            if let Some(what) = differ(&still, &off.pixels, on.size.0) {
                dump(example, on.size, &still, &off.pixels);
                return Some(format!("{what} after {:?}", &done[done.len().saturating_sub(6)..]));
            }
        }
        None
    });
}

/// Whatever a step moved, what is lit is what is under the pointer: a pointer that
/// is told again where it is changes nothing. Not in what drops and not after a
/// key, where the keyboard has the highlight.
#[test]
fn a_pointer_that_stands_still_lights_what_is_under_it() {
    each(|e, t| takes(e, t, 2), |example, theme| {
        let mut tree = Tree::<u32>::new(example, theme, Scale::ONE, false).turned(is_rtl(example, theme));
        let mut dice = Dice(seed() * 31 + (example * 50 + theme) as u64);
        let (mut at, mut down, mut done, mut waits) = ((0, 0), None, Vec::new(), false);
        tree.paint();
        for _ in 0..60 {
            let step = choose(&mut dice, &tree, &mut down);
            done.push(format!("{step:?}"));
            if let Step::Move(x, y) | Step::Down(x, y) | Step::Up(x, y) | Step::Menu(x, y) | Step::Wheel(x, y, _) = step {
                (at, waits) = ((x, y), false);
            }
            // what was disabled was not told where the pointer is, and learns it with the next move
            waits |= matches!(step, Step::Key(_) | Step::Char(_) | Step::Enable(..));
            // a pointer gets there before it does anything
            if let Step::Wheel(x, y, _) | Step::Menu(x, y) = step {
                tree.act(&Step::Move(x, y));
            }
            tree.act(&step);
            if down.is_some() || waits || tree.ui.layer_count() > 0 {
                continue;
            }
            tree.paint();
            tree.paint();
            let before = tree.pixels.clone();
            tree.act(&Step::Move(at.0, at.1));
            tree.paint();
            if let Some(what) = differ(&before, &tree.pixels, tree.size.0) {
                dump(example, tree.size, &before, &tree.pixels);
                return Some(format!("{what} at {at:?}, after {:?}", &done[done.len().saturating_sub(24)..]));
            }
        }
        None
    });
}
