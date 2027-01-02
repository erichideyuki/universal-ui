// SPDX-License-Identifier: MPL-2.0

//! The window we draw ourselves: border, title bar and caption buttons, all
//! painted by the frame theme (`env.frame`), around the app's content.
//!
//! The host moves and resizes the real window; [`WindowFrame::hit_test`] tells
//! it what is under a point, and the buttons tell their commands.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::items::{Pointer, Track, among};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{Corners, contains, intersect, is_empty};
use uui_core::*;

use crate::kept::place;
use crate::scaffold::corner_strips;
use crate::{CaptionButtons, TitleBar, ToolBar, caption_buttons, caption_room};

/// What is under a point of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// Outside the window.
    Nothing,
    /// The content.
    Client,
    /// The title bar: the host drags the window from here.
    Caption,
    /// The first row of a unified title bar: the content's, and the host drags
    /// from it where no control takes the press.
    Unified,
    /// A caption button.
    Button(CaptionButton),
    /// A border that resizes: -1, 0 or 1 on each axis.
    Resize(i8, i8),
}

/// The window frame. Its only child is the content. The buttons emit
/// `Command(n)` with the constants of this type.
///
/// In a unified title bar the content covers the whole window and the buttons
/// are painted over it; they answer only where no control of the content takes
/// the press, so the content keeps clear of them (the scaffold does).
#[derive(Clone, Debug)]
pub struct WindowFrame {
    title: String,
    /// An icon of the app in the title, in the place of ours.
    glyph: Option<char>,
    bar: TitleBar,
    offer: CaptionButtons,
    resizable: bool,
    /// Height of the first row of a unified bar, in logical pixels.
    row: Option<i32>,
    track: Track,
    /// Resize grip of the last layout, for the cursor, which gets no theme.
    grip: Cell<i32>,
    /// The content takes the window buttons over it, as of the last layout.
    joins: Cell<bool>,
}

/// The border under a point, -1, 0 or 1 on each axis. A corner reaches further
/// along the other side.
fn resize_edge(r: Rect, grip: i32, x: i32, y: i32) -> (i8, i8) {
    let edge = |v: i32, lo: i32, hi: i32, reach: i32| if v < lo + reach { -1 } else if v >= hi - reach { 1 } else { 0 };
    let (h, v) = (edge(x, r[0], r[2], grip), edge(y, r[1], r[3], grip));
    match (h, v) {
        (0, 0) => (0, 0),
        (_, 0) => (h, edge(y, r[1], r[3], grip * 3)),
        (0, _) => (edge(x, r[0], r[2], grip * 3), v),
        _ => (h, v),
    }
}

/// Geometry of the frame in a window.
struct Frame {
    border: i32,
    /// Height of the title band; 0 in a unified bar.
    band: i32,
    client: Rect,
    buttons: Vec<(CaptionButton, Place, Rect)>,
    /// Height of the row of the buttons.
    row: i32,
}

impl WindowFrame {
    /// Command of the close button.
    pub const CLOSE: u32 = 0xFFFF_F001;
    /// Command of the minimize button.
    pub const MINIMIZE: u32 = 0xFFFF_F002;
    /// Command of the maximize button and of a double click on the title.
    pub const MAXIMIZE: u32 = 0xFFFF_F003;
    /// Command of the restore button.
    pub const RESTORE: u32 = 0xFFFF_F004;
    /// Command of the system-menu box.
    pub const SYSTEM_MENU: u32 = 0xFFFF_F005;
    /// Command of the help button.
    pub const HELP: u32 = 0xFFFF_F006;

    /// A resizable window. Its title bar is unified when the content is a
    /// scaffold that has no card under the window buttons, and separate
    /// otherwise ([`TitleBar::Auto`]).
    pub fn new(title: &str) -> WindowFrame {
        WindowFrame { title: title.into(), glyph: None, bar: TitleBar::Auto, offer: CaptionButtons::default(), resizable: true, row: None, track: Track::default(), grip: Cell::new(0), joins: Cell::new(false) }
    }

    /// The icon of the program in the title, a character of [`uui_overlays::APP_ICONS`]; without one it is ours, where the frame has an icon.
    pub fn set_glyph(&mut self, glyph: Option<char>) {
        self.glyph = glyph;
    }

    /// The title bar, which a scaffold inside follows. `Outside` means no title
    /// bar at all.
    pub fn title_bar(mut self, bar: TitleBar) -> WindowFrame {
        self.bar = bar;
        self
    }

    /// Height of the first row of a unified bar (the appbar row under the
    /// buttons), in logical pixels. By default the tool-bar height, at least 56.
    pub fn row(mut self, height: i32) -> WindowFrame {
        self.row = Some(height);
        self
    }

    /// Offers minimize or not.
    pub fn minimizable(mut self, on: bool) -> WindowFrame {
        self.offer.minimize = on;
        self
    }

    /// Offers maximize or not.
    pub fn maximizable(mut self, on: bool) -> WindowFrame {
        self.offer.maximize = on;
        self
    }

    /// Has a sizing border or not.
    pub fn resizable(mut self, on: bool) -> WindowFrame {
        self.resizable = on;
        self
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Changes the title.
    pub fn set_title(&mut self, title: &str) {
        self.title = title.into();
    }

    /// The window fills the screen.
    pub fn is_maximized(&self) -> bool {
        self.offer.maximized
    }

    /// Tells the frame the host maximized or restored the window.
    pub fn set_maximized(&mut self, on: bool) {
        self.offer.maximized = on;
    }

    /// The title bar with this content.
    fn bar(&self, env: &Env) -> TitleBar {
        match self.bar {
            // T4: some frames never have the contents behind their buttons
            TitleBar::Auto | TitleBar::Unified if !env.frame.caption().joins => TitleBar::Separate,
            TitleBar::Auto if self.joins.get() => TitleBar::Unified,
            TitleBar::Auto => TitleBar::Separate,
            bar => bar,
        }
    }

    fn frame(&self, env: &Env, r: Rect) -> Frame {
        let shape = env.caption();
        let border = if self.offer.maximized { 0 } else { shape.border };
        let inner = [r[0] + border, r[1] + border, r[2] - border, r[3] - border];
        let bar = self.bar(env);
        let unified = bar == TitleBar::Unified;
        let row = match bar {
            TitleBar::Unified => self.row.map_or_else(|| ToolBar::height(env).max(env.px(crate::scaffold_layout::UNIFIED_MIN)), |row| env.px(row)),
            TitleBar::Outside => 0,
            _ => shape.height,
        };
        let band = if unified { 0 } else { row };
        let buttons = if bar == TitleBar::Outside { Vec::new() } else { caption_buttons(&shape, inner, row, unified, self.offer) };
        Frame { border, band, client: [inner[0], (inner[1] + band).min(inner[3]), inner[2], inner[3]], buttons, row }
    }

    /// Shape of the window. The content is not cut at these corners: the host
    /// gives the shape to the real window, or masks what was painted.
    pub fn corners(&self, env: &Env) -> Corners {
        let shape = env.caption();
        let (top, bottom) = if self.offer.maximized { (0, 0) } else { (shape.radius, shape.bottom_radius) };
        Corners { tl: top, tr: top, bl: bottom, br: bottom }
    }

    /// What is under a point, for a window of rectangle `r` (the rectangle of
    /// this component, from `Ui::rect`). All as on the screen, in a window from right to left too.
    pub fn hit_test(&self, env: &Env, r: Rect, x: i32, y: i32) -> Hit {
        if !env.is_rtl() {
            return self.hit(env, r, x, y);
        }
        match self.hit(env, r, r[0] + r[2] - 1 - x, y) {
            Hit::Resize(h, v) => Hit::Resize(-h, v),
            hit => hit,
        }
    }

    /// The same where the start is at small x.
    fn hit(&self, env: &Env, r: Rect, x: i32, y: i32) -> Hit {
        if !contains(r, x, y) {
            return Hit::Nothing;
        }
        let f = self.frame(env, r);
        if let Some((b, _, _)) = f.buttons.iter().find(|(_, _, q)| contains(*q, x, y)) {
            return Hit::Button(*b);
        }
        let (h, v) = resize_edge(r, self.grip(env, &f), x, y);
        if (h, v) != (0, 0) {
            return Hit::Resize(h, v);
        }
        let top = r[1] + f.border;
        if y < top + f.band {
            Hit::Caption
        } else if self.bar(env) == TitleBar::Unified && y < top + f.row {
            Hit::Unified
        } else {
            Hit::Client
        }
    }

    /// How far from the edge the window is resized; 0 when it is not.
    fn grip(&self, env: &Env, f: &Frame) -> i32 {
        // a thin border still needs a place to take hold of
        if self.resizable && f.border > 0 { f.border.max(env.px(4)) } else { 0 }
    }

    fn command(b: CaptionButton) -> u32 {
        match b {
            CaptionButton::Close => WindowFrame::CLOSE,
            CaptionButton::Minimize => WindowFrame::MINIMIZE,
            CaptionButton::Maximize => WindowFrame::MAXIMIZE,
            CaptionButton::Restore => WindowFrame::RESTORE,
            CaptionButton::SystemMenu => WindowFrame::SYSTEM_MENU,
            CaptionButton::Help => WindowFrame::HELP,
        }
    }

    fn back(f: &Frame) -> Common {
        Common::WindowBack { caption: f.band, border: f.border }
    }

    fn paint_back(cx: &mut Paint<'_>, f: &Frame, state: State) {
        let r = cx.rect;
        cx.env.frame_part(cx.target, Part::Common(WindowFrame::back(f)), r, state);
        if f.band > 0 {
            let y = r[1] + f.border;
            cx.env.frame_part(cx.target, Part::Caption, [r[0] + f.border, y, r[2] - f.border, y + f.band], state);
        }
    }

    /// The contents are a rectangle, and go over the contour in the round
    /// corners of the window: it is painted again there.
    fn paint_corners(cx: &mut Paint<'_>, f: &Frame) {
        let (r, shape, old) = (cx.rect, cx.env.caption(), cx.target.clip());
        let state = cx.state.only(State::ACTIVE);
        if f.border <= 0 {
            return;
        }
        let half = mid(r[1], r[3], 0);
        for (radius, part) in [(shape.radius, [r[0], r[1], r[2], half]), (shape.bottom_radius, [r[0], half, r[2], r[3]])] {
            for strip in corner_strips(r, radius, f.border) {
                let clip = intersect(intersect(strip, part), intersect(f.client, old));
                if !is_empty(clip) {
                    cx.target.set_clip(clip);
                    cx.env.frame_part(cx.target, Part::Common(WindowFrame::back(f)), r, state);
                }
            }
        }
        cx.target.set_clip(old);
    }

    /// In a unified bar the buttons stand on the content, of the control theme.
    /// When only one of the themes is dark, their glyphs would not show on it:
    /// the frame puts its own title band behind them.
    fn paint_plate(&self, cx: &mut Paint<'_>, f: &Frame) {
        if self.bar(cx.env) != TitleBar::Unified || cx.env.frame.dark() == cx.env.style.dark() {
            return;
        }
        let state = cx.state.only(State::ACTIVE);
        let inner = [f.client[0], f.client[1], f.client[2], (f.client[1] + f.row).min(f.client[3])];
        let (left, right) = caption_room(&cx.env.caption(), inner[2] - inner[0], f.row, self.offer);
        let band = Frame { band: f.row, buttons: Vec::new(), ..*f };
        let old = cx.target.clip();
        for plate in [[inner[0], inner[1], inner[0] + left, inner[3]], [inner[2] - right, inner[1], inner[2], inner[3]]] {
            let clip = intersect(old, plate);
            if !is_empty(clip) {
                cx.target.set_clip(clip);
                WindowFrame::paint_back(cx, &band, state);
            }
        }
        cx.target.set_clip(old);
    }

    fn paint_buttons(&self, cx: &mut Paint<'_>, f: &Frame) {
        let state = cx.state.only(State::ACTIVE);
        let grouped: Vec<Rect> = f.buttons.iter().filter(|b| b.0 != CaptionButton::SystemMenu).map(|b| b.2).collect();
        if let (Some(a), Some(b)) = (grouped.first(), grouped.last()) {
            cx.env.frame_part(cx.target, Part::Common(Common::CaptionGroup), [a[0], a[1], b[2], b[3]], state);
        }
        let group = cx.env.caption().group_hover && self.track.hot.is_some();
        for (i, (button, place, q)) in f.buttons.iter().enumerate() {
            let state = self.track.state(cx.state, state, i).when(group, State::HOT);
            cx.env.frame_part(cx.target, Part::Common(Common::CaptionButton(*button, *place)), *q, state);
        }
    }

    fn paint_title(&self, cx: &mut Paint<'_>, f: &Frame) {
        if f.band <= 0 || self.bar == TitleBar::Reserved {
            return;
        }
        let shape = cx.env.caption();
        let r = cx.rect;
        let y = r[1] + f.border;
        let band = [r[0] + f.border, y, r[2] - f.border, y + f.band];
        let gap = cx.size(Size::Gap);
        // in a low title, as up to Windows 2000, the icon is beside the border
        let near = if f.band <= cx.px(20) { cx.px(2) } else { gap };
        let middle = mid(band[0], band[2], 0);
        let (mut from, mut to) = (band[0] + near + shape.title_margin, band[2] - gap);
        for (b, _, q) in &f.buttons {
            if *b == CaptionButton::SystemMenu || (q[0] + q[2]) / 2 < middle {
                from = from.max(q[2] + gap);
            } else {
                to = to.min(q[0] - gap);
            }
        }
        let state = cx.state.only(State::ACTIVE);
        let colors = cx.env.frame.default_colors();
        let look = cx.env.frame.label(Part::Common(WindowFrame::back(f)), state, colors);
        let color = rgb(look.color);
        let side = cx.px(16).min(f.band);
        if shape.icon && from + side <= to {
            let place = [from, y, from + side, y + f.band];
            match self.glyph {
                Some(c) => uui_overlays::draw_glyph(cx.env, cx.target, c, place, side, color),
                None => draw_icon(cx.target, Icon::App, place, side, color, false),
            }
            from += side + near.min(gap / 2).max(cx.px(2));
        }
        let mut at = [from, y, to.max(from), y + f.band];
        if shape.centre_title {
            // centred in the window while it fits between the buttons
            let w = cx.env.frame_width(TextRole::Caption, &self.title);
            let x = mid(band[0], band[2], w).min(to - w).max(from);
            at = [x, y, (x + w).min(to), y + f.band];
        }
        cx.env.draw_frame_text(cx.target, TextRole::Caption, &self.title, at, Align::Start, color);
    }
}

impl Widget for WindowFrame {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.joins.set(cx.children().iter().any(|c| cx.joins_caption(*c)));
        let f = self.frame(cx.env, [0, 0, 1000, 1000]);
        let (dx, dy) = (2 * f.border, 2 * f.border + f.band);
        let (mut w, mut h) = (0, 0);
        for k in cx.children() {
            let c = cx.child(k, ((max.0 - dx).max(0), (max.1 - dy).max(0)));
            (w, h) = (w.max(c.0), h.max(c.1));
        }
        ((w + dx).min(max.0), (h + dy).min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.joins.set(cx.children().iter().any(|c| cx.joins_caption(*c)));
        let f = self.frame(cx.env, r);
        self.grip.set(self.grip(cx.env, &f));
        let CaptionButtons { minimize, maximize, maximized } = self.offer;
        cx.env.joined_caption = Some(JoinedCaption { joined: self.bar(cx.env) == TitleBar::Unified, minimize, maximize, maximized });
        for child in cx.children() {
            cx.place(child, f.client);
        }
        cx.env.joined_caption = None;
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let f = self.frame(cx.env, r);
        let state = cx.state.only(State::ACTIVE);
        WindowFrame::paint_back(cx, &f, state);
        if !is_empty(f.client) {
            let color = cx.color(ColorRole::Window);
            cx.target.fill(f.client, color);
        }
        self.paint_title(cx, &f);
    }

    fn paint_over(&self, cx: &mut Paint<'_>) {
        // above the content: in a unified bar they sit on top of it
        let f = self.frame(cx.env, cx.rect);
        self.paint_plate(cx, &f);
        WindowFrame::paint_corners(cx, &f);
        self.paint_buttons(cx, &f);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let f = self.frame(cx.env, cx.rect);
        let rects: Vec<Rect> = f.buttons.iter().map(|b| b.2).collect();
        if let Event::Down { x, y, count: 2, button: uui_core::Button::Main, .. } = event
            && self.offer.maximize
            // in a unified bar it comes here when no control took the press
            && matches!(self.hit(cx.env, cx.rect, x, y), Hit::Caption | Hit::Unified)
        {
            cx.emit(Action::Command(if self.offer.maximized { WindowFrame::RESTORE } else { WindowFrame::MAXIMIZE }));
            return true;
        }
        // macOS lights the whole group: its buttons change together
        let group = rects.iter().copied().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]).filter(|_| cx.env.caption().group_hover);
        if let Some(pointer) = self.track.follow(cx, event, among(&rects), |i| group.unwrap_or_else(|| place(&rects, i))) {
            return match pointer {
                Pointer::Activate(i) => {
                    cx.emit(Action::Command(WindowFrame::command(f.buttons[i].0)));
                    true
                }
                Pointer::Pass => false,
                _ => true,
            };
        }
        match event {
            Event::Item(i) if i < f.buttons.len() => {
                cx.emit(Action::Command(WindowFrame::command(f.buttons[i].0)));
                true
            }
            _ => false,
        }
    }

    // hot while the pointer is over content that does not light up, so that
    // leaving a caption button is always told
    fn hoverable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn cursor(&self, r: Rect, x: i32, y: i32) -> Cursor {
        if self.track.hot.is_some() {
            return Cursor::Arrow; // a caption button that reaches the border
        }
        match resize_edge(r, self.grip.get(), x, y) {
            (0, 0) => Cursor::Arrow,
            (_, 0) => Cursor::SizeHorizontal,
            (0, _) => Cursor::SizeVertical,
            (a, b) if a == b => Cursor::SizeDown,
            _ => Cursor::SizeUp,
        }
    }

    fn access(&self) -> Access {
        Access::new(Role::Window, &self.title)
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.frame(env, r)
            .buttons
            .into_iter()
            .enumerate()
            .map(|(index, (b, _, rect))| {
                let words = &env.words;
                let name = match b {
                    CaptionButton::Close => &words.close,
                    CaptionButton::Minimize => &words.minimize,
                    CaptionButton::Maximize => &words.maximize,
                    CaptionButton::Restore => &words.restore,
                    CaptionButton::SystemMenu => &words.system_menu,
                    CaptionButton::Help => &words.help,
                };
                let popup = (b == CaptionButton::SystemMenu).then_some(Popup::Menu);
                AccessItem { index, rect, depth: 0, access: Access { popup, ..Access::new(Role::Button, name) } }
            })
            .collect()
    }
}
