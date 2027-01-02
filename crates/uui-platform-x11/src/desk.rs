// SPDX-License-Identifier: MPL-2.0

//! The display and what a desktop says on it: windows, their properties and messages, by the published conventions (ICCCM and "Extended Window Manager Hints").
//! Any window of the display may go at any moment, and then these answer nothing.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{CString, c_int, c_long, c_uchar, c_ulong, c_void};
use std::ptr::null_mut;

use uui_core::Rect;

use crate::sys::*;

/// A window of the display, ours or of another program.
pub type WindowId = u64;

/// The connection with the display. There is one in a program ([`desk`]).
pub struct Desk {
    pub(crate) d: Display,
    pub(crate) screen: c_int,
    root: Id,
    atoms: RefCell<HashMap<String, Id>>,
    /// A visual whose pixels have an opacity, and its colour map.
    pub(crate) clear: Option<(*mut c_void, Id)>,
    pub(crate) input: Cell<*mut c_void>,
    /// Time of the last event, which some requests must have.
    pub(crate) time: Cell<c_ulong>,
}

/// A window that is gone makes an error, and by default an error ends the program.
unsafe extern "C" fn ignore(_: Display, _: *mut c_void) -> c_int {
    0
}

thread_local!(static DESK: Cell<Option<&'static Desk>> = const { Cell::new(None) });

/// The display of `DISPLAY`, `None` when there is none. All is of the first thread that asks.
pub fn desk() -> Option<&'static Desk> {
    DESK.get().or_else(|| {
        // SAFETY: calls as published; the connection stays until the program ends.
        let desk = unsafe {
            setlocale(0, c"".as_ptr());
            let d = XOpenDisplay(std::ptr::null());
            if d.is_null() {
                return None;
            }
            XSetErrorHandler(ignore);
            XkbSetDetectableAutoRepeat(d, 1, null_mut());
            let (screen, root) = (XDefaultScreen(d), XDefaultRootWindow(d));
            let mut info = std::mem::zeroed::<VisualInfo>();
            // `TrueColor`, with the components where we have them
            let clear = (XMatchVisualInfo(d, screen, 32, 4, &mut info) != 0 && info.masks == [0xFF_0000, 0xFF00, 0xFF]).then(|| (info.visual, XCreateColormap(d, root, info.visual, 0)));
            XSetLocaleModifiers(c"".as_ptr());
            Desk { d, screen, root, atoms: RefCell::default(), clear, input: Cell::new(XOpenIM(d, null_mut(), null_mut(), null_mut())), time: Cell::new(0) }
        };
        DESK.set(Some(Box::leak(Box::new(desk))));
        DESK.get()
    })
}

impl Desk {
    /// The window that has all the others.
    pub fn root(&self) -> WindowId {
        self.root as WindowId
    }

    /// The number of a name.
    pub fn atom(&self, name: &str) -> u64 {
        if let Some(a) = self.atoms.borrow().get(name) {
            return *a as u64;
        }
        let text = CString::new(name).unwrap_or_default();
        // SAFETY: a text that ends in zero.
        let a = unsafe { XInternAtom(self.d, text.as_ptr(), 0) };
        self.atoms.borrow_mut().insert(name.into(), a);
        a as u64
    }

    /// The name of a number.
    pub fn atom_name(&self, atom: u64) -> String {
        // SAFETY: the text is copied and given back.
        unsafe {
            let p = XGetAtomName(self.d, atom as Id);
            if p.is_null() {
                return String::new();
            }
            let s = std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned();
            XFree(p.cast());
            s
        }
    }

    /// Width and height of the display.
    pub fn size(&self) -> (i32, i32) {
        // SAFETY: only asks; the numbers of the connection do not follow a change, so the root is asked.
        self.place(self.root()).map_or_else(|| unsafe { (XDisplayWidth(self.d, self.screen), XDisplayHeight(self.d, self.screen)) }, |r| (r[2], r[3]))
    }

    /// The screen without the bars, as the window manager says it.
    pub fn work_area(&self) -> Rect {
        let (w, h) = self.size();
        match self.numbers(self.root(), "_NET_WORKAREA")[..] {
            [x, y, ww, hh, ..] if ww > 0 && hh > 0 => [x as i32, y as i32, (x + ww) as i32, (y + hh) as i32],
            _ => [0, 0, w, h],
        }
    }

    /// Whether another program puts the windows together, so that they may have an opacity.
    pub fn is_composited(&self) -> bool {
        let name = format!("_NET_WM_CM_S{}", self.screen);
        // SAFETY: only asks.
        self.clear.is_some() && unsafe { XGetSelectionOwner(self.d, self.atom(&name) as Id) } != 0
    }

    /// The place of a window on the screen.
    pub fn place(&self, w: WindowId) -> Option<Rect> {
        let (mut root, mut child, mut at, mut size, mut more) = (0, 0, [0; 2], [0; 2], [0; 2]);
        // SAFETY: writes numbers that are here.
        unsafe {
            if XGetGeometry(self.d, w as Id, &mut root, &mut at[0], &mut at[1], &mut size[0], &mut size[1], &mut more[0], &mut more[1]) == 0 {
                return None;
            }
            XTranslateCoordinates(self.d, w as Id, self.root, 0, 0, &mut at[0], &mut at[1], &mut child);
        }
        Some([at[0], at[1], at[0] + size[0] as i32, at[1] + size[1] as i32])
    }

    /// The bytes of a property, of whatever kind, and how many bits each of its items has; those of 32 are 8 bytes each here where a `long` is so.
    fn raw(&self, w: WindowId, name: &str) -> Option<(Vec<u8>, i32, u64)> {
        let (mut kind, mut format, mut n, mut left, mut data) = (0, 0, 0, 0, null_mut());
        // SAFETY: what comes is copied by its own length, and given back.
        unsafe {
            if XGetWindowProperty(self.d, w as Id, self.atom(name) as Id, 0, 4 << 20, 0, 0, &mut kind, &mut format, &mut n, &mut left, &mut data) != 0 || data.is_null() {
                return None;
            }
            let each = match format {
                32 => size_of::<c_long>(),
                16 => 2,
                _ => 1,
            };
            let all = std::slice::from_raw_parts(data, n as usize * each).to_vec();
            XFree(data.cast());
            Some((all, format, kind as u64)).filter(|_| format != 0)
        }
    }

    /// Whether a window has a property, even an empty one.
    pub fn has(&self, w: WindowId, name: &str) -> bool {
        let (mut kind, mut format, mut n, mut left, mut data) = (0, 0, 0, 0, null_mut());
        // SAFETY: nothing is read of what comes, which is given back.
        unsafe {
            XGetWindowProperty(self.d, w as Id, self.atom(name) as Id, 0, 0, 0, 0, &mut kind, &mut format, &mut n, &mut left, &mut data);
            if !data.is_null() {
                XFree(data.cast());
            }
        }
        kind != 0
    }

    /// A property of numbers.
    pub fn numbers(&self, w: WindowId, name: &str) -> Vec<i64> {
        match self.raw(w, name) {
            Some((all, 32, _)) => all.chunks_exact(size_of::<c_long>()).map(|b| c_long::from_ne_bytes(b.try_into().unwrap_or_default()) as i64).collect(),
            _ => Vec::new(),
        }
    }

    /// A property of text.
    pub fn text(&self, w: WindowId, name: &str) -> Option<String> {
        let (all, _, kind) = self.raw(w, name).filter(|p| p.1 == 8)?;
        // an old one has a letter in each byte
        let latin = kind == 31 && std::str::from_utf8(&all).is_err();
        Some(if latin { all.iter().map(|b| *b as char).collect() } else { String::from_utf8_lossy(&all).into_owned() })
    }

    /// Writes a property of numbers; `kind` is the name of what they are, as `CARDINAL`.
    pub fn set_numbers(&self, w: WindowId, name: &str, kind: &str, all: &[i64]) {
        let all: Vec<c_long> = all.iter().map(|n| *n as c_long).collect();
        // SAFETY: as many numbers as told.
        unsafe { XChangeProperty(self.d, w as Id, self.atom(name) as Id, self.atom(kind) as Id, 32, 0, all.as_ptr().cast(), all.len() as c_int) };
    }

    /// Writes a property of text.
    pub fn set_text(&self, w: WindowId, name: &str, text: &str) {
        // SAFETY: as many bytes as told.
        unsafe { XChangeProperty(self.d, w as Id, self.atom(name) as Id, self.atom("UTF8_STRING") as Id, 8, 0, text.as_ptr(), text.len() as c_int) };
    }

    /// Takes a property away.
    pub fn forget(&self, w: WindowId, name: &str) {
        // SAFETY: a name of a property.
        unsafe { XDeleteProperty(self.d, w as Id, self.atom(name) as Id) };
    }

    /// Sends a message about `about` to `to`: to the root, it is for the window manager.
    pub fn tell(&self, to: WindowId, about: WindowId, name: &str, data: [i64; 5]) {
        let any = Any { kind: 33, serial: 0, sent: 1, display: self.d, window: about as Id };
        let mut e = XEvent { message: Message { any, atom: self.atom(name) as Id, format: 32, data: data.map(|d| d as c_long) } };
        // the window manager listens to these two of the root
        let mask = if to == self.root() { 1 << 20 | 1 << 19 } else { 0 };
        // SAFETY: an event that is here.
        unsafe {
            XSendEvent(self.d, to as Id, 0, mask, &mut e);
            XFlush(self.d);
        }
    }

    /// Asks to be told of the properties of a window, and of what happens to it.
    pub fn watch(&self, w: WindowId) {
        // SAFETY: `PropertyChangeMask` and `StructureNotifyMask`.
        unsafe { XSelectInput(self.d, w as Id, 1 << 22 | 1 << 17) };
    }

    /// Where the pointer is on the screen.
    pub fn pointer(&self) -> (i32, i32) {
        let (mut ids, mut at, mut mask) = ([0; 2], [0; 4], 0);
        let [root, child] = &mut ids;
        let [x, y, a, b] = &mut at;
        // SAFETY: writes numbers that are here.
        unsafe { XQueryPointer(self.d, self.root, root, child, x, y, a, b, &mut mask) };
        (at[0], at[1])
    }

    /// The pixels of a part of the screen, row by row; what is out of it is black.
    pub fn read(&self, r: Rect) -> Vec<u32> {
        let (w, h) = self.size();
        self.pixels(self.root(), r, [0, 0, w, h])
    }

    pub(crate) fn pixels(&self, from: WindowId, r: Rect, all: Rect) -> Vec<u32> {
        let wide = (r[2] - r[0]).max(0);
        let mut out = vec![0; (wide * (r[3] - r[1]).max(0)) as usize];
        let c = uui_core::shape::intersect(r, all);
        if uui_core::shape::is_empty(c) {
            return out;
        }
        // SAFETY: the image has as many rows as were asked, each as long as it says, and is given back. `IncludeInferiors` is how `XGetImage` reads the root.
        unsafe {
            let image = XGetImage(self.d, from as Id, c[0], c[1], (c[2] - c[0]) as u32, (c[3] - c[1]) as u32, !0, 2);
            if image.is_null() {
                return out;
            }
            if (*image).bits_per_pixel == 32 {
                for y in 0..c[3] - c[1] {
                    let row = (*image).data.offset((y * (*image).bytes_per_line) as isize).cast::<u32>();
                    let at = ((c[1] - r[1] + y) * wide + c[0] - r[0]) as usize;
                    let to = &mut out[at..at + (c[2] - c[0]) as usize];
                    to.iter_mut().enumerate().for_each(|(i, p)| *p = row.add(i).read_unaligned() & 0xFF_FFFF);
                }
            }
            XFree((*image).data.cast());
            XFree(image.cast());
        }
        out
    }

    /// The picture behind everything, where the program that showed it left it for others ([`Desk::set_wallpaper`]), and its size.
    pub fn wallpaper(&self) -> Option<(Vec<u32>, (i32, i32))> {
        let id = self.numbers(self.root(), "_XROOTPMAP_ID").first().copied().filter(|i| *i != 0)? as WindowId;
        let (mut root, mut numbers, mut size) = (0, [0; 2], [0; 4]);
        let ([x, y], [w, h, border, depth]) = (&mut numbers, &mut size);
        // SAFETY: writes numbers that are here.
        if unsafe { XGetGeometry(self.d, id as Id, &mut root, x, y, w, h, border, depth) } == 0 {
            return None;
        }
        let (w, h) = (size[0] as i32, size[1] as i32);
        Some((self.pixels(id, [0, 0, w, h], [0, 0, w, h]), (w, h)))
    }

    /// Shows a picture of the size of the screen behind everything, and leaves it there, where other programs look for it.
    pub fn set_wallpaper(&self, pixels: &[u32], (w, h): (i32, i32)) {
        // SAFETY: a connection of its own, so that the picture outlives this program; the one before is let go by its owner's number.
        unsafe {
            let d = XOpenDisplay(std::ptr::null());
            if d.is_null() || pixels.len() != (w * h) as usize {
                return;
            }
            let (screen, root) = (XDefaultScreen(d), XDefaultRootWindow(d));
            let depth = XDefaultDepth(d, screen) as u32;
            let pixmap = XCreatePixmap(d, root, w as u32, h as u32, depth);
            put(d, pixmap, XDefaultVisual(d, screen), depth, [0, 0, w, h], pixels);
            let before = self.numbers(self.root(), "ESETROOT_PMAP_ID");
            XSetWindowBackgroundPixmap(d, root, pixmap);
            XClearWindow(d, root);
            for name in ["_XROOTPMAP_ID", "ESETROOT_PMAP_ID"] {
                let id = pixmap as c_long;
                XChangeProperty(d, root, self.atom(name) as Id, self.atom("PIXMAP") as Id, 32, 0, (&raw const id).cast::<c_uchar>(), 1);
            }
            // `RetainPermanent`
            XSetCloseDownMode(d, 1);
            XSync(d, 0);
            if let Some(old) = before.first().filter(|o| **o != 0) {
                XKillClient(d, *old as Id);
            }
            XCloseDisplay(d);
        }
    }

    /// Asks for a key whatever window is in use: its keysym, and its modifiers as X has them (1 Shift, 4 Control, 8 Alt, 64 the Windows key).
    pub(crate) fn grab_key(&self, sym: u64, mods: u32) -> u32 {
        // SAFETY: only a request. With and without the two locks, for they count as modifiers.
        unsafe {
            let code = XKeysymToKeycode(self.d, sym as c_ulong);
            if code != 0 {
                for locks in [0, 2, 16, 18] {
                    XGrabKey(self.d, code.into(), mods | locks, self.root, 1, 1, 1);
                }
            }
            code.into()
        }
    }

    /// Becomes the owner of something that one program has, as `_NET_SYSTEM_TRAY_S0`; false when another one has it.
    pub fn own(&self, name: &str, w: WindowId, take: bool) -> bool {
        let atom = self.atom(name) as Id;
        // SAFETY: only requests.
        unsafe {
            if !take && XGetSelectionOwner(self.d, atom) != 0 {
                return false;
            }
            XSetSelectionOwner(self.d, atom, w as Id, self.time.get());
            XGetSelectionOwner(self.d, atom) == w as Id
        }
    }

    /// The window that owns something that one program has, if there is one.
    pub fn owner(&self, name: &str) -> Option<WindowId> {
        // SAFETY: only asks.
        let w = unsafe { XGetSelectionOwner(self.d, self.atom(name) as Id) };
        (w != 0).then_some(w as WindowId)
    }

    /// Whether some program owns it.
    pub fn is_owned(&self, name: &str) -> bool {
        self.owner(name).is_some()
    }

    /// The number of the screen, which is in the names of what one program owns.
    pub fn number(&self) -> i32 {
        self.screen
    }

    /// Puts a window of another program inside one of ours, as the icons of the older notification area. The system refuses one without an opacity in a parent that has it,
    /// when it is painted with what is behind it: then it goes into a window of ours between the two, which has this colour. That one is answered, to be given the next time.
    pub fn adopt(&self, child: WindowId, parent: WindowId, r: Rect, back: u32, between: Option<WindowId>) -> Option<WindowId> {
        let (w, h) = ((r[2] - r[0]).max(1) as u32, (r[3] - r[1]).max(1) as u32);
        let depth = |w: WindowId| {
            let (mut root, mut at, mut n) = (0, [0; 2], [0; 4]);
            let ([x, y], [a, b, c, depth]) = (&mut at, &mut n);
            // SAFETY: writes numbers that are here.
            unsafe { XGetGeometry(self.d, w as Id, &mut root, x, y, a, b, c, depth) };
            n[3]
        };
        // SAFETY: only requests.
        unsafe {
            if let Some(b) = between {
                XMoveResizeWindow(self.d, b as Id, r[0], r[1], w, h);
                return between;
            }
            XSelectInput(self.d, child as Id, 1 << 17 | 1 << 22);
            let between = (depth(child) != depth(parent)).then(|| {
                let mut a = Attributes { background: back as c_ulong, colormap: XDefaultColormap(self.d, self.screen), ..Attributes::default() };
                // the pixel behind, that of the border, and the colours
                XCreateWindow(self.d, parent as Id, r[0], r[1], w, h, 0, XDefaultDepth(self.d, self.screen), 1, XDefaultVisual(self.d, self.screen), 1 << 1 | 1 << 3 | 1 << 13, &mut a)
            });
            let (to, x, y) = between.map_or((parent as Id, r[0], r[1]), |b| (b, 0, 0));
            XReparentWindow(self.d, child as Id, to, x, y);
            XMoveResizeWindow(self.d, child as Id, x, y, w, h);
            XMapRaised(self.d, child as Id);
            between.iter().for_each(|b| _ = XMapRaised(self.d, *b));
            between.map(|b| b as WindowId)
        }
    }

    /// Takes away a window made by [`Desk::adopt`].
    pub fn discard(&self, w: WindowId) {
        // SAFETY: made by us.
        unsafe { XDestroyWindow(self.d, w as Id) };
    }

    /// The window right under the root that a window is in: that of the window manager around it, or itself.
    pub fn outer(&self, w: WindowId) -> WindowId {
        let mut at = w;
        for _ in 0..8 {
            let (mut root, mut parent, mut all, mut n) = (0, 0, null_mut(), 0);
            // SAFETY: the list is given back, not read.
            unsafe {
                if XQueryTree(self.d, at as Id, &mut root, &mut parent, &mut all, &mut n) == 0 {
                    return w;
                }
                if !all.is_null() {
                    XFree(all.cast());
                }
            }
            if parent == root || parent == 0 {
                return at;
            }
            at = parent as WindowId;
        }
        at
    }

    /// The windows of the display from the lowest to the highest.
    pub fn stack(&self) -> Vec<WindowId> {
        let (mut root, mut parent, mut all, mut n) = (0, 0, null_mut(), 0);
        // SAFETY: as many as told, copied and given back.
        unsafe {
            if XQueryTree(self.d, self.root, &mut root, &mut parent, &mut all, &mut n) == 0 || all.is_null() {
                return Vec::new();
            }
            let ids = std::slice::from_raw_parts(all, n as usize).iter().map(|w| *w as WindowId).collect();
            XFree(all.cast());
            ids
        }
    }

    /// Sends what waits.
    pub fn flush(&self) {
        // SAFETY: only that.
        unsafe { XFlush(self.d) };
    }
}

/// Copies pixels, `r` of something.
pub(crate) fn put(d: Display, to: Id, visual: *mut c_void, depth: u32, r: Rect, pixels: &[u32]) {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    debug_assert!(pixels.len() >= (w * h) as usize);
    // SAFETY: the picture has these rows; its pixels are ours, and are taken out before the system gives it back.
    unsafe {
        let gc = XCreateGC(d, to, 0, null_mut());
        let image = XCreateImage(d, visual, depth, 2, 0, pixels.as_ptr().cast_mut().cast(), w as u32, h as u32, 32, w * 4);
        if !image.is_null() {
            XPutImage(d, to, gc, image, 0, 0, r[0], r[1], w as u32, h as u32);
            (*image).data = null_mut();
            XFree(image.cast());
        }
        XFreeGC(d, gc);
    }
}
