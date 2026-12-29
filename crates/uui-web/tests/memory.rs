// SPDX-License-Identifier: MPL-2.0

//! The memory of the module: what a ribbon leaves when it is closed, and what a long use holds.

mod common;

use common::*;
use uui_memory::{does_not_grow, nothing_left};

#[global_allocator]
static MEMORY: uui_memory::Counting = uui_memory::Counting;

const LOOKS: [&str; 5] = ["material", "winui", "macos", "w10", "w9x"];

fn round(p: &mut Page) {
    p.answers(FONTS, &entries());
    for name in ["Bold", "Fonts", "One", "View", "Home"] {
        p.click(name);
    }
    p.click_menu(BORDERS_MENU);
    p.host_closed();
    p.state(&Tape::new(2).u8(35).str("table").u8(1).u8(41).u8(1).u8(43).str("top=home%2Ftext;loose=home%2Flooks@200,200,300")).unwrap();
    p.click("Bold");
    p.wait(48);
    p.state(&Tape::new(2).u8(35).str("table").u8(0).u8(41).u8(0)).unwrap();
    // what the page of the test notes
    p.told();
    p.asked.take();
}

/// What the module keeps for the next one is what it had: the buffers, and the room of the last tape.
#[test]
fn a_hundred_ribbons_leave_nothing() {
    for look in LOOKS {
        does_not_grow(look, 100, || {
            let mut p = Page::new(&letter(0, ""), look, 1 << 16);
            p.click("Bold");
            drop(p);
            clean();
        });
        nothing_left(look, || {
            let mut p = Page::new(&letter(0, ""), look, 1 << 16);
            round(&mut p);
            drop(p);
            clean();
        });
    }
}

/// Lets go of what the page of the test holds.
fn clean() {
    uui_web::page::host::on_ask(|_, _| None);
    uui_web::page::host::on_put(|_, _| {});
}

#[test]
fn a_long_use_does_not_grow() {
    for look in ["material", "w9x"] {
        let mut p = Page::new(&letter(0, ""), look, 1 << 16);
        // the numbers of a thousand things that were open are kept
        (0..1200).for_each(|_| round(&mut p));
        does_not_grow(look, 60, || round(&mut p));
    }
}
