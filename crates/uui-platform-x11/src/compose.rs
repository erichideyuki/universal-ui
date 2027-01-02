// SPDX-License-Identifier: MPL-2.0

//! A compositor: it puts the windows of the display together with their opacity, with shadows, and with what is behind a glass blurred. For a desktop whose window manager does not do that by
//! itself. By the published interfaces of the extensions Composite, Damage and Render, and the conventions of the desktops: the owner of `_NET_WM_CM_S0`,
//! `_NET_WM_WINDOW_OPACITY`, and `_KDE_NET_WM_BLUR_BEHIND_REGION`.
//!
//! What changed is painted again from the lowest window to the highest, in a picture of the size of the screen, and then goes to the screen. A blur is made small: an eighth of what is behind
//! is read, blurred here, and drawn larger.

use std::ffi::{c_int, c_short, c_ulong, c_ushort, c_void};
use std::ptr::{null, null_mut};
use std::time::Instant;

use uui_core::Rect;
use uui_core::shape::{inset, intersect, is_empty};
use uui_glass::Blurred;

use crate::desk::{self, Desk, WindowId, desk};
use crate::sys::*;

/// `XRenderColor`.
#[repr(C)]
struct Color {
    red: c_ushort,
    green: c_ushort,
    blue: c_ushort,
    alpha: c_ushort,
}

/// `XDamageNotifyEvent`, after what all the events have.
#[repr(C)]
#[derive(Clone, Copy)]
struct Damaged {
    any: Any,
    damage: Id,
    level: c_int,
    more: c_int,
    time: c_ulong,
    area: [c_short; 4],
    place: [c_short; 4],
}

#[link(name = "Xrender")]
unsafe extern "C" {
    fn XRenderQueryExtension(d: Display, event: *mut c_int, error: *mut c_int) -> c_int;
    fn XRenderFindVisualFormat(d: Display, visual: *mut c_void) -> *mut c_void;
    fn XRenderFindStandardFormat(d: Display, which: c_int) -> *mut c_void;
    fn XRenderCreatePicture(d: Display, drawable: Id, format: *mut c_void, mask: c_ulong, attributes: *const Attributes2) -> Id;
    fn XRenderFreePicture(d: Display, p: Id);
    fn XRenderComposite(d: Display, op: c_int, from: Id, mask: Id, to: Id, x: c_int, y: c_int, mx: c_int, my: c_int, tx: c_int, ty: c_int, w: u32, h: u32);
    fn XRenderFillRectangle(d: Display, op: c_int, to: Id, color: *const Color, x: c_int, y: c_int, w: u32, h: u32);
    fn XRenderCreateSolidFill(d: Display, color: *const Color) -> Id;
    fn XRenderSetPictureClipRectangles(d: Display, p: Id, x: c_int, y: c_int, all: *const Rectangle, n: c_int);
    fn XRenderSetPictureTransform(d: Display, p: Id, t: *const [[c_int; 3]; 3]);
    fn XRenderSetPictureFilter(d: Display, p: Id, name: *const std::ffi::c_char, numbers: *const c_int, n: c_int);
}

/// `XRenderPictureAttributes`.
#[repr(C)]
#[derive(Default)]
struct Attributes2 {
    repeat: c_int,
    alpha_map: Id,
    alpha_at: [c_int; 2],
    clip_at: [c_int; 2],
    clip: Id,
    exposures: c_int,
    /// `IncludeInferiors` is 1: what is inside a window is of it.
    inferiors: c_int,
    edges: [c_int; 2],
    dither: Id,
    each: c_int,
}

#[link(name = "libXcomposite.so.1", modifiers = "+verbatim")]
unsafe extern "C" {
    fn XCompositeQueryExtension(d: Display, event: *mut c_int, error: *mut c_int) -> c_int;
    fn XCompositeRedirectSubwindows(d: Display, w: Id, how: c_int);
    fn XCompositeUnredirectSubwindows(d: Display, w: Id, how: c_int);
    fn XCompositeNameWindowPixmap(d: Display, w: Id) -> Id;
    fn XCompositeGetOverlayWindow(d: Display, w: Id) -> Id;
    fn XCompositeReleaseOverlayWindow(d: Display, w: Id);
}

#[link(name = "libXdamage.so.1", modifiers = "+verbatim")]
unsafe extern "C" {
    fn XDamageQueryExtension(d: Display, event: *mut c_int, error: *mut c_int) -> c_int;
    fn XDamageCreate(d: Display, w: Id, level: c_int) -> Id;
    fn XDamageDestroy(d: Display, damage: Id);
}

/// `XWindowAttributes`.
#[repr(C)]
struct About {
    place: [c_int; 4],
    border: c_int,
    depth: c_int,
    visual: *mut c_void,
    root: Id,
    class: c_int,
    gravity: [c_int; 2],
    backing: c_int,
    planes: [c_ulong; 2],
    save: c_int,
    colormap: Id,
    installed: c_int,
    map: c_int,
    masks: [std::ffi::c_long; 3],
    redirect: c_int,
    screen: *mut c_void,
}

unsafe extern "C" {
    fn XGetWindowAttributes(d: Display, w: Id, out: *mut About) -> c_int;
}

/// The shadow of a window: how far it goes, how far down it is, and how dark it is under the window in use and under the others, of 255.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shadow {
    /// How far it goes, in pixels.
    pub reach: i32,
    /// How far down it is.
    pub down: i32,
    /// Under the window in use.
    pub active: u8,
    /// Under the others.
    pub other: u8,
}

/// How the windows are put together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looks {
    /// Of the windows of programs, and of the menus that bring none.
    pub shadow: Option<Shadow>,
    /// How long a window takes to come and to go, in milliseconds; 0 is at once.
    pub fade: u32,
}

struct Win {
    id: Id,
    /// Its place, border and all.
    r: Rect,
    mapped: bool,
    clear: bool,
    visual: *mut c_void,
    /// Its pixels, while it is seen; kept a while after it goes.
    picture: Id,
    pixmap: Id,
    damage: Id,
    opacity: u8,
    /// The parts of it, in its own coordinates, where it has a shape: what is out of them is not of the window.
    cut: Option<Vec<Rect>>,
    /// A shadow is drawn for it.
    casts: bool,
    /// Its corners, as our windows say them.
    radius: i32,
    /// Where what is behind is blurred, in its own coordinates, and how far and how strong the colours are.
    blur: Option<(Rect, i32, i32)>,
    /// The shadow: what it was made for, and its picture.
    shade: Option<((i32, i32, i32, Shadow), Id)>,
    /// It comes, or it goes, since then.
    moves: Option<(Instant, bool)>,
}

struct Composer {
    desk: &'static Desk,
    d: Display,
    root: Id,
    overlay: Id,
    screen: Id,
    size: (i32, i32),
    /// What is painted before it goes to the screen.
    back: (Id, Id),
    /// The picture behind everything.
    wall: Option<Id>,
    wins: Vec<Win>,
    dirty: Vec<Rect>,
    looks: Looks,
    active: Id,
    damaged: c_int,
    /// The event of a window that has another shape.
    shaped: c_int,
}

const SRC: c_int = 1;
const OVER: c_int = 3;
/// How much smaller a blur is made.
const LESS: i32 = 8;

fn add(all: &mut Vec<Rect>, r: Rect) {
    if is_empty(r) || all.iter().any(|a| intersect(*a, r) == r) {
        return;
    }
    all.retain(|a| intersect(*a, r) != *a);
    all.push(r);
    if all.len() > 12 {
        let whole = all.iter().fold([i32::MAX, i32::MAX, i32::MIN, i32::MIN], |w, r| [w[0].min(r[0]), w[1].min(r[1]), w[2].max(r[2]), w[3].max(r[3])]);
        *all = vec![whole];
    }
}

/// Lets a picture be painted only in these parts.
///
/// # Safety
/// The picture is of this connection.
unsafe fn clip(d: Display, picture: Id, parts: &[Rect]) {
    let all: Vec<Rectangle> = parts.iter().map(|r| Rectangle { x: r[0] as i16, y: r[1] as i16, width: (r[2] - r[0]) as u16, height: (r[3] - r[1]) as u16 }).collect();
    // SAFETY: as many as told.
    unsafe { XRenderSetPictureClipRectangles(d, picture, 0, 0, all.as_ptr(), all.len() as c_int) };
}

fn moved(r: Rect, by: (i32, i32)) -> Rect {
    [r[0] + by.0, r[1] + by.1, r[2] + by.0, r[3] + by.1]
}

/// How dark the shadow of a window of this size is at each pixel, from `reach` before its corner on, and nothing under the window itself: 1/255 of what it is at most.
fn shade((w, h): (i32, i32), radius: i32, s: Shadow) -> ((i32, i32), Vec<u8>) {
    let (wide, high) = (w + 2 * s.reach, h + 2 * s.reach);
    // a soft edge, from nothing to all in twice the reach, for each side
    let edge = |at: i32, len: i32| {
        let soft = |v: i32| {
            let t = (v * 1024 / (2 * s.reach).max(1)).clamp(0, 1024);
            t * t / 1024 * (3 * 1024 - 2 * t) / 1024
        };
        soft(at) * soft(len - at) / 1024
    };
    let across: Vec<i32> = (0..wide).map(|x| edge(x, wide)).collect();
    let down: Vec<i32> = (0..high).map(|y| edge(y, high)).collect();
    let mut out = Vec::with_capacity((wide * high) as usize);
    for y in 0..high {
        for x in 0..wide {
            // in the coordinates of the window
            let (wx, wy) = (x - s.reach, y - s.reach + s.down);
            let inside = if wx < 0 || wy < 0 || wx >= w || wy >= h { 0 } else { uui_glass::inside_corner(radius, wx.min(w - 1 - wx), wy.min(h - 1 - wy)) };
            let dark = across[x as usize] * down[y as usize] / 1024 * 255 / 1024;
            out.push((dark * (255 - i32::from(inside)) / 255) as u8);
        }
    }
    ((wide, high), out)
}

impl Composer {
    fn open(desk: &'static Desk) -> Option<Composer> {
        let (d, root) = (desk.d, desk.root() as Id);
        let (mut event, mut error, mut damaged, mut shaped) = (0, 0, 0, 0);
        // SAFETY: requests by the published interfaces; what is made here stays while the program runs.
        unsafe {
            if XCompositeQueryExtension(d, &mut event, &mut error) == 0 || XDamageQueryExtension(d, &mut damaged, &mut error) == 0 || XRenderQueryExtension(d, &mut event, &mut error) == 0 {
                return None;
            }
            if XShapeQueryExtension(d, &mut shaped, &mut error) == 0 {
                // no event has this number
                shaped = -1;
            }
            let name = format!("_NET_WM_CM_S{}", desk.number());
            let me = desk.make([-10, -10, -9, -9], false, true);
            if !desk.own(&name, me as WindowId, false) {
                return None;
            }
            // by hand: nothing shows but what is painted here
            XCompositeRedirectSubwindows(d, root, 1);
            let overlay = XCompositeGetOverlayWindow(d, root);
            // the pointer goes through it
            XShapeCombineRectangles(d, overlay, 2, 0, 0, null(), 0, 0, 0);
            XSelectInput(d, root, 1 << 17 | 1 << 19 | 1 << 22);
            let format = XRenderFindVisualFormat(d, XDefaultVisual(d, desk.screen));
            let screen = XRenderCreatePicture(d, overlay, format, 1 << 8, &Attributes2 { inferiors: 1, ..Attributes2::default() });
            let mut c = Composer { desk, d, root, overlay, screen, size: (0, 0), back: (0, 0), wall: None, wins: Vec::new(), dirty: Vec::new(), looks: Looks::default(), active: 0, damaged, shaped };
            c.resize();
            for w in desk.stack() {
                c.come(w as Id, false);
            }
            Some(c)
        }
    }

    fn resize(&mut self) {
        let size = self.desk.size();
        if size == self.size {
            return;
        }
        // SAFETY: what was made here is given back.
        unsafe {
            if self.back.0 != 0 {
                XRenderFreePicture(self.d, self.back.1);
                XFreePixmap(self.d, self.back.0);
            }
            let visual = XDefaultVisual(self.d, self.desk.screen);
            let pixmap = XCreatePixmap(self.d, self.root, size.0 as u32, size.1 as u32, XDefaultDepth(self.d, self.desk.screen) as u32);
            self.back = (pixmap, XRenderCreatePicture(self.d, pixmap, XRenderFindVisualFormat(self.d, visual), 0, null()));
        }
        self.size = size;
        self.wallpaper();
        self.dirty = vec![[0, 0, size.0, size.1]];
    }

    fn wallpaper(&mut self) {
        // SAFETY: a picture of ours, given back; the pixmap is of who left it there.
        unsafe {
            if let Some(w) = self.wall.take() {
                XRenderFreePicture(self.d, w);
            }
            let id = self.desk.numbers(self.desk.root(), "_XROOTPMAP_ID").first().copied().unwrap_or(0);
            if id != 0 {
                let format = XRenderFindVisualFormat(self.d, XDefaultVisual(self.d, self.desk.screen));
                self.wall = Some(XRenderCreatePicture(self.d, id as Id, format, 1, &Attributes2 { repeat: 1, ..Attributes2::default() }));
            }
        }
        self.dirty = vec![[0, 0, self.size.0, self.size.1]];
    }

    /// A window is there, on top of the others.
    fn come(&mut self, id: Id, fades: bool) {
        if id == self.overlay || self.wins.iter().any(|w| w.id == id) {
            return;
        }
        // SAFETY: a structure of ours, and requests about a window that may be gone: then nothing comes of them.
        unsafe {
            let mut a: About = std::mem::zeroed();
            // a window that only takes the pointer has nothing to show
            if XGetWindowAttributes(self.d, id, &mut a) == 0 || a.class == 2 {
                return;
            }
            let [x, y, w, h] = a.place;
            XSelectInput(self.d, id, 1 << 22);
            XShapeSelectInput(self.d, id, 1);
            let damage = XDamageCreate(self.d, id, 0);
            let r = [x, y, x + w + 2 * a.border, y + h + 2 * a.border];
            self.wins.push(Win { id, r, mapped: false, clear: a.depth == 32, visual: a.visual, picture: 0, pixmap: 0, damage, opacity: 255, cut: None, casts: false, radius: 0, blur: None, shade: None, moves: None });
            let i = self.wins.len() - 1;
            self.ask(i);
            if a.map != 0 {
                self.show(i, fades);
            }
        }
    }

    /// What a window says of itself. The window of a program may be inside one of the window manager, and then it is that one that is asked.
    fn ask(&mut self, i: usize) {
        let (desk, w) = (self.desk, &self.wins[i]);
        let id = w.id as WindowId;
        let inside = self.child(w.id);
        let from = |name: &str| {
            let own = desk.numbers(id, name);
            if own.is_empty() && let Some(c) = inside { desk.numbers(c, name) } else { own }
        };
        let kinds = from("_NET_WM_WINDOW_TYPE");
        let is = |k: &str| kinds.contains(&(desk.atom(&format!("_NET_WM_WINDOW_TYPE_{k}")) as i64));
        let max = ["_NET_WM_STATE_MAXIMIZED_VERT", "_NET_WM_STATE_FULLSCREEN"].map(|n| desk.atom(n) as i64);
        let whole = from("_NET_WM_STATE").iter().any(|s| max.contains(s));
        let opacity = from("_NET_WM_WINDOW_OPACITY").first().map_or(255, |o| (*o as u32 >> 24) as u8);
        let radius = from("_UUI_RADIUS").first().map_or(0, |r| (*r).clamp(0, 64) as i32);
        let own = !from("_UUI_RADIUS").is_empty();
        // one of 32 bits that is not ours may have its shadow in it already, and what is as small as a point is no window
        let frame = !from("_GTK_FRAME_EXTENTS").is_empty();
        let small = w.r[2] - w.r[0] < 24 || w.r[3] - w.r[1] < 16;
        let bare = is("DESKTOP") || is("DOCK") || is("DND") || small || whole || frame || w.clear && !own;
        let blur = from("_KDE_NET_WM_BLUR_BEHIND_REGION");
        let how = from("_UUI_BLUR");
        let blur = match blur[..] {
            _ if !w.clear || from("_KDE_NET_WM_BLUR_BEHIND_REGION").is_empty() => None,
            [x, y, ww, hh, ..] => Some([x as i32, y as i32, (x + ww) as i32, (y + hh) as i32]),
            _ => None,
        };
        let blur = blur.map(|r| (r, how.first().map_or(24, |r| (*r).clamp(1, 200) as i32), how.get(1).map_or(256, |v| (*v).clamp(0, 1024) as i32)));
        let w = &mut self.wins[i];
        (w.opacity, w.radius, w.casts, w.blur) = (opacity, radius, !bare, blur);
    }

    /// The window of a program inside that of the window manager.
    fn child(&self, w: Id) -> Option<WindowId> {
        let all = self.desk.numbers(self.desk.root(), "_NET_CLIENT_LIST");
        all.into_iter().map(|c| c as WindowId).find(|c| *c == w as WindowId || self.desk.outer(*c) == w as WindowId)
    }

    fn show(&mut self, i: usize, fades: bool) {
        let w = &mut self.wins[i];
        w.mapped = true;
        w.moves = (fades && self.looks.fade > 0).then(|| (Instant::now(), true));
        self.fresh(i);
        self.ask(i);
        self.soil(i);
    }

    /// Takes the pixels of a window again: those that it had are of another size.
    fn fresh(&mut self, i: usize) {
        let d = self.d;
        let w = &mut self.wins[i];
        // SAFETY: what was made here is given back. A window that is gone has no pixels, and the pictures of nothing draw nothing.
        unsafe {
            if w.picture != 0 {
                XRenderFreePicture(d, w.picture);
                XFreePixmap(d, w.pixmap);
            }
            w.pixmap = XCompositeNameWindowPixmap(d, w.id);
            w.picture = XRenderCreatePicture(d, w.pixmap, XRenderFindVisualFormat(d, w.visual), 1 << 8, &Attributes2 { inferiors: 1, ..Attributes2::default() });
        }
        self.cut(i);
    }

    /// Takes the shape of a window: its pixels out of it are black, and are not to be seen.
    fn cut(&mut self, i: usize) {
        let w = &mut self.wins[i];
        if w.picture == 0 {
            return;
        }
        let size = [(w.r[2] - w.r[0]) as u16, (w.r[3] - w.r[1]) as u16];
        // SAFETY: a list that the library gives, with as many as it says, given back after.
        unsafe {
            let (mut n, mut order) = (0, 0);
            let all = XShapeGetRectangles(self.d, w.id, 0, &mut n, &mut order);
            if all.is_null() {
                return;
            }
            let parts = std::slice::from_raw_parts(all, n.max(0) as usize);
            let whole = matches!(parts, [one] if one.width >= size[0] && one.height >= size[1]);
            w.cut = (!whole).then(|| parts.iter().map(|p| [p.x.into(), p.y.into(), i32::from(p.x) + i32::from(p.width), i32::from(p.y) + i32::from(p.height)]).collect());
            XFree(all.cast());
        }
    }

    /// All the room that a window takes, shadow and all, is to be painted.
    fn soil(&mut self, i: usize) {
        let w = &self.wins[i];
        let far = if w.casts { self.looks.shadow.map_or(0, |s| s.reach + s.down) } else { 0 };
        add(&mut self.dirty, inset(w.r, -far));
    }

    fn hide(&mut self, i: usize) {
        self.soil(i);
        let fades = self.looks.fade > 0 && self.wins[i].picture != 0 && self.wins[i].mapped;
        let w = &mut self.wins[i];
        w.mapped = false;
        if fades {
            w.moves = Some((Instant::now(), false));
        } else {
            self.forget(i);
        }
    }

    /// Gives back what was made for a window.
    fn forget(&mut self, i: usize) {
        let d = self.d;
        let w = &mut self.wins[i];
        // SAFETY: made here, and given back once.
        unsafe {
            if w.picture != 0 {
                XRenderFreePicture(d, w.picture);
                XFreePixmap(d, w.pixmap);
            }
            if let Some((_, p)) = w.shade.take() {
                XRenderFreePicture(d, p);
            }
        }
        (w.picture, w.pixmap, w.moves) = (0, 0, None);
    }

    fn event(&mut self, e: &XEvent) {
        // SAFETY: the kind says which of them it is.
        unsafe {
            let at = |c: &Composer, id: Id| c.wins.iter().position(|w| w.id == id && w.damage != 0);
            match e.kind {
                k if k == self.damaged => {
                    let n: Damaged = *std::ptr::from_ref(e).cast();
                    if let Some(i) = at(self, n.any.window).filter(|i| self.wins[*i].mapped) {
                        let [x, y, w, h] = n.area.map(i32::from);
                        let (w, h) = (i32::from(w as u16), i32::from(h as u16));
                        let r = self.wins[i].r;
                        add(&mut self.dirty, moved([x, y, x + w, y + h], (r[0], r[1])));
                    }
                }
                k if k == self.shaped => {
                    if let Some(i) = at(self, e.any.window) {
                        self.cut(i);
                        self.soil(i);
                    }
                }
                // it is made, goes away, and shows; the window that it is about comes after the one that is told
                16 => self.come(e.configure.window, true),
                17 => {
                    if let Some(i) = at(self, e.configure.window) {
                        if self.wins[i].mapped {
                            self.hide(i);
                        }
                        self.wins[i].damage = 0;
                        if self.wins[i].moves.is_none() {
                            self.forget(i);
                            self.wins.remove(i);
                        }
                    }
                }
                18 => {
                    if let Some(i) = at(self, e.configure.window) {
                        self.hide(i);
                    }
                }
                19 => {
                    if let Some(i) = at(self, e.configure.window) {
                        self.show(i, true);
                    }
                }
                // it went into another window, or came out to the root
                21 => {
                    let c = e.configure;
                    // the parent is where the place of a configured one begins
                    let parent = *(&raw const c.x).cast::<Id>();
                    if parent == self.root {
                        self.come(c.window, true);
                    } else if let Some(i) = at(self, c.window) {
                        self.soil(i);
                        XDamageDestroy(self.d, self.wins[i].damage);
                        self.forget(i);
                        self.wins.remove(i);
                    }
                }
                22 => {
                    let c = e.configure;
                    if c.window == self.root {
                        return self.resize();
                    }
                    let Some(i) = at(self, c.window) else { return };
                    self.soil(i);
                    let old = self.wins[i].r;
                    let new = [c.x, c.y, c.x + c.width + 2 * c.border, c.y + c.height + 2 * c.border];
                    self.wins[i].r = new;
                    if (old[2] - old[0], old[3] - old[1]) != (new[2] - new[0], new[3] - new[1]) && self.wins[i].mapped {
                        self.fresh(i);
                        self.ask(i);
                    }
                    // right above another one, or under all
                    let w = self.wins.remove(i);
                    let to = if c.above == 0 { 0 } else { self.wins.iter().position(|w| w.id == c.above && w.damage != 0).map_or(self.wins.len().min(i), |p| p + 1) };
                    self.wins.insert(to, w);
                    self.soil(to);
                }
                28 => {
                    let (id, atom) = (e.any.window, e.property.atom as u64);
                    let is = |n: &str| self.desk.atom(n) == atom;
                    if id == self.root {
                        if is("_XROOTPMAP_ID") {
                            self.wallpaper();
                        } else if is("_NET_ACTIVE_WINDOW") {
                            self.activate();
                        } else if is("_NET_CLIENT_LIST") {
                            // a window of a program went into one of the window manager, which could not say what it was before
                            for i in 0..self.wins.len() {
                                if self.wins[i].mapped {
                                    self.ask(i);
                                }
                            }
                        }
                    } else if let Some(i) = at(self, id).filter(|_| ["_NET_WM_WINDOW_OPACITY", "_KDE_NET_WM_BLUR_BEHIND_REGION", "_UUI_BLUR", "_UUI_RADIUS", "_NET_WM_STATE", "_NET_WM_WINDOW_TYPE"].iter().any(|n| is(n))) {
                        self.ask(i);
                        self.soil(i);
                    }
                }
                _ => {}
            }
        }
    }

    fn activate(&mut self) {
        let now = self.desk.numbers(self.desk.root(), "_NET_ACTIVE_WINDOW").first().copied().unwrap_or(0) as WindowId;
        let now = if now == 0 { 0 } else { self.desk.outer(now) as Id };
        for id in [std::mem::replace(&mut self.active, now), now] {
            if let Some(i) = self.wins.iter().position(|w| w.id == id) {
                self.soil(i);
            }
        }
    }

    /// Windows that come or go: what is of them is painted at each frame.
    fn step(&mut self) -> bool {
        let fade = self.looks.fade.max(1) as u128;
        let mut any = false;
        for i in (0..self.wins.len()).rev() {
            let Some((start, comes)) = self.wins[i].moves else { continue };
            self.soil(i);
            any = true;
            if start.elapsed().as_millis() >= fade {
                self.wins[i].moves = None;
                if !comes {
                    self.forget(i);
                    if self.wins[i].damage == 0 {
                        self.wins.remove(i);
                    }
                }
            }
        }
        any
    }

    fn paint(&mut self) {
        if self.dirty.is_empty() {
            return;
        }
        let bounds = [0, 0, self.size.0, self.size.1];
        // what is under a glass is painted as far as its blur sees it
        loop {
            let before = self.dirty.clone();
            for w in self.wins.iter().filter(|w| w.picture != 0) {
                if let Some((r, reach, _)) = w.blur {
                    let r = moved(r, (w.r[0], w.r[1]));
                    if before.iter().any(|d| !is_empty(intersect(*d, inset(r, -reach)))) {
                        add(&mut self.dirty, intersect(inset(r, -reach - LESS), bounds));
                    }
                }
            }
            if self.dirty == before {
                break;
            }
        }
        let parts: Vec<Rect> = self.dirty.drain(..).map(|r| intersect(r, bounds)).filter(|r| !is_empty(*r)).collect();
        if parts.is_empty() {
            return;
        }
        // nothing shows under a window that covers all that is painted and lets nothing through
        let covers = |w: &Win| w.picture != 0 && !w.clear && w.cut.is_none() && w.opacity == 255 && w.moves.is_none() && parts.iter().all(|p| intersect(*p, w.r) == *p);
        let first = self.wins.iter().rposition(covers);
        // SAFETY: pictures of ours, and as many rectangles as told.
        unsafe {
            clip(self.d, self.back.1, &parts);
            if first.is_none() {
                match self.wall {
                    Some(w) => XRenderComposite(self.d, SRC, w, 0, self.back.1, 0, 0, 0, 0, 0, 0, self.size.0 as u32, self.size.1 as u32),
                    None => XRenderFillRectangle(self.d, SRC, self.back.1, &Color { red: 0, green: 0x8000, blue: 0x8000, alpha: 0xFFFF }, 0, 0, self.size.0 as u32, self.size.1 as u32),
                }
            }
            for i in first.unwrap_or(0)..self.wins.len() {
                let far = self.looks.shadow.map_or(0, |s| s.reach + s.down);
                if self.wins[i].picture != 0 && parts.iter().any(|p| !is_empty(intersect(*p, inset(self.wins[i].r, -far)))) {
                    self.draw(i, &parts);
                }
            }
            clip(self.d, self.screen, &parts);
            XRenderComposite(self.d, SRC, self.back.1, 0, self.screen, 0, 0, 0, 0, 0, 0, self.size.0 as u32, self.size.1 as u32);
            XFlush(self.d);
        }
    }

    unsafe fn draw(&mut self, i: usize, parts: &[Rect]) {
        let (d, back) = (self.d, self.back.1);
        let is_active = self.wins[i].id == self.active;
        let fade = self.looks.fade.max(1);
        let w = &mut self.wins[i];
        // how far it came, of 255, slower at the end
        let share = w.moves.map_or(255, |(start, comes)| {
            let t = (start.elapsed().as_millis() as u32 * 255 / fade).min(255);
            let t = 255 - (255 - t) * (255 - t) / 255;
            if comes { t } else { 255 - t }
        });
        let alpha = u32::from(w.opacity) * share / 255;
        if alpha == 0 {
            return;
        }
        let (width, height) = (w.r[2] - w.r[0], w.r[3] - w.r[1]);
        let gray = |a: u32| Color { red: 0, green: 0, blue: 0, alpha: (a * 257) as u16 };
        // SAFETY: pictures of this connection, and what is made here is given back.
        unsafe {
            if let Some(s) = self.looks.shadow.filter(|_| w.casts) {
                // a menu has a small one
                let s = if width * height < 90_000 && self.desk.numbers(w.id as WindowId, "WM_STATE").is_empty() && self.active != w.id && w.r[3] - w.r[1] < 420 { Shadow { reach: s.reach / 2, down: s.down / 2, ..s } } else { s };
                // a shape that is not ours to ask is as round as its rows at the top that begin later
                let round = w.cut.as_ref().map_or(0, |c| c.iter().filter(|r| r[0] > 0 && r[1] < height / 2).map(|r| r[3] - r[1]).sum::<i32>());
                let round = if w.radius > 0 { w.radius } else { round.min(64) };
                let key = (width, height, round, s);
                if w.shade.as_ref().is_none_or(|k| k.0 != key) {
                    if let Some((_, p)) = w.shade.take() {
                        XRenderFreePicture(d, p);
                    }
                    let (size, pixels) = shade((width, height), round, s);
                    w.shade = Some((key, mask(d, self.root, size, &pixels)));
                }
                if let Some((_, p)) = w.shade {
                    let dark = u32::from(if is_active { s.active } else { s.other }) * alpha / 255;
                    let ink = XRenderCreateSolidFill(d, &gray(dark));
                    XRenderComposite(d, OVER, ink, p, back, 0, 0, 0, 0, w.r[0] - s.reach, w.r[1] - s.reach + s.down, (width + 2 * s.reach) as u32, (height + 2 * s.reach) as u32);
                    XRenderFreePicture(d, ink);
                }
            }
            let fading = if alpha < 255 { XRenderCreateSolidFill(d, &gray(alpha)) } else { 0 };
            if let Some((r, reach, vivid)) = w.blur {
                let (at, picture) = ((w.r[0], w.r[1]), w.picture);
                let r = intersect(moved(r, at), [0, 0, self.size.0, self.size.1]);
                if !is_empty(r) {
                    let (p, from) = blurred(self.desk, self.back.0, self.back.1, r, self.size, reach, vivid);
                    // as much as the window is there: twice, for a glass is not all there
                    for _ in 0..if fading == 0 { 3 } else { 1 } {
                        XRenderComposite(d, OVER, p, picture, back, r[0] - from.0, r[1] - from.1, r[0] - at.0, r[1] - at.1, r[0], r[1], (r[2] - r[0]) as u32, (r[3] - r[1]) as u32);
                    }
                    XRenderFreePicture(d, p);
                }
            }
            // one with a shape is painted only where it is: what is under its corners stays
            if let Some(cut) = &w.cut {
                let own: Vec<Rect> = cut.iter().map(|c| moved(*c, (w.r[0], w.r[1]))).collect();
                let within: Vec<Rect> = parts.iter().flat_map(|p| own.iter().map(|c| intersect(*p, *c))).filter(|r| !is_empty(*r)).collect();
                clip(d, back, &within);
            }
            XRenderComposite(d, if w.clear || fading != 0 { OVER } else { SRC }, w.picture, fading, back, 0, 0, 0, 0, w.r[0], w.r[1], width as u32, height as u32);
            if fading != 0 {
                XRenderFreePicture(d, fading);
            }
            if w.cut.is_some() {
                clip(d, back, parts);
            }
        }
    }
}

/// A picture with only an opacity, of these bytes.
unsafe fn mask(d: Display, root: Id, (w, h): (i32, i32), pixels: &[u8]) -> Id {
    // the rows of an image of a byte for each pixel are of a whole number of 4
    let line = (w as usize).next_multiple_of(4);
    let mut rows = vec![0u8; line * h as usize];
    rows.chunks_mut(line).zip(pixels.chunks(w as usize)).for_each(|(to, from)| to[..from.len()].copy_from_slice(from));
    // SAFETY: the image has these rows, which are taken out before the system gives it back; the picture keeps the pixmap.
    unsafe {
        let pixmap = XCreatePixmap(d, root, w as u32, h as u32, 8);
        let gc = XCreateGC(d, pixmap, 0, null_mut());
        let image = XCreateImage(d, null_mut(), 8, 2, 0, rows.as_mut_ptr().cast(), w as u32, h as u32, 32, line as c_int);
        if !image.is_null() {
            XPutImage(d, pixmap, gc, image, 0, 0, 0, 0, w as u32, h as u32);
            (*image).data = null_mut();
            XFree(image.cast());
        }
        XFreeGC(d, gc);
        // `PictStandardA8`
        let p = XRenderCreatePicture(d, pixmap, XRenderFindStandardFormat(d, 2), 0, null());
        XFreePixmap(d, pixmap);
        p
    }
}

/// What is in `r` of a picture, blurred: a picture that is drawn as large as it was, and where its first pixel is.
unsafe fn blurred(desk: &Desk, from: Id, picture: Id, r: Rect, size: (i32, i32), reach: i32, vivid: i32) -> (Id, (i32, i32)) {
    let d = desk.d;
    // whole squares, with what is around them
    let all = inset(r, -reach);
    let low = |v: i32| v.div_euclid(LESS) * LESS;
    let (x, y) = (low(all[0]).max(0), low(all[1]).max(0));
    let (w, h) = (((all[2].min(size.0) - x) + LESS - 1) / LESS, ((all[3].min(size.1) - y) + LESS - 1) / LESS);
    let (w, h) = (w.max(1), h.max(1));
    let times = |n: i32| [[n << 16, 0, 0], [0, n << 16, 0], [0, 0, 1 << 16]];
    // SAFETY: pictures of this connection, and what is made here is given back.
    unsafe {
        let (root, screen) = (desk.root() as Id, desk.screen);
        let depth = XDefaultDepth(d, screen) as u32;
        let format = XRenderFindVisualFormat(d, XDefaultVisual(d, screen));
        // by halves, so that every pixel counts
        let mut last = (picture, 0, (x, y));
        let source = XRenderCreatePicture(d, from, format, 0, null());
        for step in 1..=3 {
            let (sw, sh) = (w * LESS >> step, h * LESS >> step);
            let pixmap = XCreatePixmap(d, root, sw as u32, sh as u32, depth);
            let p = XRenderCreatePicture(d, pixmap, format, 0, null());
            let of = if step == 1 { source } else { last.0 };
            XRenderSetPictureTransform(d, of, &times(2));
            XRenderSetPictureFilter(d, of, c"bilinear".as_ptr(), null(), 0);
            XRenderComposite(d, SRC, of, 0, p, last.2.0 / 2, last.2.1 / 2, 0, 0, 0, 0, sw as u32, sh as u32);
            if step > 1 {
                XRenderFreePicture(d, last.0);
                XFreePixmap(d, last.1);
            }
            last = (p, pixmap, (0, 0));
        }
        XRenderFreePicture(d, source);
        let pixels = desk.pixels(last.1 as WindowId, [0, 0, w, h], [0, 0, w, h]);
        let soft = Blurred::new(&pixels, (w, h), (reach / LESS).clamp(1, 4), vivid);
        let mut out = vec![0; (w * h) as usize];
        out.chunks_mut(w as usize).enumerate().for_each(|(y, row)| soft.row(0, y as i32, row));
        desk::put(d, last.1, XDefaultVisual(d, screen), depth, [0, 0, w, h], &out);
        // an edge is repeated past itself: `RepeatPad`
        XRenderFreePicture(d, last.0);
        let p = XRenderCreatePicture(d, last.1, format, 1, &Attributes2 { repeat: 2, ..Attributes2::default() });
        XFreePixmap(d, last.1);
        let less = (1 << 16) / LESS;
        XRenderSetPictureTransform(d, p, &[[less, 0, 0], [0, less, 0], [0, 0, 1 << 16]]);
        XRenderSetPictureFilter(d, p, c"bilinear".as_ptr(), null(), 0);
        (p, (x, y))
    }
}

/// Puts the windows of the display together until somebody else asks to, or the display is gone. `looks` is asked now and then. False when it cannot: an extension is missing, or another program does it already.
pub fn compose(mut looks: impl FnMut() -> Looks) -> bool {
    let Some(desk) = desk() else { return false };
    let Some(mut c) = Composer::open(desk) else { return false };
    let mut asked = None::<Instant>;
    let mut painted = Instant::now();
    loop {
        if asked.is_none_or(|a| a.elapsed().as_millis() > 300) {
            asked = Some(Instant::now());
            let now = looks();
            if std::mem::replace(&mut c.looks, now) != now {
                c.dirty = vec![[0, 0, c.size.0, c.size.1]];
            }
        }
        let mut e = XEvent::default();
        // SAFETY: writes an event that is here.
        while unsafe { XPending(desk.d) } > 0 {
            unsafe { XNextEvent(desk.d, &mut e) };
            // another one took its place: `SelectionClear`
            if unsafe { e.kind } == 29 {
                // SAFETY: what was asked at the beginning is taken back.
                unsafe {
                    XCompositeUnredirectSubwindows(desk.d, c.root, 1);
                    XCompositeReleaseOverlayWindow(desk.d, c.root);
                    XFlush(desk.d);
                }
                return true;
            }
            c.event(&e);
        }
        let moves = c.step();
        // as often as most displays show it
        let waits = 15u128.saturating_sub(painted.elapsed().as_millis()) as c_int;
        if !c.dirty.is_empty() && waits == 0 {
            c.paint();
            painted = Instant::now();
            continue;
        }
        desk.flush();
        // SAFETY: the connection is open.
        let mut p = Poll { fd: unsafe { XConnectionNumber(desk.d) }, events: 1, got: 0 };
        let wait = if moves || !c.dirty.is_empty() { waits.max(1) } else { 300 };
        // SAFETY: one of them.
        unsafe { poll(&mut p, 1, wait) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shadow_is_around_the_window_and_not_under_it() {
        let s = Shadow { reach: 20, down: 6, active: 100, other: 50 };
        let ((w, h), all) = shade((200, 100), 8, s);
        assert_eq!((w, h, all.len()), (240, 140, 240 * 140));
        let at = |x: i32, y: i32| all[(y * w + x) as usize];
        // nothing at its border, nothing under the window, and darker near it, more so below
        assert_eq!((at(0, 70), at(120, 60), at(120, 0)), (0, 0, 0));
        assert!(at(120, 114) > 80 && at(120, 114) > at(120, 130) && at(120, 115) > at(120, 13));
    }

    #[test]
    fn what_is_in_another_is_painted_once() {
        let mut all = Vec::new();
        add(&mut all, [0, 0, 10, 10]);
        add(&mut all, [2, 2, 5, 5]);
        add(&mut all, [0, 0, 20, 20]);
        assert_eq!(all, [[0, 0, 20, 20]]);
        (0..30).for_each(|i| add(&mut all, [100 * i, 50, 100 * i + 10, 60]));
        assert!(all.len() <= 12 && all.iter().any(|r| r[2] >= 2910));
    }
}
