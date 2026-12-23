// SPDX-License-Identifier: MPL-2.0

//! One running example.

use uui_core::shape::{self, Brush, Smoothing};
use uui_navigation::WindowFrame;
use uui_scene::Axis;
use uui_core::{AccessNode, Action, ColorRole, Env, Flex, Rect, Target, Token, Ui, Value};
use uui_render_soft::Pixels;
use uui_text_web::WebText;

use crate::examples::{Example, Handler};
use crate::themes::{Choice, make};

/// Space around the components of an example.
const PAD: i32 = 16;

/// A running example.
pub struct Stage {
    /// Its tree.
    pub ui: Ui,
    handler: Handler,
    desktop: bool,
    /// The last image, `0x00RRGGBB`, and the same for the canvas.
    pixels: Vec<u32>,
    canvas: Vec<u32>,
    /// The desktop behind a window.
    desk: Vec<u32>,
    changed: Vec<Rect>,
    size: (i32, i32),
    /// The tokens the page changed, by name.
    tokens: Vec<(String, Value)>,
    /// Accessibility nodes of the last [`Stage::describe`].
    pub nodes: Vec<AccessNode>,
    /// The last action, for the line below the example.
    pub last: Option<Action>,
}

impl Stage {
    /// Builds an example with a theme. The size is in the pixels of the display.
    pub fn new(example: &Example, choice: &Choice, width: i32, height: i32) -> Stage {
        let (style, frame) = make(choice);
        let env = Env::new(style, frame, Box::new(WebText::default()));
        // A window sits on a desktop; everything else, on the window colour.
        let pad = if example.desktop { 20 } else { PAD };
        let mut ui = Ui::new(env, Flex::column().pad(pad).gap(12));
        let root = ui.root();
        let handler = (example.build)(&mut ui, root);
        ui.set_scale(choice.scale);
        ui.resize(width, height);
        Stage { ui, handler, desktop: example.desktop, pixels: Vec::new(), canvas: Vec::new(), desk: Vec::new(), changed: Vec::new(), size: (width, height), tokens: Vec::new(), nodes: Vec::new(), last: None }
    }

    /// Gives the themes of a choice, with the tokens the page changed.
    pub fn restyle(&mut self, choice: &Choice) {
        let (mut style, mut frame) = make(choice);
        for (name, value) in &self.tokens {
            style.set_token(name, Some(*value));
            frame.set_token(name, Some(*value));
        }
        self.ui.set_scale(choice.scale);
        self.ui.set_styles(style, frame);
    }

    /// Changes a token, or gives the theme's value back with `None`. False when
    /// the themes in use do not have it; it is kept all the same, for a theme
    /// that does.
    pub fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        self.tokens.retain(|t| t.0 != name);
        self.tokens.extend(value.map(|v| (name.to_owned(), v)));
        self.ui.set_token(name, value)
    }

    /// Gives every token back.
    pub fn reset_tokens(&mut self) {
        for (name, _) in std::mem::take(&mut self.tokens) {
            self.ui.set_token(&name, None);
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
            (self.handler)(&mut self.ui, event);
        }
    }

    /// Paints again what changed since the last time. The image is in the byte
    /// order of a canvas; the answer is the rectangles painted.
    pub fn paint(&mut self) -> &[Rect] {
        let (w, h) = self.size;
        let len = (w * h) as usize;
        self.changed = self.ui.take_damage();
        if self.canvas.len() != len {
            self.canvas = vec![0; len];
            self.pixels = vec![0; len];
            self.changed = vec![[0, 0, w, h]];
            self.desk = Vec::new();
            if self.desktop {
                self.desk = vec![0; len];
                wallpaper(&mut Pixels::new(&mut self.desk, w, h), [0, 0, w, h]);
            }
        }
        for r in self.changed.clone() {
            let rows = (r[1]..r[3]).map(|y| (y * w + r[0]) as usize..(y * w + r[2]) as usize);
            if self.desktop {
                rows.clone().for_each(|row| self.pixels[row.clone()].copy_from_slice(&self.desk[row]));
            }
            let mut target = Pixels::new(&mut self.pixels, w, h);
            target.set_clip(r);
            if !self.desktop {
                target.fill(r, self.ui.env.style.color(ColorRole::Window));
            }
            self.ui.paint(&mut target);
            self.cut_corners(r);
            for row in rows {
                for (to, p) in self.canvas[row.clone()].iter_mut().zip(&self.pixels[row]) {
                    *to = 0xFF00_0000 | (*p & 0xFF) << 16 | (*p & 0xFF00) | (*p >> 16 & 0xFF);
                }
            }
        }
        &self.changed
    }

    /// The image, `width * height` pixels.
    pub fn image(&self) -> &[u32] {
        &self.canvas
    }

    /// Gives the window its shape, as a compositor does: puts the desktop back
    /// outside its rounded corners, inside `clip`.
    fn cut_corners(&mut self, clip: Rect) {
        let Some(id) = self.ui.children(self.ui.root()).first().copied().filter(|_| self.desktop) else { return };
        let Some(window) = self.ui.get::<WindowFrame>(id) else { return };
        let (c, r) = (window.corners(&self.ui.env), self.ui.rect(id));
        let (w, _) = self.size;
        let blocks = [
            [r[0], r[1], r[0] + c.tl, r[1] + c.tl],
            [r[2] - c.tr, r[1], r[2], r[1] + c.tr],
            [r[2] - c.br, r[3] - c.br, r[2], r[3]],
            [r[0], r[3] - c.bl, r[0] + c.bl, r[3]],
        ];
        for block in blocks {
            let b = shape::intersect(block, clip);
            if shape::is_empty(b) {
                continue;
            }
            let side = b[2] - b[0];
            let mut cover = vec![0; (side * (b[3] - b[1])) as usize];
            let at = [r[0] - b[0], r[1] - b[1], r[2] - b[0], r[3] - b[1]];
            shape::fill_round(&mut Pixels::new(&mut cover, side, b[3] - b[1]), at, c, Brush::Solid(0xFF), Smoothing::Smooth);
            for y in b[1]..b[3] {
                for x in b[0]..b[2] {
                    let i = (y * w + x) as usize;
                    let cover = cover[((y - b[1]) * side + x - b[0]) as usize];
                    self.pixels[i] = shape::mix(self.desk[i], self.pixels[i], cover as u8);
                }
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

/// Soft diagonal bands, so that a translucent frame has something behind it.
fn wallpaper(t: &mut dyn uui_core::Target, r: uui_core::Rect) {
    t.gradient(r, 0x003E_6C8F, 0x0086_B3A6, Axis::Vertical);
    let (w, h) = (r[2], r[3]);
    for i in 0..5 {
        let x = w * i / 4 - h / 2;
        shape::polygon16(t, &[(x * 16, h * 16), ((x + h) * 16, 0), ((x + h + 40) * 16, 0), ((x + 40) * 16, h * 16)], 0x0074_A2AC, Smoothing::Smooth);
    }
}
