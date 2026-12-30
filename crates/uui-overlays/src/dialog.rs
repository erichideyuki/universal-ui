// SPDX-License-Identifier: MPL-2.0

//! Dialogs: modal (WAI-ARIA "Dialog (Modal)" pattern), or open while the window
//! below is used. The order and shape of the buttons follow the host conventions
//! of `docs/temas.md` §4, given as data; the theme only draws.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::items::press;
use uui_controls::{Icon, draw_icon, draw_lines};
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
    /// Alert with the app icon and text at the start, buttons sharing the
    /// width, cancel first.
    Macos,
    /// Centred alert, buttons sharing the width, cancel first.
    Gnome,
    /// Framed box, buttons at the end, affirmative first.
    Kde,
    /// Narrow centred alert without an icon. The actions are text buttons from
    /// edge to edge with lines between them: two side by side, cancel first, and
    /// more, or longer ones, below each other, affirmative first.
    Ios,
}

impl DialogShape {
    /// The window frame (title bar) is drawn.
    pub const fn framed(self) -> bool {
        matches!(self, DialogShape::WindowsClassic | DialogShape::Kde)
    }

    const fn cancel_first(self) -> bool {
        matches!(self, DialogShape::Macos | DialogShape::Gnome | DialogShape::Ios)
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
    /// A text button from edge to edge ([`DialogShape::Ios`]).
    flat: bool,
    /// The dialog stays open after it ([`Dialog::stays_open`]).
    stays: bool,
}

impl DialogButton {
    /// A button.
    pub fn new(command: u32, label: &str, role: ButtonRole) -> DialogButton {
        DialogButton { label: label.into(), command, role, flat: false, stays: false }
    }

    fn is_default(&self) -> bool {
        self.role == ButtonRole::Affirmative
    }

    fn part(&self) -> Common {
        Common::Button(match () {
            () if self.flat => ButtonKind::Text,
            () if self.is_default() => ButtonKind::Filled,
            () => ButtonKind::Standard,
        })
    }

    fn text(&self, env: &Env) -> TextRole {
        match self.part() {
            Common::Button(kind) if !self.flat => env.style.button_text(kind, TextRole::Button),
            _ if self.is_default() => TextRole::Strong,
            _ => TextRole::Button,
        }
    }

    fn natural(&self, env: &mut Env) -> i32 {
        (env.width(self.text(env), &self.label) + 2 * env.size(Size::ButtonPad)).max(env.size(Size::ButtonMin))
    }

    fn activate(&self, cx: &mut EventCx<'_>) {
        cx.emit(Action::Command(self.command));
        if !self.stays {
            cx.close();
        }
    }
}

impl Widget for DialogButton {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        (self.natural(cx.env), button_height(cx.env, self.flat))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let st = cx.state.when(self.is_default() && !self.flat, State::DEFAULT).when(self.role == ButtonRole::Destructive, State::ERROR);
        // the marks of the pointer and of the focus stay inside the corners of the dialog
        let r = if self.flat { shape::inset(cx.rect, cx.px(FLAT_INSET)) } else { cx.rect };
        cx.common(self.part(), r, st);
        let role = self.text(cx.env);
        // the error colour says it loses data even where the theme ignores the state
        if self.role == ButtonRole::Destructive && !st.has(State::DISABLED) {
            let color = cx.color(ColorRole::Error);
            cx.text(role, &self.label, r, Align::Centre, color);
        } else {
            cx.label_text(role, self.part(), st, &self.label, r, Align::Centre);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let Some(activate) = press(event) else { return false };
        if activate {
            self.activate(cx);
        }
        true
    }

    fn access(&self) -> Access {
        Access::new(Role::Button, &self.label)
    }
}

/// Smallest height of an action of [`DialogShape::Ios`], in logical pixels:
/// `_kDialogMinButtonHeight` of dialog.dart (Flutter, BSD-3-Clause; see
/// `ORIGEM.md`).
const FLAT_HEIGHT: i32 = 45;

/// From the edges of such an action to what its button paints, in logical
/// pixels (our choice).
const FLAT_INSET: i32 = 4;

fn button_height(env: &Env, flat: bool) -> i32 {
    env.row(Size::Button, TextRole::Button).max(if flat { env.px(FLAT_HEIGHT) } else { 0 })
}

/// Place of a role in a row: from the affirmative to the cancel button, or the
/// cancel one before the affirmative.
fn rank(role: ButtonRole, cancel_first: bool) -> i32 {
    match (role, cancel_first) {
        (ButtonRole::Affirmative | ButtonRole::Destructive, false) => 0,
        (ButtonRole::Other, false) => 1,
        (ButtonRole::Cancel, false) => 2,
        (ButtonRole::Other, true) => 0,
        (ButtonRole::Cancel, true) => 1,
        (ButtonRole::Affirmative | ButtonRole::Destructive, true) => 2,
    }
}

/// The nodes a shown dialog was made of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogNodes {
    /// The layer root; closing it closes the dialog.
    pub dialog: NodeId,
    /// A column between the text and the buttons, for the app's controls. It is never higher than what the window leaves
    /// there: with a `Scroll` in it that has a share of the room ([`Ui::set_grow`]), what does not fit scrolls, and what is
    /// beside it, such as tabs, stays in its place. In a column of the app inside this one, that column has a share too when
    /// something comes after it.
    pub body: NodeId,
    /// The buttons in the order shown.
    pub buttons: Vec<NodeId>,
}

/// A dialog that is carried by its title.
#[derive(Clone, Copy, Debug)]
struct Held {
    /// From its corner to where it was taken.
    grip: (i32, i32),
    /// Its corner before.
    from: (i32, i32),
    /// And now.
    at: (i32, i32),
}

/// A dialog: title, text, optional app controls and buttons. It is modal, unless it [`Dialog::stays_open`].
///
/// Show it with [`Dialog::show`]. A button emits `Command(n)` from its own
/// node and closes the dialog. Escape, the close button and Enter outside a
/// button emit, from the dialog node, the `Command` of the cancel or default
/// button, or `Dismiss` for Escape without a cancel button.
#[derive(Clone, Debug)]
pub struct Dialog {
    title: String,
    text: String,
    /// The width the app asked for.
    width: Option<i32>,
    icon: Option<Icon>,
    shape: DialogShape,
    buttons: Vec<DialogButton>,
    /// The title button held down.
    pressed: Option<CaptionButton>,
    /// The window below can be used.
    stays: bool,
    /// Where in it the pointer holds it by its title, and whether it went anywhere.
    held: Option<Held>,
    /// The buttons are one below the other: the last layout had no room for
    /// them side by side.
    stacked: Cell<bool>,
}

/// Width a dialog aims at, when the window allows it, in logical pixels (our
/// choice).
const WIDTH: i32 = 340;

/// Width of [`DialogShape::Ios`]: `_kCupertinoDialogWidth` of dialog.dart
/// (Flutter).
const IOS_WIDTH: i32 = 270;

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
    let old = t.clip();
    for clip in corner_clips(r, corners, true) {
        let clip = intersect(old, clip);
        if !is_empty(clip) {
            t.set_clip(clip);
            paint(t);
        }
    }
    t.set_clip(old);
}

impl Dialog {
    /// Items told to assistive technology.
    const TEXT: usize = 0;
    const CLOSE: usize = 1;

    /// A dialog with a title and a text.
    pub fn new(title: &str, text: &str) -> Dialog {
        Dialog { title: title.into(), text: text.into(), width: None, icon: None, shape: DialogShape::default(), buttons: Vec::new(), pressed: None, stays: false, held: None, stacked: Cell::new(false) }
    }

    /// The host convention.
    pub fn shape(mut self, shape: DialogShape) -> Dialog {
        self.shape = shape;
        self
    }

    /// Its width in logical pixels, for one with controls in it; without it, that of a short message. The window holds it, and
    /// the buttons that go side by side have their room (in [`DialogShape::Ios`], one below the other when it is narrow).
    pub fn width(mut self, width: i32) -> Dialog {
        self.width = Some(width);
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

    /// It stays open while the window below is used, as one to find and replace:
    ///
    /// - a press in either takes the keyboard there, and so does F6; Tab goes round in the one that has it;
    /// - only a [`ButtonRole::Cancel`] button, the close button of its frame, or Escape while the keyboard is in it close it. The
    ///   others tell their `Command` and leave it open;
    /// - the user carries it by its title, inside the window, and then it emits [`Action::Moved`]. The app reads its place with
    ///   [`Ui::rect`] of [`DialogNodes::dialog`], and gives it another with [`Ui::move_layer`].
    pub fn stays_open(mut self) -> Dialog {
        self.stays = true;
        self
    }

    /// The buttons in the order the shape shows them side by side, or below
    /// each other where it always has that many so.
    pub fn ordered(&self) -> Vec<DialogButton> {
        self.order(self.flat() && self.buttons.len() > 2)
    }

    fn order(&self, stacked: bool) -> Vec<DialogButton> {
        let mut out = self.buttons.clone();
        out.sort_by_key(|b| rank(b.role, self.shape.cancel_first() && !stacked));
        out
    }

    /// The actions are text buttons from edge to edge.
    fn flat(&self) -> bool {
        self.shape == DialogShape::Ios
    }

    /// Whether flat actions go below each other. It does not depend on the room
    /// in the window, so the order of the nodes is the one shown.
    fn flat_stack(&self, env: &Env, widths: &[i32]) -> bool {
        let widest = widths.iter().max().copied().unwrap_or(0);
        let room = self.width.map_or(IOS_WIDTH, |w| w.min(IOS_WIDTH));
        widths.len() > 2 || (widths.len() == 2 && 2 * widest + env.stroke(1) > env.px(room))
    }

    /// The layer of a dialog: modal, not closed by a press outside.
    pub fn layer() -> Layer {
        Layer { anchor: Anchor::Centre, modal: true, light: false, takes_focus: true }
    }

    /// Opens the dialog over the window, in the middle of it. The focus goes to the default
    /// button, or to the cancel button when the action is destructive.
    pub fn show(mut self, ui: &mut Ui) -> DialogNodes {
        let flat = self.flat();
        let stays = self.stays;
        self.buttons.iter_mut().for_each(|b| (b.flat, b.stays) = (flat, stays && b.role != ButtonRole::Cancel));
        let widths: Vec<i32> = self.buttons.iter().map(|b| b.natural(&mut ui.env)).collect();
        let buttons = self.order(flat && self.flat_stack(&ui.env, &widths));
        let dialog = ui.open_layer(alloc::boxed::Box::new(self), Layer { modal: !stays, ..Dialog::layer() }, None);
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
        self.icon.or((self.shape == DialogShape::Macos).then_some(Icon::App)).filter(|_| !self.flat())
    }

    fn places(&self, env: &Env, r: Rect) -> Places {
        let pad = env.size(Size::DialogPad);
        let mut inner = r;
        if self.shape.framed() {
            inner = shape::inset(r, Dialog::border(env));
            inner[1] += env.caption().height;
        }
        let rows = if self.stacked.get() { self.buttons.len() as i32 } else { 1 };
        let height = button_height(env, self.flat());
        let foot = match () {
            () if !self.flat() => rows * height + (rows - 1) * env.size(Size::Gap) + 2 * pad,
            () if self.buttons.is_empty() => 0,
            // each row has a line above it
            () => rows * (height + env.stroke(1)),
        };
        Places { inner, foot, pad }
    }

    /// Decides whether buttons of these widths fit side by side in `room`.
    fn stack(&self, env: &Env, widths: &[i32], room: i32) {
        if self.flat() {
            self.stacked.set(self.flat_stack(env, widths));
            return;
        }
        let n = widths.len() as i32;
        let labels = match self.shape {
            DialogShape::WindowsClassic | DialogShape::Kde => widths.iter().sum(),
            // these have the same width
            _ => widths.iter().max().map_or(0, |w| w * n),
        };
        self.stacked.set(n > 1 && labels + env.size(Size::Gap) * (n - 1) > room);
    }

    /// Border of a framed dialog: a dialog is not resizable.
    fn border(env: &Env) -> i32 {
        env.frame.metric(Metric::FixedBorder).map_or_else(|| env.caption().border, |b| env.px(b))
    }

    /// The buttons the frame theme gives a window that only closes: its close
    /// button, its system box, or both. Each of them closes the dialog.
    fn title_buttons(env: &Env, r: Rect) -> Vec<(CaptionButton, Rect)> {
        let c = env.caption();
        let inner = shape::inset(r, Dialog::border(env));
        let top = inner[1] + if !matches!(c.align, CaptionAlign::Stretch { .. }) { mid(0, c.height, c.button_height).max(0) } else { 0 };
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

    /// The title button to tell assistive technology of.
    fn closing(&self, env: &Env, r: Rect) -> Option<(CaptionButton, Rect)> {
        if self.shape.framed() { Dialog::title_buttons(env, r).pop() } else { None }
    }

    /// Where the message is.
    fn text_rect(&self, env: &mut Env, r: Rect) -> Rect {
        let p = self.places(env, r);
        let icon = if self.shown_icon().is_some() { 2 * env.size(Size::Icon) + 2 * env.size(Size::Gap) } else { 0 };
        let (left, right) = (p.inner[0] + p.pad + icon, p.inner[2] - p.pad);
        let top = p.inner[1] + p.pad + self.heading(env);
        let lines = env.wrap(self.message(), &self.text, (right - left).max(1)).len() as i32;
        [left, top, right, (top + lines * env.line(self.message())).min(p.inner[3] - p.foot)]
    }

    fn title_button_at(cx: &EventCx<'_>, x: i32, y: i32) -> Option<CaptionButton> {
        Dialog::title_buttons(cx.env, cx.rect).into_iter().find(|(_, q)| contains(*q, x, y)).map(|(b, _)| b)
    }

    /// The window frame, the title and the client area.
    fn paint_frame(&self, cx: &mut Paint<'_>, client: Rect) {
        let r = cx.rect;
        let active = cx.state.only(State::ACTIVE);
        let c = cx.env.caption();
        let border = Dialog::border(cx.env);
        // the parts of a window leave the cut at its corners to who shows it;
        // the face goes first: a curved border covers its corners
        let gap = cx.px(6);
        let env = &*cx.env;
        in_corners(cx.target, client, Corners::bottom(c.bottom_radius - border), &mut |t| env.part(t, Part::DialogFace, client, active));
        let back = Part::Common(Common::WindowBack { caption: c.height, border });
        in_corners(cx.target, r, Corners::bottom(c.bottom_radius), &mut |t| env.frame_part(t, back, r, active));
        let (mut from, mut to) = (client[0] + gap, client[2] - gap);
        for (button, q) in Dialog::title_buttons(cx.env, r) {
            if button == CaptionButton::Close {
                cx.env.frame_part(cx.target, Part::Common(Common::CaptionGroup), q, active);
            }
            let state = active.when(self.pressed == Some(button), State::PUSHED);
            cx.env.frame_part(cx.target, Part::Common(Common::CaptionButton(button, Place::Only)), q, state);
            if button == CaptionButton::SystemMenu || c.side == Side::Left {
                from = from.max(q[2] + gap);
            } else {
                to = to.min(q[0] - gap);
            }
        }
        let look = cx.env.frame.label(Part::Caption, active, cx.env.frame.default_colors());
        let align = if c.centre_title { Align::Centre } else { Align::Start };
        let band = [from, r[1] + border, to, client[1]];
        cx.env.draw_frame_text(cx.target, TextRole::Caption, &self.title, band, align, rgb(look.color));
    }

    /// Text of the message.
    fn message(&self) -> TextRole {
        if self.flat() { TextRole::Small } else { TextRole::Body }
    }

    /// The surface of a dialog without a frame.
    fn surface(&self, p: &Places) -> Common {
        Common::Dialog { foot: if self.buttons.is_empty() { 0 } else { p.foot } }
    }

    /// The lines above and between flat actions.
    fn paint_lines(&self, cx: &mut Paint<'_>, p: &Places, state: State) {
        let (line, height) = (cx.env.stroke(1), button_height(cx.env, true));
        let ([x0, _, x1, y1], n) = (p.inner, self.buttons.len() as i32);
        for row in 0..if self.stacked.get() { n } else { n.min(1) } {
            let y = y1 - p.foot + row * (height + line);
            cx.common(Common::Divider, [x0, y, x1, y + line], state);
        }
        if n == 2 && !self.stacked.get() {
            let x = mid(x0, x1, line);
            cx.common(Common::Divider, [x, y1 - height, x + line, y1], state);
        }
    }

    /// Height of the title line inside the client area, when there is one.
    fn heading(&self, env: &Env) -> i32 {
        if self.shape.framed() || self.title.is_empty() { 0 } else { env.line(TextRole::Title) + env.size(Size::Gap) }
    }

    /// Height of what is above the body, from the top of the client area: the title, the icon and the text.
    fn head(&self, env: &mut Env, width: i32) -> i32 {
        let pad = env.size(Size::DialogPad);
        let icon = if self.shown_icon().is_some() { 2 * env.size(Size::Icon) } else { 0 };
        let beside = if icon > 0 { icon + 2 * env.size(Size::Gap) } else { 0 };
        // no line is kept for a text that is not there
        let lines = if self.text.is_empty() { 0 } else { env.wrap(self.message(), &self.text, (width - 2 * pad - beside).max(1)).len() as i32 };
        pad + (self.heading(env) + lines * env.line(self.message())).max(icon)
    }

    /// Between the content and the line above the buttons; without a line, the margin of the buttons is enough.
    fn margin(&self, env: &Env) -> i32 {
        if matches!(self.shape, DialogShape::Windows | DialogShape::Ios) { env.size(Size::DialogPad) } else { 0 }
    }

    /// What it is carried by: all that is above its text.
    fn title_rect(&self, env: &Env, r: Rect) -> Rect {
        let p = self.places(env, r);
        [r[0], r[1], r[2], if self.shape.framed() { p.inner[1] } else { p.inner[1] + p.pad + self.heading(env) }]
    }

    /// The pointer takes it, when it is on the title and not on a button there.
    fn hold(&mut self, cx: &EventCx<'_>, x: i32, y: i32) {
        let title = self.stays && self.pressed.is_none() && contains(self.title_rect(cx.env, cx.rect), x, y);
        let at = (cx.rect[0], cx.rect[1]);
        self.held = title.then(|| Held { grip: (x - at.0, y - at.1), from: at, at });
    }

    fn cancel(&mut self, cx: &mut EventCx<'_>) {
        let command = self.buttons.iter().find(|b| b.role == ButtonRole::Cancel).map(|b| b.command);
        cx.emit(command.map_or(Action::Dismiss, Action::Command));
        cx.close();
    }
}

impl Widget for Dialog {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (pad, gap) = (cx.size(Size::DialogPad), cx.size(Size::Gap));
        let widths: Vec<i32> = self.buttons.iter().map(|b| b.natural(cx.env)).collect();
        let n = widths.len() as i32;
        let row = widths.iter().max().unwrap_or(&0) * n + gap * (n - 1).max(0) + 2 * pad;
        let edges = if self.shape.framed() { 2 * Dialog::border(cx.env) } else { 0 };
        let wanted = self.width.map(|w| cx.px(w) - edges);
        let wanted = if self.flat() { wanted.unwrap_or(cx.px(IOS_WIDTH)) } else { wanted.unwrap_or(cx.px(WIDTH)).max(row) };
        let width = wanted.min(max.0 - 2 * cx.px(8) - edges).max(0);
        self.stack(cx.env, &widths, width - 2 * pad);
        let places = self.places(cx.env, [0; 4]);
        let body = cx.children().first().map_or(0, |b| cx.child(*b, (width - 2 * pad, UNBOUNDED)).1);
        let body = if body > 0 { body + gap } else { 0 };
        let frame = if self.shape.framed() { cx.env.caption().height + edges } else { 0 };
        let height = self.head(cx.env, width) + body + self.margin(cx.env) + places.foot + frame;
        (width + edges, height.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let kids = cx.children();
        let Some((body, buttons)) = kids.split_first() else { return };
        let height = button_height(cx.env, self.flat());
        let widths: Vec<i32> = buttons.iter().map(|b| cx.child(*b, (UNBOUNDED, height)).0).collect();
        let p = self.places(cx.env, r);
        let (pad, gap) = (p.pad, cx.size(Size::Gap));
        let left = p.inner[0] + pad;
        let right = p.inner[2] - pad;
        self.stack(cx.env, &widths, right - left);
        let p = self.places(cx.env, r);
        let foot = p.inner[3] - p.foot;
        let end = foot - self.margin(cx.env);
        // what does not fit in the window is for the body to scroll: it gets the room that is left, and never more
        let top = p.inner[1] + self.head(cx.env, p.inner[2] - p.inner[0]) + gap;
        let body_h = cx.child(*body, (right - left, UNBOUNDED)).1.min((end - top).max(0));
        cx.place(*body, [left, end - body_h, right, end]);
        let n = buttons.len() as i32;
        if n == 0 {
            return;
        }
        let widest = widths.iter().copied().max().unwrap_or(0);
        if self.flat() {
            // `show` added them in the order of the places
            let ([x0, _, x1, _], line) = (p.inner, cx.env.stroke(1));
            let middle = mid(x0, x1, line);
            for (i, b) in buttons.iter().enumerate() {
                let q = match i {
                    _ if self.stacked.get() || n == 1 => {
                        let y = foot + line + i as i32 * (height + line);
                        [x0, y, x1, y + height]
                    }
                    0 => [x0, foot + line, middle, foot + line + height],
                    _ => [middle + line, foot + line, x1, foot + line + height],
                };
                cx.place(*b, q);
            }
            return;
        }
        let y = foot + pad;
        if self.stacked.get() {
            // the main action on top and the cancel button at the end, in any shape
            let mut order: Vec<(usize, DialogButton)> = self.ordered().into_iter().enumerate().collect();
            order.sort_by_key(|(_, b)| rank(b.role, false));
            for (row, (i, _)) in order.into_iter().enumerate() {
                let y = y + row as i32 * (height + gap);
                cx.place(buttons[i], [left, y, right, y + height]);
            }
            return;
        }
        let place = |cx: &mut Arrange<'_>, i: usize, x: i32, w: i32| cx.place(buttons[i], [x, y, x + w, y + height]);
        match self.shape {
            DialogShape::WindowsClassic | DialogShape::Kde => {
                let total: i32 = widths.iter().sum::<i32>() + gap * (n - 1);
                let mut x = if self.shape == DialogShape::Kde { right - total } else { mid(p.inner[0], p.inner[2], total) };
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
            DialogShape::Macos | DialogShape::Gnome | DialogShape::Ios => {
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
            cx.common(self.surface(&p), r, active);
        }
        let surface = if self.shape.framed() { Part::DialogFace } else { Part::Common(self.surface(&p)) };
        let color = cx.env.label(surface, active);
        if self.shape == DialogShape::Windows && cx.env.style.dialog_line() {
            let top = p.inner[3] - p.foot;
            let line = cx.env.stroke(1);
            cx.common(Common::Divider, [p.inner[0] + p.pad, top, p.inner[2] - p.pad, top + line], active);
        }
        if self.flat() {
            self.paint_lines(cx, &p, active);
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
        let align = if matches!(self.shape, DialogShape::Gnome | DialogShape::Ios) { Align::Centre } else { Align::Start };
        if self.heading(cx.env) > 0 {
            let h = cx.env.line(TextRole::Title);
            cx.text(TextRole::Title, &self.title, [left, top, right, top + h], align, color);
            top += self.heading(cx.env);
        }
        let role = self.message();
        let lines = cx.env.wrap(role, &self.text, (right - left).max(1));
        draw_lines(cx, role, &self.text, &lines, [left, top, right, i32::MAX], align, color);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Key(Key::Escape, _) => {
                // while it is carried it only goes back
                match self.held.take() {
                    Some(held) => cx.move_layer(held.from.0, held.from.1),
                    None => self.cancel(cx),
                }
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
                self.hold(cx, x, y);
                cx.redraw();
                true
            }
            Event::Down { x, y, button: Button::Main, .. } => {
                self.hold(cx, x, y);
                true
            }
            Event::Move { x, y } if self.held.is_some() => {
                if let Some(held) = &mut self.held {
                    // as far as it goes, to know whether it went anywhere
                    let (r, room) = (cx.rect, cx.room);
                    let inside = |v: i32, side: i32, from: i32, to: i32| v.min(to - side).max(from);
                    held.at = (inside(x - held.grip.0, r[2] - r[0], room[0], room[2]), inside(y - held.grip.1, r[3] - r[1], room[1], room[3]));
                    cx.move_layer(held.at.0, held.at.1);
                }
                true
            }
            Event::Up { .. } if self.held.is_some() => {
                if self.held.take().is_some_and(|h| h.at != h.from) {
                    cx.emit(Action::Moved);
                }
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
            Event::Item(Dialog::CLOSE) if self.closing(cx.env, cx.rect).is_some() => {
                self.cancel(cx);
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Dialog, &self.title);
        if self.title.is_empty() {
            a.name = self.text.clone();
        } else {
            a.description = self.text.clone();
        }
        a.modal = !self.stays;
        a
    }

    /// The message, to be read again piece by piece, and the button of the frame.
    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let mut out = Vec::new();
        let rect = self.text_rect(env, r);
        if !self.text.is_empty() && !is_empty(rect) {
            out.push(AccessItem { index: Dialog::TEXT, rect, depth: 0, access: Access::new(Role::Text, &self.text) });
        }
        // the system box closes too: one of them is enough
        if let Some((_, rect)) = self.closing(env, r) {
            out.push(AccessItem { index: Dialog::CLOSE, rect, depth: 0, access: Access::new(Role::Button, &env.words.close) });
        }
        out
    }
}
