// SPDX-License-Identifier: MPL-2.0

//! What scrolls is moved by the host (`Ui::take_slides`): what goes along, what
//! stands still, and when all is painted instead. After every step the screen is
//! what a whole paint gives.

use uui_core::*;
use uui_render_soft::{Pixels, slide};
use uui_scene::Axis;
use uui_testkit::{Lively, Plain, shot, ui};

const SIZE: (i32, i32) = (200, 400);
const WHOLE: i32 = SIZE.0 * SIZE.1;

/// A window that moves its pixels, on a screen that dithers by blocks of `tile`.
struct Screen {
    ui: Ui,
    pixels: Vec<u32>,
    tile: i32,
    slides: Vec<Slide>,
    clock: u32,
}

impl Screen {
    fn of(style: impl Style + Clone + 'static, root: impl Widget) -> Screen {
        Screen { ui: ui(Box::new(style.clone()), Box::new(style), SIZE, root), pixels: vec![0; WHOLE as usize], tile: 1, slides: Vec::new(), clock: 1000 }
    }

    fn plain(root: impl Widget) -> Screen {
        Screen::of(Plain::default(), root)
    }

    /// Moves, paints and compares; how many pixels were painted.
    fn paint(&mut self) -> i32 {
        let (mut damage, mut area) = (Vec::new(), 0);
        self.ui.take_slides(self.tile, &mut self.slides, &mut damage);
        for s in &self.slides {
            slide(&mut self.pixels, SIZE.0 as usize, s.from(), s.dx, s.dy);
        }
        for r in damage {
            let mut t = Pixels::new(&mut self.pixels, SIZE.0, SIZE.1);
            t.set_clip(r);
            t.fill(r, 0xFFFFFF);
            self.ui.paint(&mut t);
            area += (r[2] - r[0]) * (r[3] - r[1]);
        }
        let whole = shot(SIZE.0, SIZE.1, 0xFFFFFF, |t| self.ui.paint(t));
        let wrong = (0..WHOLE).filter(|i| whole.pixels[*i as usize] != self.pixels[*i as usize]).map(|i| (i % SIZE.0, i / SIZE.0)).next();
        assert_eq!(wrong, None, "the first pixel that is not of the whole paint; moved {:?}", self.slides);
        area
    }

    fn after(&mut self, ms: u32) -> i32 {
        self.clock += ms;
        self.ui.tick(self.clock);
        self.paint()
    }

    /// A turn of the wheel that has to move pixels, and few are painted.
    fn moves(&mut self, dy: i32) {
        assert!(self.ui.wheel(20, 60, dy));
        let painted = self.paint();
        assert_eq!(self.slides.iter().map(|s| (s.dx, s.dy)).collect::<Vec<_>>(), [(0, -dy)]);
        assert!(painted < WHOLE / 2, "{painted} pixels painted");
    }

    /// One where all of it has to be painted.
    fn paints(&mut self, dy: i32) {
        assert!(self.ui.wheel(20, 60, dy));
        self.paint();
        assert_eq!(self.slides, []);
    }
}

/// What a component under or over what scrolls paints.
#[derive(Clone, Copy, Default, PartialEq)]
enum Look {
    #[default]
    Nothing,
    Flat,
    Gradient,
    Pattern,
    /// A frame over its children.
    Over,
}

fn look(cx: &mut Paint<'_>, look: Look) {
    let r = cx.rect;
    match look {
        Look::Nothing | Look::Over => {}
        Look::Flat => cx.target.fill(r, 0xDDEEFF),
        Look::Gradient => cx.target.gradient(r, 0, 0xFFFFFF, Axis::Vertical),
        Look::Pattern => cx.target.pattern(r, &[1, 2, 4, 8, 16, 32, 64, 128], (0, 0), 0, Some(0xFFFFFF)),
    }
}

/// Gives all its room to each of its children.
struct Under(Look);

impl Widget for Under {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        for k in cx.kids() {
            cx.place(k, r);
        }
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        look(cx, self.0);
    }
    fn paint_over(&self, cx: &mut Paint<'_>) {
        if self.0 == Look::Over {
            let [l, t, r, b] = cx.rect;
            for side in [[l, t, r, t + 3], [l, b - 3, r, b], [l, t, l + 3, b], [r - 3, t, r, b]] {
                cx.target.fill(side, 0x804020);
            }
            cx.target.fill([l + 40, t + 70, l + 50, t + 80], 0x804020);
        }
    }
}

/// A box of a height, that changes its colour when it is told and tells something.
struct Block {
    height: i32,
    on: bool,
    look: Look,
    tip: bool,
}

fn block(height: i32) -> Block {
    Block { height, on: false, look: Look::Nothing, tip: false }
}

impl Widget for Block {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0.min(400), self.height)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        look(cx, self.look);
        // no two rows of it are the same
        for y in 0..self.height {
            cx.target.fill([r[0] + 4 + y * 7 % 90, r[1] + y, r[0] + 14 + y * 7 % 90, r[1] + y + 1], if self.on { 0xCC0000 } else { 0x204060 + y as u32 });
        }
        if cx.state.has(State::HOT) {
            cx.target.fill([r[0], r[1], r[0] + 3, r[3]], 0x00AA00);
        }
    }
    fn hoverable(&self) -> bool {
        true
    }
    fn tip(&self) -> Option<&str> {
        self.tip.then_some("What this is")
    }
}

/// `n` boxes of 30 in an area that scrolls, over something.
fn blocks(s: &mut Screen, at: NodeId, n: i32) -> Vec<NodeId> {
    let scroll = s.ui.add(at, Scroll::new());
    s.ui.set_grow(scroll, 1);
    let column = s.ui.add(scroll, Flex::column());
    let all = (0..n).map(|_| s.ui.add(column, block(30))).collect();
    s.paint();
    all
}

fn over(look: Look) -> Screen {
    let mut s = Screen::plain(Under(look));
    let root = s.ui.root();
    blocks(&mut s, root, 40);
    s
}

const HEAD: i32 = 20;

/// Rows that a component paints, with a header that stays.
#[derive(Default)]
struct Rows {
    bar: ScrollBar,
    hot: Option<i32>,
    chosen: i32,
    look: Look,
}

impl Rows {
    const CONTENT: i32 = 60 * 16;

    fn view(r: Rect) -> Rect {
        [r[0], r[1] + HEAD, r[2], r[3]]
    }
    fn area(&self, env: &Env, r: Rect) -> Rect {
        let v = Rows::view(r);
        [v[0], v[1], v[2] - self.bar.thickness(env, v, Rows::CONTENT), v[3]]
    }
    fn row(&self, env: &Env, r: Rect, i: i32) -> Rect {
        let a = self.area(env, r);
        let y = a[1] + i * 16 - self.bar.now(env).offset(Rows::view(r), Rows::CONTENT);
        [a[0], y, a[2], y + 16]
    }
}

impl Widget for Rows {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, view, area) = (cx.rect, Rows::view(cx.rect), self.area(cx.env, cx.rect));
        cx.target.fill(r, 0xFFFFFF);
        self.bar.glide_rows(cx, view, Rows::CONTENT, view, area);
        let old = cx.target.clip();
        cx.target.set_clip(shape::intersect(old, area));
        cx.in_scroll(|cx| {
            for i in 0..60 {
                let q = self.row(cx.env, r, i);
                if self.look != Look::Nothing {
                    look(&mut Paint { target: &mut *cx.target, env: &mut *cx.env, rect: q, child_rects: &[], state: State::NONE, focused: false, inherited: cx.inherited }, self.look);
                }
                cx.common(Common::ListRow, q, State::NONE.when(self.hot == Some(i), State::HOT).when(self.chosen == i, State::SELECTED));
                cx.target.fill([q[0] + 5 + i, q[1] + 4, q[0] + 9 + 2 * i, q[1] + 9], 0x336699);
            }
        });
        cx.target.set_clip(old);
        // over the rows, as one that has a shadow would be
        cx.target.fill([r[0], r[1], r[2], r[1] + HEAD + 2], 0x505050);
        self.bar.paint(cx, view, Rows::CONTENT);
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (r, before) = (cx.rect, self.bar);
        let used = self.bar.event(cx.env, Rows::view(r), Rows::CONTENT, event);
        if used == Some(true) {
            let was = Rows { bar: before, ..Rows::default() };
            if let Some(i) = self.hot.take() {
                cx.redraw_in(was.row(cx.env, r, i));
            }
            self.bar.scrolled(cx, &before, Rows::view(r), Rows::CONTENT, Rows::view(r), self.area(cx.env, r));
        }
        match event {
            _ if used.is_some() => return used == Some(true),
            Event::Move { y, .. } => {
                let now = (0..60).find(|i| { let q = self.row(cx.env, r, *i); (q[1]..q[3]).contains(&y) });
                for i in [core::mem::replace(&mut self.hot, now), now].into_iter().flatten() {
                    cx.redraw_in(self.row(cx.env, r, i));
                }
            }
            Event::Item(i) => {
                let old = core::mem::replace(&mut self.chosen, i as i32);
                for i in [old, self.chosen] {
                    cx.redraw_in(self.row(cx.env, r, i));
                }
            }
            _ => return false,
        }
        true
    }
    fn repaints_items(&self) -> bool {
        true
    }
    fn hoverable(&self) -> bool {
        true
    }
}

fn rows(look: Look) -> (Screen, NodeId) {
    let mut s = Screen::plain(Under(Look::Flat));
    let root = s.ui.root();
    let id = s.ui.add(root, Rows { look, ..Rows::default() });
    s.paint();
    (s, id)
}

#[test]
fn only_what_comes_in_and_the_bar_are_painted() {
    let mut s = over(Look::Flat);
    s.ui.wheel(20, 60, 30);
    let (bar, painted) = (s.ui.env.size(Size::ScrollBar), s.paint());
    assert_eq!(s.slides, [Slide { root: None, area: [0, 0, SIZE.0 - bar, SIZE.1], dx: 0, dy: -30 }]);
    // and the box that is lit now, for 30 rows
    assert!(painted <= (SIZE.0 - bar) * 90 + bar * SIZE.1, "{painted}");
    s.moves(17);
    s.moves(-40);
    // nothing is left to do
    assert!(!s.ui.needs_paint());
    assert_eq!(s.paint(), 0);
}

#[test]
fn rows_go_and_their_header_stays() {
    let (mut s, id) = rows(Look::Nothing);
    s.moves(48);
    assert_eq!(s.slides[0].area[1], HEAD, "the header is out of what moves");
    s.moves(-3);
    // the row under a pointer that stands still, and the marks, in one frame with the wheel
    s.ui.send(id, Event::Item(5));
    s.moves(20);
    s.ui.wheel(20, 60, 20);
    s.ui.send(id, Event::Item(7));
    s.paint();
    assert_eq!(s.slides.len(), 1);
    s.ui.pointer_move(20, 90);
    s.moves(33);
}

#[test]
fn steps_of_one_frame_add_up() {
    let mut s = over(Look::Flat);
    s.ui.wheel(20, 60, 30);
    s.ui.wheel(20, 60, 12);
    s.paint();
    assert_eq!((s.slides.len(), s.slides[0].dy), (1, -42));
    s.ui.wheel(20, 60, 25);
    s.ui.wheel(20, 60, -40);
    s.paint();
    assert_eq!((s.slides.len(), s.slides[0].dy), (1, 15));
    // there and back: nothing moves, and what came and went is painted
    s.ui.wheel(20, 60, 30);
    s.ui.wheel(20, 60, -30);
    s.paint();
    assert_eq!(s.slides, []);
}

#[test]
fn what_waited_to_be_painted_goes_along() {
    let mut s = Screen::plain(Under(Look::Flat));
    let root = s.ui.root();
    let all = blocks(&mut s, root, 40);
    for dy in [25, -10, 60] {
        // before, and after
        let on = |s: &mut Screen, i: usize| {
            let b = s.ui.get_mut::<Block>(all[i]).unwrap();
            b.on = !b.on;
        };
        on(&mut s, 2);
        s.ui.wheel(20, 60, dy);
        on(&mut s, 3);
        s.ui.wheel(20, 60, 5);
        s.paint();
        // the layout of what changed is done again: it may be painted whole, and is right
    }
    let (mut s, id) = rows(Look::Nothing);
    s.ui.send(id, Event::Item(4));
    s.moves(40);
    s.moves(-40);
}

#[test]
fn a_step_larger_than_the_area_is_painted() {
    let mut s = over(Look::Flat);
    s.paints(SIZE.1 + 5);
    let (mut s, _) = rows(Look::Nothing);
    s.paints(SIZE.1);
}

#[test]
fn what_opened_over_it_is_painted_where_it_is_and_where_it_went() {
    for modal in [false, true] {
        let mut s = over(Look::Flat);
        let how = Layer { anchor: Anchor::At(60, 70), modal, light: !modal, takes_focus: false };
        let layer = s.ui.open_layer(Box::new(Flex::column()), how, None);
        s.ui.add(layer, block(24));
        s.paint();
        let list = s.ui.children(s.ui.root())[0];
        // not by the wheel, which a modal layer stops
        s.ui.send(list, Event::Wheel(20));
        s.paint();
        assert_eq!(s.slides.len(), 1, "modal {modal}");
        s.ui.send(list, Event::Wheel(-7));
        s.paint();
        // it scrolls and closes, and closes and scrolls, in one frame
        s.ui.send(list, Event::Wheel(20));
        s.ui.close_layer(layer);
        s.paint();
        let layer = s.ui.open_layer(Box::new(Flex::column()), how, None);
        s.ui.add(layer, block(24));
        s.paint();
        s.ui.close_layer(layer);
        s.ui.send(list, Event::Wheel(-20));
        s.paint();
    }
}

#[test]
fn a_tooltip_over_it_stands_still() {
    let mut s = Screen::plain(Under(Look::Flat));
    let root = s.ui.root();
    let all = blocks(&mut s, root, 40);
    s.ui.get_mut::<Block>(all[1]).unwrap().tip = true;
    s.after(0);
    s.ui.pointer_move(20, 40);
    s.after(2000);
    let before = s.pixels.clone();
    let list = s.ui.children(root)[0];
    s.ui.send(list, Event::Wheel(3));
    s.paint();
    assert_ne!(before, s.pixels);
    s.ui.send(list, Event::Wheel(20));
    s.paint();
    s.after(2000);
}

#[test]
fn what_is_below_has_to_be_the_same_after_it() {
    // one colour from side to side, whichever, and a frame over the children
    for look in [Look::Nothing, Look::Flat, Look::Over] {
        over(look).moves(30);
    }
    for look in [Look::Gradient, Look::Pattern] {
        let mut s = over(look);
        s.paints(30);
        s.paints(8);
    }
}

#[test]
fn what_is_dithered_moves_by_whole_blocks() {
    let (mut s, _) = rows(Look::Gradient);
    s.moves(7);
    s.tile = 4;
    s.moves(8);
    s.paints(7);
    s.moves(-12);
    // and a pattern of the window on any screen
    let (mut s, _) = rows(Look::Pattern);
    s.moves(16);
    s.paints(12);
    // in nodes too
    let mut s = Screen::plain(Under(Look::Flat));
    let root = s.ui.root();
    let all = blocks(&mut s, root, 40);
    s.ui.get_mut::<Block>(all[1]).unwrap().look = Look::Gradient;
    s.paint();
    s.tile = 4;
    s.moves(8);
    s.paints(7);
}

#[test]
fn one_inside_the_other() {
    let mut s = Screen::plain(Scroll::new());
    let root = s.ui.root();
    let column = s.ui.add(root, Flex::column());
    s.ui.add(column, block(50));
    /// As high as it is told, with an area inside.
    struct High;
    impl Widget for High {
        fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
            (max.0, 70)
        }
        fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
            for k in cx.kids() {
                cx.place(k, r);
            }
        }
    }
    let high = s.ui.add(column, High);
    let inner = s.ui.add(high, Scroll::new());
    let inside = s.ui.add(inner, Flex::column());
    for _ in 0..9 {
        s.ui.add(inside, block(30));
    }
    s.ui.add(column, block(600));
    s.paint();
    for (a, b) in [(inner, root), (root, inner)] {
        for (first, second) in [(12, 20), (-5, -20), (9, 9), (-16, -9)] {
            s.ui.send(a, Event::Wheel(first));
            s.ui.layout();
            s.ui.send(b, Event::Wheel(second));
            s.paint();
        }
    }
    s.ui.send(inner, Event::Wheel(10));
    s.paint();
    assert_eq!(s.slides.len(), 1);
}

#[test]
fn few_areas_at_once() {
    let mut s = Screen::plain(Flex::column());
    let root = s.ui.root();
    let all: Vec<NodeId> = (0..6)
        .map(|_| {
            let a = s.ui.add(root, Scroll::new());
            s.ui.set_grow(a, 1);
            let column = s.ui.add(a, Flex::column());
            s.ui.add(column, block(200));
            a
        })
        .collect();
    s.paint();
    for (i, a) in all.iter().enumerate() {
        for b in &all[..=i] {
            s.ui.send(*b, Event::Wheel(2));
        }
        s.paint();
        assert!(s.slides.len() <= 4);
        assert!(!s.slides.is_empty(), "{a:?}");
    }
}

#[test]
fn what_is_on_its_way_over_it_or_with_it_is_painted() {
    // a layer that fades in, with something that scrolls
    let mut s = Screen::of(Lively::default(), Under(Look::Flat));
    s.after(0);
    let how = Layer { anchor: Anchor::Centre, modal: true, light: false, takes_focus: true };
    let layer = s.ui.open_layer(Box::new(Under(Look::Flat)), how, None);
    blocks(&mut s, layer, 40);
    s.after(50);
    let list = s.ui.children(layer)[0];
    s.ui.send(list, Event::Wheel(20));
    s.after(16);
    assert_eq!(s.slides, []);
    // there: it glides, and the pixels of each frame are moved
    s.after(1000);
    s.ui.send(list, Event::Wheel(40));
    let mut moved = 0;
    for _ in 0..30 {
        s.after(16);
        moved += s.slides.iter().map(|s| s.dy).sum::<i32>();
    }
    assert_eq!(moved, -40);
}

#[test]
fn a_press_that_shows_stays_with_what_was_pressed() {
    let mut s = Screen::of(Lively::default(), Under(Look::Flat));
    let root = s.ui.root();
    let id = s.ui.add(root, Rows::default());
    s.after(0);
    for ms in [0, 16, 60, 300] {
        s.ui.pointer_down(20, 90, 1, Button::Main, Mods::default());
        s.ui.pointer_up(20, 90);
        s.after(ms);
        s.ui.wheel(20, 90, 10);
        s.after(ms);
        s.ui.send(id, Event::Item(ms as usize / 16));
        for _ in 0..12 {
            s.after(16);
        }
    }
}

#[test]
fn a_host_that_does_not_ask_paints_all_of_it() {
    let mut s = over(Look::Flat);
    s.ui.wheel(20, 60, 30);
    let area: i32 = s.ui.take_damage().iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum();
    assert_eq!(area, WHOLE);
    // it was told once
    s.ui.take_slides(1, &mut s.slides, &mut Vec::new());
    assert_eq!(s.slides, []);
    // a paint that nobody asked for counts for all too
    s.ui.wheel(20, 60, 30);
    shot(SIZE.0, SIZE.1, 0, |t| s.ui.paint(t));
    assert!(!s.ui.needs_paint());
}

#[test]
fn a_window_of_another_size_moves_nothing() {
    let mut s = over(Look::Flat);
    s.ui.wheel(20, 60, 30);
    s.ui.layout();
    s.ui.resize(100, 50);
    let mut damage = Vec::new();
    s.ui.take_slides(1, &mut s.slides, &mut damage);
    assert_eq!((s.slides.len(), damage), (0, vec![[0, 0, 100, 50]]));
}

#[test]
fn a_popup_moves_on_its_own_surface() {
    let mut s = over(Look::Flat);
    s.ui.set_layer_room(Some([-100, -100, 400, 400]));
    let popup = |s: &mut Screen, look| {
        let layer = s.ui.open_layer(Box::new(Under(look)), Layer { anchor: Anchor::At(20, 20), modal: false, light: true, takes_focus: false }, None);
        let list = s.ui.add(layer, Scroll::new());
        s.ui.add(list, block(900));
        (layer, list)
    };
    let (layer, inside) = popup(&mut s, Look::Flat);
    let mut damage = Vec::new();
    s.ui.take_slides(1, &mut s.slides, &mut damage);
    s.ui.send(inside, Event::Wheel(20));
    s.ui.take_slides(1, &mut s.slides, &mut damage);
    assert_eq!(s.slides.iter().map(|s| (s.root, s.dy)).collect::<Vec<_>>(), [(Some(layer), -20)]);
    assert!(s.ui.popups().iter().any(|p| p.root == Some(layer)), "the name is that of the popup");
    // what is in the window moves, and the popup over it is not on its pixels
    let list = s.ui.children(s.ui.root())[0];
    s.ui.send(list, Event::Wheel(20));
    s.ui.take_slides(1, &mut s.slides, &mut damage);
    assert_eq!(s.slides.iter().map(|s| s.root).collect::<Vec<_>>(), [None]);
    // nothing under the rows: what is there is not known to be flat
    s.ui.close_layer(layer);
    let (_, inside) = popup(&mut s, Look::Nothing);
    s.ui.take_slides(1, &mut s.slides, &mut damage);
    s.ui.send(inside, Event::Wheel(20));
    s.ui.take_slides(1, &mut s.slides, &mut damage);
    assert_eq!(s.slides, []);
    assert!(!damage.is_empty());
}
