// SPDX-License-Identifier: MPL-2.0

//! Surfaces that hold the app's own controls above the screen: popover and
//! navigation drawer.

use alloc::string::String;

use uui_core::*;

/// The children of a surface.
fn column(env: &Env, pad: Size) -> Flex {
    // a container takes logical pixels
    Flex::column().pad(env.style.size(pad)).gap(env.style.size(Size::Gap))
}

/// A floating surface anchored to something; its children are a column.
/// Open it with `Ui::open_layer` or `EventCx::open` and [`Popover::layer`];
/// Escape or a press outside closes it (the tree does that for light layers).
#[derive(Clone, Debug, Default)]
pub struct Popover {
    name: String,
}

impl Popover {
    /// A popover with an accessible name.
    pub fn new(name: &str) -> Popover {
        Popover { name: name.into() }
    }

    /// The layer under `r`.
    pub fn layer(r: Rect) -> Layer {
        Layer { anchor: Anchor::Below { r, match_width: false }, modal: false, light: true, takes_focus: true }
    }
}

impl Widget for Popover {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        column(cx.env, Size::CardPad).measure(cx, max)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        column(cx.env, Size::CardPad).arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let st = cx.state.only(State::ACTIVE);
        cx.common(Common::Card(CardKind::Elevated), r, st);
    }

    fn surface(&self) -> Option<Part> {
        Some(Part::Common(Common::Card(CardKind::Elevated)))
    }

    fn access(&self) -> Access {
        Access::new(Role::Dialog, &self.name)
    }
}

/// A modal side panel at the start edge; its children are a column. Escape or a
/// press on the dimmed area closes it.
#[derive(Clone, Debug, Default)]
pub struct Drawer {
    name: String,
}

impl Drawer {
    /// A drawer with an accessible name.
    pub fn new(name: &str) -> Drawer {
        Drawer { name: name.into() }
    }

    /// Its layer.
    pub fn layer() -> Layer {
        Layer { anchor: Anchor::LeftEdge, modal: true, light: true, takes_focus: true }
    }

    /// Opens it; add the content as children of the node returned.
    pub fn show(self, ui: &mut Ui) -> NodeId {
        ui.open_layer(alloc::boxed::Box::new(self), Drawer::layer(), None)
    }
}

impl Widget for Drawer {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        // a strip of the window stays visible to press on
        (cx.size(Size::SideBar).min(max.0 - cx.size(Size::Row) * 2), max.1)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        column(cx.env, Size::Gap).arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let st = cx.state.only(State::ACTIVE);
        cx.common(Common::SideBar, r, st);
    }

    fn access(&self) -> Access {
        Access { modal: true, ..Access::new(Role::Dialog, &self.name) }
    }
}
