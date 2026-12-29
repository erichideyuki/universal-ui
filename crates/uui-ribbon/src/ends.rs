// SPDX-License-Identifier: MPL-2.0

//! The buttons at the end of the tabs.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_core::*;

use crate::ribbon::{Shared, moved};
use crate::tools::{Glyph, Host, Layout, Look, Metrics, Piece, What};

/// The buttons in a place of this size; `more` when some tabs do not fit.
pub(crate) fn layout(shared: &Shared, env: &mut Env, m: &Metrics, size: Extent, more: bool) -> Layout {
    let (pad, gap) = (env.px(4), env.px(2));
    let y = (size.1 - m.tool) / 2;
    let mut lay = Layout { size, ..Layout::default() };
    let mut x = pad;
    let mut add = |what, glyph| {
        lay.pieces.push(Piece { what, rect: [x, y, x + m.wide, y + m.tool], look: Look::Glyph(glyph) });
        x += m.wide + gap;
    };
    if more {
        add(What::MoreTabs, Glyph::Overflow);
    }
    if !shared.is_ribbon() {
        add(What::Toolbars, Glyph::Toolbars);
    }
    add(What::Collapse, if shared.is_ribbon() { Glyph::Collapse } else { Glyph::Show });
    lay
}

/// The background under the tabs and their buttons: the strip, and what of the surface of the groups goes into it.
pub(crate) fn paint_back(shared: &Shared, cx: &mut Paint<'_>, strip_side: bool) {
    let r = cx.rect;
    let still = cx.state.at_rest();
    let (mine, strip, surface) = {
        let geo = shared.geo.borrow();
        let mine = if strip_side { geo.strip } else { geo.ends };
        (mine, [0, geo.strip[1], geo.size.0, geo.strip[3]], geo.surface)
    };
    let by = (r[0] - mine[0], r[1] - mine[1]);
    let back = cx.color(ColorRole::Window);
    cx.target.fill(r, back);
    let surface_at = moved(surface, by);
    cx.in_clips(&[r], |cx| {
        let of = cx.env.style.tools();
        if shared.menu_bar() {
            if of.menus_in_bar {
                cx.common(Common::MovableBar { whole: true }, moved(strip, by), still);
            }
        } else if of.tabs == RibbonTabs::Joined {
            // the line that the chosen tab covers; there is none under menus, or under tabs that stand alone
            cx.common(Common::TabStrip, moved(strip, by), still);
        }
        if !shape::is_empty(surface) {
            cx.common(Common::Ribbon { over: false }, surface_at, still);
        }
    });
}

pub(crate) struct Ends {
    shared: Rc<Shared>,
    pub host: Host,
}

impl Ends {
    pub fn new(shared: Rc<Shared>) -> Ends {
        Ends { shared, host: Host::default() }
    }

    fn layout(&self) -> Rc<Layout> {
        self.shared.geo.borrow().ends_layout.clone()
    }
}

impl Widget for Ends {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        let size = self.layout().size;
        (size.0.min(max.0), size.1.min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        paint_back(&self.shared, cx, false);
        let m = Metrics::of(cx.env);
        self.host.paint(&self.shared, cx, &m, &self.layout(), r);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let lay = self.layout();
        if let Event::Focus(on) = event {
            if on {
                self.shared.focused.set(Some(cx.id));
            } else if self.shared.focused.get() == Some(cx.id) {
                self.shared.focused.set(None);
            }
        }
        let used = self.host.event(&self.shared, cx, &lay, event);
        if !used && matches!(event, Event::Down { .. }) {
            cx.no_ink();
            return true;
        }
        used
    }

    fn focusable(&self) -> bool {
        true
    }

    fn hoverable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn tip_at(&self, env: &Env, r: Rect, x: i32, y: i32) -> Option<(usize, String)> {
        self.host.tip_at(&self.shared, env, &self.layout(), r, x, y)
    }

    fn access(&self) -> Access {
        let n = self.layout().pieces.len();
        Access { active_item: (n > 0).then_some(self.host.at(&self.shared, &self.layout())), vertical: Some(false), ..Access::new(Role::ToolBar, &self.shared.name) }
    }

    fn access_in(&self, env: &Env) -> Access {
        Access { name: env.words.toolbars.clone(), ..self.access() }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.host.access_items(&self.shared, env, &self.layout(), r)
    }
}
