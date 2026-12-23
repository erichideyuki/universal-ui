// SPDX-License-Identifier: MPL-2.0

//! In a multithreaded apartment clients would call from other threads: the
//! bridge answers nothing there.

#![cfg(windows)]

use std::ffi::c_void;
use std::ptr::null_mut;
use std::rc::Rc;

use uui_access_win32::{Bridge, Host, Mode};
use uui_core::{AccessAction, AccessNode, AccessText, NodeId, Rect};

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, how: u32) -> i32;
}

struct Empty;

impl Host for Empty {
    fn nodes(&self) -> Option<Vec<AccessNode>> {
        Some(Vec::new())
    }
    fn size(&self) -> (i32, i32) {
        (10, 10)
    }
    fn act(&self, _: NodeId, _: Option<usize>, _: AccessAction) -> bool {
        false
    }
    fn text(&self, _: NodeId) -> Option<AccessText> {
        None
    }
    fn write(&self, _: NodeId, _: &str) -> bool {
        false
    }
    fn to_screen(&self, r: Rect) -> Rect {
        r
    }
    fn to_client(&self, x: i32, y: i32) -> (i32, i32) {
        (x, y)
    }
    fn active(&self) -> bool {
        false
    }
}

/// Whether `WM_GETOBJECT` is answered in a thread with this apartment.
fn answers(apartment: Option<u32>) -> bool {
    let asked = std::thread::spawn(move || {
        if let Some(how) = apartment {
            // SAFETY: a new thread, and a documented kind of apartment.
            assert!(unsafe { CoInitializeEx(null_mut(), how) } >= 0);
        }
        // `OBJID_CLIENT`
        Bridge::new(0, Rc::new(Empty), Mode::Msaa).get_object(0, -4).is_some()
    });
    asked.join().unwrap()
}

#[test]
fn only_single_threaded() {
    assert!(answers(None));
    assert!(answers(Some(2)), "single-threaded");
    assert!(!answers(Some(0)), "multithreaded");
}
