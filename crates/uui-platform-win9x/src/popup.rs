// SPDX-License-Identifier: MPL-2.0

//! What opens from a window, in windows of its own: menus, lists and tooltips.
//! They never have the keyboard, which stays in the window they came from.
//! Windows 95 has no translucent window. One with a shadow or round corners is
//! painted over a picture of what it covers, taken from the screen when it opens;
//! on a display of 256 colours it is cut to its shape instead, without a shadow.

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::ptr::null;

use uui_core::shape::inset;
use uui_core::{Common, Corner, NodeId, Offset, Part, Rect, Rgb, Target, Ui};
use uui_glass::{Below, Blurred, Glazed};
use uui_scene::{Image, ImageAlpha};

use crate::sys::*;
use crate::{Inner, common, depth, outline, point, shared};

const CLASS: *const u8 = c"UniversalUi9xPopup".as_ptr().cast();

pub struct Popup {
    handle: Handle,
    root: Option<NodeId>,
    /// Its place, in the coordinates of the window it is of.
    at: Rect,
    /// It has a shape of its own, which is not a rectangle.
    shaped: bool,
    behind: Option<Rc<Behind>>,
}

/// What one that is not a plain rectangle covers, as if none of them were there.
struct Behind {
    /// Its place on the screen.
    at: Rect,
    pixels: Vec<Rgb>,
    /// The thing itself, without what is around it, in the coordinates of the window it is of.
    body: Rect,
    /// The same pixels for a glass, where there is one.
    blurred: Option<Blurred>,
}

impl Behind {
    /// Reads it, with the `others` that are on the screen now taken away.
    fn read(at: Rect, body: Rect, others: &[Rc<Behind>]) -> Behind {
        let mut pixels = outline::read(at);
        let wide = |r: Rect| (r[2] - r[0]) as usize;
        for o in others {
            let Some(c) = common(o.at, at) else { continue };
            for y in c[1]..c[3] {
                let place = |r: Rect| (y - r[1]) as usize * wide(r) + (c[0] - r[0]) as usize;
                let (to, from) = (place(at), place(o.at));
                pixels[to..to + wide(c)].copy_from_slice(&o.pixels[from..from + wide(c)]);
            }
        }
        Behind { at, pixels, body, blurred: None }
    }
}

impl Drop for Popup {
    fn drop(&mut self) {
        // SAFETY: made by us, and of this thread.
        unsafe { DestroyWindow(self.handle) };
    }
}

impl Popup {
    pub fn handle(&self) -> Handle {
        self.handle
    }

    fn new(owner: Handle, root: Option<NodeId>) -> Option<Popup> {
        // SAFETY: calls as published, with texts that end in zero.
        let handle = unsafe {
            let instance = GetModuleHandleA(null());
            // CS_SAVEBITS: the system may keep what is below a small one; and again for the second, which changes nothing
            RegisterClassA(&WndClass { style: 0x800, procedure, extra: [0; 2], instance, icon: 0, cursor: 0, background: 0, menu: null(), name: CLASS });
            CreateWindowExA(0x0800_0088, CLASS, null(), 0x8000_0000, 0, 0, 0, 0, owner, 0, instance, null())
        };
        (handle != 0).then_some(Popup { handle, root, at: [0; 4], shaped: false, behind: None })
    }
}

impl Inner {
    /// Whether this is the window or one that opened from it.
    pub(crate) fn has(&self, handle: Handle) -> bool {
        handle == self.handle.get() || self.popups.try_borrow().is_ok_and(|all| all.iter().any(|p| p.handle == handle))
    }

    /// Opens, closes, moves and paints the windows of what is open, after the tree changed. `damage` is what was painted.
    pub(crate) fn follow(&self, ui: &mut Ui, damage: &[Rect]) {
        if !self.outside {
            return;
        }
        let Ok(mut open) = self.popups.try_borrow_mut() else { return };
        let mut wanted = ui.popups();
        // without opacity it is there or it is not
        wanted.retain(|p| !p.leaving);
        let had = !open.is_empty();
        let bits = depth();
        let mut others: Vec<Rc<Behind>> = open.iter().filter_map(|o| o.behind.clone()).collect();
        // a window that is not wanted any more becomes that of what opens now: when a menu takes the place of another one, what is below is not seen between
        let (kept, mut free): (Vec<Popup>, Vec<Popup>) = open.drain(..).partition(|o| wanted.iter().any(|w| w.root == o.root));
        *open = kept;
        if wanted.iter().any(|w| open.iter().all(|o| o.root != w.root)) {
            // it is seen at once and whole: a menu that grows as it opens would have the shape of its first moment
            ui.settle();
            wanted = ui.popups();
            wanted.retain(|p| !p.leaving);
        }
        for p in &wanted {
            let i = match open.iter().position(|o| o.root == p.root) {
                Some(i) => i,
                None => {
                    let new = match free.pop() {
                        // the same value, and not a copy of it: what is dropped takes its window along
                        Some(mut old) => {
                            (old.root, old.at) = (p.root, [0; 4]);
                            old
                        }
                        None => match Popup::new(self.handle.get(), p.root) {
                            Some(new) => new,
                            None => continue,
                        },
                    };
                    open.push(new);
                    open.len() - 1
                }
            };
            let it = &mut open[i];
            // how far its shadow goes; it has one, or round corners, or it is a plain rectangle
            let reach = |part| ui.env.scale().px(ui.env.style.reach(part));
            let far = if p.root.is_some() { reach(Part::MenuPopup).max(reach(Part::Common(Common::PopupList))) } else { reach(Part::Common(Common::Tooltip)) };
            let round = ui.env.style.corner(if p.root.is_some() { Corner::Menu } else { Corner::Tooltip }) > 0;
            // 4 is the room that a theme without shadows leaves for its focus marks
            let soft = bits > 8 && (round || far > ui.env.scale().px(4) || !self.glass.borrow().0.popup.is_empty());
            let place = if soft { common(inset(p.body, -far), p.rect).unwrap_or(p.body) } else { p.body };
            let moved = core::mem::replace(&mut it.at, place) != place;
            let (x, y) = (place[0], place[1]);
            let size = (place[2] - x, place[3] - y);
            let mut corner = [x, y];
            let mut later = None;
            if moved {
                let shape = if round && !soft { self.shape_of(ui, p.root, p.body) } else { 0 };
                if shape != 0 || it.shaped {
                    // SAFETY: only asks. The region is of the system once it is given; none is the whole rectangle.
                    unsafe {
                        if IsWindowVisible(it.handle) == 0 {
                            SetWindowRgn(it.handle, shape, 0);
                        } else {
                            // one that is seen gets it at its new place: before, the system would not know what it does not cover any more
                            later = Some(shape);
                        }
                    }
                    it.shaped = shape != 0;
                }
                // SAFETY: a window of ours and a point.
                unsafe { ClientToScreen(self.handle.get(), &mut corner) };
                it.behind = soft.then(|| {
                    let mut b = Behind::read([corner[0], corner[1], corner[0] + size.0, corner[1] + size.1], p.body, &others);
                    let glass = &self.glass.borrow().0;
                    b.blurred = (!glass.popup.is_empty()).then(|| Blurred::new(&b.pixels, size, glass.reach, glass.vivid));
                    Rc::new(b)
                });
                others.extend(it.behind.clone());
            }
            let all = [place];
            let parts: Vec<Rect> = if moved { &all } else { damage }.iter().filter_map(|d| common(*d, place)).map(|d| [d[0] - x, d[1] - y, d[2] - x, d[3] - y]).collect();
            if parts.is_empty() {
                continue;
            }
            let (mut stats, root, handle, behind) = (self.stats.get(), p.root, it.handle, it.behind.clone());
            let given = core::cell::Cell::new(0);
            let show = || {
                // SAFETY: a window of ours, put on top without taking the keyboard, and without what it had before. Its DC is asked after, for one of a window
                // that is not seen has nothing to paint on.
                unsafe {
                    if moved {
                        SetWindowPos(handle, -1, corner[0], corner[1], size.0, size.1, 0x150);
                    }
                    if let Some(shape) = later {
                        SetWindowRgn(handle, shape, 1);
                    }
                    given.set(GetDC(handle));
                }
                given.get()
            };
            // SAFETY: the DC of a window of ours, given back.
            unsafe {
                self.draw(ui, 0, deep(bits, &behind), size, &parts, &mut stats, Some(&show), |ui, t| self.paint_one(ui, root, place, behind.as_deref(), t));
                if given.get() != 0 {
                    ReleaseDC(it.handle, given.get());
                }
                if moved {
                    // all of it was painted now
                    ValidateRect(it.handle, null());
                }
            }
            self.stats.set(stats);
        }
        drop(free);
        // a bar has the keyboard while a menu of it is open
        let has = wanted.iter().any(|p| p.takes_focus);
        drop(open);
        if self.bar && !self.hidden {
            self.borrow_keyboard(has, had);
        }
    }

    /// Paints one at `place`, over what it covers.
    fn paint_one(&self, ui: &mut Ui, root: Option<NodeId>, place: Rect, behind: Option<&Behind>, t: &mut dyn Target) {
        if let Some(b) = behind {
            let (width, height) = (b.at[2] - b.at[0], b.at[3] - b.at[1]);
            t.image(0, 0, &Image { width, height, stride: width as usize, alpha: ImageAlpha::Opaque, pixels: &b.pixels });
        }
        let t = &mut Offset { target: t, x: place[0], y: place[1] };
        if let Some(b) = behind {
            // what is ours around it is painted again, for it may have changed since: the entry under the pointer, in the menu it came from
            let (p, c, all) = (place, b.body, t.clip());
            let sides = [[p[0], p[1], p[2], c[1]], [p[0], c[3], p[2], p[3]], [p[0], c[1], c[0], c[3]], [c[2], c[1], p[2], c[3]]];
            let below: Vec<(Option<NodeId>, Rect)> = ui.popups().iter().filter(|o| !o.leaving).take_while(|o| o.root != root).map(|o| (o.root, o.rect)).collect();
            for side in sides {
                for part in self.seen() {
                    if let Some(r) = common(part, side).and_then(|r| common(r, all)) {
                        t.set_clip(r);
                        self.paint_through(ui, t, 32, |ui, t| ui.paint_window(t));
                    }
                }
                for (root, rect) in &below {
                    if let Some(r) = common(*rect, side).and_then(|r| common(r, all)) {
                        t.set_clip(r);
                        ui.paint_popup(*root, t);
                    }
                }
            }
            t.set_clip(all);
        }
        if let Some(blurred) = behind.and_then(|b| b.blurred.as_ref()) {
            let glass = self.glass.borrow();
            // the target begins at the corner of the window that it is of
            return ui.paint_popup(root, &mut Glazed::new(t, Below::Picture(blurred, (place[0], place[1])), &glass.0.popup, None));
        }
        ui.paint_popup(root, t);
    }

    /// The parts of the window that are on the screen as it paints them: none when others may be over it, and not its round corners nor the line around it.
    fn seen(&self) -> [Rect; 3] {
        let ((w, h), (_, _, top, foot)) = (self.size(), self.shape.get());
        // SAFETY: only asks.
        if self.hidden || !(self.bar || unsafe { GetForegroundWindow() } == self.handle.get()) {
            return [[0; 4]; 3];
        }
        let line = i32::from(!self.bar);
        [[top.max(line), line, w - top.max(line), top], [line, top.max(line), w - line, h - foot.max(line)], [foot.max(line), h - foot, w - foot.max(line), h - line]]
    }

    /// The region of what the theme paints of something that opened: a window on Windows 95 is not translucent, and its round corners, or what is between
    /// the groups of a menu, would have a colour. Painted over black and over white, what comes out the same in both is of it. Zero is all of it.
    fn shape_of(&self, ui: &mut Ui, root: Option<NodeId>, body: Rect) -> Handle {
        let (w, h) = (body[2] - body[0], body[3] - body[1]);
        if w <= 0 || h <= 0 {
            return 0;
        }
        // the corners are in the first rows and in the last ones; only a menu whose groups are apart has more
        const ROWS: i32 = 32;
        let ends = [[0, 0, w, ROWS], [0, h - ROWS, w, h]];
        let parts: &[Rect] = if h > 2 * ROWS { &ends } else { &[[0, 0, w, h]] };
        let mut over = |back: Rgb| {
            let mut all = vec![0u32; (w * h) as usize];
            shared().many.borrow_mut().paint(
                (w, h),
                parts,
                back,
                |t| ui.paint_popup(root, &mut Offset { target: t, x: body[0], y: body[1] }),
                |r, pixels, _| {
                    let wide = (r[2] - r[0]) as usize;
                    for (y, row) in (r[1]..r[3]).zip(pixels.chunks(wide)) {
                        let at = (y * w + r[0]) as usize;
                        all[at..at + wide].copy_from_slice(row);
                    }
                },
            );
            all
        };
        let (black, white) = (over(0), over(0x00FF_FFFF));
        let covered: Vec<bool> = black.iter().zip(&white).map(|(b, w)| (w >> 8 & 0xFF).saturating_sub(b >> 8 & 0xFF) < 128).collect();
        let spans = spans(&covered, w as usize);
        if spans == [[0, 0, w, h]] {
            return 0;
        }
        // SAFETY: regions of ours; the one that is answered goes to the window.
        unsafe {
            let all = CreateRectRgn(0, 0, 0, 0);
            for r in spans {
                let one = CreateRectRgn(r[0], r[1], r[2], r[3]);
                CombineRgn(all, all, one, 2);
                DeleteObject(one);
            }
            all
        }
    }

    /// Keeps which window is in use. It is asked when the system asks what is under the pointer, for on Windows 95 a press has
    /// put the bar in front before its first message.
    pub(crate) fn note_front(&self) {
        // SAFETY: only asks.
        let front = unsafe { GetForegroundWindow() };
        if front != self.handle.get() && front != 0 {
            self.front.set(front);
        }
    }

    fn borrow_keyboard(&self, open: bool, had: bool) {
        // the messages that this sends find the tree in use, so they are for the next turn
        const TAKE: usize = 1;
        const GIVE: usize = 0;
        if open && self.lent.get() == 0 {
            // SAFETY: only asks, and leaves a message.
            unsafe {
                self.note_front();
                self.lent.set(self.front.get().max(1));
                PostMessageA(self.handle.get(), KEYBOARD, TAKE, 0);
            }
        } else if !open && had && self.lent.get() != 0 {
            // SAFETY: leaves a message.
            unsafe { PostMessageA(self.handle.get(), KEYBOARD, GIVE, 0) };
        }
    }

    /// Answers [`KEYBOARD`].
    pub(crate) fn keyboard(&self, take: bool) {
        let me = self.handle.get();
        // SAFETY: asks and puts a window in front.
        unsafe {
            if take {
                SetForegroundWindow(me);
                return;
            }
            let before = self.lent.replace(0);
            if let Ok(mut ui) = self.ui.try_borrow_mut() {
                // nothing is marked in a bar that has no keyboard
                ui.focus_on(None);
            }
            // unless the user, or what the menu started, went to another one
            if before > 1 && GetForegroundWindow() == me {
                SetForegroundWindow(before);
            }
            self.input(|_| {});
        }
    }
}

/// The rectangles of what is covered, rows of `width`: equal rows, one below the other, are one.
fn spans(covered: &[bool], width: usize) -> Vec<Rect> {
    let mut done: Vec<Rect> = Vec::new();
    // those of the last row, which may go on
    let mut last = 0;
    for (y, row) in covered.chunks(width).enumerate() {
        let y = y as i32;
        let mut now: Vec<(i32, i32)> = Vec::new();
        for (x, on) in row.iter().enumerate().map(|(x, on)| (x as i32, *on)) {
            match now.last_mut() {
                Some(s) if on && s.1 == x => s.1 = x + 1,
                _ if on => now.push((x, x + 1)),
                _ => {}
            }
        }
        if y > 0 && done[last..].iter().map(|r| (r[0], r[2])).eq(now.iter().copied()) {
            done[last..].iter_mut().for_each(|r| r[3] = y + 1);
        } else {
            last = done.len();
            done.extend(now.iter().map(|s| [s.0, y, s.1, y + 1]));
        }
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_is_a_few_rectangles() {
        let picture = ["_##_", "####", "####", "____", "#__#"];
        let covered: Vec<bool> = picture.iter().flat_map(|row| row.bytes().map(|b| b == b'#')).collect();
        assert_eq!(spans(&covered, 4), [[1, 0, 3, 1], [0, 1, 4, 3], [0, 4, 1, 5], [3, 4, 4, 5]]);
        assert_eq!(spans(&[true; 12], 4), [[0, 0, 4, 3]]);
        assert!(spans(&[false; 8], 4).is_empty());
    }
}

/// Our message for a bar to take the keyboard or to give it back.
pub const KEYBOARD: u32 = 0x8001;

/// The bits to paint one in. What is behind it came from the screen, and with 16 bits it would be dithered once more.
fn deep(bits: u16, behind: &Option<Rc<Behind>>) -> u16 {
    if behind.is_some() { 32 } else { bits }
}

type Found = (Rc<Inner>, Rect, Option<NodeId>, Option<Rc<Behind>>);

fn owner_of(handle: Handle) -> Option<Found> {
    shared().windows.try_borrow().ok()?.iter().find_map(|w| {
        let at = w.popups.try_borrow().ok()?.iter().find(|p| p.handle == handle).map(|p| (p.at, p.root, p.behind.clone()))?;
        Some((w.clone(), at.0, at.1, at.2))
    })
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    match message {
        0x83 => return 0,
        // the keyboard stays where it is
        0x21 => return 3,
        0x14 => return 1,
        _ => {}
    }
    if let Some((window, at, root, behind)) = owner_of(hwnd) {
        match message {
            0x0F => {
                let mut paint = PaintStruct::default();
                // SAFETY: the pair of calls around the painting of our window.
                unsafe {
                    let dc = BeginPaint(hwnd, &mut paint);
                    if let Ok(mut ui) = window.ui.try_borrow_mut() {
                        let mut stats = window.stats.get();
                        let size = (at[2] - at[0], at[3] - at[1]);
                        window.draw(&mut ui, dc, deep(depth(), &behind), size, &[paint.rect], &mut stats, Some(&|| dc), |ui, t| window.paint_one(ui, root, at, behind.as_deref(), t));
                        window.stats.set(stats);
                    }
                    EndPaint(hwnd, &paint);
                }
                return 0;
            }
            0x200..=0x206 => {
                let (x, y) = point(l);
                if window.mouse(hwnd, message, x + at[0], y + at[1]) {
                    return 0;
                }
            }
            0x20 | 0x20A | 0x215 => {
                if let Some(answer) = window.message(hwnd, message, w, l) {
                    return answer;
                }
            }
            _ => {}
        }
    }
    // SAFETY: the message as it came.
    unsafe { DefWindowProcA(hwnd, message, w, l) }
}
