// SPDX-License-Identifier: MPL-2.0

//! The popups of a small window: a list, a menu, a calendar or a tooltip that
//! goes out of it is in a window of its own, which never takes the keyboard.

use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::rc::{Rc, Weak};
use std::sync::Once;

use uui_core::shape::{intersect, is_empty};
use uui_core::{ColorRole, NodeId, Offset, PopupLayer, Rect, Target};
use uui_render_soft::Pixels;

use crate::win::*;
use crate::{Content, Window, blit, paint_bands};

const CLASS: &str = "UniversalUiPopup";

/// One of them.
pub struct Popup {
    pub hwnd: Handle,
    pub root: Option<NodeId>,
    /// Where it is, in the client area of the window it opened from.
    pub at: Rect,
    /// `None` where windows cannot be translucent.
    layered: Option<Layered>,
}

/// An image with the opacity of each pixel, as `UpdateLayeredWindow` takes it.
struct Layered {
    dc: Handle,
    bitmap: Handle,
    old: Handle,
    pixels: *mut u32,
    size: (i32, i32),
    update: UpdateLayered,
}

impl Layered {
    fn new(update: UpdateLayered, size: (i32, i32)) -> Option<Layered> {
        // SAFETY: plain GDI calls on objects made here, which live until `drop`.
        unsafe {
            let dc = CreateCompatibleDC(0);
            let mut pixels = null_mut();
            let bitmap = CreateDIBSection(dc, &BitmapInfo::new(size.0, size.1), 0, &mut pixels, 0, 0);
            if bitmap == 0 || pixels.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            Some(Layered { dc, bitmap, old, pixels, size, update })
        }
    }

    /// Paints `r`, in the coordinates of the image. The tree paints nothing
    /// where the popup has nothing, so the same drawing over black and over white
    /// tells how opaque each pixel is: over black it is the colour already
    /// multiplied by it.
    fn paint(&mut self, r: Rect, mut draw: impl FnMut(&mut dyn Target)) {
        let (w, h) = self.size;
        // SAFETY: the bitmap has `w * h` pixels, and GDI is done with them.
        let image = unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.pixels, (w * h) as usize)
        };
        let width = (r[2] - r[0]) as usize;
        let mut over = [vec![0u32; width * (r[3] - r[1]) as usize], vec![0x00FF_FFFFu32; width * (r[3] - r[1]) as usize]];
        for pixels in &mut over {
            draw(&mut Pixels::part(pixels, r, self.size));
        }
        for (i, (black, white)) in over[0].iter().zip(&over[1]).enumerate() {
            let less = |shift: u32| (white >> shift & 0xFF).saturating_sub(black >> shift & 0xFF);
            let alpha = 255 - less(16).max(less(8)).max(less(0));
            // a channel is never more than the opacity
            let channel = |shift: u32| (black >> shift & 0xFF).min(alpha) << shift;
            let (x, y) = (r[0] as usize + i % width, r[1] as usize + i / width);
            image[y * w as usize + x] = alpha << 24 | channel(16) | channel(8) | channel(0);
        }
    }

    fn show(&self, hwnd: Handle, at: [i32; 2]) {
        let size = [self.size.0, self.size.1];
        // `BLENDFUNCTION`: over, no flags, all of it, with the opacity of each pixel
        let blend = 0x01FF_0000u32;
        // SAFETY: the window and the image are ours; `ULW_ALPHA`.
        unsafe { (self.update)(hwnd, 0, &at, &size, self.dc, &[0, 0], 0, &blend, 2) };
    }
}

impl Drop for Layered {
    fn drop(&mut self) {
        // SAFETY: the objects made in `new`, taken out of the DC first.
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

impl Drop for Popup {
    fn drop(&mut self) {
        // SAFETY: our window, in its thread; its procedure finds nobody any more.
        unsafe { DestroyWindow(self.hwnd) };
    }
}

impl Popup {
    fn new(owner: Handle, p: &PopupLayer) -> Option<Popup> {
        static CLASS_ONCE: Once = Once::new();
        let class = wide(CLASS);
        // SAFETY: the class and the window of this module, whose strings live
        // until after the calls.
        unsafe {
            // of this library and not of the program: another copy of it in the
            // same process has its own
            let instance = module();
            CLASS_ONCE.call_once(|| {
                // one that an earlier load at this address left behind has a
                // procedure that is not there any more
                UnregisterClassW(class.as_ptr(), instance);
                RegisterClassW(&WndClassW { style: 0, procedure, class_extra: 0, window_extra: 0, instance, icon: 0, cursor: LoadCursorW(0, 32512), background: 0, menu: null(), name: class.as_ptr() });
            });
            // WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, and WS_EX_LAYERED
            let layered = update_layered().is_some();
            let extended = 0x0800_0080 | if layered { 0x0008_0000 } else { 0 };
            // owned by the window with the frame: it stays above it. WS_POPUP
            let hwnd = CreateWindowExW(extended, class.as_ptr(), null(), 0x8000_0000, 0, 0, 0, 0, root_of(owner), 0, instance, null());
            (hwnd != 0).then_some(Popup { hwnd, root: p.root, at: [0; 4], layered: None })
        }
    }

    /// Puts it in its place and paints what changed.
    fn update(&mut self, window: &Window, content: &mut dyn Content, p: &PopupLayer, damage: &[Rect]) {
        let translucent = update_layered();
        let r = if translucent.is_some() { p.rect } else { p.body };
        let size = (r[2] - r[0], r[3] - r[1]);
        let moved = self.at != r;
        self.at = r;
        let mut corner = [r[0], r[1]];
        // SAFETY: writes one point.
        unsafe { ClientToScreen(window.handle, &mut corner) };
        let Some(update) = translucent else {
            // SAFETY: our window. SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER
            unsafe { SetWindowPos(self.hwnd, 0, corner[0], corner[1], size.0, size.1, 0x250) };
            // SAFETY: the DC of our window, given back.
            unsafe {
                let dc = GetDC(self.hwnd);
                let rects: Vec<Rect> = if moved { vec![r] } else { damage.to_vec() };
                self.paint(content, dc, &rects);
                ReleaseDC(self.hwnd, dc);
            }
            return;
        };
        let new = self.layered.as_ref().is_none_or(|l| l.size != size);
        if new {
            self.layered = Layered::new(update, size);
        }
        let Some(layered) = &mut self.layered else { return };
        let all = [r];
        let parts = if new || moved { &all } else { damage };
        let mut painted = false;
        for part in parts.iter().map(|d| intersect(*d, r)).filter(|d| !is_empty(*d)) {
            painted = true;
            let part = [part[0] - r[0], part[1] - r[1], part[2] - r[0], part[3] - r[1]];
            layered.paint(part, |t| content.ui().paint_popup(p.root, &mut Offset { target: t, x: r[0], y: r[1] }));
        }
        if painted {
            layered.show(self.hwnd, corner);
        }
        if moved {
            // SAFETY: our window. Without moving, sizing or activating it, on top
            // of the other popups; SWP_SHOWWINDOW. SWP_NOOWNERZORDER: the window it
            // belongs to stays where it is
            unsafe { SetWindowPos(self.hwnd, 0, 0, 0, 0, 0, 0x253) };
        }
    }

    /// Paints it on a DC as an opaque window, parts of the client area of the
    /// owner.
    fn paint(&self, content: &mut dyn Content, dc: Handle, parts: &[Rect]) {
        let (x, y) = (self.at[0], self.at[1]);
        let size = (self.at[2] - x, self.at[3] - y);
        let parts: Vec<Rect> = parts.iter().map(|r| [r[0] - x, r[1] - y, r[2] - x, r[3] - y]).collect();
        let back = content.ui().env.style.color(ColorRole::Window);
        paint_bands(size, &parts, back, |t| content.ui().paint_popup(self.root, &mut Offset { target: t, x, y }), |r, pixels| blit(dc, r, pixels));
    }
}

/// The popups follow those of the tree; `damage` is what changed in all.
pub fn follow(window: &Window, content: &mut dyn Content, damage: &[Rect]) {
    if !window.options.child {
        return;
    }
    let wanted = content.ui().popups();
    let mut open = window.popups.borrow_mut();
    let gone: Vec<Popup> = {
        let (keep, gone) = std::mem::take(&mut *open).into_iter().partition(|o| wanted.iter().any(|w| w.root == o.root));
        *open = keep;
        gone
    };
    for p in &wanted {
        let at = open.iter().position(|o| o.root == p.root).or_else(|| {
            let new = Popup::new(window.handle, p)?;
            open.push(new);
            Some(open.len() - 1)
        });
        if let Some(at) = at {
            let hwnd = open[at].hwnd;
            OWNERS.with_borrow_mut(|all| {
                if !all.iter().any(|o| o.0 == hwnd) {
                    all.push((hwnd, window.me.clone()));
                }
            });
            open[at].update(window, content, p, damage);
        }
    }
    drop(open);
    OWNERS.with_borrow_mut(|all| all.retain(|o| !gone.iter().any(|g| g.hwnd == o.0)));
    drop(gone);
    window.watching.set(wanted.iter().any(|p| p.light));
    watch(window);
}

/// Closes all of them, with the window.
pub fn close(window: &Window) {
    let gone = std::mem::take(&mut *window.popups.borrow_mut());
    OWNERS.with_borrow_mut(|all| all.retain(|o| !o.1.ptr_eq(&window.me)));
    drop(gone);
    window.watching.set(false);
    watch(window);
}

thread_local! {
    /// The window each popup of this thread opened from.
    static OWNERS: RefCell<Vec<(Handle, Weak<Window>)>> = const { RefCell::new(Vec::new()) };
    /// Windows with something open that a press elsewhere closes, and the hooks
    /// that see such a press while there are any.
    static WATCHED: RefCell<Vec<Weak<Window>>> = const { RefCell::new(Vec::new()) };
    static HOOKS: Cell<(Handle, Handle)> = const { Cell::new((0, 0)) };
}

fn owner_of(hwnd: Handle) -> Option<Rc<Window>> {
    OWNERS.with_borrow(|all| all.iter().find(|o| o.0 == hwnd).and_then(|o| o.1.upgrade()))
}

/// Starts or stops to look at the messages of the thread.
fn watch(window: &Window) {
    let any = WATCHED.with_borrow_mut(|all| {
        all.retain(|w| !w.ptr_eq(&window.me) && w.strong_count() > 0);
        if window.watching.get() {
            all.push(window.me.clone());
        }
        !all.is_empty()
    });
    let hooks = HOOKS.get();
    // SAFETY: hooks of this thread only, taken out by it.
    unsafe {
        if any && hooks == (0, 0) {
            let thread = GetCurrentThreadId();
            // `WH_GETMESSAGE` and `WH_CALLWNDPROC`
            HOOKS.set((SetWindowsHookExW(3, taken, 0, thread), SetWindowsHookExW(4, sent, 0, thread)));
        } else if !any && hooks != (0, 0) {
            HOOKS.set((0, 0));
            UnhookWindowsHookEx(hooks.0);
            UnhookWindowsHookEx(hooks.1);
        }
    }
}

/// Closes what is open in the windows that pass the test.
fn dismiss(test: impl Fn(&Window) -> bool) {
    let all: Vec<Rc<Window>> = WATCHED.with_borrow(|all| all.iter().filter_map(Weak::upgrade).collect());
    for window in all.into_iter().filter(|w| test(w)) {
        window.guarded(|w| w.change(|c| c.ui().dismiss_light()));
    }
}

/// A message taken from the queue: a press in another window of the program
/// closes the popups, and still does what it does there.
unsafe extern "system" fn taken(code: i32, w: usize, l: isize) -> isize {
    // SAFETY: with `HC_ACTION`, `l` is the message; 1 is `PM_REMOVE`.
    if code == 0 && w == 1 {
        let m = unsafe { &*(l as *const Msg) };
        // the three buttons, in the client area and out of it
        if matches!(m.message, 0x201 | 0x204 | 0x207 | 0xA1 | 0xA4 | 0xA7) {
            dismiss(|window| window.handle != m.hwnd && window.popups.try_borrow().is_ok_and(|all| all.iter().all(|p| p.hwnd != m.hwnd)));
        }
    }
    // SAFETY: the parameters as they came.
    unsafe { CallNextHookEx(0, code, w, l) }
}

/// A message sent to a window: when one around ours moves, hides or is not the
/// active one any more, the popups would be left behind.
unsafe extern "system" fn sent(code: i32, w: usize, l: isize) -> isize {
    if code == 0 {
        // SAFETY: with `HC_ACTION`, `l` is the message; of the first one,
        // `lparam` is a `WINDOWPOS`.
        let (m, goes) = unsafe {
            let m = &*(l as *const SentMsg);
            let goes = match m.message {
                // moved or sized: not both SWP_NOSIZE and SWP_NOMOVE
                0x47 => (*(m.lparam as *const WindowPos)).flags & 3 != 3,
                // moved: all that a child gets when what it is in scrolls
                0x03 => true,
                // inactive
                0x06 => m.wparam & 0xFFFF == 0,
                // hidden
                0x18 => m.wparam == 0,
                _ => false,
            };
            (m, goes)
        };
        if goes {
            // SAFETY: only asks.
            dismiss(|window| window.handle == m.hwnd || unsafe { IsChild(m.hwnd, window.handle) } != 0);
        }
    }
    // SAFETY: the parameters as they came.
    unsafe { CallNextHookEx(0, code, w, l) }
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    let done = owner_of(hwnd).and_then(|window| window.guarded(|window| of_popup(window, hwnd, message, w, l)).flatten());
    // SAFETY: the parameters of the message.
    done.unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, message, w, l) })
}

fn of_popup(window: &Rc<Window>, hwnd: Handle, message: u32, w: usize, l: isize) -> Option<isize> {
    let (at, root) = window.popups.try_borrow().ok()?.iter().find(|p| p.hwnd == hwnd).map(|p| (p.at, p.root))?;
    match message {
        // `MA_NOACTIVATE`
        0x21 => Some(3),
        // a tooltip lets the pointer through
        0x84 if root.is_none() => Some(-1),
        0x14 => Some(1),
        crate::WM_PAINT | crate::WM_PRINTCLIENT => {
            let mut paint = PaintStruct::default();
            let print = message == crate::WM_PRINTCLIENT;
            // SAFETY: the pair of calls around the painting of our window.
            let dc = if print { w as Handle } else { unsafe { BeginPaint(hwnd, &mut paint) } };
            if let (Ok(mut content), Ok(all)) = (window.content.try_borrow_mut(), window.popups.try_borrow())
                && let Some(p) = all.iter().find(|p| p.hwnd == hwnd)
                && (print || p.layered.is_none())
            {
                p.paint(&mut **content, dc, &[at]);
            }
            if !print {
                // SAFETY: as above.
                unsafe { EndPaint(hwnd, &paint) };
            }
            Some(0)
        }
        0x200..=0x209 => {
            let (x, y) = crate::point(l);
            window.mouse(hwnd, message, x + at[0], y + at[1]).then_some(0)
        }
        // the wheel, the pointer that left, the capture and the shape of the pointer
        0x20A | 0x2A3 | 0x215 | 0x20 => window.message(hwnd, message, w, l),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uui_scene::{Mask, MaskDepth};

    #[test]
    fn what_is_painted_tells_how_opaque_it_is() {
        let mut l = Layered::new(update_layered().unwrap(), (4, 2)).unwrap();
        // a solid pixel, a half covered one, and two with nothing
        l.paint([0, 0, 4, 2], |t| {
            t.fill([0, 0, 1, 2], 0x0020_40FF);
            t.mask(1, 0, &Mask { width: 1, height: 1, stride: 1, depth: MaskDepth::A8, bits: &[128] }, 0x00FF_FFFF);
        });
        // SAFETY: the image has eight pixels.
        let image = unsafe { std::slice::from_raw_parts(l.pixels, 8) };
        assert_eq!((image[0], image[4], image[2], image[5]), (0xFF20_40FF, 0xFF20_40FF, 0, 0));
        let (alpha, blue) = (image[1] >> 24, image[1] & 0xFF);
        assert!((126..=130).contains(&alpha) && blue == alpha, "{:08x}", image[1]);
        // only a part of it again
        l.paint([2, 0, 4, 1], |t| t.fill([0, 0, 4, 2], 0));
        // SAFETY: as above.
        let image = unsafe { std::slice::from_raw_parts(l.pixels, 8) };
        assert_eq!((image[0], image[2], image[3], image[6]), (0xFF20_40FF, 0xFF00_0000, 0xFF00_0000, 0));
    }
}
