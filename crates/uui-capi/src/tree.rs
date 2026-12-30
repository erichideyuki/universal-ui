// SPDX-License-Identifier: MPL-2.0

//! The tree of a surface, with its components by number.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use uui_core::{AccessAction, Action, Arrange, ColorRole, Direction, Env, Extent, Measure, Motion, NodeId, Rect, Rgb, Scale, UNBOUNDED, Ui, Value, Widget};
use uui_platform_win32::Content;

use crate::kinds::{self, Entry, KINDS};
use crate::props::*;
use crate::{Code, items, text, themes};

/// What happened, as the interface tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Told {
    pub component: u32,
    pub kind: u32,
    pub value: i32,
}

pub type Queue = Rc<RefCell<VecDeque<Told>>>;

struct Part {
    node: NodeId,
    kind: &'static Entry,
    props: Props,
    /// Components it is in.
    depth: usize,
}

/// The root: its components, one over the other, inside a margin where the
/// focus ring and the shadow of what fills the window can be painted.
struct Root(i32);

impl Widget for Root {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let around = 2 * cx.px(self.0);
        let less = |v: i32| if v >= UNBOUNDED { v } else { (v - around).max(0) };
        let sizes = cx.children().into_iter().map(|c| cx.child(c, (less(max.0), less(max.1)))).collect::<Vec<_>>();
        let (w, h) = sizes.into_iter().fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        (w + around, h + around)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let by = cx.px(self.0);
        for c in cx.children() {
            cx.place(c, [r[0] + by, r[1] + by, r[2] - by, r[3] - by]);
        }
    }
}

pub struct Tree {
    ui: Ui,
    parts: BTreeMap<u32, Part>,
    next: u32,
    pub told: Queue,
    /// Those of the surface; a theme is put in use when the tree is.
    theme: usize,
    dark: bool,
    accent: Option<Rgb>,
    tokens: Vec<(String, Value)>,
    restyle: bool,
    /// The component fills its window, and a shadow has no room.
    tight: bool,
    back: Option<Rgb>,
    inset: i32,
    direction: i32,
}

const SHADOW: &str = "uui.effect.shadow";

impl Tree {
    pub fn new() -> Tree {
        let style = || themes::make(themes::DEFAULT, false, None);
        let ui = Ui::new(Env::new(style(), style(), Box::new(text::Shared::new())), Root(0));
        Tree {
            ui,
            parts: BTreeMap::new(),
            next: 1,
            told: Queue::default(),
            theme: themes::DEFAULT,
            dark: false,
            accent: None,
            tokens: Vec::new(),
            restyle: false,
            tight: false,
            back: None,
            inset: 0,
            direction: 2,
        }
    }

    /// The surface is one component that fills it, in the place of a control of Windows: what is left of a shadow would be a
    /// stain in the corners. A theme draws a line in its place.
    pub fn fill(&mut self) {
        (self.tight, self.restyle) = (true, true);
    }

    fn ready(&mut self) -> &mut Ui {
        if std::mem::take(&mut self.restyle) {
            let make = || {
                let mut style = themes::make(self.theme, self.dark, self.accent);
                if self.tight {
                    style.set_token(SHADOW, Some(Value::Number(0)));
                }
                for (name, value) in &self.tokens {
                    style.set_token(name, Some(*value));
                }
                style
            };
            self.ui.set_styles(make(), make());
        }
        &mut self.ui
    }

    fn part(&mut self, component: u32) -> Result<&mut Part, Code> {
        self.parts.get_mut(&component).ok_or(Code::Component)
    }

    pub fn node(&mut self, component: u32) -> Result<NodeId, Code> {
        if component == 0 { Ok(self.ui.root()) } else { Ok(self.part(component)?.node) }
    }

    pub fn create(&mut self, parent: u32, kind: u32) -> Result<u32, Code> {
        let at = self.node(parent)?;
        let kind = KINDS.iter().find(|k| k.id == kind).ok_or(Code::Argument)?;
        let depth = self.parts.get(&parent).map_or(1, |p| p.depth + 1);
        if depth > items::DEEPEST {
            return Err(Code::Argument);
        }
        let props = Props::default();
        let node = (kind.add)(self.ready(), at, &props);
        let id = self.next;
        self.next += 1;
        self.parts.insert(id, Part { node, kind, props, depth });
        Ok(id)
    }

    pub fn destroy(&mut self, component: u32) -> Result<(), Code> {
        let node = self.part(component)?.node;
        self.ui.remove(node);
        // and those that were in it: a removed node has no parent to be found by
        let gone: Vec<u32> = self.parts.iter().filter(|(_, p)| !holds(&self.ui, self.ui.root(), p.node)).map(|(id, _)| *id).collect();
        for id in gone {
            self.parts.remove(&id);
        }
        Ok(())
    }

    pub fn set_text(&mut self, component: u32, prop: u32, text: &str) -> Result<(), Code> {
        if !known(prop) {
            return Err(Code::Property);
        }
        if component == 0 {
            if prop != THEME {
                return Err(Code::Property);
            }
            let theme = themes::find(text).ok_or(Code::Argument)?;
            self.restyle |= theme != self.theme;
            self.theme = theme;
            return Ok(());
        }
        self.ready();
        let part = self.parts.get_mut(&component).ok_or(Code::Component)?;
        if prop == ITEMS && part.kind.levels && items::depth(text) > items::DEEPEST {
            return Err(Code::Argument);
        }
        (part.kind.read)(&self.ui, part.node, &mut part.props);
        if part.props.text(prop) != text {
            part.props.set_text(prop, text);
            (part.kind.put)(&mut self.ui, part.node, prop, &part.props);
        }
        Ok(())
    }

    pub fn text(&mut self, component: u32, prop: u32) -> Result<String, Code> {
        if component == 0 {
            return if prop == THEME { Ok(themes::THEMES[self.theme].0.into()) } else { Err(Code::Property) };
        }
        let part = self.parts.get_mut(&component).ok_or(Code::Component)?;
        (part.kind.read)(&self.ui, part.node, &mut part.props);
        if known(prop) { Ok(part.props.text(prop).into()) } else { Err(Code::Property) }
    }

    /// The properties of the surface; the scale is of the window.
    fn set_own(&mut self, prop: u32, value: i32) -> Result<(), Code> {
        let color = u32::try_from(value).ok();
        match prop {
            DARK => {
                self.restyle |= self.dark != (value != 0);
                self.dark = value != 0;
            }
            ACCENT => {
                self.restyle |= self.accent != color;
                self.accent = color;
            }
            BACKGROUND => {
                if self.back != color {
                    self.back = color;
                    self.ui.relayout();
                }
            }
            INSET => {
                let root = self.ui.root();
                if value != self.inset
                    && let Some(w) = self.ui.get_mut::<Root>(root)
                {
                    w.0 = value.max(0);
                    self.inset = value;
                }
            }
            ACTIVE => {
                if self.ui.env.active != (value != 0) {
                    self.ui.activate(value != 0);
                }
            }
            MOTION => self.ui.set_motion(match value {
                0 => Motion::Off,
                1 => Motion::On,
                _ => Motion::Auto,
            }),
            DIRECTION => {
                self.direction = if (0..2).contains(&value) { value } else { 2 };
                self.ui.set_direction(match value {
                    0 => Direction::Ltr,
                    1 => Direction::Rtl,
                    _ => Direction::Auto,
                });
            }
            _ => return Err(Code::Property),
        }
        Ok(())
    }

    pub fn set_int(&mut self, component: u32, prop: u32, value: i32) -> Result<(), Code> {
        if !known(prop) {
            return Err(Code::Property);
        }
        if component == 0 {
            return self.set_own(prop, value);
        }
        self.ready();
        let part = self.parts.get_mut(&component).ok_or(Code::Component)?;
        let node = part.node;
        match prop {
            ENABLED => self.ui.set_enabled(node, value != 0),
            VISIBLE => self.ui.set_visible(node, value != 0),
            GROW => self.ui.set_grow(node, value.clamp(0, i32::from(u16::MAX)) as u16),
            FOCUSED => {
                if value != 0 {
                    self.ui.focus_on(Some(node));
                }
                return Ok(());
            }
            _ => {
                (part.kind.read)(&self.ui, node, &mut part.props);
                if part.props.int(prop) != Some(value) {
                    part.props.set_int(prop, value);
                    (part.kind.put)(&mut self.ui, node, prop, &part.props);
                    (part.kind.read)(&self.ui, node, &mut part.props);
                }
                // a list or a menu opens as when the user asks for it
                if prop == OPEN && part.props.int(OPEN) != Some(i32::from(value != 0)) {
                    self.ui.access_do(node, None, if value != 0 { AccessAction::Expand } else { AccessAction::Collapse });
                }
                return Ok(());
            }
        }
        part.props.set_int(prop, value);
        Ok(())
    }

    pub fn int(&mut self, component: u32, prop: u32) -> Result<i32, Code> {
        if component == 0 {
            let color = |c: Option<Rgb>| c.map_or(-1, u32::cast_signed);
            return Ok(match prop {
                DARK => self.dark.into(),
                ACCENT => color(self.accent),
                BACKGROUND => color(self.back),
                INSET => self.inset,
                ACTIVE => self.ui.env.active.into(),
                MOTION => match self.ui.env.motion() {
                    Motion::Off => 0,
                    Motion::On => 1,
                    Motion::Auto => 2,
                },
                DIRECTION => self.direction,
                POPUP_OPEN => (self.ui.layer_count() > 0).into(),
                _ => return Err(Code::Property),
            });
        }
        let part = self.parts.get_mut(&component).ok_or(Code::Component)?;
        (part.kind.read)(&self.ui, part.node, &mut part.props);
        if prop == FOCUSED {
            return Ok((self.ui.focus() == Some(part.node)).into());
        }
        if known(prop) { Ok(part.props.int(prop).unwrap_or(i32::from(matches!(prop, ENABLED | VISIBLE)))) } else { Err(Code::Property) }
    }

    pub fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        self.tokens.retain(|t| t.0 != name);
        self.tokens.extend(value.map(|v| (name.to_owned(), v)));
        self.ready().set_token(name, value)
    }

    pub fn measure(&mut self, component: u32, max: Extent) -> Result<Extent, Code> {
        let node = self.node(component)?;
        Ok(self.ready().measure(node, max))
    }

    pub fn rect(&mut self, component: u32) -> Result<Rect, Code> {
        let node = self.node(component)?;
        let ui = self.ready();
        ui.layout();
        Ok(ui.rect(node))
    }

    pub fn color(&mut self, role: usize) -> Result<Rgb, Code> {
        let role = *ColorRole::ALL.get(role).ok_or(Code::Argument)?;
        Ok(self.ready().env.style.color(role))
    }

    pub fn menu(&mut self, items: &str, name: &str, x: i32, y: i32) -> Result<(), Code> {
        if items::depth(items) > items::DEEPEST {
            return Err(Code::Argument);
        }
        kinds::context_menu(self.ready(), items, name, x, y);
        Ok(())
    }
}

fn holds(ui: &Ui, at: NodeId, id: NodeId) -> bool {
    at == id || ui.children(at).iter().any(|c| holds(ui, *c, id))
}

impl Content for Tree {
    fn ui(&mut self) -> &mut Ui {
        self.ready()
    }

    fn pump(&mut self) {
        while let Some(event) = self.ui.poll() {
            let (kind, value) = match event.action {
                Action::Click => (1, 0),
                Action::Toggle(on) => (2, on.into()),
                Action::Value(v) => (3, v),
                Action::Select(i) => (4, i32::try_from(i).unwrap_or(-1)),
                Action::Edit => (5, 0),
                Action::Open(on) => (6, on.into()),
                Action::Command(n) => (7, n.cast_signed()),
                Action::Dismiss => (8, 0),
                Action::Moved => (9, 0),
                Action::DoubleClick(i) => (10, i32::try_from(i).unwrap_or(-1)),
                Action::Menu { item, .. } => (11, item.and_then(|i| i32::try_from(i).ok()).unwrap_or(-1)),
                _ => continue,
            };
            // a menu at a point belongs to nobody: it is of the surface
            let component = self.parts.iter().find(|(_, p)| p.node == event.source).map_or(0, |(id, _)| *id);
            self.told.borrow_mut().push_back(Told { component, kind, value });
        }
    }

    fn rescale(&mut self, scale: Scale) {
        self.ready().set_scale(scale);
    }

    fn background(&mut self) -> Rgb {
        self.back.unwrap_or_else(|| self.ready().env.style.color(ColorRole::Window))
    }
}
