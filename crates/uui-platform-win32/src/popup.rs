// SPDX-License-Identifier: MPL-2.0

//! The popups of a small window: a list, a menu, a calendar or a tooltip that
//! goes out of it is in a window of its own, which never takes the keyboard.

use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::rc::{Rc, Weak};
use std::sync::Once;

use uui_core::shape::{intersect, is_empty};
use uui_core::{ColorRole, NodeId, Offset, PopupLayer, Rect, Rgb, Slide, Target, beside};
use uui_render_soft::Pixels;

use crate::win::*;
use crate::{Content, Window, blit, paint_bands, slide};

const CLASS: &str = "UniversalUiPopup";

/// One of them.
pub struct Popup {
    pub hwnd: Handle,
    pub root: Option<NodeId>,
    /// Where it is, in the client area of the window it opened from.
    pub at: Rect,
    /// `None` where windows cannot be translucent.
    layered: Option<Layered>,
    /// It has closed, and is only seen on its way out.
    leaving: bool,
}

/// An image with the opacity of each pixel, as `UpdateLayeredWindow` takes it.
struct Layered {
    dc: Handle,
    bitmap: Handle,
    old: Handle,
    pixels: *mut u32,
    size: (i32, i32),
    update: UpdateLayered,
    /// How opaque all of it is, and how far from its place, as it was shown last.
    look: (u8, (i32, i32)),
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
            Some(Layered { dc, bitmap, old, pixels, size, update, look: (255, (0, 0)) })
        }
    }

    fn image(&mut self) -> &mut [u32] {
        // SAFETY: the bitmap has as many pixels, and GDI is done with them.
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.pixels, (self.size.0 * self.size.1) as usize)
        }
    }

    /// Paints `r`, in the coordinates of the image. The tree paints nothing
    /// where the popup has nothing, so the same drawing over black and over white
    /// tells how opaque each pixel is: over black it is the colour already
    /// multiplied by it. What is in `opaque` is known to be so, and is painted once.
    fn paint(&mut self, r: Rect, opaque: Rect, mut draw: impl FnMut(&mut dyn Target)) {
        let size = self.size;
        let image = self.image();
        let at = |x: i32, y: i32| (y * size.0 + x) as usize;
        let mut over = |pixels: &mut [u32], r: Rect, back: Rgb| {
            pixels.fill(back);
            draw(&mut Pixels::part(pixels, r, size));
        };
        let buffer = |r: Rect| vec![0; ((r[2] - r[0]) * (r[3] - r[1])) as usize];
        if r[2] - r[0] == size.0 {
            // the rows are those of the image: as when it opens
            over(&mut image[at(0, r[1])..at(0, r[3])], r, 0);
        } else {
            let mut black = buffer(r);
            over(&mut black, r, 0);
            (r[1]..r[3]).zip(black.chunks((r[2] - r[0]) as usize)).for_each(|(y, row)| image[at(r[0], y)..at(r[2], y)].copy_from_slice(row));
        }
        for q in beside(r, opaque).into_iter().filter(|q| !is_empty(*q)) {
            let mut white = buffer(q);
            over(&mut white, q, 0x00FF_FFFF);
            for (y, row) in (q[1]..q[3]).zip(white.chunks((q[2] - q[0]) as usize)) {
                for (p, white) in image[at(q[0], y)..at(q[2], y)].iter_mut().zip(row) {
                    let less = |shift: u32| (white >> shift & 0xFF).saturating_sub(*p >> shift & 0xFF);
                    let alpha = 255 - less(16).max(less(8)).max(less(0));
                    // a channel is never more than the opacity
                    let channel = |shift: u32| (*p >> shift & 0xFF).min(alpha) << shift;
                    *p = alpha << 24 | channel(16) | channel(8) | channel(0);
                }
            }
        }
        let c = intersect(r, opaque);
        (c[1]..c[3]).for_each(|y| image[at(c[0], y)..at(c[2].max(c[0]), y)].iter_mut().for_each(|p| *p |= 0xFF00_0000));
    }

    fn show(&self, hwnd: Handle, at: [i32; 2]) {
        let size = [self.size.0, self.size.1];
        // `BLENDFUNCTION`: over, no flags, this much of it, with the opacity of each pixel
        let blend = 0x0100_0000 | u32::from(self.look.0) << 16;
        let at = [at[0] + self.look.1.0, at[1] + self.look.1.1];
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
            // the program may have asked for it in every window
            take_mirroring(hwnd);
            (hwnd != 0).then_some(Popup { hwnd, root: p.root, at: [0; 4], layered: None, leaving: false })
        }
    }

    /// Most pixels of an image that is kept while the popup is closed: 256 KB.
    const KEPT: i32 = 64 * 1024;

    /// It has closed. Its window waits hidden for the next one: making a window costs more than all the rest of opening
    /// a list. So does its image, unless it is large: the one that opens next is most times the same list.
    fn rest(mut self, window: &Window) {
        // SAFETY: our window, in its thread. SWP_HIDEWINDOW, and nothing else of it
        unsafe {
            // what a window that is destroyed gives back
            if GetCapture() == self.hwnd {
                ReleaseCapture();
            }
            SetWindowPos(self.hwnd, 0, 0, 0, 0, 0, 0x297);
        }
        self.at = [0; 4];
        self.layered = self.layered.take().filter(|l| l.size.0 * l.size.1 <= Popup::KEPT);
        window.spare.set(Some(self));
    }

    /// The one that waits, or a new one.
    fn open(window: &Window, p: &PopupLayer) -> Option<Popup> {
        // SAFETY: only asks. `GW_OWNER`: the control may be in another form by now
        let mut old = window.spare.take().filter(|o| unsafe { GetWindow(o.hwnd, 4) } == root_of(window.handle));
        old.iter_mut().for_each(|o| o.root = p.root);
        old.or_else(|| Popup::new(window.handle, p))
    }

    /// Puts it in its place, moves what scrolled and paints what changed.
    fn update(&mut self, window: &Window, content: &mut dyn Content, p: &PopupLayer, slides: &[Slide], damage: &[Rect]) {
        let translucent = update_layered();
        let r = if translucent.is_some() { p.rect } else { p.body };
        let size = (r[2] - r[0], r[3] - r[1]);
        let slides = slides.iter().filter(|s| s.root.is_some() && s.root == p.root);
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
                let mut rects = if moved { vec![r] } else { damage.to_vec() };
                for s in slides.filter(|_| !moved) {
                    slide::slide(self.hwnd, dc, s, (r[0], r[1]), &mut rects);
                }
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
        // an opacity or a place costs no paint: the system has the image
        let look = (p.opacity, p.offset);
        let mut painted = std::mem::replace(&mut layered.look, look) != look;
        for s in slides.filter(|_| !new && !moved) {
            painted = true;
            let from = s.from();
            uui_render_soft::slide(layered.image(), size.0 as usize, [from[0] - r[0], from[1] - r[1], from[2] - r[0], from[3] - r[1]], s.dx, s.dy);
        }
        let c = content.ui().popup_cover(p.root);
        let opaque = [c[0] - r[0], c[1] - r[1], c[2] - r[0], c[3] - r[1]];
        for part in parts.iter().map(|d| intersect(*d, r)).filter(|d| !is_empty(*d)) {
            painted = true;
            let part = [part[0] - r[0], part[1] - r[1], part[2] - r[0], part[3] - r[1]];
            layered.paint(part, opaque, |t| content.ui().paint_popup(p.root, &mut Offset { target: t, x: r[0], y: r[1] }));
        }
        if painted {
            layered.show(self.hwnd, corner);
        }
        if self.leaving != p.leaving {
            self.leaving = p.leaving;
            // SAFETY: a style of our window, `GWL_EXSTYLE`. With `WS_EX_TRANSPARENT` a layered
            // one lets the pointer through, to the windows of other programs too.
            unsafe {
                let style = GetWindowLongW(self.hwnd, -20);
                SetWindowLongW(self.hwnd, -20, if p.leaving { style | 0x20 } else { style & !0x20 });
            }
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
        let _palette = crate::colors::Palette::select(dc, content.ui().env.style.palette());
        paint_bands(size, &parts, back, |t| content.ui().paint_popup(self.root, &mut Offset { target: t, x, y }), |r, pixels| blit(dc, r, pixels));
    }
}

/// The popups follow those of the tree; `slides` and `damage` are what scrolled and changed in all.
pub fn follow(window: &Window, content: &mut dyn Content, slides: &[Slide], damage: &[Rect]) {
    if !window.options.child {
        return;
    }
    let mut wanted = content.ui().popups();
    if update_layered().is_none() {
        // there at once, and gone at once
        wanted.retain(|p| !p.leaving);
    }
    let mut open = window.popups.borrow_mut();
    let gone: Vec<Popup> = {
        let (keep, gone) = std::mem::take(&mut *open).into_iter().partition(|o| wanted.iter().any(|w| w.root == o.root));
        *open = keep;
        gone
    };
    for p in &wanted {
        // one that nobody saw does not come only to go
        let at = open.iter().position(|o| o.root == p.root).or_else(|| {
            if p.leaving {
                return None;
            }
            let new = Popup::open(window, p)?;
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
            open[at].update(window, content, p, slides, damage);
        }
    }
    drop(open);
    OWNERS.with_borrow_mut(|all| all.retain(|o| !gone.iter().any(|g| g.hwnd == o.0)));
    gone.into_iter().for_each(|p| p.rest(window));
    window.watching.set(wanted.iter().any(|p| p.light));
    window.going.set(wanted.iter().any(|p| p.leaving));
    watch(window);
}

/// Closes all of them, with the window.
pub fn close(window: &Window) {
    let gone = std::mem::take(&mut *window.popups.borrow_mut());
    OWNERS.with_borrow_mut(|all| all.retain(|o| !o.1.ptr_eq(&window.me)));
    drop((gone, window.spare.take()));
    window.watching.set(false);
    window.going.set(false);
    watch(window);
}

thread_local! {
    /// The window each popup of this thread opened from.
    static OWNERS: RefCell<Vec<(Handle, Weak<Window>)>> = const { RefCell::new(Vec::new()) };
    /// Windows with something open that a press elsewhere closes, or on its way out, and the hooks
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
        if window.watching.get() || window.going.get() {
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

/// Closes what is open in the windows that pass the test; `now`, with nothing of it on
/// its way.
fn dismiss(now: bool, test: impl Fn(&Window) -> bool) {
    let all: Vec<Rc<Window>> = WATCHED.with_borrow(|all| all.iter().filter_map(Weak::upgrade).collect());
    for window in all.into_iter().filter(|w| test(w)) {
        window.guarded(|w| {
            w.change(|c| {
                c.ui().dismiss_light();
                if now {
                    c.ui().settle();
                }
            })
        });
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
            dismiss(false, |window| window.handle != m.hwnd && window.popups.try_borrow().is_ok_and(|all| all.iter().all(|p| p.hwnd != m.hwnd)));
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
            // what it was beside is somewhere else, or not there; not so when it is only inactive
            // SAFETY: only asks.
            dismiss(m.message != 0x06, |window| window.handle == m.hwnd || unsafe { IsChild(m.hwnd, window.handle) } != 0);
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
    let (at, root, leaving) = window.popups.try_borrow().ok()?.iter().find(|p| p.hwnd == hwnd).map(|p| (p.at, p.root, p.leaving))?;
    match message {
        // `MA_NOACTIVATE`
        0x21 => Some(3),
        // a tooltip lets the pointer through
        0x84 if root.is_none() || leaving => Some(-1),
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
        l.paint([0, 0, 4, 2], [0; 4], |t| {
            t.fill([0, 0, 1, 2], 0x0020_40FF);
            t.mask(1, 0, &Mask { width: 1, height: 1, stride: 1, depth: MaskDepth::A8, bits: &[128] }, 0x00FF_FFFF);
        });
        // SAFETY: the image has eight pixels.
        let image = unsafe { std::slice::from_raw_parts(l.pixels, 8) };
        assert_eq!((image[0], image[4], image[2], image[5]), (0xFF20_40FF, 0xFF20_40FF, 0, 0));
        let (alpha, blue) = (image[1] >> 24, image[1] & 0xFF);
        assert!((126..=130).contains(&alpha) && blue == alpha, "{:08x}", image[1]);
        // only a part of it again
        l.paint([2, 0, 4, 1], [3, 0, 4, 2], |t| t.fill([0, 0, 4, 2], 0));
        // SAFETY: as above.
        let image = unsafe { std::slice::from_raw_parts(l.pixels, 8) };
        assert_eq!((image[0], image[2], image[3], image[6]), (0xFF20_40FF, 0xFF00_0000, 0xFF00_0000, 0));
    }

    use uui_core::{Anchor, Env, Extent, Flex, Layer, Measure, Paint, Scale, Scroll, Ui, UiEvent, Widget};
    use uui_docs::{Choice, EXAMPLES, THEMES, make};
    use uui_testkit::{BlockText, Plain};

    use crate::{Options, Surface};

    type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

    struct Tree(Ui, Handler);

    impl Content for Tree {
        fn ui(&mut self) -> &mut Ui {
            &mut self.0
        }
        fn pump(&mut self) {
            while let Some(event) = self.0.poll() {
                (self.1)(&mut self.0, event);
            }
            // the clipboard is that of the user
            self.0.take_copied();
            if self.0.wants_paste() {
                self.0.paste("pasted");
            }
        }
    }

    /// A control out of the screen, and so are its popups.
    fn control(ui: Ui, handler: Handler, size: (i32, i32)) -> Surface {
        // SAFETY: a window of this thread, WS_POPUP and WS_VISIBLE, never active.
        let hwnd = unsafe { CreateWindowExW(0x0800_0080, wide("STATIC").as_ptr(), null(), 0x9000_0000, -9000, -8000, size.0, size.1, 0, 0, 0, null()) };
        assert_ne!(hwnd, 0);
        Surface::attach(hwnd, Box::new(Tree(ui, handler)), Options { child: true, quiet: true, scale: Some(Scale::ONE), ..Options::default() })
    }

    /// Every popup has the image of a whole paint; how many there are.
    fn check(s: &Surface) -> Result<usize, String> {
        let window = &s.0;
        s.input(|_| {});
        assert!(!s.is_broken());
        let mut content = window.content.borrow_mut();
        let mut all = window.popups.borrow_mut();
        for p in all.iter_mut() {
            let (at, root) = (p.at, p.root);
            let kept = p.layered.as_mut().unwrap();
            let mut whole = Layered::new(kept.update, kept.size).unwrap();
            whole.paint([0, 0, kept.size.0, kept.size.1], [0; 4], |t| content.ui().paint_popup(root, &mut Offset { target: t, x: at[0], y: at[1] }));
            let w = kept.size.0 as usize;
            if let Some(i) = whole.image().iter().zip(kept.image()).position(|p| p.0 != p.1) {
                return Err(format!("at {}, {} of {at:?}: {:08x} and not {:08x}", i % w, i / w, kept.image()[i], whole.image()[i]));
            }
        }
        Ok(all.len())
    }

    /// Rows that note how many pixels were asked of them.
    struct Rows(Rc<Cell<i32>>);

    impl Widget for Rows {
        fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
            (150, 3000)
        }
        fn paint(&self, cx: &mut Paint<'_>) {
            let (r, clip) = (cx.rect, intersect(cx.target.clip(), cx.rect));
            self.0.set(self.0.get() + (clip[2] - clip[0]) * (clip[3] - clip[1]));
            for y in clip[1]..clip[3] {
                cx.target.fill([r[0], y, r[2], y + 1], ((y - r[1]) as u32 * 977) & 0x00FF_FFFF);
            }
        }
    }

    /// The surface of a popup, of one colour, with what is in it 200 high.
    struct Sheet;

    impl Widget for Sheet {
        fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
            cx.kids().for_each(|k| _ = cx.child(k, (150, 200)));
            (150.min(max.0), 200)
        }
        fn arrange(&self, cx: &mut uui_core::Arrange<'_>, r: Rect) {
            cx.kids().for_each(|k| cx.place(k, r));
        }
        fn paint(&self, cx: &mut Paint<'_>) {
            cx.target.fill(cx.rect, 0x00FF_FFFF);
        }
    }

    #[test]
    fn a_popup_moves_its_image() {
        let style = || Box::new(Plain::default());
        let painted = Rc::new(Cell::new(0));
        let mut ui = uui_testkit::ui(style(), style(), (100, 60), Flex::column());
        ui.set_system_motion(false);
        let s = control(ui, Box::new(|_, _| {}), (100, 60));
        s.input(|c| {
            let ui = c.ui();
            let layer = ui.open_layer(Box::new(Sheet), Layer { anchor: Anchor::At(20, 40), modal: false, light: true, takes_focus: false }, None);
            let scroll = ui.add(layer, Scroll::new());
            ui.add(scroll, Rows(painted.clone()));
        });
        assert_eq!(check(&s), Ok(1));
        for turn in [30, 48, -20, 60] {
            painted.set(0);
            assert_eq!(s.input(|c| c.ui().wheel(60, 100, turn)), Some(true));
            let n = painted.get();
            assert_eq!(check(&s), Ok(1));
            // over black and over white
            println!("{turn}: painted {n} of {} pixels", 2 * 150 * 200);
            assert!(n > 0 && n <= 2 * 200 * (turn.abs() + 10), "{n} for {turn}");
        }
        s.detach();
        // SAFETY: ours.
        unsafe { DestroyWindow(s.handle()) };
    }

    /// The window of one that closed serves the next one, of another size, and goes with the surface.
    #[test]
    fn the_window_of_a_closed_popup_is_used_again() {
        let style = || Box::new(Plain::default());
        let mut ui = uui_testkit::ui(style(), style(), (100, 60), Flex::column());
        ui.set_system_motion(false);
        let s = control(ui, Box::new(|_, _| {}), (100, 60));
        // SAFETY: only asks.
        let seen = |hwnd| unsafe { IsWindowVisible(hwnd) != 0 };
        let mut windows = Vec::new();
        for x in [20, -30] {
            s.input(|c| {
                let layer = c.ui().open_layer(Box::new(Sheet), Layer { anchor: Anchor::At(x, 40), modal: false, light: true, takes_focus: false }, None);
                c.ui().add(layer, Rows(Rc::default()));
            });
            assert_eq!(check(&s), Ok(1));
            let hwnd = s.popups()[0];
            // SAFETY: writes one rectangle.
            let left = unsafe {
                let mut r = [0; 4];
                GetWindowRect(hwnd, &mut r);
                r[0]
            };
            assert!(seen(hwnd) && left == s.0.popups.borrow()[0].at[0] - 9000);
            windows.push(hwnd);
            s.input(|c| c.ui().dismiss_light());
            assert!(s.popups().is_empty() && !seen(hwnd));
        }
        assert_eq!(windows[0], windows[1]);
        s.detach();
        // SAFETY: only asks: `GW_OWNER` of a window that is gone. The other one is ours.
        unsafe {
            assert_eq!(GetWindow(windows[0], 4), 0);
            DestroyWindow(s.handle());
        }
    }

    fn roll(dice: &mut u64, sides: i32) -> i32 {
        *dice = dice.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        ((*dice >> 33) as i32) % sides.max(1)
    }

    fn walk(example: usize, theme: usize, seed: u64) -> Result<usize, String> {
        let mut dice = seed * 1300 + (example * 50 + theme) as u64;
        let (controls, frame) = make(&Choice { style: theme, frame: theme, ..Choice::default() });
        let e = &EXAMPLES[example];
        let mut ui = Ui::new(Env::new(controls, frame, Box::<BlockText>::default()), Flex::column().pad(16).gap(12));
        let root = ui.root();
        let handler = (e.build)(&mut ui, root);
        let rtl = roll(&mut dice, 2) == 0;
        ui.set_direction(if rtl { uui_core::Direction::Rtl } else { uui_core::Direction::Ltr });
        ui.set_motion(if roll(&mut dice, 2) == 0 { uui_core::Motion::On } else { uui_core::Motion::Off });
        let size = (e.size.0.min(640), if e.size.1 == 0 { 300 } else { e.size.1 });
        let s = control(ui, handler, size);
        s.pretend_focus();
        let (mut down, mut open, mut done) = (None, 0, Vec::new());
        for _ in 0..120 {
            // in a popup, most of the times
            let r = s.0.popups.borrow().iter().find(|p| p.root.is_some()).map(|p| p.at).filter(|_| roll(&mut dice, 5) > 0).unwrap_or([0, 0, size.0, size.1]);
            let (x, y) = down.unwrap_or((r[0] + roll(&mut dice, r[2] - r[0]), r[1] + roll(&mut dice, r[3] - r[1])));
            let step = roll(&mut dice, 12);
            done.push((step, x, y));
            let l = ((y << 16) | (x & 0xFFFF)) as isize;
            let key = [0x22, 0x22, 0x21, 0x23, 0x24, 0x28, 0x28, 0x26, 0x09, 0x1B][roll(&mut dice, 10) as usize];
            match step {
                _ if down.is_some() => {
                    down = None;
                    s.message(s.handle(), 0x202, 0, l);
                }
                0..=2 if open == 0 => {
                    down = Some((x, y));
                    s.message(s.handle(), 0x201, 0, l);
                }
                0 if roll(&mut dice, 3) == 0 => {
                    down = Some((x, y));
                    s.message(s.handle(), 0x201, 0, l);
                }
                0..=6 => _ = s.input(|c| c.ui().wheel(x, y, [48, 48, -48, 20, 3, 300][roll(&mut dice, 6) as usize])),
                7 | 8 => _ = s.message(s.handle(), 0x200, 0, l),
                9 => _ = s.message(s.handle(), 0x100, key, 0),
                10 => _ = s.change(|c| c.ui().wheel(x, y, 30)),
                _ => std::thread::sleep(std::time::Duration::from_millis(5)),
            }
            open = check(&s).map_err(|what| format!("{} in {}, rtl {rtl}, seed {seed}: {what}; after {:?}", e.id, THEMES[theme].id, &done[done.len().saturating_sub(8)..]))?;
        }
        s.detach();
        // SAFETY: ours.
        unsafe { DestroyWindow(s.handle()) };
        Ok(open)
    }

    #[test]
    fn popups_have_the_image_of_a_whole_paint() {
        let seed = std::env::var("UUI_SEED").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1);
        let mut wrong = Vec::new();
        for (example, e) in EXAMPLES.iter().enumerate() {
            // those with something that opens
            if ["text_fields", "text_areas", "selects", "dates", "lists", "bars", "menus", "dialogs", "window_notes", "window_editor", "settings"].contains(&e.id) {
                for theme in (0..THEMES.len()).filter(|t| (t + seed as usize).is_multiple_of(3)) {
                    wrong.extend(walk(example, theme, seed).err());
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
