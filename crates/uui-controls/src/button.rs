// SPDX-License-Identifier: MPL-2.0

//! Buttons: with a label, with an icon only, floating, and the background of a
//! group of them. Keyboard and roles follow the WAI-ARIA "button" pattern.

use alloc::string::String;

use uui_core::{
    Access, Action, Align, Arrange, ButtonKind, Checked, Common, Env, Event, EventCx, Extent, Flex, IconButtonKind, Measure, Paint, Part,
    Rect, Role, Size, State, TextRole, Widget,
};

use crate::common::middle;
use crate::items::press;
use crate::{Icon, draw_icon};

/// Space between an icon and its label.
const fn icon_gap(gap: i32) -> i32 {
    gap * 3 / 4
}

/// Paints icon and label centred as one group on a part.
fn paint_content(cx: &mut Paint<'_>, common: Common, state: State, icon: Option<Icon>, text: &str) {
    let part = Part::Common(common);
    let r = cx.env.content(part, cx.rect, state.without(State::PUSHED));
    let side = if icon.is_some() { cx.size(Size::Icon) } else { 0 };
    let gap = if icon.is_some() && !text.is_empty() { icon_gap(cx.size(Size::Gap)) } else { 0 };
    let width = cx.env.width(TextRole::Button, text);
    let x = r[0] + ((r[2] - r[0] - side - gap - width) / 2).max(0);
    if let Some(icon) = icon {
        let (dx, dy) = cx.env.label_shift(part, cx.rect, state);
        let color = cx.label(common, state);
        let at = middle(r, x, side, side);
        draw_icon(cx.target, icon, [at[0] + dx, at[1] + dy, at[2] + dx, at[3] + dy], side, color, false);
    }
    if !text.is_empty() {
        let at = [x + side + gap, r[1], (x + side + gap + width).min(r[2]), r[3]];
        cx.label_text(TextRole::Button, common, state, text, at, Align::Start);
    }
}

/// Width of a padded button content.
fn content_width(env: &mut Env, icon: bool, text: &str) -> i32 {
    let side = if icon { env.style.size(Size::Icon) } else { 0 };
    let gap = if icon && !text.is_empty() { icon_gap(env.style.size(Size::Gap)) } else { 0 };
    side + gap + env.width(TextRole::Button, text) + 2 * env.style.size(Size::ButtonPad)
}

/// A push button with a label and an optional icon.
#[derive(Clone, Debug)]
pub struct Button {
    text: String,
    kind: ButtonKind,
    icon: Option<Icon>,
    default: bool,
    command: Option<u32>,
}

impl Button {
    /// An outlined button.
    pub fn new(text: &str) -> Button {
        Button { text: text.into(), kind: ButtonKind::default(), icon: None, default: false, command: None }
    }

    /// The emphasis.
    pub fn kind(mut self, kind: ButtonKind) -> Button {
        self.kind = kind;
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> Button {
        self.icon = Some(icon);
        self
    }

    /// Drawn as the default button of its dialog; the dialog answers Enter.
    pub fn default_button(mut self) -> Button {
        self.default = true;
        self
    }

    /// Emits [`Action::Command`] with this number instead of [`Action::Click`].
    pub fn command(mut self, command: u32) -> Button {
        self.command = Some(command);
        self
    }

    /// The label.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the label.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.into();
    }

    /// Whether it is the default button.
    pub fn is_default(&self) -> bool {
        self.default
    }

    /// Makes it the default button or not.
    pub fn set_default(&mut self, on: bool) {
        self.default = on;
    }
}

impl Widget for Button {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let width = content_width(cx.env, self.icon.is_some(), &self.text).max(cx.size(Size::ButtonMin));
        (width.min(max.0), cx.size(Size::Button))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let common = Common::Button(self.kind);
        let state = cx.state.when(self.default && !cx.state.has(State::DISABLED), State::DEFAULT);
        cx.common(common, cx.rect, state);
        paint_content(cx, common, state, self.icon, &self.text);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = press(cx, event) else { return false };
        if activate {
            cx.emit(self.command.map_or(Action::Click, Action::Command));
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access::new(Role::Button, &self.text)
    }
}

/// A button with an icon only; its name is the tooltip.
#[derive(Clone, Debug)]
pub struct IconButton {
    icon: Icon,
    name: String,
    kind: IconButtonKind,
    on: Option<bool>,
    command: Option<u32>,
}

impl IconButton {
    /// A standard icon button.
    pub fn new(icon: Icon, name: &str) -> IconButton {
        IconButton { icon, name: name.into(), kind: IconButtonKind::default(), on: None, command: None }
    }

    /// The emphasis.
    pub fn kind(mut self, kind: IconButtonKind) -> IconButton {
        self.kind = kind;
        self
    }

    /// A toggle button, which starts `on` or off and emits [`Action::Toggle`].
    pub fn toggle(mut self, on: bool) -> IconButton {
        self.on = Some(on);
        self
    }

    /// Emits [`Action::Command`] with this number instead of [`Action::Click`];
    /// a toggle button still emits [`Action::Toggle`] first.
    pub fn command(mut self, command: u32) -> IconButton {
        self.command = Some(command);
        self
    }

    /// Whether a toggle button is on.
    pub fn is_on(&self) -> bool {
        self.on == Some(true)
    }

    /// Turns a toggle button on or off.
    pub fn set_on(&mut self, on: bool) {
        self.on = Some(on);
    }

    /// The icon.
    pub fn icon(&self) -> Icon {
        self.icon
    }

    /// Replaces the icon.
    pub fn set_icon(&mut self, icon: Icon) {
        self.icon = icon;
    }
}

impl Widget for IconButton {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let side = cx.size(Size::IconButton);
        (side, side)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let common = Common::IconButton(self.kind);
        let state = cx.state.when(self.is_on(), State::CHECKED);
        cx.common(common, cx.rect, state);
        paint_content(cx, common, state, Some(self.icon), "");
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = press(cx, event) else { return false };
        if activate {
            if let Some(on) = &mut self.on {
                *on = !*on;
                cx.emit(Action::Toggle(*on));
            }
            match self.command {
                Some(command) => cx.emit(Action::Command(command)),
                None if self.on.is_none() => cx.emit(Action::Click),
                None => {}
            }
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn tip(&self) -> Option<&str> {
        Some(&self.name)
    }

    fn access(&self) -> Access {
        Access { checked: self.on.map(Checked::from), ..Access::new(Role::Button, &self.name) }
    }
}

/// A floating action button, plain (icon) or extended (icon and label).
#[derive(Clone, Debug)]
pub struct Fab {
    icon: Icon,
    name: String,
    extended: bool,
}

impl Fab {
    /// A plain one; `name` is its tooltip, and its label when extended.
    pub fn new(icon: Icon, name: &str) -> Fab {
        Fab { icon, name: name.into(), extended: false }
    }

    /// Shows the name beside the icon.
    pub fn extended(mut self) -> Fab {
        self.extended = true;
        self
    }

    /// Whether the label shows.
    pub fn is_extended(&self) -> bool {
        self.extended
    }

    /// Shows or hides the label.
    pub fn set_extended(&mut self, on: bool) {
        self.extended = on;
    }
}

impl Widget for Fab {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let side = cx.size(Size::Fab);
        let width = if self.extended { content_width(cx.env, true, &self.name).max(side) } else { side };
        (width.min(max.0), side)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::Fab, cx.rect, cx.state);
        paint_content(cx, Common::Fab, cx.state, Some(self.icon), if self.extended { &self.name } else { "" });
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = press(cx, event) else { return false };
        if activate {
            cx.emit(Action::Click);
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn tip(&self) -> Option<&str> {
        (!self.extended).then_some(&self.name)
    }

    fn access(&self) -> Access {
        Access::new(Role::Button, &self.name)
    }
}

/// Space around the buttons of a group.
const GROUP_PAD: i32 = 2;

/// A row of buttons over a common background.
#[derive(Clone, Debug, Default)]
pub struct ToolGroup {
    name: String,
    gap: i32,
}

impl ToolGroup {
    /// An empty group; add the buttons as children.
    pub fn new(name: &str) -> ToolGroup {
        ToolGroup { name: name.into(), gap: 0 }
    }

    /// Space between the buttons.
    pub fn gap(mut self, gap: i32) -> ToolGroup {
        self.gap = gap;
        self
    }

    fn row(&self) -> Flex {
        Flex::row().pad(GROUP_PAD).gap(self.gap)
    }
}

impl Widget for ToolGroup {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.row().measure(cx, max)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.row().arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::ToolGroup, cx.rect, cx.state.without(State::HOT.with(State::PUSHED)));
    }

    fn access(&self) -> Access {
        Access::new(Role::Group, &self.name)
    }
}
