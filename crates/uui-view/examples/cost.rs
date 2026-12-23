// SPDX-License-Identifier: MPL-2.0

//! What boxes cost: `cargo run --release -p uui-view --example cost`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

use uui_controls::Label;
use uui_core::{ColorRole, Env, Flex, NodeId, Scroll, TextRole, Ui, shape::intersect};
use uui_testkit::{BlockText, Plain};
use uui_view::prelude::*;
use uui_view::{Styled, Text};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to `System` as it came.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        LIVE.fetch_add(layout.size(), Relaxed);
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

/// 1000 boxes: 250 rows of a box with three others inside, two with a text.
fn boxes(ui: &mut Ui, at: NodeId) {
    let page = div().flex_col().build(ui, at);
    for _ in 0..250 {
        h_flex().gap_2().px_3().py_1().border_b_1()
            .child(div().size(8).rounded_full().bg(ColorRole::Accent))
            .child(div().flex_1().child("A label of a row"))
            .child(div().text_color(ColorRole::TextDim).child("12"))
            .build(ui, page);
    }
}

/// The nearest with the containers there were: 250 rows and 500 labels.
fn labels(ui: &mut Ui, at: NodeId) {
    let page = ui.add(at, Flex::column());
    for _ in 0..250 {
        let row = ui.add(page, Flex::row().gap(8).pad_sides([12, 4, 12, 4]));
        let label = ui.add(row, Label::new("A label of a row"));
        ui.set_grow(label, 1);
        ui.add(row, Label::new("12").color(ColorRole::TextDim).role(TextRole::Body));
    }
}

fn measure(name: &str, build: fn(&mut Ui, NodeId)) {
    let mut best = [u128::MAX; 5];
    let mut memory = (0, 0, 0, 0);
    for _ in 0..20 {
        let mut ui = Ui::new(Env::new(Box::<Plain>::default(), Box::<Plain>::default(), Box::<BlockText>::default()), Scroll::new());
        let root = ui.root();
        ui.resize(800, 600);
        let (live, calls) = (LIVE.load(Relaxed), CALLS.load(Relaxed));
        let start = Instant::now();
        build(&mut ui, root);
        let built = start.elapsed().as_nanos();
        let after = (LIVE.load(Relaxed) - live, CALLS.load(Relaxed) - calls);
        let asked = CALLS.load(Relaxed);
        let start = Instant::now();
        ui.layout();
        let laid = start.elapsed().as_nanos();
        memory = (after.0, after.1, LIVE.load(Relaxed) - live, CALLS.load(Relaxed) - asked);
        let mut pixels = vec![0; 800 * 600];
        let mut paint = |ui: &mut Ui, clip| {
            let mut t = uui_render_soft::Pixels::new(&mut pixels, 800, 600);
            uui_core::Target::set_clip(&mut t, clip);
            let start = Instant::now();
            ui.paint(&mut t);
            start.elapsed().as_nanos()
        };
        let painted = paint(&mut ui, [0, 0, 800, 600]);
        // the whole window changes its width
        let start = Instant::now();
        ui.resize(780, 600);
        ui.layout();
        let again = start.elapsed().as_nanos();
        // one row
        let row = paint(&mut ui, intersect([0, 100, 800, 130], [0, 0, 800, 600]));
        for (b, v) in best.iter_mut().zip([built, laid, again, painted, row]) {
            *b = (*b).min(v);
        }
    }
    let us = best.map(|v| v / 1000);
    println!("{name}: build {} us, layout {} us, new width {} us, paint {} us, one row {} us; {} bytes built in {} allocations, {} after the layout, which made {}", us[0], us[1], us[2], us[3], us[4], memory.0, memory.1, memory.2, memory.3);
}

fn main() {
    println!("a box is {} bytes and a text {} bytes, besides the node of the tree", size_of::<Styled>(), size_of::<Text>());
    measure("1000 boxes, 500 texts", boxes);
    measure("250 rows, 500 labels ", labels);
}
