// SPDX-License-Identifier: MPL-2.0

//! Buttons: with a label, with an icon only, floating, and the background of a
//! group of them. Keyboard and roles follow the WAI-ARIA "button" pattern.

use alloc::string::String;

use uui_core::{
    Access, AccessAction, Action, Align, Arrange, ButtonForm, ButtonKind, ButtonSize, Checked, FabKind, FabSize, Common, Env, Event, EventCx, Extent, Flex, IconButtonKind, IconButtonWidth, Measure, Paint, Part, Popup,
    Rect, Role, Size, State, TextRole, Widget, mid,
};

use crate::items::press;
use crate::{Icon, draw_icon};

/// Paints an icon of a size in the middle of a part.
fn paint_icon(cx: &mut Paint<'_>, common: Common, state: State, (icon, side, filled): (Icon, i32, bool)) {
    let part = Part::Common(common);
    let r = cx.env.content(part, cx.rect, state.without(State::PUSHED));
    let (dx, dy) = cx.env.label_shift(part, cx.rect, state);
    let color = cx.label(common, state);
    draw_icon(cx.target, icon, [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy], side, color, filled);
}

/// Paints icon and label centred as one group on a part; `icon` comes with its
/// side, and `gap` goes between the two.
fn paint_content(cx: &mut Paint<'_>, common: Common, state: State, icon: Option<(Icon, i32, bool)>, (gap, role): (i32, TextRole), text: &str) {
    let part = Part::Common(common);
    let r = cx.env.content(part, cx.rect, state.without(State::PUSHED));
    let side = icon.map_or(0, |i| i.1);
    let gap = if icon.is_some() && !text.is_empty() { gap } else { 0 };
    let width = cx.env.width(role, text);
    let x = mid(r[0], r[2], side + gap + width).max(r[0]);
    if let Some((icon, _, filled)) = icon {
        let (dx, dy) = cx.env.label_shift(part, cx.rect, state);
        let color = cx.label(common, state);
        draw_icon(cx.target, icon, [x + dx, r[1] + dy, x + side + dx, r[3] + dy], side, color, filled);
    }
    let at = [x + side + gap, r[1], (x + side + gap + width).min(r[2]), r[3]];
    cx.label_text(role, common, state, text, at, Align::Start);
}

/// Width of a padded button content, with an icon of this size; `space` is
/// the padding of each side and the gap.
fn content_width(env: &mut Env, icon: Option<i32>, (pad, gap, role): (i32, i32, TextRole), text: &str) -> i32 {
    let gap = if icon.is_some() && !text.is_empty() { gap } else { 0 };
    icon.unwrap_or(0) + gap + env.width(role, text) + 2 * pad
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
    form: ButtonForm,
    on: bool,
    default: bool,
    command: Option<u32>,
    opens: Option<Opens>,
}

impl Button {
    /// An outlined button.
    pub fn new(text: &str) -> Button {
        Button { text: text.into(), kind: ButtonKind::default(), icon: None, form: ButtonForm::default(), on: false, default: false, command: None, opens: None }
    }

    /// The emphasis.
    pub fn kind(mut self, kind: ButtonKind) -> Button {
        self.kind = kind;
        self
    }

    /// The size, in place of the one the theme takes as its own.
    pub fn size(mut self, size: ButtonSize) -> Button {
        self.form.size = Some(size);
        self
    }

    /// Square with rounded corners, where the theme has round buttons.
    pub fn square(mut self) -> Button {
        self.form.square = true;
        self
    }

    /// A toggle button, which starts `on` or off and emits [`Action::Toggle`]; with [`Button::command`], that one after it.
    pub fn toggle(mut self, on: bool) -> Button {
        self.form.toggle = true;
        self.on = on;
        self
    }

    /// Whether a toggle button is on.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Turns a toggle button on or off; any other stays as it is.
    pub fn set_on(&mut self, on: bool) {
        self.on = on && self.form.toggle;
    }

    /// The part the theme draws: with the form only when there is one.
    fn part(&self) -> Common {
        if self.form == ButtonForm::default() { Common::Button(self.kind) } else { Common::FormedButton(self.kind, self.form) }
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
        let mut m = cx.env.button(self.form.size);
        m.text = cx.env.style.button_text(self.kind, m.text);
        let width = content_width(cx.env, self.icon.map(|_| m.icon), (m.pad, m.gap, m.text), &self.text).max(cx.size(Size::ButtonMin));
        (width.min(max.0), m.height.max(cx.env.line(m.text)))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let common = self.part();
        let state = cx.state.when(self.default && !cx.state.has(State::DISABLED), State::DEFAULT).when(self.on, State::CHECKED);
        cx.common(common, cx.rect, state);
        let mut m = cx.env.button(self.form.size);
        m.text = cx.env.style.button_text(self.kind, m.text);
        paint_content(cx, common, state, self.icon.map(|i| (i, m.icon, self.on)), (m.gap, m.text), &self.text);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = Opens::asked(self.opens, event).or_else(|| press(event)) else { return false };
        if activate {
            if self.form.toggle {
                self.on = !self.on;
                cx.emit(Action::Toggle(self.on));
            }
            match self.command {
                Some(command) => cx.emit(Action::Command(command)),
                None if !self.form.toggle => cx.emit(Action::Click),
                None => {}
            }
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Opens::tell(self.opens, Access { checked: self.form.toggle.then(|| Checked::from(self.on)), ..Access::new(Role::Button, &self.text) })
    }
}

/// A button with an icon only; its name is the tooltip.
#[derive(Clone, Debug)]
pub struct IconButton {
    icon: Icon,
    name: String,
    kind: IconButtonKind,
    form: ButtonForm,
    width: IconButtonWidth,
    on: Option<bool>,
    command: Option<u32>,
    opens: Option<Opens>,
}

impl IconButton {
    /// A standard icon button.
    pub fn new(icon: Icon, name: &str) -> IconButton {
        IconButton { icon, name: name.into(), kind: IconButtonKind::default(), form: ButtonForm::default(), width: IconButtonWidth::default(), on: None, command: None, opens: None }
    }

    /// The emphasis.
    pub fn kind(mut self, kind: IconButtonKind) -> IconButton {
        self.kind = kind;
        self
    }

    /// The size, in place of the one the theme takes as its own.
    pub fn size(mut self, size: ButtonSize) -> IconButton {
        self.form.size = Some(size);
        self
    }

    /// Square with rounded corners, where the theme has round buttons.
    pub fn square(mut self) -> IconButton {
        self.form.square = true;
        self
    }

    /// Narrower or wider than the usual one.
    pub fn width(mut self, width: IconButtonWidth) -> IconButton {
        self.width = width;
        self
    }

    /// The part the theme draws: with the form only when there is one.
    fn part(&self) -> Common {
        if self.form == ButtonForm::default() { Common::IconButton(self.kind) } else { Common::FormedIconButton(self.kind, self.form) }
    }

    /// A toggle button, which starts `on` or off and emits [`Action::Toggle`].
    pub fn toggle(mut self, on: bool) -> IconButton {
        self.form.toggle = true;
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
        self.form.toggle = true;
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
        let m = cx.env.icon_button(self.form.size, self.width);
        (m.width, m.height)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let common = self.part();
        let state = cx.state.when(self.is_on(), State::CHECKED);
        cx.common(common, cx.rect, state);
        let m = cx.env.icon_button(self.form.size, self.width);
        paint_icon(cx, common, state, (self.icon, m.icon, self.is_on()));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = Opens::asked(self.opens, event).or_else(|| press(event)) else { return false };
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
    kind: FabKind,
    size: FabSize,
}

impl Fab {
    /// A plain one; `name` is its tooltip, and its label when extended.
    pub fn new(icon: Icon, name: &str) -> Fab {
        Fab { icon, name: name.into(), extended: false, kind: FabKind::default(), size: FabSize::default() }
    }

    /// The colours.
    pub fn kind(mut self, kind: FabKind) -> Fab {
        self.kind = kind;
        self
    }

    /// The size.
    pub fn size(mut self, size: FabSize) -> Fab {
        self.size = size;
        self
    }

    /// The part the theme draws: with colours and size only when they are not the usual ones.
    fn part(&self) -> Common {
        if (self.kind, self.size) == Default::default() { Common::Fab } else { Common::FormedFab(self.kind, self.size) }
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
        let m = cx.env.fab(self.size);
        let width = if self.extended { content_width(cx.env, Some(m.icon), (m.pad, m.gap, m.text), &self.name).max(m.side) } else { m.side };
        (width.min(max.0), m.side)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (common, m) = (self.part(), cx.env.fab(self.size));
        cx.common(common, cx.rect, cx.state);
        if self.extended {
            paint_content(cx, common, cx.state, Some((self.icon, m.icon, false)), (m.gap, m.text), &self.name);
        } else {
            paint_icon(cx, common, cx.state, (self.icon, m.icon, false));
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = press(event) else { return false };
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
