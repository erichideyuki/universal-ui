// SPDX-License-Identifier: MPL-2.0

//! Anything in any order: a panic would end every ribbon of the page.

mod common;

use common::*;
use uui_web::exports::*;

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        ((self.0 >> 33) as u32) % sides.max(1)
    }
    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.roll(of.len() as u32) as usize]
    }
}

/// A ribbon of anything that a tape can say.
fn ribbon(d: &mut Dice) -> Tape {
    let sides = 1 + d.roll(15) as u8;
    let mut t = Tape::new(1).u8(1).str("R").u8(d.roll(2) as u8).u8(d.roll(2) as u8).str(d.one(&["", "t0", "t1", "x"])).str(d.one(&["", "top=t0%2Fg0;loose=t1%2Fg0@50,300,90", "start=t0%2Fg1;end=t0%2Fg0"])).str("").u8(sides).u8(d.roll(2) as u8);
    let mut n = 0;
    for tab in 0..1 + d.roll(4) {
        let menu = d.roll(4) == 0;
        t = t.tab(&format!("t{tab}"), d.one(&["Tab", "", "A rather long name for a tab"]), if menu { PLACE + 500 + tab } else { 0 }, d.roll(4) == 0);
        if menu {
            continue;
        }
        // the same command may be in two tabs
        let mut command = 0;
        for group in 0..d.roll(5) {
            t = t.group(&format!("t{tab}/g{group}"), d.one(&["", "Group"]), d.one(&[0, 700]));
            for _ in 0..d.roll(5) {
                let large = d.roll(3) == 0;
                t = t.u8(if large { 5 } else { 6 });
                let rows = if large { 1 } else { 1 + d.roll(5) };
                for row in 0..rows {
                    if row > 0 {
                        t = t.u8(7);
                    }
                    for _ in 0..if large { 1 } else { d.roll(5) } {
                        (n, command) = (n + 1, command + 1);
                        let kind = d.roll(5) as u8;
                        t = match d.roll(6) {
                            0 => t.slot(PLACE + n, "Slot", d.roll(2) == 0, [d.roll(200), d.roll(80), d.roll(4), d.roll(9), d.roll(200)]),
                            1 if !large => t.u8(10),
                            _ if kind == 3 => t.tool(PLACE + n, 3, PLACE + n, d.roll(3) as u8, "Menu"),
                            _ => t.tool(command, kind, if kind == 4 { PLACE + n } else { 0 }, d.roll(3) as u8, d.one(&["", "Tool", "A tool with a long name"])),
                        };
                    }
                }
            }
        }
    }
    t
}

fn change(d: &mut Dice) -> Tape {
    let mut t = Tape::new(2);
    for _ in 0..1 + d.roll(4) {
        let (n, on) = (d.one(&[1, 2, 5, 9, 700, PLACE + 1, PLACE + 3, PLACE + 7]), d.roll(2) as u8);
        let (tab, group) = (d.one(&["t0", "t1", "t2", "x"]), d.one(&["t0/g0", "t0/g1", "t1/g0", "x"]));
        t = match d.roll(12) {
            0 => t.u8(32).u32(n).u8(on),
            1 => t.u8(33).u32(n).u8(on),
            2 => t.u8(34).u32(n).i32(d.one(&[-1, 0x00FF_0000])),
            3 | 4 => t.u8(35).str(tab).u8(on),
            5 => t.u8(36).str(group).u8(on),
            6 => t.u8(37).u32(n).u8(on),
            7 => t.u8(38).u32(n).str(d.one(&["", "Other", "A name that is longer"])).str(d.one(&["", "Tip"])),
            8 => t.u8(39).u32(PLACE + 1 + d.roll(9)).all(&[d.roll(300), d.roll(90), d.roll(5), d.roll(5), d.roll(300)]),
            9 => t.u8(40).str(tab),
            10 => t.u8(41).u8(on).u8(42).u8(d.roll(4) as u8 / 3),
            _ => t.u8(43).str(d.one(&["", "top=t0%2Fg0/t0%2Fg1", "loose=t0%2Fg0@10,10,100;loose=t1%2Fg0@-300,900,1", "bottom=t0%2Fg0;start=t0%2Fg1", "top=;;=@"])),
        };
    }
    t
}

fn walk(seed: u64) {
    let mut d = Dice(seed);
    let all = names();
    let look = all[d.roll(all.len() as u32) as usize].clone();
    let tape = ribbon(&mut d);
    let mut p = if d.roll(2) == 0 { Page::moving(&tape, &look) } else { Page::new(&tape, &look, d.one(&[1 << 16, 5 << 14, 3 << 15])) };
    for place in 0..60 {
        if d.roll(2) == 0 {
            p.answers(PLACE + place, &entries().entry(FIRST + 8, 1 | 16, "Beside"));
        }
    }
    let mut down = false;
    for step in 0..70 {
        let at = {
            let all = p.surfaces();
            let r = all[d.roll(all.len() as u32) as usize].rect("rect");
            (r[0] + d.roll((r[2] - r[0]) as u32) as i32, r[1] + d.roll((r[3] - r[1]) as u32) as i32)
        };
        match d.roll(20) {
            _ if down => {
                p.pointer(0, (d.roll(1000) as i32 - 50, d.roll(600) as i32 - 50));
                if d.roll(3) == 0 {
                    p.pointer(2, at);
                    down = false;
                }
            }
            0..=5 => p.press(at),
            6 => {
                p.pointer(1, at);
                down = true;
            }
            7 => p.pointer(4, at),
            8 => p.pointer(0, at),
            9..=11 => _ = p.key(d.one(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 101, 1097, 5000]), d.one(&[0, 0, 0, 1, 2])),
            12 => _ = { let n = p.lines().len() as u32; p.act(d.roll(n) as usize, d.roll(8)) },
            13 | 14 => p.state(&change(&mut d)).unwrap(),
            15 => p.dismiss(d.roll(4)),
            16 => p.host_closed(),
            17 => _ = uui_wheel(p.id, at.0, at.1, d.one(&[-60, 60])),
            18 => {
                match d.roll(5) {
                    0 => uui_size(p.id, d.one(&[1, 80, 300, 900, 2000]), d.one(&[1, 120, 500])),
                    1 => uui_look(p.id, d.one(&[1 << 16, 7 << 14]), d.roll(20) as usize, d.roll(4), d.one(&[-1, 0x0080_2010])),
                    2 => uui_blur(p.id),
                    3 => uui_active(p.id, d.roll(2)),
                    _ => uui_repaint(p.id),
                }
                p.show();
            }
            _ => p.wait(200),
        }
        uui_cursor(p.id);
        for l in p.lines() {
            assert!(l.get("depth").number() >= 0);
        }
        if step % 8 == 0 {
            // the wheel only asks for a picture
            p.show();
            p.same(&format!("seed {seed}, {look}, step {step}"));
        }
    }
}

#[test]
fn nothing_breaks_it() {
    let first = std::env::var("UUI_SEED").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1);
    let many = std::env::var("UUI_WALKS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(120);
    for seed in first..first + many {
        walk(seed);
    }
}

/// Walks that once left something of the focus unpainted, or a piece of it.
#[test]
fn what_broke_it_once_does_not_again() {
    [1075, 5128, 5450, 5842, 6196, 8611, 41917].into_iter().for_each(walk);
}

/// Bytes with no sense are refused, and what is still a tape is a ribbon.
#[test]
fn any_bytes_are_refused_or_read() {
    let mut d = Dice(5);
    let (mut good, mut bad) = (0, 0);
    for _ in 0..4000 {
        let (kind, tape) = match d.roll(3) {
            0 => (1, ribbon(&mut d)),
            1 => (2, change(&mut d)),
            _ => (3, entries()),
        };
        let mut bytes = tape.0;
        for _ in 0..1 + d.roll(3) {
            let at = d.roll(bytes.len() as u32) as usize;
            bytes[at] = d.one(&[0, 1, 2, 5, 8, 64, 255, 128]);
        }
        let read = match kind {
            1 => uui_web::tape::description(&bytes, |_| std::rc::Rc::new(|| None)).is_ok(),
            2 => uui_web::tape::changes(&bytes).is_ok(),
            _ => uui_web::tape::menu(&bytes).is_ok(),
        };
        if read { good += 1 } else { bad += 1 }
    }
    assert!(good > 200 && bad > 200, "{good} and {bad}");
}
