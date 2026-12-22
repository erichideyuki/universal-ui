// SPDX-License-Identifier: MPL-2.0

//! Modal dialogs (WAI-ARIA "Dialog (Modal)" pattern). The order and shape of
//! the buttons follow the host conventions of `docs/temas.md` §4, given as
//! data; the theme only draws.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::press;
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{Corners, contains, intersect, is_empty};
use uui_core::*;

/// The host convention of a dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogShape {
    /// Message box with a window frame, buttons centred, affirmative first.
    WindowsClassic,
    /// A line above the buttons, which have the same width, affirmative first.
    #[default]
    Windows,
    /// Alert with the app icon and text at the left, buttons sharing the
    /// width, cancel first.
    Macos,
    /// Centred alert, buttons sharing the width, cancel first.
    Gnome,
    /// Framed box, buttons at the right, affirmative first.
    Kde,
}

impl DialogShape {
    /// The window frame (title bar) is drawn.
    pub const fn framed(self) -> bool {
        matches!(self, DialogShape::WindowsClassic | DialogShape::Kde)
    }

    const fn cancel_first(self) -> bool {
        matches!(self, DialogShape::Macos | DialogShape::Gnome)
    }
}

/// What a button of a dialog means; the order comes from it and the shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonRole {
    /// The action of the dialog; the default button.
    Affirmative,
    /// The action of the dialog when it loses data; drawn as an error action
    /// and never the default.
    Destructive,
    /// Escape and the close button answer this one.
    Cancel,
    /// Any other choice.
    Other,
}

/// A button of a dialog. It is also the widget that paints and activates it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogButton {
    /// Text.
    pub label: String,
    /// The number told in `Action::Command`.
    pub command: u32,
    /// Meaning.
    pub role: ButtonRole,
}

impl DialogButton {
    /// A button.
    pub fn new(command: u32, label: &str, role: ButtonRole) -> DialogButton {
        DialogButton { label: label.into(), command, role }
    }

    fn is_default(&self) -> bool {
        self.role == ButtonRole::Affirmative
    }

    fn part(&self) -> Common {
        Common::Button(if self.is_default() { ButtonKind::Filled } else { ButtonKind::Outlined })
    }

    fn natural(&self, cx: &mut Measure<'_>) -> i32 {
        (cx.env.width(TextRole::Button, &self.label) + 2 * cx.size(Size::ButtonPad)).max(cx.size(Size::ButtonMin))
    }

    fn activate(&self, cx: &mut EventCx<'_>) {
        cx.emit(Action::Command(self.command));
        cx.close();
    }
}

impl Widget for DialogButton {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        (self.natural(cx), cx.size(Size::Button))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let st = cx.state.when(self.is_default(), State::DEFAULT).when(self.role == ButtonRole::Destructive, State::ERROR);
        let r = cx.rect;
        cx.common(self.part(), r, st);
        // the error colour says it loses data even where the theme ignores the state
        if self.role == ButtonRole::Destructive && !st.has(State::DISABLED) {
            let color = cx.color(ColorRole::Error);
            cx.text(TextRole::Button, &self.label, r, Align::Centre, color);
        } else {
            cx.label_text(TextRole::Button, self.part(), st, &self.label, r, Align::Centre);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = press(cx, event) else { return false };
        if activate {
            self.activate(cx);
        }
        true
    }

    fn access(&self) -> Access {
        Access::new(Role::Button, &self.label)
    }
}

/// The nodes a shown dialog was made of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogNodes {
    /// The layer root; closing it closes the dialog.
    pub dialog: NodeId,
    /// A column between the text and the buttons, for the app's controls.
    pub body: NodeId,
    /// The buttons in the order shown.
    pub buttons: Vec<NodeId>,
}

/// A modal dialog: title, text, optional app controls and buttons.
///
/// Show it with [`Dialog::show`]. A button emits `Command(n)` from its own
/// node and closes the dialog. Escape, the close button and Enter outside a
/// button emit, from the dialog node, the `Command` of the cancel or default
/// button, or `Dismiss` for Escape without a cancel button.
#[derive(Clone, Debug)]
pub struct Dialog {
    title: String,
    text: String,
    icon: Option<Icon>,
    shape: DialogShape,
    buttons: Vec<DialogButton>,
    /// The title button held down.
    pressed: Option<CaptionButton>,
}

/// Width a dialog aims at, when the window allows it (our choice).
const WIDTH: i32 = 340;

/// Places inside a dialog, from its rectangle.
struct Places {
    /// Area below the title bar, or everything.
    inner: Rect,
    /// Height of the button row area.
    foot: i32,
    pad: i32,
}

/// Paints with a clip that follows the corners of `r`. A pixel the curve
/// touches is painted, for a border drawn later to go over it.
fn in_corners(t: &mut dyn Target, r: Rect, corners: Corners, paint: &mut dyn FnMut(&mut dyn Target)) {
    let most = ((r[2] - r[0]).min(r[3] - r[1]) / 2).max(0);
    let [tl, tr, br, bl] = [corners.tl, corners.tr, corners.br, corners.bl].map(|c| c.clamp(0, most));
    // pixels left out of a row `from` rows away from the edge
    let cut = |radius: i32, from: i32| {
        let up = radius - from - 1;
        if up < 0 { 0 } else { (0..radius).take_while(|x| (radius - x - 1).pow(2) + up.pow(2) >= radius.pow(2)).count() as i32 }
    };
    let (top, bottom) = (r[1] + tl.max(tr), r[3] - bl.max(br));
    let old = t.clip();
    let mut pass = |area: Rect| {
        let clip = intersect(old, area);
        if !is_empty(clip) {
            t.set_clip(clip);
            paint(t);
        }
    };
    for y in r[1]..top {
        pass([r[0] + cut(tl, y - r[1]), y, r[2] - cut(tr, y - r[1]), y + 1]);
    }
    pass([r[0], top, r[2], bottom]);
    for y in bottom..r[3] {
        pass([r[0] + cut(bl, r[3] - 1 - y), y, r[2] - cut(br, r[3] - 1 - y), y + 1]);
    }
    t.set_clip(old);
}

impl Dialog {
    /// A dialog with a title and a text.
    pub fn new(title: &str, text: &str) -> Dialog {
        Dialog { title: title.into(), text: text.into(), icon: None, shape: DialogShape::default(), buttons: Vec::new(), pressed: None }
    }

    /// The host convention.
    pub fn shape(mut self, shape: DialogShape) -> Dialog {
        self.shape = shape;
        self
    }

    /// Icon beside the text (the macOS shape shows the app icon without it).
    pub fn icon(mut self, icon: Icon) -> Dialog {
        self.icon = Some(icon);
        self
    }

    /// Adds a button; the shape decides where it goes.
    pub fn button(mut self, command: u32, label: &str, role: ButtonRole) -> Dialog {
        self.buttons.push(DialogButton::new(command, label, role));
        self
    }

    /// The buttons in the order the shape shows them.
    pub fn ordered(&self) -> Vec<DialogButton> {
        let mut out = self.buttons.clone();
        let rank = |r: ButtonRole| match (r, self.shape.cancel_first()) {
            (ButtonRole::Affirmative | ButtonRole::Destructive, false) => 0,
            (ButtonRole::Other, false) => 1,
            (ButtonRole::Cancel, false) => 2,
            (ButtonRole::Other, true) => 0,
            (ButtonRole::Cancel, true) => 1,
            (ButtonRole::Affirmative | ButtonRole::Destructive, true) => 2,
        };
        out.sort_by_key(|b| rank(b.role));
        out
    }

    /// The layer of a dialog: modal, not closed by a press outside.
    pub fn layer() -> Layer {
        Layer { anchor: Anchor::Centre, modal: true, light: false, takes_focus: true }
    }

    /// Opens the dialog over the window. The focus goes to the default
    /// button, or to the cancel button when the action is destructive.
    pub fn show(self, ui: &mut Ui) -> DialogNodes {
        let buttons = self.ordered();
        let dialog = ui.open_layer(alloc::boxed::Box::new(self), Dialog::layer(), None);
        let body = ui.add(dialog, Flex::column().gap(ui.env.style.size(Size::Gap)));
        let ids: Vec<NodeId> = buttons.iter().map(|b| ui.add(dialog, b.clone())).collect();
        ui.layout();
        let first = buttons.iter().position(DialogButton::is_default).or_else(|| buttons.iter().position(|b| b.role == ButtonRole::Cancel));
        if let Some(i) = first {
            ui.focus_on(Some(ids[i]));
        }
        DialogNodes { dialog, body, buttons: ids }
    }

    fn shown_icon(&self) -> Option<Icon> {
        self.icon.or((self.shape == DialogShape::Macos).then_some(Icon::App))
    }

    fn places(&self, env: &Env, r: Rect) -> Places {
        let pad = env.style.size(Size::CardPad) + env.style.size(Size::Gap) / 2;
        let mut inner = r;
        if self.shape.framed() {
            inner = shape::inset(r, Dialog::border(env));
            inner[1] += env.frame.caption().height;
        }
        Places { inner, foot: env.style.size(Size::Button) + 2 * pad, pad }
    }

    /// Border of a framed dialog: a dialog is not resizable.
    fn border(env: &Env) -> i32 {
        env.frame.metric(Metric::FixedBorder).unwrap_or(env.frame.caption().border)
    }

    /// The buttons the frame theme gives a window that only closes: its close
    /// button, its system box, or both. Each of them closes the dialog.
    fn title_buttons(env: &Env, r: Rect) -> Vec<(CaptionButton, Rect)> {
        let c = env.frame.caption();
        let inner = shape::inset(r, Dialog::border(env));
        let top = inner[1] + if !matches!(c.align, CaptionAlign::Stretch { .. }) { (c.height - c.button_height).max(0) / 2 } else { 0 };
        let at = |x: i32, w: i32| [x, top, x + w, top + c.button_height];
        let mut out = Vec::new();
        if c.system_box {
            out.push((CaptionButton::SystemMenu, at(inner[0], c.width)));
        }
        if c.order.contains(&CaptionButton::Close) {
            let x = match c.side {
                Side::Left => inner[0] + c.margin,
                Side::Right => inner[2] - c.margin - c.close_width,
            };
            out.push((CaptionButton::Close, at(x, c.close_width)));
        }
        out
    }

    fn title_button_at(cx: &EventCx<'_>, x: i32, y: i32) -> Option<CaptionButton> {
        Dialog::title_buttons(cx.env, cx.rect).into_iter().find(|(_, q)| contains(*q, x, y)).map(|(b, _)| b)
    }

    /// The window frame, the title and the client area.
    fn paint_frame(&self, cx: &mut Paint<'_>, client: Rect) {
        let r = cx.rect;
        let active = cx.state.only(State::ACTIVE);
        let c = cx.env.frame.caption();
        let border = Dialog::border(cx.env);
        // the parts of a window leave the cut at its corners to who shows it;
        // the face goes first: a curved border covers its corners
        let env = &*cx.env;
        in_corners(cx.target, client, Corners::bottom(c.bottom_radius - border), &mut |t| env.part(t, Part::DialogFace, client, active));
        let back = Part::Common(Common::WindowBack { caption: c.height, border });
        in_corners(cx.target, r, Corners::bottom(c.bottom_radius), &mut |t| env.frame_part(t, back, r, active));
        let (mut from, mut to) = (client[0] + 6, client[2] - 6);
        for (button, q) in Dialog::title_buttons(cx.env, r) {
            if button == CaptionButton::Close {
                cx.env.frame_part(cx.target, Part::Common(Common::CaptionGroup), q, active);
            }
            let state = active.when(self.pressed == Some(button), State::PUSHED);
            cx.env.frame_part(cx.target, Part::Common(Common::CaptionButton(button, Place::Only)), q, state);
            if button == CaptionButton::SystemMenu || c.side == Side::Left {
                from = from.max(q[2] + 6);
            } else {
                to = to.min(q[0] - 6);
            }
        }
        let look = cx.env.frame.label(Part::Caption, active, cx.env.frame.default_colors());
        let align = if c.centre_title { Align::Centre } else { Align::Start };
        let band = [from, r[1] + border, to, client[1]];
        cx.env.draw_frame_text(cx.target, TextRole::Caption, &self.title, band, align, rgb(look.color));
    }

    fn icon_column(&self, cx: &mut Measure<'_>) -> i32 {
        if self.shown_icon().is_some() { 2 * cx.size(Size::Icon) + cx.size(Size::Gap) * 2 } else { 0 }
    }

    /// Height of the title line inside the client area, when there is one.
    fn heading(&self, env: &Env) -> i32 {
        if self.shape.framed() || self.title.is_empty() { 0 } else { env.line(TextRole::Title) + env.style.size(Size::Gap) }
    }

    fn cancel(&mut self, cx: &mut EventCx<'_>) {
        let command = self.buttons.iter().find(|b| b.role == ButtonRole::Cancel).map(|b| b.command);
        cx.emit(command.map_or(Action::Dismiss, Action::Command));
        cx.close();
    }
}

impl Widget for Dialog {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let places = self.places(cx.env, [0, 0, 1000, 1000]);
        let pad = places.pad;
        let gap = cx.size(Size::Gap);
        let natural: i32 = self.buttons.iter().map(|b| b.natural(cx)).max().unwrap_or(0);
        let n = self.buttons.len() as i32;
        let row = natural * n + gap * (n - 1).max(0) + 2 * pad;
        let width = WIDTH.max(row).min(max.0 - 16).max(0);
        let icon = self.icon_column(cx);
        let lines = cx.env.wrap(TextRole::Body, &self.text, (width - 2 * pad - icon).max(1)).len() as i32;
        let mut text = self.heading(cx.env) + lines * cx.env.line(TextRole::Body);
        text = text.max(if icon > 0 { 2 * cx.size(Size::Icon) } else { 0 });
        let body = cx.children().first().map_or(0, |b| cx.child(*b, (width - 2 * pad, UNBOUNDED)).1);
        let body = if body > 0 { body + gap } else { 0 };
        // the line is where the content ends and needs its own margin
        if self.shape == DialogShape::Windows {
            text += pad;
        }
        let frame = if self.shape.framed() {
            let edges = 2 * Dialog::border(cx.env);
            (edges, cx.env.frame.caption().height + edges)
        } else {
            (0, 0)
        };
        (width + frame.0, (pad + text + body + places.foot + frame.1).min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let kids = cx.children();
        let Some((body, buttons)) = kids.split_first() else { return };
        let p = self.places(cx.env, r);
        let (pad, gap) = (p.pad, cx.size(Size::Gap));
        let left = p.inner[0] + pad;
        let right = p.inner[2] - pad;
        let height = cx.size(Size::Button);
        let foot = p.inner[3] - p.foot;
        let body_h = cx.child(*body, (right - left, UNBOUNDED)).1;
        cx.place(*body, [left, foot - body_h, right, foot]);
        let n = buttons.len() as i32;
        if n == 0 {
            return;
        }
        let widths: Vec<i32> = buttons.iter().map(|b| cx.child(*b, (UNBOUNDED, height)).0).collect();
        let widest = widths.iter().copied().max().unwrap_or(0);
        let y = foot + pad;
        let place = |cx: &mut Arrange<'_>, i: usize, x: i32, w: i32| cx.place(buttons[i], [x, y, x + w, y + height]);
        match self.shape {
            DialogShape::WindowsClassic | DialogShape::Kde => {
                let total: i32 = widths.iter().sum::<i32>() + gap * (n - 1);
                let mut x = if self.shape == DialogShape::Kde { right - total } else { (p.inner[0] + p.inner[2] - total) / 2 };
                for (i, w) in widths.iter().enumerate() {
                    place(cx, i, x, *w);
                    x += w + gap;
                }
            }
            DialogShape::Windows => {
                // same width each, filling the row but never narrower than the widest label
                let w = ((right - left - gap * (n - 1)) / n.max(2)).max(widest);
                let start = right - w * n - gap * (n - 1);
                for i in 0..buttons.len() {
                    place(cx, i, start + i as i32 * (w + gap), w);
                }
            }
            DialogShape::Macos | DialogShape::Gnome => {
                let room = right - left - gap * (n - 1);
                for i in 0..buttons.len() {
                    let a = left + room * i as i32 / n + gap * i as i32;
                    let b = left + room * (i as i32 + 1) / n + gap * i as i32;
                    place(cx, i, a, b - a);
                }
            }
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let p = self.places(cx.env, r);
        let active = cx.state.only(State::ACTIVE);
        if self.shape.framed() {
            self.paint_frame(cx, p.inner);
        } else {
            cx.common(Common::Dialog, r, active);
        }
        let surface = if self.shape.framed() { Part::DialogFace } else { Part::Common(Common::Dialog) };
        let color = cx.env.label(surface, active);
        if self.shape == DialogShape::Windows {
            let top = p.inner[3] - p.foot;
            cx.common(Common::Divider, [p.inner[0] + p.pad, top, p.inner[2] - p.pad, top + 1], active);
        }
        let mut left = p.inner[0] + p.pad;
        let right = p.inner[2] - p.pad;
        let mut top = p.inner[1] + p.pad;
        if let Some(icon) = self.shown_icon() {
            let side = 2 * cx.size(Size::Icon);
            let accent = cx.color(ColorRole::Accent);
            draw_icon(cx.target, icon, [left, top, left + side, top + side], side, accent, false);
            left += side + 2 * cx.size(Size::Gap);
        }
        let align = if self.shape == DialogShape::Gnome { Align::Centre } else { Align::Start };
        if self.heading(cx.env) > 0 {
            let h = cx.env.line(TextRole::Title);
            cx.text(TextRole::Title, &self.title, [left, top, right, top + h], align, color);
            top += self.heading(cx.env);
        }
        let h = cx.env.line(TextRole::Body);
        for (from, to) in cx.env.wrap(TextRole::Body, &self.text, (right - left).max(1)) {
            cx.text(TextRole::Body, self.text[from..to].trim_end_matches(' '), [left, top, right, top + h], align, color);
            top += h;
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Key(Key::Escape, _) => {
                self.cancel(cx);
                true
            }
            Event::Key(Key::Enter, m) if !(m.ctrl || m.alt || m.meta) => {
                if let Some(b) = self.buttons.iter().find(|b| b.is_default()) {
                    b.activate(cx);
                }
                true
            }
            Event::Down { x, y, button: Button::Main, .. } if self.shape.framed() => {
                self.pressed = Dialog::title_button_at(cx, x, y);
                cx.redraw();
                true
            }
            Event::Up { x, y, .. } => {
                if self.pressed.take().is_some_and(|b| Dialog::title_button_at(cx, x, y) == Some(b)) {
                    self.cancel(cx);
                }
                cx.redraw();
                true
            }
            Event::Down { .. } => true,
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Dialog, &self.title);
        a.value = Some(self.text.clone());
        a
    }
}
