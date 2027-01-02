// SPDX-License-Identifier: MPL-2.0

//! What is used of Xlib and of its extensions, by their published interfaces ("Xlib - C Language X Interface").

use std::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ulong, c_ushort, c_void};

pub type Display = *mut c_void;
pub type Id = c_ulong;

/// `XSetWindowAttributes`.
#[repr(C)]
#[derive(Default)]
pub struct Attributes {
    pub background_pixmap: Id,
    pub background: c_ulong,
    pub border_pixmap: Id,
    pub border: c_ulong,
    pub gravity: [c_int; 2],
    pub backing: c_int,
    pub planes: [c_ulong; 2],
    pub save_under: c_int,
    pub events: c_long,
    pub not_passed: c_long,
    pub redirect: c_int,
    pub colormap: Id,
    pub cursor: Id,
}

/// `XVisualInfo`.
#[repr(C)]
pub struct VisualInfo {
    pub visual: *mut c_void,
    pub id: c_ulong,
    pub screen: c_int,
    pub depth: c_int,
    pub class: c_int,
    pub masks: [c_ulong; 3],
    pub colormap_size: c_int,
    pub bits: c_int,
}

/// `XImage`, up to what is read.
#[repr(C)]
pub struct Picture {
    pub width: c_int,
    pub height: c_int,
    offset: c_int,
    format: c_int,
    pub data: *mut c_char,
    byte_order: c_int,
    unit: c_int,
    bit_order: c_int,
    pad: c_int,
    depth: c_int,
    pub bytes_per_line: c_int,
    pub bits_per_pixel: c_int,
}

/// `XEvent`: 24 longs, read by the kind, which is the first number.
#[repr(C)]
#[derive(Clone, Copy)]
pub union XEvent {
    pub kind: c_int,
    pub any: Any,
    pub key: KeyEvent,
    pub configure: Configure,
    pub expose: Expose,
    pub property: Property,
    pub message: Message,
    pub request: Request,
    pub selection: Selected,
    pub crossing: Crossing,
    pub focus: Focus,
    pub room: [c_long; 24],
}

impl Default for XEvent {
    fn default() -> XEvent {
        XEvent { room: [0; 24] }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Any {
    pub kind: c_int,
    pub serial: c_ulong,
    pub sent: c_int,
    pub display: Display,
    pub window: Id,
}

/// `XKeyEvent`, and `XButtonEvent` and `XMotionEvent`, which are the same up to the code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyEvent {
    pub any: Any,
    pub root: Id,
    pub child: Id,
    pub time: c_ulong,
    pub x: c_int,
    pub y: c_int,
    pub x_root: c_int,
    pub y_root: c_int,
    pub state: c_uint,
    pub code: c_uint,
    pub same_screen: c_int,
}

/// `XFocusChangeEvent`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Focus {
    pub any: Any,
    pub mode: c_int,
    pub detail: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Crossing {
    pub any: Any,
    pub root: Id,
    pub child: Id,
    pub time: c_ulong,
    pub place: [c_int; 4],
    pub mode: c_int,
    pub detail: c_int,
}

/// `XConfigureEvent`; `any.window` is who is told, and `window` is the one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Configure {
    pub any: Any,
    pub window: Id,
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
    pub border: c_int,
    pub above: Id,
    pub override_redirect: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expose {
    pub any: Any,
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
    pub count: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Property {
    pub any: Any,
    pub atom: Id,
    pub time: c_ulong,
    pub state: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    pub any: Any,
    pub atom: Id,
    pub format: c_int,
    pub data: [c_long; 5],
}

/// `XSelectionRequestEvent`; `any.window` is the owner.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request {
    pub any: Any,
    pub requestor: Id,
    pub selection: Id,
    pub target: Id,
    pub property: Id,
    pub time: c_ulong,
}

/// `XSelectionEvent`; `any.window` is who asked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Selected {
    pub any: Any,
    pub selection: Id,
    pub target: Id,
    pub property: Id,
    pub time: c_ulong,
}

/// `XRectangle`.
#[repr(C)]
pub struct Rectangle {
    pub x: c_short,
    pub y: c_short,
    pub width: c_ushort,
    pub height: c_ushort,
}

/// `XSizeHints`.
#[repr(C)]
#[derive(Default)]
pub struct SizeHints {
    pub flags: c_long,
    pub place: [c_int; 4],
    pub least: [c_int; 2],
    pub most: [c_int; 2],
    pub rest: [c_int; 9],
}

/// `XErrorEvent`, not read.
pub type ErrorHandler = unsafe extern "C" fn(Display, *mut c_void) -> c_int;

#[link(name = "X11")]
unsafe extern "C" {
    pub fn XOpenDisplay(name: *const c_char) -> Display;
    pub fn XCloseDisplay(d: Display) -> c_int;
    pub fn XSetErrorHandler(f: ErrorHandler) -> *mut c_void;
    pub fn XDefaultScreen(d: Display) -> c_int;
    pub fn XDefaultRootWindow(d: Display) -> Id;
    pub fn XDefaultVisual(d: Display, screen: c_int) -> *mut c_void;
    pub fn XDefaultDepth(d: Display, screen: c_int) -> c_int;
    pub fn XDefaultColormap(d: Display, screen: c_int) -> Id;
    pub fn XDisplayWidth(d: Display, screen: c_int) -> c_int;
    pub fn XDisplayHeight(d: Display, screen: c_int) -> c_int;
    pub fn XConnectionNumber(d: Display) -> c_int;
    pub fn XMatchVisualInfo(d: Display, screen: c_int, depth: c_int, class: c_int, out: *mut VisualInfo) -> c_int;
    pub fn XCreateColormap(d: Display, w: Id, visual: *mut c_void, alloc: c_int) -> Id;
    pub fn XCreateWindow(d: Display, parent: Id, x: c_int, y: c_int, w: c_uint, h: c_uint, border: c_uint, depth: c_int, class: c_uint, visual: *mut c_void, mask: c_ulong, a: *mut Attributes) -> Id;
    pub fn XDestroyWindow(d: Display, w: Id) -> c_int;
    pub fn XMapRaised(d: Display, w: Id) -> c_int;
    pub fn XMoveResizeWindow(d: Display, w: Id, x: c_int, y: c_int, width: c_uint, height: c_uint) -> c_int;
    pub fn XLowerWindow(d: Display, w: Id) -> c_int;
    pub fn XIconifyWindow(d: Display, w: Id, screen: c_int) -> c_int;
    pub fn XReparentWindow(d: Display, w: Id, parent: Id, x: c_int, y: c_int) -> c_int;
    pub fn XSelectInput(d: Display, w: Id, events: c_long) -> c_int;
    pub fn XInternAtom(d: Display, name: *const c_char, only_if: c_int) -> Id;
    pub fn XGetAtomName(d: Display, atom: Id) -> *mut c_char;
    pub fn XChangeProperty(d: Display, w: Id, name: Id, kind: Id, format: c_int, mode: c_int, data: *const c_uchar, n: c_int) -> c_int;
    pub fn XDeleteProperty(d: Display, w: Id, name: Id) -> c_int;
    pub fn XGetWindowProperty(d: Display, w: Id, name: Id, from: c_long, len: c_long, delete: c_int, kind: Id, actual: *mut Id, format: *mut c_int, n: *mut c_ulong, left: *mut c_ulong, data: *mut *mut c_uchar) -> c_int;
    pub fn XFree(p: *mut c_void) -> c_int;
    pub fn XSetWMNormalHints(d: Display, w: Id, hints: *const SizeHints);
    pub fn XSetClassHint(d: Display, w: Id, names: *const [*const c_char; 2]) -> c_int;
    pub fn XSendEvent(d: Display, w: Id, pass: c_int, mask: c_long, e: *mut XEvent) -> c_int;
    pub fn XPending(d: Display) -> c_int;
    pub fn XNextEvent(d: Display, e: *mut XEvent) -> c_int;
    pub fn XCheckTypedWindowEvent(d: Display, w: Id, kind: c_int, e: *mut XEvent) -> c_int;
    pub fn XFilterEvent(e: *mut XEvent, w: Id) -> c_int;
    pub fn XFlush(d: Display) -> c_int;
    pub fn XSync(d: Display, discard: c_int) -> c_int;
    pub fn XTranslateCoordinates(d: Display, from: Id, to: Id, x: c_int, y: c_int, to_x: *mut c_int, to_y: *mut c_int, child: *mut Id) -> c_int;
    pub fn XGetGeometry(d: Display, w: Id, root: *mut Id, x: *mut c_int, y: *mut c_int, width: *mut c_uint, height: *mut c_uint, border: *mut c_uint, depth: *mut c_uint) -> c_int;
    pub fn XQueryPointer(d: Display, w: Id, root: *mut Id, child: *mut Id, rx: *mut c_int, ry: *mut c_int, x: *mut c_int, y: *mut c_int, mask: *mut c_uint) -> c_int;
    pub fn XQueryTree(d: Display, w: Id, root: *mut Id, parent: *mut Id, children: *mut *mut Id, n: *mut c_uint) -> c_int;
    pub fn XCreateGC(d: Display, w: Id, mask: c_ulong, values: *mut c_void) -> *mut c_void;
    pub fn XFreeGC(d: Display, gc: *mut c_void) -> c_int;
    pub fn XCreateImage(d: Display, visual: *mut c_void, depth: c_uint, format: c_int, offset: c_int, data: *mut c_char, w: c_uint, h: c_uint, pad: c_int, line: c_int) -> *mut Picture;
    pub fn XPutImage(d: Display, w: Id, gc: *mut c_void, image: *mut Picture, sx: c_int, sy: c_int, x: c_int, y: c_int, width: c_uint, height: c_uint) -> c_int;
    pub fn XGetImage(d: Display, w: Id, x: c_int, y: c_int, width: c_uint, height: c_uint, planes: c_ulong, format: c_int) -> *mut Picture;
    pub fn XCreatePixmap(d: Display, w: Id, width: c_uint, height: c_uint, depth: c_uint) -> Id;
    pub fn XFreePixmap(d: Display, p: Id) -> c_int;
    pub fn XSetWindowBackgroundPixmap(d: Display, w: Id, p: Id) -> c_int;
    pub fn XClearWindow(d: Display, w: Id) -> c_int;
    pub fn XSetCloseDownMode(d: Display, mode: c_int) -> c_int;
    pub fn XKillClient(d: Display, resource: Id) -> c_int;
    pub fn XGrabPointer(d: Display, w: Id, own: c_int, mask: c_uint, pointer: c_int, keyboard: c_int, within: Id, cursor: Id, time: c_ulong) -> c_int;
    pub fn XUngrabPointer(d: Display, time: c_ulong) -> c_int;
    pub fn XGrabKeyboard(d: Display, w: Id, own: c_int, pointer: c_int, keyboard: c_int, time: c_ulong) -> c_int;
    pub fn XUngrabKeyboard(d: Display, time: c_ulong) -> c_int;
    pub fn XGrabKey(d: Display, code: c_int, mods: c_uint, w: Id, own: c_int, pointer: c_int, keyboard: c_int) -> c_int;
    pub fn XKeysymToKeycode(d: Display, sym: c_ulong) -> c_uchar;
    pub fn XLookupKeysym(e: *mut KeyEvent, index: c_int) -> c_ulong;
    pub fn XLookupString(e: *mut KeyEvent, out: *mut c_char, room: c_int, sym: *mut c_ulong, state: *mut c_void) -> c_int;
    pub fn XOpenIM(d: Display, db: *mut c_void, name: *mut c_char, class: *mut c_char) -> *mut c_void;
    pub fn XSetLocaleModifiers(list: *const c_char) -> *mut c_char;
    pub fn XCreateIC(im: *mut c_void, ...) -> *mut c_void;
    pub fn XDestroyIC(ic: *mut c_void);
    pub fn XSetICFocus(ic: *mut c_void);
    pub fn Xutf8LookupString(ic: *mut c_void, e: *mut KeyEvent, out: *mut c_char, room: c_int, sym: *mut c_ulong, status: *mut c_int) -> c_int;
    pub fn XCreateFontCursor(d: Display, shape: c_uint) -> Id;
    pub fn XDefineCursor(d: Display, w: Id, cursor: Id) -> c_int;
    pub fn XSetSelectionOwner(d: Display, selection: Id, w: Id, time: c_ulong) -> c_int;
    pub fn XGetSelectionOwner(d: Display, selection: Id) -> Id;
    pub fn XConvertSelection(d: Display, selection: Id, target: Id, property: Id, w: Id, time: c_ulong) -> c_int;
    pub fn XkbSetDetectableAutoRepeat(d: Display, on: c_int, can: *mut c_int) -> c_int;
}

#[link(name = "Xext")]
unsafe extern "C" {
    pub fn XShapeCombineRectangles(d: Display, w: Id, kind: c_int, x: c_int, y: c_int, r: *const Rectangle, n: c_int, how: c_int, order: c_int);
    pub fn XShapeQueryExtension(d: Display, event: *mut c_int, error: *mut c_int) -> c_int;
    pub fn XShapeSelectInput(d: Display, w: Id, mask: c_ulong);
    /// Gives a list for [`XFree`].
    pub fn XShapeGetRectangles(d: Display, w: Id, kind: c_int, n: *mut c_int, order: *mut c_int) -> *mut Rectangle;
    pub fn XShapeCombineMask(d: Display, w: Id, kind: c_int, x: c_int, y: c_int, mask: Id, how: c_int);
}

/// `struct pollfd`.
#[repr(C)]
pub struct Poll {
    pub fd: c_int,
    pub events: c_short,
    pub got: c_short,
}

unsafe extern "C" {
    pub fn poll(all: *mut Poll, n: c_ulong, ms: c_int) -> c_int;
    pub fn setlocale(what: c_int, name: *const c_char) -> *mut c_char;
}
