// SPDX-License-Identifier: MPL-2.0

//! One running example.

use uui_core::shape::{self, Brush, Corners, Smoothing};
use uui_navigation::WindowFrame;
use uui_scene::Axis;
use uui_core::{AccessNode, Action, ColorRole, Env, Flex, Ui};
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
    pixels: Vec<u32>,
    size: (i32, i32),
    /// Accessibility nodes of the last [`Stage::describe`].
    pub nodes: Vec<AccessNode>,
    /// The last action, for the line below the example.
    pub last: Option<Action>,
}

impl Stage {
    /// Builds an example with a theme.
    pub fn new(example: &Example, choice: &Choice, width: i32, height: i32) -> Stage {
        let (style, frame) = make(choice);
        let env = Env::new(style, frame, Box::new(WebText::default()));
        // A window sits on a desktop; everything else, on the window colour.
        let pad = if example.desktop { 20 } else { PAD };
        let mut ui = Ui::new(env, Flex::column().pad(pad).gap(12));
        let root = ui.root();
        let handler = (example.build)(&mut ui, root);
        ui.resize(width, height);
        Stage { ui, handler, desktop: example.desktop, pixels: Vec::new(), size: (width, height), nodes: Vec::new(), last: None }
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

    /// Paints everything; the answer is in the byte order of a canvas.
    pub fn paint(&mut self) -> &[u32] {
        let (w, h) = self.size;
        self.pixels.resize((w * h) as usize, 0);
        let mut target = Pixels::new(&mut self.pixels, w, h);
        if self.desktop {
            wallpaper(&mut target, [0, 0, w, h]);
        } else {
            let color = self.ui.env.style.color(ColorRole::Window);
            uui_core::Target::fill(&mut target, [0, 0, w, h], color);
        }
        self.ui.paint(&mut target);
        self.cut_corners();
        for p in &mut self.pixels {
            *p = 0xFF00_0000 | (*p & 0xFF) << 16 | (*p & 0xFF00) | (*p >> 16 & 0xFF);
        }
        &self.pixels
    }

    /// Gives the window its shape, as a compositor does: puts the desktop back
    /// outside its rounded corners.
    fn cut_corners(&mut self) {
        let Some(id) = self.ui.children(self.ui.root()).first().copied().filter(|_| self.desktop) else { return };
        let Some(window) = self.ui.get::<WindowFrame>(id) else { return };
        let (corners, r) = (window.corners(&self.ui.env), self.ui.rect(id));
        if corners == Corners::NONE {
            return;
        }
        let (w, h) = self.size;
        let mut desktop = vec![0; self.pixels.len()];
        wallpaper(&mut Pixels::new(&mut desktop, w, h), [0, 0, w, h]);
        let mut cover = vec![0; self.pixels.len()];
        shape::fill_round(&mut Pixels::new(&mut cover, w, h), r, corners, Brush::Solid(0xFF), Smoothing::Smooth);
        for y in r[1].max(0)..r[3].min(h) {
            for x in r[0].max(0)..r[2].min(w) {
                let i = (y * w + x) as usize;
                self.pixels[i] = shape::mix(desktop[i], self.pixels[i], cover[i] as u8);
            }
        }
    }

    /// Height of the content in a width.
    pub fn natural(&mut self, width: i32) -> i32 {
        self.resize(width, 4000);
        self.ui.layout();
        let children = self.ui.children(self.ui.root()).to_vec();
        children.iter().map(|c| self.ui.rect(*c)[3]).max().unwrap_or(0) + PAD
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
