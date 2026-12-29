// SPDX-License-Identifier: MPL-2.0

//! Where each toolbar is, and every move of it. No pixels are painted here, and
//! nothing is measured: who calls tells what it needs to know.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use uui_core::shape::is_empty;
use uui_core::{DockSide, Rect};

/// The place of a toolbar in a row, or in a column of a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Docked {
    /// The side.
    pub side: DockSide,
    /// The row, from the top; the column, from the start.
    pub line: usize,
    /// The place in it.
    pub index: usize,
}

/// Where a toolbar goes: to a place among the others of a row, or to a row of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropAt {
    /// The place, counted without the toolbar that goes there.
    pub at: Docked,
    /// A new row before `at.line`; `at.index` is not looked at.
    pub fresh: bool,
}

/// A toolbar over the document, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loose {
    /// From the start of the ribbon.
    pub x: i32,
    /// From its top.
    pub y: i32,
    /// The most its tools take across before they go to another row; 0 while nobody chose it: they are in one row where the window has room.
    pub width: i32,
}

/// Where a toolbar is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// In a row of a side.
    Docked(Docked),
    /// Over the document.
    Loose(Loose),
}

/// Where a toolbar was, for it to go back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Last {
    docked: Option<DropAt>,
    loose: Option<Loose>,
    /// It was loose when it was hidden.
    was_loose: bool,
}

/// What [`Arrangement::carry`] has to know of what is on the screen, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sight {
    /// Where the toolbar is seen: start, top, end and bottom.
    pub bar: Rect,
    /// Where loose toolbars may be.
    pub room: Rect,
}

/// The rows of each side, and the loose toolbars. A toolbar that is in none is hidden.
///
/// Toolbars are told by the id of their group, or of their tab.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arrangement {
    docks: [Vec<Vec<String>>; 4],
    /// The last one is in front.
    loose: Vec<(String, Loose)>,
    last: Vec<(String, Last)>,
}

/// The width of a loose toolbar that nobody gave a shape to.
const WIDTH: i32 = 0;
/// One step of a loose toolbar carried with the arrows.
const STEP: i32 = 24;
/// How far a toolbar goes when the arrows take it out of its side.
const AWAY: i32 = 40;

impl Arrangement {
    /// With every toolbar hidden.
    pub fn new() -> Arrangement {
        Arrangement::default()
    }

    /// Adds a row at the top, below the others.
    pub fn top(self, ids: &[&str]) -> Arrangement {
        self.row(DockSide::Top, ids)
    }

    /// Adds a row at the bottom, below the others.
    pub fn bottom(self, ids: &[&str]) -> Arrangement {
        self.row(DockSide::Bottom, ids)
    }

    /// Adds a column at the start, after the others.
    pub fn start(self, ids: &[&str]) -> Arrangement {
        self.row(DockSide::Start, ids)
    }

    /// Adds a column at the end, after the others.
    pub fn end(self, ids: &[&str]) -> Arrangement {
        self.row(DockSide::End, ids)
    }

    pub(crate) fn row(mut self, side: DockSide, ids: &[&str]) -> Arrangement {
        let new: Vec<String> = ids.iter().filter(|id| self.place(id).is_none()).map(|id| String::from(*id)).collect();
        if !new.is_empty() {
            self.docks[side as usize].push(new);
        }
        self
    }

    /// Adds a toolbar over the document, in front of the others.
    pub fn loose(mut self, id: &str, at: Loose) -> Arrangement {
        if self.place(id).is_none() {
            self.loose.push((id.into(), at));
        }
        self
    }

    /// The rows of a side.
    pub fn rows(&self, side: DockSide) -> &[Vec<String>] {
        &self.docks[side as usize]
    }

    /// The loose toolbars, the one in front last.
    pub fn over(&self) -> &[(String, Loose)] {
        &self.loose
    }

    /// Where a toolbar is; `None` when it is hidden.
    pub fn place(&self, id: &str) -> Option<Place> {
        if let Some(l) = self.loose.iter().find(|l| l.0 == id) {
            return Some(Place::Loose(l.1));
        }
        DockSide::ALL.into_iter().find_map(|side| {
            self.rows(side).iter().enumerate().find_map(|(line, row)| {
                let index = row.iter().position(|b| b == id)?;
                Some(Place::Docked(Docked { side, line, index }))
            })
        })
    }

    /// Every toolbar is where it is in `other`. Where one was before does not count.
    pub(crate) fn is_as(&self, other: &Arrangement) -> bool {
        self.docks == other.docks && self.loose == other.loose
    }

    /// The same places, and what `other` knows of where its toolbars were before.
    pub(crate) fn remembering(mut self, other: &Arrangement) -> Arrangement {
        self.last.clone_from(&other.last);
        self
    }

    /// Keeps only the toolbars there are.
    pub fn keep(&mut self, is: impl Fn(&str) -> bool) {
        self.docks.iter_mut().flatten().for_each(|row| row.retain(|id| is(id)));
        self.loose.retain(|l| is(&l.0));
        self.last.retain(|l| is(&l.0));
        self.tidy();
    }

    /// Takes every toolbar out of the sides that are not in `docks`, and those that are loose when they may not be. They go to rows
    /// after the others of the top, or of the first side that may have them; where none may, they are loose.
    pub(crate) fn limit(&mut self, docks: &[DockSide], loose: bool) {
        let home = if docks.contains(&DockSide::Top) || docks.is_empty() && !loose { Some(DockSide::Top) } else { docks.first().copied() };
        let mut moved: Vec<Vec<String>> = Vec::new();
        for side in DockSide::ALL.into_iter().filter(|s| !docks.contains(s) && home != Some(*s)) {
            moved.append(&mut self.docks[side as usize]);
        }
        if !loose && !self.loose.is_empty() {
            moved.push(self.loose.drain(..).map(|l| l.0).collect());
        }
        match home {
            Some(home) => self.docks[home as usize].append(&mut moved),
            None => {
                for (i, id) in moved.into_iter().flatten().enumerate() {
                    let at = AWAY * (i as i32 + 1);
                    self.loose.push((id, Loose { x: at, y: at, width: WIDTH }));
                }
            }
        }
        // nor do they go back there
        for (_, last) in &mut self.last {
            last.docked = last.docked.filter(|d| docks.contains(&d.at.side) || home == Some(d.at.side));
            last.loose = last.loose.filter(|_| loose);
            last.was_loose &= loose;
        }
    }

    fn last_of(&mut self, id: &str) -> &mut Last {
        let at = self.last.iter().position(|l| l.0 == id).unwrap_or_else(|| {
            self.last.push((id.into(), Last::default()));
            self.last.len() - 1
        });
        &mut self.last[at].1
    }

    /// Takes it from where it is, and notes where that was. A row that it leaves empty is still there.
    fn take(&mut self, id: &str) {
        match self.place(id) {
            Some(Place::Loose(at)) => {
                self.loose.retain(|l| l.0 != id);
                self.last_of(id).loose = Some(at);
            }
            Some(Place::Docked(at)) => {
                let row = &mut self.docks[at.side as usize][at.line];
                row.remove(at.index);
                let fresh = row.is_empty();
                self.last_of(id).docked = Some(DropAt { at, fresh });
            }
            None => {}
        }
    }

    fn tidy(&mut self) {
        self.docks.iter_mut().for_each(|rows| rows.retain(|row| !row.is_empty()));
    }

    /// Puts a toolbar in a row, or in one of its own.
    pub fn dock(&mut self, id: &str, to: DropAt) {
        self.take(id);
        let rows = &mut self.docks[to.at.side as usize];
        match rows.get_mut(to.at.line).filter(|_| !to.fresh) {
            Some(row) => row.insert(to.at.index.min(row.len()), id.into()),
            None => rows.insert(to.at.line.min(rows.len()), alloc::vec![id.into()]),
        }
        self.tidy();
    }

    /// Puts a toolbar over the document, in front of the others.
    pub fn let_loose(&mut self, id: &str, at: Loose) {
        self.take(id);
        self.tidy();
        self.loose.push((id.into(), at));
    }

    /// Brings a loose toolbar to the front.
    pub fn raise(&mut self, id: &str) {
        if let Some(i) = self.loose.iter().position(|l| l.0 == id) {
            let bar = self.loose.remove(i);
            self.loose.push(bar);
        }
    }

    /// The width a toolbar has when it is loose.
    pub fn loose_width(&self, id: &str) -> i32 {
        match self.place(id) {
            Some(Place::Loose(l)) => l.width,
            _ => self.last.iter().find(|l| l.0 == id).and_then(|l| l.1.loose).map_or(WIDTH, |l| l.width),
        }
    }

    /// Lets a docked toolbar loose, where it was before or at a place near where it is seen, or puts
    /// a loose one back in its row.
    pub fn flip(&mut self, id: &str, near: (i32, i32)) {
        let last = self.last_of(id).clone();
        match self.place(id) {
            Some(Place::Docked(_)) => {
                let width = self.loose_width(id);
                self.let_loose(id, last.loose.unwrap_or(Loose { x: near.0, y: near.1, width }));
            }
            Some(Place::Loose(_)) => {
                let last_row = self.rows(DockSide::Top).len();
                let own = DropAt { at: Docked { side: DockSide::Top, line: last_row, index: 0 }, fresh: true };
                self.dock(id, last.docked.unwrap_or(own));
            }
            None => {}
        }
    }

    /// Hides a toolbar. It is shown again where it was.
    pub fn hide(&mut self, id: &str) {
        let was_loose = matches!(self.place(id), Some(Place::Loose(_)));
        self.take(id);
        self.tidy();
        self.last_of(id).was_loose = was_loose;
    }

    /// Shows a hidden toolbar where it was. One that never was seen goes to the end of the last row of
    /// the top; true is for the caller to see whether it fits there, and call [`Arrangement::own_row`] when it does not.
    pub fn show(&mut self, id: &str) -> bool {
        if self.place(id).is_some() {
            return false;
        }
        let last = self.last_of(id).clone();
        match last {
            Last { loose: Some(at), was_loose: true, .. } => self.let_loose(id, at),
            Last { docked: Some(to), .. } => self.dock(id, to),
            _ => {
                let rows = self.rows(DockSide::Top).len();
                self.dock(id, DropAt { at: Docked { side: DockSide::Top, line: rows.saturating_sub(1), index: usize::MAX }, fresh: rows == 0 });
                return rows > 0;
            }
        }
        false
    }

    /// Gives a docked toolbar a row of its own, after the one it is in.
    pub fn own_row(&mut self, id: &str) {
        if let Some(Place::Docked(at)) = self.place(id) {
            self.dock(id, DropAt { at: Docked { line: at.line + 1, index: 0, ..at }, fresh: true });
        }
    }

    /// One step of a toolbar that the arrows carry: `across` is 1 to the end and -1 to the start, `down` 1 and -1.
    pub fn carry(&mut self, id: &str, across: i32, down: i32, sight: Sight) {
        match self.place(id) {
            Some(Place::Docked(at)) => self.carry_docked(id, at, (across, down), sight),
            Some(Place::Loose(l)) => {
                let (bar, room) = (sight.bar, sight.room);
                let (x, y) = (bar[0] + across * STEP, bar[1] + down * STEP);
                let (w, h) = (bar[2] - bar[0], bar[3] - bar[1]);
                let edge = match () {
                    () if x < room[0] => Some((DockSide::Start, usize::MAX)),
                    () if x + w > room[2] => Some((DockSide::End, 0)),
                    () if y < room[1] => Some((DockSide::Top, usize::MAX)),
                    () if y + h > room[3] => Some((DockSide::Bottom, 0)),
                    () => None,
                };
                match edge {
                    Some((side, line)) => self.dock(id, DropAt { at: Docked { side, line, index: 0 }, fresh: true }),
                    None => {
                        if let Some(bar) = self.loose.iter_mut().find(|b| b.0 == id) {
                            bar.1 = Loose { x, y, ..l };
                        }
                    }
                }
            }
            None => {}
        }
    }

    fn carry_docked(&mut self, id: &str, at: Docked, (dx, dy): (i32, i32), sight: Sight) {
        let (along, over) = if at.side.is_vertical() { (dy, dx) } else { (dx, dy) };
        let next = |i: usize, by: i32| i.checked_add_signed(by as isize);
        let rows = &mut self.docks[at.side as usize];
        if along != 0 {
            let row = &mut rows[at.line];
            if let Some(j) = next(at.index, along).filter(|j| *j < row.len()) {
                row.swap(at.index, j);
            }
            return;
        }
        let line = next(at.line, over);
        if let Some(line) = line.filter(|n| *n < rows.len()) {
            self.dock(id, DropAt { at: Docked { line, ..at }, fresh: false });
        } else if rows[at.line].len() > 1 {
            self.dock(id, DropAt { at: Docked { line: line.unwrap_or(0), index: 0, ..at }, fresh: true });
        } else if over == if matches!(at.side, DockSide::Top | DockSide::Start) { 1 } else { -1 } {
            let width = self.loose_width(id);
            self.let_loose(id, Loose { x: sight.bar[0] + dx * AWAY, y: sight.bar[1] + dy * AWAY, width });
        }
    }

    /// As text, for the app to keep: `top=clipboard,font/paragraph;loose=styles@60,180,260`. What is hidden is not in it.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for (side, name) in DockSide::ALL.into_iter().zip(NAMES) {
            let rows = self.rows(side);
            if rows.is_empty() {
                continue;
            }
            part(&mut out, name);
            for (i, row) in rows.iter().enumerate() {
                if i > 0 {
                    out.push('/');
                }
                for (j, id) in row.iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    quote(&mut out, id);
                }
            }
        }
        for (id, l) in &self.loose {
            part(&mut out, LOOSE);
            quote(&mut out, id);
            let _ = write!(out, "@{},{},{}", l.x, l.y, l.width);
        }
        out
    }

    /// Reads what [`Arrangement::to_text`] wrote. What it does not understand is left out.
    pub fn from_text(text: &str) -> Arrangement {
        let mut a = Arrangement::new();
        for (name, value) in text.split(';').filter_map(|p| p.split_once('=')) {
            if name == LOOSE {
                let Some((id, numbers)) = value.split_once('@') else { continue };
                let mut n = numbers.split(',').map(|n| n.parse::<i32>().ok());
                if let (Some(Some(x)), Some(Some(y)), Some(Some(width))) = (n.next(), n.next(), n.next()) {
                    a = a.loose(&unquote(id), Loose { x, y, width: width.max(WIDTH) });
                }
            } else if let Some(i) = NAMES.iter().position(|n| *n == name) {
                for row in value.split('/') {
                    let ids: Vec<String> = row.split(',').filter(|id| !id.is_empty()).map(unquote).collect();
                    // each toolbar is in one place
                    let mut seen: Vec<&str> = Vec::new();
                    ids.iter().for_each(|id| if !seen.contains(&id.as_str()) { seen.push(id) });
                    a = a.row(DockSide::ALL[i], &seen);
                }
            }
        }
        a
    }
}

/// In the order of [`DockSide`].
const NAMES: [&str; 4] = ["top", "bottom", "start", "end"];
const LOOSE: &str = "loose";

fn part(out: &mut String, name: &str) {
    if !out.is_empty() {
        out.push(';');
    }
    out.push_str(name);
    out.push('=');
}

/// An id without the marks of the text.
fn quote(out: &mut String, id: &str) {
    for c in id.chars() {
        if matches!(c, ',' | '/' | ';' | '=' | '@' | '%') {
            let _ = write!(out, "%{:02X}", c as u32);
        } else {
            out.push(c);
        }
    }
}

fn unquote(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    let mut rest = id;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let code = rest.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()).filter(u8::is_ascii);
        match code {
            Some(c) => {
                out.push(char::from(c));
                rest = &rest[i + 3..];
            }
            None => {
                out.push('%');
                rest = &rest[i + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// What is on the screen of one side, for [`drop_at`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DockSeen {
    /// The side, with no thickness when it has no toolbars.
    pub area: Rect,
    /// Its rows, and the toolbars in each, with the place of the one that is carried left out.
    pub rows: Vec<(Rect, Vec<Rect>)>,
}

/// Where a toolbar let go at a point would stay, with the mark that shows it; true when the mark is a band, for a
/// side that has none. `None` leaves it loose. `sides` is in the order of [`DockSide`], and `px` turns
/// logical pixels into those of the display.
pub fn drop_at((x, y): (i32, i32), sides: &[DockSeen; 4], px: impl Fn(i32) -> i32) -> Option<(DropAt, Rect, bool)> {
    DockSide::ALL.into_iter().zip(sides).find_map(|(side, seen)| {
        let v = side.is_vertical();
        // a rectangle as across the rows (from, to) and along them
        let turn = |r: Rect| if v { [r[0], r[2], r[1], r[3]] } else { [r[1], r[3], r[0], r[2]] };
        let back = |c0: i32, c1: i32, a0: i32, a1: i32| if v { [c0, a0, c1, a1] } else { [a0, c0, a1, c1] };
        let (along, across) = if v { (y, x) } else { (x, y) };
        let [lo, hi, from, to] = turn(seen.area);
        let first = matches!(side, DockSide::Top | DockSide::Start);
        let (outside, inside) = (px(22), px(if seen.rows.is_empty() { 26 } else { 14 }));
        let (before, after) = if first { (outside, inside) } else { (inside, outside) };
        if along < from - px(10) || along > to + px(10) || across < lo - before || across > hi + after {
            return None;
        }
        let at = |line, index| Docked { side, line, index };
        if seen.rows.is_empty() {
            let band = if first { back(lo, lo + px(26), from, to) } else { back(hi - px(26), hi, from, to) };
            return Some((DropAt { at: at(0, 0), fresh: true }, band, true));
        }
        let rows: Vec<[i32; 4]> = seen.rows.iter().map(|r| turn(r.0)).collect();
        let line = px(3).max(1);
        if let Some(n) = rows.iter().position(|r| across >= r[0] + px(5) && across <= r[1] - px(5)) {
            let bars: Vec<[i32; 4]> = seen.rows[n].1.iter().filter(|b| !is_empty(**b)).map(|b| turn(*b)).collect();
            let index = bars.iter().filter(|b| (b[2] + b[3]) / 2 < along).count();
            let mark = match index.checked_sub(1) {
                _ if bars.is_empty() => rows[n][2],
                None => bars[0][2] - line / 2 - 1,
                Some(i) => bars[i][3],
            };
            return Some((DropAt { at: at(n, index), fresh: false }, back(rows[n][0], rows[n][1], mark, mark + line), false));
        }
        let n = rows.iter().filter(|r| (r[0] + r[1]) / 2 < across).count();
        let mark = rows.get(n).map_or_else(|| rows[n - 1][1], |r| r[0] - line / 2 - 1);
        Some((DropAt { at: at(n, 0), fresh: true }, back(mark, mark + line, from, to), false))
    })
}

#[cfg(test)]
mod tests {
    use alloc::format;
    use alloc::string::ToString;

    use super::*;

    fn start() -> Arrangement {
        Arrangement::new().top(&["clipboard", "font", "styles"]).top(&["paragraph", "editing"])
    }

    /// Rows with bars, sides with slashes, as the text has it.
    fn text(a: &Arrangement) -> String {
        a.to_text()
    }

    const ROOM: Rect = [0, 30, 800, 500];

    fn sight(x: i32, y: i32) -> Sight {
        Sight { bar: [x, y, x + 200, y + 26], room: ROOM }
    }

    #[test]
    fn a_toolbar_goes_among_others_to_a_row_of_its_own_and_back() {
        let mut a = start();
        let to = |side, line, index, fresh| DropAt { at: Docked { side, line, index }, fresh };
        a.dock("styles", to(DockSide::Top, 1, 1, false));
        assert_eq!(text(&a), "top=clipboard,font/paragraph,styles,editing");
        a.dock("clipboard", to(DockSide::Top, 0, 1, false));
        assert_eq!(text(&a), "top=font,clipboard/paragraph,styles,editing");
        a.dock("font", to(DockSide::Top, 0, 0, true));
        assert_eq!(text(&a), "top=font/clipboard/paragraph,styles,editing");
        // the row it leaves empty goes away after it is in its place
        a.dock("font", to(DockSide::Top, 3, 0, true));
        assert_eq!(text(&a), "top=clipboard/paragraph,styles,editing/font");
        a.dock("font", to(DockSide::Start, 0, 0, true));
        a.dock("paragraph", to(DockSide::Bottom, 0, 0, true));
        assert_eq!(text(&a), "top=clipboard/styles,editing;bottom=paragraph;start=font");
        // the place in the row is counted without itself
        a.dock("styles", to(DockSide::Top, 1, 1, false));
        assert_eq!(text(&a), "top=clipboard/editing,styles;bottom=paragraph;start=font");
    }

    #[test]
    fn two_clicks_let_loose_and_put_back() {
        let mut a = start();
        a.flip("font", (20, 60));
        assert_eq!(text(&a), "top=clipboard,styles/paragraph,editing;loose=font@20,60,0");
        a.flip("font", (0, 0));
        assert_eq!(a, { let mut b = start(); b.last = a.last.clone(); b });
        // and to where it was loose
        a.let_loose("font", Loose { x: 90, y: 90, width: 120 });
        a.flip("font", (0, 0));
        a.flip("font", (5, 5));
        assert_eq!(a.place("font"), Some(Place::Loose(Loose { x: 90, y: 90, width: 120 })));
        // one that was alone gets a row of its own again
        let mut b = Arrangement::new().top(&["a"]).top(&["b"]);
        b.flip("a", (0, 0));
        assert_eq!(text(&b), "top=b;loose=a@0,0,0");
        b.flip("a", (0, 0));
        assert_eq!(text(&b), "top=a/b");
        // one that never was docked goes below the others
        let mut c = Arrangement::new().top(&["a"]).loose("b", Loose { x: 1, y: 2, width: 3 });
        c.flip("b", (0, 0));
        assert_eq!(text(&c), "top=a/b");
    }

    #[test]
    fn a_hidden_toolbar_comes_back_where_it_was() {
        let mut a = start();
        a.hide("font");
        assert_eq!((text(&a).as_str(), a.place("font")), ("top=clipboard,styles/paragraph,editing", None));
        assert!(!a.show("font"));
        assert_eq!(text(&a), text(&start()));
        a.let_loose("font", Loose { x: 7, y: 8, width: 9 });
        a.hide("font");
        a.show("font");
        assert_eq!(a.place("font"), Some(Place::Loose(Loose { x: 7, y: 8, width: 9 })));
        // a new one goes to the last row, and to one of its own when it does not fit
        assert!(a.show("tables"));
        assert_eq!(a.rows(DockSide::Top)[1], ["paragraph", "editing", "tables"]);
        a.own_row("tables");
        assert_eq!(a.rows(DockSide::Top)[2], ["tables"]);
        let mut none = Arrangement::new();
        assert!(!none.show("tables"));
        assert_eq!(text(&none), "top=tables");
    }

    #[test]
    fn the_arrows_carry_it_everywhere() {
        let mut a = start();
        a.carry("paragraph", 1, 0, sight(0, 60));
        assert_eq!(text(&a), "top=clipboard,font,styles/editing,paragraph");
        a.carry("paragraph", 1, 0, sight(0, 60));
        assert_eq!(text(&a), "top=clipboard,font,styles/editing,paragraph", "the end of the row");
        a.carry("paragraph", 0, -1, sight(0, 60));
        assert_eq!(text(&a), "top=clipboard,paragraph,font,styles/editing");
        a.carry("paragraph", 0, -1, sight(0, 30));
        assert_eq!(text(&a), "top=paragraph/clipboard,font,styles/editing");
        a.carry("paragraph", 0, -1, sight(0, 30));
        assert_eq!(text(&a), "top=paragraph/clipboard,font,styles/editing", "nothing is above the first row");
        for _ in 0..3 {
            a.carry("paragraph", 0, 1, sight(0, 30));
        }
        assert_eq!(text(&a), "top=clipboard,font,styles/editing/paragraph");
        a.carry("paragraph", 0, 1, sight(0, 82));
        assert_eq!(text(&a), "top=clipboard,font,styles/editing;loose=paragraph@0,122,0");
        a.carry("paragraph", 1, 0, sight(0, 122));
        assert_eq!(a.place("paragraph"), Some(Place::Loose(Loose { x: 24, y: 122, width: 0 })));
        for (across, down, x, y, side) in [(0, 1, 100, 470, "bottom"), (-1, 0, 10, 200, "start"), (1, 0, 590, 200, "end"), (0, -1, 100, 40, "top")] {
            let mut b = Arrangement::new().loose("p", Loose { x, y, width: 0 });
            b.carry("p", across, down, sight(x, y));
            assert_eq!(text(&b), format!("{side}=p"));
        }
        // at a side the arrows change places
        let mut c = Arrangement::new().start(&["a", "b"]).end(&["c"]);
        c.carry("a", 0, 1, sight(0, 100));
        assert_eq!(text(&c), "start=b,a;end=c");
        c.carry("a", 1, 0, sight(0, 100));
        assert_eq!(text(&c), "start=b/a;end=c");
        c.carry("c", -1, 0, sight(700, 100));
        assert_eq!(text(&c), "start=b/a;loose=c@660,100,0");
    }

    #[test]
    fn what_may_not_be_somewhere_goes_to_the_top() {
        let of = |docks: &[DockSide], loose| {
            let mut a = Arrangement::from_text("top=a;bottom=b,c;start=d;loose=e@1,2,3;loose=f@4,5,6");
            a.limit(docks, loose);
            text(&a)
        };
        assert_eq!(of(&DockSide::ALL, true), "top=a;bottom=b,c;start=d;loose=e@1,2,3;loose=f@4,5,6");
        assert_eq!(of(&[DockSide::Top], true), "top=a/b,c/d;loose=e@1,2,3;loose=f@4,5,6");
        assert_eq!(of(&[DockSide::Top], false), "top=a/b,c/d/e,f");
        assert_eq!(of(&[DockSide::Bottom, DockSide::Start], false), "bottom=b,c/a/e,f;start=d");
        assert_eq!(of(&[], false), "top=a/b,c/d/e,f", "somewhere they have to be");
        assert_eq!(of(&[], true), "loose=e@1,2,3;loose=f@4,5,6;loose=a@40,40,0;loose=b@80,80,0;loose=c@120,120,0;loose=d@160,160,0");
        // one that is hidden does not come back where it may not be
        let mut a = Arrangement::from_text("top=a;start=b;loose=c@1,2,3");
        a.hide("b");
        a.hide("c");
        a.limit(&[DockSide::Top], false);
        a.show("b");
        a.show("c");
        assert_eq!(text(&a), "top=a,b,c");
    }

    #[test]
    fn it_goes_to_text_and_back() {
        for t in ["", "top=a", "top=a,b/c;bottom=d;start=e;end=f/g;loose=h@1,-2,30;loose=i@4,5,6"] {
            assert_eq!(Arrangement::from_text(t).to_text(), t);
        }
        let odd = Arrangement::new().top(&["a,b", "c/d=e", "50%", "ç@;"]);
        assert_eq!(Arrangement::from_text(&odd.to_text()), odd);
        // what is broken, twice there or unknown is left out
        let broken = Arrangement::from_text("top=a,,a/b;top=b,c;side=x;loose=d@1;loose=e@1,2,3;loose=e@4,5,6;nothing;loose=%zz@0,0,0");
        assert_eq!(broken.to_text(), "top=a/b/c;loose=e@1,2,3;loose=%25zz@0,0,0".to_string());
        let mut some = start();
        some.keep(|id| id != "paragraph" && id != "editing");
        assert_eq!(text(&some), "top=clipboard,font,styles");
    }

    #[test]
    fn a_toolbar_stays_near_where_it_is_let_go() {
        // two rows of 26 at the top, 30 below the top of the window; one column at the end; nothing else
        let sides = [
            DockSeen { area: [0, 30, 800, 82], rows: alloc::vec![([0, 30, 800, 56], alloc::vec![[0, 30, 100, 56], [100, 30, 300, 56]]), ([0, 56, 800, 82], alloc::vec![])] },
            DockSeen { area: [0, 500, 800, 500], rows: alloc::vec![] },
            DockSeen { area: [0, 82, 0, 500], rows: alloc::vec![] },
            DockSeen { area: [770, 82, 800, 500], rows: alloc::vec![([770, 82, 800, 500], alloc::vec![[770, 82, 800, 200]])] },
        ];
        let at = |x, y| drop_at((x, y), &sides, |v| v).map(|(d, mark, band)| ((d.at.side, d.at.line, d.at.index, d.fresh), mark, band));
        assert_eq!(at(10, 43), Some(((DockSide::Top, 0, 0, false), [-2, 30, 1, 56], false)));
        assert_eq!(at(60, 43), Some(((DockSide::Top, 0, 1, false), [100, 30, 103, 56], false)));
        assert_eq!(at(700, 43), Some(((DockSide::Top, 0, 2, false), [300, 30, 303, 56], false)));
        assert_eq!(at(10, 70), Some(((DockSide::Top, 1, 0, false), [0, 56, 3, 82], false)), "a row whose only toolbar is the one carried");
        assert_eq!(at(10, 31), Some(((DockSide::Top, 0, 0, true), [0, 28, 800, 31], false)));
        assert_eq!(at(10, 57), Some(((DockSide::Top, 1, 0, true), [0, 54, 800, 57], false)));
        assert_eq!(at(300, 90), Some(((DockSide::Top, 2, 0, true), [0, 82, 800, 85], false)));
        assert_eq!(at(300, 480), Some(((DockSide::Bottom, 0, 0, true), [0, 474, 800, 500], true)));
        assert_eq!(at(20, 300), Some(((DockSide::Start, 0, 0, true), [0, 82, 26, 500], true)));
        assert_eq!(at(785, 300), Some(((DockSide::End, 0, 1, false), [770, 200, 800, 203], false)));
        assert_eq!(at(760, 300), Some(((DockSide::End, 0, 0, true), [768, 82, 771, 500], false)));
        assert_eq!(at(400, 300), None);
    }
}
