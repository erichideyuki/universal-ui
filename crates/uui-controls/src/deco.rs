// SPDX-License-Identifier: MPL-2.0

//! Badge, divider and initials avatar: nothing to operate.

use alloc::string::String;

use uui_core::{Access, Align, Common, Extent, IconButtonKind, Live, Measure, Paint, Role, Size, State, TextRole, Widget, fit, shape};

/// A small mark with a count or a short word, or a dot.
#[derive(Clone, Debug, Default)]
pub struct Badge {
    text: String,
    name: String,
}

impl Badge {
    /// A badge with a text.
    pub fn new(text: &str) -> Badge {
        Badge { text: text.into(), name: String::new() }
    }

    /// A dot; `name` says what it means.
    pub fn dot(name: &str) -> Badge {
        Badge { text: String::new(), name: name.into() }
    }

    /// What a screen reader says in place of the text alone: `{}` is where the
    /// text goes, as in `{} unread messages`.
    pub fn name(mut self, name: &str) -> Badge {
        self.name = name.into();
        self
    }

    /// The text; empty for a dot.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.into();
    }

    /// The size it is drawn at.
    pub fn extent(&self, env: &mut uui_core::Env) -> Extent {
        if self.text.is_empty() {
            let side = env.size(Size::Gap);
            return (side, side);
        }
        let height = env.line(TextRole::Small);
        let pad = env.size(Size::Gap);
        ((env.width(TextRole::Small, &self.text) + pad).max(height), height)
    }
}

impl Widget for Badge {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let (w, h) = self.extent(cx.env);
        if !self.text.is_empty() {
            return (w, h);
        }
        // a dot takes the line of the text beside it, and is in its middle
        let line = cx.env.line(TextRole::Small).max(h);
        (fit(line, w * 16), line)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (mut w, mut h) = self.extent(cx.env);
        if self.text.is_empty() {
            w = fit(cx.rect[3] - cx.rect[1], w * 16);
            h = w;
        }
        let r = shape::centred(cx.rect, w, h);
        cx.common(Common::Badge, r, cx.state);
        if !self.text.is_empty() {
            cx.label_text(TextRole::Small, Common::Badge, cx.state, &self.text, r, Align::Centre);
        }
    }

    fn access(&self) -> Access {
        let name = if self.name.is_empty() { self.text.clone() } else { self.name.replace("{}", &self.text) };
        let role = if name.is_empty() { Role::None } else { Role::Status };
        Access { live: Some(Live::Polite), ..Access::new(role, &name) }
    }
}

/// A line between contents. The theme receives a rectangle wider than tall for
/// a horizontal line, taller than wide for a vertical one.
#[derive(Clone, Copy, Debug, Default)]
pub struct Divider {
    vertical: bool,
}

impl Divider {
    /// A horizontal line, for a column that stretches its children.
    pub fn new() -> Divider {
        Divider { vertical: false }
    }

    /// A vertical line, for a row.
    pub fn vertical() -> Divider {
        Divider { vertical: true }
    }
}

impl Widget for Divider {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let thick = cx.size(Size::MenuSeparator);
        // a row centres its children, so a vertical line needs a length of its own
        if self.vertical { (thick, cx.size(Size::Button).min(max.1)) } else { (0, thick) }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        cx.common(Common::Divider, cx.rect, State::NONE);
    }

    fn access(&self) -> Access {
        Access::new(Role::Separator, "")
    }
}

/// A person or a thing shown by its initials.
#[derive(Clone, Debug)]
pub struct Avatar {
    name: String,
    side: Option<i32>,
}

impl Avatar {
    /// Initials of the first and last word of `name`.
    pub fn new(name: &str) -> Avatar {
        Avatar { name: name.into(), side: None }
    }

    /// Diameter in logical pixels; an icon button's side by default.
    pub fn side(mut self, side: i32) -> Avatar {
        self.side = Some(side);
        self
    }

    /// The letters shown.
    pub fn initials(&self) -> String {
        let mut words = self.name.split_whitespace();
        let first = words.next().and_then(|w| w.chars().next());
        let last = words.next_back().and_then(|w| w.chars().next());
        // Arabic letters would join
        let apart = last.filter(|_| matches!(first, Some('\u{600}'..='\u{8FF}'))).map(|_| '\u{200C}');
        first.into_iter().chain(apart).chain(last).flat_map(char::to_uppercase).collect()
    }
}

impl Widget for Avatar {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let side = self.side.map_or_else(|| cx.size(Size::IconButton), |s| cx.px(s));
        (side, side)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        // there is no avatar part: the tonal icon button is the soft round surface of a theme
        let part = Common::IconButton(IconButtonKind::Tonal);
        let r = shape::square(cx.rect, i32::MAX);
        let state = cx.state.without(State::HOT.with(State::PUSHED));
        cx.common(part, r, state);
        cx.label_text(TextRole::Strong, part, state, &self.initials(), r, Align::Centre);
    }

    fn access(&self) -> Access {
        Access::new(Role::Image, &self.name)
    }
}
