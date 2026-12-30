// SPDX-License-Identifier: MPL-2.0

//! The digest of the drawings of the tests as a WebAssembly module, for `tools/paint-digest.mjs`.

#[path = "../tests/scenes/mod.rs"]
mod scenes;

/// What it is here.
// SAFETY: the only function of this name in the module.
#[unsafe(no_mangle)]
pub extern "C" fn digest() -> u64 {
    scenes::whole_digest()
}

/// What it has to be.
// SAFETY: as above.
#[unsafe(no_mangle)]
pub extern "C" fn expected() -> u64 {
    scenes::DIGEST
}

/// Paints the text of a page and says how many masks it made: with an empty cache, or with what it had from the last time.
// SAFETY: as above.
#[unsafe(no_mangle)]
pub extern "C" fn page(cached: u32) -> usize {
    thread_local! {
        static KEPT: std::cell::RefCell<(uui_paint::Cache, Vec<u32>)> = std::cell::RefCell::default();
    }
    KEPT.with_borrow_mut(|(cache, pixels)| {
        if cached == 0 {
            *cache = uui_paint::Cache::new();
        }
        let (w, h) = scenes::PAGE;
        pixels.clear();
        pixels.resize((w * h) as usize, 0xFF_FFFF);
        scenes::page_text(&mut uui_paint::Painter::new(&mut uui_render_soft::Pixels::new(pixels, w, h), cache));
        cache.glyphs_made()
    })
}
