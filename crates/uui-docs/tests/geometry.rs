// SPDX-License-Identifier: MPL-2.0

//! Every example in every theme at every scale: a label is inside its control
//! and whole, and two controls side by side do not cover each other.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::shape::{intersect, is_empty};
use uui_core::{Env, Flex, Rect, Rgb, Role, Scale, Target, Ui};
use uui_docs::{Choice, EXAMPLES, THEMES, make};
use uui_scene::{Axis, Image, Mask, Pattern8};
use uui_testkit::BlockText;
use uui_testkit::marks::SCALES;
use uui_text::{FontId, FontMetrics, FontSpec, Text, TextEngine};

/// A label painted: its capitals and its text.
type Labels = Rc<RefCell<Vec<(Rect, String)>>>;

/// Notes where each label goes.
struct Notes {
    text: BlockText,
    labels: Labels,
}

impl TextEngine for Notes {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        self.text.open(spec)
    }
    fn close(&mut self, font: FontId) {
        self.text.close(font);
    }
    fn metrics(&self, font: FontId) -> FontMetrics {
        self.text.metrics(font)
    }
    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]) {
        self.text.advances(font, text, out);
    }
    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, _: Option<&[i32]>, _: Rgb) {
        let (Text::Utf8(s), m) = (text, self.text.metrics(font)) else { return };
        let r = [x, baseline - m.cap64 / 64, x + s.chars().count() as i32 * m.average_width, baseline];
        // what a scrolling list cuts is not a mistake of its labels
        if intersect(r, t.clip()) == r {
            self.labels.borrow_mut().push((r, s.into()));
        }
    }
}

/// A target with no pixels.
struct Nowhere {
    size: (i32, i32),
    clip: Rect,
}

impl Target for Nowhere {
    fn bounds(&self) -> Rect {
        [0, 0, self.size.0, self.size.1]
    }
    fn clip(&self) -> Rect {
        self.clip
    }
    fn set_clip(&mut self, clip: Rect) {
        self.clip = intersect(clip, self.bounds());
    }
    fn fill(&mut self, _: Rect, _: Rgb) {}
    fn pattern(&mut self, _: Rect, _: &Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {}
    fn invert(&mut self, _: Rect) {}
    fn mask(&mut self, _: i32, _: i32, _: &Mask<'_>, _: Rgb) {}
    fn image(&mut self, _: i32, _: i32, _: &Image<'_>) {}
    fn gradient(&mut self, _: Rect, _: Rgb, _: Rgb, _: Axis) {}
}

fn holds(r: Rect, inner: Rect) -> bool {
    r[0] <= inner[0] && r[1] <= inner[1] && inner[2] <= r[2] && inner[3] <= r[3]
}

fn check(example: usize, style: usize, scale: Scale, failures: &mut Vec<String>) {
    let (example, theme) = (&EXAMPLES[example], &THEMES[style]);
    let (style, frame) = make(&Choice { style, frame: style, scale, ..Choice::default() });
    let labels = Labels::default();
    let text = Notes { text: BlockText::default(), labels: labels.clone() };
    let mut ui = Ui::new(Env::new(style, frame, Box::new(text)), Flex::column().pad(16).gap(12));
    let root = ui.root();
    let _handler = (example.build)(&mut ui, root);
    ui.set_scale(scale);
    let size = (scale.px(example.size.0), scale.px(example.size.1.max(600)));
    ui.resize(size.0, size.1);
    let mut fail = |what: String| failures.push(format!("{} {} {}/65536: {what}", theme.id, example.id, scale.raw()));

    let nodes = ui.access();
    // the last node at each depth is the parent of what comes after it
    let mut path: Vec<usize> = Vec::new();
    let mut parents = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        path.truncate(n.depth);
        parents.push(path.last().copied());
        path.push(i);
        for j in (0..i).filter(|j| parents[*j] == parents[i]) {
            // what is inside a button is told after it, not below it
            let inside = nodes[j].access.role == Role::Button && holds(nodes[j].rect, n.rect);
            // the pointer takes the line between two sides from over them
            let line = [i, j].iter().any(|k| nodes[*k].access.role == Role::Separator && nodes[*k].access.range.is_some());
            if !inside && !line && !is_empty(intersect(nodes[j].rect, n.rect)) {
                fail(format!("{:?} {:?} covers {:?} {:?}", n.access.name, n.rect, nodes[j].access.name, nodes[j].rect));
            }
        }
    }
    ui.paint(&mut Nowhere { size, clip: [0, 0, size.0, size.1] });
    for (r, text) in labels.borrow().iter() {
        // the innermost one around its middle
        let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        let Some(n) = nodes.iter().rfind(|n| uui_core::shape::contains(n.rect, x, y)) else { continue };
        if !holds(n.rect, *r) {
            fail(format!("label {text:?} {r:?} leaves {:?} {:?}", n.access.name, n.rect));
        }
        // the second line of a row may be longer than the list is wide
        if text.ends_with('…') && n.access.role != Role::ListItem && !n.access.name.contains(text.as_str()) {
            fail(format!("no room for {:?} in {:?}", n.access.name, n.rect));
        }
    }
}

#[test]
fn labels_stay_in_their_controls_and_controls_apart() {
    let mut failures = Vec::new();
    for example in 0..EXAMPLES.len() {
        for style in 0..THEMES.len() {
            for scale in SCALES {
                check(example, style, scale, &mut failures);
            }
        }
    }
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

/// The spin buttons of a sunken field are inside its border: the end of a number field is the end of a text field.
#[test]
fn spin_buttons_leave_the_border_whole() {
    let end = |scale: Scale, build: fn(&mut Ui) -> uui_core::NodeId| {
        let style = THEMES.iter().position(|t| t.id == "w9x").unwrap();
        let (style, frame) = make(&Choice { style, frame: style, scale, ..Choice::default() });
        let mut ui = Ui::new(Env::new(style, frame, Box::new(BlockText::default())), Flex::column());
        let id = build(&mut ui);
        ui.set_scale(scale);
        ui.resize(scale.px(200), scale.px(60));
        ui.layout();
        let (r, line) = (ui.rect(id), scale.stroke(1));
        let shot = uui_testkit::shot_ui(&mut ui, (scale.px(200), scale.px(60)));
        (r[1]..r[3]).flat_map(|y| (r[2] - 2 * line..r[2]).map(move |x| (x, y))).map(|(x, y)| shot.at(x, y)).collect::<Vec<_>>()
    };
    for scale in SCALES {
        let number = end(scale, |ui| ui.add(ui.root(), uui_inputs::NumberField::new("", 0, 9)));
        let text = end(scale, |ui| ui.add(ui.root(), uui_inputs::TextField::new("")));
        assert!(number == text, "{scale:?}");
    }
}
