// SPDX-License-Identifier: MPL-2.0

//! What opens from a window, in windows of its own that the window manager leaves alone: menus, lists and tooltips. The keyboard stays in the window they came from, which takes it, and the
//! pointer, while something is open.
//!
//! Where windows have an opacity, each has its shadow and its corners by itself, and comes and goes as its theme says. Elsewhere it is painted over a picture of what it covers, taken
//! when it opens.

use std::rc::Rc;

use uui_core::{Corner, Offset, PopupLayer, Rect, Ui};
use uui_glass::{Below, Blurred, Pane};

use crate::sys::*;
use crate::{Desk, Ground, Inner, Kind, WindowId, common, inset};

/// What one covers, where windows have no opacity.
pub struct Behind {
    /// Its place on the screen.
    at: Rect,
    pixels: Vec<u32>,
    blurred: Blurred,
}

pub struct Popup {
    desk: &'static Desk,
    pub id: Id,
    pub root: Option<uui_core::NodeId>,
    /// Its place, shadow and all, in the coordinates of the window it is of.
    pub at: Rect,
    /// The part of it that takes the pointer.
    body: Rect,
    opacity: u8,
    offset: (i32, i32),
    behind: Option<Rc<Behind>>,
}

impl Drop for Popup {
    fn drop(&mut self) {
        // SAFETY: made by us.
        unsafe { XDestroyWindow(self.desk.d, self.id) };
    }
}

fn moved(r: Rect, by: (i32, i32)) -> Rect {
    [r[0] + by.0, r[1] + by.1, r[2] + by.0, r[3] + by.1]
}

impl Inner {
    /// Opens, closes, moves and paints the windows of what is open, after the tree changed. `damage` is what was painted.
    pub(crate) fn follow(&self, ui: &mut Ui, damage: &[Rect]) {
        let Ok(mut open) = self.popups.try_borrow_mut() else { return };
        let mut wanted = ui.popups();
        if !self.clear {
            // without an opacity it is there or it is not, and whole at once
            wanted.retain(|p| !p.leaving);
            if wanted.iter().any(|w| open.iter().all(|o| o.root != w.root)) {
                ui.settle();
                wanted = ui.popups();
                wanted.retain(|p| !p.leaving);
            }
        }
        open.retain(|o| wanted.iter().any(|w| w.root == o.root));
        let origin = self.at.get();
        for p in &wanted {
            let i = open.iter().position(|o| o.root == p.root).unwrap_or_else(|| {
                let at = moved(p.rect, origin);
                let id = self.desk.make(at, self.clear, true);
                let kind = self.desk.atom(if p.root.is_some() { "_NET_WM_WINDOW_TYPE_POPUP_MENU" } else { "_NET_WM_WINDOW_TYPE_TOOLTIP" });
                self.desk.set_numbers(id as WindowId, "_NET_WM_WINDOW_TYPE", "ATOM", &[kind as i64]);
                open.push(Popup { desk: self.desk, id, root: p.root, at: [0; 4], body: [0; 4], opacity: 255, offset: (0, 0), behind: None });
                open.len() - 1
            });
            let new = open[i].at == [0; 4];
            self.settle_one(ui, &mut open, i, p, damage);
            if new {
                // SAFETY: our window, painted already: what the system shows first is asked for once more by it.
                unsafe { XMapRaised(self.desk.d, open[i].id) };
            }
        }
        let light = wanted.iter().any(|p| p.light && !p.leaving);
        let keys = wanted.iter().any(|p| p.takes_focus && !p.leaving);
        drop(open);
        if self.kind == Kind::Bar && self.grabbed.get().1 && !keys {
            // nothing is marked in a bar that has no keyboard
            ui.focus_on(None);
        }
        self.hold(light, keys);
    }

    fn settle_one(&self, ui: &mut Ui, open: &mut [Popup], i: usize, p: &PopupLayer, damage: &[Rect]) {
        let origin = self.at.get();
        let others: Vec<Rc<Behind>> = open.iter().enumerate().filter(|o| o.0 != i).filter_map(|o| o.1.behind.clone()).collect();
        let it = &mut open[i];
        let (place, offset) = (moved(p.rect, origin), if self.clear { p.offset } else { (0, 0) });
        let changed = it.at != p.rect;
        if changed || it.offset != offset {
            (it.at, it.offset) = (p.rect, offset);
            let r = moved(place, offset);
            // SAFETY: our window.
            unsafe { XMoveResizeWindow(self.desk.d, it.id, r[0], r[1], (r[2] - r[0]).max(1) as u32, (r[3] - r[1]).max(1) as u32) };
        }
        let body = moved(p.body, (-p.rect[0], -p.rect[1]));
        if changed || it.body != body {
            it.body = body;
            // a press on the shadow is one on what is there
            self.desk.cut(it.id, true, Some(&[body]));
            let glass = self.glass.borrow();
            let on = self.clear && glass.reach > 0 && !glass.popup.is_empty();
            drop(glass);
            // its corners are not
            self.blur(it.id, on.then(|| inset(body, 2)));
        }
        if it.opacity != p.opacity && self.clear {
            it.opacity = p.opacity;
            self.desk.set_numbers(it.id as WindowId, "_NET_WM_WINDOW_OPACITY", "CARDINAL", &[i64::from(p.opacity) * 0x0101_0101]);
        }
        if changed && !self.clear {
            it.behind = Some(Rc::new(self.read(place, &others)));
        }
        let parts: Vec<Rect> = if changed { vec![p.rect] } else { damage.iter().filter_map(|d| common(*d, p.rect)).collect() };
        for r in parts {
            self.paint_popup(ui, it, moved(r, (-p.rect[0], -p.rect[1])));
        }
    }

    /// What is on the screen there, as if none of the others were.
    fn read(&self, at: Rect, others: &[Rc<Behind>]) -> Behind {
        let mut pixels = self.desk.read(at);
        let wide = |r: Rect| (r[2] - r[0]) as usize;
        for o in others {
            let Some(c) = common(o.at, at) else { continue };
            for y in c[1]..c[3] {
                let place = |r: Rect| (y - r[1]) as usize * wide(r) + (c[0] - r[0]) as usize;
                let (to, from) = (place(at), place(o.at));
                pixels[to..to + wide(c)].copy_from_slice(&o.pixels[from..from + wide(c)]);
            }
        }
        let glass = self.glass.borrow();
        let blurred = Blurred::new(&pixels, (at[2] - at[0], at[3] - at[1]), glass.reach, if glass.vivid > 0 { glass.vivid } else { 256 });
        Behind { at, pixels, blurred }
    }

    /// Paints a part of one, in its own coordinates.
    fn paint_popup(&self, ui: &mut Ui, it: &Popup, r: Rect) {
        let size = (it.at[2] - it.at[0], it.at[3] - it.at[1]);
        let glass = self.glass.borrow();
        let panes: &[Pane] = &glass.popup;
        let (ground, below) = match &it.behind {
            Some(b) => (Ground::Picture(&b.pixels, size), Below::Picture(&b.blurred, (0, 0))),
            None => (Ground::Clear, Below::Clear),
        };
        let radius = ui.env.px(ui.env.style.corner(if it.root.is_some() { Corner::Menu } else { Corner::Tooltip }));
        let (root, x, y) = (it.root, it.at[0], it.at[1]);
        self.draw(it.id, size, r, ground, (below, panes, None, [0; 4], (it.body, radius)), |_| {}, |t| ui.paint_popup(root, &mut Offset { target: t, x, y }));
    }

    pub(crate) fn expose_popup(&self, ui: &mut Ui, id: Id, r: Rect) {
        if let Ok(open) = self.popups.try_borrow()
            && let Some(it) = open.iter().find(|p| p.id == id)
        {
            self.paint_popup(ui, it, r);
        }
    }

    /// Takes the pointer, so that a press anywhere closes what is open, and the keyboard for a window that has not got it.
    fn hold(&self, light: bool, keys: bool) {
        let want = (light, keys);
        let has = self.grabbed.get();
        if has == want {
            return;
        }
        if !light && has.0 || !keys && has.1 {
            self.release();
        }
        // SAFETY: requests for our window. Buttons, motion; our own windows get theirs as always.
        unsafe {
            let (d, me) = (self.desk.d, self.id.get());
            let pointer = light && XGrabPointer(d, me, 1, 1 << 2 | 1 << 3 | 1 << 6, 1, 1, 0, 0, 0) == 0;
            let keyboard = keys && XGrabKeyboard(d, me, 1, 1, 1, 0) == 0;
            self.grabbed.set((pointer, keyboard));
        }
    }

    /// Gives the pointer and the keyboard back.
    pub(crate) fn release(&self) {
        let (pointer, keyboard) = self.grabbed.replace((false, false));
        // SAFETY: only requests.
        unsafe {
            if pointer {
                XUngrabPointer(self.desk.d, 0);
            }
            if keyboard {
                XUngrabKeyboard(self.desk.d, 0);
            }
        }
    }
}
