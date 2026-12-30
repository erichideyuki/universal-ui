// SPDX-License-Identifier: MPL-2.0

//! How long the drawing by program takes, on a page of A4 at 96 dots an inch:
//!   cargo run --release -p uui-bench --example paint

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

use uui_paint::{Cache, Filter, Painter};
use uui_render_soft::{Bands, Pixels};
use uui_scene::{Image, ImageAlpha, Target};

#[path = "../../uui-paint/tests/scenes/mod.rs"]
mod scenes;
use scenes::{PAGE, curved_paths, page_text};

/// Counts what is asked of the system.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to `System` as it came.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        PEAK.fetch_max(LIVE.fetch_add(layout.size(), Relaxed) + layout.size(), Relaxed);
        // SAFETY: as asked.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        // SAFETY: as asked.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The middle one of many times, in milliseconds.
fn time(what: &str, mut f: impl FnMut()) {
    let mut times: Vec<f64> = (0..41)
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("{what:<56} {:>8.2} ms", times[times.len() / 2]);
}

fn main() {
    let (w, h) = PAGE;
    let mut pixels = vec![0xFF_FFFFu32; (w * h) as usize];
    let mut whole = |cache: &mut Cache, draw: &mut dyn FnMut(&mut Painter<'_>)| {
        let mut t = Pixels::new(&mut pixels, w, h);
        t.fill([0, 0, w, h], 0xFF_FFFF);
        draw(&mut Painter::new(&mut t, cache));
    };
    let mut cache = Cache::new();
    time("a white page", || whole(&mut cache, &mut |_| {}));
    time("3,000 letters, empty cache", || {
        cache = Cache::new();
        whole(&mut cache, &mut page_text);
    });
    println!("  {} masks, {} KB", cache.glyphs_made(), cache.glyph_bytes() / 1024);
    time("3,000 letters, from the cache", || whole(&mut cache, &mut page_text));
    time("3,000 letters, each from its outline", || {
        // a cache that keeps one mask at a time
        let mut none = Cache::with_limit(0);
        whole(&mut none, &mut page_text);
    });
    time("200 curved paths, filled", || whole(&mut cache, &mut |p| curved_paths(p, false)));
    time("200 curved paths, stroked", || whole(&mut cache, &mut |p| curved_paths(p, true)));
    let mut bands = Bands::<u32>::new();
    let mut strips = |cache: &mut Cache, draw: &mut dyn FnMut(&mut Painter<'_>)| {
        bands.release();
        let before = LIVE.load(Relaxed);
        PEAK.store(before, Relaxed);
        bands.paint(PAGE, &[[0, 0, w, h]], 0xFF_FFFF, |t| draw(&mut Painter::new(t, cache)), |_, pixels, _| _ = black_box(pixels[0]));
        PEAK.load(Relaxed) - before
    };
    let mut memory = [0; 2];
    time("by strips: 3,000 letters, from the cache", || memory[0] = strips(&mut cache, &mut page_text));
    time("by strips: 200 curved paths, filled", || memory[1] = strips(&mut cache, &mut |p| curved_paths(p, false)));
    println!("  {} KB at most of strips and list with the letters, {} KB with the paths", memory[0] / 1024, memory[1] / 1024);
    let photo: Vec<u32> = (0..4000 * 3000u32).map(|i| i.wrapping_mul(0x9E37_79B1)).collect();
    let image = Image { width: 4000, height: 3000, stride: 4000, alpha: ImageAlpha::Opaque, pixels: &photo };
    time("a picture of 4000 x 3000 on 600 x 450", || whole(&mut cache, &mut |p| p.image(&image, [0.0, 0.0, 4000.0, 3000.0], [90.5, 90.5, 690.5, 540.5], Filter::Smooth)));
    time("the same pixels of it, 600 x 450", || whole(&mut cache, &mut |p| p.image(&image, [0.0, 0.0, 600.0, 450.0], [90.5, 90.5, 690.5, 540.5], Filter::Smooth)));
}
