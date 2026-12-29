// SPDX-License-Identifier: MPL-2.0

//! The strip above the headers with the columns that group: a header is dragged into it, and a column of it to another place in it or
//! out of it.

use super::*;

/// How far the pointer goes with the button down before that is a drag, in logical pixels (our choice).
const FAR: i32 = 5;
/// Space around the columns in the strip (our choice).
const PAD: i32 = 6;

/// A column that is held.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grip {
    pub column: usize,
    /// Its level, when it was taken from the strip.
    pub from: Option<usize>,
    /// On the mark that takes it out.
    closes: bool,
    /// Where the pointer was and is, from the corner of the grid: what is around may scroll it along.
    start: (i32, i32),
    now: (i32, i32),
    pub lifted: bool,
}

impl Grip {
    pub fn new(p: &Places, column: usize, from: Option<usize>, (x, y): (i32, i32)) -> Grip {
        let start = (x - p.panel[0], y - p.panel[1]);
        Grip { column, from, closes: false, start, now: start, lifted: false }
    }

    /// Where the pointer is in the window.
    pub fn at(&self, p: &Places) -> (i32, i32) {
        (self.now.0 + p.panel[0], self.now.1 + p.panel[1])
    }
}

/// Where the text of a chip is, its order, and the mark that takes it out.
fn pieces(env: &Env, r: Rect) -> [Rect; 3] {
    let m = env.chip();
    let close = [r[2] - m.pad_icon - m.icon, r[1], r[2] - m.pad_icon, r[3]];
    let order = [close[0] - m.gap - m.icon, r[1], close[0] - m.gap, r[3]];
    [[r[0] + m.pad, r[1], order[0] - m.gap, r[3]], order, close]
}

/// What of it belongs to that mark: all that is after the order.
fn mark_area(env: &Env, r: Rect) -> Rect {
    [pieces(env, r)[2][0] - env.chip().gap, r[1], r[2], r[3]]
}

fn chip_height(env: &Env) -> i32 {
    env.chip().height.max(env.line(TextRole::Chip))
}

impl Grid {
    /// With a strip above the headers, where the user drags the columns to group by. A press on one of them turns the order of its groups
    /// over, and its mark, Delete, or a drag out of the strip takes it away. Ctrl+G on a header does what the drag does.
    pub fn group_panel(mut self, on: bool) -> Grid {
        self.panel = on;
        self
    }

    pub(super) fn panel_height(&self, env: &Env) -> i32 {
        if self.panel { chip_height(env) + 2 * env.px(PAD) } else { 0 }
    }

    /// There is something over the rows that does not go along with them.
    pub(super) fn covers(&self) -> bool {
        self.loading.is_some() || self.grip.is_some_and(|g| g.lifted)
    }

    fn title(&self, column: usize) -> &str {
        self.columns.get(column).map_or("", |c| &c.title)
    }

    fn chip_width(&self, env: &mut Env, column: usize) -> i32 {
        let m = env.chip();
        m.pad + env.width(TextRole::Chip, self.title(column)) + 2 * (m.gap + m.icon) + m.pad_icon
    }

    /// Where the columns are in the strip.
    fn chips(&self, env: &mut Env, panel: Rect) -> Vec<Rect> {
        if is_empty(panel) {
            return Vec::new();
        }
        let (pad, high) = (env.px(PAD), chip_height(env));
        let most = (panel[2] - panel[0] - pad) / self.groups.len().max(1) as i32 - pad;
        let wide: Vec<i32> = self.groups.iter().map(|g| self.chip_width(env, g.column)).collect();
        // when they do not fit, the long ones give in
        let fits = wide.iter().sum::<i32>() <= most * wide.len() as i32;
        let mut x = panel[0] + pad;
        wide.into_iter().map(|w| {
            let w = if fits { w } else { w.min(most) }.max(0);
            let r = [x, panel[1] + pad, x + w, panel[1] + pad + high];
            x += w + pad;
            r
        }).collect()
    }

    /// The level that what is dragged would have if it were let go now, and where the mark of that is.
    fn target(&self, env: &mut Env, p: &Places) -> Option<(usize, i32)> {
        let grip = self.grip.filter(|g| g.lifted)?;
        let (x, y) = grip.at(p);
        let can = grip.from.is_some() || self.columns.get(grip.column).is_some_and(|c| c.groupable);
        if !can || !contains(p.panel, x, y) {
            return None;
        }
        let half = env.px(PAD) / 2;
        let others: Vec<Rect> = self.chips(env, p.panel).into_iter().enumerate().filter(|(i, _)| Some(*i) != grip.from).map(|(_, r)| r).collect();
        let level = others.iter().filter(|r| (r[0] + r[2]) / 2 < x).count();
        let x = match (others.get(level), others.last()) {
            (Some(next), _) => next[0] - half,
            (None, Some(last)) => last[2] + half,
            _ => p.panel[0] + half,
        };
        Some((level, x))
    }

    /// Where what is dragged is drawn: below the pointer, for the place it goes to be seen.
    fn dragged(&self, env: &mut Env, p: &Places) -> Option<Rect> {
        let grip = self.grip.filter(|g| g.lifted)?;
        let wide = match grip.from {
            Some(_) => self.chip_width(env, grip.column),
            None => 2 * env.chip().pad + env.width(TextRole::Chip, self.title(grip.column)),
        };
        let (w, h) = (wide, chip_height(env));
        let (x, y) = grip.at(p);
        let (x, y) = (x - w / 2, y + env.px(8));
        Some([x, y, x + w, y + h])
    }

    /// The user groups by other columns.
    fn regroup(&mut self, cx: &mut EventCx<'_>, groups: &[Sort]) {
        self.look_ahead(cx.env, cx.rect);
        self.set_groups(groups);
        self.arranged(cx);
        cx.redraw();
    }

    /// Puts a column at a level, from the headers or from another level.
    pub(super) fn put_in_groups(&mut self, cx: &mut EventCx<'_>, column: usize, from: Option<usize>, level: usize) {
        let mut groups = self.groups.clone();
        let old = groups.clone();
        // it keeps the order it has
        let sort = self.sorts.iter().find(|s| s.column == column).copied().unwrap_or(Sort { column, ascending: true });
        let sort = from.filter(|f| *f < groups.len()).map_or(sort, |f| groups.remove(f));
        groups.insert(level.min(groups.len()), sort);
        if groups != old {
            self.regroup(cx, &groups);
        }
    }

    pub(super) fn ungroup(&mut self, cx: &mut EventCx<'_>, level: usize) {
        let mut groups = self.groups.clone();
        if level < groups.len() {
            groups.remove(level);
            self.regroup(cx, &groups);
        }
    }

    /// Turns the order of the groups of a level over.
    pub(super) fn turn_group(&mut self, cx: &mut EventCx<'_>, level: usize) {
        let mut groups = self.groups.clone();
        if let Some(group) = groups.get_mut(level) {
            group.ascending = !group.ascending;
            self.regroup(cx, &groups);
        }
    }

    /// The keyboard goes to a column of the strip.
    pub(super) fn go_to_chip(&mut self, cx: &mut EventCx<'_>, level: Option<usize>) {
        let cell = self.active();
        (self.chip, self.chip_mark) = (level, false);
        cx.redraw_in(self.places(cx.env, cx.rect).panel);
        cell.into_iter().for_each(|c| self.touch(cx, c));
    }

    /// The item of the mark that takes a column out: after all the others.
    fn close_index(&self, column: usize) -> usize {
        self.index_of(Some(self.lines_count() + 2), Some(column))
    }

    /// The level of a column of the panel, by its item, and whether it is that of its mark.
    pub(super) fn chip_by(&self, index: usize) -> Option<(usize, bool)> {
        let of = |mark| self.groups.iter().position(|g| index == if mark { self.close_index(g.column) } else { g.column + 1 });
        of(false).map(|level| (level, false)).or_else(|| of(true).map(|level| (level, true)))
    }

    /// The item where the keyboard is in the panel.
    pub(super) fn chip_item(&self) -> Option<usize> {
        let column = self.groups.get(self.chip?)?.column;
        Some(if self.chip_mark { self.close_index(column) } else { column + 1 })
    }

    /// The keyboard goes to the mark of a column of the panel.
    pub(super) fn go_to_mark(&mut self, cx: &mut EventCx<'_>, level: usize) {
        self.go_to_chip(cx, Some(level));
        self.chip_mark = true;
    }

    pub(super) fn chip_key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods) -> bool {
        let (level, last) = (self.chip.unwrap_or(0), self.groups.len().saturating_sub(1));
        let ctrl = mods.ctrl || mods.meta;
        match key {
            Key::Left | Key::Right if ctrl => {
                let to = if key == Key::Left { level.saturating_sub(1) } else { (level + 1).min(last) };
                if to != level {
                    let column = self.groups[level].column;
                    self.chip = Some(to);
                    self.put_in_groups(cx, column, Some(level), to);
                }
            }
            // to the mark of the column and back, and out of the grid from there
            Key::Tab if self.chip_mark == mods.shift => if mods.shift { self.go_to_chip(cx, Some(level)) } else { self.go_to_mark(cx, level) },
            Key::Left if self.chip_mark => self.go_to_chip(cx, Some(level)),
            Key::Left => self.go_to_chip(cx, Some(level.saturating_sub(1))),
            Key::Right => self.go_to_chip(cx, Some((level + 1).min(last))),
            Key::Home => self.go_to_chip(cx, Some(0)),
            Key::End => self.go_to_chip(cx, Some(last)),
            Key::Enter | Key::Space if self.chip_mark => self.take_out(cx, level),
            Key::Enter | Key::Space => self.turn_group(cx, level),
            Key::Delete | Key::Backspace => self.take_out(cx, level),
            Key::Letter('g') if ctrl => self.take_out(cx, level),
            Key::Down => {
                let first = self.first_column().unwrap_or(0);
                let column = self.active().map_or(first, |c| c.column);
                self.go(cx, Cell { row: None, column }, false);
            }
            Key::Up | Key::PageUp | Key::PageDown => {}
            _ => return false,
        }
        true
    }

    /// The keyboard goes to the column before the one that is taken out, or to the headers.
    pub(super) fn take_out(&mut self, cx: &mut EventCx<'_>, level: usize) {
        let column = self.groups[level].column;
        (self.chip_mark, self.hot_chip) = (false, None);
        self.chip = (self.groups.len() > 1).then(|| level.saturating_sub(1));
        if self.chip.is_none() {
            self.active = Some(Cell { row: None, column });
        }
        self.ungroup(cx, level);
    }

    /// What the pointer does in the strip, and with a column that is held; `None` when it is not about them.
    pub(super) fn panel_event(&mut self, cx: &mut EventCx<'_>, p: &Places, event: Event) -> Option<bool> {
        match event {
            Event::Down { x, y, button: Button::Main, .. } if contains(p.panel, x, y) => {
                cx.no_ink();
                let chips = self.chips(cx.env, p.panel);
                if let Some(level) = chips.iter().position(|r| contains(*r, x, y)) {
                    let closes = contains(mark_area(cx.env, chips[level]), x, y);
                    self.grip = Some(Grip { closes, ..Grip::new(p, self.groups[level].column, Some(level), (x, y)) });
                    self.go_to_chip(cx, Some(level));
                }
                Some(true)
            }
            Event::Move { x, y } => {
                let Some(mut grip) = self.grip else {
                    let chips = self.chips(cx.env, p.panel);
                    let hot = chips.iter().position(|r| contains(*r, x, y)).map(|i| (i, contains(mark_area(cx.env, chips[i]), x, y)));
                    if self.hot_chip != hot {
                        self.hot_chip = hot;
                        cx.redraw_in(p.panel);
                    }
                    return None;
                };
                let (before, mark) = (self.dragged(cx.env, p), self.mark_beside(cx.env, p));
                grip.now = (x - p.panel[0], y - p.panel[1]);
                let far = cx.px(FAR);
                if !grip.lifted && (grip.now.0 - grip.start.0).abs().max((grip.now.1 - grip.start.1).abs()) >= far {
                    grip.lifted = true;
                    // it is no press on the header any more
                    self.pressed = None;
                    self.grip = Some(grip);
                    self.jump(cx, p);
                }
                self.grip = Some(grip);
                if grip.lifted {
                    // its shadow, too
                    let reach = cx.px(8);
                    before.into_iter().chain(self.dragged(cx.env, p)).for_each(|r| cx.redraw_in(intersect(inset(r, -reach), cx.rect)));
                    cx.redraw_in(p.panel);
                    let now = self.mark_beside(cx.env, p);
                    if mark != now {
                        mark.into_iter().chain(now).for_each(|r| cx.redraw_in(r));
                    }
                    self.scroll_columns(cx);
                }
                Some(true)
            }
            Event::Up { x, y, inside } => {
                let grip = self.grip?;
                self.grip = Some(Grip { now: (x - p.panel[0], y - p.panel[1]), ..grip });
                if !grip.lifted {
                    // a press on a header is of the header
                    let level = grip.from?;
                    self.grip = None;
                    let same = self.chips(cx.env, p.panel).get(level).is_some_and(|r| contains(*r, x, y));
                    match same {
                        true if grip.closes => self.take_out(cx, level),
                        true => self.turn_group(cx, level),
                        false => {}
                    }
                } else {
                    let (target, beside) = (self.target(cx.env, p), self.landing(p));
                    self.grip = None;
                    match (target, grip.from) {
                        (Some((level, _)), from) => self.put_in_groups(cx, grip.column, from, level),
                        // from the strip it stops to group, there
                        (None, from) if beside.is_some() => {
                            if let Some((other, after, _)) = beside {
                                self.put_beside(cx, grip.column, other, after);
                            }
                            if let Some(from) = from {
                                self.ungroup(cx, from);
                            }
                        }
                        // a press that ended in another way is let go outside
                        (None, Some(from)) if inside => self.ungroup(cx, from),
                        _ => {}
                    }
                    cx.redraw();
                }
                Some(true)
            }
            Event::Leave => {
                if self.hot_chip.take().is_some() {
                    cx.redraw_in(p.panel);
                }
                None
            }
            _ => None,
        }
    }

    /// `mark` is the state of the mark that takes it out.
    fn paint_chip(&self, cx: &mut Paint<'_>, part: Common, r: Rect, group: Sort, (st, mark): (State, State)) {
        cx.common(part, r, st);
        let ([text, order, close], ink) = (pieces(cx.env, r), cx.label(part, st));
        let side = order[2] - order[0];
        cx.label_text(TextRole::Chip, part, st, self.title(group.column), text, Align::Start);
        draw_icon(cx.target, if group.ascending { Icon::Up } else { Icon::Chevron }, order, side, ink, false);
        draw_mark_button(cx, Icon::Close, close, mark, ink);
    }

    pub(super) fn paint_group_panel(&self, cx: &mut Paint<'_>, p: &Places) {
        let clip = cx.target.clip();
        let view = intersect(clip, p.panel);
        if is_empty(view) {
            return;
        }
        cx.target.set_clip(view);
        // apart from the rows, as the navigation is
        let (side, line, thick) = (cx.color(ColorRole::SideBar), cx.color(ColorRole::Line), cx.env.stroke(1));
        cx.target.fill(p.panel, side);
        cx.target.fill([p.panel[0], p.panel[3] - thick, p.panel[2], p.panel[3]], line);
        let base = cx.state.only(State::ACTIVE.with(State::DISABLED).with(State::NESTED));
        let chips = self.chips(cx.env, p.panel);
        if chips.is_empty() {
            let (text, ink) = (cx.env.words.drag_to_group.clone(), cx.color(ColorRole::TextDim));
            let pad = pads(cx.env).1;
            cx.text(TextRole::Body, &*text, [p.panel[0] + pad, p.panel[1], p.panel[2] - pad, p.panel[3]], Align::Start, ink);
        }
        for (i, (r, group)) in chips.into_iter().zip(&self.groups).enumerate() {
            let can = !cx.state.has(State::DISABLED);
            let of = |mark: bool| {
                let held = self.grip.is_some_and(|g| g.from == Some(i) && !g.lifted && g.closes == mark);
                let ring = self.chip == Some(i) && self.chip_mark == mark && cx.state.has(State::FOCUSED);
                let hot = self.hot_chip == Some((i, mark)) && self.grip.is_none() && can;
                base.when(hot, State::HOT).when(held, State::PUSHED).when(ring, State::FOCUSED)
            };
            self.paint_chip(cx, Common::Chip, r, *group, (of(false), of(true)));
        }
        if let Some((_, x)) = self.target(cx.env, p) {
            let (thick, pad) = (cx.px(2), cx.px(PAD) / 2);
            super::moving::paint_mark_line(cx, [x - thick / 2, p.panel[1] + pad, x - thick / 2 + thick, p.panel[3] - pad]);
        }
        cx.target.set_clip(clip);
    }

    /// The column that is dragged, over all the rest.
    pub(super) fn paint_dragged(&self, cx: &mut Paint<'_>, p: &Places) {
        let Some((r, grip)) = self.dragged(cx.env, p).zip(self.grip) else { return };
        let all = self.groups.iter().chain(&self.sorts);
        let group = all.copied().find(|s| s.column == grip.column).unwrap_or(Sort { column: grip.column, ascending: true });
        let base = cx.state.only(State::ACTIVE.with(State::NESTED));
        let part = Common::FormedChip(ChipForm { elevated: true, ..ChipForm::default() });
        if grip.from.is_some() {
            return self.paint_chip(cx, part, r, group, (base, base));
        }
        // a header has none of the marks of the strip
        cx.common(part, r, base);
        cx.label_text(TextRole::Chip, part, base, self.title(grip.column), r, Align::Centre);
    }

    /// The strip for assistive technology: a tool bar with a button for each column.
    pub(super) fn panel_items(&self, env: &mut Env, panel: Rect) -> Vec<AccessItem> {
        if is_empty(panel) {
            return Vec::new();
        }
        let mut bar = Access::new(Role::ToolBar, &env.words.grouping);
        if self.groups.is_empty() {
            bar.description.clone_from(&env.words.drag_to_group);
        }
        let mut out = alloc::vec![AccessItem { index: 0, rect: panel, depth: 0, access: bar }];
        for (rect, group) in self.chips(env, panel).into_iter().zip(&self.groups) {
            let words = &env.words;
            let order = if group.ascending { &words.ascending } else { &words.descending };
            let access = Access { value: Some(order.clone()), description: words.delete_removes.clone(), ..Access::new(Role::Button, self.title(group.column)) };
            out.push(AccessItem { index: group.column + 1, rect, depth: 1, access });
            let mark = Access { description: self.title(group.column).into(), ..Access::new(Role::Button, &env.words.remove) };
            out.push(AccessItem { index: self.close_index(group.column), rect: mark_area(env, rect), depth: 1, access: mark });
        }
        out
    }
}
