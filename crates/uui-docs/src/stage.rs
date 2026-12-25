// SPDX-License-Identifier: MPL-2.0

//! One running example.

use uui_core::shape::{self, Brush, Corners, Smoothing};
use uui_navigation::WindowFrame;
use uui_scene::{Axis, Mask, MaskDepth};
use uui_text::TextEngine;
use uui_core::{AccessNode, Action, Arrange, ColorRole, Env, Extent, Flex, Measure, Mirror, NodeId, Paint, Rect, Scroll, Slide, Target, Token, Ui, UiEvent, Value, Widget};
use uui_render_soft::{Bands, Pixel, Pixels};
use uui_text_web::WebText;

use crate::examples::{Example, Handler};
use crate::themes::{Choice, make};

/// Space around the components of an example.
const PAD: i32 = 16;

/// Where a stage is shown: it keeps the image, and [`Stage::paint`] changes it.
pub trait Screen<P> {
    /// Moves pixels of the image, before anything is put. False when it cannot, or
    /// painting is faster: then all of the area is painted.
    fn slide(&mut self, slide: &Slide) -> bool;

    /// Puts a strip in the image: where it goes, its pixels, and how many from one
    /// row to the next.
    fn put(&mut self, r: Rect, pixels: &[P], stride: usize);
}

/// The root of a window example: the desktop is part of the tree, which then knows
/// that it does not go along with what scrolls over it.
struct Desktop(Flex);

impl Widget for Desktop {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.0.measure(cx, max)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.0.arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let turned = cx.target.mirrored();
        desktop(cx.target, cx.rect, turned);
    }
}

/// A running example.
pub struct Stage {
    /// Its tree.
    pub ui: Ui,
    handler: Handler,
    desktop: bool,
    size: (i32, i32),
    /// The tokens the page changed, by name.
    tokens: Vec<(String, Value)>,
    /// Accessibility nodes of the last [`Stage::describe`].
    pub nodes: Vec<AccessNode>,
    /// The last action, for the line below the example.
    pub last: Option<Action>,
    /// The frame of the host's window, in a stage of [`Stage::in_window`].
    pub window: Option<NodeId>,
    /// What the window buttons asked since the host looked, as the commands of
    /// [`WindowFrame`].
    pub asked: Vec<u32>,
}

impl Stage {
    /// Builds an example with a theme. The size is in the pixels of the display.
    pub fn new(example: &Example, choice: &Choice, width: i32, height: i32) -> Stage {
        Stage::with_text(example, choice, Box::new(WebText::default()), width, height)
    }

    /// The same, with the text engine of the host.
    pub fn with_text(example: &Example, choice: &Choice, text: Box<dyn TextEngine>, width: i32, height: i32) -> Stage {
        let (style, frame) = make(choice);
        let env = Env::new(style, frame, text);
        // A window sits on a desktop; everything else, on the window colour.
        let mut ui = if example.desktop { Ui::new(env, Desktop(Flex::column().pad(20).gap(12))) } else { Ui::new(env, Flex::column().pad(PAD).gap(12)) };
        let root = ui.root();
        let handler = (example.build)(&mut ui, root);
        Stage::start(ui, handler, choice, example.desktop, width, height)
    }

    /// Examples in a window of the host, whose client area is all of it: the
    /// frame is ours. A window example is the window; the others go one below
    /// the other in the content of one, called `title`.
    pub fn in_window(examples: &[&Example], title: &str, choice: &Choice, text: Box<dyn TextEngine>, width: i32, height: i32) -> Stage {
        let (style, frame) = make(choice);
        let mut ui = Ui::new(Env::new(style, frame, text), Flex::column());
        let root = ui.root();
        let mut parts: Vec<(NodeId, Handler)> = Vec::new();
        if let [only] = examples
            && only.desktop
        {
            parts.push((root, (only.build)(&mut ui, root)));
        } else {
            let window = ui.add(root, WindowFrame::new(title));
            ui.set_grow(window, 1);
            let scroll = ui.add(window, Scroll::new());
            let page = ui.add(scroll, Flex::column().pad(PAD).gap(2 * PAD));
            for example in examples.iter().filter(|e| !e.desktop) {
                let part = ui.add(page, Flex::column().gap(12));
                if examples.len() > 1 {
                    ui.add(part, uui_controls::Label::new(example.title).heading());
                }
                parts.push((part, (example.build)(&mut ui, part)));
            }
        }
        let window = ui.children(root).first().copied().filter(|id| ui.get::<WindowFrame>(*id).is_some());
        // each example only knows its own components
        let handler: Handler = Box::new(move |ui, event| {
            if let Some((_, handler)) = parts.iter_mut().find(|(part, _)| holds(ui, *part, event.source)) {
                handler(ui, event);
            }
        });
        let mut stage = Stage::start(ui, handler, choice, false, width, height);
        stage.window = window;
        stage
    }

    fn start(mut ui: Ui, handler: Handler, choice: &Choice, desktop: bool, width: i32, height: i32) -> Stage {
        ui.set_host_direction(choice.rtl);
        ui.set_scale(choice.scale);
        ui.resize(width, height);
        Stage { ui, handler, desktop, size: (width, height), tokens: Vec::new(), nodes: Vec::new(), last: None, window: None, asked: Vec::new() }
    }

    /// Gives the themes of a choice, with the tokens the page changed.
    pub fn restyle(&mut self, choice: &Choice) {
        let (mut style, mut frame) = make(choice);
        for (name, value) in &self.tokens {
            style.set_token(name, Some(*value));
            frame.set_token(name, Some(*value));
        }
        self.ui.set_host_direction(choice.rtl);
        self.ui.set_scale(choice.scale);
        self.ui.set_styles(style, frame);
    }

    /// Changes a token, or gives the theme's value back with `None`. False when
    /// the themes in use do not have it; it is kept all the same, for a theme
    /// that does.
    pub fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        self.tokens.retain(|t| t.0 != name);
        self.tokens.extend(value.map(|v| (name.to_owned(), v)));
        let known = self.ui.set_token(name, value);
        self.tell_token(name);
        known
    }

    /// Gives every token back.
    pub fn reset_tokens(&mut self) {
        for (name, _) in std::mem::take(&mut self.tokens) {
            self.ui.set_token(&name, None);
            self.tell_token(&name);
        }
    }

    /// An example with the settings of movement shows those in force: it is told when the page changes them, by an event of
    /// the root, which no example has as its own.
    fn tell_token(&mut self, name: &str) {
        if Token::parse(name).is_some_and(Token::is_motion) {
            let source = self.ui.root();
            (self.handler)(&mut self.ui, UiEvent { source, action: Action::Edit });
        }
    }

    /// The tokens of the theme of the controls and their values.
    pub fn tokens(&self) -> Vec<(String, Value)> {
        let style = &self.ui.env.style;
        let names = Token::all().map(Token::name).chain(style.own_tokens().into_iter().map(String::from));
        names.filter_map(|name| style.token(&name).map(|value| (name, value))).collect()
    }

    /// Changes the size.
    pub fn resize(&mut self, width: i32, height: i32) {
        self.size = (width, height);
        self.ui.resize(width, height);
    }

    /// Hands the events to the example.
    pub fn pump(&mut self) {
        while let Some(event) = self.ui.poll() {
            self.last = Some(event.action);
            if let (Action::Command(command), true) = (event.action, self.window == Some(event.source)) {
                self.asked.push(command);
            }
            (self.handler)(&mut self.ui, event);
        }
    }

    /// Moves what scrolled and paints what changed since the last time, by strips.
    /// The screen keeps the image: nothing of it is kept here. The answer is the
    /// rectangles painted.
    pub fn paint<P: Pixel>(&mut self, bands: &mut Bands<P>, screen: &mut impl Screen<P>) -> Vec<Rect> {
        let (mut slides, mut changed) = (Vec::new(), Vec::new());
        self.ui.take_slides(P::TILE, &mut slides, &mut changed);
        for s in &slides {
            if !screen.slide(s) {
                changed.push(s.area);
                continue;
            }
            // the corners cut below do not go along
            for b in self.corners().iter().flat_map(|c| c.2).map(|b| shape::intersect(b, s.area)).filter(|b| !shape::is_empty(*b)) {
                changed.extend([b, shape::intersect([b[0] + s.dx, b[1] + s.dy, b[2] + s.dx, b[3] + s.dy], s.area)].into_iter().filter(|r| !shape::is_empty(*r)));
            }
        }
        let back = self.ui.env.style.color(ColorRole::Window);
        bands.paint(self.size, &changed, back, |t| self.draw(t), |r, pixels, stride| screen.put(r, pixels, stride));
        changed
    }

    /// Draws all of the stage that is inside the clip, for a host that has its
    /// own way to the screen and asks the tree what changed
    /// ([`Ui::take_damage`]). The window colour is already there.
    pub fn draw(&mut self, t: &mut dyn Target) {
        self.ui.paint(t);
        self.cut_corners(t);
    }

    /// The window in the example, its rounded corners and the squares they are in, on the screen.
    fn corners(&self) -> Option<(Rect, Corners, [Rect; 4])> {
        let id = self.ui.children(self.ui.root()).first().copied().filter(|_| self.desktop)?;
        let (mut c, r) = (self.ui.get::<WindowFrame>(id)?.corners(&self.ui.env), self.ui.rect(id));
        if self.ui.is_rtl() {
            c = c.mirrored();
        }
        Some((r, c, c.squares(r)))
    }

    /// Gives the window its shape, as a compositor does: puts the desktop back
    /// outside its rounded corners.
    fn cut_corners(&self, t: &mut dyn Target) {
        let Some((r, c, blocks)) = self.corners() else { return };
        let all = [0, 0, self.size.0, self.size.1];
        for block in blocks {
            let b = shape::intersect(shape::intersect(block, all), t.clip());
            if shape::is_empty(b) {
                continue;
            }
            let len = ((b[2] - b[0]) * (b[3] - b[1])) as usize;
            let (mut cover, mut desk) = (vec![0u32; len], vec![0u32; len]);
            shape::fill_round(&mut Pixels::part(&mut cover, b, self.size), r, c, Brush::Solid(0xFF), Smoothing::Smooth);
            desktop(&mut Pixels::part(&mut desk, b, self.size), all, t.mirrored());
            for (i, (cover, desk)) in (0..).zip(cover.iter().zip(&desk)).filter(|(_, (cover, _))| **cover < 255) {
                let (x, y) = (b[0] + i % (b[2] - b[0]), b[1] + i / (b[2] - b[0]));
                t.mask(x, y, &Mask { width: 1, height: 1, stride: 1, depth: MaskDepth::A8, bits: &[255 - *cover as u8] }, *desk);
            }
        }
    }

    /// Height of the content in a width.
    pub fn natural(&mut self, width: i32) -> i32 {
        self.resize(width, 4000);
        self.ui.layout();
        let children = self.ui.children(self.ui.root()).to_vec();
        children.iter().map(|c| self.ui.rect(*c)[3]).max().unwrap_or(0) + self.ui.env.px(PAD)
    }

    /// Reads the accessibility tree.
    pub fn describe(&mut self) -> &[AccessNode] {
        self.nodes = self.ui.access();
        &self.nodes
    }
}

/// `id` is `at` or below it.
fn holds(ui: &Ui, at: NodeId, id: NodeId) -> bool {
    at == id || ui.children(at).iter().any(|c| holds(ui, *c, id))
}

/// The desktop is a picture: it stays as it is where the rest is turned over.
fn desktop(t: &mut dyn Target, r: Rect, turned: bool) {
    if turned { wallpaper(&mut Mirror { target: t, sum: r[0] + r[2] }, r) } else { wallpaper(t, r) }
}

/// Soft diagonal bands, so that a translucent frame has something behind it.
fn wallpaper(t: &mut dyn Target, r: Rect) {
    t.gradient(r, 0x003E_6C8F, 0x0086_B3A6, Axis::Vertical);
    let (w, h) = (r[2], r[3]);
    for i in 0..5 {
        let x = w * i / 4 - h / 2;
        shape::polygon16(t, &[(x * 16, h * 16), ((x + h) * 16, 0), ((x + h + 40) * 16, 0), ((x + 40) * 16, h * 16)], 0x0074_A2AC, Smoothing::Smooth);
    }
}
