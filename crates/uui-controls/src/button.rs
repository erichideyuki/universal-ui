// SPDX-License-Identifier: MPL-2.0

//! Buttons: with a label, with an icon only, floating, and the background of a
//! group of them. Keyboard and roles follow the WAI-ARIA "button" pattern.

use alloc::string::String;

use uui_core::{
    Access, AccessAction, Action, Align, Arrange, ButtonKind, Checked, Common, Env, Event, EventCx, Extent, Flex, IconButtonKind, Measure, Paint, Part, Popup,
    Rect, Role, Size, State, TextRole, Widget, mid,
};

use crate::items::press;
use crate::{Icon, draw_icon};

/// Paints an icon of a size in the middle of a part.
fn paint_icon(cx: &mut Paint<'_>, common: Common, state: State, (icon, size): (Icon, Size)) {
    let part = Part::Common(common);
    let r = cx.env.content(part, cx.rect, state.without(State::PUSHED));
    let (dx, dy) = cx.env.label_shift(part, cx.rect, state);
    let (side, color) = (cx.size(size), cx.label(common, state));
    draw_icon(cx.target, icon, [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy], side, color, false);
}

/// Paints icon and label centred as one group on a part; `icon` comes with its
/// side, and `gap` goes between the two.
fn paint_content(cx: &mut Paint<'_>, common: Common, state: State, icon: Option<(Icon, i32)>, gap: Size, text: &str) {
    let part = Part::Common(common);
    let r = cx.env.content(part, cx.rect, state.without(State::PUSHED));
    let side = icon.map_or(0, |(_, side)| side);
    let gap = if icon.is_some() && !text.is_empty() { cx.size(gap) } else { 0 };
    let width = cx.env.width(TextRole::Button, text);
    let x = mid(r[0], r[2], side + gap + width).max(r[0]);
    if let Some((icon, _)) = icon {
        let (dx, dy) = cx.env.label_shift(part, cx.rect, state);
        let color = cx.label(common, state);
        draw_icon(cx.target, icon, [x + dx, r[1] + dy, x + side + dx, r[3] + dy], side, color, false);
    }
    let at = [x + side + gap, r[1], (x + side + gap + width).min(r[2]), r[3]];
    cx.label_text(TextRole::Button, common, state, text, at, Align::Start);
}

/// Width of a padded button content, with an icon of this size; `space` is
/// the padding of each side and the gap.
fn content_width(env: &mut Env, icon: Option<Size>, space: (Size, Size), text: &str) -> i32 {
    let side = icon.map_or(0, |i| env.size(i));
    let gap = if icon.is_some() && !text.is_empty() { env.size(space.1) } else { 0 };
    side + gap + env.width(TextRole::Button, text) + 2 * env.size(space.0)
}

/// What a button opens. The app opens it, and tells the button.
#[derive(Clone, Copy, Debug)]
struct Opens {
    popup: Popup,
    open: bool,
}

impl Opens {
    /// Adds it to what a button tells.
    fn tell(opens: Option<Opens>, access: Access) -> Access {
        Access { popup: opens.map(|o| o.popup), expanded: opens.map(|o| o.open), ..access }
    }

    /// `Some(true)` when assistive technology asks for what a press does now,
    /// `Some(false)` when it is as asked already.
    fn asked(opens: Option<Opens>, event: Event) -> Option<bool> {
        let open = opens?.open;
        match event {
            Event::Access(None, AccessAction::Expand) => Some(!open),
            Event::Access(None, AccessAction::Collapse) => Some(open),
            _ => None,
        }
    }
}

/// A push button with a label and an optional icon.
#[derive(Clone, Debug)]
pub struct Button {
    text: String,
    kind: ButtonKind,
    icon: Option<Icon>,
    default: bool,
    command: Option<u32>,
    opens: Option<Opens>,
}

impl Button {
    /// An outlined button.
    pub fn new(text: &str) -> Button {
        Button { text: text.into(), kind: ButtonKind::default(), icon: None, default: false, command: None, opens: None }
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

    /// It opens a menu, a list or a dialog, which the app does on the press; the
    /// app says when it is open with [`Button::set_open`].
    pub fn opens(mut self, popup: Popup) -> Button {
        self.opens = Some(Opens { popup, open: false });
        self
    }

    /// Tells whether what it opens is open.
    pub fn set_open(&mut self, on: bool) {
        if let Some(o) = &mut self.opens {
            o.open = on;
        }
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
        let width = content_width(cx.env, self.icon.map(|_| Size::ButtonIcon), (Size::ButtonPad, Size::ButtonGap), &self.text).max(cx.size(Size::ButtonMin));
        (width.min(max.0), cx.env.row(Size::Button, TextRole::Button))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let common = Common::Button(self.kind);
        let state = cx.state.when(self.default && !cx.state.has(State::DISABLED), State::DEFAULT);
        cx.common(common, cx.rect, state);
        let side = cx.size(Size::ButtonIcon);
        paint_content(cx, common, state, self.icon.map(|i| (i, side)), Size::ButtonGap, &self.text);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = Opens::asked(self.opens, event).or_else(|| press(cx, event)) else { return false };
        if activate {
            cx.emit(self.command.map_or(Action::Click, Action::Command));
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Opens::tell(self.opens, Access::new(Role::Button, &self.text))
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
    opens: Option<Opens>,
}

impl IconButton {
    /// A standard icon button.
    pub fn new(icon: Icon, name: &str) -> IconButton {
        IconButton { icon, name: name.into(), kind: IconButtonKind::default(), on: None, command: None, opens: None }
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

    /// It opens a menu, a list or a dialog, which the app does on the press; the
    /// app says when it is open with [`IconButton::set_open`].
    pub fn opens(mut self, popup: Popup) -> IconButton {
        self.opens = Some(Opens { popup, open: false });
        self
    }

    /// Tells whether what it opens is open.
    pub fn set_open(&mut self, on: bool) {
        if let Some(o) = &mut self.opens {
            o.open = on;
        }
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
        (cx.size(Size::IconButtonWidth), cx.size(Size::IconButton))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let common = Common::IconButton(self.kind);
        let state = cx.state.when(self.is_on(), State::CHECKED);
        cx.common(common, cx.rect, state);
        paint_icon(cx, common, state, (self.icon, Size::IconButtonIcon));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = Opens::asked(self.opens, event).or_else(|| press(cx, event)) else { return false };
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
        Opens::tell(self.opens, Access { checked: self.on.map(Checked::from), ..Access::new(Role::Button, &self.name) })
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
        let width = if self.extended { content_width(cx.env, Some(Size::Icon), (Size::FabPad, Size::FabGap), &self.name).max(side) } else { side };
        (width.min(max.0), side)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::Fab, cx.rect, cx.state);
        if self.extended {
            let side = cx.size(Size::Icon);
            paint_content(cx, Common::Fab, cx.state, Some((self.icon, side)), Size::FabGap, &self.name);
        } else {
            paint_icon(cx, Common::Fab, cx.state, (self.icon, Size::Icon));
        }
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

    /// Space between the buttons, in logical pixels.
    pub fn gap(mut self, gap: i32) -> ToolGroup {
        self.gap = gap;
        self
    }

    fn row(&self, env: &Env) -> Flex {
        // a `Flex` takes logical pixels, and converts them
        Flex::row().pad(env.style.size(Size::ToolGroupPad)).gap(self.gap)
    }
}

impl Widget for ToolGroup {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.row(cx.env).measure(cx, max)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.row(cx.env).arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::ToolGroup, cx.rect, cx.state.without(State::HOT.with(State::PUSHED)));
    }

    fn access(&self) -> Access {
        Access::new(if self.name.is_empty() { Role::None } else { Role::Group }, &self.name)
    }
}
