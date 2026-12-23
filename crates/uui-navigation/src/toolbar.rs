// SPDX-License-Identifier: MPL-2.0

//! Tool bar (WAI-ARIA "Toolbar" pattern): one stop of the Tab order, arrows
//! move inside it. It paints its own buttons from data; those that do not fit
//! go to a "more" menu.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, key_step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{contains, is_empty};
use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};

use crate::kept::{Kept, painted, place, repaint};

/// A button of a tool bar, or a separator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolItem {
    /// The number told in `Action::Command`.
    pub command: u32,
    /// Name; shown when `text`, told to assistive technology always.
    pub label: String,
    /// Icon.
    pub icon: Option<Icon>,
    /// Shows the label beside the icon.
    pub text: bool,
    /// `Some` for a toggle button.
    pub checked: Option<bool>,
    /// A disabled button is skipped.
    pub enabled: bool,
    /// A line between groups.
    pub separator: bool,
}

impl ToolItem {
    /// A button with an icon.
    pub fn new(command: u32, icon: Icon, label: &str) -> ToolItem {
        ToolItem { command, label: label.into(), icon: Some(icon), text: false, checked: None, enabled: true, separator: false }
    }

    /// A button with a label only.
    pub fn labelled(command: u32, label: &str) -> ToolItem {
        ToolItem { icon: None, text: true, ..ToolItem::new(command, Icon::More, label) }
    }

    /// A separator.
    pub fn separator() -> ToolItem {
        ToolItem { separator: true, enabled: false, ..ToolItem::labelled(0, "") }
    }

    /// Shows the label beside the icon.
    pub fn text(mut self) -> ToolItem {
        self.text = true;
        self
    }

    /// Makes it a toggle button, on or off.
    pub fn checked(mut self, on: bool) -> ToolItem {
        self.checked = Some(on);
        self
    }

    /// Enables or disables it.
    pub fn enabled(mut self, on: bool) -> ToolItem {
        self.enabled = on;
        self
    }
}

/// A band of buttons. Emits `Command(n)`; a toggle button flips before it.
#[derive(Clone, Debug, Default)]
pub struct ToolBar {
    items: Vec<ToolItem>,
    name: String,
    active: Option<usize>,
    track: Track,
    focused: bool,
    open: bool,
    bare: bool,
    places: Kept<Places>,
}

/// Where the parts of a bar go.
#[derive(Clone, Debug)]
struct Places {
    /// The items, empty for those in the menu, and the "more" button last,
    /// empty when there is none.
    rects: Vec<Rect>,
    /// Backgrounds behind the runs between separators, in a bare bar of a
    /// theme that has them.
    groups: Vec<Rect>,
}

impl Places {
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        self.rects.iter().position(|r| contains(*r, x, y))
    }
}

impl ToolBar {
    /// A bar with these buttons.
    pub fn new(name: &str, items: Vec<ToolItem>) -> ToolBar {
        ToolBar { items, name: name.into(), ..ToolBar::default() }
    }

    /// Without the band, for an appbar or a card, whose background shows. The
    /// runs between separators are groups, with a background of their own in the
    /// themes that have one (`Size::ToolGroupGap` is not 0); in the others the
    /// separators are lines.
    pub fn bare(mut self) -> ToolBar {
        self.bare = true;
        self
    }

    /// The items, to change checks and enabled states.
    pub fn items_mut(&mut self) -> &mut Vec<ToolItem> {
        self.places.clear();
        &mut self.items
    }

    /// The items.
    pub fn items(&self) -> &[ToolItem] {
        &self.items
    }

    /// Space around the buttons at the ends, space inside a group and space
    /// between two groups; this one is 0 when separators are lines.
    fn spaces(&self, env: &Env) -> (i32, i32, i32) {
        if !self.bare {
            return (env.size(Size::Gap) / 2, 0, 0);
        }
        match env.size(Size::ToolGroupGap) {
            0 => (0, 0, 0),
            gap => (0, env.size(Size::ToolGroupPad), gap),
        }
    }

    /// Height of the buttons.
    fn button(env: &Env) -> i32 {
        env.row(Size::IconButton, TextRole::Button)
    }

    /// Height of the band: larger buttons keep the space around them.
    pub(crate) fn height(env: &Env) -> i32 {
        env.size(Size::ToolBar) + ToolBar::button(env) - env.size(Size::IconButton)
    }

    fn width(&self, env: &mut Env, t: &ToolItem) -> i32 {
        let gap = env.size(Size::Gap);
        if t.separator {
            let (_, pad, between) = self.spaces(env);
            return if between > 0 { between + 2 * pad } else { gap + env.stroke(1) };
        }
        let side = env.size(Size::IconButtonWidth);
        if !t.text {
            return side;
        }
        let text = env.width(TextRole::Button, &t.label);
        let icon = t.icon.map_or(0, |_| env.size(Size::IconButtonIcon) + gap / 2);
        (text + icon + 2 * gap).max(side)
    }

    fn places(&self, env: &mut Env, r: Rect) -> Rc<Places> {
        self.places.get(r, || {
            let (ends, pad, between) = self.spaces(env);
            let h = ToolBar::button(env).min(r[3] - r[1] - 2 * pad).max(0);
            let y = mid(r[1], r[3], h);
            let widths: Vec<i32> = self.items.iter().map(|t| self.width(env, t)).collect();
            let (mut x, last) = (r[0] + ends + pad, r[2] - ends - pad);
            let fits = x + widths.iter().sum::<i32>() <= last;
            // with no room even for it there is nothing
            let start = last - env.size(Size::IconButtonWidth);
            let more = if start < x { [0; 4] } else { [start, y, last, y + h] };
            let end = match () {
                () if fits => last,
                // the "more" button is a group of its own
                () if between > 0 => more[0] - between - 2 * pad,
                () => more[0],
            };
            let mut full = false;
            let mut rects: Vec<Rect> = widths
                .into_iter()
                .map(|w| {
                    full |= x + w > end;
                    if full {
                        return [0; 4];
                    }
                    x += w;
                    [x - w, y, x, y + h]
                })
                .collect();
            if full {
                // a separator is between two buttons
                if let Some(i) = rects.iter().rposition(|q| !is_empty(*q)).filter(|i| self.items[*i].separator) {
                    rects[i] = [0; 4];
                }
            }
            rects.push(if full { more } else { [0; 4] });
            let mut groups = Vec::new();
            if between > 0 {
                let mut run: Option<Rect> = None;
                for (i, q) in rects.iter().enumerate() {
                    if i == self.items.len() || self.items[i].separator {
                        groups.extend(run.take());
                    } else if !is_empty(*q) {
                        let from = run.map_or(q[0] - pad, |g| g[0]);
                        run = Some([from, y - pad, q[2] + pad, y + h + pad]);
                    }
                }
                if full && !is_empty(more) {
                    groups.push([more[0] - pad, y - pad, more[2] + pad, y + h + pad]);
                }
            }
            Places { rects, groups }
        })
    }

    /// Index of the "more" button.
    fn more(&self) -> usize {
        self.items.len()
    }

    /// Whether the keyboard and the pointer reach a place.
    fn can(&self, places: &Places, i: usize) -> bool {
        !is_empty(places.rects[i]) && self.items.get(i).is_none_or(|t| t.enabled && !t.separator)
    }

    fn current(&self, places: &Places) -> Option<usize> {
        let mut all = 0..places.rects.len();
        self.active.filter(|a| *a < places.rects.len() && self.can(places, *a)).or_else(|| all.find(|i| self.can(places, *i)))
    }

    fn close_menu(&mut self, cx: &mut EventCx<'_>) {
        if self.open {
            cx.close_owned();
            self.repaint_more(cx);
            self.open = false;
        }
    }

    fn run(&mut self, cx: &mut EventCx<'_>, i: usize) {
        let places = self.places(cx.env, cx.rect);
        let Some(&place) = places.rects.get(i).filter(|_| self.can(&places, i)) else { return };
        repaint(cx, place);
        if i == self.more() && self.open {
            self.close_menu(cx);
        } else if i == self.more() {
            let hidden = self.items.iter().zip(&places.rects).filter(|(_, r)| is_empty(**r)).map(|(t, _)| t);
            let mut entries: Vec<MenuEntry> = hidden
                .skip_while(|t| t.separator)
                .map(|t| {
                    if t.separator {
                        return MenuEntry::separator();
                    }
                    let mut e = MenuEntry::new(t.command, &t.label).enabled(t.enabled);
                    e.icon = t.icon;
                    e.checked = t.checked;
                    e
                })
                .collect();
            while entries.last().is_some_and(|e| e.separator) {
                entries.pop();
            }
            cx.open(MenuPopup::new(entries).named(&self.name).active_first(), MenuPopup::layer_below(place));
            self.open = true;
        } else {
            let t = &mut self.items[i];
            if let Some(on) = &mut t.checked {
                *on = !*on;
            }
            cx.emit(Action::Command(t.command));
            self.close_menu(cx);
        }
    }

    fn repaint_more(&self, cx: &mut EventCx<'_>) {
        if let Some(q) = self.places(cx.env, cx.rect).rects.last() {
            repaint(cx, *q);
        }
    }

    /// Moves the keyboard to a place.
    fn go(&mut self, cx: &mut EventCx<'_>, places: &Places, i: usize) {
        for i in self.current(places).into_iter().chain([i]) {
            repaint(cx, places.rects[i]);
        }
        self.active = Some(i);
    }
}

impl Widget for ToolBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (ends, pad, _) = self.spaces(cx.env);
        let w: i32 = self.items.iter().map(|t| self.width(cx.env, t)).sum::<i32>() + 2 * (ends + pad);
        let h = if self.bare { ToolBar::button(cx.env) + 2 * pad } else { ToolBar::height(cx.env) };
        (w.min(max.0), h.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.places.clear();
        self.places(cx.env, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        if !self.bare {
            cx.common(Common::ToolBar, r, still);
        }
        let places = self.places(cx.env, r);
        for &q in &places.groups {
            if painted(cx, q) {
                cx.common(Common::ToolGroup, q, still);
            }
        }
        let focus = if cx.state.has(State::FOCUSED) { self.current(&places) } else { None };
        let part = Common::IconButton(IconButtonKind::Standard);
        let (icon, gap) = (cx.size(Size::IconButtonIcon), cx.size(Size::Gap));
        for (i, &q) in places.rects.iter().enumerate() {
            if !painted(cx, q) {
                continue;
            }
            let state = self.track.state(cx.state, still, i).when(focus == Some(i), State::FOCUSED);
            let Some(t) = self.items.get(i) else {
                let state = state.when(self.open, State::OPEN.with(State::PUSHED));
                cx.common(part, q, state);
                let color = cx.label(part, state);
                draw_icon(cx.target, Icon::More, cx.env.content(Part::Common(part), q, state), icon, color, false);
                continue;
            };
            if t.separator {
                if places.groups.is_empty() {
                    let (line, short) = (cx.env.stroke(1), cx.px(2));
                    let x = mid(q[0], q[2], line);
                    cx.common(Common::Divider, [x, q[1] + short, x + line, q[3] - short], still);
                }
                continue;
            }
            let state = state.when(!t.enabled, State::DISABLED).when(t.checked == Some(true), State::CHECKED);
            cx.common(part, q, state);
            let inner = cx.env.content(Part::Common(part), q, state);
            let color = cx.label(part, state);
            if let Some(mark) = t.icon {
                let area = if t.text { [inner[0] + gap, inner[1], inner[0] + gap + icon, inner[3]] } else { inner };
                draw_icon(cx.target, mark, area, icon, color, false);
            }
            if t.text {
                let left = inner[0] + gap + t.icon.map_or(0, |_| icon + gap / 2);
                cx.text(TextRole::Button, &t.label, [left, inner[1], inner[2] - gap, inner[3]], Align::Centre, color);
            }
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let places = self.places(cx.env, cx.rect);
        let at = |x, y| places.at(x, y).filter(|i| self.items.get(*i).is_none_or(|t| t.enabled && !t.separator));
        if let Some(pointer) = self.track.follow(cx, event, at, |i| place(&places.rects, i)) {
            return match pointer {
                Pointer::Down(i) => {
                    self.go(cx, &places, i);
                    if i != self.more() {
                        self.close_menu(cx); // the tree leaves it to its opener
                    }
                    true
                }
                Pointer::Activate(i) => {
                    self.run(cx, i);
                    true
                }
                Pointer::Used => true,
                Pointer::Pass => false,
            };
        }
        match event {
            Event::Focus(on) => self.focused = on,
            Event::Item(i) => self.run(cx, i),
            Event::Access(Some(i), what) if i < places.rects.len() && self.can(&places, i) => match what {
                AccessAction::Focus => {
                    self.go(cx, &places, i);
                    if i != self.more() {
                        self.close_menu(cx);
                    }
                }
                AccessAction::Expand if i == self.more() => {
                    if !self.open {
                        self.run(cx, i);
                    }
                }
                AccessAction::Collapse if i == self.more() => self.close_menu(cx),
                _ => return false,
            },
            Event::Layer(action) => {
                self.open = false;
                self.repaint_more(cx);
                if let Action::Command(c) = action {
                    if let Some(on) = self.items.iter_mut().find(|t| t.command == c && !t.separator).and_then(|t| t.checked.as_mut()) {
                        *on = !*on;
                    }
                    cx.emit(Action::Command(c));
                }
            }
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => {
                let now = self.current(&places);
                if let Some(to) = key_step(key, Key::Left, Key::Right, places.rects.len(), now, |i| self.can(&places, i)) {
                    self.go(cx, &places, to);
                    return true;
                }
                match (key, now) {
                    (Key::Enter | Key::Space, Some(i)) => self.run(cx, i),
                    (Key::Enter | Key::Space, None) => {}
                    (Key::Down, Some(i)) if i == self.more() => self.run(cx, i),
                    _ => return false,
                }
            }
            _ => return false,
        }
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        let active_item = self.places.last().and_then(|p| self.current(&p));
        Access { active_item, vertical: Some(false), ..Access::new(Role::ToolBar, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let places = self.places(env, r);
        let shown = places.rects.iter().copied().enumerate().filter(|(i, q)| !is_empty(*q) && self.items.get(*i).is_none_or(|t| !t.separator));
        shown
            .map(|(index, rect)| {
                let mut access = Access::new(Role::Button, self.items.get(index).map_or(&*env.words.more, |t| &t.label));
                match self.items.get(index) {
                    Some(t) => (access.checked, access.disabled) = (t.checked.map(Checked::from), !t.enabled),
                    None => (access.popup, access.expanded) = (Some(Popup::Menu), Some(self.open)),
                }
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}
