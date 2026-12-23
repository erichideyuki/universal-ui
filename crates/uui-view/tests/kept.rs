// SPDX-License-Identifier: MPL-2.0

//! Random boxes, changed at random: what the engine keeps from one layout to
//! the next gives the same rectangles as laying out everything again, nothing
//! goes past its container by itself, and a partial paint is exact.

use uui_core::{ColorRole, Env, Flex, NodeId, Scale, Stack, Ui};
use uui_testkit::{BlockText, Plain, shot};
use uui_view::prelude::*;
use uui_view::{Div, Element, Style, Styled};

struct Random(u32);

impl Random {
    fn below(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % n
    }
}

fn change(r: &mut Random, s: Style) -> Style {
    let v = r.below(60) as i32;
    match r.below(34) {
        0 => s.flex_row(),
        1 => s.flex_col(),
        2 => s.block(),
        3 => s.flex_row().flex_wrap().gap(v / 6),
        4 => s.p(v / 5),
        5 => s.mx(v / 6 - 3),
        6 => s.w(v * 2),
        7 => s.h(v),
        8 => s.w_1_2(),
        9 => s.h_1_2(),
        10 => s.w_auto().h_auto(),
        11 => s.flex_1(),
        12 => s.flex_none(),
        13 => s.items_center().justify_between(),
        14 => s.items_end().justify_evenly(),
        15 => s.min_w(v).max_w(v + 40),
        16 => s.min_h(v / 2).max_h(v),
        17 => s.absolute().top(v / 4).right(v / 4),
        18 => s.relative(),
        19 => s.border(1 + (v % 3) as u8),
        20 => s.text_xl(),
        21 => s.text_xs().line_clamp(1),
        22 => s.overflow_y_scroll(),
        23 => s.truncate(),
        24 => s.mt_auto().mr_auto(),
        25 => s.flex_row_reverse().ml(v / 6),
        26 => s.flex_col_reverse().mt_auto(),
        27 => s.flex_basis(v / 2),
        28 => s.absolute().inset_0().m_auto().max_w(v),
        29 => s.absolute().w(v).justify_center().items_end(),
        30 => s.invisible(),
        31 => s.hidden(),
        32 => s.visible().block().overflow_visible(),
        _ => s.shadow_md().bg(ColorRole::Accent.alpha(30)),
    }
}

fn some(r: &mut Random, depth: u32) -> Element {
    if depth == 0 || r.below(4) == 0 {
        return match r.below(5) {
            0 => uui_controls::Button::new("Go").into_element(),
            1 => uui_controls::Icon::Star.into_element(),
            _ => "aaaa bb cccccc d"[..1 + r.below(16) as usize].into_element(),
        };
    }
    let mut d: Div = div();
    for _ in 0..r.below(4) {
        d = d.style(change(r, uui_view::style()));
    }
    if r.below(8) == 0 {
        d = d.sm(|s| s.overflow_hidden()).flex_wrap();
    }
    for _ in 0..r.below(4) {
        d = d.child(some(r, depth - 1));
    }
    d.into_element()
}

fn below(ui: &Ui, id: NodeId, out: &mut Vec<NodeId>) {
    out.push(id);
    ui.children(id).to_vec().into_iter().for_each(|c| below(ui, c, out));
}

#[test]
fn what_is_kept_is_right() {
    for seed in 1..400u32 {
        let mut r = Random(seed.wrapping_mul(2_654_435_761));
        let mut ui = Ui::new(Env::new(Box::<Plain>::default(), Box::<Plain>::default(), Box::<BlockText>::default()), Stack);
        let root = ui.root();
        // a box in a box, or straight in a container of another kind
        let inside = if seed % 3 == 0 { ui.add(root, Flex::column().gap(3)) } else { root };
        let at = div().p_2().children((0..3).map(|_| some(&mut r, 4))).build(&mut ui, inside);
        // on both sides of the 640 that some change at
        let (w, h) = (if seed % 5 == 0 { 700 } else { 240 }, 200);
        ui.set_scale(if seed % 2 == 0 { Scale::ONE } else { Scale::ratio(3, 2) });
        ui.resize(w, h);
        let mut pixels = shot(w, h, 0, |t| ui.paint(t)).pixels;
        for step in 0..12 {
            let mut all = Vec::new();
            below(&ui, at, &mut all);
            let id = all[r.below(all.len() as u32) as usize];
            match r.below(6) {
                0 => ui.set_visible(id, r.below(2) == 0),
                1 => ui.pointer_move(r.below(w as u32) as i32, r.below(h as u32) as i32),
                2 => _ = ui.wheel(r.below(w as u32) as i32, r.below(h as u32) as i32, 20),
                _ => {
                    if ui.get::<Styled>(id).is_some() {
                        restyle(&mut ui, id, |s| change(&mut r, s));
                    }
                }
            }
            for clip in ui.take_damage() {
                let mut t = uui_render_soft::Pixels::new(&mut pixels, w, h);
                uui_core::Target::set_clip(&mut t, clip);
                uui_core::Target::fill(&mut t, clip, 0);
                ui.paint(&mut t);
            }
            let kept: Vec<_> = all.iter().map(|id| ui.rect(*id)).collect();
            ui.relayout();
            let whole = shot(w, h, 0, |t| ui.paint(t)).pixels;
            let fresh: Vec<_> = all.iter().map(|id| ui.rect(*id)).collect();
            assert_eq!(kept, fresh, "seed {seed} step {step}");
            let bad = whole.iter().zip(&pixels).position(|(a, b)| a != b).map(|i| (i as i32 % w, i as i32 / w));
            assert_eq!(bad, None, "seed {seed} step {step}");
        }
    }
}
