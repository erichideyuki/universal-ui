// SPDX-License-Identifier: MPL-2.0

//! The pixels of the surfaces.

mod common;

use common::*;
use uui_web::exports::*;

const SCALES: [u32; 3] = [1 << 16, 5 << 14, 2 << 16];
/// Two toolbars over the document, one of them half over the other, and one over the strip.
const LOOSE: &str = "top=home%2Flooks;loose=home%2Ftext@200,150,300;loose=view%2Fshow@260,170,200;loose=table%2Fcells@300,20,200";

fn table(p: &mut Page) {
    p.state(&Tape::new(2).u8(35).str("table").u8(1)).unwrap();
}

#[test]
fn the_strip_is_opaque_where_it_says() {
    for look in names() {
        for form in [0, 1] {
            let p = Page::new(&letter(form, ""), &look, 1 << 16);
            let top = p.frame.get("top").number();
            let (strip, tabs) = (p.surface("strip"), p.frame.get("tabs").number());
            assert_eq!(strip.rect("solid"), [0, 0, SIZE.0, top], "{look}");
            assert!(tabs > 0 && tabs <= top && strip.rect("rect")[3] >= top, "{look}");
            let c = &p.canvases["strip"];
            assert!(c.pixels[..(top * c.width) as usize].iter().all(|p| p >> 24 == 255), "{look}");
        }
    }
}

/// A shadow that is in two surfaces would be seen twice.
#[test]
fn where_toolbars_meet_their_shadow_is_seen_once() {
    for look in names() {
        let mut p = Page::new(&letter(1, LOOSE), &look, 1 << 16);
        table(&mut p);
        assert_eq!(p.keys(), ["strip", "bar:home/text", "bar:view/show", "bar:table/cells"], "{look}");
        p.same(&look);
        // each alone, over the same document
        let alone = |id: &str, form: &str| {
            let mut q = Page::new(&letter(1, form), &look, 1 << 16);
            table(&mut q);
            assert_eq!(q.keys(), ["strip", &format!("bar:{id}")]);
            q
        };
        let below = alone("home/text", "top=home%2Flooks;loose=home%2Ftext@200,150,300");
        let above = alone("view/show", "top=home%2Flooks;loose=view%2Fshow@260,170,200");
        let (a, b) = (below.surface("bar:home/text").rect("rect"), above.surface("bar:view/show").rect("rect"));
        let both = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
        assert!(both[0] < both[2] && both[1] < both[3], "{look}: {a:?} and {b:?}");
        let mut wrong = 0;
        for y in both[1]..both[3] {
            for x in both[0]..both[2] {
                let top = above.canvases["bar:view/show"].at(x - b[0], y - b[1]);
                let alpha = (top >> 24) as i32;
                // what the second one is over what the first one is over white
                let under = below.seen(x, y, 255);
                let want: Vec<i32> = (0..3).map(|i| ((top >> (8 * i) & 255) as i32 * alpha + under[i] * (255 - alpha)) / 255).collect();
                let seen = p.seen(x, y, 255);
                wrong += usize::from(seen.iter().zip(&want).any(|(a, b)| (a - b).abs() > 3));
            }
        }
        assert_eq!(wrong, 0, "{look}: pixels that are another colour, in {both:?}");
        // no pixel that is seen through is in two of them
        for y in 0..SIZE.1 {
            for x in 0..SIZE.0 {
                let n = p.surfaces().iter().filter(|s| {
                    let r = s.rect("rect");
                    x >= r[0] && y >= r[1] && x < r[2] && y < r[3] && !matches!(p.canvases[s.get("key").text()].at(x - r[0], y - r[1]) >> 24, 0 | 255)
                });
                assert!(n.count() <= 1, "{look}: ({x}, {y})");
            }
        }
    }
}

/// The app has a field on the strip: the shadow of a toolbar beside it does not hide it.
#[test]
fn what_is_around_a_toolbar_over_the_strip_is_of_the_strip() {
    let mut p = Page::new(&letter(1, LOOSE), "material", 1 << 16);
    table(&mut p);
    let r = p.surface("bar:table/cells").rect("rect");
    let c = &p.canvases["bar:table/cells"];
    let top = p.frame.get("top").number();
    assert!(r[1] < top, "it is over the strip");
    let clear = (0..c.width).filter(|x| c.at(*x, 0) == 0).count();
    assert_eq!(clear as i32, c.width, "its first row has nothing");
    assert!(c.at(c.width / 2, c.height / 2) >> 24 == 255);
}

/// What changes is painted, and nothing else is needed: at every scale, with each thing that a ribbon has.
#[test]
fn what_is_painted_in_parts_is_what_all_of_it_is() {
    for look in names() {
        for scale in SCALES {
            let what = format!("{look} at {}", f64::from(scale) / 65536.0);
            let mut p = Page::new(&letter(0, ""), &look, scale);
            p.answers(FONTS, &entries());
            for name in ["Bold", "Copy", "Fonts", "More of it", "Inside", "View", "Ruler", "Home"] {
                if p.has(name) {
                    p.click(name);
                    p.same(&format!("{what}, {name}"));
                }
            }
            p.state(&Tape::new(2).u8(41).u8(1).u8(43).str(LOOSE).u8(35).str("table").u8(1)).unwrap();
            p.same(&format!("{what}, loose"));
            for (n, on) in [(BOLD, 0), (ROWS, 0), (BORDERS, 1)] {
                p.state(&Tape::new(2).u8(33).u32(n).u8(1).u8(32).u32(n).u8(on)).unwrap();
                p.same(&format!("{what}, {n}"));
            }
            p.key(101, 2);
            p.same(&format!("{what}, the ribbon again"));
        }
    }
}

/// From one form to the other, with everything that flies.
#[test]
fn what_flies_is_the_same_too() {
    for look in ["winui", "macos", "ios", "material"] {
        let mut p = Page::moving(&letter(0, LOOSE), look);
        for _ in 0..2 {
            p.key(101, 2);
            let mut frames = 0;
            for i in 0..40 {
                p.wait(16);
                frames += usize::from(p.painted > 0);
                p.same(&format!("{look}, frame {i}"));
            }
            assert!(frames > 3, "{look}: {frames}");
        }
    }
}

#[test]
fn a_canvas_that_lost_its_image_gets_it_again() {
    let mut p = Page::new(&letter(1, LOOSE), "w10", 1 << 16);
    p.answers(FONTS, &entries());
    p.click("Fonts");
    assert_eq!(uui_tick(p.id, p.time, 0), 0);
    let before = p.canvases.clone();
    p.canvases.values_mut().for_each(|c| c.pixels.fill(0));
    uui_repaint(p.id);
    assert!(p.show());
    assert!(before.len() == 4 && before.iter().all(|(key, c)| p.canvases[key].pixels == c.pixels));
    // and a letter that was missing
    uui_fonts(p.id);
    assert!(p.show());
    p.same("other fonts");
}

/// A frame that the page did not paint is not lost.
#[test]
fn what_was_not_painted_waits() {
    let mut p = Page::new(&letter(0, ""), "w10", 1 << 16);
    p.show();
    for n in [BOLD, BORDERS] {
        give(&Tape::new(2).u8(33).u32(n).u8(1).0);
        uui_state(p.id);
        if n == BOLD {
            assert!(uui_tick(p.id, p.time, 0) != 0 && uui_frame(p.id) > 0);
        }
    }
    assert!(p.show());
    p.same("both");
}

/// What is below a menu is a document that nobody can read: no theme shows it through.
#[test]
fn no_glass() {
    for look in ["macos", "ios", "winui"] {
        let mut p = Page::new(&letter(0, ""), look, 1 << 16);
        p.answers(FONTS, &entries());
        // that the token is there, and that it does not change
        let glass = |p: &Page| said(uui_tokens(p.id)).lines().find(|l| l.starts_with("uui.effect.glass")).map(String::from);
        assert_eq!(glass(&p).as_deref(), Some("uui.effect.glass: 0"), "{look}");
        assert!(p.token("uui.effect.glass: 1"));
        assert_eq!(glass(&p).as_deref(), Some("uui.effect.glass: 0"), "{look}");
        p.click("Fonts");
        let c = &p.canvases[&p.keys()[1]];
        assert_eq!(c.at(c.width / 2, c.height / 2) >> 24, 255, "{look}: the middle is opaque");
        assert!(c.at(0, 0) >> 24 < 255, "{look}: and the corner is not");
    }
}

/// A group that opens from its button is a panel of its own, with the round corners of a menu where the menus have them.
#[test]
fn the_panel_of_a_group_has_the_corners_of_the_menus() {
    for look in ["macos", "ios", "material", "winui"] {
        let mut p = Page::new(&letter(0, ""), look, 1 << 16);
        p.resize(190);
        p.click("Text");
        let panel = p.surfaces().iter().find(|s| s.get("kind").text() == "panel").unwrap_or_else(|| panic!("{look}: {:?}", p.kinds())).get("key").text().to_owned();
        let c = &p.canvases[&panel];
        // the first row with something opaque is shorter than the middle one
        let opaque = |y: i32| (0..c.width).filter(|x| c.at(*x, y) >> 24 == 255).count();
        let first = (0..c.height).map(opaque).find(|n| *n > 0).unwrap();
        assert!(first + 6 < opaque(c.height / 2), "{look}: {first} and {}", opaque(c.height / 2));
    }
}
