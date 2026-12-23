// SPDX-License-Identifier: MPL-2.0

//! A card: a surface around its children, which may be pressed as a whole.

use alloc::string::String;

use uui_controls::items::press;
use uui_core::{
    Access, Action, Arrange, CardKind, Common, Cursor, Env, Event, EventCx, Extent, Flex, Measure, NodeId, Paint, Rect, Role, Size, Widget,
};

/// A surface with its children in a column.
#[derive(Clone, Debug, Default)]
pub struct Card {
    kind: CardKind,
    /// Its name; a clickable card is a button with it.
    name: String,
    clickable: bool,
    focused: bool,
    pad: Option<i32>,
    gap: Option<i32>,
}

impl Card {
    /// A card of this kind.
    pub fn new(kind: CardKind) -> Card {
        Card { kind, ..Card::default() }
    }

    /// Names the card for assistive technology.
    pub fn name(mut self, name: &str) -> Card {
        self.name = name.into();
        self
    }

    /// Pressing anywhere that no child uses emits [`Action::Click`].
    pub fn clickable(mut self, name: &str) -> Card {
        self.clickable = true;
        self.name(name)
    }

    /// Space inside the border, in logical pixels; `Size::CardPad` by default.
    pub fn pad(mut self, pad: i32) -> Card {
        self.pad = Some(pad);
        self
    }

    /// Space between children, in logical pixels; `Size::Gap` by default.
    pub fn gap(mut self, gap: i32) -> Card {
        self.gap = Some(gap);
        self
    }

    fn column(&self, env: &Env) -> Flex {
        // a `Flex` takes logical pixels, and converts them
        let size = |s| env.style.size(s);
        Flex::column().pad(self.pad.unwrap_or_else(|| size(Size::CardPad))).gap(self.gap.unwrap_or_else(|| size(Size::Gap)))
    }
}

impl Widget for Card {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.column(cx.env).measure(cx, max)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.column(cx.env).arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let state = if self.clickable { cx.state } else { cx.state.at_rest() };
        cx.common(Common::Card(self.kind), cx.rect, state);
    }

    fn card_under(&self, _: &Env, _: Rect, _: NodeId) -> bool {
        true
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if !self.clickable {
            return false;
        }
        if let Event::Focus(on) = event {
            self.focused = on;
        }
        // keys that a child did not use pass through here and are not ours
        if matches!(event, Event::Key(..)) && !self.focused {
            return false;
        }
        let Some(activate) = press(cx, event) else { return false };
        if activate {
            cx.emit(Action::Click);
        }
        true
    }

    fn focusable(&self) -> bool {
        self.clickable
    }

    fn cursor(&self, _: Rect, _: i32, _: i32) -> Cursor {
        if self.clickable { Cursor::Hand } else { Cursor::Arrow }
    }

    fn access(&self) -> Access {
        let role = match () {
            () if self.clickable => Role::Button,
            () if self.name.is_empty() => Role::None,
            () => Role::Group,
        };
        Access::new(role, &self.name)
    }
}
