// SPDX-License-Identifier: MPL-2.0

//! Colours to choose from, in rows (the grid of the WAI-ARIA "Grid" pattern).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{Brush, Corners, Smoothing, centred, contains, fill_round, inset, intersect, is_empty, mix, stroke_round};
use uui_core::*;

use crate::color::{hex, ink_over};
use crate::{Swatch, shades};

/// Room of a colour, its square and the mark on the chosen one, in logical pixels.
const CELL: i32 = 24;
const SQUARE: i32 = 20;
const MARK: i32 = 14;

/// What was chosen in a [`Palette`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picked {
    /// The entry of [`Palette::automatic`].
    Automatic,
    /// A colour.
    Color(Rgb),
    /// The entry of [`Palette::more`].
    More,
}

impl Picked {
    /// How many commands a palette may tell, from the one of [`Palette::commands`] on.
    pub const COMMANDS: u32 = 0x0100_0002;

    /// The number that a palette whose commands begin at `first` tells it by.
    pub const fn command(self, first: u32) -> u32 {
        first + match self {
            Picked::Color(color) => color & 0xFF_FFFF,
            Picked::Automatic => 0x0100_0000,
            Picked::More => 0x0100_0001,
        }
    }

    /// What a command of that palette tells; `None` for one that is not of it.
    pub const fn of(first: u32, command: u32) -> Option<Picked> {
        match command.checked_sub(first) {
            Some(color @ 0..=0xFF_FFFF) => Some(Picked::Color(color)),
            Some(0x0100_0000) => Some(Picked::Automatic),
            Some(0x0100_0001) => Some(Picked::More),
            _ => None,
        }
    }
}

/// Something to choose.
#[derive(Clone, Debug)]
struct Item {
    picked: Picked,
    name: String,
}

/// A line of the palette.
#[derive(Clone, Debug)]
enum Line {
    Title(String),
    /// An entry of text: the item.
    Entry(usize),
    /// Colours: the first item, and how many.
    Colors(usize, usize),
}

/// Heights of the lines, in a rectangle.
#[derive(Clone, Copy)]
struct Grid {
    r: Rect,
    title: i32,
    entry: i32,
    cell: i32,
}

/// Rows of colours, with titles and entries of text between them, in the order they are added.
///
/// Emits [`Action::Command`], which [`Picked::of`] reads. So it goes as it is in what a menu or a tool of the ribbon opens
/// (`MenuEntry::content`, inside a `Popover`, and `Opens::Own`), which close on a command; there it is made each time it opens,
/// with [`Palette::chosen`] as it is by then. In a layer of the app, the app closes it.
#[derive(Clone, Debug)]
pub struct Palette {
    name: String,
    columns: usize,
    first: u32,
    items: Vec<Item>,
    lines: Vec<Line>,
    /// The item the keyboard is on.
    cursor: usize,
    /// The column that Up and Down keep.
    column: usize,
    chosen: Option<usize>,
    track: Track,
}

impl Palette {
    /// An empty one, with the name a screen reader says: "Colour of the text".
    pub fn new(name: &str) -> Palette {
        Palette { name: name.into(), columns: 10, first: 0, items: Vec::new(), lines: Vec::new(), cursor: 0, column: 0, chosen: None, track: Track::default() }
    }

    /// Most colours in a row; 10 when nothing is said. It is for the sections added after it.
    pub fn columns(self, columns: usize) -> Palette {
        Palette { columns: columns.max(1), ..self }
    }

    /// The first of its commands, for an app that has others: they take [`Picked::COMMANDS`] numbers. It is 0 when nothing is said.
    pub fn commands(self, first: u32) -> Palette {
        Palette { first, ..self }
    }

    fn entry(mut self, picked: Picked, text: &str) -> Palette {
        self.lines.push(Line::Entry(self.items.len()));
        self.items.push(Item { picked, name: text.into() });
        self
    }

    /// An entry for the colour that is not chosen here: "Automatic", or "No colour".
    pub fn automatic(self, text: &str) -> Palette {
        self.entry(Picked::Automatic, text)
    }

    /// An entry that asks for a colour that is not here: "More colours…".
    pub fn more(self, text: &str) -> Palette {
        self.entry(Picked::More, text)
    }

    fn title(&mut self, title: &str) {
        if !title.is_empty() {
            self.lines.push(Line::Title(title.into()));
        }
    }

    fn row(&mut self, colors: impl Iterator<Item = Swatch>) {
        let from = self.items.len();
        self.items.extend(colors.map(|s| Item { picked: Picked::Color(s.color & 0xFF_FFFF), name: if s.name.is_empty() { hex(s.color) } else { s.name } }));
        self.lines.push(Line::Colors(from, self.items.len() - from));
    }

    /// Colours in as many rows as they need, under a title, which may be empty.
    pub fn section(mut self, title: &str, colors: impl IntoIterator<Item = impl Into<Swatch>>) -> Palette {
        self.title(title);
        let colors: Vec<Swatch> = colors.into_iter().map(Into::into).collect();
        for row in colors.chunks(self.columns) {
            self.row(row.iter().cloned());
        }
        self
    }

    /// The same with the five [`shades`] of each below it. They are told by the name of the colour and their own `#RRGGBB`.
    pub fn shaded(mut self, title: &str, colors: impl IntoIterator<Item = impl Into<Swatch>>) -> Palette {
        self.title(title);
        let colors: Vec<Swatch> = colors.into_iter().map(Into::into).collect();
        for row in colors.chunks(self.columns) {
            self.row(row.iter().cloned());
            for i in 0..5 {
                self.row(row.iter().map(|s| {
                    let color = shades(s.color)[i];
                    Swatch { color, name: if s.name.is_empty() { String::new() } else { format!("{} {}", s.name, hex(color)) } }
                }));
            }
        }
        self
    }

    /// What is chosen, after all was added: it is marked, and the keyboard starts there. A colour that is not here is not marked.
    pub fn chosen(mut self, picked: Option<Picked>) -> Palette {
        self.set_chosen(picked);
        self
    }

    /// Changes what is chosen. Of two of the same colour, the one that is chosen already stays.
    pub fn set_chosen(&mut self, picked: Option<Picked>) {
        if picked.is_some() && self.picked() == picked {
            return;
        }
        self.chosen = self.items.iter().position(|i| Some(i.picked) == picked && i.picked != Picked::More);
        if let Some(i) = self.chosen {
            self.stand(i);
        }
    }

    /// What is chosen.
    pub fn picked(&self) -> Option<Picked> {
        self.chosen.map(|i| self.items[i].picked)
    }

    fn grid(&self, env: &Env, r: Rect) -> Grid {
        Grid { r, title: env.line(TextRole::Small) + env.px(6), entry: env.size(Size::MenuItem).max(env.line(TextRole::Menu) + env.px(4)), cell: env.px(CELL) }
    }

    /// Each line and where it is.
    fn places(&self, g: Grid) -> impl Iterator<Item = (usize, &Line, Rect)> {
        let mut y = g.r[1];
        self.lines.iter().enumerate().map(move |(n, line)| {
            let top = y;
            y += match line {
                Line::Title(_) => g.title,
                Line::Entry(_) => g.entry,
                Line::Colors(..) => g.cell,
            };
            (n, line, [g.r[0], top, g.r[2], y])
        })
    }

    fn cell(g: Grid, line: Rect, column: usize) -> Rect {
        let x = line[0] + column as i32 * g.cell;
        [x, line[1], x + g.cell, line[3]]
    }

    /// A row of what can be chosen. What asks for another colour is a button, and a title only text.
    fn is_row(&self, line: &Line) -> bool {
        match line {
            Line::Title(_) => false,
            Line::Entry(i) => self.items[*i].picked != Picked::More,
            Line::Colors(..) => true,
        }
    }

    /// The line of an item, and its first one and how many there are in it.
    fn line_of(&self, item: usize) -> Option<(usize, usize, usize)> {
        self.lines.iter().enumerate().find_map(|(n, line)| match *line {
            Line::Entry(i) if i == item => Some((n, i, 1)),
            Line::Colors(from, count) if (from..from + count).contains(&item) => Some((n, from, count)),
            _ => None,
        })
    }

    fn rect(&self, g: Grid, item: usize) -> Rect {
        self.places(g)
            .find_map(|(_, line, q)| match *line {
                Line::Entry(i) if i == item => Some(q),
                Line::Colors(from, count) if (from..from + count).contains(&item) => Some(Palette::cell(g, q, item - from)),
                _ => None,
            })
            .unwrap_or([0; 4])
    }

    fn at(&self, g: Grid, x: i32, y: i32) -> Option<usize> {
        let (_, line, q) = self.places(g).find(|(_, _, q)| contains(*q, x, y))?;
        match *line {
            Line::Entry(i) => Some(i),
            Line::Colors(from, count) => (0..count).find(|k| contains(Palette::cell(g, q, *k), x, y)).map(|k| from + k),
            Line::Title(_) => None,
        }
    }

    /// The keyboard goes to an item, whose column is the one to keep.
    fn stand(&mut self, item: usize) {
        self.cursor = item;
        if let Some((n, from, _)) = self.line_of(item)
            && matches!(self.lines[n], Line::Colors(..))
        {
            self.column = item - from;
        }
    }

    fn redraw(&self, cx: &mut EventCx<'_>, items: [Option<usize>; 2]) {
        let g = self.grid(cx.env, cx.rect);
        for i in items.into_iter().flatten() {
            // the focus may be drawn around it
            cx.redraw_in(inset(self.rect(g, i), -cx.spill()));
        }
    }

    fn go(&mut self, cx: &mut EventCx<'_>, to: usize, keep: bool) {
        let from = self.cursor;
        if keep {
            self.cursor = to;
        } else {
            self.stand(to);
        }
        if from != to {
            self.redraw(cx, [Some(from), Some(to)]);
        }
        let r = self.rect(self.grid(cx.env, cx.rect), to);
        cx.reveal(r);
    }

    /// The item of the line above or below, in the column kept.
    fn beside(&self, down: bool) -> Option<usize> {
        let (n, ..) = self.line_of(self.cursor)?;
        let place = |line: &Line| match *line {
            Line::Title(_) => None,
            Line::Entry(i) => Some(i),
            Line::Colors(from, count) => (count > 0).then(|| from + self.column.min(count - 1)),
        };
        if down { self.lines[n + 1..].iter().find_map(place) } else { self.lines[..n].iter().rev().find_map(place) }
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, item: usize) {
        let picked = self.items[item].picked;
        let before = (self.cursor, self.chosen);
        self.stand(item);
        if picked != Picked::More {
            self.chosen = Some(item);
        }
        self.redraw(cx, [Some(before.0), before.1]);
        self.redraw(cx, [Some(item), None]);
        cx.emit(Action::Command(picked.command(self.first)));
    }

    fn paint_entry(&self, cx: &mut Paint<'_>, i: usize, q: Rect, st: State) {
        // as an entry of a menu
        let st = st.when(st.has(State::HOT), State::SELECTED);
        cx.part(Part::MenuItem, q, st);
        let color = cx.env.label(Part::MenuItem, st);
        let left = q[0] + cx.px(4);
        let start = left + cx.size(Size::MenuLead);
        if self.chosen == Some(i) {
            let side = cx.size(Size::Icon).min(q[3] - q[1]);
            draw_icon(cx.target, Icon::Check, [left, q[1], start, q[3]], side, color, false);
        }
        cx.text(TextRole::Menu, &self.items[i].name, [start, q[1], q[2], q[3]], Align::Start, color);
    }

    fn paint_color(&self, cx: &mut Paint<'_>, i: usize, q: Rect, st: State) {
        let Picked::Color(mut color) = self.items[i].picked else { return };
        if st.has(State::DISABLED) {
            color = mix(color, cx.color(ColorRole::Window), 160);
        }
        let side = fit(q[2] - q[0], cx.env.scale().px16(SQUARE));
        let square = centred(q, side, side);
        let smooth = if cx.env.style.effect(Effect::Smooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth };
        let corners = Corners::all(cx.px(cx.env.style.corner(Corner::Check)).min(side / 2));
        fill_round(cx.target, square, corners, Brush::Solid(color), smooth);
        let (wide, line) = if st.has(State::HOT) { (cx.env.stroke(2), ColorRole::Text) } else { (cx.env.stroke(1), ColorRole::Line) };
        let line = cx.color(line);
        stroke_round(cx.target, square, corners, wide, line, smooth);
        if self.chosen == Some(i) {
            let side = fit(side, cx.env.scale().px16(MARK));
            draw_icon(cx.target, Icon::Check, square, side, ink_over(color), false);
        }
    }
}

/// Index of a line among what is told to a screen reader; an item has its own.
const LINES: usize = 1 << 20;

impl Widget for Palette {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let g = self.grid(cx.env, [0; 4]);
        let (lead, pad) = (cx.px(4) + cx.size(Size::MenuLead), cx.px(8));
        let wide = |cx: &mut Measure<'_>, line: &Line| match line {
            Line::Title(text) => cx.env.width(TextRole::Small, text),
            Line::Entry(i) => lead + cx.env.width(TextRole::Menu, &self.items[*i].name) + pad,
            Line::Colors(_, count) => *count as i32 * g.cell,
        };
        let width = self.lines.iter().map(|line| wide(cx, line)).max().unwrap_or(0);
        (width, self.places(g).last().map_or(0, |(_, _, q)| q[3]))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (g, base) = (self.grid(cx.env, cx.rect), cx.state.at_rest());
        let clip = inset(cx.target.clip(), -cx.env.spill());
        let seen = |q: Rect| !is_empty(intersect(clip, q));
        for (_, line, q) in self.places(g).filter(|p| seen(p.2)) {
            match *line {
                Line::Title(ref text) => {
                    let color = cx.color(if base.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::TextDim });
                    cx.text(TextRole::Small, text, q, Align::Start, color);
                }
                Line::Entry(i) => self.paint_entry(cx, i, q, self.track.state(cx.state, base, i)),
                Line::Colors(from, count) => {
                    for (i, q) in (0..count).map(|k| (from + k, Palette::cell(g, q, k))).filter(|c| seen(c.1)) {
                        self.paint_color(cx, i, q, self.track.state(cx.state, base, i));
                    }
                }
            }
        }
        if cx.state.has(State::FOCUSED) && !self.items.is_empty() {
            let q = self.rect(g, self.cursor);
            cx.part(Part::FocusRect, q, State::FOCUSED);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let g = self.grid(cx.env, cx.rect);
        let mut track = self.track;
        let pointer = track.follow(cx, event, |x, y| self.at(g, x, y), |i| self.rect(g, i));
        self.track = track;
        match pointer {
            Some(Pointer::Activate(i)) => {
                self.choose(cx, i);
                return true;
            }
            Some(what) => return what != Pointer::Pass,
            None => {}
        }
        match event {
            Event::Key(key, m) if !(m.alt || m.meta || self.items.is_empty()) => {
                let last = self.items.len() - 1;
                let (_, from, count) = self.line_of(self.cursor).unwrap_or((0, 0, 1));
                let to = match key {
                    Key::Home if m.ctrl => Some(0),
                    Key::End if m.ctrl => Some(last),
                    _ if m.ctrl => return false,
                    Key::Left => self.cursor.checked_sub(1),
                    Key::Right => Some(self.cursor + 1).filter(|i| *i <= last),
                    Key::Home => Some(from),
                    Key::End => Some(from + count - 1),
                    Key::Up | Key::Down => {
                        if let Some(to) = self.beside(key == Key::Down) {
                            self.go(cx, to, true);
                        }
                        return true;
                    }
                    Key::Enter | Key::Space => {
                        self.choose(cx, self.cursor);
                        return true;
                    }
                    _ => return false,
                };
                if let Some(to) = to {
                    self.go(cx, to, false);
                }
                true
            }
            Event::Item(i) if i < self.items.len() => {
                self.choose(cx, i);
                true
            }
            Event::Access(Some(i), AccessAction::Focus) if i < self.items.len() => {
                self.go(cx, i, false);
                true
            }
            _ => false,
        }
    }

    fn focusable(&self) -> bool {
        !self.items.is_empty()
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn tip_at(&self, env: &Env, r: Rect, x: i32, y: i32) -> Option<(usize, String)> {
        let i = self.at(self.grid(env, r), x, y)?;
        matches!(self.items[i].picked, Picked::Color(_)).then(|| (i, self.items[i].name.clone()))
    }

    fn access(&self) -> Access {
        let rows = self.lines.iter().filter(|l| self.is_row(l)).count();
        let columns = self.lines.iter().map(|l| if let Line::Colors(_, n) = l { *n } else { 1 }).max().unwrap_or(1);
        Access { active_item: self.focusable().then_some(self.cursor), cell: Some((rows as u32, columns as u32)), ..Access::new(Role::Grid, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (g, mut row, mut out) = (self.grid(env, r), 0, Vec::with_capacity(self.items.len() + self.lines.len()));
        for (n, line, rect) in self.places(g) {
            let (from, count) = match *line {
                Line::Title(ref text) => {
                    out.push(AccessItem { index: LINES + n, rect, depth: 0, access: Access::new(Role::Text, text) });
                    continue;
                }
                Line::Entry(i) if !self.is_row(line) => {
                    let access = Access { popup: Some(Popup::Dialog), ..Access::new(Role::Button, &self.items[i].name) };
                    out.push(AccessItem { index: i, rect, depth: 0, access });
                    continue;
                }
                Line::Entry(i) => (i, 1),
                Line::Colors(from, count) => (from, count),
            };
            row += 1;
            out.push(AccessItem { index: LINES + n, rect, depth: 0, access: Access::new(Role::Row, "") });
            for k in 0..count {
                let access = Access { selected: Some(self.chosen == Some(from + k)), cell: Some((row, k as u32 + 1)), ..Access::new(Role::Cell, &self.items[from + k].name) };
                let rect = if matches!(line, Line::Entry(_)) { rect } else { Palette::cell(g, rect, k) };
                out.push(AccessItem { index: from + k, rect, depth: 1, access });
            }
        }
        out
    }
}
