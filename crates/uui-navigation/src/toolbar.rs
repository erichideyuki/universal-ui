// SPDX-License-Identifier: MPL-2.0

//! Tool bar (WAI-ARIA "Toolbar" pattern): one stop of the Tab order, arrows
//! move inside it. It paints its own buttons from data; those that do not fit
//! go to a "more" menu.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, among, key_step};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::is_empty;
use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};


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
}

/// Index used for the "more" button.
const MORE: usize = usize::MAX;

impl ToolBar {
    /// A bar with these buttons.
    pub fn new(name: &str, items: Vec<ToolItem>) -> ToolBar {
        ToolBar { items, name: name.into(), ..ToolBar::default() }
    }

    /// The items, to change checks and enabled states.
    pub fn items_mut(&mut self) -> &mut Vec<ToolItem> {
        &mut self.items
    }

    /// The items.
    pub fn items(&self) -> &[ToolItem] {
        &self.items
    }

    fn width(env: &mut Env, t: &ToolItem) -> i32 {
        let gap = env.style.size(Size::Gap);
        if t.separator {
            return gap + 1;
        }
        let side = env.style.size(Size::IconButton);
        if !t.text {
            return side;
        }
        let text = env.width(TextRole::Button, &t.label);
        let icon = t.icon.map_or(0, |_| env.style.size(Size::Icon) + gap / 2);
        (text + icon + 2 * gap).max(side)
    }

    /// Rectangles of the items (empty for those in the menu) and of the "more"
    /// button, when there is one.
    fn places(&self, env: &mut Env, r: Rect) -> (Vec<Rect>, Option<Rect>) {
        let (pad, side) = (env.style.size(Size::Gap) / 2, env.style.size(Size::IconButton));
        let h = side.min(r[3] - r[1]);
        let y = r[1] + (r[3] - r[1] - h) / 2;
        let widths: Vec<i32> = self.items.iter().map(|t| ToolBar::width(env, t)).collect();
        let all: i32 = widths.iter().sum::<i32>() + 2 * pad;
        let end = if all > r[2] - r[0] { r[2] - pad - side } else { r[2] - pad };
        let (mut x, mut full) = (r[0] + pad, false);
        let rects = widths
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
        (rects, full.then_some([end, y, end + side, y + h]))
    }

    /// Focusable places in order: the shown buttons and "more".
    fn stops(&self, env: &mut Env, r: Rect) -> Vec<usize> {
        let (rects, more) = self.places(env, r);
        let mut stops: Vec<usize> = (0..self.items.len()).filter(|i| self.items[*i].enabled && !self.items[*i].separator && !is_empty(rects[*i])).collect();
        if more.is_some() {
            stops.push(MORE);
        }
        stops
    }

    fn current(&self, stops: &[usize]) -> Option<usize> {
        self.active.filter(|a| stops.contains(a)).or(stops.first().copied())
    }

    fn close_menu(&mut self, cx: &mut EventCx<'_>) {
        if self.open {
            cx.close_owned();
            self.open = false;
        }
    }

    fn run(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if i == MORE && self.open {
            self.close_menu(cx);
        } else if i == MORE {
            let (rects, more) = self.places(cx.env, cx.rect);
            let entries: Vec<MenuEntry> = self
                .items
                .iter()
                .zip(&rects)
                .filter(|(_, r)| is_empty(**r))
                .map(|(t, _)| {
                    if t.separator {
                        return MenuEntry::separator();
                    }
                    let mut e = MenuEntry::new(t.command, &t.label).enabled(t.enabled);
                    e.icon = t.icon;
                    e.checked = t.checked;
                    e
                })
                .collect();
            if let Some(more) = more {
                cx.open(MenuPopup::new(entries).named(&self.name).active_first(), MenuPopup::layer_below(more));
                self.open = true;
            }
        } else if let Some(t) = self.items.get_mut(i).filter(|t| t.enabled && !t.separator) {
            if let Some(on) = &mut t.checked {
                *on = !*on;
            }
            cx.emit(Action::Command(t.command));
            self.close_menu(cx);
        }
        cx.redraw();
    }
}

impl Widget for ToolBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let gap = cx.size(Size::Gap);
        let w: i32 = self.items.iter().map(|t| ToolBar::width(cx.env, t)).sum::<i32>() + 2 * (gap / 2);
        (w.min(max.0), cx.size(Size::ToolBar).min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let still = cx.state.at_rest();
        cx.common(Common::ToolBar, r, still);
        let (rects, more) = self.places(cx.env, r);
        let stops = self.stops(cx.env, r);
        let focus = self.current(&stops).filter(|_| cx.state.has(State::FOCUSED));
        let part = Common::IconButton(IconButtonKind::Standard);
        let (icon, gap) = (cx.size(Size::Icon), cx.size(Size::Gap));
        for (i, (t, q)) in self.items.iter().zip(rects).enumerate() {
            if is_empty(q) {
                continue;
            }
            if t.separator {
                let x = (q[0] + q[2]) / 2;
                cx.common(Common::Divider, [x, q[1] + 2, x + 1, q[3] - 2], still);
                continue;
            }
            let state = self.track.state(cx.state, still, i).when(!t.enabled, State::DISABLED).when(t.checked == Some(true), State::CHECKED).when(focus == Some(i), State::FOCUSED);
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
        if let Some(q) = more {
            let state = self.track.state(cx.state, still, self.items.len()).when(self.open, State::OPEN.with(State::PUSHED)).when(focus == Some(MORE), State::FOCUSED);
            cx.common(part, q, state);
            let color = cx.label(part, state);
            draw_icon(cx.target, Icon::More, cx.env.content(Part::Common(part), q, state), icon, color, false);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (mut rects, more) = self.places(cx.env, cx.rect);
        for (r, t) in rects.iter_mut().zip(&self.items) {
            if t.separator || !t.enabled {
                *r = [0; 4];
            }
        }
        // the "more" button is the last place of the pointer
        rects.push(more.unwrap_or([0; 4]));
        if let Some(pointer) = self.track.pointer(cx, event, among(&rects)) {
            return match pointer {
                Pointer::Down(i) => {
                    self.active = Some(if i == self.items.len() { MORE } else { i });
                    if i < self.items.len() {
                        self.close_menu(cx); // the tree leaves it to its opener
                    }
                    true
                }
                Pointer::Activate(i) => {
                    let i = if i == self.items.len() { MORE } else { i };
                    self.run(cx, i);
                    true
                }
                Pointer::Used => true,
                Pointer::Pass => false,
            };
        }
        match event {
            Event::Focus(on) => self.focused = on,
            Event::Item(i) => {
                let i = if i == self.items.len() { MORE } else { i };
                self.run(cx, i);
            }
            Event::Layer(action) => {
                self.open = false;
                if let Action::Command(c) = action {
                    if let Some(on) = self.items.iter_mut().find(|t| t.command == c && !t.separator).and_then(|t| t.checked.as_mut()) {
                        *on = !*on;
                    }
                    cx.emit(Action::Command(c));
                }
            }
            Event::Key(key, m) if self.focused && !(m.ctrl || m.alt || m.meta) => {
                let stops = self.stops(cx.env, cx.rect);
                let at = self.current(&stops).and_then(|a| stops.iter().position(|s| *s == a));
                if let Some(to) = key_step(key, Key::Left, Key::Right, stops.len(), at, |_| true) {
                    self.active = Some(stops[to]);
                    cx.redraw();
                    return true;
                }
                match key {
                    Key::Enter | Key::Space => {
                        if let Some(i) = self.current(&stops) {
                            self.run(cx, i);
                        }
                    }
                    Key::Down if self.current(&stops) == Some(MORE) => self.run(cx, MORE),
                    _ => return false,
                }
            }
            _ => return false,
        }
        cx.redraw();
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        let active = self.active.map(|a| if a == MORE { self.items.len() } else { a });
        let first = self.items.iter().position(|t| t.enabled && !t.separator);
        Access { active_item: active.or(first), ..Access::new(Role::ToolBar, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (rects, more) = self.places(env, r);
        let mut out: Vec<AccessItem> = rects
            .into_iter()
            .zip(&self.items)
            .enumerate()
            .filter(|(_, (q, t))| !t.separator && !is_empty(*q))
            .map(|(index, (rect, t))| {
                let mut access = Access::new(Role::Button, &t.label);
                access.checked = t.checked.map(Checked::from);
                access.disabled = !t.enabled;
                AccessItem { index, rect, access }
            })
            .collect();
        if let Some(rect) = more {
            let mut access = Access::new(Role::Button, "More");
            access.expanded = Some(self.open);
            out.push(AccessItem { index: self.items.len(), rect, access });
        }
        out
    }
}
