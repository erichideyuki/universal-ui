// SPDX-License-Identifier: MPL-2.0
//! The popup menu (destination: `uui-overlays`): items, the keyboard mark, the current option, the keyboard, the
//! placement in the window and the drawing order. Behaviour and geometry are here; the look of the popup, of an item,
//! of the separator and of the check is the theme's (`PartPainter`). The items carry an opaque `u32` chosen by the
//! app. The component returns the rectangles (`Geo`); the app registers them as hit regions.
//!
//! The width of the numbers: the natural width of the content, at least the width of the anchor and the minimum the
//! app asked for; the theme's `MenuMaxWidth` caps the natural width but never cuts below the app's minimum.
use crate::app::Key;
use crate::canvas::{Canvas, Font, Rect};
use crate::paint::{self, LEFT, grow};
use crate::theme::{Metric, Part, PartPainter, Role, State, need};
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Normal,
    Separator,
    /// A caption: not clickable.
    Caption,
}

pub struct Item {
    pub label: String,
    /// Secondary text after the label.
    pub sub: String,
    /// What the app wants back when the item is chosen.
    pub value: u32,
    pub kind: ItemKind,
    pub disabled: bool,
}

impl Item {
    pub fn new(label: &str, value: u32) -> Item {
        Item { label: String::from(label), sub: String::new(), value, kind: ItemKind::Normal, disabled: false }
    }

    pub fn disabled(label: &str) -> Item {
        Item { disabled: true, ..Item::new(label, 0) }
    }

    pub fn separator() -> Item {
        Item { kind: ItemKind::Separator, ..Item::new("", 0) }
    }

    pub fn caption(label: &str) -> Item {
        Item { kind: ItemKind::Caption, ..Item::new(label, 0) }
    }

    pub fn selectable(&self) -> bool {
        self.kind == ItemKind::Normal && !self.disabled
    }
}

/// Where a menu opens: the left edge, or the right edge with `right`, and `y` the top; `w` the width the owner asks
/// for (0: what the items ask for) and `min_w` the least width.
#[derive(Clone, Copy)]
pub struct At {
    pub x: i32,
    pub y: i32,
    pub right: bool,
    pub w: i32,
    pub min_w: i32,
}

/// The fonts of the text of a menu: the label and the small ones (secondary text and caption).
#[derive(Clone, Copy)]
pub struct Fonts<'a> {
    pub label: &'a Font,
    pub small: &'a Font,
}

pub struct Menu {
    pub at: At,
    pub items: Vec<Item>,
    /// The current option (a drop-down's value): drawn with the check.
    pub current: Option<usize>,
    /// The item marked by the keyboard.
    pub hl: Option<usize>,
}

/// What a key did to the menu.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The mark moved (or stayed at an end).
    Moved,
    /// Enter: the menu closes; the value of the chosen item, if there was one that can be chosen.
    Picked(Option<u32>),
    /// Escape: the menu closes.
    Closed,
}

/// Where everything of a menu is, in window coordinates.
pub struct Geo {
    pub rect: Rect,
    /// One rectangle per item: its row inside the popup.
    pub items: Vec<Rect>,
}

impl Menu {
    pub fn new(at: At, items: Vec<Item>, current: Option<usize>) -> Menu {
        Menu { at, items, current, hl: None }
    }

    /// The next item that can be chosen after `from`, going down or up; separators, captions and disabled items are
    /// skipped.
    pub fn step(&self, from: Option<usize>, down: bool) -> Option<usize> {
        let n = self.items.len();
        let order: Vec<usize> = if down { from.map_or(0, |i| i + 1)..n } else { 0..from.unwrap_or(n) }.collect();
        let mut found = order.into_iter().filter(|i| self.items[*i].selectable());
        if down { found.next() } else { found.next_back() }
    }

    /// The arrows go through the items that can be chosen, Enter chooses, Escape closes.
    pub fn key(&mut self, key: Key) -> Outcome {
        match key {
            Key::Up | Key::Down => {
                let from = self.hl.or(self.current);
                let next = self.step(from, key == Key::Down);
                // at the ends the mark stays where it is
                self.hl = next.or(self.hl).or(from);
                Outcome::Moved
            }
            Key::Enter => {
                let pick = self.hl.or(self.current);
                Outcome::Picked(pick.and_then(|i| self.items.get(i)).filter(|it| it.selectable()).map(|it| it.value))
            }
            Key::Escape => Outcome::Closed,
        }
    }

    /// The value of the item `i`, for a click.
    pub fn value(&self, i: usize) -> Option<u32> {
        self.items.get(i).map(|it| it.value)
    }

    fn row(&self, theme: &dyn PartPainter, it: &Item) -> i32 {
        match it.kind {
            ItemKind::Normal => need(theme, Metric::MenuItemHeight, 0),
            ItemKind::Caption => need(theme, Metric::MenuCaptionHeight, 0),
            ItemKind::Separator => need(theme, Metric::MenuSeparatorHeight, 0),
        }
    }

    /// The popup rectangle and the one of each item, kept inside the window of `win` size.
    pub fn geometry(&self, theme: &dyn PartPainter, fonts: Fonts, win: (i32, i32)) -> Geo {
        let (pad, ins, lead) = (need(theme, Metric::MenuPadding, 0), need(theme, Metric::MenuItemInset, 0), need(theme, Metric::MenuTextInset, 0));
        let check = if self.current.is_some() { need(theme, Metric::MenuCheckColumn, 0) } else { 0 };
        let gap = need(theme, Metric::MenuSecondaryGap, 0);
        let mut natural = 0;
        for it in &self.items {
            let sub = if it.sub.is_empty() { 0 } else { gap + fonts.small.width(&it.sub) };
            natural = natural.max(fonts.label.width(&it.label) + sub + ins * 2 + lead * 2 + check);
        }
        if let Some(max) = theme.metric(Metric::MenuMaxWidth, 0) {
            natural = natural.min(max);
        }
        natural = natural.max(theme.metric(Metric::MenuMinWidth, 0).unwrap_or(0));
        let w = natural.max(self.at.w).max(self.at.min_w);
        let h = self.items.iter().map(|it| self.row(theme, it)).sum::<i32>() + pad * 2;
        let x = if self.at.right { self.at.x - w } else { self.at.x };
        let (x, y) = (x.min(win.0 - w - 4).max(4), self.at.y.min(win.1 - h - 4).max(4));
        let mut iy = y + pad;
        let mut items = Vec::new();
        for it in &self.items {
            let ih = self.row(theme, it);
            items.push([x + ins, iy, x + w - ins, iy + ih]);
            iy += ih;
        }
        Geo { rect: [x, y, x + w, y + h], items }
    }

    /// What to repaint when the menu opens or closes: the popup and what the theme paints around it.
    pub fn area(&self, theme: &dyn PartPainter, geo: &Geo) -> Rect {
        grow(geo.rect, need(theme, Metric::PopupOverhang, 0))
    }

    /// Draws the menu. `pointer(i)` says whether the pointer is over the item `i` and whether it is pressed (the app
    /// knows: it registered the regions). `note` is told each text before it is drawn (the tests read it).
    pub fn draw(&self, cv: &mut Canvas, theme: &dyn PartPainter, fonts: Fonts, geo: &Geo, pointer: &dyn Fn(usize) -> (bool, bool), note: &mut dyn FnMut(&Font, i32, i32, i32, &str)) {
        let (lead, gap) = (need(theme, Metric::MenuTextInset, 0), need(theme, Metric::MenuSecondaryGap, 0));
        let check = if self.current.is_some() { need(theme, Metric::MenuCheckColumn, 0) } else { 0 };
        let r = geo.rect;
        let surface = Some(theme.text_color(Role::Surface, State::NONE));
        theme.draw(cv, Part::MenuPopup, r, State::NONE, None);
        for (i, it) in self.items.iter().enumerate() {
            let ir = geo.items[i];
            let ih = ir[3] - ir[1];
            match it.kind {
                ItemKind::Separator => {
                    theme.draw(cv, Part::MenuSeparator, ir, State::NONE, surface);
                }
                ItemKind::Caption => {
                    let color = theme.text_color(Role::Caption, State::NONE);
                    let (font, x, cy) = (fonts.small, ir[0] + lead, ir[1] + ih / 2 - 1);
                    note(font, x, cy, font.width(&it.label), &it.label);
                    paint::text(cv, font, x, cy, &it.label, color, LEFT);
                }
                ItemKind::Normal => {
                    let (hover, pressed) = if it.disabled { (false, false) } else { pointer(i) };
                    let state = State::NONE
                        .when(it.disabled, State::DISABLED)
                        .when(hover, State::HOT)
                        .when(pressed, State::PUSHED)
                        .when(self.hl == Some(i), State::SELECTED)
                        .when(self.current == Some(i), State::CHECKED);
                    theme.draw(cv, Part::MenuItem, ir, state, surface);
                    let fg = theme.label(Part::MenuItem, state).color;
                    let mut tx = ir[0] + lead;
                    if check > 0 {
                        if state.has(State::CHECKED) {
                            theme.draw(cv, Part::MenuCheck, [tx, ir[1], tx + check, ir[3]], state, surface);
                        }
                        tx += check;
                    }
                    let cy = ir[1] + ih / 2;
                    note(fonts.label, tx, cy, fonts.label.width(&it.label), &it.label);
                    let lw = paint::text(cv, fonts.label, tx, cy, &it.label, fg, LEFT);
                    if !it.sub.is_empty() {
                        let sub = if it.disabled { fg } else { theme.text_color(Role::Secondary, state) };
                        note(fonts.small, tx + lw + gap, cy, fonts.small.width(&it.sub), &it.sub);
                        paint::text(cv, fonts.small, tx + lw + gap, cy, &it.sub, sub, LEFT);
                    }
                }
            }
        }
    }
}
