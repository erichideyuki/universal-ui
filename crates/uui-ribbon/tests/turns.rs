// SPDX-License-Identifier: MPL-2.0

//! Another tab is chosen: the mark and the groups on their way (`docs/ribbon.md` §2.2, "Another tab").

mod common;

use common::*;
use uui_core::*;
use uui_ribbon::*;
use uui_testkit::{Shot, shot_ui};

const SIZE: (i32, i32) = (1100, 400);
/// A frame, in ms.
const FRAME: u32 = 16;

/// A window whose clock goes, with the picture as a host keeps it.
struct Moving {
    w: Window,
    kept: Kept,
    time: u32,
}

impl Moving {
    fn new(style: &str) -> Moving {
        let mut w = Window::new(style, SIZE);
        w.ui.tick(0);
        let kept = w.keep();
        let mut m = Moving { w, kept, time: 0 };
        m.run(40);
        m
    }

    /// The next frame: what changed, over the kept picture, is a paint of all of it.
    fn frame(&mut self, what: &str) -> Shot {
        self.time += FRAME;
        self.w.ui.tick(self.time);
        self.w.same(&mut self.kept, &format!("{what} at {}", self.time));
        shot_ui(&mut self.w.ui, SIZE)
    }

    fn run(&mut self, frames: u32) {
        for _ in 0..frames {
            self.frame("on the way");
        }
    }

    /// Where the groups are painted, without the line around them.
    fn area(&mut self) -> Rect {
        let r = self.w.all("Home").into_iter().chain(self.w.all("Insert")).chain(self.w.all("View")).find(|n| n.access.role == Role::TabPanel).expect("a panel").rect;
        [r[0] + 20, r[1] + 12, r[2] - 20, r[1] + 60]
    }
}

/// How a window shows a tab with nothing on its way.
fn rest(style: &str, tab: &str) -> Shot {
    let mut w = Window::new(style, SIZE);
    if tab != "Home" {
        w.click(tab);
        w.ui.pointer_leave();
    }
    shot_ui(&mut w.ui, SIZE)
}

/// What `now` shows in `clip` is the picture at rest, moved by `by`.
fn is_moved(now: &Shot, rest: &Shot, area: Rect, clip: Rect, by: i32) -> bool {
    let q = shape::intersect(shape::intersect(area, clip), [area[0] + by, area[1], area[2] + by, area[3]]);
    (q[1]..q[3]).all(|y| (q[0]..q[2]).all(|x| now.at(x, y) == rest.at(x - by, y)))
}

/// How far `now` is, in `area`, from the picture at rest; `None` when it is another thing.
fn away(now: &Shot, rest: &Shot, area: Rect) -> Option<i32> {
    // the nearest one, for a picture that is empty at an end
    (0..=210).flat_map(|d| [d, -d]).find(|by| is_moved(now, rest, area, area, *by))
}

#[test]
fn the_groups_go_to_one_side_and_the_others_come_from_the_other() {
    let (home, insert) = (rest("winui", "Home"), rest("winui", "Insert"));
    for (first, then, way) in [("Home", "Insert", 1), ("Insert", "Home", -1)] {
        let mut m = Moving::new("winui");
        if first != "Home" {
            m.w.click(first);
            m.run(60);
        }
        let area = m.area();
        m.w.click(then);
        m.w.ui.pointer_leave();
        let (old, new) = if first == "Home" { (&home, &insert) } else { (&insert, &home) };
        let (mut gone, mut come) = (Vec::new(), Vec::new());
        for _ in 0..40 {
            let now = m.frame(then);
            match away(&now, old, area) {
                Some(by) if come.is_empty() => gone.push(by * way),
                _ => come.push(away(&now, new, area).unwrap_or_else(|| panic!("neither {first} nor {then} at {}", m.time)) * way),
            }
        }
        // 150 ms and 300 ms, in frames
        assert!((8..=10).contains(&gone.len()), "{first} {then}: {gone:?}");
        assert!(gone.is_sorted_by(|a, b| a >= b) && *gone.last().unwrap() < -40 && gone.iter().all(|v| *v >= -150), "{first} goes: {gone:?}");
        assert!(come.is_sorted_by(|a, b| a >= b) && (80..=200).contains(&come[0]) && come[come.len() - 1] == 0, "{then} comes: {come:?}");
        assert!(come.iter().filter(|v| **v != 0).count() <= 19, "{then} is there in time: {come:?}");
    }
}

#[test]
fn a_third_tab_goes_on_from_where_the_first_is() {
    let home = rest("winui", "Home");
    let mut m = Moving::new("winui");
    let area = m.area();
    m.w.click("Insert");
    m.w.ui.pointer_leave();
    let mut last = 0;
    for _ in 0..7 {
        last = away(&m.frame("Insert"), &home, area).expect("Home goes");
    }
    assert!(last < -20, "{last}");
    m.w.click("View");
    m.w.ui.pointer_leave();
    for _ in 0..6 {
        let now = away(&m.frame("View"), &home, area).expect("Home still goes");
        assert!(now <= last, "it went back from {last} to {now}");
        last = now;
    }
    m.run(60);
    let now = m.frame("View");
    assert_eq!(away(&now, &rest("winui", "View"), area), Some(0));
}

#[test]
fn what_is_chosen_is_there_for_the_pointer_from_the_first_moment() {
    let mut still = Window::new("winui", SIZE);
    still.click("Insert");
    let place = still.find("Table").rect;
    let mut m = Moving::new("winui");
    m.w.click("Insert");
    m.frame("Insert");
    assert_eq!(m.w.find("Table").rect, place);
    assert!(!m.w.has("Bold"));
    m.w.click("Picture");
    assert_eq!(m.w.commands().len(), 1);
}

#[test]
fn a_change_of_form_ends_it_and_it_does_not_play_again() {
    let mut m = Moving::new("winui");
    m.w.click("Insert");
    m.run(4);
    m.w.ctrl_f1();
    m.run(60);
    m.w.ctrl_f1();
    m.w.ui.pointer_leave();
    let area = m.area();
    let insert = rest("winui", "Insert");
    m.run(60);
    assert_eq!(away(&m.frame("back"), &insert, area), Some(0));
    // in a window that was not in sight for a while
    let mut m = Moving::new("winui");
    let id = m.w.nodes.ribbon;
    m.w.click("Insert");
    m.w.ui.pointer_leave();
    m.run(3);
    m.w.ui.set_visible(id, false);
    m.run(60);
    m.w.ui.set_visible(id, true);
    assert_eq!(away(&m.frame("seen again"), &insert, area), Some(0));
}

#[test]
fn the_app_may_choose_the_tab_and_the_movement_may_be_off() {
    let insert = rest("winui", "Insert");
    let mut m = Moving::new("winui");
    let (id, area) = (m.w.nodes.ribbon, m.area());
    Ribbon::set_tab(&mut m.w.ui, id, 2);
    assert_ne!(away(&m.frame("by the app"), &insert, area), Some(0));
    m.run(60);
    assert_eq!(away(&m.frame("by the app"), &insert, area), Some(0));
    for token in ["uui.motion", "uui.motion.selection"] {
        let mut m = Moving::new("winui");
        m.w.ui.set_token(token, Value::parse("off"));
        m.run(2);
        m.w.click("Insert");
        m.w.ui.pointer_leave();
        assert_eq!(away(&m.frame(token), &insert, area), Some(0), "{token}");
    }
}

/// A window that goes from one tab to another, with the pictures of both at rest: where the groups are, and how wide what moves is.
fn turn(style: &str, first: &str, then: &str) -> (Moving, [Shot; 2], Rect, i32) {
    let mut m = Moving::new(style);
    if first != "Home" {
        m.w.click(first);
        m.run(60);
    }
    let area = m.area();
    m.w.click(then);
    m.w.ui.pointer_leave();
    let margin = m.w.ui.env.style.tools().panel_margin;
    let stroke = m.w.ui.env.stroke(1);
    (m, [rest(style, first), rest(style, then)], area, SIZE.0 - margin[0] - margin[2] - 2 * stroke)
}

#[test]
fn in_material_both_slide_side_by_side() {
    for (first, then, way) in [("Home", "Insert", 1), ("Insert", "Home", -1)] {
        let (mut m, [old, new], area, wide) = turn("material", first, then);
        let mut last = wide + 1;
        let mut frames = 0;
        while last > 0 {
            let now = m.frame(then);
            let by = (0..=wide).find(|by| is_moved(&now, &new, area, area, by * way) && is_moved(&now, &old, area, area, (by - wide) * way));
            let by = by.unwrap_or_else(|| panic!("{first} and {then} are not side by side at {}", m.time));
            assert!(by < last || by == wide, "{then}: from {last} to {by}");
            (last, frames) = (by, frames + 1);
        }
        assert!((15..=20).contains(&frames), "300 ms: {frames} frames");
    }
}

#[test]
fn in_ios_the_tab_further_on_goes_over_the_other() {
    for (first, then, later) in [("Home", "Insert", true), ("Insert", "Home", false)] {
        let (mut m, [old, new], area, wide) = turn("ios", first, then);
        let edge = area[0] - 20 + (SIZE.0 - wide) / 2;
        let (front, behind) = if later { (&new, &old) } else { (&old, &new) };
        let mut seen: Vec<(i32, i32)> = Vec::new();
        for _ in 0..30 {
            let now = m.frame(then);
            if is_moved(&now, &new, area, area, 0) {
                break;
            }
            // those in front from the edge on, and those behind up to it, not as far
            let found = (0..=wide).find_map(|by| {
                let x = edge + by;
                let covered = is_moved(&now, front, area, [x, 0, SIZE.0, SIZE.1], by);
                let back = covered.then(|| (0..=wide / 3).find(|b| is_moved(&now, behind, area, [0, 0, x, SIZE.1], -b))).flatten()?;
                Some((by, back))
            });
            seen.push(found.unwrap_or_else(|| panic!("{first} to {then} at {}", m.time)));
        }
        // what is behind is told only while there is something of it to see
        seen.retain(|v| v.0 > 80);
        let ends = [seen[0], seen[seen.len() - 1]];
        assert!(seen.len() > 9, "{seen:?}");
        // the front one goes from side to side, and that behind it a third of the way
        let sorted = |by: fn(&(i32, i32)) -> i32, down: bool| if down { seen.is_sorted_by_key(|v| -by(v)) } else { seen.is_sorted_by_key(by) };
        assert!(sorted(|v| v.0, later) && sorted(|v| v.1, !later), "{first} to {then}: {seen:?}");
        let (far, near) = if later { (ends[0], ends[1]) } else { (ends[1], ends[0]) };
        assert!(far.0 > wide * 3 / 4 && far.1 < wide / 10 && near.0 < wide / 4 && near.1 > wide / 8, "{first} to {then}: {seen:?}");
    }
}

#[test]
fn in_macos_the_one_fades_into_the_other() {
    let (mut m, [old, new], area, _) = turn("macos", "Home", "Insert");
    let channels = |c: u32| [0, 8, 16].map(|s| (c >> s & 0xFF) as i32);
    let mut last = i64::MAX;
    let mut frames = 0;
    while last > 0 {
        let now = m.frame("Insert");
        let mut left = 0;
        for y in area[1]..area[3] {
            for x in area[0]..area[2] {
                for ((a, b), v) in channels(old.at(x, y)).into_iter().zip(channels(new.at(x, y))).zip(channels(now.at(x, y))) {
                    // over a face that is not of either there may be more of it
                    let back = 245;
                    assert!(v >= a.min(b).min(back) - 2 && v <= a.max(b).max(back) + 10, "{x},{y} at {}: {v} between {a} and {b}", m.time);
                    left += i64::from((v - b).abs());
                }
            }
        }
        assert!(left < last, "it goes on fading at {}: {left} after {last}", m.time);
        (last, frames) = (left, frames + 1);
    }
    assert!((12..=15).contains(&frames), "with the pill, 220 ms: {frames} frames");
}

#[test]
fn a_third_tab_takes_the_place_of_the_second_in_every_theme() {
    for style in ["winui", "material", "ios", "macos"] {
        let mut m = Moving::new(style);
        let area = m.area();
        // on and on in one window, further and back, each a little later on the way of the one before
        for (k, tab) in ["Insert", "View", "Home", "View", "Insert", "Home", "Insert", "Home", "View", "Insert"].into_iter().enumerate() {
            m.w.click(tab);
            m.w.ui.pointer_leave();
            m.run(2 * k as u32);
        }
        m.run(40);
        let now = m.frame("the end");
        assert!(is_moved(&now, &rest(style, "Insert"), area, area, 0), "{style}: it ends where it was asked to");
    }
    // side by side, in the place of the one that was coming
    let (mut m, [home, insert], area, wide) = turn("material", "Home", "Insert");
    m.run(4);
    let now = m.frame("Insert");
    let was = (1..wide).find(|by| is_moved(&now, &insert, area, area, *by) && is_moved(&now, &home, area, area, by - wide)).expect("Insert comes");
    m.w.click("View");
    m.w.ui.pointer_leave();
    let view = rest("material", "View");
    let now = m.frame("View");
    let at = |s: &Shot| (0..=2 * wide).map(|by| by - wide).filter(|by| is_moved(&now, s, area, area, *by)).collect::<Vec<_>>();
    assert!(at(&view).contains(&was) && at(&home).contains(&(was - wide)), "it begins at {was} of {wide}: {:?} {:?}", at(&view), at(&home));
}

#[test]
fn in_the_old_themes_the_groups_are_there_at_once() {
    for style in ["w311", "w9x", "xp", "7", "w10"] {
        let insert = rest(style, "Insert");
        let mut m = Moving::new(style);
        let area = m.area();
        m.w.click("Insert");
        m.w.ui.pointer_leave();
        assert_eq!(away(&m.frame(style), &insert, area), Some(0), "{style}");
    }
}

#[test]
fn the_mark_stretches_to_the_next_tab_and_then_leaves_the_first() {
    let mut m = Moving::new("winui");
    let accent = m.w.ui.env.style.color(ColorRole::Accent);
    let middle = |r: Rect| (r[0] + r[2]) / 2;
    let (home, insert) = (m.w.find("Home").rect, m.w.find("Insert").rect);
    let y = home[3] - 2;
    let lit = |s: &Shot| (0..SIZE.0).filter(|x| s.at(*x, y) == accent).map(|x| (x, x + 1)).reduce(|a, b| (a.0, b.1)).unwrap_or_default();
    let width = |s: &Shot| {
        let (a, b) = lit(s);
        b - a
    };
    let before = m.frame("rest");
    assert!((14..=17).contains(&width(&before)), "{:?}", lit(&before));
    m.w.click("Insert");
    m.w.ui.pointer_leave();
    let mut widest = 0;
    for _ in 0..45 {
        let now = m.frame("mark");
        widest = widest.max(width(&now));
    }
    let apart = middle(insert) - middle(home);
    assert!(widest > apart, "under both on its way: {widest} of {apart}");
    let after = m.frame("rest");
    let (a, b) = lit(&after);
    assert!((14..=17).contains(&(b - a)) && ((a + b) / 2 - middle(insert)).abs() <= 1, "{a} to {b} under {insert:?}");
}
