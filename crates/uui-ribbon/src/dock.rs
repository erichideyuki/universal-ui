// SPDX-License-Identifier: MPL-2.0

//! What is behind the docked toolbars, the line of a drop, the room of the content of the app and that of a screen.

use alloc::rc::Rc;

use uui_controls::paint_mark_line;
use uui_core::*;
use uui_overlays::MenuPopup;

use crate::model::{Cover, Opening};
use crate::ribbon::{Shared, moved};
use crate::tools::Host;

pub(crate) struct Dock {
    shared: Rc<Shared>,
    side: DockSide,
    host: Host,
}

impl Dock {
    pub fn new(shared: Rc<Shared>, side: DockSide) -> Dock {
        Dock { shared, side, host: Host::default() }
    }
}

impl Widget for Dock {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (0, 0)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let back = cx.color(ColorRole::Window);
        cx.target.fill(r, back);
        let still = cx.state.at_rest();
        cx.in_clips(&[r], |cx| cx.common(Common::ToolDock { side: self.side }, r, still));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { x, y, button: Button::Secondary, .. } => {
                self.shared.open_bars_menu(cx, MenuPopup::layer_at(x, y), None);
                true
            }
            Event::Layer(action) => {
                self.host.layer(&self.shared, cx, &Default::default(), action);
                true
            }
            _ => false,
        }
    }
}

pub(crate) struct Line {
    shared: Rc<Shared>,
}

impl Line {
    pub fn new(shared: Rc<Shared>) -> Line {
        Line { shared }
    }
}

impl Widget for Line {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (0, 0)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        if self.shared.geo.borrow().band {
            // a side that would open: its outline
            let t = cx.px(2);
            for side in [[r[0], r[1], r[2], r[1] + t], [r[0], r[3] - t, r[2], r[3]], [r[0], r[1] + t, r[0] + t, r[3] - t], [r[2] - t, r[1] + t, r[2], r[3] - t]] {
                paint_mark_line(cx, side);
            }
        } else {
            paint_mark_line(cx, r);
        }
    }
}

/// Where the document of the app goes.
pub(crate) struct Content {
    /// Nothing is painted here: the document is below the whole ribbon.
    pub open: bool,
}

impl Widget for Content {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        cx.children().into_iter().map(|c| cx.child(c, max)).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    }

    fn paints(&self) -> bool {
        !self.open
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let back = cx.color(ColorRole::Window);
        cx.target.fill(r, back);
    }

    fn clips(&self) -> bool {
        true
    }
}

/// Where the screen of a tab goes.
pub(crate) struct Screen {
    shared: Rc<Shared>,
    tab: usize,
}

impl Screen {
    pub fn new(shared: Rc<Shared>, tab: usize) -> Screen {
        Screen { shared, tab }
    }
}

impl Widget for Screen {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        cx.children().into_iter().map(|c| cx.child(c, max)).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let slide = self.shared.geo.borrow().slide;
        for child in cx.kids() {
            cx.place(child, moved(r, (slide, 0)));
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let back = cx.color(ColorRole::Window);
        cx.target.fill(r, back);
        if matches!(self.shared.tabs[self.tab].what, Opening::Screen(Cover::Below)) {
            let (surface, screen) = {
                let geo = self.shared.geo.borrow();
                (geo.surface, geo.screen)
            };
            if !shape::is_empty(surface) {
                let still = cx.state.at_rest();
                let at = moved(surface, (r[0] - screen[0], r[1] - screen[1]));
                cx.in_clips(&[r], |cx| cx.common(Common::Ribbon { over: false }, at, still));
            }
        }
    }

    fn clips(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access::new(Role::Group, &self.shared.tabs[self.tab].label)
    }
}
