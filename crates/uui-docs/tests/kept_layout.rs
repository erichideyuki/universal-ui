// SPDX-License-Identifier: MPL-2.0

//! The layout that is kept between changes is the one a full layout gives, and
//! what is told as changed is all that did. Two equal trees take the same
//! random changes and input; one of them lays out and paints everything at
//! every step.

use uui_controls::{Label, Progress};
use uui_core::{Button, ColorRole, Env, Flex, Key, Mods, NodeId, Rect, Scale, Target, UNBOUNDED, Ui, UiEvent, Value, shape};
use uui_docs::{Choice, EXAMPLES, THEMES, make};
use uui_render_soft::Pixels;

/// Numbers that look random and are the same at every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        ((self.0 >> 33) as usize) % sides.max(1)
    }
}

#[derive(Clone, Debug)]
enum Step {
    Move(i32, i32),
    Down(i32, i32),
    Up(i32, i32),
    Wheel(i32, i32, i32),
    Key(Key),
    Char(char),
    Tick(u32),
    Visible(NodeId, bool),
    Enabled(NodeId, bool),
    Grow(NodeId, u16),
    Text(NodeId, &'static str),
    Touch(NodeId),
    Add(NodeId, &'static str),
    AddMoving(NodeId),
    Remove(NodeId),
    Resize(i32, i32),
    Room(Option<Rect>),
    Scale(Scale),
    Token(Option<Value>),
    Direction(bool),
}

type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

struct Tree {
    ui: Ui,
    handler: Handler,
    pixels: Vec<u32>,
    size: (i32, i32),
}

impl Tree {
    fn new(example: usize, choice: &Choice, size: (i32, i32)) -> Tree {
        let (style, frame) = make(choice);
        let mut ui = Ui::new(Env::new(style, frame, Box::<uui_text_web::WebText>::default()), Flex::column().pad(16).gap(12));
        let root = ui.root();
        let handler = (EXAMPLES[example].build)(&mut ui, root);
        ui.resize(size.0, size.1);
        Tree { ui, handler, pixels: vec![0; (size.0 * size.1) as usize], size }
    }

    fn act(&mut self, step: &Step) {
        let ui = &mut self.ui;
        let mods = Mods::default();
        match *step {
            Step::Move(x, y) => ui.pointer_move(x, y),
            Step::Direction(rtl) => ui.set_host_direction(rtl),
            Step::Down(x, y) => ui.pointer_down(x, y, 1, Button::Main, mods),
            Step::Up(x, y) => ui.pointer_up(x, y),
            Step::Wheel(x, y, dy) => {
                ui.wheel(x, y, dy);
            }
            Step::Key(key) => {
                ui.key(key, mods);
            }
            Step::Char(c) => {
                ui.type_char(c);
            }
            Step::Tick(ms) => ui.tick(ms),
            Step::Visible(id, on) => ui.set_visible(id, on),
            Step::Enabled(id, on) => ui.set_enabled(id, on),
            Step::Grow(id, grow) => ui.set_grow(id, grow),
            Step::Text(id, text) => {
                if let Some(label) = ui.get_mut::<Label>(id) {
                    label.set_text(text);
                }
            }
            Step::Touch(id) => {
                ui.get_mut::<Label>(id);
            }
            Step::Add(id, text) => {
                ui.add(id, Label::new(text));
            }
            Step::AddMoving(id) => {
                ui.add(id, Progress::bar("Working").busy());
            }
            Step::Remove(id) => ui.remove(id),
            Step::Resize(w, h) => {
                ui.resize(w, h);
                if self.size != (w, h) {
                    self.size = (w, h);
                    self.pixels = vec![0; (w * h) as usize];
                }
            }
            Step::Room(room) => ui.set_layer_room(room),
            Step::Scale(scale) => ui.set_scale(scale),
            Step::Token(value) => {
                ui.set_token("uui.size.gap", value);
            }
        }
        while let Some(event) = self.ui.poll() {
            (self.handler)(&mut self.ui, event);
        }
    }

    fn paint(&mut self) -> Vec<Rect> {
        let (w, h) = self.size;
        let back = self.ui.env.style.color(ColorRole::Window);
        let mut all = Vec::new();
        // a paint may find out that something goes farther than it was asked for
        for _ in 0..3 {
            let changed = self.ui.take_damage();
            for &r in &changed {
                let mut t = Pixels::new(&mut self.pixels, w, h);
                t.set_clip(r);
                t.fill(r, back);
                self.ui.paint(&mut t);
            }
            all.extend(changed);
        }
        all
    }

    /// Some component has less room than it needs to stay inside.
    fn squeezes(&mut self, nodes: &[NodeId]) -> bool {
        nodes.iter().any(|n| {
            let r = self.ui.rect(*n);
            !shape::is_empty(r) && (r[2] - r[0] < 24 || self.ui.measure(*n, (r[2] - r[0], UNBOUNDED)).1 > r[3] - r[1])
        })
    }

    fn nodes(&self) -> Vec<NodeId> {
        let mut all = vec![self.ui.root()];
        let mut at = 0;
        while at < all.len() {
            all.extend_from_slice(self.ui.children(all[at]));
            at += 1;
        }
        all
    }
}

fn choose(dice: &mut Dice, tree: &Tree, added: &[NodeId], clock: &mut u32) -> Step {
    let nodes = tree.nodes();
    let (w, h) = tree.size;
    let node = nodes[dice.roll(nodes.len())];
    let (x, y) = {
        // over a component, more often than not
        let r = tree.ui.rect(node);
        let (rw, rh) = (r[2] - r[0], r[3] - r[1]);
        if dice.roll(4) > 0 && rw > 0 && rh > 0 { (r[0] + dice.roll(rw as usize) as i32, r[1] + dice.roll(rh as usize) as i32) } else { (dice.roll(w as usize) as i32, dice.roll(h as usize) as i32) }
    };
    // as from a host: a move outside comes as a leave
    let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
    let find = |dice: &mut Dice, test: &dyn Fn(NodeId) -> bool| {
        let some: Vec<NodeId> = nodes.iter().copied().filter(|n| test(*n)).collect();
        (!some.is_empty()).then(|| some[dice.roll(some.len())])
    };
    let label = find(dice, &|n| tree.ui.get::<Label>(n).is_some());
    let flex = find(dice, &|n| tree.ui.get::<Flex>(n).is_some());
    const TEXTS: [&str; 4] = ["", "Short", "A text that is much longer than it was before, so that it wraps", "Two\nlines"];
    const KEYS: [Key; 12] = [Key::Tab, Key::Tab, Key::Tab, Key::Enter, Key::Space, Key::Escape, Key::Down, Key::Up, Key::Left, Key::Right, Key::PageDown, Key::Home];
    match (dice.roll(40), label, flex) {
        (0..=5, ..) => Step::Move(x, y),
        (6..=10, ..) => Step::Down(x, y),
        (11..=15, ..) => Step::Up(x, y),
        (16..=18, ..) => Step::Wheel(x, y, dice.roll(200) as i32 - 100),
        (19..=23, ..) => Step::Key(KEYS[dice.roll(KEYS.len())]),
        (24, ..) => Step::Char(['a', '7', ' '][dice.roll(3)]),
        (25 | 26, ..) => {
            *clock += [16, 120, 700][dice.roll(3)];
            Step::Tick(*clock)
        }
        (27 | 28, ..) => Step::Visible(node, dice.roll(3) > 0),
        (29, ..) => Step::Enabled(node, dice.roll(3) > 0),
        (30, ..) => Step::Grow(node, dice.roll(3) as u16),
        (31 | 32, Some(label), _) => Step::Text(label, TEXTS[dice.roll(TEXTS.len())]),
        (33, Some(label), _) => Step::Touch(label),
        (34, _, Some(flex)) => Step::Add(flex, TEXTS[dice.roll(TEXTS.len())]),
        (35, _, Some(flex)) => Step::AddMoving(flex),
        (36, ..) if !added.is_empty() => Step::Remove(added[dice.roll(added.len())]),
        (37, ..) => match dice.roll(6) {
            0 => Step::Scale(Scale::ratio(3, 2)),
            1 => Step::Scale(Scale::ONE),
            2 => Step::Token(Some(Value::Px(20))),
            3 => Step::Token(None),
            4 => Step::Direction(dice.roll(2) == 0),
            _ => Step::Resize(300 + dice.roll(400) as i32, 200 + dice.roll(300) as i32),
        },
        (38, ..) => Step::Room([None, Some([-100, -50, 900, 700])][dice.roll(2)]),
        _ => Step::Visible(node, true),
    }
}

/// Every component is in the same place. What is in nothing, and all below it,
/// is only hidden, wherever it is.
fn same_places(a: &Ui, b: &Ui, id: NodeId, told: &dyn Fn() -> String) {
    let (a_rect, b_rect) = (a.rect(id), b.rect(id));
    if shape::is_empty(a_rect) && shape::is_empty(b_rect) {
        return;
    }
    assert_eq!(a_rect, b_rect, "{id:?} of {}", told());
    a.children(id).iter().for_each(|c| same_places(a, b, *c, told));
}

/// Takes the same random walk with both trees.
fn walk(example: usize, theme: usize, seed: u64, steps: usize) {
    let choice = Choice { style: theme, frame: theme, ..Choice::default() };
    let e = &EXAMPLES[example];
    let size = (e.size.0.min(720), if e.size.1 == 0 { 420 } else { e.size.1 });
    let (mut kept, mut full) = (Tree::new(example, &choice, size), Tree::new(example, &choice, size));
    let first = kept.nodes();
    let mut dice = Dice(seed);
    let mut clock = 0;
    let turn = Step::Direction(dice.roll(2) == 0);
    [&mut kept, &mut full].into_iter().for_each(|t| t.act(&turn));
    let mut done = vec![turn];
    let mut tight = false;
    for _ in 0..steps {
        let added: Vec<NodeId> = kept.nodes().into_iter().filter(|n| !first.contains(n) && kept.ui.get::<Label>(*n).is_some()).collect();
        let step = choose(&mut dice, &kept, &added, &mut clock);
        done.push(step.clone());
        kept.act(&step);
        full.act(&step);
        full.ui.relayout();
        kept.ui.layout();
        full.ui.layout();
        let told = || format!("{} in {} (seed {seed}) after {:?}", e.id, THEMES[theme].id, &done[done.len().saturating_sub(12)..]);
        let nodes = kept.nodes();
        assert_eq!(nodes, full.nodes(), "{}", told());
        same_places(&kept.ui, &full.ui, kept.ui.root(), &told);
        let (a, b) = (kept.ui.access(), full.ui.access());
        assert_eq!(a.len(), b.len(), "{}", told());
        for (a, b) in a.iter().zip(&b) {
            assert_eq!((a.id, a.item, a.rect, a.focused), (b.id, b.item, b.rect, b.focused), "{}", told());
        }
        assert_eq!(kept.ui.next_wake(), full.ui.next_wake(), "{}", told());
        // letters and thumbs go out of a component smaller than them, farther
        // than its paint asks for: the pixels are not told then, nor after it
        let was = std::mem::replace(&mut tight, full.squeezes(&nodes));
        let squeezed = tight || was;
        let changed = kept.paint();
        full.paint();
        let differing = |kept: &Tree, full: &Tree| -> Vec<(i32, i32)> { (0..).zip(kept.pixels.iter().zip(&full.pixels)).filter(|(_, (a, b))| a != b).map(|(i, _)| (i % kept.size.0, i / kept.size.0)).collect() };
        let mut differ = differing(&kept, &full);
        if !differ.is_empty() && !squeezed && full.ui.needs_paint() {
            // on its way something may be seen in another moment: the host fades what has a surface of its own, and
            // a change where the full tree painted before fades, and shows at once where the other did not. In the end they are the same
            clock += 3000;
            for t in [&mut kept, &mut full] {
                t.act(&Step::Tick(clock));
                t.paint();
            }
            differ = differing(&kept, &full);
        }
        if let Some(first) = differ.first() {
            if squeezed {
                kept.ui.relayout();
                kept.paint();
                continue;
            }
            let around = differ.iter().fold([first.0, first.1, first.0, first.1], |r, p| [r[0].min(p.0), r[1].min(p.1), r[2].max(p.0 + 1), r[3].max(p.1 + 1)]);
            let near: Vec<(NodeId, Rect)> = kept.nodes().into_iter().map(|n| (n, kept.ui.rect(n))).filter(|(_, r)| !shape::is_empty(shape::intersect(shape::inset(*r, -8), around))).collect();
            panic!("{} pixels in {around:?}: {}\nfocus {:?}, near {near:?}, told {changed:?}", differ.len(), told(), kept.ui.focus());
        }
    }
}

#[test]
fn it_is_the_same_as_a_full_one() {
    let jobs: Vec<(usize, usize)> = (0..EXAMPLES.len()).flat_map(|e| (0..THEMES.len()).map(move |t| (e, t))).filter(|(e, t)| (e + t) % 3 == 0).collect();
    // UUI_WALKS=50 takes more of them, by hand
    let walks = std::env::var("UUI_WALKS").ok().and_then(|n| n.parse().ok()).unwrap_or(1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                while let Some((example, theme)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).copied() {
                    for i in 0..walks {
                        walk(example, theme, i * 10_000 + (example * 100 + theme) as u64, 120);
                    }
                }
            });
        }
    });
}
