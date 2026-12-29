// SPDX-License-Identifier: MPL-2.0

//! What the module asks of the page, besides the letters (`uui-text-web`). Outside the web there is no page, and a test takes its
//! place with [`host`].

use uui_core::Rect;
use uui_overlays::MenuEntry;
use uui_render_soft::Rgba;

use crate::tape;

#[cfg(target_arch = "wasm32")]
mod browser {
    use uui_render_soft::Rgba;

    #[link(wasm_import_module = "page")]
    unsafe extern "C" {
        /// Puts pixels on the canvas of the surface that is being painted, from its corner.
        pub fn put(pixels: *const Rgba, x: i32, y: i32, width: i32, height: i32);
    }

    #[link(wasm_import_module = "app")]
    unsafe extern "C" {
        /// The menu of a place, as it is now: how many bytes its tape has, or -1 when the app opens one of its own.
        pub fn ask(id: u32, place: u32) -> i32;
        /// Writes the tape of the last answer.
        pub fn take(to: *mut u8);
    }
}

/// The page of a test.
#[cfg(not(target_arch = "wasm32"))]
pub mod host {
    use std::cell::RefCell;

    use super::{Rect, Rgba};

    type Ask = Box<dyn FnMut(u32, u32) -> Option<Vec<u8>>>;
    type Put = Box<dyn FnMut(Rect, &[Rgba])>;

    thread_local! {
        static ASK: RefCell<Option<Ask>> = const { RefCell::new(None) };
        static PUT: RefCell<Option<Put>> = const { RefCell::new(None) };
    }

    /// What answers for the menu of a place, by the number of the ribbon and that of the place: a tape, or `None`.
    pub fn on_ask(f: impl FnMut(u32, u32) -> Option<Vec<u8>> + 'static) {
        ASK.set(Some(Box::new(f)));
    }

    /// What gets the pixels of [`crate::exports::uui_paint`]: where they go in the surface, row after row.
    pub fn on_put(f: impl FnMut(Rect, &[Rgba]) + 'static) {
        PUT.set(Some(Box::new(f)));
    }

    pub(super) fn ask(id: u32, place: u32) -> Option<Vec<u8>> {
        ASK.with_borrow_mut(|f| f.as_mut()?(id, place))
    }

    pub(super) fn put(r: Rect, pixels: &[Rgba]) {
        PUT.with_borrow_mut(|f| if let Some(f) = f { f(r, pixels) });
    }
}

/// Shows pixels, row after row, in the rectangle `r` of the surface that is being painted.
pub(crate) fn put(r: Rect, pixels: &[Rgba]) {
    debug_assert_eq!(pixels.len() as i32, (r[2] - r[0]) * (r[3] - r[1]));
    #[cfg(target_arch = "wasm32")]
    // SAFETY: there are as many pixels as the page is told, and it only reads them, before it returns.
    unsafe {
        browser::put(pixels.as_ptr(), r[0], r[1], r[2] - r[0], r[3] - r[1]);
    }
    #[cfg(not(target_arch = "wasm32"))]
    host::put(r, pixels);
}

/// The entries of the menu of a place of the ribbon `id`, or `None` when the app opens it: also when what it told is no menu.
pub(crate) fn ask(id: u32, place: u32) -> Option<Vec<MenuEntry>> {
    #[cfg(target_arch = "wasm32")]
    let bytes = {
        // SAFETY: only numbers go to the page, and then it writes as many bytes as it told.
        unsafe {
            let len = usize::try_from(browser::ask(id, place)).ok()?;
            let mut bytes = vec![0; len];
            browser::take(bytes.as_mut_ptr());
            bytes
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let bytes = host::ask(id, place)?;
    tape::menu(&bytes).ok()
}
