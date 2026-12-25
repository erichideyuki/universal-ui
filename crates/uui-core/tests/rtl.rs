// SPDX-License-Identifier: MPL-2.0

//! A window from right to left: the same tree in both directions is the same picture turned
//! over, and what is painted in parts, or moved, is what a whole paint gives.

use uui_core::*;
use uui_render_soft::{Pixels, slide};
use uui_testkit::{Lively, Plain, Twins, assert_partial_repaint, shot, ui};

const SIZE: (i32, i32) = (260, 220);

/// Numbers that look like chance, the same in every run.
struct Dice(u32);

impl Dice {
    fn roll(&mut self, of: i32) -> i32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as i32 % of
    }
}

/// Columns that scroll sideways, or rows that scroll down, with a header that stays, a corner that
/// tells the two sides apart, and a slope.
struct Sheet {
    bar: ScrollBar,
    hot: Option<i32>,
}

impl Sheet {
    const COLUMN: i32 = 37;
    const CONTENT: i32 = 20 * Sheet::COLUMN;

    fn new(horizontal: bool) -> Sheet {
        let mut bar = ScrollBar::default();
        bar.horizontal = horizontal;
        Sheet { bar, hot: None }
    }

    fn view(r: Rect) -> Rect {
        [r[0], r[1] + 9, r[2], r[3]]
    }

    fn area(&self, env: &Env, r: Rect) -> Rect {
        let (v, thick) = (Sheet::view(r), self.bar.thickness(env, Sheet::view(r), Sheet::CONTENT));
        if self.bar.horizontal { [v[0], v[1], v[2], v[3] - thick] } else { [v[0], v[1], v[2] - thick, v[3]] }
    }

    fn item(&self, env: &Env, r: Rect, i: i32) -> Rect {
        let (a, at) = (self.area(env, r), i * Sheet::COLUMN - self.bar.now(env).offset(Sheet::view(r), Sheet::CONTENT));
        if self.bar.horizontal { [a[0] + at, a[1], a[0] + at + Sheet::COLUMN, a[3]] } else { [a[0], a[1] + at, a[2], a[1] + at + Sheet::COLUMN] }
    }
}

impl Widget for Sheet {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, 80)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, view, area) = (cx.rect, Sheet::view(cx.rect), self.area(cx.env, cx.rect));
        cx.target.fill(r, 0xFFFFFF);
        self.bar.glide_rows(cx, view, Sheet::CONTENT, view, area);
        let old = cx.target.clip();
        cx.target.set_clip(shape::intersect(old, area));
        cx.in_scroll(|cx| {
            for i in 0..20 {
                let q = self.item(cx.env, r, i);
                cx.common(Common::ListRow, q, State::NONE.when(self.hot == Some(i), State::HOT));
                cx.text(TextRole::Body, &format!("{i} {}", ["ab", "\u{5D0}\u{5D1}", "\u{644}\u{627}"][i as usize % 3]), [q[0] + 3, q[1], q[2], q[3]], Align::Start, 0x202020);
            }
        });
        cx.target.set_clip(old);
        cx.target.fill([r[0], r[1], r[2], r[1] + 9], 0x505050);
        cx.text(TextRole::Small, "Header", [r[0] + 4, r[1], r[2], r[1] + 9], Align::Start, 0xFFFFFF);
        // over the rows, and upright in a window turned over: it does not go along
        cx.text(TextRole::Small, "stays", [area[0] + 12, area[1] + 14, area[2], area[1] + 26], Align::Start, 0xC03030);
        self.bar.paint(cx, view, Sheet::CONTENT);
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (r, before) = (cx.rect, self.bar);
        let view = Sheet::view(r);
        self.bar.follow(cx, view, Sheet::CONTENT, event);
        let used = self.bar.event(cx.env, view, Sheet::CONTENT, event);
        if used == Some(true) {
            if let Some(i) = self.hot.take() {
                let was = Sheet { bar: before, hot: None }.item(cx.env, r, i);
                cx.redraw_in(was);
            }
            self.bar.scrolled(cx, &before, view, Sheet::CONTENT, view, self.area(cx.env, r));
        }
        match event {
            _ if used.is_some() => used == Some(true),
            Event::Move { x, y } => {
                let now = (0..20).find(|i| shape::contains(self.item(cx.env, r, *i), x, y));
                for i in [core::mem::replace(&mut self.hot, now), now].into_iter().flatten() {
                    cx.redraw_in(self.item(cx.env, r, i));
                }
                true
            }
            _ => false,
        }
    }
    fn repaints_items(&self) -> bool {
        true
    }
    fn hoverable(&self) -> bool {
        true
    }
    fn clips(&self) -> bool {
        true
    }
}

/// The same at the start of the window, always as wide.
struct Fixed(Sheet);

impl Widget for Fixed {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (220, 80)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        self.0.paint(cx);
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        self.0.event(cx, event)
    }
    fn hoverable(&self) -> bool {
        true
    }
}

/// A button with a text, whose mark moves with the arrows; it opens a layer of each sort.
struct Knob {
    text: &'static str,
    at: i32,
    keys: Vec<Key>,
}

const WORDS: [&str; 5] = ["Settings", "\u{5E9}\u{5DC}\u{5D5}\u{5DD} (12)", "\u{627}\u{644}\u{633}\u{644}\u{627}\u{645}", "-5 %", "A very long label that has no room here"];

impl Knob {
    fn new(n: usize) -> Knob {
        Knob { text: WORDS[n % WORDS.len()], at: 0, keys: Vec::new() }
    }
}

impl Widget for Knob {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        ((cx.env.width(TextRole::Body, self.text) + 30).min(max.0).min(120), 24)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        cx.common(Common::Button(ButtonKind::Outlined), r, cx.state);
        shape::fill_round(cx.target, [r[0] + 2, r[1] + 2, r[0] + 9, r[1] + 9], shape::Corners { tl: 5, ..shape::Corners::all(0) }, shape::Brush::Solid(0x00AA00), Default::default());
        cx.target.gradient([r[2] - 6, r[1] + 3, r[2] - 2, r[1] + 9], 0xFF0000, 0x0000FF, uui_scene::Axis::Horizontal);
        let to = r[0] + 10 + self.at * 5;
        let now = cx.slide(1, Animation::Selection, Part::Common(Common::ListRow), [to, r[3] - 5, to + 5, r[3] - 2]);
        cx.target.fill(now, 0x3060C0);
        cx.label_text(TextRole::Body, Common::Button(ButtonKind::Outlined), cx.state, self.text, [r[0] + 12, r[1], r[2] - 8, r[3]], Align::Centre);
    }
    fn focusable(&self) -> bool {
        true
    }
    fn tip(&self) -> Option<&str> {
        Some("What it is")
    }
    fn access(&self) -> Access {
        Access::new(Role::Button, self.text)
    }
    fn cursor(&self, r: Rect, x: i32, _: i32) -> Cursor {
        if x < r[0] + 10 { Cursor::SizeDown } else { Cursor::Hand }
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let layer = |anchor| Layer { anchor, modal: false, light: true, takes_focus: false };
        match event {
            Event::Key(key, _) => {
                self.keys.push(key);
                self.at = (self.at + match key { Key::Left => -1, Key::Right => 1, _ => return false }).clamp(0, 9);
                cx.redraw();
            }
            Event::Down { button: Button::Secondary, x, y, .. } => cx.open(Knob::new(1), layer(Anchor::At(x, y))),
            Event::Up { inside: true, x, .. } if x < cx.rect[0] + 40 => cx.open(Knob::new(2), layer(Anchor::Below { r: cx.rect, match_width: false })),
            Event::Up { inside: true, .. } => cx.open(Knob::new(4), layer(Anchor::Beside(cx.rect))),
            Event::Down { .. } | Event::Up { .. } | Event::Layer(_) => {}
            _ => return false,
        }
        true
    }
}

fn board(lively: bool) -> Ui {
    let style = || -> Box<dyn Style> { if lively { Box::new(Lively::default()) } else { Box::new(Plain::default()) } };
    let mut ui = ui(style(), style(), SIZE, Scroll::new());
    let column = ui.add(ui.root(), Flex::column().pad(7).gap(4));
    for i in 0..3 {
        let row = ui.add(column, Flex::row().gap(5));
        for k in 0..2 {
            ui.add(row, Knob::new(i * 2 + k));
        }
    }
    ui.add(column, Sheet::new(true));
    ui.add(column, Sheet::new(false));
    ui
}

/// One thing somebody does, with the places of the first of the twins.
fn act(dice: &mut Dice, twins: &mut Twins, clock: &mut u32) -> String {
    let (x, y) = (dice.roll(SIZE.0), dice.roll(SIZE.1));
    let what = dice.roll(10);
    match what {
        0..=2 => twins.move_to(x, y),
        3 => twins.click(x, y),
        4 => {
            twins.at(x, |ui, x| ui.pointer_down(x, y, 1, Button::Secondary, Mods::default()));
        }
        5 | 6 => {
            let dy = dice.roll(80) - 40;
            twins.at(x, |ui, x| ui.wheel(x, y, dy));
        }
        7 => {
            let key = [Key::Left, Key::Right, Key::Tab, Key::Escape, Key::PageDown][dice.roll(5) as usize];
            twins.key(key, Mods::default());
        }
        8 => {
            // a drag: of a bar, or of nothing
            let to = dice.roll(SIZE.0);
            twins.at(x, |ui, x| ui.pointer_down(x, y, 1, Button::Main, Mods::default()));
            twins.move_to(to, y);
            twins.at(to, |ui, x| ui.pointer_up(x, y));
        }
        _ => {
            *clock += dice.roll(300) as u32;
            twins.each(|ui| ui.tick(*clock));
        }
    }
    format!("{what} at {x}, {y}")
}

#[test]
fn turned_over_twice_it_is_the_same() {
    for lively in [false, true] {
        for seed in 0..6 {
            let (mut dice, mut clock) = (Dice(seed), 1000);
            let mut twins = Twins::new(SIZE, || board(lively));
            twins.each(|ui| ui.tick(clock));
            twins.check("at first");
            for step in 0..80 {
                let what = act(&mut dice, &mut twins, &mut clock);
                twins.each(|ui| _ = ui.take_damage());
                twins.check(&format!("lively {lively}, seed {seed}, step {step}, {what}"));
                let (one, other) = twins.each(|ui| ui.cursor());
                let turned = match other {
                    Cursor::SizeUp => Cursor::SizeDown,
                    Cursor::SizeDown => Cursor::SizeUp,
                    c => c,
                };
                assert_eq!(one, turned);
            }
        }
    }
}

/// A window on the screen, painted only where it is told, whose pixels are moved.
fn follow(ui: &mut Ui, pixels: &mut [u32], what: &str) -> usize {
    let (mut slides, mut damage) = (Vec::new(), Vec::new());
    ui.take_slides(1, &mut slides, &mut damage);
    for s in &slides {
        slide(pixels, SIZE.0 as usize, s.from(), s.dx, s.dy);
    }
    for r in &damage {
        let mut t = Pixels::new(pixels, SIZE.0, SIZE.1);
        t.set_clip(*r);
        t.fill(*r, 0xFFFFFF);
        ui.paint(&mut t);
    }
    let whole = shot(SIZE.0, SIZE.1, 0xFFFFFF, |t| ui.paint(t));
    let wrong = whole.pixels.iter().zip(&*pixels).position(|(a, b)| a != b).map(|i| (i as i32 % SIZE.0, i as i32 / SIZE.0));
    assert_eq!(wrong, None, "{what}: the first pixel that is not of the whole paint; moved {slides:?}, painted {damage:?}");
    slides.iter().filter(|s| s.dx != 0).count()
}

#[test]
fn what_is_painted_in_parts_is_what_a_whole_paint_gives() {
    let mut moved = [0; 2];
    for lively in [false, true] {
        for seed in 0..10 {
            let (mut dice, mut clock) = (Dice(100 + seed), 1000);
            let mut twins = Twins::new(SIZE, || board(lively));
            let mut screens = [0, 1].map(|_| vec![0; (SIZE.0 * SIZE.1) as usize]);
            twins.each(|ui| ui.tick(clock));
            for step in 0..120 {
                let what = act(&mut dice, &mut twins, &mut clock);
                let what = format!("lively {lively}, seed {seed}, step {step}, {what}");
                moved[0] += follow(&mut twins.ltr, &mut screens[0], &what);
                moved[1] += follow(&mut twins.rtl, &mut screens[1], &format!("rtl, {what}"));
            }
        }
    }
    assert!(moved[0] > 10 && moved[1] > 10, "pixels go sideways too: {moved:?}");
}

#[test]
fn popups_are_turned_over_with_their_surfaces() {
    let room = [-300, -50, 700, 500];
    let turned = |r: Rect| [SIZE.0 - r[2], r[1], SIZE.0 - r[0], r[3]];
    let mut twins = Twins::new(SIZE, || board(true));
    twins.ltr.set_layer_room(Some(room));
    twins.rtl.set_layer_room(Some(turned(room)));
    let mut clock = 1000;
    twins.each(|ui| ui.tick(clock));
    // a menu beside, one below, and the tip
    for x in [100, 12, 60] {
        if x == 60 { twins.move_to(x, 40) } else { twins.click(x, 15) }
        for step in 0..12 {
            clock += 90;
            twins.each(|ui| ui.tick(clock));
            let (one, other) = twins.each(|ui| {
                ui.take_damage();
                ui.popups()
            });
            assert_eq!(one.len(), other.len());
            for (a, b) in one.iter().zip(&other) {
                assert_eq!((a.rect, a.body, a.offset, a.opacity), (turned(b.rect), turned(b.body), (-b.offset.0, b.offset.1), b.opacity), "{x} {step}");
                let (w, h) = (a.rect[2] - a.rect[0], a.rect[3] - a.rect[1]);
                let picture = |ui: &mut Ui, p: &PopupLayer, twice: bool| {
                    shot(w, h, 0xFF00FF, |t| {
                        let t = &mut Mirror { target: t, sum: w };
                        let t: &mut dyn Target = if twice { t } else { t.target };
                        ui.paint_popup(p.root, &mut Offset { target: t, x: p.rect[0], y: p.rect[1] });
                    })
                };
                assert!(picture(&mut twins.ltr, a, false) == picture(&mut twins.rtl, b, true), "{x} {step}");
            }
            // the last step has the popup
            assert!(step < 11 || one.last().is_some_and(|p| p.opacity == 255), "{x}: {one:?}");
        }
    }
    // the room stays where the host said it is, and the window grows to the right
    twins.each(|ui| ui.resize(SIZE.0 + 40, SIZE.1));
    twins.rtl.pointer_down(SIZE.0 + 39 - 100, 15, 1, Button::Main, Mods::default());
    twins.rtl.pointer_up(SIZE.0 + 39 - 100, 15);
    twins.rtl.tick(clock + 1000);
    twins.rtl.take_damage();
    let p = twins.rtl.popups().pop().unwrap();
    assert!(shape::intersect(p.rect, turned(room)) == p.rect, "{p:?}");
}

#[test]
fn the_doors_tell_what_is_on_the_screen() {
    let mut ui = board(false);
    let first = ui.tab_order()[0];
    let left = ui.rect(first);
    ui.set_host_direction(true);
    assert!(ui.is_rtl() && ui.env.is_rtl());
    ui.set_direction(Direction::Ltr);
    assert!(!ui.is_rtl());
    assert_eq!(ui.rect(first), left);
    ui.set_direction(Direction::Auto);
    let r = ui.rect(first);
    ui.layout();
    assert_eq!(r, [SIZE.0 - left[2], left[1], SIZE.0 - left[0], left[3]]);
    assert_partial_repaint(&mut ui, SIZE);
    // the part that shows, and nothing for what is hidden
    assert_eq!(ui.visible_part(first, [r[0], -30, SIZE.0 + 50, r[3]]), [r[0], 0, SIZE.0, r[3]]);
    ui.set_visible(first, false);
    ui.layout();
    assert_eq!((ui.rect(first), ui.visible_part(first, [0; 4])), ([0; 4], [0; 4]));
    ui.set_visible(first, true);
    ui.layout();
    // a layer of the app: its corner is at the pixel
    let menu = |ui: &mut Ui, anchor| {
        let id = ui.open_layer(Box::new(Knob::new(0)), Layer { anchor, modal: false, light: true, takes_focus: false }, None);
        let r = ui.rect(id);
        ui.close_layer(id);
        r
    };
    let at = menu(&mut ui, Anchor::At(150, 60));
    assert_eq!((at[2], at[1]), (151, 60));
    assert_eq!(menu(&mut ui, Anchor::Below { r: [100, 20, 200, 40], match_width: false })[2], 200);
    assert_eq!(menu(&mut ui, Anchor::Beside([150, 20, 200, 40]))[2], 150);
    // the keys: the arrow to the left goes on, and nothing else changes
    ui.focus_on(Some(first));
    for key in [Key::Left, Key::Right, Key::Home, Key::End, Key::PageUp] {
        ui.key(key, Mods { shift: true, ..Mods::default() });
    }
    assert_eq!(ui.get::<Knob>(first).unwrap().keys, [Key::Right, Key::Left, Key::Home, Key::End, Key::PageUp]);
}

/// Under a pointer that stands still, a window that turns over or grows shows what is there.
#[test]
fn the_pointer_stays_where_it_is() {
    let mut ui = board(false);
    let first = ui.tab_order()[0];
    let r = ui.rect(first);
    ui.pointer_move(SIZE.0 - r[0] - 2, 15);
    assert_ne!(ui.cursor(), Cursor::SizeUp);
    ui.set_direction(Direction::Rtl);
    ui.layout();
    assert_eq!(ui.cursor(), Cursor::SizeUp, "over the start of the first button");
    ui.resize(SIZE.0 + 500, SIZE.1);
    ui.layout();
    assert_eq!(ui.cursor(), Cursor::Arrow);
    ui.resize(SIZE.0, SIZE.1);
    ui.layout();
    assert_eq!(ui.cursor(), Cursor::SizeUp);
}

/// The item under it too, of a component that is where it was in the tree.
#[test]
fn the_item_under_a_pointer_that_stands_still_is_told() {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::row());
    let id = ui.add(ui.root(), Fixed(Sheet::new(true)));
    let hot = |ui: &mut Ui| ui.get::<Fixed>(id).unwrap().0.hot;
    // what a pointer that moves to the same pixel finds
    let check = |ui: &mut Ui, what: &str| {
        ui.layout();
        let told = hot(ui);
        ui.pointer_move(150, 100);
        assert_eq!(told, hot(ui), "{what}");
        assert!(told.is_some(), "{what}");
    };
    ui.pointer_move(150, 100);
    check(&mut ui, "at first");
    let first = hot(&mut ui);
    ui.set_direction(Direction::Rtl);
    check(&mut ui, "turned over");
    let turned = hot(&mut ui);
    assert_ne!(first, turned);
    ui.resize(SIZE.0 + 40, SIZE.1);
    check(&mut ui, "wider");
    assert_ne!(turned, hot(&mut ui));
    ui.resize(SIZE.0 + 40, SIZE.1 + 10);
    check(&mut ui, "higher");
    ui.resize(SIZE.0, SIZE.1);
    ui.set_direction(Direction::Ltr);
    check(&mut ui, "back");
    assert_eq!(hot(&mut ui), first);
}
