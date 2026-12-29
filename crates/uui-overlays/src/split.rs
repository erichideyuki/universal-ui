// SPDX-License-Identifier: MPL-2.0

//! A button with a second one beside it, which opens a menu of more actions like the first.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, among};
use uui_controls::{Icon, draw_icon};
use uui_core::*;

use crate::{MenuEntry, MenuPopup};

/// Emits [`Action::Click`] for the first button, and `Command(n)` for the chosen entry of the menu.
///
/// Tab goes to it, Left and Right from one button to the other, and Down opens the menu from both.
#[derive(Clone, Debug)]
pub struct SplitButton {
    label: String,
    more: String,
    icon: Option<Icon>,
    kind: ButtonKind,
    form: ButtonForm,
    entries: Vec<MenuEntry>,
    open: bool,
    /// The second one has the focus.
    second: bool,
    track: Track,
}

impl SplitButton {
    /// A filled one. `more` is the name of the second button for assistive technology, such as "More ways to send".
    pub fn new(label: &str, more: &str, entries: Vec<MenuEntry>) -> SplitButton {
        SplitButton { label: label.into(), more: more.into(), icon: None, kind: ButtonKind::Filled, form: ButtonForm::default(), entries, open: false, second: false, track: Track::default() }
    }

    /// The emphasis.
    pub fn kind(mut self, kind: ButtonKind) -> SplitButton {
        self.kind = kind;
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> SplitButton {
        self.icon = Some(icon);
        self
    }

    /// The size, in place of the one the theme takes as its own.
    pub fn size(mut self, size: ButtonSize) -> SplitButton {
        self.form.size = Some(size);
        self
    }

    /// The entries, to change checks and enabled states.
    pub fn entries_mut(&mut self) -> &mut Vec<MenuEntry> {
        &mut self.entries
    }

    /// The menu is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn part(&self, second: bool) -> Common {
        Common::JoinedButton { kind: self.kind, form: self.form, place: if second { Place::Last } else { Place::First }, joint: Joint::Split }
    }

    /// What the first one holds: its width.
    fn contents(&self, env: &mut Env) -> i32 {
        let m = env.button(self.form.size);
        let icon = match self.icon {
            Some(_) if self.label.is_empty() => m.icon,
            Some(_) => m.icon + m.gap,
            None => 0,
        };
        icon + env.width(m.text, &self.label)
    }

    fn rects(&self, env: &Env, r: Rect) -> [Rect; 2] {
        let s = env.split(self.form.size);
        let at = (r[2] - 2 * s.pad - s.mark).max(r[0]);
        [[r[0], r[1], (at - s.gap).max(r[0]), r[3]], [at, r[1], r[2], r[3]]]
    }

    fn show(&mut self, cx: &mut EventCx<'_>, mark: Option<bool>) {
        let popup = MenuPopup::new(self.entries.clone()).named(&self.more).marked(mark);
        cx.open(popup, MenuPopup::layer_below(cx.rect));
        (self.open, self.second) = (true, true);
        cx.redraw();
    }

    fn hide(&mut self, cx: &mut EventCx<'_>) {
        cx.close_owned();
        self.open = false;
        cx.redraw();
    }

    /// What a press does.
    fn act(&mut self, cx: &mut EventCx<'_>, second: bool, mark: Option<bool>) {
        self.second = second;
        match (second, self.open) {
            (true, true) => self.hide(cx),
            (true, false) => self.show(cx, mark),
            (false, _) => cx.emit(Action::Click),
        }
        cx.redraw();
    }
}

impl Widget for SplitButton {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (m, s) = (cx.env.button(self.form.size), cx.env.split(self.form.size));
        let first = self.contents(cx.env) + s.lead[0] + s.lead[1];
        ((first + s.gap + 2 * s.pad + s.mark).min(max.0), m.height.max(cx.env.line(m.text)))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (m, s) = (cx.env.button(self.form.size), cx.env.split(self.form.size));
        let (rects, base) = (self.rects(cx.env, cx.rect), cx.state.at_rest());
        let line = cx.env.style.split_line(self.kind, base).filter(|_| !cx.env.style.draws(self.part(false)));
        let mut focused = None;
        for (i, r) in rects.into_iter().enumerate() {
            let second = i == 1;
            let st = base.when(cx.state.has(State::FOCUSED) && self.second == second, State::FOCUSED).when(second && self.open, State::OPEN);
            let st = self.track.state(cx.state, st, i);
            let (mut part, mut st) = (self.part(second), st);
            // around the part, whole, when all of them are there
            let ring = line.is_some() && cx.env.style.reach(Part::Common(Common::Button(self.kind))) > 0;
            if ring && st.has(State::FOCUSED) {
                (focused, st) = (Some(r), st.without(State::FOCUSED));
            }
            if let Some(line) = line {
                // both look pressed while the menu is there
                st = if self.open { st.without(State::HOT.with(State::OPEN)).with(State::PUSHED) } else { st };
                part = Common::Button(self.kind);
                // the whole button for each part, and only that part of it is seen
                let (clip, far) = (cx.target.clip(), cx.env.spill());
                let mut seen = shape::inset(cx.rect, -far);
                if second { seen[0] = r[0] } else { seen[2] = r[2] }
                cx.target.set_clip(shape::intersect(clip, seen));
                cx.part_in(Part::Common(part), r, cx.rect, st);
                cx.target.set_clip(clip);
                if second {
                    let d = cx.px(line.inset);
                    cx.target.veil([r[0], r[1] + d, r[0] + cx.env.stroke(1), r[3] - d], line.color, line.alpha);
                }
            } else {
                cx.common(part, r, st);
            }
            let (dx, dy) = cx.env.label_shift(Part::Common(part), r, st);
            let color = cx.label(part, st);
            if second {
                // in a shape that is not even, the middle is not where it seems to be
                let off = cx.value(0, Animation::Shape, Part::Common(part), if self.open { 0 } else { -s.off }, r);
                let color = line.and_then(|l| l.mark).filter(|_| !st.has(State::DISABLED)).unwrap_or(color);
                draw_icon(cx.target, Icon::Chevron, [r[0] + dx + off, r[1] + dy, r[2] + dx + off, r[3] + dy], s.mark, color, false);
                continue;
            }
            let inner = [r[0] + s.lead[0], r[1], r[2] - s.lead[1], r[3]];
            let mut x = mid(inner[0], inner[2], self.contents(cx.env)).max(inner[0]);
            if let Some(icon) = self.icon {
                draw_icon(cx.target, icon, [x + dx, r[1] + dy, x + m.icon + dx, r[3] + dy], m.icon, color, false);
                x += m.icon + m.gap;
            }
            cx.label_text(m.text, part, st, &self.label, [x, r[1], inner[2].max(x), r[3]], Align::Start);
        }
        if let Some(r) = focused {
            // that of the button with nothing at rest
            cx.part_at_rest(Part::Common(Common::Button(ButtonKind::Text)), r, base.with(State::FOCUSED));
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rects = self.rects(cx.env, cx.rect);
        // as every button with a menu, on the way down
        if let Event::Down { x, y, button: Button::Main, .. } = event
            && shape::contains(rects[1], x, y)
        {
            self.track.pointer(cx, event, among(&rects));
            self.act(cx, true, None);
            return true;
        }
        if let Some(pointer) = self.track.pointer(cx, event, among(&rects)) {
            if let Pointer::Activate(0) = pointer {
                self.act(cx, false, None);
            }
            return true;
        }
        match event {
            Event::Key(Key::Space | Key::Enter, m) if !(m.ctrl || m.alt || m.meta) => self.act(cx, self.second, Some(true)),
            Event::Key(key @ (Key::Left | Key::Right | Key::Home | Key::End), m) if !(m.ctrl || m.alt || m.meta) => {
                self.second = matches!(key, Key::Right | Key::End);
                cx.redraw();
            }
            Event::Key(Key::Down, _) if !self.open => self.show(cx, Some(true)),
            Event::Key(Key::Up, _) if !self.open => self.show(cx, Some(false)),
            Event::Item(i) => self.act(cx, i == 1, Some(true)),
            Event::Access(Some(i), AccessAction::Focus) => {
                self.second = i == 1;
                cx.redraw();
            }
            Event::Access(Some(1), what @ (AccessAction::Expand | AccessAction::Collapse)) => {
                if (what == AccessAction::Expand) != self.open {
                    self.act(cx, true, Some(true));
                }
            }
            Event::Layer(action) => {
                self.open = false;
                if let Action::Command(n) = action {
                    self.open = MenuEntry::stayed(&mut self.entries, n);
                    cx.emit(Action::Command(n));
                }
                cx.redraw();
            }
            _ => return false,
        }
        true
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Group, &self.label);
        a.active_item = Some(usize::from(self.second));
        a.vertical = Some(false);
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let rects = self.rects(env, r);
        let mut more = Access::new(Role::Button, &self.more);
        (more.popup, more.expanded) = (Some(Popup::Menu), Some(self.open));
        [Access::new(Role::Button, &self.label), more].into_iter().enumerate().map(|(index, access)| AccessItem { index, rect: rects[index], depth: 0, access }).collect()
    }
}
